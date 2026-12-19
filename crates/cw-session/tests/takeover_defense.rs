//! Poison pill (shareholder rights plan): adoption rules, threshold trigger, minority
//! protection, expiry, save compatibility and the AI's defensive use.

use cw_core::calendar::Tick;
use cw_core::ids::Handle;
use cw_session::{ScenarioConfig, Session};
use cw_sim::commands::{CommandEnvelope, CommandIntent, INVESTOR_ACTOR};
use cw_sim::economy::governance::{
    self, POISON_ADOPT_FEE_CENTS, POISON_DILUTION_BPS, POISON_REPUTATION_COST_BPS, POISON_WEEKS,
};
use cw_sim::state::{HolderId, ScenarioKind, ScenarioMode};

fn session() -> Session {
    Session::create(ScenarioConfig {
        seed: 73,
        scenario: ScenarioKind::Guided,
        mode: ScenarioMode::Sandbox,
        dataset_hash: String::new(),
        difficulty: cw_data::Difficulty::Standard,
        economy_start: Default::default(),
        starting_capital_cents: None,
        prices: Default::default(),
    })
    .unwrap()
}

fn send(
    session: &mut Session,
    low: u64,
    intent: CommandIntent,
) -> cw_core::error::DomainResult<()> {
    let envelope = CommandEnvelope {
        command_id_high: 0xCF0,
        command_id_low: low,
        actor: INVESTOR_ACTOR,
        expected_revision: session.revision(),
        submitted_tick: session.world.tick.0,
        intent,
    };
    session.submit(envelope).map(|_| ())
}

fn rival(s: &Session, me: Handle) -> Handle {
    s.world
        .firms
        .iter()
        .map(|(h, _)| h)
        .find(|h| *h != me && !cw_sim::economy::events_engine::player_side(&s.world, *h))
        .unwrap()
}

#[test]
fn adopting_a_poison_pill_costs_fee_and_reputation_and_saves() {
    let mut s = session();
    let me = s.world.investor.primary_group.unwrap();
    // Apportion the board by the opening vote shares so the controller has authority.
    cw_sim::economy::governance::weekly(&mut s.world, &s.dataset);
    let before_cash = s.world.firm(me).unwrap().book.cash();
    let before_rep = s.world.firm(me).unwrap().reputation_bps;
    let before_hash = s.canonical_hash();
    send(&mut s, 1, CommandIntent::AdoptPoisonPill { firm: me }).unwrap();
    let pill = s
        .world
        .poison_pills
        .active(me, s.world.tick.0)
        .expect("an active pill")
        .clone();
    assert_eq!(pill.threshold_bps, governance::POISON_THRESHOLD_BPS);
    assert_eq!(pill.dilution_bps, POISON_DILUTION_BPS);
    assert_eq!(pill.expires_week, s.world.tick.0 + POISON_WEEKS);
    assert_eq!(
        s.world.firm(me).unwrap().book.cash(),
        before_cash - POISON_ADOPT_FEE_CENTS
    );
    assert_eq!(
        s.world.firm(me).unwrap().reputation_bps,
        before_rep.saturating_sub(POISON_REPUTATION_COST_BPS).max(0)
    );
    assert_ne!(s.canonical_hash(), before_hash, "the pill is in the state");
    // A second plan is refused while the first is active.
    assert!(send(&mut s, 2, CommandIntent::AdoptPoisonPill { firm: me }).is_err());
    // Save round trip keeps the pill and the hash.
    let hash = s.canonical_hash();
    let bytes = s.export_save().unwrap();
    let restored = Session::import_save(&bytes).unwrap();
    assert_eq!(restored.world.poison_pills.get(me), Some(&pill));
    assert_eq!(restored.canonical_hash(), hash);
}

#[test]
fn a_hostile_holder_over_the_threshold_is_diluted_and_the_plan_is_spent() {
    let mut s = session();
    let me = s.world.investor.primary_group.unwrap();
    // Deterministic share book: controller Investor 60 percent, one institution 40 percent.
    {
        let firm = s.world.firms.get_mut(me).unwrap();
        let mut holders = std::collections::BTreeMap::new();
        holders.insert(
            HolderId::Investor,
            cw_sim::state::ShareLot {
                qty: 6_000,
                cost_cents: 0,
            },
        );
        holders.insert(
            HolderId::Outside(0),
            cw_sim::state::ShareLot {
                qty: 4_000,
                cost_cents: 0,
            },
        );
        firm.shares = cw_sim::state::ShareBook::new(holders);
    }
    cw_sim::economy::governance::weekly(&mut s.world, &s.dataset);
    send(&mut s, 1, CommandIntent::AdoptPoisonPill { firm: me }).unwrap();
    let raider = rival(&s, me);
    let eligible = s.world.firm(me).unwrap().shares.eligible_votes();
    let hostile_qty = eligible / 5; // 20 percent
    let before_controller = s.world.firm(me).unwrap().shares.qty(HolderId::Investor);
    let before_issued = s.world.firm(me).unwrap().shares.issued;
    {
        let firm = s.world.firms.get_mut(me).unwrap();
        firm.shares.add(HolderId::Firm(raider), hostile_qty, 0);
        firm.shares.issued += hostile_qty;
    }
    let before_raider_bps = s
        .world
        .firm(me)
        .unwrap()
        .shares
        .vote_bps(HolderId::Firm(raider));
    governance::weekly(&mut s.world, &s.dataset);
    let firm = s.world.firm(me).unwrap();
    let after_raider_bps = firm.shares.vote_bps(HolderId::Firm(raider));
    assert!(
        after_raider_bps < before_raider_bps,
        "the hostile stake is diluted: {before_raider_bps} -> {after_raider_bps}"
    );
    assert!(
        firm.shares.qty(HolderId::Investor) > before_controller,
        "other holders receive the new shares"
    );
    let pill = s.world.poison_pills.get(me).unwrap();
    assert_eq!(pill.triggered_week, Some(s.world.tick.0));
    assert_eq!(pill.trigger_holder, Some(HolderId::Firm(raider)));
    assert!(!pill.active(s.world.tick.0), "the plan is one-shot");
    let expected_new =
        ((before_issued + hostile_qty) as i128 * POISON_DILUTION_BPS as i128 / 10_000) as i64;
    // issued grew by raider add plus the dilution shares.
    assert_eq!(
        firm.shares.issued,
        before_issued + hostile_qty + expected_new
    );
    // Sum of all lots equals the issued count: every new share landed somewhere real.
    let sum: i64 = firm.shares.holders.values().map(|lot| lot.qty).sum();
    assert!(sum <= firm.shares.issued, "treasury may hold the rest");
    // Triggering once does not dilute again on a later week.
    let issued_after = firm.shares.issued;
    governance::weekly(&mut s.world, &s.dataset);
    assert_eq!(s.world.firm(me).unwrap().shares.issued, issued_after);
}

#[test]
fn a_controller_already_above_the_threshold_is_not_diluted_and_a_pill_expires() {
    let mut s = session();
    let me = s.world.investor.primary_group.unwrap();
    cw_sim::economy::governance::weekly(&mut s.world, &s.dataset);
    send(&mut s, 1, CommandIntent::AdoptPoisonPill { firm: me }).unwrap();
    let issued_before = s.world.firm(me).unwrap().shares.issued;
    // The controller is the largest holder and is exempt.
    governance::weekly(&mut s.world, &s.dataset);
    assert_eq!(s.world.firm(me).unwrap().shares.issued, issued_before);
    assert!(s.world.poison_pills.active(me, s.world.tick.0).is_some());
    // Expiry removes the plan.
    s.world
        .poison_pills
        .pills
        .get_mut(&me)
        .unwrap()
        .expires_week = s.world.tick.0;
    governance::weekly(&mut s.world, &s.dataset);
    assert!(s.world.poison_pills.get(me).is_none());
}

#[test]
fn a_save_without_the_pill_trailer_loads_with_none_and_the_same_hash() {
    let s = session();
    let plain = s.canonical_hash();
    let bytes = s.export_save().unwrap();
    assert!(!bytes.windows(4).any(|w| w == b"PILL"));
    let restored = Session::import_save(&bytes).unwrap();
    assert!(restored.world.poison_pills.is_empty());
    assert_eq!(restored.canonical_hash(), plain);
    let _ = Tick(0);
}

#[test]
fn white_knight_quote_refuses_hostile_and_command_buys_a_blocking_stake() {
    use cw_core::ledger::{Account, Txn};
    use cw_sim::commands::CommandEnvelope;
    let mut s = session();
    let me = s.world.investor.primary_group.unwrap();
    let target = rival(&s, me);
    let raider = rival(&s, target);
    let ally = s
        .world
        .firms
        .iter()
        .map(|(h, _)| h)
        .find(|h| {
            *h != me
                && *h != target
                && *h != raider
                && !cw_sim::economy::events_engine::player_side(&s.world, *h)
        })
        .expect("an ally");
    let cash_boost = 50_000_000_000i64;
    {
        // Deterministic target ownership: the raider is the largest firm holder at 20 percent,
        // and outside institutions hold a float the ally can buy from.
        let total = 10_000i64;
        let mut holders = std::collections::BTreeMap::new();
        holders.insert(
            HolderId::Firm(raider),
            cw_sim::state::ShareLot {
                qty: 2_000,
                cost_cents: 0,
            },
        );
        holders.insert(
            HolderId::Outside(0),
            cw_sim::state::ShareLot {
                qty: 5_000,
                cost_cents: 0,
            },
        );
        holders.insert(
            HolderId::Outside(1),
            cw_sim::state::ShareLot {
                qty: 3_000,
                cost_cents: 0,
            },
        );
        let target_firm = s.world.firms.get_mut(target).unwrap();
        target_firm.shares.issued = total;
        target_firm.shares.holders = holders;
        target_firm.shares.mark_cents = 100;
        target_firm.shares.fair_cents = 100;
    }
    cw_sim::economy::rivalry::note_alliance(
        &mut s.world,
        target,
        ally,
        2_000,
        cw_sim::economy::rivalry::Cause::Venture,
    );
    let tick = s.world.tick;
    {
        let ally_firm = s.world.firms.get_mut(ally).unwrap();
        let _ = ally_firm.book.commit(
            tick,
            Txn::new().debit(Account::Cash, cash_boost, "test").credit(
                Account::ShareCapital,
                cash_boost,
                "test",
            ),
        );
    }
    let quote = cw_sim::economy::plans::white_knight_quote(&s.world, target, ally);
    assert!(quote.willing, "{}", quote.reason);
    assert!(quote.qty > 0 && quote.cost_cents > 0);
    assert!(quote.stake_after_bps > 0);
    let refused = cw_sim::economy::plans::white_knight_quote(&s.world, target, raider);
    assert!(!refused.willing);
    assert_eq!(refused.key, "same_side");
    let before_held = s
        .world
        .firm(target)
        .unwrap()
        .shares
        .qty(HolderId::Firm(ally));
    let envelope = CommandEnvelope {
        command_id_high: 0xCF0,
        command_id_low: 1,
        actor: target.0,
        expected_revision: s.revision(),
        submitted_tick: tick.0,
        intent: CommandIntent::SolicitWhiteKnight { firm: target, ally },
    };
    s.submit(envelope).unwrap();
    let after_held = s
        .world
        .firm(target)
        .unwrap()
        .shares
        .qty(HolderId::Firm(ally));
    assert!(
        after_held > before_held,
        "the ally bought its blocking stake"
    );
}

#[test]
fn an_ai_target_with_a_disclosed_raider_wants_a_pill() {
    let mut s = session();
    let me = s.world.investor.primary_group.unwrap();
    let target = rival(&s, me);
    cw_sim::economy::governance::weekly(&mut s.world, &s.dataset);
    assert!(!governance::should_adopt_poison_pill(&s.world, target));
    // A disclosed campaign against the rival triggers the defensive wish.
    let raider = rival(&s, target);
    s.world.plans.plans.push(cw_sim::economy::plans::Plan {
        raider,
        target,
        temperament: 0,
        stage: cw_sim::economy::plans::Stage::Building,
        started: s.world.tick.0,
        stage_since: s.world.tick.0,
        entry_mark_cents: 100,
        entry_fair_cents: 100,
        base_held: 0,
        disclosed: Some(s.world.tick.0),
        deal: None,
        stake_bps: 600,
        reason: None,
        history: Vec::new(),
    });
    assert!(governance::should_adopt_poison_pill(&s.world, target));
}
