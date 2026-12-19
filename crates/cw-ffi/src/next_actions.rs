//! The Next Move advisor across the boundary: up to three prioritized cards for "what now?".

use cw_session::next_actions::{self, NextActionCard, NextActions};

use crate::brief::{target_dto, BriefTargetDto};
use crate::SessionHandle;

#[derive(Clone, uniffi::Record)]
pub struct NextActionCardDto {
    /// urgent, fix_leak, grow or compete.
    pub priority: String,
    pub key: String,
    pub headline: String,
    pub why: String,
    pub impact_cents: i64,
    /// week, at_stake, or empty.
    pub impact_kind: String,
    /// Deep-link page: overview, openings, finance, raids, freight, people, career.
    pub page: String,
    pub action_label: String,
    pub target: BriefTargetDto,
    /// Command intents as JSON; the card never sends them on its own.
    pub commands: Vec<String>,
}

#[derive(Clone, uniffi::Record)]
pub struct NextActionsDto {
    pub week: u32,
    pub cards: Vec<NextActionCardDto>,
    pub quiet: bool,
    pub quiet_text: String,
    pub advance_weeks: u32,
    pub growth_page: String,
}

fn card_dto(c: NextActionCard) -> NextActionCardDto {
    NextActionCardDto {
        priority: c.priority,
        key: c.key,
        headline: c.headline,
        why: c.why,
        impact_cents: c.impact_cents,
        impact_kind: c.impact_kind,
        page: c.page,
        action_label: c.action_label,
        target: target_dto(c.target),
        commands: c.commands,
    }
}

fn actions_dto(a: NextActions) -> NextActionsDto {
    NextActionsDto {
        week: a.week,
        cards: a.cards.into_iter().map(card_dto).collect(),
        quiet: a.quiet,
        quiet_text: a.quiet_text,
        advance_weeks: a.advance_weeks,
        growth_page: a.growth_page,
    }
}

#[uniffi::export]
impl SessionHandle {
    /// The prioritized next moves for a company: up to three cards, or a quiet
    /// reassurance with ways to advance and grow. Read only.
    pub fn next_actions(&self, firm: u64) -> NextActionsDto {
        let session = self.lock();
        actions_dto(next_actions::next_actions(
            &session.world,
            &session.dataset,
            firm,
        ))
    }
}

#[cfg(test)]
mod tests {
    use crate::NewGameDto;

    #[test]
    fn next_actions_cross_the_boundary_and_change_nothing() {
        let career = crate::SessionHandle::start(NewGameDto {
            seed: 9,
            scenario_id: "great-lakes-2000".to_owned(),
            guided: true,
            five_year: false,
            difficulty: "standard".to_owned(),
            economy: "historic".to_owned(),
            starting_capital_cents: None,
            price_path: String::new(),
            timeline: String::new(),
            chief_name: String::new(),
            chief_portrait: String::new(),
            chief_temperament: String::new(),
        })
        .unwrap();
        for _ in 0..4 {
            career.advance(4);
            career.dismiss_pause();
        }
        let firm = career.overview().primary_firm.unwrap();
        let before = career.canonical_hash();
        let revision = career.revision();
        let actions = career.next_actions(firm);
        assert!(actions.cards.len() <= 3);
        assert_eq!(actions.week, career.overview().tick);
        if actions.cards.is_empty() {
            assert!(actions.quiet && !actions.quiet_text.is_empty());
        } else {
            assert!(!actions.quiet && actions.quiet_text.is_empty());
        }
        let again = career.next_actions(firm);
        assert_eq!(actions.cards.len(), again.cards.len());
        assert_eq!(before, career.canonical_hash());
        assert_eq!(revision, career.revision());
        assert!(
            career
                .next_actions(u64::MAX)
                .cards
                .is_empty()
        );
    }
}
