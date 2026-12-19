//! The Next Move advisor: the single prioritized answer to "what should I do now?".
//!
//! Read only. It merges the signals the game already computes (raid warnings, solvency,
//! the weekly brief's suggested moves, the CFO's reasons and idle cash) into at most three
//! cards, ranked Urgent -> Fix Leak -> Grow -> Compete. Every card carries a plain-English
//! headline, a one-sentence why, an estimated impact, a deep-link page and ready-made
//! commands. Nothing is ever sent on the player's behalf: the interface opens the matching
//! dialog already filled in.

use cw_core::ids::Handle;
use cw_data::Dataset;
use cw_sim::state::{FirmStatus, World};

use crate::brief::MoveTarget;

/// Most cards shown at once.
pub const MAX_CARDS: usize = 3;
/// A company must hold this many weeks of running costs before cash is called idle.
const IDLE_CASH_WEEKS: i64 = 12;
/// ... and at least this much cash, in cents, for idle cash to be worth a card.
const IDLE_CASH_FLOOR_CENTS: i64 = 2_000_000;
/// Weeks the quiet card suggests advancing.
const QUIET_ADVANCE_WEEKS: u32 = 4;

/// One prioritized thing the player can do now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NextActionCard {
    /// urgent, fix_leak, grow or compete.
    pub priority: String,
    pub key: String,
    pub headline: String,
    pub why: String,
    /// Estimated effect in cents: profit each week, or money at stake for a raid warning.
    pub impact_cents: i64,
    /// week, at_stake, or empty when there is no single figure.
    pub impact_kind: String,
    /// The deep-link page: overview, openings, finance, raids, freight, people, career.
    pub page: String,
    pub action_label: String,
    pub target: MoveTarget,
    /// Command intents as JSON. Never sent until the player confirms in the dialog.
    pub commands: Vec<String>,
}

/// The advisor's read for one company at one tick.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NextActions {
    pub week: u32,
    pub cards: Vec<NextActionCard>,
    /// True when nothing needs the player and the running is healthy.
    pub quiet: bool,
    pub quiet_text: String,
    /// Weeks the quiet card's Advance button should step.
    pub advance_weeks: u32,
    pub growth_page: String,
}

fn priority_rank(priority: &str) -> u8 {
    match priority {
        "urgent" => 0,
        "fix_leak" => 1,
        "grow" => 2,
        "compete" => 3,
        _ => 4,
    }
}

fn move_priority(key: &str) -> &'static str {
    if key.starts_with("cfo_") || matches!(key, "losing" | "price_up" | "price_down" | "production")
    {
        "fix_leak"
    } else if key == "raid" {
        "compete"
    } else {
        "grow"
    }
}

fn move_page(key: &str) -> &'static str {
    match key {
        "build" => "openings",
        "lane" => "freight",
        "raid" => "raids",
        "hire" => "people",
        _ => "overview",
    }
}

fn money(world: &World, dataset: &Dataset, firm: Handle, cents: i64) -> String {
    crate::paper::money(world, dataset, firm, cents)
}

fn blocks(n: u8) -> String {
    format!("{} block{}", n, if n == 1 { "" } else { "s" })
}

/// The advisor for a company. Deterministic and pure in the world: same input, same cards.
pub fn next_actions(world: &World, dataset: &Dataset, firm: u64) -> NextActions {
    let handle = Handle(firm);
    let Some(entity) = world.firms.get(handle) else {
        return NextActions::default();
    };
    let mut cards: Vec<NextActionCard> = Vec::new();

    // Urgent: a raid has been announced against one of the player's divisions.
    for view in crate::campaigns(world, dataset) {
        if view.role != crate::dto::CampaignRole::AgainstPlayer || view.blocks_at_stake == 0 {
            continue;
        }
        let weeks = view.weeks_left;
        let division_blocks = format!(
            "{} block{}",
            view.division_blocks,
            if view.division_blocks == 1 { "" } else { "s" }
        );
        cards.push(NextActionCard {
            priority: "urgent".to_owned(),
            key: format!(
                "raid_warning_{}_{}_{}",
                view.attacker, view.region, view.industry
            ),
            headline: format!(
                "Defend {} {} from {}",
                view.region_name, view.industry_name, view.attacker_name
            ),
            why: format!(
                "{} announced a raid decided in {} week{}: at stake is {} of your {division_blocks}. Their chance today is {}.{:02} percent; open Raids to raise defence.",
                view.attacker_name,
                weeks,
                if weeks == 1 { "" } else { "s" },
                blocks(view.blocks_at_stake),
                view.chance_bps.max(0) / 100,
                view.chance_bps.max(0) % 100
            ),
            impact_cents: view.attack_cents,
            impact_kind: "at_stake".to_owned(),
            page: "raids".to_owned(),
            action_label: "Open Raids".to_owned(),
            target: MoveTarget::default(),
            commands: Vec::new(),
        });
    }

    // Urgent: a missed payment and the grace clock is running.
    if matches!(
        entity.status,
        FirmStatus::PastDue { .. } | FirmStatus::Restructuring { .. }
    ) {
        cards.push(NextActionCard {
            priority: "urgent".to_owned(),
            key: "solvency".to_owned(),
            headline: "Restore solvency before grace ends".to_owned(),
            why: format!(
                "{} cannot meet a due payment. Sell unpledged stock, raise funded equity or negotiate before the four-week grace ends.",
                entity.name
            ),
            impact_cents: 0,
            impact_kind: String::new(),
            page: "finance".to_owned(),
            action_label: "Open Finance".to_owned(),
            target: MoveTarget::default(),
            commands: Vec::new(),
        });
    }

    // The brief already ranks the best fixes and growth moves against the engine's own quotes.
    let brief = crate::brief::weekly_brief(world, dataset, firm);
    let mut seen_commands: Vec<Vec<String>> = Vec::new();
    for mv in brief.moves {
        let priority = move_priority(&mv.key);
        let page = move_page(&mv.key);
        let impact = mv.weekly_gain_cents.max(0);
        seen_commands.push(mv.commands.clone());
        cards.push(NextActionCard {
            priority: priority.to_owned(),
            key: mv.key,
            headline: mv.headline,
            why: mv.detail,
            impact_cents: impact,
            impact_kind: if impact > 0 {
                "week".to_owned()
            } else {
                String::new()
            },
            page: page.to_owned(),
            action_label: mv.action_label,
            target: mv.target,
            commands: mv.commands,
        });
    }

    // The CFO also speaks while profitable (idle service capacity). Add any reason the brief
    // did not already carry.
    for advice in crate::cfo::advice(world, dataset, firm) {
        if seen_commands.contains(&advice.commands) {
            continue;
        }
        seen_commands.push(advice.commands.clone());
        cards.push(NextActionCard {
            priority: "fix_leak".to_owned(),
            key: format!("cfo_{}", advice.key),
            headline: advice.headline,
            why: advice.detail,
            impact_cents: advice.weekly_cents.max(0),
            impact_kind: "week".to_owned(),
            page: "overview".to_owned(),
            action_label: advice.action_label,
            target: MoveTarget {
                dialog: "cfo".to_owned(),
                ..Default::default()
            },
            commands: advice.commands,
        });
    }

    // Profitable and stacking cash with no growth move in sight: point at where demand is short.
    let has_grow = cards.iter().any(|c| c.priority == "grow");
    let weeks = entity.book.recent_weeks();
    if !has_grow && weeks.len() >= 4 {
        let count = weeks.len() as i64;
        let revenue: i64 = weeks.iter().map(|w| w.revenue).sum();
        let net: i64 = weeks.iter().map(|w| w.net_income).sum();
        let costs = (revenue - net).max(0) / count;
        let cash = entity.book.cash();
        if net > 0
            && costs > 0
            && cash
                > costs
                    .saturating_mul(IDLE_CASH_WEEKS)
                    .max(IDLE_CASH_FLOOR_CENTS)
        {
            let cover = cash / costs;
            cards.push(NextActionCard {
                priority: "grow".to_owned(),
                key: "idle_cash".to_owned(),
                headline: "Put idle cash to work".to_owned(),
                why: format!(
                    "You hold {} in cash, about {} weeks of running costs, while running at a profit. Open Openings to see where a new plant would pay back fastest.",
                    money(world, dataset, handle, cash),
                    cover
                ),
                impact_cents: 0,
                impact_kind: String::new(),
                page: "openings".to_owned(),
                action_label: "View Openings".to_owned(),
                target: MoveTarget::default(),
                commands: Vec::new(),
            });
        }
    }

    cards.sort_by(|a, b| {
        priority_rank(&a.priority)
            .cmp(&priority_rank(&b.priority))
            .then_with(|| b.impact_cents.cmp(&a.impact_cents))
            .then_with(|| a.key.cmp(&b.key))
    });
    cards.truncate(MAX_CARDS);

    let quiet = cards.is_empty();
    NextActions {
        week: world.tick.0,
        cards,
        quiet,
        quiet_text: if quiet {
            "Everything is on track. Advance a few weeks or inspect top growth openings.".to_owned()
        } else {
            String::new()
        },
        advance_weeks: QUIET_ADVANCE_WEEKS,
        growth_page: "openings".to_owned(),
    }
}
