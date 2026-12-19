//! The takeover defense dashboard: one read-only view of a company's voting control, cash
//! headroom, break-even takeover price, poison pill state and eligible white knights. Derived
//! from public state and the engine's own quotes; it never mutates the world.

use cw_core::ids::Handle;
use cw_data::Dataset;
use cw_sim::economy::{insolvency, plans};
use cw_sim::state::{HolderId, World};

use crate::dto::holder_name;
use crate::paper;

/// One thing a raider has done or could do against the company.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostileThreatView {
    /// stake or tender.
    pub kind: String,
    pub holder: String,
    pub holder_handle: u64,
    pub bps: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PoisonPillView {
    pub active: bool,
    pub adopted_week: u32,
    pub expires_week: u32,
    pub weeks_left: u32,
    pub threshold_bps: i32,
    pub dilution_bps: i32,
    pub triggered_week: Option<u32>,
    pub trigger_holder: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WhiteKnightAlly {
    pub firm: u64,
    pub name: String,
    pub cash_cents: i64,
    pub headroom_cents: i64,
    pub willing: bool,
    pub reason: String,
    pub qty: i64,
    pub limit_cents: i64,
    pub cost_cents: i64,
    pub stake_after_bps: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TakeoverDefenseView {
    pub firm: u64,
    pub firm_name: String,
    pub voting_control_bps: i32,
    pub controller: String,
    pub defender_cash_cents: i64,
    pub cash_headroom_cents: i64,
    /// Price per share a raider would need to offer to take control: the higher of the mark and
    /// fair value plus a twenty percent control premium.
    pub break_even_takeover_cents: i64,
    pub pill: Option<PoisonPillView>,
    pub threat: Option<HostileThreatView>,
    pub allies: Vec<WhiteKnightAlly>,
}

pub fn defense_view(world: &World, _dataset: &Dataset, firm: u64) -> Option<TakeoverDefenseView> {
    let handle = Handle(firm);
    let entity = world.firms.get(handle)?;
    let controller = entity.shares.controller();
    let voting_control_bps = controller
        .map(|holder| entity.shares.vote_bps(holder))
        .unwrap_or_else(|| entity.shares.vote_bps(HolderId::Investor));
    let controller_name = controller
        .map(|holder| holder_name(world, holder))
        .unwrap_or_else(|| "No single controller".to_owned());
    let cash = entity.book.cash();
    let outflow = insolvency::mandatory_weekly_outflow(world, handle);
    let cash_headroom = (cash - outflow.saturating_mul(4)).max(0);
    let reference = entity
        .shares
        .mark_cents
        .max(entity.shares.fair_cents)
        .max(1);
    let break_even_takeover_cents = reference.saturating_add(reference / 5);

    let pill = world.poison_pills.get(handle).map(|pill| PoisonPillView {
        active: pill.active(world.tick.0),
        adopted_week: pill.adopted_week,
        expires_week: pill.expires_week,
        weeks_left: pill.weeks_left(world.tick.0),
        threshold_bps: pill.threshold_bps,
        dilution_bps: pill.dilution_bps,
        triggered_week: pill.triggered_week,
        trigger_holder: pill
            .trigger_holder
            .map(|holder| holder_name(world, holder))
            .unwrap_or_default(),
    });

    let stake = plans::hostile_stake(world, handle);
    let tender = world
        .deals
        .iter()
        .find(|(_, deal)| deal.target == handle && deal.hostile && !deal.state.terminal());
    let threat = if let Some((holder, bps)) = stake {
        Some(HostileThreatView {
            kind: if tender.is_some() { "tender" } else { "stake" }.to_owned(),
            holder: holder_name(world, holder),
            holder_handle: match holder {
                HolderId::Firm(h) => h.0,
                _ => 0,
            },
            bps,
        })
    } else {
        tender.map(|(_, deal)| HostileThreatView {
            kind: "tender".to_owned(),
            holder: paper::firm_name(world, deal.buyer).unwrap_or_default(),
            holder_handle: deal.buyer.0,
            bps: entity.shares.vote_bps(HolderId::Firm(deal.buyer)),
        })
    };

    let mut allies: Vec<WhiteKnightAlly> = world
        .firms
        .iter()
        .filter(|(other, candidate)| {
            *other != handle && candidate.operative() && candidate.status.can_trade()
        })
        .map(|(other, candidate)| {
            let quote = plans::white_knight_quote(world, handle, other);
            let outflow = insolvency::mandatory_weekly_outflow(world, other);
            WhiteKnightAlly {
                firm: other.0,
                name: candidate.name.clone(),
                cash_cents: candidate.book.cash(),
                headroom_cents: (candidate.book.cash() - outflow.saturating_mul(4)).max(0),
                willing: quote.willing,
                reason: quote.reason,
                qty: quote.qty,
                limit_cents: quote.limit_cents,
                cost_cents: quote.cost_cents,
                stake_after_bps: quote.stake_after_bps,
            }
        })
        .collect();
    allies.sort_by(|a, b| {
        b.willing
            .cmp(&a.willing)
            .then_with(|| b.headroom_cents.cmp(&a.headroom_cents))
            .then_with(|| a.firm.cmp(&b.firm))
    });
    allies.truncate(6);

    Some(TakeoverDefenseView {
        firm,
        firm_name: entity.name.clone(),
        voting_control_bps,
        controller: controller_name,
        defender_cash_cents: cash,
        cash_headroom_cents: cash_headroom,
        break_even_takeover_cents,
        pill,
        threat,
        allies,
    })
}
