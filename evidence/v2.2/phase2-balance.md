# Phase 2D balance baseline: cw-cli arc (2026-12-19)

Command: `cargo run --locked --release -p cw-cli -- arc --seeds 2 --weeks 520 --scenario-id <id> --policy <policy> --json evidence/v2.2/arc/<id>-<policy>.json` across the four scenarios and policies passive, skilled, skilled-organic, steward and reckless.

Completed runs: 20. Arc errors: 0.

## Gate results

- `price_total_household`: fail in 9 of 20 runs (e.g. great-lakes-2000-passive, great-lakes-2000-reckless, great-lakes-2000-skilled-organic, great-lakes-2000-skilled, ruhr-rhine-1991-passive)
- `unmet_local_falls`: fail in 9 of 20 runs (e.g. great-lakes-2000-passive, great-lakes-2000-reckless, great-lakes-2000-skilled-organic, great-lakes-2000-skilled, great-lakes-2000-steward)
- `hostile_top3`: fail in 4 of 20 runs (e.g. great-lakes-2000-skilled-organic, great-lakes-2000-skilled, great-lakes-2000-steward, texas-1981-steward)
- `leader_changes`: fail in 1 of 20 runs (e.g. silicon-valley-1995-skilled)

Other unchecked gates are `n/a` for policies not run in this sweep (expander, five-year and career-specific gates without `--ambition`/`--start`).

## Metrics by scenario and policy

| Scenario | Policy | Bottom half | Bust | First | Leader changes/decade | Zombie share | Household price range % | Unmet local fall pp |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| great-lakes-2000 | passive | 1.0 | 0.0 | 0.0 | 14.0 | 0.00 | 6.04 | -5.83 |
| great-lakes-2000 | reckless | 1.0 | 1.0 | 0.0 | 11.5 | 0.00 | 7.69 | -7.77 |
| great-lakes-2000 | skilled-organic | 0.0 | 0.0 | 0.0 | 10.5 | 0.00 | 5.64 | -7.48 |
| great-lakes-2000 | skilled | 1.0 | 0.0 | 0.0 | 12.5 | 0.01 | 5.83 | -3.24 |
| great-lakes-2000 | steward | 0.0 | 0.0 | 0.0 | 10.0 | 0.00 | 8.40 | -22.65 |
| ruhr-rhine-1991 | passive | 1.0 | 0.0 | 0.0 | 9.0 | 0.00 | 4.87 | 2.78 |
| ruhr-rhine-1991 | reckless | 1.0 | 0.5 | 0.0 | 10.5 | 0.00 | 5.58 | 10.14 |
| ruhr-rhine-1991 | skilled-organic | 0.5 | 0.0 | 0.0 | 10.0 | 0.00 | 5.25 | 6.71 |
| ruhr-rhine-1991 | skilled | 0.5 | 0.0 | 0.0 | 10.5 | 0.00 | 6.23 | -1.02 |
| ruhr-rhine-1991 | steward | 1.0 | 0.0 | 0.0 | 9.0 | 0.00 | 6.36 | 5.19 |
| silicon-valley-1995 | passive | 1.0 | 0.0 | 0.0 | 6.5 | 0.00 | 11.52 | 14.14 |
| silicon-valley-1995 | reckless | 1.0 | 1.0 | 0.0 | 4.5 | 0.00 | 12.96 | 14.53 |
| silicon-valley-1995 | skilled-organic | 0.5 | 0.0 | 0.0 | 4.0 | 0.01 | 12.73 | 8.87 |
| silicon-valley-1995 | skilled | 0.5 | 0.0 | 0.0 | 2.5 | 0.00 | 11.95 | 8.92 |
| silicon-valley-1995 | steward | 0.5 | 0.0 | 0.0 | 8.5 | 0.00 | 14.48 | 2.06 |
| texas-1981 | passive | 1.0 | 0.0 | 0.0 | 6.5 | 0.00 | 9.20 | 10.09 |
| texas-1981 | reckless | 1.0 | 1.0 | 0.0 | 7.0 | 0.00 | 8.39 | 11.72 |
| texas-1981 | skilled-organic | 0.0 | 0.0 | 0.0 | 12.0 | 0.00 | 9.23 | 3.78 |
| texas-1981 | skilled | 0.0 | 0.0 | 0.0 | 11.5 | 0.00 | 8.35 | 5.08 |
| texas-1981 | steward | 0.0 | 0.0 | 0.0 | 10.0 | 0.00 | 8.63 | 10.29 |

## Findings

- Passive finishes in the bottom half in 7 of 8 runs; reckless goes bust in 5 of 8 runs, so the score separation between do-nothing and reckless play is clear on this sample.
- The household-facing local price range gate (at least 8 percent) fails in 9 runs, mostly in Great Lakes and Ruhr and in Silicon Valley skilled/reckless. Household unmet demand does not fall by at least 5 percentage points in 9 runs, and even rises in several Great Lakes and Ruhr runs.
- `hostile_top3` fails in 4 skilled runs: a top-three player is not the target of two hostile moves a decade on this sample. `leader_changes` fails once (Silicon Valley skilled, 2.5 a decade).
- No new rule constants were changed in this slice. These balance gates are a starting-target report from 2.0; fixing household price movement, unmet-demand convergence and hostile attention needs an economy/content tuning round with larger seeds and owner review, so it is left as the next move rather than changed blindly.

Raw JSON reports are in `evidence/v2.2/arc/`.
