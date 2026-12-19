# Phase 2B.1 currency restriction audit (2026-12-19)

Reviewed `crates/cw-sim/src/commands.rs` (`fx_gate`), `crates/cw-sim/src/economy/fx.rs`,
`crates/cw-sim/src/economy/equity.rs`, `crates/cw-sim/src/economy/procurement.rs` and the
scenario currency data on `1413c35` plus the v2.2 branch.

## Current rules

- Goods trade, freight, sea lanes, export/import gateways and government procurement already
  cross currency areas. Sales in another currency settle through the FX receivables and
  conversion ledger, and the state buys from suppliers in their own currency, converting to the
  numeraire when it pays.
- Operating in a region uses the firm's own ledger currency. `fx_gate` refuses:
  - `BuildFacility` outside the firm's home currency area, with the documented path being to
    found a local company there.
  - `PlaceSpotOrder` and `BuyToStore` in a region with another currency.
  - Contracts, intercompany loans, guarantees, bank deposits and approvals, insurance quotes
    and binds, hostile raids, hostile acquisitions and fold-ins between firms with different
    ledger currencies.
  - A merger (`StartDiligence` with `DealKind::Merger`) between different currencies.
- `IssueBond` and a firm-funded `StartDiligence` require a numeraire holder; `PlaceShareOrder`
  for a firm buyer also requires the buyer to keep books in the numeraire. Selling shares and
  ordinary goods trade have no such requirement.
- `FormJointVenture`, `BuyOutVenture`, `ListSubsidiary` and `SpinOffSubsidiary` have no FX gate
  in `fx_gate`.

## Finding

The walls are explicit design rules in the engine comments and docs, not accidental omissions:
trade and freight cross borders, while operating, credit, insurance and merger arrangements
between different money areas require founding or acquiring a firm inside that area. Changing
these rules would alter the economy and the runtime hash, so the v2.2 branch keeps them.

The checklist item also asked for FX conversion fee and home-currency impact previews. Those
previews are not added in this slice because cross-currency builds and deals are currently
refused before a quote exists; the receivables and conversion ledger are already shown in
statements. Follow-up: if the owner wants cross-border building or stakeholding opened, add a
new command quote with conversion cost and FX exposure badge, then relax `fx_gate` and add
economic oracle tests.
