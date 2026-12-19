//! The Next Move advisor: read-only, deterministic, capped at three cards and ranked
//! Urgent -> Fix Leak -> Grow -> Compete across the states a player reaches.

use cw_core::calendar::Tick;
use cw_core::ids::Handle;
use cw_core::ledger::{Account, Txn};
use cw_session::next_actions::{MAX_CARDS, next_actions};
use cw_session::{ScenarioConfig, Session};
use cw_sim::commands::CommandIntent;
use cw_sim::state::{RaidCampaign, ScenarioKind, ScenarioMode};

fn session() -> Session {
    Session::create(ScenarioConfig {
        seed: 71,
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

fn primary(s: &Session) -> Handle {
    s.world.investor.primary_group.unwrap()
}

fn rival(s: &Session, me: Handle) -> Handle {
    s.world
        .firms
        .iter()
        .map(|(h, _)| h)
        .find(|h| *h != me && !cw_sim::economy::events_engine::player_side(&s.world, *h))
        .unwrap()
}

fn one_block(s: &mut Session, me: Handle) -> (u8, u8) {
    let plants = s.world.firm(me).unwrap().facilities.clone();
    for (i, handle) in plants.iter().enumerate() {
        if i > 0 {
            s.world.facilities.remove(*handle);
        }
    }
    s.world.firms.get_mut(me).unwrap().facilities.truncate(1);
    let plant = s.world.facilities.get_mut(plants[0]).unwrap();
    plant.blocks = 1;
    plant.started = Tick(0);
    let industry = cw_sim::economy::sectors::recipe_industry(&s.dataset, plant.recipe);
    (plant.region, industry)
}

fn rank(priority: &str) -> u8 {
    match priority {
        "urgent" => 0,
        "fix_leak" => 1,
        "grow" => 2,
        "compete" => 3,
        other => panic!("unknown priority {other}"),
    }
}

#[test]
fn a_brand_new_founder_gets_valid_deterministic_cards_and_reads_change_nothing() {
    let mut s = session();
    let me = primary(&s);
    s.advance(3);
    s.dismiss_pause();
    let revision = s.revision();
    let hash = s.canonical_hash();
    let cash = s.world.firm(me).unwrap().book.cash();
    let first = next_actions(&s.world, &s.dataset, me.0);
    let again = next_actions(&s.world, &s.dataset, me.0);
    assert_eq!(first, again, "same world, same cards");
    assert!(first.cards.len() <= MAX_CARDS);
    assert_eq!(s.revision(), revision);
    assert_eq!(s.canonical_hash(), hash);
    assert_eq!(s.world.firm(me).unwrap().book.cash(), cash);
    if first.cards.is_empty() {
        assert!(first.quiet);
        assert!(first.quiet_text.contains("on track"));
        assert_eq!(first.advance_weeks, 4);
        assert_eq!(first.growth_page, "openings");
    } else {
        assert!(!first.quiet && first.quiet_text.is_empty());
        for card in &first.cards {
            assert!(!card.headline.is_empty() && !card.why.is_empty());
            assert!(!card.page.is_empty() && !card.action_label.is_empty());
            for command in &card.commands {
                let _: CommandIntent =
                    serde_json::from_str(command).expect("a valid command intent");
            }
        }
        assert!(
            first
                .cards
                .windows(2)
                .all(|pair| rank(&pair[0].priority) <= rank(&pair[1].priority)),
            "cards are ranked"
        );
    }
}

#[test]
fn a_losing_company_sees_a_fix_leak_first_with_a_ready_command() {
    let mut s = session();
    let me = primary(&s);
    for (low, intent) in [
        CommandIntent::SetResearchBudget {
            firm: me,
            amount_cents: 6_000_000,
        },
        CommandIntent::SetMarketingBudget {
            firm: me,
            amount_cents: 3_000_000,
        },
        CommandIntent::SetTrainingBudget {
            firm: me,
            amount_cents: 2_500_000,
        },
    ]
    .into_iter()
    .enumerate()
    {
        let envelope = cw_sim::commands::CommandEnvelope {
            command_id_high: 0xCF0,
            command_id_low: low as u64,
            actor: cw_sim::commands::INVESTOR_ACTOR,
            expected_revision: s.revision(),
            submitted_tick: s.world.tick.0,
            intent,
        };
        s.submit(envelope).unwrap();
    }
    s.advance(5);
    s.dismiss_pause();
    let actions = next_actions(&s.world, &s.dataset, me.0);
    assert!(!actions.cards.is_empty() && actions.cards.len() <= MAX_CARDS);
    assert_eq!(actions.cards[0].priority, "fix_leak");
    assert!(actions.cards[0].impact_cents > 0);
    assert!(!actions.cards[0].commands.is_empty());
    assert!(
        actions
            .cards
            .windows(2)
            .all(|pair| rank(&pair[0].priority) <= rank(&pair[1].priority))
    );
}

#[test]
fn a_profitable_cash_rich_company_is_grown_or_reassured_not_nagged() {
    let mut s = session();
    let me = primary(&s);
    s.advance(30);
    let float = 10_000_000_000_000i64;
    let tick = s.world.tick;
    s.world
        .firms
        .get_mut(me)
        .unwrap()
        .book
        .commit(
            tick,
            Txn::new().debit(Account::Cash, float, "float").credit(
                Account::ShareCapital,
                float,
                "float",
            ),
        )
        .unwrap();
    s.world.raids.campaigns.clear();
    let actions = next_actions(&s.world, &s.dataset, me.0);
    assert!(actions.cards.len() <= MAX_CARDS);
    assert!(
        actions
            .cards
            .iter()
            .all(|c| c.priority == "grow" || c.priority == "compete"),
        "healthy profitable company gets growth cards, not warnings"
    );
    if actions.cards.is_empty() {
        assert!(actions.quiet && !actions.quiet_text.is_empty());
    }
}

#[test]
fn an_announced_raid_on_the_player_is_urgent_and_opens_raids() {
    let mut s = session();
    let me = primary(&s);
    let (region, industry) = one_block(&mut s, me);
    s.world.tick = Tick(40);
    s.world.raids.campaigns.clear();
    s.world.raids.campaigns.push(RaidCampaign {
        attacker: rival(&s, me),
        defender: me,
        region,
        industry,
        budget_cents: 5_000_000,
        announced: 39,
        resolves: 43,
    });
    let actions = next_actions(&s.world, &s.dataset, me.0);
    assert!(!actions.cards.is_empty());
    let card = &actions.cards[0];
    assert_eq!(card.priority, "urgent");
    assert!(card.key.starts_with("raid_warning_"));
    assert_eq!(card.page, "raids");
    assert_eq!(card.impact_kind, "at_stake");
    assert!(card.impact_cents > 0);
    assert!(card.why.contains("3 weeks"));
    assert!(card.commands.is_empty(), "never mutates silently");
}

#[test]
fn a_company_in_default_grace_gets_an_urgent_solvency_card() {
    let mut s = session();
    let me = primary(&s);
    s.world
        .firms
        .get_mut(me)
        .unwrap()
        .book
        .commit(
            s.world.tick,
            Txn::new().credit(Account::Cash, 90_000_000, "drain").debit(
                Account::OperatingExpense,
                90_000_000,
                "drain",
            ),
        )
        .unwrap();
    cw_sim::economy::insolvency::defer_expense(
        &mut s.world,
        me,
        1_000_000,
        Account::Wages,
        "unpaid",
    );
    let actions = next_actions(&s.world, &s.dataset, me.0);
    assert!(!actions.cards.is_empty());
    let card = &actions.cards[0];
    assert_eq!(card.priority, "urgent");
    assert_eq!(card.key, "solvency");
    assert_eq!(card.page, "finance");
    assert!(card.why.contains("grace"));
}
