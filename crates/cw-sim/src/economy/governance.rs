//! Boards, meetings and management authority.
//!
//! Five seats are apportioned at the thirteen-week meeting by largest-remainder voting share.
//! A holder of more than half the eligible votes may call an extraordinary meeting four weeks
//! ahead. Three seats elect or remove the CEO and approve mergers or large issuance. A tie is
//! the status quo. Owning a minority stake never grants a firm's cash.

use cw_core::calendar::Tick;
use cw_core::error::{AuthorityReason, DomainError, DomainResult, EntityKind};
use cw_core::ids::Handle;
use cw_core::ledger::{Account, Txn};
use cw_core::money::Cents;
use cw_core::money::allocate_cents;
use cw_data::Dataset;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::state::{BOARD_SEATS, BoardVote, CeoRef, Firm, HolderId, ShareBook, World};

/// A poison pill (shareholder rights plan) triggers when a holder outside control reaches this
/// share of the votes, in basis points (10 percent).
pub const POISON_THRESHOLD_BPS: i32 = 1_000;
/// New shares issued to every other holder when the pill triggers, as basis points of eligible
/// votes (15 percent), diluting the hostile holder without taking its cash.
pub const POISON_DILUTION_BPS: i32 = 1_500;
/// How long an adopted pill stays in force, in weeks.
pub const POISON_WEEKS: u32 = 52;
/// Reputation cost of adopting a pill, in basis points.
pub const POISON_REPUTATION_COST_BPS: i32 = 300;
/// Legal and advisory fee paid when a board adopts a pill, in cents.
pub const POISON_ADOPT_FEE_CENTS: i64 = 250_000;

/// One company's adopted rights plan.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PoisonPill {
    pub adopted_week: u32,
    pub expires_week: u32,
    pub threshold_bps: i32,
    pub dilution_bps: i32,
    /// The week the plan triggered and diluted a hostile holder, if it did.
    pub triggered_week: Option<u32>,
    /// The holder whose stake triggered the plan.
    pub trigger_holder: Option<HolderId>,
    /// Holdings when the plan was adopted. A holder already above the threshold is only
    /// triggered by a disclosed hostile plan or tender, not by sitting still.
    #[serde(default)]
    pub baseline: BTreeMap<HolderId, i64>,
}

impl PoisonPill {
    pub fn active(&self, week: u32) -> bool {
        self.triggered_week.is_none() && week < self.expires_week
    }

    pub fn weeks_left(&self, week: u32) -> u32 {
        self.expires_week.saturating_sub(week)
    }
}

/// Poison pills by firm. Outside the postcard payload like the other 2.0 states, folded into the
/// hash while not empty, saved in its own `PILL` trailer. A save without it has no pills.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PoisonPillState {
    pub pills: BTreeMap<Handle, PoisonPill>,
}

impl PoisonPillState {
    pub fn is_empty(&self) -> bool {
        self.pills.is_empty()
    }

    pub fn get(&self, firm: Handle) -> Option<&PoisonPill> {
        self.pills.get(&firm)
    }

    pub fn active(&self, firm: Handle, week: u32) -> Option<&PoisonPill> {
        self.pills.get(&firm).filter(|pill| pill.active(week))
    }
}

/// Adopt a poison pill: needs board authority, pays a legal fee and costs reputation. One active
/// pill per company; a new one can be adopted after the old one expires or triggers.
pub fn adopt_poison_pill(world: &mut World, actor: u64, firm: Handle) -> DomainResult<()> {
    let Some(entity) = world.firms.get(firm) else {
        return Err(DomainError::InvalidEntity {
            handle: firm.0,
            kind: EntityKind::Firm,
        });
    };
    if !entity.status.can_trade() {
        return Err(DomainError::SolvencyRestriction {
            entity: firm.0,
            reason: cw_core::error::SolvencyReason::PastDue,
        });
    }
    if world.poison_pills.active(firm, world.tick.0).is_some() {
        return Err(DomainError::WrongPhase {
            expected: "no active poison pill",
            actual: "poison pill active",
        });
    }
    if !large_action_authorised(world, firm) {
        return Err(DomainError::NoAuthority {
            actor,
            reason: AuthorityReason::BoardApprovalRequired,
        });
    }
    let cash = entity.book.cash();
    if cash < POISON_ADOPT_FEE_CENTS {
        return Err(DomainError::InsufficientCash {
            entity: firm.0,
            required: POISON_ADOPT_FEE_CENTS,
            available: cash,
        });
    }
    let tick = world.tick;
    let baseline: BTreeMap<HolderId, i64> = entity
        .shares
        .holders
        .iter()
        .map(|(holder, lot)| (*holder, lot.qty))
        .collect();
    if let Some(entity) = world.firms.get_mut(firm) {
        let _ = entity.book.commit(
            tick,
            Txn::new()
                .credit(Account::Cash, POISON_ADOPT_FEE_CENTS, "poison pill")
                .debit(Account::OperatingExpense, POISON_ADOPT_FEE_CENTS, "poison pill"),
        );
        entity.reputation_bps = entity
            .reputation_bps
            .saturating_sub(POISON_REPUTATION_COST_BPS)
            .max(0);
    }
    let _ = world.outside.legal_services_book.commit(
        tick,
        Txn::new()
            .debit(Account::Cash, POISON_ADOPT_FEE_CENTS, "poison pill fee")
            .credit(Account::Revenue, POISON_ADOPT_FEE_CENTS, "poison pill fee"),
    );
    world.poison_pills.pills.insert(
        firm,
        PoisonPill {
            adopted_week: world.tick.0,
            expires_week: world.tick.0 + POISON_WEEKS,
            threshold_bps: POISON_THRESHOLD_BPS,
            dilution_bps: POISON_DILUTION_BPS,
            triggered_week: None,
            trigger_holder: None,
            baseline,
        },
    );
    Ok(())
}

/// Whether a firm should adopt a defensive poison pill this week: no active plan, board
/// authority and cash for the fee, and a disclosed hostile campaign or open hostile bid against
/// it. Pure and deterministic; the AI turns this into an ordinary command.
pub fn should_adopt_poison_pill(world: &World, firm: Handle) -> bool {
    let Some(entity) = world.firms.get(firm) else {
        return false;
    };
    if !entity.status.can_trade()
        || entity.book.cash() < POISON_ADOPT_FEE_CENTS
        || world.poison_pills.active(firm, world.tick.0).is_some()
        || !large_action_authorised(world, firm)
    {
        return false;
    }
    let campaign = world.plans.plans_against(firm).any(|plan| {
        plan.disclosed.is_some()
            && plan.stage != crate::economy::plans::Stage::SellingOut
            && plan.stake_bps >= crate::economy::plans::DISCLOSE_BPS
    });
    let tender = world
        .deals
        .iter()
        .any(|(_, deal)| deal.target == firm && deal.hostile && !deal.state.terminal());
    campaign || tender
}

/// Weekly poison pill expiry and trigger. A holder outside control reaching the threshold is
/// diluted by new shares issued to every other holder in proportion to their holdings, and the
/// plan is spent. Deterministic and conserving: no cash moves and the issued count matches the
/// new lots.
fn weekly_poison_pills(world: &mut World) {
    let now = world.tick.0;
    let handles: Vec<Handle> = world.poison_pills.pills.keys().copied().collect();
    for firm in handles {
        let Some(pill) = world.poison_pills.pills.get(&firm).cloned() else {
            continue;
        };
        if now >= pill.expires_week {
            world.poison_pills.pills.remove(&firm);
            continue;
        }
        if pill.triggered_week.is_some() {
            continue;
        }
        let Some(entity) = world.firms.get(firm) else {
            world.poison_pills.pills.remove(&firm);
            continue;
        };
        if !entity.status.can_trade() {
            continue;
        }
        let eligible = entity.shares.eligible_votes();
        if eligible <= 0 {
            continue;
        }
        let controller = entity.shares.controller();
        let mut trigger: Option<(HolderId, i64)> = None;
        for (holder, lot) in &entity.shares.holders {
            if holder.is_treasury() || Some(*holder) == controller || lot.qty <= 0 {
                continue;
            }
            let bps = (lot.qty as i128 * 10_000 / eligible as i128) as i32;
            if bps < pill.threshold_bps {
                continue;
            }
            let planned = world.plans.plans_against(firm).any(|plan| {
                plan.disclosed.is_some()
                    && plan.stage != crate::economy::plans::Stage::SellingOut
                    && plan.stake_bps >= pill.threshold_bps
                    && HolderId::Firm(plan.raider) == *holder
            });
            let tender = world.deals.iter().any(|(_, deal)| {
                deal.target == firm
                    && deal.hostile
                    && !deal.state.terminal()
                    && HolderId::Firm(deal.buyer) == *holder
            });
            let crossed = lot.qty > pill.baseline.get(holder).copied().unwrap_or(0);
            if !(planned || tender || crossed) {
                continue;
            }
            if trigger
                .map(|(_, qty)| lot.qty > qty)
                .unwrap_or(true)
            {
                trigger = Some((*holder, lot.qty));
            }
        }
        let Some((hostile, _)) = trigger else {
            continue;
        };
        let others: Vec<(HolderId, i64)> = entity
            .shares
            .holders
            .iter()
            .filter(|(holder, lot)| {
                **holder != hostile && !holder.is_treasury() && lot.qty > 0
            })
            .map(|(holder, lot)| (*holder, lot.qty))
            .collect();
        if others.is_empty() {
            continue;
        }
        let new_shares =
            ((eligible as i128) * (pill.dilution_bps as i128) / 10_000) as i64;
        if new_shares <= 0 {
            continue;
        }
        let weights: Vec<(u64, i64)> = others
            .iter()
            .enumerate()
            .map(|(index, (_, qty))| (index as u64, *qty))
            .collect();
        let parts = allocate_cents(Cents(new_shares), &weights);
        if let Some(entity) = world.firms.get_mut(firm) {
            for (index, (holder, _)) in others.iter().enumerate() {
                let add = parts[index].1.0;
                if add > 0 {
                    entity.shares.add(*holder, add, 0);
                }
            }
            entity.shares.issued += new_shares;
        }
        if let Some(stored) = world.poison_pills.pills.get_mut(&firm) {
            stored.triggered_week = Some(now);
            stored.trigger_holder = Some(hostile);
        }
    }
}

/// Apportion the five seats by largest-remainder voting share.
pub fn apportion_seats(shares: &ShareBook) -> [Option<HolderId>; BOARD_SEATS] {
    let eligible = shares.eligible_votes();
    if eligible <= 0 {
        return [None; BOARD_SEATS];
    }
    let holders: Vec<(HolderId, i64)> = shares
        .holders
        .iter()
        .filter(|(holder, _)| !holder.is_treasury())
        .map(|(holder, lot)| (*holder, lot.qty))
        .collect();
    let weights: Vec<(u64, i64)> = holders
        .iter()
        .enumerate()
        .map(|(index, (_, qty))| (index as u64, *qty))
        .collect();
    let seats = allocate_cents(Cents(BOARD_SEATS as i64), &weights);
    let mut result = [None; BOARD_SEATS];
    let mut cursor = 0usize;
    for (index, (_, count)) in seats.iter().enumerate() {
        let holder = holders[index].0;
        for _ in 0..count.0 {
            if cursor < BOARD_SEATS {
                result[cursor] = Some(holder);
                cursor += 1;
            }
        }
    }
    result
}

/// Weekly governance: apportion seats at meetings and resolve due votes.
pub fn weekly(world: &mut World, dataset: &Dataset) {
    let _ = dataset;
    weekly_poison_pills(world);
    let handles: Vec<Handle> = world.firms.iter().map(|(handle, _)| handle).collect();
    for handle in handles {
        let due_meeting = world
            .firms
            .get(handle)
            .map(|firm| world.tick.0 >= firm.board.next_meeting.0)
            .unwrap_or(false);
        if due_meeting {
            let seats = {
                let firm = world.firms.get(handle).unwrap();
                apportion_seats(&firm.shares)
            };
            if let Some(firm) = world.firms.get_mut(handle) {
                firm.board.seats = seats;
                firm.board.next_meeting = Tick(firm.board.next_meeting.0 + 13);
            }
        }
        // Resolved votes are kept while they can still authorise an action, then dropped.
        if let Some(firm) = world.firms.get_mut(handle) {
            let now = world.tick.0;
            firm.board
                .pending_votes
                .retain(|vote| !vote.resolved || now < vote.deadline.0 + 26);
        }
        // Resolve votes whose deadline has arrived.
        let pending: Vec<BoardVote> = world
            .firms
            .get(handle)
            .map(|firm| firm.board.pending_votes.clone())
            .unwrap_or_default();
        for vote in pending {
            if vote.resolved || world.tick.0 < vote.deadline.0 {
                continue;
            }
            let passed = resolve_vote(world, handle, &vote);
            if let Some(firm) = world.firms.get_mut(handle)
                && let Some(stored) = firm
                    .board
                    .pending_votes
                    .iter_mut()
                    .find(|candidate| candidate.id == vote.id)
            {
                stored.resolved = true;
                stored.passed = passed;
            }
        }
    }
}

/// A proposal passes with three of five seats. NPC directors support solvency-preserving
/// proposals and reject transfers below fair value or insolvency-causing payouts.
fn resolve_vote(world: &World, firm: Handle, vote: &BoardVote) -> bool {
    let Some(entity) = world.firms.get(firm) else {
        return false;
    };
    let controller = entity.shares.controller();
    let mut yes = vote.yes as usize;
    let mut no = vote.no as usize;
    for seat in entity.board.seats.iter().flatten() {
        if Some(*seat) == controller {
            yes += 1;
            continue;
        }
        // Minority directors back proposals only when the firm stays solvent.
        let solvent = entity.book.total_equity() >= 0 && entity.book.cash() >= 0;
        if solvent && vote.subject != "conflict_transfer" {
            yes += 1;
        } else {
            no += 1;
        }
        if yes >= 3 || no >= 3 {
            break;
        }
    }
    // Tie is the status quo, which means the proposal does not pass.
    yes > no && yes >= 3
}

/// True when the firm's controller holds at least three of the five seats. Board authority is
/// required for large issuance and for mergers.
pub fn controller_has_board(world: &World, firm: Handle) -> bool {
    let Some(entity) = world.firms.get(firm) else {
        return false;
    };
    let Some(controller) = entity.shares.controller() else {
        return false;
    };
    entity.board.seats_held(controller) >= 3
}

/// Large actions (big capex, debt above the leverage limit, large issuance, merger) need board
/// authority. A widely held firm has no controller to seat a majority, so v0.1 lets its
/// management act; a controlled firm needs three seats held by its controller.
pub fn large_action_authorised(world: &World, firm: Handle) -> bool {
    let Some(entity) = world.firms.get(firm) else {
        return false;
    };
    // A board vote the directors passed in the last thirteen weeks also authorises it: the
    // rules let a holder without a seat majority win the other directors' support.
    let supported = entity.board.pending_votes.iter().any(|vote| {
        vote.resolved
            && vote.passed
            && vote.subject != "conflict_transfer"
            && world.tick.0 < vote.deadline.0 + 13
    });
    supported
        || match entity.shares.controller() {
            Some(controller) => entity.board.seats_held(controller) >= 3,
            None => true,
        }
}

/// Whether an actor may issue operating commands for a firm.
pub fn can_operate(world: &World, firm: Handle, actor: HolderId) -> bool {
    let Some(entity) = world.firms.get(firm) else {
        return false;
    };
    if entity.shares.controller() == Some(actor) {
        return true;
    }
    match (&entity.board.ceo, actor) {
        (Some(CeoRef::Investor), HolderId::Investor) => true,
        (Some(CeoRef::Manager(_)), HolderId::Investor) => false,
        _ => false,
    }
}

/// Board approval needed for debt above 60 percent of tangible assets or a single capex above
/// 25 percent of total assets.
pub fn approval_required(world: &World, firm: Handle, debt_after: i64, capex: i64) -> bool {
    let Some(entity) = world.firms.get(firm) else {
        return true;
    };
    let tangible = entity.book.net_tangible_assets().max(1);
    let assets = entity.book.total_assets().max(1);
    debt_after * 100 > tangible * 60 || capex * 100 > assets * 25
}

pub fn queue_vote(firm: &mut Firm, subject: &str, deadline: Tick) -> u32 {
    let id = firm
        .board
        .pending_votes
        .iter()
        .map(|vote| vote.id)
        .max()
        .unwrap_or(0)
        + 1;
    firm.board.pending_votes.push(BoardVote {
        id,
        subject: subject.to_owned(),
        deadline,
        yes: 0,
        no: 0,
        resolved: false,
        passed: false,
    });
    id
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn book(parts: &[(HolderId, i64)]) -> ShareBook {
        let mut holders = BTreeMap::new();
        for (holder, qty) in parts {
            holders.insert(
                *holder,
                crate::state::ShareLot {
                    qty: *qty,
                    cost_cents: 0,
                },
            );
        }
        ShareBook::new(holders)
    }

    #[test]
    fn five_seats_follow_voting_share() {
        let shares = book(&[(HolderId::Investor, 600), (HolderId::Outside(1), 400)]);
        let seats = apportion_seats(&shares);
        let investor = seats
            .iter()
            .filter(|seat| **seat == Some(HolderId::Investor))
            .count();
        let outsider = seats
            .iter()
            .filter(|seat| **seat == Some(HolderId::Outside(1)))
            .count();
        assert_eq!(investor + outsider, 5);
        assert_eq!(investor, 3);
        assert_eq!(outsider, 2);
    }

    #[test]
    fn ties_are_the_status_quo() {
        let shares = book(&[(HolderId::Investor, 500), (HolderId::Outside(1), 500)]);
        let seats = apportion_seats(&shares);
        // 2.5 seats each: largest remainder gives one side three seats, never four.
        let counts = [
            seats
                .iter()
                .filter(|s| **s == Some(HolderId::Investor))
                .count(),
            seats
                .iter()
                .filter(|s| **s == Some(HolderId::Outside(1)))
                .count(),
        ];
        assert_eq!(counts.iter().sum::<usize>(), 5);
        assert!(counts.contains(&2));
    }
}
