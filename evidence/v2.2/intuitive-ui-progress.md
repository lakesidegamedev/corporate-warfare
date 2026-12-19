# Corporate Warfare v2.2: intuitive UI progress (2026-12-19)

Worktree: `/root/projects/corporate-warfare/worktrees/v2-2`
Branch: `feat/v2.2-intuitive-ui` from `origin/main` (`1413c35`)
Kanban: item `256438`

## Phase 0 baseline notes

- Rust 1.96.0, OpenJDK 17 and the desktop GL runtime were installed on this replacement host so targeted Rust and Compose desktop checks could run. No Android SDK or macOS toolchain is present here.
- The shared check scheduler refused admission at `81.5%` disk used (limit `80%`), so the queued `cargo test --locked --workspace` job `20261219T005126Z-024539dd` remained queued. Targeted checks were run directly instead.
- `tools/plan_check.py` and `tools/design_check.py` pass on the worktree.
- Baseline arc sweep, cw-render offscreen PNGs, asset measurements and the human friction walkthrough were not run in this session (see Remaining).

## Phase 1 implemented

### Engine and boundary

- Added `crates/cw-session/src/next_actions.rs`: read-only, deterministic `next_actions(world, dataset, firm)` returning at most three ranked cards (`urgent`, `fix_leak`, `grow`, `compete`), each with a plain-English headline, why, impact (`week` or `at_stake`), deep-link page, action label, dialog target and ready-made commands. It merges announced raids against the player, default or grace status, the weekly brief moves, extra CFO advice (including idle service capacity), and an idle-cash growth card. A healthy company gets the quiet reassurance, 4-week advance and Openings link.
- Added `crates/cw-ffi/src/next_actions.rs` (`NextActionsDto`, `NextActionCardDto`, `SessionHandle::next_actions`) and a boundary test proving read-only and repeatable results.
- Added `crates/cw-session/tests/next_actions.rs`: brand-new founder determinism and zero mutation, losing company fix-leak first, profitable cash-rich company grown or reassured, announced raid urgent and opening Raids, and default/grace urgent solvency card.

### Compose and phone

- `GameStore` loads `nextActions` once per week or revision and refreshes on advisor open; `advanceWeeks` steps several weeks and stops at pauses.
- `NextMove.kt`: always-visible "What to do now" strip on Overview (expanded by default), 3-card advisor sheet behind a "What now?" pill in the desktop and phone top strips, quiet state with Advance and View Openings, and pointer-free explanation support. The primary button opens `BriefReviewTarget`, the existing prefilled confirmation dialogs, so nothing mutates silently.
- `CashBridgePanel` on Overview and Finance: opening cash, operating, investing, financing, tax and closing cash with tap or hover explanations and a profit-versus-cash headline.
- `Explain.kt`: `Explain` now opens on tap as well as hover; added the ten requested micro-glosses plus `arrears`; added a tappable `?` chip on phone figures.
- `Tutorial.kt`: six outcome-based milestones (company, week, margin, goal, expand, rival), removed the Command Center page visit, and migrated old saved tutorial ids so existing players are not re-tutored.
- `PhoneShell.kt`: shared deep-link mapping for career, raids, openings, divisions, finance, freight and others; single compact contextual banner (pause wins over tutorial); 48 dp back bar and 48 dp strip icons; advisor sheet state included in back and sheet close behavior.
- Navigation declutter in `Tycoon.kt`: retired `Office room` and `Old markets page`, kept `retiredPlaceAliases` resolving through Find (Ctrl K) and old key bindings; primary places shown directly and secondary tools behind "More tools"; shared `placeForTutorialPage` mapping used by shells.
- New Career copy updated so Founder says it is recommended for a first game and At the helm says it takes over a firm with plants, rivals and debt.
- Tutorial settings note now uses the live step count.

### Apple

- `TutorialView.swift`: mirrored the six outcomes and old-id migration.
- Added `GamePage` cases `.career`, `.raids`, `.openings` mapped to the existing `CareerView`, `RaidsView` and `OpeningsView` in `DesktopShell`, `RootView` presented sheets and `OfficeRoom` navigation destinations.
- The full iPhone 2.0 phone shell (replacing the 1.x five-tab `TabView`) is not implemented in this session.

### Changelog

- `CHANGELOG.md` entries added under `[Unreleased]`.

## Verification run

- `cargo test --locked -p cw-session --test next_actions`: 5 passed.
- `cargo test --locked -p cw-ffi --lib next_actions`: 1 passed.
- `cargo clippy --locked -p cw-session -p cw-ffi --all-targets -- -D warnings`: clean.
- `./gradlew :shared:compileKotlinDesktop`: passed.
- `./gradlew :shared:desktopTest --tests NextMoveLogicTest`: passed.
- `./gradlew :shared:desktopTest --tests DockingRenderTest.explanationsArePlainEnglish`: passed (glossary limits and banned jargon).
- `./gradlew :shared:desktopTest --tests PhoneRenderTest.navigation` and `.lists`: passed.
- `./gradlew :shared:desktopTest --tests PhoneRenderTest.places`: passed (renders every phone place after the navigation consolidation).
- `./gradlew :shared:desktopTest --tests ProposalAfterRenderTest.overviewOfALargeCompany` and `PhoneLargeTextTest.everyPhoneScreenRendersAtLargeText`: passed.
- `python3 tools/plan_check.py` and `python3 tools/design_check.py`: passed.

## Remaining from the v2.2 checklist

Later phases in this same branch are recorded in `phase2-core-gameplay.md`,
`phase2-currency-audit.md`, `phase3-graphics-audio.md`, `phase4-polish-release.md` and
`phase2-balance.md`.

- Phase 0: the full workspace test found only a pinned Great Lakes fixture hash that moved
  because AI rivals now adopt defensive poison pills; the pin was updated after verifying the
  three guided seeds and the unchanged founder and fixture pins. Baseline evidence is in
  `phase0-baseline.md`.
- Phase 1: iPhone 2.0 phone shell parity; spotlight pulse ring on Show me targets; bottom-sheet
  detents and safe-area audit; cross-platform visual consistency pass; full audit of every
  disabled button remedy; supply chain bottleneck flow strip in DivisionDetail.
- Phase 2: reciprocal JV counter-offers, player company brand colour and chart why markers are
  still open, along with the household-price and unmet-local-demand gates shown by the arc
  baseline.
- Phase 3: Android Vulkan surface host and opt-in flag, raid warning arcs, model silhouette and
  lighting polish, and mobile texture/perf caps remain open.
- Phase 4: Android emulator smoke, store screenshots, physical device and human playtest gates,
  and the v2.2.0 version cut remain blocked by the host environment.
- Apple builds and device checks still require the macOS runner and real devices.
