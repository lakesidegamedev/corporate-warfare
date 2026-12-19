//! Validated command catalogue.
//!
//! Every family in `docs/rules/INTERFACE.md` is represented. Commands carry an explicit actor,
//! target and units. One central authority and solvency service validates them; screens do not
//! duplicate permission logic. A rejected command mutates nothing. Duplicate command IDs are
//! idempotent at the session layer; the simulation only sees accepted intents.

use cw_core::calendar::Tick;
use cw_core::error::{
    ArithmeticFault, AuthorityReason, DomainError, DomainResult, EntityKind, SolvencyReason,
};
use cw_core::ids::Handle;
use cw_core::ledger::{Account, Txn};
use cw_core::money::Cents;
use cw_core::quantity::MilliLots;
use cw_data::Dataset;

use crate::economy::{
    deals, equity, governance, insolvency, ownership, policy, sectors, structure, unions,
};
use crate::state::{
    BankModel, DealKind, Facility, FacilityStatus, Firm, FirmStatus, Grade, HolderId,
    INITIAL_SHARES, Lender, Loan, Policies, PolicyKind, ShareLot, World,
};

/// `actor` is 0 for the investor and a firm handle for a firm actor.
pub const INVESTOR_ACTOR: u64 = 0;

#[derive(Clone, Debug)]
pub struct CommandEnvelope {
    pub command_id_high: u64,
    pub command_id_low: u64,
    pub actor: u64,
    pub expected_revision: u64,
    pub submitted_tick: u32,
    pub intent: CommandIntent,
}

#[derive(Clone, Debug)]
pub struct CommandReceipt {
    pub sequence: u64,
    pub accepted_tick: u32,
    pub revision: u64,
}

#[derive(Clone, Debug, Default)]
pub struct Preview {
    pub revision: u64,
    pub cash_change_cents: i64,
    pub assumptions: Vec<String>,
    pub warnings: Vec<String>,
    pub blocked: Option<DomainError>,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub enum CommandIntent {
    // Career
    FoundFirm {
        name: String,
        region: u8,
        capital_cents: i64,
        recipe: u16,
        /// Optional secondary sector type chosen at founding; the founding strategy's sector
        /// is the primary. Set here it carries no refocus transition.
        #[serde(default)]
        secondary: Option<u8>,
    },
    AcceptManagementContract,
    SetPrimaryGroup {
        firm: Handle,
    },
    // Operations
    BuildFacility {
        firm: Handle,
        region: u8,
        recipe: u16,
        blocks: u8,
    },
    ExpandFacility {
        facility: Handle,
        blocks: u8,
    },
    RetoolFacility {
        facility: Handle,
        recipe: u16,
    },
    MothballFacility {
        facility: Handle,
    },
    ReopenFacility {
        facility: Handle,
    },
    DisposeFacility {
        facility: Handle,
    },
    // Operating policy
    SetPrice {
        firm: Handle,
        product: u16,
        price_cents: i64,
    },
    /// Pricing posture for one good: mode 0 hands it back to automatic pricing, 1 prices at
    /// `bps` against the market (-5000..=5000), 2 marks up the firm's cost per lot by `bps`
    /// (0..=10000).
    SetPricePosture {
        firm: Handle,
        product: u16,
        mode: u8,
        bps: i32,
    },
    SetWageOffer {
        firm: Handle,
        tier: u8,
        wage_cents: i64,
    },
    /// Hand production planning back to (or take it from) the weekly sell-through rule.
    SetAutoProduction {
        firm: Handle,
        enabled: bool,
    },
    /// A firm-wide run rate set by hand. Goods plants run at it; service and carrier plants
    /// treat it as a ceiling and still follow what sells unless `lock` holds them at it too.
    SetProductionTarget {
        firm: Handle,
        target_bps: i32,
        /// Hold service and carrier plants at the rate as well. Absent in older commands.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        lock: bool,
    },
    SetMarketingBudget {
        firm: Handle,
        amount_cents: i64,
    },
    SetResearchBudget {
        firm: Handle,
        amount_cents: i64,
    },
    SetTrainingBudget {
        firm: Handle,
        amount_cents: i64,
    },
    SetQualityBudget {
        firm: Handle,
        product: u16,
        amount_cents: i64,
    },
    // Supply
    OfferContract {
        buyer: Handle,
        seller: Handle,
        product: u16,
        from_region: u8,
        to_region: u8,
        quantity_lots: i64,
        price_cents: i64,
        weeks: u32,
        penalty_bps: i32,
        escrow_cents: i64,
    },
    AcceptContract {
        contract: Handle,
    },
    CancelContract {
        contract: Handle,
    },
    PlaceSpotOrder {
        firm: Handle,
        product: u16,
        region: u8,
        quantity_lots: i64,
        max_price_cents: i64,
    },
    // Group
    MakeIntercompanyLoan {
        lender: Handle,
        borrower: Handle,
        principal_cents: i64,
        rate_bps: i32,
        weeks: u32,
    },
    SetTransferContract {
        buyer: Handle,
        seller: Handle,
        product: u16,
        quantity_lots: i64,
        price_cents: i64,
        weeks: u32,
    },
    GrantGuarantee {
        guarantor: Handle,
        beneficiary: Handle,
        claim_cents: i64,
        max_cents: i64,
    },
    // Equity
    PlaceShareOrder {
        investor: bool,
        firm: Handle,
        buy: bool,
        qty: i64,
        limit_price_cents: i64,
    },
    IssueShares {
        firm: Handle,
        qty: i64,
        price_cents: i64,
        buyer_outside: u32,
    },
    RepurchaseShares {
        firm: Handle,
        qty: i64,
    },
    RetireTreasury {
        firm: Handle,
        qty: i64,
    },
    PayDividend {
        firm: Handle,
        amount_cents: i64,
    },
    LaunchIPO {
        firm: Handle,
        new_shares: i64,
        price_cents: i64,
    },
    // Governance
    CallMeeting {
        firm: Handle,
    },
    NominateCEO {
        firm: Handle,
        investor: bool,
    },
    CastVote {
        firm: Handle,
        vote_id: u32,
        approve: bool,
    },
    ProposeBoardAction {
        firm: Handle,
        subject: String,
    },
    // Credit
    RequestLoan {
        firm: Handle,
        amount_cents: i64,
    },
    AcceptLoanQuote {
        firm: Handle,
        amount_cents: i64,
        rate_bps: i32,
        weeks: u32,
    },
    RepayLoan {
        loan: Handle,
        amount_cents: i64,
    },
    IssueBond {
        firm: Handle,
        principal_cents: i64,
        coupon_bps: i32,
        weeks: u32,
    },
    PlaceBondOrder {
        bond: Handle,
        #[serde(default = "yes")]
        investor: bool,
        qty: i64,
    },
    ProposeRestructuring {
        firm: Handle,
    },
    // Deals
    StartDiligence {
        buyer: Handle,
        target: Handle,
        kind: DealKind,
        price_cents: i64,
        max_shares: i64,
    },
    FundTender {
        deal: Handle,
    },
    RespondTender {
        deal: Handle,
        accept: bool,
    },
    WithdrawOffer {
        deal: Handle,
    },
    ProposeMerger {
        deal: Handle,
    },
    SubmitRemedy {
        deal: Handle,
        divest_share_bps: i32,
    },
    // Banking
    SetDepositRate {
        bank: Handle,
        rate_bps: i32,
    },
    DepositFunds {
        bank: Handle,
        firm: Handle,
        amount_cents: i64,
    },
    WithdrawFunds {
        bank: Handle,
        firm: Handle,
        amount_cents: i64,
    },
    ApproveLoan {
        bank: Handle,
        borrower: Handle,
        amount_cents: i64,
    },
    // Insurance
    QuotePolicy {
        insurer: Handle,
        facility: Handle,
        limit_cents: i64,
        deductible_cents: i64,
    },
    BindPolicy {
        insurer: Handle,
        insured: Handle,
        facility: Handle,
        limit_cents: i64,
        deductible_cents: i64,
    },
    CancelPolicy {
        policy: Handle,
    },
    SetUnderwritingLimit {
        insurer: Handle,
        specialist: bool,
    },
    // Labour and policy
    RespondBargaining {
        firm: Handle,
        choice: BargainingChoice,
        offer_cents: i64,
    },
    ProposeSettlement {
        firm: Handle,
        amount_cents: i64,
    },
    /// Set the primary and optional secondary sector type (AHD sector focus).
    SetSectorFocus {
        firm: Handle,
        primary: u8,
        #[serde(default)]
        secondary: Option<u8>,
    },
    /// A plant's standing stock target: weeks of inputs to keep (zero is the firm's default
    /// cover, up to 26) and whether to build seasonal inputs ahead in the harvest quarter.
    SetStockTarget {
        facility: Handle,
        weeks: i32,
        seasonal: bool,
    },
    /// Buy a good on the exchange into held stock for later sale: speculation. Fills over the
    /// following weeks, up to `lots`, at no more than `limit_bps` of the reference price a lot.
    BuyToStore {
        firm: Handle,
        product: u16,
        region: u8,
        lots: i64,
        limit_bps: i32,
    },
    /// Release held goods for sale. Zero lots releases all held in the region and cancels its
    /// open buy order.
    SellFromStore {
        firm: Handle,
        product: u16,
        region: u8,
        lots: i64,
    },
    /// A division's standing shipping policy for the freight it pays for. `kind`: 0 cheapest,
    /// 1 fastest, 2 own carriers first, 3 most reliable. `mode` and `carrier` are optional
    /// preferences; a route that cannot meet them still ships.
    SetShippingPolicy {
        facility: Handle,
        kind: u8,
        #[serde(default)]
        mode: Option<u8>,
        #[serde(default)]
        carrier: Option<Handle>,
    },
    /// Pin the lanes a carrier division spreads its capacity over, as the other region of each.
    /// Empty returns it to automatic, which follows the busiest lanes.
    SetCarrierLanes {
        facility: Handle,
        regions: Vec<u8>,
    },
    /// Pin a carrier division to the lane from its region to one other region, or return it to
    /// automatic with none.
    SetCarrierLane {
        facility: Handle,
        #[serde(default)]
        region: Option<u8>,
    },
    /// Reserve capacity on a lane for a number of weeks at the lane's spot rate less the
    /// commitment discount, fixed for the term. Other firms cannot use the reserved lots.
    ReserveLane {
        firm: Handle,
        from: u8,
        to: u8,
        mode: u8,
        lots: i32,
        weeks: u32,
    },
    /// Weekly logistics and operations programme that builds logistics strength.
    SetLogisticsBudget {
        firm: Handle,
        amount_cents: i64,
    },
    /// Spend a marketing campaign against a rival's division in a cell both firms operate in,
    /// to take a share of its plants (A House Divided's sector split).
    RaidMarket {
        firm: Handle,
        target: Handle,
        region: u8,
        industry: u8,
        budget_cents: i64,
    },
    FileLobbyRequest {
        firm: Handle,
        region: u8,
        request: PolicyKind,
    },
    RespondEvent {
        event: u64,
        choice: String,
    },
    /// A supplying division's transfer price to the rest of its group: 0 at cost, 10,000 at
    /// market (the default), up to 12,000 for market plus a fifth.
    SetTransferPrice {
        firm: Handle,
        region: u8,
        industry: u8,
        bps: i32,
    },
    /// Move a division into a new wholly owned subsidiary.
    CarveOutDivision {
        firm: Handle,
        region: u8,
        industry: u8,
        name: String,
    },
    /// Float a share of a subsidiary on the exchange, keeping control.
    ListSubsidiary {
        firm: Handle,
        stake_bps: i32,
    },
    /// Hand a subsidiary to the parent's shareholders.
    SpinOffSubsidiary {
        firm: Handle,
    },
    /// Co-own a new division with another group. `stake_bps` is the proposer's stake.
    FormJointVenture {
        firm: Handle,
        partner: Handle,
        region: u8,
        recipe: u16,
        blocks: u8,
        stake_bps: i32,
        name: String,
    },
    /// A partner buys the other partner out of a joint venture.
    BuyOutVenture {
        venture: Handle,
        firm: Handle,
    },
    /// A partner leaves a joint venture.
    ExitVenture {
        venture: Handle,
        firm: Handle,
    },
    /// Sell bonds held to the market at the mark.
    SellBond {
        bond: Handle,
        qty: i64,
    },
    /// Answer an activist campaign: stance 0 concede, 1 negotiate, 2 fight.
    RespondActivist {
        campaign: u32,
        stance: u8,
    },
    /// Wind down a solvent company with nothing left to run: sell what remains, pay creditors
    /// in full, return the rest to shareholders and dissolve. Last in the list so older saves
    /// and command logs keep their variant numbers.
    WindDown {
        firm: Handle,
    },
    /// Take one of the three mandates the board offered at the start of the chapter, by its
    /// position in the offer. Also last in the list, for the same reason.
    ChooseMandate {
        firm: Handle,
        pick: u8,
    },
    /// Hire a candidate into a vacant executive post (0 chief financial officer, 1 chief
    /// operating officer, 2 logistics chief). Last in the list, like the commands before it.
    HireExecutive {
        firm: Handle,
        post: u8,
        person: u16,
    },
    /// Let an executive go and pay severance.
    DismissExecutive {
        firm: Handle,
        post: u8,
    },
    /// Offer a rival's executive a weekly pay to move to this company.
    PoachExecutive {
        firm: Handle,
        from: Handle,
        post: u8,
        offer_cents: i64,
    },
    /// Tell the analysts what operating profit to expect for the quarter: a low and a high end,
    /// in cents. Last in the list so older command logs keep their variant numbers.
    GiveGuidance {
        firm: Handle,
        low_cents: i64,
        high_cents: i64,
    },
    /// Give campaign money to a candidate: `office` is a state index or 255 for the national
    /// race, `candidate` is 0 (business) or 1 (labour). Disclosed in the paper next week.
    GiveToCandidate {
        firm: Handle,
        office: u8,
        candidate: u8,
        cents: i64,
    },
    /// Bid on a public tender: a price in cents and a delivery time in weeks.
    BidOnTender {
        firm: Handle,
        tender: u32,
        price_cents: i64,
        weeks: u32,
    },
    /// Give up a raid campaign the firm announced and that has not resolved. The escrowed budget
    /// is lost all the same (2.0). Last so older journals keep their variant numbers.
    AbandonRaid {
        firm: Handle,
        target: Handle,
        region: u8,
        industry: u8,
    },
    /// Offer a running or mothballed plant for sale for the content's auction weeks (2.0). The
    /// bids are put to the owner at the deadline.
    ListPlant {
        facility: Handle,
    },
    /// A sealed bid for a plant on offer through `firm`; zero withdraws the bid (2.0).
    BidForPlant {
        firm: Handle,
        lot: u32,
        price_cents: i64,
    },
    /// Sell a listed plant to the best bid put to its owner that can still pay (2.0).
    AcceptPlantBid {
        lot: u32,
    },
    /// Take a listed plant off the market (2.0).
    WithdrawListing {
        lot: u32,
    },
    /// Fold in a company `buyer` holds at least 90 percent of, however it came to hold it (2.0):
    /// the merger `ProposeMerger` does for a settled deal, with the last minority holders paid fair
    /// value. Refused while any deal between the two went to a competition review or carried a
    /// remedy.
    FoldInCompany {
        buyer: Handle,
        target: Handle,
    },
    /// Adopt a shareholder rights plan (poison pill) that dilutes a holder outside control who
    /// reaches 10 percent of the votes. Needs board authority and pays a fee and reputation.
    /// Last in the list so older saves and command logs keep their variant numbers.
    AdoptPoisonPill {
        firm: Handle,
    },
    /// Pitch a friendly company to buy a blocking stake in a company facing a disclosed hostile
    /// stake or tender. Returns a refusal through WrongPhase with a stable reason key.
    /// Last in the list, like the commands before it.
    SolicitWhiteKnight {
        firm: Handle,
        ally: Handle,
    },
}

fn yes() -> bool {
    true
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum BargainingChoice {
    Accept,
    Counter,
    Reject,
}

impl CommandIntent {
    pub const fn key(&self) -> &'static str {
        match self {
            CommandIntent::FoundFirm { .. } => "found_firm",
            CommandIntent::AcceptManagementContract => "accept_management_contract",
            CommandIntent::SetPrimaryGroup { .. } => "set_primary_group",
            CommandIntent::BuildFacility { .. } => "build_facility",
            CommandIntent::ExpandFacility { .. } => "expand_facility",
            CommandIntent::RetoolFacility { .. } => "retool_facility",
            CommandIntent::MothballFacility { .. } => "mothball_facility",
            CommandIntent::ReopenFacility { .. } => "reopen_facility",
            CommandIntent::DisposeFacility { .. } => "dispose_facility",
            CommandIntent::SetPrice { .. } => "set_price",
            CommandIntent::SetPricePosture { .. } => "set_price_posture",
            CommandIntent::SetWageOffer { .. } => "set_wage_offer",
            CommandIntent::SetProductionTarget { .. } => "set_production_target",
            CommandIntent::SetAutoProduction { .. } => "set_auto_production",
            CommandIntent::SetMarketingBudget { .. } => "set_marketing_budget",
            CommandIntent::SetResearchBudget { .. } => "set_research_budget",
            CommandIntent::SetTrainingBudget { .. } => "set_training_budget",
            CommandIntent::SetQualityBudget { .. } => "set_quality_budget",
            CommandIntent::OfferContract { .. } => "offer_contract",
            CommandIntent::AcceptContract { .. } => "accept_contract",
            CommandIntent::CancelContract { .. } => "cancel_contract",
            CommandIntent::PlaceSpotOrder { .. } => "place_spot_order",
            CommandIntent::MakeIntercompanyLoan { .. } => "make_intercompany_loan",
            CommandIntent::SetTransferContract { .. } => "set_transfer_contract",
            CommandIntent::GrantGuarantee { .. } => "grant_guarantee",
            CommandIntent::PlaceShareOrder { .. } => "place_share_order",
            CommandIntent::IssueShares { .. } => "issue_shares",
            CommandIntent::RepurchaseShares { .. } => "repurchase_shares",
            CommandIntent::RetireTreasury { .. } => "retire_treasury",
            CommandIntent::PayDividend { .. } => "pay_dividend",
            CommandIntent::LaunchIPO { .. } => "launch_ipo",
            CommandIntent::CallMeeting { .. } => "call_meeting",
            CommandIntent::NominateCEO { .. } => "nominate_ceo",
            CommandIntent::CastVote { .. } => "cast_vote",
            CommandIntent::ProposeBoardAction { .. } => "propose_board_action",
            CommandIntent::RequestLoan { .. } => "request_loan",
            CommandIntent::AcceptLoanQuote { .. } => "accept_loan_quote",
            CommandIntent::RepayLoan { .. } => "repay_loan",
            CommandIntent::IssueBond { .. } => "issue_bond",
            CommandIntent::PlaceBondOrder { .. } => "place_bond_order",
            CommandIntent::ProposeRestructuring { .. } => "propose_restructuring",
            CommandIntent::StartDiligence { .. } => "start_diligence",
            CommandIntent::FundTender { .. } => "fund_tender",
            CommandIntent::RespondTender { .. } => "respond_tender",
            CommandIntent::WithdrawOffer { .. } => "withdraw_offer",
            CommandIntent::ProposeMerger { .. } => "propose_merger",
            CommandIntent::SubmitRemedy { .. } => "submit_remedy",
            CommandIntent::SetDepositRate { .. } => "set_deposit_rate",
            CommandIntent::DepositFunds { .. } => "deposit_funds",
            CommandIntent::WithdrawFunds { .. } => "withdraw_funds",
            CommandIntent::ApproveLoan { .. } => "approve_loan",
            CommandIntent::QuotePolicy { .. } => "quote_policy",
            CommandIntent::BindPolicy { .. } => "bind_policy",
            CommandIntent::CancelPolicy { .. } => "cancel_policy",
            CommandIntent::SetUnderwritingLimit { .. } => "set_underwriting_limit",
            CommandIntent::RespondBargaining { .. } => "respond_bargaining",
            CommandIntent::ProposeSettlement { .. } => "propose_settlement",
            CommandIntent::SetSectorFocus { .. } => "set_sector_focus",
            CommandIntent::SetLogisticsBudget { .. } => "set_logistics_budget",
            CommandIntent::SetStockTarget { .. } => "set_stock_target",
            CommandIntent::SetShippingPolicy { .. } => "set_shipping_policy",
            CommandIntent::SetCarrierLanes { .. } => "set_carrier_lanes",
            CommandIntent::SetCarrierLane { .. } => "set_carrier_lane",
            CommandIntent::ReserveLane { .. } => "reserve_lane",
            CommandIntent::BuyToStore { .. } => "buy_to_store",
            CommandIntent::SellFromStore { .. } => "sell_from_store",
            CommandIntent::RaidMarket { .. } => "raid_market",
            CommandIntent::FileLobbyRequest { .. } => "file_lobby_request",
            CommandIntent::RespondEvent { .. } => "respond_event",
            CommandIntent::ChooseMandate { .. } => "choose_mandate",
            CommandIntent::GiveGuidance { .. } => "give_guidance",
            CommandIntent::GiveToCandidate { .. } => "give_to_candidate",
            CommandIntent::BidOnTender { .. } => "bid_on_tender",
            CommandIntent::AbandonRaid { .. } => "abandon_raid",
            CommandIntent::ListPlant { .. } => "list_plant",
            CommandIntent::BidForPlant { .. } => "bid_for_plant",
            CommandIntent::AcceptPlantBid { .. } => "accept_plant_bid",
            CommandIntent::WithdrawListing { .. } => "withdraw_listing",
            CommandIntent::FoldInCompany { .. } => "fold_in_company",
            CommandIntent::SetTransferPrice { .. } => "set_transfer_price",
            CommandIntent::CarveOutDivision { .. } => "carve_out_division",
            CommandIntent::ListSubsidiary { .. } => "list_subsidiary",
            CommandIntent::SpinOffSubsidiary { .. } => "spin_off_subsidiary",
            CommandIntent::FormJointVenture { .. } => "form_joint_venture",
            CommandIntent::BuyOutVenture { .. } => "buy_out_venture",
            CommandIntent::ExitVenture { .. } => "exit_venture",
            CommandIntent::SellBond { .. } => "sell_bond",
            CommandIntent::RespondActivist { .. } => "respond_activist",
            CommandIntent::WindDown { .. } => "wind_down",
            CommandIntent::HireExecutive { .. } => "hire_executive",
            CommandIntent::DismissExecutive { .. } => "dismiss_executive",
            CommandIntent::PoachExecutive { .. } => "poach_executive",
            CommandIntent::AdoptPoisonPill { .. } => "adopt_poison_pill",
            CommandIntent::SolicitWhiteKnight { .. } => "solicit_white_knight",
        }
    }
}

fn require_control(world: &World, actor: u64, firm: Handle) -> DomainResult<()> {
    if actor == INVESTOR_ACTOR {
        if governance::can_operate(world, firm, HolderId::Investor) {
            return Ok(());
        }
        return Err(DomainError::NoAuthority {
            actor,
            reason: AuthorityReason::NotManager,
        });
    }
    if actor == firm.0 {
        return Ok(());
    }
    let Some(entity) = world.firms.get(firm) else {
        return Err(DomainError::InvalidEntity {
            handle: firm.0,
            kind: EntityKind::Firm,
        });
    };
    if entity.shares.controller() == Some(HolderId::Firm(Handle(actor))) {
        return Ok(());
    }
    Err(DomainError::NoAuthority {
        actor,
        reason: AuthorityReason::NotOwner,
    })
}

fn firm_ref(world: &World, handle: Handle) -> DomainResult<&Firm> {
    world.firms.get(handle).ok_or(DomainError::InvalidEntity {
        handle: handle.0,
        kind: EntityKind::Firm,
    })
}

/// Command fields arrive from the wire, so an out-of-range region is a typed rejection rather
/// than an index panic inside the settlement code that trusts stored region ids.
fn require_region(world: &World, region: u8) -> DomainResult<()> {
    if (region as usize) < world.regions.len() {
        Ok(())
    } else {
        Err(DomainError::InvalidEntity {
            handle: region as u64,
            kind: EntityKind::Region,
        })
    }
}

/// `Dataset::reference_price` indexes unchecked, which is correct for trusted ids. A command
/// carries an untrusted product id, so it is validated here before any lookup.
fn reference_price(dataset: &Dataset, product: u16) -> DomainResult<i64> {
    dataset
        .products
        .get(product as usize)
        .map(|entry| entry.reference_price_cents)
        .ok_or(DomainError::InvalidEntity {
            handle: product as u64,
            kind: EntityKind::Product,
        })
}

fn spend_firm_cash(world: &mut World, firm: Handle, amount: i64, memo: &str) -> DomainResult<()> {
    let cash = firm_ref(world, firm)?.book.cash().max(0);
    if cash < amount {
        return Err(DomainError::InsufficientCash {
            entity: firm.0,
            required: amount,
            available: cash,
        });
    }
    let entity = world.firms.get_mut(firm).unwrap();
    let _ = entity.book.commit(
        world.tick,
        Txn::new()
            .credit(Account::Cash, amount, memo)
            .debit(Account::RestrictedCash, amount, memo),
    );
    Ok(())
}

fn release_firm_cash(world: &mut World, firm: Handle, amount: i64, memo: &str) {
    if let Some(entity) = world.firms.get_mut(firm) {
        let _ = entity.book.commit(
            world.tick,
            Txn::new().debit(Account::Cash, amount, memo).credit(
                Account::RestrictedCash,
                amount,
                memo,
            ),
        );
    }
}

/// Validate and apply one intent. Nothing is mutated when this returns an error.
pub fn apply(
    world: &mut World,
    dataset: &Dataset,
    envelope: &CommandEnvelope,
) -> DomainResult<CommandReceipt> {
    if envelope.expected_revision != world.revision {
        return Err(DomainError::StaleRevision {
            expected: envelope.expected_revision,
            actual: world.revision,
        });
    }
    apply_intent(world, dataset, envelope.actor, &envelope.intent)?;
    world.revision += 1;
    let sequence = world.next_sequence;
    world.next_sequence += 1;
    world.accepted_commands.push(crate::state::AcceptedCommand {
        sequence,
        command_id_high: envelope.command_id_high,
        command_id_low: envelope.command_id_low,
        actor: Handle(envelope.actor),
        submitted: Tick(envelope.submitted_tick),
        accepted: world.tick,
        revision: world.revision,
        intent_key: envelope.intent.key().to_owned(),
    });
    if world.accepted_commands.len() > 512 {
        world.accepted_commands.remove(0);
    }
    Ok(CommandReceipt {
        sequence,
        accepted_tick: world.tick.0,
        revision: world.revision,
    })
}

/// Arrangements that only work between firms that keep books in the same money. Trade, freight
/// and the exchange cross borders; contracts, loans, deposits, insurance, joint ventures and
/// mergers do not, and a firm builds only in regions that use its own currency (to operate in
/// another country, found a firm there). Never reached with one currency.
fn fx_gate(world: &World, dataset: &Dataset, intent: &CommandIntent) -> DomainResult<()> {
    use crate::economy::fx::{
        currency_of, require_numeraire_holder, require_same_currency, world_region_currency,
    };
    let facility_firm = |facility: &Handle| world.facilities.get(*facility).map(|f| f.firm);
    let _ = dataset;
    match intent {
        CommandIntent::BuildFacility { firm, region, .. } => {
            if world_region_currency(world, *region) != currency_of(world, *firm) {
                return Err(DomainError::NoAuthority {
                    actor: firm.0,
                    reason: AuthorityReason::OtherCurrency,
                });
            }
        }
        CommandIntent::PlaceSpotOrder { firm, region, .. }
        | CommandIntent::BuyToStore { firm, region, .. } => {
            if world_region_currency(world, *region) != currency_of(world, *firm) {
                return Err(DomainError::NoAuthority {
                    actor: firm.0,
                    reason: AuthorityReason::OtherCurrency,
                });
            }
        }
        CommandIntent::OfferContract { buyer, seller, .. }
        | CommandIntent::SetTransferContract { buyer, seller, .. } => {
            require_same_currency(world, *buyer, *seller)?;
        }
        CommandIntent::MakeIntercompanyLoan {
            lender, borrower, ..
        } => require_same_currency(world, *lender, *borrower)?,
        CommandIntent::GrantGuarantee {
            guarantor,
            beneficiary,
            ..
        } => require_same_currency(world, *guarantor, *beneficiary)?,
        CommandIntent::DepositFunds { bank, firm, .. }
        | CommandIntent::WithdrawFunds { bank, firm, .. } => {
            require_same_currency(world, *bank, *firm)?
        }
        CommandIntent::ApproveLoan { bank, borrower, .. } => {
            require_same_currency(world, *bank, *borrower)?
        }
        CommandIntent::BindPolicy {
            insurer, insured, ..
        } => require_same_currency(world, *insurer, *insured)?,
        CommandIntent::QuotePolicy {
            insurer, facility, ..
        } => {
            if let Some(owner) = facility_firm(facility) {
                require_same_currency(world, *insurer, owner)?;
            }
        }
        CommandIntent::IssueBond { firm, .. } => require_numeraire_holder(world, *firm)?,
        CommandIntent::StartDiligence {
            buyer,
            target,
            kind,
            ..
        } => {
            require_numeraire_holder(world, *buyer)?;
            if matches!(kind, DealKind::Merger) {
                require_same_currency(world, *buyer, *target)?;
            }
        }
        CommandIntent::FoldInCompany { buyer, target } => {
            require_same_currency(world, *buyer, *target)?;
        }
        CommandIntent::RaidMarket { firm, target, .. } => {
            require_same_currency(world, *firm, *target)?
        }
        CommandIntent::FormJointVenture { .. }
        | CommandIntent::BuyOutVenture { .. }
        | CommandIntent::ListSubsidiary { .. }
        | CommandIntent::SpinOffSubsidiary { .. } => {}
        _ => {}
    }
    Ok(())
}

fn apply_intent(
    world: &mut World,
    dataset: &Dataset,
    actor: u64,
    intent: &CommandIntent,
) -> DomainResult<()> {
    if world.fx.active {
        fx_gate(world, dataset, intent)?;
    }
    match intent {
        CommandIntent::FoundFirm {
            name,
            region,
            capital_cents,
            recipe,
            secondary,
        } => {
            if actor != INVESTOR_ACTOR {
                return Err(DomainError::NoAuthority {
                    actor,
                    reason: AuthorityReason::NotOwner,
                });
            }
            if *capital_cents < 25_000_000 {
                return Err(DomainError::InsufficientCash {
                    entity: INVESTOR_ACTOR,
                    required: 25_000_000,
                    available: *capital_cents,
                });
            }
            let fee = cw_data::Difficulty::Standard.formation_fee_cents();
            if world.investor.cash_cents < capital_cents + fee {
                return Err(DomainError::InsufficientCash {
                    entity: INVESTOR_ACTOR,
                    required: capital_cents + fee,
                    available: world.investor.cash_cents,
                });
            }
            // A command carries an untrusted recipe id, so it is validated before any index.
            if dataset.recipes.get(*recipe as usize).is_none() {
                return Err(DomainError::InvalidEntity {
                    handle: *recipe as u64,
                    kind: EntityKind::Product,
                });
            }
            require_region(world, *region)?;
            // The investor pays in the numeraire; the new firm keeps books in its region's money.
            let capital_own = world.fx.convert(
                *capital_cents,
                0,
                crate::economy::fx::world_region_currency(world, *region),
            );
            world.investor.cash_cents -= capital_cents + fee;
            let _ = world.investor.book.commit(
                world.tick,
                Txn::new()
                    .credit(Account::Cash, capital_cents + fee, "formation")
                    .debit(Account::Investments, *capital_cents, "formation")
                    .debit(Account::OperatingExpense, fee, "formation fee"),
            );
            let _ = world.outside.legal_services_book.commit(
                world.tick,
                Txn::new()
                    .debit(Account::Cash, fee, "formation fee")
                    .credit(Account::Revenue, fee, "formation fee"),
            );
            let template = &dataset.recipes[*recipe as usize];
            let primary = industry_index(&template.industry);
            if let Some(second) = secondary
                && (*second as usize >= crate::state::INDUSTRY_NAMES.len() || *second == primary)
            {
                return Err(DomainError::Arithmetic {
                    detail: ArithmeticFault::OutOfRange,
                });
            }
            let mut firm = blank_firm(
                world,
                dataset,
                name.clone(),
                industry_index(&template.industry),
                *region,
            );
            firm.secondary_industry = *secondary;
            let handle = world.firms.insert(firm);
            let entity = world.firms.get_mut(handle).unwrap();
            let _ = entity.book.commit(
                world.tick,
                Txn::new()
                    .debit(Account::Cash, capital_own, "paid in capital")
                    .credit(Account::ShareCapital, capital_own, "paid in capital"),
            );
            entity.shares.issued = INITIAL_SHARES;
            entity.shares.holders.insert(
                HolderId::Investor,
                ShareLot {
                    qty: INITIAL_SHARES,
                    cost_cents: *capital_cents,
                },
            );
            entity.board.ceo = Some(crate::state::CeoRef::Investor);
            world.investor.primary_group = Some(handle);
            // The founder start shows the same build transaction as `BuildFacility`: forty
            // percent construction service is paid from escrow into work in progress and sixty
            // percent equipment stays in escrow until completion. Releasing the whole capex
            // immediately (the pre-P33 behaviour) left work in progress and restricted cash on
            // the books forever, and drove a founded firm's fair value to zero even when it was
            // solvent.
            let cost = template.capex_cents;
            if capital_own >= cost {
                spend_firm_cash(world, handle, cost, "construction escrow")?;
                let service = cost * 40 / 100;
                let equipment = cost - service;
                if let Some(entity) = world.firms.get_mut(handle) {
                    let _ = entity.book.commit(
                        world.tick,
                        Txn::new()
                            .debit(Account::WorkInProgress, service, "construction service")
                            .credit(Account::RestrictedCash, service, "construction service"),
                    );
                }
                pay_construction_service(
                    world,
                    dataset,
                    handle,
                    *region,
                    service,
                    "construction service",
                );
                let mut facility = start_facility(
                    world, dataset, handle, *region, *recipe, 1, world.tick, cost,
                );
                facility.escrow_cents = equipment;
                let facility_handle = world.facilities.insert(facility);
                world
                    .firms
                    .get_mut(handle)
                    .unwrap()
                    .facilities
                    .push(facility_handle);
            }
            Ok(())
        }
        CommandIntent::AcceptManagementContract => {
            if actor != INVESTOR_ACTOR {
                return Err(DomainError::NoAuthority {
                    actor,
                    reason: AuthorityReason::NotOwner,
                });
            }
            let destitute = world.investor.cash_cents < 2_500_000
                && world.investor_firms().is_empty()
                && world.investor.managed_firms.is_empty();
            if !destitute {
                return Err(DomainError::NoAuthority {
                    actor,
                    reason: AuthorityReason::OutsideLimit,
                });
            }
            if world.investor.recovery_used > 0
                && world.tick.0 < world.investor.last_recovery_week + 260
            {
                return Err(DomainError::NoAuthority {
                    actor,
                    reason: AuthorityReason::OutsideLimit,
                });
            }
            let target = world
                .firms
                .iter()
                .filter(|(_, firm)| firm.operative() && firm.shares.controller().is_none())
                .map(|(handle, _)| handle)
                .next();
            let Some(target) = target else {
                return Err(DomainError::InvalidEntity {
                    handle: 0,
                    kind: EntityKind::Firm,
                });
            };
            world.investor.cash_cents += 10_000_000;
            let _ = world.investor.book.commit(
                world.tick,
                Txn::new()
                    .debit(Account::Cash, 10_000_000, "signing bonus")
                    .credit(Account::OtherIncome, 10_000_000, "signing bonus"),
            );
            if let Some(firm) = world.firms.get_mut(target) {
                firm.board.ceo = Some(crate::state::CeoRef::Investor);
            }
            world.investor.managed_firms.push(target);
            world.investor.primary_group = Some(target);
            world.investor.recovery_used += 1;
            world.investor.last_recovery_week = world.tick.0;
            world.investor.assisted_score = true;
            Ok(())
        }
        CommandIntent::SetPrimaryGroup { firm } => {
            if actor != INVESTOR_ACTOR {
                return Err(DomainError::NoAuthority {
                    actor,
                    reason: AuthorityReason::NotOwner,
                });
            }
            firm_ref(world, *firm)?;
            world.investor.primary_group = Some(*firm);
            Ok(())
        }
        CommandIntent::BuildFacility {
            firm,
            region,
            recipe,
            blocks,
        } => {
            require_control(world, actor, *firm)?;
            if *blocks == 0 {
                return Err(DomainError::Arithmetic {
                    detail: ArithmeticFault::OutOfRange,
                });
            }
            let _template =
                dataset
                    .recipes
                    .get(*recipe as usize)
                    .ok_or(DomainError::InvalidEntity {
                        handle: *recipe as u64,
                        kind: EntityKind::Product,
                    })?;
            require_region(world, *region)?;
            // Plants are built inside a division: the firm's sector of this type in this region.
            // A new plant runs the division's strategy; a different one needs a retool first.
            let industry = sectors::recipe_industry(dataset, *recipe);
            if let Some(strategy) =
                sectors::division_strategy(world, dataset, *firm, *region, industry)
                && strategy != *recipe
            {
                return Err(DomainError::WrongPhase {
                    expected: "division_strategy",
                    actual: "other_strategy",
                });
            }
            commission_plant(world, dataset, actor, *firm, *region, *recipe, *blocks)?;
            Ok(())
        }
        CommandIntent::ExpandFacility { facility, blocks } => {
            let (owner, recipe_index, facility_blocks) = world
                .facilities
                .get(*facility)
                .map(|entity| (entity.firm, entity.recipe, entity.blocks))
                .ok_or(DomainError::InvalidEntity {
                    handle: facility.0,
                    kind: EntityKind::Facility,
                })?;
            require_control(world, actor, owner)?;
            let recipe = &dataset.recipes[recipe_index as usize];
            let _ = facility_blocks;
            let region = world
                .facilities
                .get(*facility)
                .map(|f| f.region)
                .unwrap_or(0);
            let cost = sectors::build_cost(world, dataset, owner, region, recipe_index, *blocks)
                .capex_cents;
            let (excess, capacity) = sectors::construction_excess(world, owner, *blocks);
            let (_, lead_bps) =
                crate::economy::civics::build_factors(world, region, recipe.industry.as_str());
            let lead = crate::economy::executives::build_weeks(
                world,
                owner,
                sectors::stretched_weeks(recipe.build_weeks, excess, capacity),
            );
            let lead = ((lead as u64 * lead_bps as u64 / 10_000) as u32).max(1);
            let debt = firm_ref(world, owner)?.book.debt();
            if governance::approval_required(world, owner, debt, cost)
                && !governance::large_action_authorised(world, owner)
            {
                return Err(DomainError::NoAuthority {
                    actor,
                    reason: AuthorityReason::BoardApprovalRequired,
                });
            }
            spend_firm_cash(world, owner, cost, "expansion escrow")?;
            if let Some(entity) = world.firms.get_mut(owner) {
                let _ = entity.book.commit(
                    world.tick,
                    Txn::new()
                        .debit(Account::WorkInProgress, cost, "expansion")
                        .credit(Account::RestrictedCash, cost, "expansion"),
                );
            }
            if let Some(stored) = world.facilities.get_mut(*facility) {
                stored.blocks += *blocks;
                stored.capex_cents += cost;
                stored.status = FacilityStatus::Building;
                stored.completes = Tick(world.tick.0 + lead);
            }
            Ok(())
        }
        CommandIntent::RetoolFacility { facility, recipe } => {
            let (owner, region, current) = world
                .facilities
                .get(*facility)
                .map(|entity| (entity.firm, entity.region, entity.recipe))
                .ok_or(DomainError::InvalidEntity {
                    handle: facility.0,
                    kind: EntityKind::Facility,
                })?;
            require_control(world, actor, owner)?;
            let template =
                dataset
                    .recipes
                    .get(*recipe as usize)
                    .ok_or(DomainError::InvalidEntity {
                        handle: *recipe as u64,
                        kind: EntityKind::Product,
                    })?;
            // A retool switches the operating strategy of the whole division, as in A House
            // Divided: every plant of this sector type the firm runs in the region moves
            // together, for a quarter of the new strategy's capex per block and a third of its
            // build time, at least four weeks. A division cannot change sector type.
            if current == *recipe || dataset.recipes[current as usize].industry != template.industry
            {
                return Err(DomainError::InvalidEntity {
                    handle: *recipe as u64,
                    kind: EntityKind::Product,
                });
            }
            let industry = sectors::recipe_industry(dataset, current);
            let plants = sectors::division_plants(world, dataset, owner, region, industry);
            let mut blocks = 0i64;
            for handle in &plants {
                let plant = world.facilities.get(*handle).unwrap();
                if !matches!(
                    plant.status,
                    FacilityStatus::Operating | FacilityStatus::Mothballed
                ) {
                    return Err(DomainError::WrongPhase {
                        expected: "operating",
                        actual: "busy",
                    });
                }
                blocks += plant.blocks as i64;
            }
            let cost = sectors::build_price(world, dataset, template.capex_cents) * blocks / 4;
            let weeks = (template.build_weeks / 3).max(4);
            spend_firm_cash(world, owner, cost, "retool escrow")?;
            // The cost is spread over the plants by blocks; the last plant takes the remainder.
            let mut charged = 0i64;
            for (index, handle) in plants.iter().enumerate() {
                let Some(stored) = world.facilities.get_mut(*handle) else {
                    continue;
                };
                let share = if index + 1 == plants.len() {
                    cost - charged
                } else {
                    cost * stored.blocks as i64 / blocks.max(1)
                };
                charged += share;
                stored.recipe = *recipe;
                stored.status = FacilityStatus::Retooling {
                    until: Tick(world.tick.0 + weeks),
                };
                stored.capex_cents += share;
                stored.escrow_cents += share;
                stored.deposit_remaining = if template.depletes() {
                    MilliLots::from_lots(
                        template.weekly_output_lots * stored.blocks as i64 * 52 * 20,
                    )
                } else {
                    MilliLots::ZERO
                };
            }
            Ok(())
        }
        CommandIntent::MothballFacility { facility } => {
            let owner = world
                .facilities
                .get(*facility)
                .map(|entity| entity.firm)
                .ok_or(DomainError::InvalidEntity {
                    handle: facility.0,
                    kind: EntityKind::Facility,
                })?;
            require_control(world, actor, owner)?;
            if let Some(stored) = world.facilities.get_mut(*facility) {
                if stored.status != FacilityStatus::Operating {
                    return Err(DomainError::WrongPhase {
                        expected: "operating",
                        actual: "not operating",
                    });
                }
                crate::economy::operations::mothball(stored, world.tick);
            }
            Ok(())
        }
        CommandIntent::ReopenFacility { facility } => {
            let (owner, status, cost) = world
                .facilities
                .get(*facility)
                .map(|entity| {
                    (
                        entity.firm,
                        entity.status,
                        crate::economy::operations::reopen_cost(entity),
                    )
                })
                .ok_or(DomainError::InvalidEntity {
                    handle: facility.0,
                    kind: EntityKind::Facility,
                })?;
            require_control(world, actor, owner)?;
            if status != FacilityStatus::Mothballed {
                return Err(DomainError::WrongPhase {
                    expected: "mothballed",
                    actual: "not mothballed",
                });
            }
            spend_firm_cash(world, owner, cost, "plant restart")?;
            if let Some(stored) = world.facilities.get_mut(*facility) {
                stored.status = FacilityStatus::Operating;
                stored.mothballed_since = None;
            }
            Ok(())
        }
        CommandIntent::DisposeFacility { facility } => {
            let firm = world
                .facilities
                .get(*facility)
                .map(|entity| entity.firm)
                .ok_or(DomainError::InvalidEntity {
                    handle: facility.0,
                    kind: EntityKind::Facility,
                })?;
            require_control(world, actor, firm)?;
            // 2.0: the plant goes to the best bidder, or is written off when nobody bids.
            crate::economy::disposal::sell_plant(world, dataset, *facility)?;
            Ok(())
        }
        CommandIntent::SetPrice {
            firm,
            product,
            price_cents,
        } => {
            require_control(world, actor, *firm)?;
            // A zero price hands the good back to automatic pricing.
            if *price_cents == 0 {
                reference_price(dataset, *product)?;
                let policies = &mut world.firms.get_mut(*firm).unwrap().policies;
                policies.manual_prices.remove(product);
                policies.price_postures.remove(product);
                return Ok(());
            }
            if *price_cents < 1 {
                return Err(DomainError::Arithmetic {
                    detail: ArithmeticFault::OutOfRange,
                });
            }
            let reference = reference_price(dataset, *product)?;
            if *price_cents < reference / 2 || *price_cents > reference * 2 {
                return Err(DomainError::SolvencyRestriction {
                    entity: firm.0,
                    reason: SolvencyReason::CoverageTooLow,
                });
            }
            world
                .firms
                .get_mut(*firm)
                .unwrap()
                .policies
                .prices
                .insert(*product, *price_cents);
            // The player's own price stays until the player hands it back.
            if actor == INVESTOR_ACTOR {
                let policies = &mut world.firms.get_mut(*firm).unwrap().policies;
                policies.manual_prices.insert(*product);
                policies.price_postures.remove(product);
            }
            Ok(())
        }
        CommandIntent::SetPricePosture {
            firm,
            product,
            mode,
            bps,
        } => {
            require_control(world, actor, *firm)?;
            reference_price(dataset, *product)?;
            let posture = match (*mode, *bps) {
                (0, _) => None,
                (1, bps) if (-5_000..=5_000).contains(&bps) => {
                    Some(crate::state::PricePosture::Market { bps })
                }
                (2, bps) if (0..=10_000).contains(&bps) => {
                    Some(crate::state::PricePosture::CostPlus { bps })
                }
                _ => {
                    return Err(DomainError::Arithmetic {
                        detail: ArithmeticFault::OutOfRange,
                    });
                }
            };
            let policies = &mut world.firms.get_mut(*firm).unwrap().policies;
            policies.manual_prices.remove(product);
            match posture {
                Some(posture) => {
                    policies.price_postures.insert(*product, posture);
                }
                None => {
                    policies.price_postures.remove(product);
                }
            }
            // The posture prices the good straight away rather than at the next weekly review.
            if let Some(price) =
                crate::economy::pricing::posture_price(world, dataset, *firm, *product)
            {
                world
                    .firms
                    .get_mut(*firm)
                    .unwrap()
                    .policies
                    .prices
                    .insert(*product, price);
            }
            Ok(())
        }
        CommandIntent::SetWageOffer {
            firm,
            tier,
            wage_cents,
        } => {
            require_control(world, actor, *firm)?;
            let index = *tier as usize;
            if index > 2 || *wage_cents <= 0 {
                return Err(DomainError::Arithmetic {
                    detail: ArithmeticFault::OutOfRange,
                });
            }
            let entity = world.firms.get_mut(*firm).unwrap();
            if *wage_cents < entity.policies.wage_offer[index] {
                // Contracts prevent retroactive wage cuts: the cut applies to new offers only.
                entity.policies.wage_offer[index] = *wage_cents;
                return Ok(());
            }
            entity.policies.wage_offer[index] = *wage_cents;
            Ok(())
        }
        CommandIntent::SetProductionTarget {
            firm,
            target_bps,
            lock,
        } => {
            require_control(world, actor, *firm)?;
            if !(0..=10_000).contains(target_bps) {
                return Err(DomainError::Arithmetic {
                    detail: ArithmeticFault::OutOfRange,
                });
            }
            crate::economy::pricing::set_target(world, *firm, *target_bps);
            if actor == INVESTOR_ACTOR {
                let policies = &mut world.firms.get_mut(*firm).unwrap().policies;
                policies.manual_production = true;
                policies.production_locked = *lock;
            }
            Ok(())
        }
        CommandIntent::SetAutoProduction { firm, enabled } => {
            require_control(world, actor, *firm)?;
            world
                .firms
                .get_mut(*firm)
                .unwrap()
                .policies
                .manual_production = !*enabled;
            if *enabled {
                world
                    .firms
                    .get_mut(*firm)
                    .unwrap()
                    .policies
                    .production_locked = false;
            }
            Ok(())
        }
        CommandIntent::SetMarketingBudget { firm, amount_cents } => {
            require_control(world, actor, *firm)?;
            if *amount_cents < 0 {
                return Err(DomainError::Arithmetic {
                    detail: ArithmeticFault::OutOfRange,
                });
            }
            // A budget is per-week policy spent by the weekly marketing step, not a one-off
            // charge at submission.
            world
                .firms
                .get_mut(*firm)
                .unwrap()
                .policies
                .marketing_budget_cents = *amount_cents;
            Ok(())
        }
        CommandIntent::SetTrainingBudget { firm, amount_cents } => {
            require_control(world, actor, *firm)?;
            if *amount_cents < 0 {
                return Err(DomainError::Arithmetic {
                    detail: ArithmeticFault::OutOfRange,
                });
            }
            world
                .firms
                .get_mut(*firm)
                .unwrap()
                .policies
                .training_budget_cents = *amount_cents;
            Ok(())
        }
        CommandIntent::SetQualityBudget {
            firm,
            product,
            amount_cents,
        } => {
            require_control(world, actor, *firm)?;
            if *amount_cents < 0 || dataset.products.get(*product as usize).is_none() {
                return Err(DomainError::Arithmetic {
                    detail: ArithmeticFault::OutOfRange,
                });
            }
            world
                .firms
                .get_mut(*firm)
                .unwrap()
                .policies
                .quality_budgets_cents
                .insert(*product, *amount_cents);
            Ok(())
        }
        CommandIntent::SetResearchBudget { firm, amount_cents } => {
            require_control(world, actor, *firm)?;
            if *amount_cents < 0 {
                return Err(DomainError::Arithmetic {
                    detail: ArithmeticFault::OutOfRange,
                });
            }
            world
                .firms
                .get_mut(*firm)
                .unwrap()
                .policies
                .research_budget_cents = *amount_cents;
            Ok(())
        }
        CommandIntent::OfferContract {
            buyer,
            seller,
            product,
            from_region,
            to_region,
            quantity_lots,
            price_cents,
            weeks,
            penalty_bps,
            escrow_cents,
        } => {
            require_control(world, actor, *buyer)?;
            if *quantity_lots <= 0 || *price_cents <= 0 || *weeks == 0 {
                return Err(DomainError::Arithmetic {
                    detail: ArithmeticFault::OutOfRange,
                });
            }
            let reference = reference_price(dataset, *product)?;
            // The stored contract regions are indexed during freight settlement, so they must
            // be valid here or a later week would panic.
            require_region(world, *from_region)?;
            require_region(world, *to_region)?;
            if *price_cents * 100 < reference * 80 || *price_cents * 100 > reference * 120 {
                return Err(DomainError::SolvencyRestriction {
                    entity: buyer.0,
                    reason: SolvencyReason::CoverageTooLow,
                });
            }
            firm_ref(world, *seller)?;
            if *escrow_cents > 0 {
                spend_firm_cash(world, *buyer, *escrow_cents, "contract escrow")?;
            }
            let contract = crate::state::Contract {
                buyer: *buyer,
                seller: *seller,
                product: *product,
                from_region: *from_region,
                to_region: *to_region,
                quantity_weekly: MilliLots::from_lots(*quantity_lots),
                price_cents: *price_cents,
                penalty_bps: *penalty_bps,
                escrow_cents: *escrow_cents,
                remaining_weeks: *weeks,
                next_delivery: Tick(world.tick.0 + 1),
                status: crate::state::ContractStatus::Active,
                shortfalls: MilliLots::ZERO,
                auto_renew: false,
            };
            let handle = world.contracts.insert(contract);
            world
                .firms
                .get_mut(*buyer)
                .unwrap()
                .contracts_buy
                .push(handle);
            world
                .firms
                .get_mut(*seller)
                .unwrap()
                .contracts_sell
                .push(handle);
            Ok(())
        }
        CommandIntent::AcceptContract { contract } => {
            let entity = world
                .contracts
                .get(*contract)
                .ok_or(DomainError::InvalidEntity {
                    handle: contract.0,
                    kind: EntityKind::Contract,
                })?;
            require_control(world, actor, entity.seller)?;
            if let Some(stored) = world.contracts.get_mut(*contract) {
                stored.status = crate::state::ContractStatus::Active;
                stored.next_delivery = Tick(world.tick.0 + 1);
            }
            Ok(())
        }
        CommandIntent::CancelContract { contract } => {
            let entity = world
                .contracts
                .get(*contract)
                .ok_or(DomainError::InvalidEntity {
                    handle: contract.0,
                    kind: EntityKind::Contract,
                })?;
            require_control(world, actor, entity.buyer)?;
            let escrow = entity.escrow_cents;
            let buyer = entity.buyer;
            if let Some(stored) = world.contracts.get_mut(*contract) {
                stored.status = crate::state::ContractStatus::Cancelled;
                stored.escrow_cents = 0;
            }
            if escrow > 0 {
                release_firm_cash(world, buyer, escrow, "escrow refund");
            }
            Ok(())
        }
        CommandIntent::PlaceSpotOrder {
            firm,
            product,
            region,
            quantity_lots,
            max_price_cents,
        } => {
            require_control(world, actor, *firm)?;
            if *quantity_lots <= 0 || *max_price_cents <= 0 {
                return Err(DomainError::Arithmetic {
                    detail: ArithmeticFault::OutOfRange,
                });
            }
            require_region(world, *region)?;
            let qty = MilliLots::from_lots(*quantity_lots);
            // Cross-region spot buys dispatch a shipment; local buys settle next week. The seller
            // is a producer of the good, nearest by freight then lowest handle: a firm holding
            // the good only as an input is never stripped of it.
            let produces = |entity: &Firm| {
                entity.facilities.iter().any(|facility| {
                    world
                        .facilities
                        .get(*facility)
                        .map(|f| {
                            dataset.recipes[f.recipe as usize]
                                .outputs()
                                .any(|(id, _)| dataset.product_index.get(id) == Some(product))
                        })
                        .unwrap_or(false)
                })
            };
            // Goods sit where they were made, which need not be the seller's headquarters.
            let source = world
                .firms
                .iter()
                .filter(|(_, entity)| entity.operative() && produces(entity))
                .flat_map(|(handle, entity)| {
                    entity
                        .inventory
                        .iter()
                        .filter(|((good, from), lot)| {
                            *good == *product && *from != *region && lot.qty.0 > 0
                        })
                        .map(move |((_, from), _)| (handle, *from))
                })
                .min_by_key(|(handle, from)| {
                    (
                        crate::economy::freight::freight_cost(dataset, *from, *region, qty),
                        *handle,
                        *from,
                    )
                });
            if let Some((seller, seller_region)) = source {
                let available = world
                    .firms
                    .get(seller)
                    .map(|f| f.stock(*product, seller_region))
                    .unwrap_or_default();
                let deliver = qty.min(available);
                if deliver.0 > 0 {
                    let goods_value = deliver
                        .value_at(Cents(*max_price_cents))
                        .unwrap_or_default()
                        .0;
                    let freight = crate::economy::freight::quoted(
                        world,
                        dataset,
                        *firm,
                        *product,
                        seller_region,
                        *region,
                        deliver,
                    );
                    // Reserve the goods and the freight bill, so the buyer cannot overdraw.
                    spend_firm_cash(world, *firm, goods_value + freight, "spot reserve")?;
                    let mut carry = 0i64;
                    let carrying = world
                        .firms
                        .get_mut(seller)
                        .map(|f| {
                            f.stock_lot_mut(*product, seller_region)
                                .issue(deliver, &mut carry)
                                .0
                        })
                        .unwrap_or(0);
                    // The seller is paid the goods value; freight is the buyer's own cost.
                    if let Some(entity) = world.firms.get_mut(seller) {
                        let _ = entity.book.commit(
                            world.tick,
                            Txn::new()
                                .debit(Account::Cash, goods_value, "spot sale")
                                .credit(Account::Revenue, goods_value, "spot sale")
                                .credit(Account::Inventory, carrying, "spot cogs")
                                .debit(Account::CostOfGoods, carrying, "spot cogs"),
                        );
                    }
                    // The buyer pays the reserved goods value out of restricted cash.
                    if let Some(entity) = world.firms.get_mut(*firm) {
                        let _ = entity.book.commit(
                            world.tick,
                            Txn::new()
                                .credit(Account::RestrictedCash, goods_value, "spot purchase")
                                .debit(Account::Inventory, goods_value, "spot purchase"),
                        );
                    }
                    release_firm_cash(world, *firm, freight, "spot freight release");
                    let booked = crate::economy::logistics::book(
                        world,
                        dataset,
                        *firm,
                        *product,
                        seller_region,
                        *region,
                        deliver,
                        "spot freight",
                    );
                    world.shipments.push(crate::state::Shipment {
                        seller,
                        buyer: *firm,
                        product: *product,
                        quantity: deliver,
                        from_region: seller_region,
                        to_region: *region,
                        arrive: Tick(world.tick.0 + booked.weeks),
                        unit_price_cents: *max_price_cents,
                        goods_value_cents: goods_value,
                        freight_cents: booked.cents,
                        margin_cents: 0,
                    });
                    return Ok(());
                }
            }
            Ok(())
        }
        CommandIntent::MakeIntercompanyLoan {
            lender,
            borrower,
            principal_cents,
            rate_bps,
            weeks,
        } => {
            require_control(world, actor, *lender)?;
            require_control(world, actor, *borrower)?;
            if *principal_cents <= 0 || *rate_bps <= 0 || *weeks == 0 {
                return Err(DomainError::Arithmetic {
                    detail: ArithmeticFault::OutOfRange,
                });
            }
            if ownership::would_create_cycle(world, *lender, *borrower) {
                return Err(DomainError::OwnershipCycle {
                    buyer: lender.0,
                    target: borrower.0,
                });
            }
            let cash = firm_ref(world, *lender)?.book.cash();
            if cash < *principal_cents {
                return Err(DomainError::InsufficientCash {
                    entity: lender.0,
                    required: *principal_cents,
                    available: cash,
                });
            }
            let _ = world.firms.get_mut(*lender).unwrap().book.commit(
                world.tick,
                Txn::new()
                    .credit(Account::Cash, *principal_cents, "intercompany loan")
                    .debit(Account::Receivables, *principal_cents, "intercompany loan"),
            );
            let _ = world.firms.get_mut(*borrower).unwrap().book.commit(
                world.tick,
                Txn::new()
                    .debit(Account::Cash, *principal_cents, "intercompany loan")
                    .credit(Account::Loans, *principal_cents, "intercompany loan"),
            );
            let loan = Loan {
                borrower: *borrower,
                lender: Lender::Firm(*lender),
                principal_remaining_cents: *principal_cents,
                rate_bps: *rate_bps,
                weekly_principal_cents: *principal_cents / *weeks as i64,
                remaining_weeks: *weeks,
                collateral: None,
                secured: false,
                created: world.tick,
                carry: 0,
                defaulted: false,
                arrears_cents: 0,
            };
            let handle = world.loans.insert(loan);
            world.firms.get_mut(*borrower).unwrap().loans.push(handle);
            Ok(())
        }
        CommandIntent::SetTransferContract {
            buyer,
            seller,
            product,
            quantity_lots,
            price_cents,
            weeks,
        } => {
            require_control(world, actor, *buyer)?;
            require_control(world, actor, *seller)?;
            let reference = reference_price(dataset, *product)?;
            if *price_cents * 100 < reference * 80 || *price_cents * 100 > reference * 120 {
                return Err(DomainError::SolvencyRestriction {
                    entity: buyer.0,
                    reason: SolvencyReason::CoverageTooLow,
                });
            }
            let contract = crate::state::Contract {
                buyer: *buyer,
                seller: *seller,
                product: *product,
                from_region: world.firms.get(*seller).map(|f| f.region).unwrap_or(0),
                to_region: world.firms.get(*buyer).map(|f| f.region).unwrap_or(0),
                quantity_weekly: MilliLots::from_lots(*quantity_lots),
                price_cents: *price_cents,
                penalty_bps: 500,
                escrow_cents: 0,
                remaining_weeks: *weeks,
                next_delivery: Tick(world.tick.0 + 1),
                status: crate::state::ContractStatus::Active,
                shortfalls: MilliLots::ZERO,
                auto_renew: false,
            };
            let handle = world.contracts.insert(contract);
            world
                .firms
                .get_mut(*buyer)
                .unwrap()
                .contracts_buy
                .push(handle);
            world
                .firms
                .get_mut(*seller)
                .unwrap()
                .contracts_sell
                .push(handle);
            Ok(())
        }
        CommandIntent::GrantGuarantee {
            guarantor,
            beneficiary,
            claim_cents,
            max_cents,
        } => {
            require_control(world, actor, *guarantor)?;
            if *max_cents <= 0 || *claim_cents <= 0 || claim_cents > max_cents {
                return Err(DomainError::Arithmetic {
                    detail: ArithmeticFault::OutOfRange,
                });
            }
            let capacity = firm_ref(world, *guarantor)?.book.net_tangible_assets() / 2;
            if *max_cents > capacity {
                return Err(DomainError::SolvencyRestriction {
                    entity: guarantor.0,
                    reason: SolvencyReason::CoverageTooLow,
                });
            }
            world
                .firms
                .get_mut(*guarantor)
                .unwrap()
                .guarantees
                .push(crate::state::Guarantee {
                    beneficiary: *beneficiary,
                    claim_cents: *claim_cents,
                    max_cents: *max_cents,
                });
            Ok(())
        }
        CommandIntent::PlaceShareOrder {
            investor,
            firm,
            buy,
            qty,
            limit_price_cents,
        } => {
            let holder = if *investor {
                HolderId::Investor
            } else {
                HolderId::Firm(Handle(actor))
            };
            if *investor && actor != INVESTOR_ACTOR {
                return Err(DomainError::NoAuthority {
                    actor,
                    reason: AuthorityReason::NotOwner,
                });
            }
            equity::trade_float(
                world,
                holder,
                *firm,
                if *buy {
                    crate::state::OrderSide::Buy
                } else {
                    crate::state::OrderSide::Sell
                },
                *qty,
                *limit_price_cents,
            )?;
            Ok(())
        }
        CommandIntent::IssueShares {
            firm,
            qty,
            price_cents,
            buyer_outside,
        } => {
            require_control(world, actor, *firm)?;
            // A large issuance (more than ten percent of the issue) needs three board seats.
            let issued = firm_ref(world, *firm)?.shares.issued.max(1);
            if *qty > issued / 10 && !governance::large_action_authorised(world, *firm) {
                return Err(DomainError::NoAuthority {
                    actor,
                    reason: AuthorityReason::BoardApprovalRequired,
                });
            }
            equity::issue_shares(
                world,
                *firm,
                *qty,
                *price_cents,
                HolderId::Outside(*buyer_outside),
            )?;
            Ok(())
        }
        CommandIntent::RepurchaseShares { firm, qty } => {
            require_control(world, actor, *firm)?;
            equity::repurchase(world, *firm, *qty)?;
            Ok(())
        }
        CommandIntent::RetireTreasury { firm, qty } => {
            require_control(world, actor, *firm)?;
            let treasury = firm_ref(world, *firm)?.shares.treasury();
            if *qty <= 0 || *qty > treasury {
                return Err(DomainError::InsufficientStock {
                    product: 0,
                    required: *qty,
                    available: treasury,
                });
            }
            if let Some(entity) = world.firms.get_mut(*firm) {
                let lot = entity.shares.holders.get_mut(&HolderId::Treasury).unwrap();
                lot.qty -= qty;
                if lot.qty == 0 {
                    entity.shares.holders.remove(&HolderId::Treasury);
                }
                entity.shares.issued -= qty;
            }
            Ok(())
        }
        CommandIntent::PayDividend { firm, amount_cents } => {
            require_control(world, actor, *firm)?;
            equity::pay_dividend(world, *firm, *amount_cents)?;
            Ok(())
        }
        CommandIntent::LaunchIPO {
            firm,
            new_shares,
            price_cents,
        } => {
            require_control(world, actor, *firm)?;
            equity::launch_ipo(world, *firm, *new_shares, *price_cents)?;
            Ok(())
        }
        CommandIntent::CallMeeting { firm } => {
            require_control(world, actor, *firm)?;
            let shares = &firm_ref(world, *firm)?.shares;
            let eligible = shares.eligible_votes();
            if shares.qty(HolderId::Investor) * 2 <= eligible && actor == INVESTOR_ACTOR {
                return Err(DomainError::NoAuthority {
                    actor,
                    reason: AuthorityReason::NotOwner,
                });
            }
            world.firms.get_mut(*firm).unwrap().board.next_meeting = Tick(world.tick.0 + 4);
            Ok(())
        }
        CommandIntent::NominateCEO { firm, investor } => {
            require_control(world, actor, *firm)?;
            let seats = world
                .firms
                .get(*firm)
                .map(|f| f.board.seats_held(HolderId::Investor))
                .unwrap_or(0);
            if *investor && seats < 3 {
                return Err(DomainError::NoAuthority {
                    actor,
                    reason: AuthorityReason::BoardApprovalRequired,
                });
            }
            world.firms.get_mut(*firm).unwrap().board.ceo = Some(if *investor {
                crate::state::CeoRef::Investor
            } else {
                crate::state::CeoRef::Manager(0)
            });
            Ok(())
        }
        CommandIntent::CastVote {
            firm,
            vote_id,
            approve,
        } => {
            require_control(world, actor, *firm)?;
            if let Some(entity) = world.firms.get_mut(*firm)
                && let Some(vote) = entity
                    .board
                    .pending_votes
                    .iter_mut()
                    .find(|vote| vote.id == *vote_id)
            {
                if *approve {
                    vote.yes += 1;
                } else {
                    vote.no += 1;
                }
            }
            Ok(())
        }
        CommandIntent::ProposeBoardAction { firm, subject } => {
            require_control(world, actor, *firm)?;
            let deadline = Tick(world.tick.0 + 4);
            let entity = world.firms.get_mut(*firm).unwrap();
            governance::queue_vote(entity, subject, deadline);
            Ok(())
        }
        CommandIntent::AdoptPoisonPill { firm } => {
            require_control(world, actor, *firm)?;
            governance::adopt_poison_pill(world, actor, *firm)
        }
        CommandIntent::SolicitWhiteKnight { firm, ally } => {
            require_control(world, actor, *firm)?;
            crate::economy::plans::solicit_white_knight(world, *firm, *ally)
        }
        CommandIntent::RequestLoan { firm, amount_cents } => {
            require_control(world, actor, *firm)?;
            let capacity = crate::economy::credit::secured_capacity(world, *firm)
                + crate::economy::credit::unsecured_capacity(world, *firm);
            if *amount_cents <= 0 || *amount_cents > capacity {
                return Err(DomainError::SolvencyRestriction {
                    entity: firm.0,
                    reason: SolvencyReason::CoverageTooLow,
                });
            }
            let debt_after = firm_ref(world, *firm)?.book.debt() + *amount_cents;
            if governance::approval_required(world, *firm, debt_after, 0)
                && !governance::large_action_authorised(world, *firm)
            {
                return Err(DomainError::NoAuthority {
                    actor,
                    reason: AuthorityReason::BoardApprovalRequired,
                });
            }
            let grade = firm_ref(world, *firm)?.grade;
            let rate = world.macro_state.policy_rate_bps
                + crate::economy::macro_cycle::lending_premium_bps(world)
                + crate::economy::executives::spread_after_cut(world, *firm, grade.spread_bps());
            // The outside lenders hold the numeraire and lend it in the borrower's money.
            let amount_numeraire =
                crate::economy::fx::firm_to_numeraire_world(world, *firm, *amount_cents);
            let lender_index = (0..world.outside.lenders.len())
                .find(|index| world.outside.lenders[*index].capital_cents >= amount_numeraire)
                .ok_or(DomainError::InsufficientCash {
                    entity: 0,
                    required: *amount_cents,
                    available: 0,
                })?;
            world.outside.lenders[lender_index].capital_cents -= amount_numeraire;
            let _ = world.firms.get_mut(*firm).unwrap().book.commit(
                world.tick,
                Txn::new()
                    .debit(Account::Cash, *amount_cents, "loan")
                    .credit(Account::Loans, *amount_cents, "loan"),
            );
            let loan = Loan {
                borrower: *firm,
                lender: Lender::Outside(lender_index as u32),
                principal_remaining_cents: *amount_cents,
                rate_bps: rate,
                weekly_principal_cents: *amount_cents / 104,
                remaining_weeks: 104,
                collateral: None,
                secured: false,
                created: world.tick,
                carry: 0,
                defaulted: false,
                arrears_cents: 0,
            };
            let handle = world.loans.insert(loan);
            world.firms.get_mut(*firm).unwrap().loans.push(handle);
            Ok(())
        }
        CommandIntent::AcceptLoanQuote {
            firm,
            amount_cents,
            rate_bps,
            weeks,
        } => {
            require_control(world, actor, *firm)?;
            // A quote is the lender's price, not the borrower's: the rate must be at least the
            // policy rate plus the borrower's grade spread, the term between a quarter and five
            // years, and the amount inside secured plus unsecured capacity.
            if *amount_cents <= 0 || *rate_bps <= 0 || !(13..=260).contains(weeks) {
                return Err(DomainError::Arithmetic {
                    detail: ArithmeticFault::OutOfRange,
                });
            }
            let quoted = world.macro_state.policy_rate_bps
                + crate::economy::macro_cycle::lending_premium_bps(world)
                + crate::economy::executives::spread_after_cut(
                    world,
                    *firm,
                    firm_ref(world, *firm)?.grade.spread_bps(),
                );
            if *rate_bps < quoted {
                return Err(DomainError::SolvencyRestriction {
                    entity: firm.0,
                    reason: SolvencyReason::CreditGradeTooLow,
                });
            }
            let capacity = crate::economy::credit::secured_capacity(world, *firm)
                + crate::economy::credit::unsecured_capacity(world, *firm);
            if *amount_cents > capacity {
                return Err(DomainError::SolvencyRestriction {
                    entity: firm.0,
                    reason: SolvencyReason::CoverageTooLow,
                });
            }
            let debt_after = firm_ref(world, *firm)?.book.debt() + *amount_cents;
            if governance::approval_required(world, *firm, debt_after, 0)
                && !governance::large_action_authorised(world, *firm)
            {
                return Err(DomainError::NoAuthority {
                    actor,
                    reason: AuthorityReason::BoardApprovalRequired,
                });
            }
            // The outside lenders hold the numeraire and lend it in the borrower's money.
            let amount_numeraire =
                crate::economy::fx::firm_to_numeraire_world(world, *firm, *amount_cents);
            let lender_index = (0..world.outside.lenders.len())
                .find(|index| world.outside.lenders[*index].capital_cents >= amount_numeraire)
                .ok_or(DomainError::InsufficientCash {
                    entity: 0,
                    required: *amount_cents,
                    available: 0,
                })?;
            world.outside.lenders[lender_index].capital_cents -= amount_numeraire;
            let _ = world.firms.get_mut(*firm).unwrap().book.commit(
                world.tick,
                Txn::new()
                    .debit(Account::Cash, *amount_cents, "loan")
                    .credit(Account::Loans, *amount_cents, "loan"),
            );
            let loan = Loan {
                borrower: *firm,
                lender: Lender::Outside(lender_index as u32),
                principal_remaining_cents: *amount_cents,
                rate_bps: *rate_bps,
                weekly_principal_cents: *amount_cents / *weeks as i64,
                remaining_weeks: *weeks,
                collateral: None,
                secured: false,
                created: world.tick,
                carry: 0,
                defaulted: false,
                arrears_cents: 0,
            };
            let handle = world.loans.insert(loan);
            world.firms.get_mut(*firm).unwrap().loans.push(handle);
            Ok(())
        }
        CommandIntent::RepayLoan { loan, amount_cents } => {
            let entity = world.loans.get(*loan).ok_or(DomainError::InvalidEntity {
                handle: loan.0,
                kind: EntityKind::Loan,
            })?;
            require_control(world, actor, entity.borrower)?;
            let payment = (*amount_cents).min(entity.principal_remaining_cents);
            let cash = firm_ref(world, entity.borrower)?.book.cash();
            if cash < payment {
                return Err(DomainError::InsufficientCash {
                    entity: entity.borrower.0,
                    required: payment,
                    available: cash,
                });
            }
            crate::economy::credit::repay(world, *loan, payment);
            Ok(())
        }
        CommandIntent::IssueBond {
            firm,
            principal_cents,
            coupon_bps,
            weeks,
        } => {
            require_control(world, actor, *firm)?;
            // `coupon_bps` is the most the issuer will pay; zero takes the market price.
            structure::issue_bond(world, *firm, *principal_cents, *weeks, *coupon_bps)?;
            Ok(())
        }
        CommandIntent::PlaceBondOrder {
            bond,
            investor,
            qty,
        } => {
            if !*investor || actor != INVESTOR_ACTOR {
                return Err(DomainError::NoAuthority {
                    actor,
                    reason: AuthorityReason::NotOwner,
                });
            }
            structure::trade_bond(world, *bond, *qty, true)
        }
        CommandIntent::SellBond { bond, qty } => {
            if actor != INVESTOR_ACTOR {
                return Err(DomainError::NoAuthority {
                    actor,
                    reason: AuthorityReason::NotOwner,
                });
            }
            structure::trade_bond(world, *bond, *qty, false)
        }
        CommandIntent::ProposeRestructuring { firm } => {
            require_control(world, actor, *firm)?;
            if !matches!(firm_ref(world, *firm)?.status, FirmStatus::PastDue { .. }) {
                return Err(DomainError::WrongPhase {
                    expected: "past_due",
                    actual: "operating",
                });
            }
            let debt = firm_ref(world, *firm)?.book.debt();
            if !insolvency::restructure_for_owner(world, dataset, *firm, debt) {
                return Err(DomainError::WrongPhase {
                    expected: "a plant that pays its way",
                    actual: "every plant loses money",
                });
            }
            Ok(())
        }
        CommandIntent::StartDiligence {
            buyer,
            target,
            kind,
            price_cents,
            max_shares,
        } => {
            require_control(world, actor, *buyer)?;
            deals::start(world, *buyer, *target, *kind, *price_cents, *max_shares)?;
            Ok(())
        }
        CommandIntent::FundTender { deal } => {
            let entity = world.deals.get(*deal).ok_or(DomainError::InvalidEntity {
                handle: deal.0,
                kind: EntityKind::Deal,
            })?;
            require_control(world, actor, entity.buyer)?;
            if let Some(stored) = world.deals.get_mut(*deal)
                && stored.state == crate::state::DealState::Draft
            {
                stored.state = crate::state::DealState::Funded;
            }
            Ok(())
        }
        CommandIntent::RespondTender { deal, accept } => {
            if actor != INVESTOR_ACTOR {
                return Err(DomainError::NoAuthority {
                    actor,
                    reason: AuthorityReason::NotOwner,
                });
            }
            deals::respond_tender(world, *deal, *accept)?;
            Ok(())
        }
        CommandIntent::WithdrawOffer { deal } => {
            let entity = world.deals.get(*deal).ok_or(DomainError::InvalidEntity {
                handle: deal.0,
                kind: EntityKind::Deal,
            })?;
            require_control(world, actor, entity.buyer)?;
            deals::withdraw(world, *deal)?;
            Ok(())
        }
        CommandIntent::ProposeMerger { deal } => {
            let entity = world.deals.get(*deal).ok_or(DomainError::InvalidEntity {
                handle: deal.0,
                kind: EntityKind::Deal,
            })?;
            require_control(world, actor, entity.buyer)?;
            if entity.state != crate::state::DealState::Settled {
                return Err(DomainError::WrongPhase {
                    expected: "settled",
                    actual: entity.state.key(),
                });
            }
            if !world
                .firms
                .get(entity.target)
                .map(|firm| firm.shares.meets_squeeze_out(HolderId::Firm(entity.buyer)))
                .unwrap_or(false)
            {
                return Err(DomainError::SolvencyRestriction {
                    entity: deal.0,
                    reason: SolvencyReason::CoverageTooLow,
                });
            }
            if !governance::large_action_authorised(world, entity.buyer) {
                return Err(DomainError::NoAuthority {
                    actor,
                    reason: AuthorityReason::BoardApprovalRequired,
                });
            }
            let (buyer, target, offer) = (entity.buyer, entity.target, entity.offer_price_cents);
            merge_into(world, buyer, target, offer)
        }
        CommandIntent::FoldInCompany { buyer, target } => {
            require_control(world, actor, *buyer)?;
            let (buyer, target) = (*buyer, *target);
            let held = world.firm(target).is_some_and(|firm| {
                firm.operative() && firm.shares.meets_squeeze_out(HolderId::Firm(buyer))
            });
            if !held {
                return Err(DomainError::SolvencyRestriction {
                    entity: target.0,
                    reason: SolvencyReason::CoverageTooLow,
                });
            }
            // A competition review or a remedy on any deal between the two stands in the way.
            if world.deals.iter().any(|(_, deal)| {
                deal.buyer == buyer
                    && deal.target == target
                    && (deal.review_required || deal.remedy_share_bps != 0)
            }) {
                return Err(DomainError::WrongPhase {
                    expected: "no_review_or_remedy",
                    actual: "reviewed",
                });
            }
            if !governance::large_action_authorised(world, buyer) {
                return Err(DomainError::NoAuthority {
                    actor,
                    reason: AuthorityReason::BoardApprovalRequired,
                });
            }
            merge_into(world, buyer, target, 0)
        }
        CommandIntent::SubmitRemedy {
            deal,
            divest_share_bps,
        } => {
            let entity = world.deals.get(*deal).ok_or(DomainError::InvalidEntity {
                handle: deal.0,
                kind: EntityKind::Deal,
            })?;
            require_control(world, actor, entity.buyer)?;
            deals::submit_remedy(world, *deal, *divest_share_bps)?;
            Ok(())
        }
        CommandIntent::SetDepositRate { bank, rate_bps } => {
            require_control(world, actor, *bank)?;
            if *rate_bps < 0 || *rate_bps > 1_500 {
                return Err(DomainError::Arithmetic {
                    detail: ArithmeticFault::OutOfRange,
                });
            }
            if let Some(entity) = world.firms.get_mut(*bank) {
                if entity.bank.is_none() {
                    entity.bank = Some(BankModel {
                        deposit_rate_bps: *rate_bps,
                        specialist_concentration: false,
                        depositors: Default::default(),
                    });
                } else if let Some(model) = entity.bank.as_mut() {
                    model.deposit_rate_bps = *rate_bps;
                }
            }
            Ok(())
        }
        CommandIntent::DepositFunds {
            bank,
            firm,
            amount_cents,
        } => {
            require_control(world, actor, *firm)?;
            crate::economy::banking::deposit(world, *bank, HolderId::Firm(*firm), *amount_cents)?;
            Ok(())
        }
        CommandIntent::WithdrawFunds {
            bank,
            firm,
            amount_cents,
        } => {
            require_control(world, actor, *firm)?;
            crate::economy::banking::withdraw(world, *bank, HolderId::Firm(*firm), *amount_cents)?;
            Ok(())
        }
        CommandIntent::ApproveLoan {
            bank,
            borrower,
            amount_cents,
        } => {
            require_control(world, actor, *bank)?;
            crate::economy::banking::approve_loan(world, *bank, *borrower, *amount_cents)?;
            Ok(())
        }
        CommandIntent::QuotePolicy {
            insurer,
            facility,
            limit_cents,
            deductible_cents,
        } => {
            let region = world
                .facilities
                .get(*facility)
                .ok_or(DomainError::InvalidEntity {
                    handle: facility.0,
                    kind: EntityKind::Facility,
                })?
                .region;
            crate::economy::insurance::quote(world, *insurer, region, *limit_cents)?;
            if *deductible_cents < 0 {
                return Err(DomainError::Arithmetic {
                    detail: ArithmeticFault::OutOfRange,
                });
            }
            Ok(())
        }
        CommandIntent::BindPolicy {
            insurer,
            insured,
            facility,
            limit_cents,
            deductible_cents,
        } => {
            require_control(world, actor, *insured)?;
            crate::economy::insurance::bind(
                world,
                *insurer,
                *insured,
                *facility,
                *limit_cents,
                *deductible_cents,
            )?;
            Ok(())
        }
        CommandIntent::CancelPolicy { policy } => {
            let entity = world
                .insurance
                .get(*policy)
                .ok_or(DomainError::InvalidEntity {
                    handle: policy.0,
                    kind: EntityKind::Policy,
                })?;
            require_control(world, actor, entity.insured)?;
            if let Some(stored) = world.insurance.get_mut(*policy) {
                stored.status = crate::state::PolicyStatus::Expired;
            }
            Ok(())
        }
        CommandIntent::SetUnderwritingLimit {
            insurer,
            specialist,
        } => {
            require_control(world, actor, *insurer)?;
            if let Some(entity) = world.firms.get_mut(*insurer)
                && let Some(model) = entity.insurer.as_mut()
            {
                model.specialist_concentration = *specialist;
            }
            Ok(())
        }
        CommandIntent::RespondBargaining {
            firm,
            choice,
            offer_cents,
        } => {
            require_control(world, actor, *firm)?;
            match choice {
                BargainingChoice::Accept => {
                    unions::accept(world, *firm);
                }
                BargainingChoice::Counter => {
                    if !unions::counter(world, *firm, *offer_cents) {
                        world.pending_pause = Some("union_counter_rejected".to_owned());
                    }
                }
                BargainingChoice::Reject => unions::reject(world, *firm),
            }
            Ok(())
        }
        CommandIntent::ProposeSettlement { firm, amount_cents } => {
            require_control(world, actor, *firm)?;
            let current = firm_ref(world, *firm)?.union.demand_cents;
            if *amount_cents * 100 < current * 95 {
                return Err(DomainError::SolvencyRestriction {
                    entity: firm.0,
                    reason: SolvencyReason::CoverageTooLow,
                });
            }
            unions::settle_payment(world, *firm, *amount_cents);
            if let Some(entity) = world.firms.get_mut(*firm) {
                entity.union.state = crate::state::BargainState::Idle;
                entity.union.last_demand_week = world.tick.0;
            }
            Ok(())
        }
        CommandIntent::SetSectorFocus {
            firm,
            primary,
            secondary,
        } => {
            require_control(world, actor, *firm)?;
            crate::economy::operations::set_focus(world, *firm, *primary, *secondary)?;
            Ok(())
        }
        CommandIntent::SetStockTarget {
            facility,
            weeks,
            seasonal,
        } => {
            let owner = world
                .facilities
                .get(*facility)
                .map(|entity| entity.firm)
                .ok_or(DomainError::InvalidEntity {
                    handle: facility.0,
                    kind: EntityKind::Facility,
                })?;
            require_control(world, actor, owner)?;
            if !(0..=crate::economy::storage::MAX_STOCK_WEEKS).contains(weeks) {
                return Err(DomainError::Arithmetic {
                    detail: ArithmeticFault::OutOfRange,
                });
            }
            if let Some(stored) = world.facilities.get_mut(*facility) {
                stored.stock_plan = crate::economy::storage::StockPlan {
                    weeks: *weeks,
                    seasonal: *seasonal,
                };
            }
            Ok(())
        }
        CommandIntent::BuyToStore {
            firm,
            product,
            region,
            lots,
            limit_bps,
        } => {
            require_control(world, actor, *firm)?;
            reference_price(dataset, *product)?;
            let valid = *lots >= 1
                && *lots <= crate::economy::storage::MAX_ORDER_LOTS
                && (5_000..=20_000).contains(limit_bps)
                && (*region as usize) < world.regions.len()
                && dataset.products[*product as usize].kind == cw_data::ProductKind::Goods;
            if !valid {
                return Err(DomainError::Arithmetic {
                    detail: ArithmeticFault::OutOfRange,
                });
            }
            if !crate::economy::storage::place_order(
                world, dataset, *firm, *product, *region, *lots, *limit_bps,
            ) {
                return Err(DomainError::WrongPhase {
                    expected: "a free buy order slot",
                    actual: "all buy orders in use",
                });
            }
            Ok(())
        }
        CommandIntent::SellFromStore {
            firm,
            product,
            region,
            lots,
        } => {
            require_control(world, actor, *firm)?;
            reference_price(dataset, *product)?;
            if *lots < 0 || *lots > crate::economy::storage::MAX_ORDER_LOTS * 4 {
                return Err(DomainError::Arithmetic {
                    detail: ArithmeticFault::OutOfRange,
                });
            }
            crate::economy::storage::release(world, *firm, *product, *region, *lots);
            Ok(())
        }
        CommandIntent::SetShippingPolicy {
            facility,
            kind,
            mode,
            carrier,
        } => {
            let owner = world
                .facilities
                .get(*facility)
                .map(|entity| entity.firm)
                .ok_or(DomainError::InvalidEntity {
                    handle: facility.0,
                    kind: EntityKind::Facility,
                })?;
            require_control(world, actor, owner)?;
            let kind = crate::economy::logistics::ShipKind::from_code(*kind).ok_or(
                DomainError::Arithmetic {
                    detail: ArithmeticFault::OutOfRange,
                },
            )?;
            crate::economy::logistics::set_policy(
                world,
                dataset,
                *facility,
                crate::economy::logistics::ShipPolicy {
                    kind,
                    mode: *mode,
                    carrier: *carrier,
                },
            )
        }
        CommandIntent::SetCarrierLanes { facility, regions } => {
            let owner = world
                .facilities
                .get(*facility)
                .map(|entity| entity.firm)
                .ok_or(DomainError::InvalidEntity {
                    handle: facility.0,
                    kind: EntityKind::Facility,
                })?;
            require_control(world, actor, owner)?;
            crate::economy::logistics::set_serves(world, dataset, *facility, regions.clone())
        }
        CommandIntent::SetCarrierLane { facility, region } => {
            let owner = world
                .facilities
                .get(*facility)
                .map(|entity| entity.firm)
                .ok_or(DomainError::InvalidEntity {
                    handle: facility.0,
                    kind: EntityKind::Facility,
                })?;
            require_control(world, actor, owner)?;
            crate::economy::logistics::set_serves(
                world,
                dataset,
                *facility,
                region.iter().copied().collect(),
            )
        }
        CommandIntent::ReserveLane {
            firm,
            from,
            to,
            mode,
            lots,
            weeks,
        } => {
            require_control(world, actor, *firm)?;
            require_region(world, *from)?;
            require_region(world, *to)?;
            crate::economy::logistics::reserve_lane(
                world, dataset, *firm, *from, *to, *mode, *lots, *weeks,
            )
            .map(|_| ())
        }
        CommandIntent::SetLogisticsBudget { firm, amount_cents } => {
            require_control(world, actor, *firm)?;
            if *amount_cents < 0 {
                return Err(DomainError::Arithmetic {
                    detail: ArithmeticFault::OutOfRange,
                });
            }
            world
                .firms
                .get_mut(*firm)
                .unwrap()
                .policies
                .logistics_budget_cents = *amount_cents;
            Ok(())
        }
        CommandIntent::RaidMarket {
            firm,
            target,
            region,
            industry,
            budget_cents,
        } => {
            require_control(world, actor, *firm)?;
            require_region(world, *region)?;
            firm_ref(world, *target)?;
            // Under a warning period the raid is announced and resolves weeks later against the
            // defence the target has by then; without one it resolves at once.
            if sectors::raid_warning_weeks(dataset) > 0 {
                sectors::announce_raid(
                    world,
                    dataset,
                    *firm,
                    *target,
                    *region,
                    *industry,
                    *budget_cents,
                )?;
            } else {
                sectors::raid(
                    world,
                    dataset,
                    *firm,
                    *target,
                    *region,
                    *industry,
                    *budget_cents,
                )?;
            }
            Ok(())
        }
        CommandIntent::AbandonRaid {
            firm,
            target,
            region,
            industry,
        } => {
            require_control(world, actor, *firm)?;
            sectors::abandon_raid(world, dataset, *firm, *target, *region, *industry)?;
            Ok(())
        }
        CommandIntent::FileLobbyRequest {
            firm,
            region,
            request,
        } => {
            require_control(world, actor, *firm)?;
            policy::file_request(world, *firm, *region, *request)?;
            Ok(())
        }
        CommandIntent::RespondEvent { event, choice } => {
            // Only whoever runs the addressed company may answer its card; a card with no
            // company subject belongs to the investor.
            let subject = world
                .events
                .pending
                .iter()
                .find(|pending| pending.id == *event)
                .and_then(|pending| pending.subject_firm);
            match subject {
                // The investor answers for every company it ultimately controls, including a
                // subsidiary it runs through a parent.
                Some(firm)
                    if actor == INVESTOR_ACTOR
                        && crate::economy::events_engine::player_side(world, firm) => {}
                Some(firm) if world.firms.contains(firm) => require_control(world, actor, firm)?,
                _ if actor != INVESTOR_ACTOR => {
                    return Err(DomainError::NoAuthority {
                        actor,
                        reason: AuthorityReason::NotOwner,
                    });
                }
                _ => {}
            }
            crate::economy::events_engine::respond(world, dataset, *event, choice)?;
            Ok(())
        }
        CommandIntent::SetTransferPrice {
            firm,
            region,
            industry,
            bps,
        } => {
            require_control(world, actor, *firm)?;
            structure::set_transfer(world, dataset, *firm, *region, *industry, *bps)
        }
        CommandIntent::CarveOutDivision {
            firm,
            region,
            industry,
            name,
        } => {
            require_control(world, actor, *firm)?;
            if name.trim().is_empty() || name.len() > 60 {
                return Err(DomainError::Arithmetic {
                    detail: ArithmeticFault::OutOfRange,
                });
            }
            structure::carve_out(world, dataset, *firm, *region, *industry, name.clone())?;
            Ok(())
        }
        CommandIntent::ListSubsidiary { firm, stake_bps } => {
            let parent = structure::controlling_parent(world, *firm)?;
            require_control(world, actor, parent)?;
            structure::list_subsidiary(world, *firm, *stake_bps)?;
            Ok(())
        }
        CommandIntent::SpinOffSubsidiary { firm } => {
            let parent = structure::controlling_parent(world, *firm)?;
            require_control(world, actor, parent)?;
            structure::spin_off(world, *firm)
        }
        CommandIntent::FormJointVenture {
            firm,
            partner,
            region,
            recipe,
            blocks,
            stake_bps,
            name,
        } => {
            require_control(world, actor, *firm)?;
            // A partner the actor does not run must be willing: a rival with the cash agrees;
            // the player's own companies need the player's say.
            if !crate::economy::events_engine::player_side(world, *partner)
                && structure::temperament(world, dataset, *partner).partnering < 3_000
            {
                return Err(DomainError::NoAuthority {
                    actor: partner.0,
                    reason: AuthorityReason::NotOwner,
                });
            }
            if name.trim().is_empty() || name.len() > 60 {
                return Err(DomainError::Arithmetic {
                    detail: ArithmeticFault::OutOfRange,
                });
            }
            structure::form_jv(
                world,
                dataset,
                *firm,
                *partner,
                *region,
                *recipe,
                *blocks,
                *stake_bps,
                name.clone(),
            )?;
            Ok(())
        }
        CommandIntent::RespondActivist { campaign, stance } => {
            if actor != INVESTOR_ACTOR {
                return Err(DomainError::NoAuthority {
                    actor,
                    reason: AuthorityReason::NotOwner,
                });
            }
            structure::respond_campaign(world, dataset, *campaign, *stance)
        }
        CommandIntent::WindDown { firm } => {
            require_control(world, actor, *firm)?;
            if let Some(reason) = crate::economy::insolvency::wind_down_blocker(world, *firm) {
                return Err(DomainError::WrongPhase {
                    expected: "a solvent company with no working plant",
                    actual: reason,
                });
            }
            crate::economy::insolvency::wind_down(world, *firm, dataset);
            Ok(())
        }
        CommandIntent::ChooseMandate { firm, pick } => {
            require_control(world, actor, *firm)?;
            crate::economy::chapters::choose(world, *firm, *pick)
        }
        CommandIntent::HireExecutive { firm, post, person } => {
            require_control(world, actor, *firm)?;
            let post = executive_post(*post)?;
            crate::economy::executives::hire(world, *firm, post, *person)
        }
        CommandIntent::DismissExecutive { firm, post } => {
            require_control(world, actor, *firm)?;
            let post = executive_post(*post)?;
            crate::economy::executives::dismiss(world, *firm, post).map(|_| ())
        }
        CommandIntent::PoachExecutive {
            firm,
            from,
            post,
            offer_cents,
        } => {
            require_control(world, actor, *firm)?;
            let post = executive_post(*post)?;
            crate::economy::executives::poach(world, *firm, *from, post, *offer_cents)
        }
        CommandIntent::GiveGuidance {
            firm,
            low_cents,
            high_cents,
        } => {
            require_control(world, actor, *firm)?;
            crate::economy::earnings::give_guidance(world, *firm, *low_cents, *high_cents)
        }
        CommandIntent::GiveToCandidate {
            firm,
            office,
            candidate,
            cents,
        } => {
            require_control(world, actor, *firm)?;
            crate::economy::civics::give(world, *firm, *office, *candidate, *cents).map_err(
                |reason| match reason {
                    "insufficient_cash" => DomainError::InsufficientCash {
                        entity: firm.0,
                        required: *cents,
                        available: firm_ref(world, *firm)
                            .map(|f| f.book.cash().max(0))
                            .unwrap_or(0),
                    },
                    "no_race" | "no_candidate" => DomainError::InvalidEntity {
                        handle: *office as u64,
                        kind: EntityKind::Region,
                    },
                    _ => DomainError::WrongPhase {
                        expected: "open_campaign_within_cap",
                        actual: reason,
                    },
                },
            )
        }
        CommandIntent::BidOnTender {
            firm,
            tender,
            price_cents,
            weeks,
        } => {
            require_control(world, actor, *firm)?;
            crate::economy::civics::bid(world, dataset, *firm, *tender, *price_cents, *weeks)
                .map_err(|reason| match reason {
                    "no_tender" => DomainError::InvalidEntity {
                        handle: *tender as u64,
                        kind: EntityKind::Region,
                    },
                    _ => DomainError::WrongPhase {
                        expected: "open_tender_within_limits",
                        actual: reason,
                    },
                })
        }
        CommandIntent::BuyOutVenture { venture, firm } => {
            require_control(world, actor, *firm)?;
            structure::buyout_jv(world, *venture, *firm)
        }
        CommandIntent::ListPlant { facility } => {
            let owner = world
                .facilities
                .get(*facility)
                .map(|entity| entity.firm)
                .ok_or(DomainError::InvalidEntity {
                    handle: facility.0,
                    kind: EntityKind::Facility,
                })?;
            require_control(world, actor, owner)?;
            crate::economy::auctions::list(world, dataset, *facility).map(|_| ())
        }
        CommandIntent::BidForPlant {
            firm,
            lot,
            price_cents,
        } => {
            require_control(world, actor, *firm)?;
            crate::economy::auctions::bid(world, *firm, *lot, *price_cents)
        }
        CommandIntent::AcceptPlantBid { lot } | CommandIntent::WithdrawListing { lot } => {
            let seller = world
                .auctions
                .lot(*lot)
                .filter(|entry| entry.route == crate::economy::auctions::LotRoute::Listing)
                .map(|entry| entry.seller)
                .ok_or(DomainError::InvalidEntity {
                    handle: *lot as u64,
                    kind: EntityKind::Facility,
                })?;
            require_control(world, actor, seller)?;
            if matches!(intent, CommandIntent::AcceptPlantBid { .. }) {
                crate::economy::auctions::accept(world, *lot)
            } else {
                crate::economy::auctions::withdraw(world, *lot)
            }
        }
        CommandIntent::ExitVenture { venture, firm } => {
            require_control(world, actor, *firm)?;
            structure::exit_jv(world, *venture, *firm)
        }
    }
}

/// Legal merger of `target` into `buyer`, which holds at least 90 percent of it: the last minority
/// holders are paid in cash at max(`offer_cents`, fair value), every target balance moves into the
/// buyer, the target's shares are retired and its plants, debt, contracts and policies reattach to
/// the buyer. Recorded in the merger log.
fn merge_into(
    world: &mut World,
    buyer: Handle,
    target: Handle,
    offer_cents: i64,
) -> DomainResult<()> {
    // Legal merger: move every target balance into the buyer, retire the target shares,
    // and reattach facilities, debt, contracts and policies to the surviving entity.
    if target == buyer {
        return Err(DomainError::OwnershipCycle {
            buyer: buyer.0,
            target: target.0,
        });
    }
    // Remaining minority holders are paid in cash before their shares are retired.
    let minority_cents = deals::minority_cost(world, buyer, target, offer_cents);
    let investor_shares = world
        .firm(target)
        .and_then(|firm| firm.shares.holders.get(&HolderId::Investor))
        .map(|lot| lot.qty)
        .unwrap_or(0);
    deals::buy_out(world, buyer, target, offer_cents)?;
    let now = world.tick;
    world
        .auctions
        .record_merger(crate::economy::auctions::MergerRecord {
            tick: now,
            buyer,
            target,
            minority_cents,
            investor_shares,
        });
    let target_book = firm_ref(world, target)?.book.clone();
    let investment_cost = world
        .firm(target)
        .and_then(|firm| firm.shares.holders.get(&HolderId::Firm(buyer)).copied())
        .map(|lot| lot.cost_cents)
        .unwrap_or(0);
    // Buyer takes every account, drops its investment in the target and books the
    // difference to retained earnings. The two postings each sum to zero.
    let mut buyer_txn = Txn::new();
    for account in Account::ALL {
        let balance = target_book.balance(account);
        if balance != 0 {
            buyer_txn = buyer_txn.signed(account, balance, "merger");
        }
    }
    buyer_txn = buyer_txn
        .signed(Account::Investments, -investment_cost, "merger stake")
        .signed(Account::RetainedEarnings, investment_cost, "merger stake");
    let _ = world
        .firms
        .get_mut(buyer)
        .unwrap()
        .book
        .commit(world.tick, buyer_txn);
    let mut target_txn = Txn::new();
    for account in Account::ALL {
        let balance = target_book.balance(account);
        if balance != 0 {
            target_txn = target_txn.signed(account, -balance, "merger");
        }
    }
    let _ = world
        .firms
        .get_mut(target)
        .unwrap()
        .book
        .commit(world.tick, target_txn);

    let facilities: Vec<Handle> = world
        .firm(target)
        .map(|firm| firm.facilities.clone())
        .unwrap_or_default();
    for facility in &facilities {
        if let Some(stored) = world.facilities.get_mut(*facility) {
            stored.firm = buyer;
        }
        let bidder = world.firms.get_mut(buyer).unwrap();
        if !bidder.facilities.contains(facility) {
            bidder.facilities.push(*facility);
        }
    }
    let contract_handles: Vec<Handle> = world
        .contracts
        .iter()
        .filter(|(_, contract)| contract.buyer == target || contract.seller == target)
        .map(|(handle, _)| handle)
        .collect();
    for handle in contract_handles {
        if let Some(contract) = world.contracts.get_mut(handle) {
            if contract.buyer == target {
                contract.buyer = buyer;
            }
            if contract.seller == target {
                contract.seller = buyer;
            }
        }
        let bidder = world.firms.get_mut(buyer).unwrap();
        if !bidder.contracts_buy.contains(&handle) && !bidder.contracts_sell.contains(&handle) {
            bidder.contracts_buy.push(handle);
        }
    }
    let loan_handles = world
        .firm(target)
        .map(|firm| firm.loans.clone())
        .unwrap_or_default();
    for handle in loan_handles {
        if let Some(loan) = world.loans.get_mut(handle) {
            loan.borrower = buyer;
        }
        let bidder = world.firms.get_mut(buyer).unwrap();
        if !bidder.loans.contains(&handle) {
            bidder.loans.push(handle);
        }
    }
    let bond_handles = world
        .firm(target)
        .map(|firm| firm.bonds.clone())
        .unwrap_or_default();
    for handle in bond_handles {
        if let Some(bond) = world.bonds.get_mut(handle) {
            bond.issuer = buyer;
        }
        let bidder = world.firms.get_mut(buyer).unwrap();
        if !bidder.bonds.contains(&handle) {
            bidder.bonds.push(handle);
        }
    }
    let policy_handles = world
        .firm(target)
        .map(|firm| firm.insurance.clone())
        .unwrap_or_default();
    for handle in policy_handles {
        if let Some(policy) = world.insurance.get_mut(handle) {
            if policy.insured == target {
                policy.insured = buyer;
            }
            if policy.insurer == target {
                policy.insurer = buyer;
            }
        }
        let bidder = world.firms.get_mut(buyer).unwrap();
        if !bidder.insurance.contains(&handle) {
            bidder.insurance.push(handle);
        }
    }
    if let Some(target) = world.firms.get_mut(target) {
        target.facilities.clear();
        target.loans.clear();
        target.bonds.clear();
        target.insurance.clear();
        target.contracts_buy.clear();
        target.contracts_sell.clear();
        target.status = FirmStatus::Merged { into: buyer };
        target.merged_into = Some(buyer);
        target.shares.holders.clear();
        target.shares.issued = 0;
    }
    Ok(())
}

fn executive_post(code: u8) -> DomainResult<crate::economy::executives::Post> {
    crate::economy::executives::Post::from_code(code).ok_or(DomainError::Arithmetic {
        detail: ArithmeticFault::OutOfRange,
    })
}

/// Pay a construction bill to named contractors in the region, or to the finite outside
/// construction sector when none can supply.
pub(crate) fn pay_construction_service(
    world: &mut World,
    dataset: &Dataset,
    payer: Handle,
    region: u8,
    amount: i64,
    memo: &str,
) {
    if amount <= 0 {
        return;
    }
    let Some(product) = dataset.product_code("construction") else {
        return;
    };
    let price = dataset.reference_price(product).max(1);
    let contractors: Vec<Handle> = world
        .firms
        .iter()
        .filter(|(handle, firm)| {
            *handle != payer && firm.industry == 5 && firm.region == region && firm.operative()
        })
        .map(|(handle, _)| handle)
        .collect();
    let mut remaining = amount;
    for contractor in contractors {
        if remaining <= 0 {
            break;
        }
        let capacity = world.construction_capacity(dataset, contractor);
        let committed = world
            .construction_orders
            .get(&contractor)
            .copied()
            .unwrap_or(0);
        let free_lots = (capacity - committed).max(0);
        if free_lots <= 0 {
            continue;
        }
        let affordable_lots = remaining / price;
        let lots = affordable_lots.min(free_lots);
        if lots <= 0 {
            continue;
        }
        let paid = lots * price;
        if let Some(firm) = world.firms.get_mut(contractor) {
            let _ = firm.book.commit(
                world.tick,
                Txn::new()
                    .debit(Account::Cash, paid, memo)
                    .credit(Account::Revenue, paid, memo),
            );
            // Construction ordered for a build is a sale, for planning and the board.
            if let Some(service) = dataset.product_code("construction") {
                firm.record_sale(region, service, MilliLots::from_lots(lots));
            }
        }
        *world.construction_orders.entry(contractor).or_default() += lots;
        remaining -= paid;
    }
    if remaining > 0 {
        // The outside construction sector supplies what named contractors cannot take on.
        let _ = world.outside.gateway_book.commit(
            world.tick,
            Txn::new().debit(Account::Cash, remaining, memo).credit(
                Account::Revenue,
                remaining,
                memo,
            ),
        );
    }
}

/// A firm with an empty ledger, share register and policies, wages at the region's index. The
/// caller funds it and issues its shares.
pub(crate) fn blank_firm(
    world: &World,
    dataset: &Dataset,
    name: String,
    industry: u8,
    region: u8,
) -> Firm {
    let mut firm = Firm {
        name,
        industry,
        region,
        archetype: None,
        book: Default::default(),
        status: FirmStatus::Operating,
        shares: crate::state::ShareBook::new(Default::default()),
        board: crate::state::Board::new(Tick(world.tick.0 + 13)),
        policies: Policies::default(),
        inventory: Default::default(),
        facilities: Vec::new(),
        loans: Vec::new(),
        bonds: Vec::new(),
        insurance: Vec::new(),
        contracts_buy: Vec::new(),
        contracts_sell: Vec::new(),
        grade: Grade::B,
        past_due_weeks: 0,
        payout_freeze: false,
        organisation: Default::default(),
        union: Default::default(),
        tech_level: 1,
        tech_progress_cents: 0,
        brand_bps: Default::default(),
        reputation_bps: 0,
        layoffs: Vec::new(),
        staff_history: Vec::new(),
        outside_peak_bps: 0,
        secondary_industry: None,
        focus_transition_until: 0,
        focus_cooldown_until: 0,
        raid_ready: Default::default(),
        tax_loss_carry_cents: 0,
        logistics_strength: 0,
        policy_requests: Vec::new(),
        guarantees: Vec::new(),
        last_strategic_week: 0,
        merged_into: None,
        state_owned_since: None,
        rescued_week: 0,
        inputs_used: Vec::new(),
        ceo: None,
        founding_week: world.tick,
        bank: None,
        insurer: None,
        valuation: Default::default(),
        ebitda_prior_weekly_cents: None,
        reserved_cash_cents: 0,
        last_week_units_sold: Default::default(),
        sales_history: Vec::new(),
        quality_bps: Default::default(),
        intercompany_inventory: Default::default(),
        storage: Default::default(),
    };
    // A new company offers at least the region's going wage: wages drift with inflation, and an
    // offer under four fifths of the going wage hires nobody, so a plant founded on the catalogue
    // wage alone would open with no staff and make nothing.
    for tier in 0..3 {
        let catalogue = dataset.baseline_weekly_wage_cents[tier]
            * world.regions[region as usize].wage_index_bps as i64
            / 10_000;
        let going = world.regions[region as usize].labour[tier].prevailing_wage_cents;
        firm.policies.wage_offer[tier] = catalogue.max(going);
    }
    firm
}

/// Pay for and start a plant in the firm's division: entry fee, staged payment and the build
/// queue. The caller has checked authority, region and recipe. Returns the new facility.
pub(crate) fn commission_plant(
    world: &mut World,
    dataset: &Dataset,
    actor: u64,
    firm: Handle,
    region: u8,
    recipe: u16,
    blocks: u8,
) -> DomainResult<Handle> {
    let quote = sectors::build_cost(world, dataset, firm, region, recipe, blocks);
    let cost = quote.capex_cents;
    let fee = quote.entry_fee_cents;
    let debt = firm_ref(world, firm)?.book.debt();
    if governance::approval_required(world, firm, debt, cost + fee)
        && !governance::large_action_authorised(world, firm)
    {
        return Err(DomainError::NoAuthority {
            actor,
            reason: AuthorityReason::BoardApprovalRequired,
        });
    }
    // Staged payment: the entry fee and the construction service now, the equipment on
    // delivery (see `complete_construction`).
    let service = cost * 40 / 100;
    let equipment = cost - service;
    let available = firm_ref(world, firm)?.book.cash();
    if available < service + fee {
        return Err(DomainError::InsufficientCash {
            entity: firm.0,
            required: service + fee,
            available,
        });
    }
    if fee > 0 {
        // Opening a division: registration and licensing bought from the outside
        // legal-services sector, expensed as incurred.
        if let Some(entity) = world.firms.get_mut(firm) {
            let _ = entity.book.commit(
                world.tick,
                Txn::new().credit(Account::Cash, fee, "sector entry").debit(
                    Account::OperatingExpense,
                    fee,
                    "sector entry",
                ),
            );
        }
        let _ = world.outside.legal_services_book.commit(
            world.tick,
            Txn::new().debit(Account::Cash, fee, "sector entry").credit(
                Account::Revenue,
                fee,
                "sector entry",
            ),
        );
    }
    spend_firm_cash(world, firm, service, "construction service")?;
    // Forty percent is construction service bought as the work is commissioned; sixty
    // percent is equipment, paid for when it is delivered at completion.
    if let Some(entity) = world.firms.get_mut(firm) {
        let _ = entity.book.commit(
            world.tick,
            Txn::new()
                .debit(Account::WorkInProgress, service, "construction service")
                .credit(Account::RestrictedCash, service, "construction service"),
        );
    }
    pay_construction_service(
        world,
        dataset,
        firm,
        region,
        service,
        "construction service",
    );
    let mut facility = start_facility(
        world, dataset, firm, region, recipe, blocks, world.tick, cost,
    );
    facility.escrow_cents = 0;
    facility.equipment_due_cents = equipment;
    let handle = world.facilities.insert(facility);
    world.firms.get_mut(firm).unwrap().facilities.push(handle);
    Ok(handle)
}

fn industry_index(industry: &str) -> u8 {
    crate::state::INDUSTRY_NAMES
        .iter()
        .position(|name| *name == industry)
        .unwrap_or(0) as u8
}

#[allow(clippy::too_many_arguments)]
fn start_facility(
    world: &World,
    dataset: &Dataset,
    firm: Handle,
    region: u8,
    recipe: u16,
    blocks: u8,
    now: Tick,
    cost: i64,
) -> Facility {
    let template = &dataset.recipes[recipe as usize];
    let (excess, capacity) = sectors::construction_excess(world, firm, blocks);
    let mut weeks = crate::economy::executives::build_weeks(
        world,
        firm,
        sectors::stretched_weeks(template.build_weeks, excess, capacity),
    );
    if world.regions[region as usize]
        .policy
        .permit_bonus_until
        .map(|until| until.0 > now.0)
        .unwrap_or(false)
    {
        weeks = (weeks * 75 / 100).max(1);
    }
    let (_, lead_bps) = crate::economy::civics::build_factors(
        world,
        region,
        sectors::industry_name(dataset, recipe),
    );
    weeks = ((weeks as u64 * lead_bps as u64 / 10_000) as u32).max(1);
    Facility {
        firm,
        region,
        recipe,
        blocks,
        status: FacilityStatus::Building,
        started: now,
        completes: Tick(now.0 + weeks),
        escrow_cents: cost,
        capex_cents: cost,
        accumulated_depreciation: 0,
        workers: [0; 3],
        target_bps: 10_000,
        quality_bps: 10_000,
        deposit_remaining: if template.depletes() {
            MilliLots::from_lots(template.weekly_output_lots * blocks as i64 * 52 * 20)
        } else {
            MilliLots::ZERO
        },
        last_output: MilliLots::ZERO,
        last_inputs_short: false,
        last_staff_ratio_bps: 10_000,
        mothballed_since: None,
        equipment_due_cents: 0,
        outage: None,
        stock_plan: Default::default(),
        ship: Default::default(),
        serves: Vec::new(),
        cut_bps: Vec::new(),
    }
}

/// Preview a build without reserving anything.
pub fn preview_build(dataset: &Dataset, recipe: u16, blocks: u8, cash: i64) -> Preview {
    let Ok(template) = dataset.recipes.get(recipe as usize).ok_or(()) else {
        return Preview {
            blocked: Some(DomainError::InvalidEntity {
                handle: recipe as u64,
                kind: EntityKind::Product,
            }),
            ..Default::default()
        };
    };
    let cost = template.capex_cents * blocks as i64;
    Preview {
        revision: 0,
        cash_change_cents: -cost,
        assumptions: vec![
            format!("build {} weeks", template.build_weeks),
            format!("asset basis {} cents", cost),
        ],
        warnings: if cash < cost {
            vec!["shortfall".to_owned()]
        } else {
            Vec::new()
        },
        blocked: if cash < cost {
            Some(DomainError::InsufficientCash {
                entity: 0,
                required: cost,
                available: cash,
            })
        } else {
            None
        },
    }
}

/// Dilution preview used by the issuance sheet.
pub fn preview_issue(world: &World, firm: Handle, qty: i64, price_cents: i64) -> Preview {
    let Some(entity) = world.firms.get(firm) else {
        return Preview {
            blocked: Some(DomainError::InvalidEntity {
                handle: firm.0,
                kind: EntityKind::Firm,
            }),
            ..Default::default()
        };
    };
    let eligible = entity.shares.eligible_votes().max(1);
    let after = eligible + qty;
    let before_bps = entity.shares.qty(HolderId::Investor) * 10_000 / eligible;
    let after_bps = entity.shares.qty(HolderId::Investor) * 10_000 / after.max(1);
    Preview {
        revision: world.revision,
        cash_change_cents: qty.saturating_mul(price_cents),
        assumptions: vec![
            format!("votes before {} bps", before_bps),
            format!("votes after {} bps", after_bps),
            format!("price {} cents per share", price_cents),
        ],
        warnings: if price_cents * 100 < entity.shares.fair_cents * 90 {
            vec!["price below the ninety percent floor".to_owned()]
        } else {
            Vec::new()
        },
        blocked: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::seed;
    use crate::state::Bond;
    use crate::state::{ScenarioKind, ScenarioMode};

    fn envelope(world: &World, intent: CommandIntent) -> CommandEnvelope {
        CommandEnvelope {
            command_id_high: 1,
            command_id_low: 1,
            actor: INVESTOR_ACTOR,
            expected_revision: world.revision,
            submitted_tick: world.tick.0,
            intent,
        }
    }

    #[test]
    fn a_founded_firm_capitalises_its_plant_once() {
        let dataset = Dataset::load().unwrap();
        let mut world = seed::build(&dataset, 142, ScenarioKind::Founder, ScenarioMode::Sandbox);
        let recipe = dataset.recipe_index["farm"];
        let capex = dataset.recipes[recipe as usize].capex_cents;
        let build_weeks = dataset.recipes[recipe as usize].build_weeks;
        let region = world.region_index("OH-CEN").unwrap();
        let capital = capex + 100_000_000;
        let command = envelope(
            &world,
            CommandIntent::FoundFirm {
                name: "Founder Test".to_owned(),
                region,
                capital_cents: capital,
                recipe,
                secondary: Some(crate::economy::operations::industry_index("retail").unwrap()),
            },
        );
        apply(&mut world, &dataset, &command).expect("founding accepted");
        let founded = world.investor.primary_group.unwrap();
        assert_eq!(
            world.firm(founded).unwrap().secondary_industry,
            crate::economy::operations::industry_index("retail"),
            "a secondary focus chosen at founding carries no refocus transition"
        );
        assert_eq!(world.firm(founded).unwrap().focus_transition_until, 0);
        let firm = world.investor.primary_group.unwrap();
        // No permit bonus is active, so the project draws the permit card; left unanswered it
        // takes the four-week delay.
        for _ in 0..build_weeks + 4 {
            crate::tick::advance(&mut world, &dataset);
            world.pending_pause = None;
        }
        assert!(
            world
                .events
                .pending
                .iter()
                .any(|event| event.card == "permit_delay" && event.subject_firm == Some(firm))
        );
        let entity = world.firms.get(firm).unwrap();
        assert!(entity.book.is_balanced());
        assert!(entity.book.cash() >= 0);
        assert_eq!(
            entity.book.restricted_cash(),
            0,
            "the equipment escrow is released once, not held forever"
        );
        assert_eq!(
            entity.book.balance(Account::WorkInProgress),
            0,
            "completed work leaves construction in progress"
        );
        assert!(entity.book.balance(Account::FixedAssets) >= capex);
        assert!(
            entity.shares.fair_cents > 0,
            "a solvent founded firm must not be valued at zero"
        );
    }

    #[test]
    fn a_loan_quote_cannot_name_its_own_rate_term_or_size() {
        let dataset = Dataset::load().unwrap();
        let mut world = seed::build(&dataset, 143, ScenarioKind::Guided, ScenarioMode::Sandbox);
        let firm = world.investor.primary_group.unwrap();
        let quoted = world.macro_state.policy_rate_bps
            + crate::economy::macro_cycle::lending_premium_bps(&world)
            + world.firm(firm).unwrap().grade.spread_bps();
        let capacity = crate::economy::credit::secured_capacity(&world, firm)
            + crate::economy::credit::unsecured_capacity(&world, firm);
        let attempt = |world: &World, amount: i64, rate: i32, weeks: u32| {
            envelope(
                world,
                CommandIntent::AcceptLoanQuote {
                    firm,
                    amount_cents: amount,
                    rate_bps: rate,
                    weeks,
                },
            )
        };
        for (amount, rate, weeks) in [
            (capacity.clamp(1, 1_000_000), 1, 52),
            (capacity.clamp(1, 1_000_000), quoted, 10_000),
            (capacity + 1, quoted, 52),
        ] {
            let command = attempt(&world, amount, rate, weeks);
            assert!(
                apply(&mut world, &dataset, &command).is_err(),
                "{amount} at {rate} for {weeks}"
            );
        }
    }

    #[test]
    fn stale_revision_is_rejected_without_mutation() {
        let dataset = Dataset::load().unwrap();
        let mut world = seed::build(&dataset, 141, ScenarioKind::Guided, ScenarioMode::Sandbox);
        let mut command = envelope(
            &world,
            CommandIntent::SetPrimaryGroup {
                firm: world.investor.primary_group.unwrap(),
            },
        );
        command.expected_revision = world.revision + 5;
        let revision = world.revision;
        let result = apply(&mut world, &dataset, &command);
        assert!(matches!(result, Err(DomainError::StaleRevision { .. })));
        assert_eq!(world.revision, revision);
    }

    #[test]
    fn unauthorised_actor_cannot_change_prices() {
        let dataset = Dataset::load().unwrap();
        let mut world = seed::build(&dataset, 142, ScenarioKind::Guided, ScenarioMode::Sandbox);
        let primary = world.investor.primary_group.unwrap();
        let other = world
            .firms
            .iter()
            .find(|(handle, _)| *handle != primary)
            .map(|(handle, _)| handle)
            .unwrap();
        let command = envelope(
            &world,
            CommandIntent::SetPrice {
                firm: other,
                product: 0,
                price_cents: 1_000,
            },
        );
        let result = apply(&mut world, &dataset, &command);
        assert!(matches!(result, Err(DomainError::NoAuthority { .. })));
        assert!(world.firm(other).unwrap().policies.prices.is_empty());
    }

    #[test]
    fn large_issuance_needs_three_board_seats() {
        let dataset = Dataset::load().unwrap();
        let mut world = seed::build(&dataset, 751, ScenarioKind::Guided, ScenarioMode::Sandbox);
        let firm = world.investor.primary_group.unwrap();
        crate::economy::equity::refresh_valuation(&mut world, &dataset);
        let fair = world.firm(firm).unwrap().shares.fair_cents.max(1);
        assert_eq!(
            world
                .firm(firm)
                .unwrap()
                .board
                .seats_held(HolderId::Investor),
            3,
            "the opening board is seated"
        );
        let large = envelope(
            &world,
            CommandIntent::IssueShares {
                firm,
                qty: 150_000,
                price_cents: fair,
                buyer_outside: 0,
            },
        );
        assert!(
            apply(&mut world, &dataset, &large).is_ok(),
            "seated board approves"
        );
        // Remove the board authority: a large issuance is refused, a small one is not.
        world.firms.get_mut(firm).unwrap().board.seats = [None; 5];
        let blocked = envelope(
            &world,
            CommandIntent::IssueShares {
                firm,
                qty: 150_000,
                price_cents: fair,
                buyer_outside: 1,
            },
        );
        let result = apply(&mut world, &dataset, &blocked);
        assert!(matches!(
            result,
            Err(DomainError::NoAuthority {
                reason: AuthorityReason::BoardApprovalRequired,
                ..
            })
        ));
        let small = envelope(
            &world,
            CommandIntent::IssueShares {
                firm,
                qty: 10_000,
                price_cents: fair,
                buyer_outside: 1,
            },
        );
        assert!(
            apply(&mut world, &dataset, &small).is_ok(),
            "small issuance is operational"
        );
    }

    #[test]
    fn construction_service_is_bounded_by_contractor_capacity() {
        let dataset = Dataset::load().unwrap();
        let mut world = seed::build(&dataset, 741, ScenarioKind::Founder, ScenarioMode::Sandbox);
        let contractor = world
            .firms
            .iter()
            .find(|(_, firm)| firm.industry == 5 && firm.operative())
            .map(|(handle, _)| handle)
            .expect("a contractor");
        let region = world.firm(contractor).unwrap().region;
        let capacity = world.construction_capacity(&dataset, contractor);
        assert!(capacity > 0);
        let price = dataset.reference_price(dataset.product_code("construction").unwrap());
        let revenue_before = -world
            .firm(contractor)
            .unwrap()
            .book
            .balance(Account::Revenue);
        let outside_before = -world.outside.gateway_book.balance(Account::Revenue);
        let payer = world
            .firms
            .iter()
            .find(|(handle, _)| *handle != contractor)
            .map(|(handle, _)| handle)
            .unwrap();
        pay_construction_service(
            &mut world,
            &dataset,
            payer,
            region,
            (capacity + 10) * price,
            "construction service",
        );
        let revenue_after = -world
            .firm(contractor)
            .unwrap()
            .book
            .balance(Account::Revenue);
        assert_eq!(
            revenue_after - revenue_before,
            capacity * price,
            "named capacity is capped"
        );
        assert_eq!(
            world
                .construction_orders
                .get(&contractor)
                .copied()
                .unwrap_or(0),
            capacity
        );
        let outside_after = -world.outside.gateway_book.balance(Account::Revenue);
        assert_eq!(
            outside_after - outside_before,
            10 * price,
            "the outside sector takes the rest"
        );
        assert!(world.firm(contractor).unwrap().book.is_balanced());
    }

    #[test]
    fn bond_trades_pay_accrued_interest_on_top_of_principal() {
        let dataset = Dataset::load().unwrap();
        let mut world = seed::build(&dataset, 721, ScenarioKind::Guided, ScenarioMode::Sandbox);
        let issuer = world.firms.iter().next().unwrap().0;
        let mut holders = std::collections::BTreeMap::new();
        holders.insert(HolderId::Outside(0), 1_000_000i64);
        let bond = world.bonds.insert(Bond {
            issuer,
            principal_cents: 1_000_000,
            coupon_bps: 600,
            maturity: Tick(260),
            issued: Tick(0),
            holders,
            carry: 0,
            next_coupon: Tick(13),
        });
        world.tick = Tick(4);
        let cash_before = world.investor.cash_cents;
        let mark = structure::bond_mark_bps(&world, bond);
        let command = envelope(
            &world,
            CommandIntent::PlaceBondOrder {
                bond,
                investor: true,
                qty: 100_000,
            },
        );
        apply(&mut world, &dataset, &command).expect("bond purchase");
        // The clean price is par moved by the issuer's yield now against the 6 percent coupon;
        // 100,000 principal at 6 percent for 4 weeks of accrual = 461.5 cents, rounded half
        // even to 462.
        let expected = 100_000 * mark / 10_000 + 462;
        assert_eq!(world.investor.cash_cents, cash_before - expected);
        let stored = world.bonds.get(bond).unwrap();
        assert_eq!(*stored.holders.get(&HolderId::Investor).unwrap(), 100_000);
        let total: i64 = stored.holders.values().sum();
        assert_eq!(total, 1_000_000, "principal is conserved");
        assert!(world.investor.book.is_balanced());
    }

    #[test]
    fn a_failed_issuance_leaves_shares_and_cash_unchanged() {
        let dataset = Dataset::load().unwrap();
        let mut world = seed::build(&dataset, 144, ScenarioKind::Guided, ScenarioMode::Sandbox);
        let primary = world.investor.primary_group.unwrap();
        crate::economy::equity::refresh_valuation(&mut world, &dataset);
        let fair = world.firm(primary).unwrap().shares.fair_cents;
        let issued = world.firm(primary).unwrap().shares.issued;
        let cash = world.firm(primary).unwrap().book.cash();
        // Outside investor 7 has less capital than this issuance; the command must not
        // partially credit shares or cash.
        if let Some(holder) = world.outside.investors.get_mut(7) {
            holder.capital_cents = 1;
        }
        let command = envelope(
            &world,
            CommandIntent::IssueShares {
                firm: primary,
                qty: 1_000_000,
                price_cents: fair * 95 / 100,
                buyer_outside: 7,
            },
        );
        let result = apply(&mut world, &dataset, &command);
        assert!(result.is_err());
        assert_eq!(world.firm(primary).unwrap().shares.issued, issued);
        assert_eq!(world.firm(primary).unwrap().book.cash(), cash);
    }

    #[test]
    fn a_legal_price_change_succeeds() {
        let dataset = Dataset::load().unwrap();
        let mut world = seed::build(&dataset, 143, ScenarioKind::Guided, ScenarioMode::Sandbox);
        let primary = world.investor.primary_group.unwrap();
        let command = envelope(
            &world,
            CommandIntent::SetPrice {
                firm: primary,
                product: 0,
                price_cents: dataset.reference_price(0),
            },
        );
        let receipt = apply(&mut world, &dataset, &command).unwrap();
        assert!(receipt.sequence >= 1);
        assert_eq!(
            world.firm(primary).unwrap().policies.prices.get(&0),
            Some(&dataset.reference_price(0))
        );
    }
}
