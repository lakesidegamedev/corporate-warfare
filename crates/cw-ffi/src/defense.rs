//! Takeover defense dashboard across the boundary.

use cw_session::defense::{
    self, HostileThreatView, PoisonPillView, TakeoverDefenseView, WhiteKnightAlly,
};

use crate::SessionHandle;

#[derive(Clone, uniffi::Record)]
pub struct HostileThreatDto {
    pub kind: String,
    pub holder: String,
    pub holder_handle: u64,
    pub bps: i32,
}

#[derive(Clone, uniffi::Record)]
pub struct PoisonPillDto {
    pub active: bool,
    pub adopted_week: u32,
    pub expires_week: u32,
    pub weeks_left: u32,
    pub threshold_bps: i32,
    pub dilution_bps: i32,
    pub triggered_week: Option<u32>,
    pub trigger_holder: String,
}

#[derive(Clone, uniffi::Record)]
pub struct WhiteKnightAllyDto {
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

#[derive(Clone, uniffi::Record)]
pub struct TakeoverDefenseDto {
    pub firm: u64,
    pub firm_name: String,
    pub voting_control_bps: i32,
    pub controller: String,
    pub defender_cash_cents: i64,
    pub cash_headroom_cents: i64,
    pub break_even_takeover_cents: i64,
    pub pill: Option<PoisonPillDto>,
    pub threat: Option<HostileThreatDto>,
    pub allies: Vec<WhiteKnightAllyDto>,
}

fn threat_dto(t: HostileThreatView) -> HostileThreatDto {
    HostileThreatDto {
        kind: t.kind,
        holder: t.holder,
        holder_handle: t.holder_handle,
        bps: t.bps,
    }
}

fn pill_dto(p: PoisonPillView) -> PoisonPillDto {
    PoisonPillDto {
        active: p.active,
        adopted_week: p.adopted_week,
        expires_week: p.expires_week,
        weeks_left: p.weeks_left,
        threshold_bps: p.threshold_bps,
        dilution_bps: p.dilution_bps,
        triggered_week: p.triggered_week,
        trigger_holder: p.trigger_holder,
    }
}

fn ally_dto(a: WhiteKnightAlly) -> WhiteKnightAllyDto {
    WhiteKnightAllyDto {
        firm: a.firm,
        name: a.name,
        cash_cents: a.cash_cents,
        headroom_cents: a.headroom_cents,
        willing: a.willing,
        reason: a.reason,
        qty: a.qty,
        limit_cents: a.limit_cents,
        cost_cents: a.cost_cents,
        stake_after_bps: a.stake_after_bps,
    }
}

fn defense_dto(d: TakeoverDefenseView) -> TakeoverDefenseDto {
    TakeoverDefenseDto {
        firm: d.firm,
        firm_name: d.firm_name,
        voting_control_bps: d.voting_control_bps,
        controller: d.controller,
        defender_cash_cents: d.defender_cash_cents,
        cash_headroom_cents: d.cash_headroom_cents,
        break_even_takeover_cents: d.break_even_takeover_cents,
        pill: d.pill.map(pill_dto),
        threat: d.threat.map(threat_dto),
        allies: d.allies.into_iter().map(ally_dto).collect(),
    }
}

#[uniffi::export]
impl SessionHandle {
    /// The takeover defense dashboard for a company: voting control, cash headroom, break-even
    /// price, poison pill status, any disclosed hostile stake or tender and eligible white
    /// knights with their terms or refusal reasons. Read only.
    pub fn takeover_defense(&self, firm: u64) -> Option<TakeoverDefenseDto> {
        let session = self.lock();
        defense::defense_view(&session.world, &session.dataset, firm).map(defense_dto)
    }
}

#[cfg(test)]
mod tests {
    use crate::NewGameDto;

    #[test]
    fn the_defense_dashboard_crosses_the_boundary_and_changes_nothing() {
        let career = crate::SessionHandle::start(NewGameDto {
            seed: 12,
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
        let firm = career.overview().primary_firm.unwrap();
        let before = career.canonical_hash();
        let view = career.takeover_defense(firm).expect("a view");
        assert_eq!(view.firm, firm);
        assert!(view.voting_control_bps >= 0);
        assert!(view.break_even_takeover_cents > 0);
        assert!(view.allies.len() <= 6);
        assert!(career.takeover_defense(u64::MAX).is_none());
        assert_eq!(before, career.canonical_hash());
    }
}
