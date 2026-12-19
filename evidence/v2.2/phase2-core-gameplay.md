# Phase 2 progress: core gameplay refinement (2026-12-19)

## Implemented

### 2A Hostile takeover counterplay

- **Poison pill** (`crates/cw-sim/src/economy/governance.rs`, `commands.rs`, `state.rs`,
  `cw-ai`, `cw-session` save and `cw-ffi`):
  - Command `AdoptPoisonPill { firm }` costs 250,000 cents and 300 basis points of reputation,
    needs board authority and a trading company, and lasts 52 weeks. One active plan per firm.
  - A holder outside control who reaches 10 percent of the votes while the plan is active is
    diluted by 15 percent of eligible votes through new shares issued pro rata to every other
    holder. A holder already above the line when the plan was adopted only triggers it through
    a disclosed hostile plan, an open hostile bid, or an increase in holdings after adoption.
  - The plan is one-shot and expires on its week; state is saved in a `PILL` trailer, folded
    into `canonical_hash` while non-empty, and saves without the trailer load with no pills.
  - AI companies propose `AdoptPoisonPill` defensively through the same command when facing a
    disclosed hostile campaign or open hostile bid and board authority allows.
- **Solicit white knight** (`crates/cw-sim/src/economy/plans.rs`, `commands.rs`, catalogue):
  - Command `SolicitWhiteKnight { firm, ally }` validates a disclosed hostile stake or open
    hostile bid, a friendly or allied non-grudge ally with spare cash, and buys a blocking
    stake on the exchange through the ordinary share trade path at up to 2 percent over the
    mark for at most half the week's executable float.
  - Refusals return a stable reason key (`no_threat`, `same_side`, `not_friendly`, `no_cash`,
    `enough`, `no_float`, `too_small`, and others) and plain English text in the quote used by
    the UI.
- **Defense dashboard** (`cw-session/src/defense.rs`, `cw-ffi/src/defense.rs`, `Defense.kt`):
  shows voting control, controller, defender cash, cash headroom, break-even takeover price,
  poison pill status and trigger details, any hostile stake or tender, and up to six allies
  sorted willing first with terms or refusal reasons. Placed inside Raids.
- Tests: `crates/cw-session/tests/takeover_defense.rs` (6 passing) cover adoption cost and
  save, hostile dilution, controller exemption and expiry, white knight refusal and execution,
  AI wish trigger, and save-without-trailer compatibility.
- The deliberate AI behavior change moves the Great Lakes 52-week fixture hashes for guided
  seeds 1 to 3; the pins and explanatory comment in `crates/cw-session/tests/scenario_datasets.rs`
  are updated. Founder and short fixture pins (seeds 4 and 5) are unchanged, and the dataset
  hash is unchanged.

### 2B Currency and diplomacy audit

See `phase2-currency-audit.md`. Currency walls are intentional design rules and were kept;
cross-border preview work is documented as follow-up. Reciprocal JV counter-offers and player
brand colour are not implemented in this slice.

### 2C Storytelling and rival intelligence

- `plans::strategic_outlook` builds a two or three sentence public-record outlook from open
  bids, filed stakes (with the player's own companies called out as takeover risk), the latest
  public move in the last half year, temperament, and active grudge or alliance. It is returned
  on the dossier DTO as `outlook` and shown in both Compose `DossierBody` and Swift
  `DossierBody`.
- Cast coverage audit: `content/cast.json` has 40 people with 40 unique ids and names, 10 per
  scenario; `content/firms.json` has 30 unique firms and the three scenario firm files have
  55, 56 and 45 entries with no duplicate names.
- Chart "why?" markers are not implemented in this slice.

### 2D Balance baseline

The `cw-cli arc` sweep across the four scenarios and five policies is queued with two seeds
and 520 weeks; results are collected in `evidence/v2.2/arc/` and the summary is in
`evidence/v2.2/phase2-balance.md`. No rule constants were changed without evidence from the
sweep.
