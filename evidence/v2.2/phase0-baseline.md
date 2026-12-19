# Phase 0 baseline audit (2026-12-19)

Worktree `worktrees/v2-2` on `origin/main` `1413c35`, branch `feat/v2.2-intuitive-ui`.

## Environment and baseline checks

- `tools/plan_check.py` passes: ledger structure valid (active 3, blocked 0, done 33,
  pending 6); execution ledger valid (39 packets, 117 checklist steps).
- `tools/design_check.py` passes: 44 products, 15 industries, worked arithmetic consistent.
- Targeted Rust baseline tests run and pass: `cw-session` `next_actions` (5),
  `takeover_defense` (6), `save_compat` (11), `save_history` (3), `cw-ffi` `next_actions` (1),
  `cw-render` `animation` (9) and `regression` (1).
- The scheduler was closed initially because disk usage exceeded its 80 percent admission
  limit. Regenerable caches were deleted (npm cache, pip, node-gyp, cargo incremental,
  journals, apt archives), then the full workspace test job was queued again after edits
  settled. The first run found one pinned Great Lakes fixture hash that moved because AI
  rivals now adopt defensive poison pills; the three guided-seed pins and explanatory comment
  were updated, and the full `cargo test --locked --workspace` rerun passed (exit 0, 2026-12-19
  03:28 UTC). `cargo clippy --locked --workspace --all-targets -- -D warnings` also passed
  (exit 0, 03:30 UTC).
- The host lacked Rust, JDK 17 and libGL; those were installed to run Rust and Compose desktop
  checks. No Android SDK/NDK, macOS toolchain or devices are present.

## Asset sizes and decode cost (from apple/Resources)

| Asset | File size | Dimensions | Decoded RGBA estimate |
| --- | --- | --- | --- |
| clouds.webp (whole world) | 3.4 MB | 4096 x 2048 | 32.0 MB |
| clouds-<scenario>.webp (four) | 532-660 KB each | 1821 x 1092 | 7.6 MB each |
| earth.jpg (whole world) | 764 KB | 4096 x 2048 | 32.0 MB |
| earth-<scenario>.jpg (four) | 577-728 KB each | 3200 x 1920 | 23.4 MB each |
| world-map.json | 3.3 MB | | parsed graph, not decoded bitmap |
| scenario-<id>.png (four) | 115-284 KB each | 1200 x 640 | 2.9 MB each |
| sounds (seven WAVs) | 268 KB total | mono 11025-22050 Hz | played as short clips |

Only the active scenario's earth and cloud image are requested by `Earth.kt`, `Weather.kt`
and `Countryside.kt`; the global earth map and whole-world cloud texture are still loaded once
for the globe/far horizon. Mobile texture caps at Low/Medium presets remain a follow-up for
Phase 3D.

## Visual and UX baseline notes

- Offscreen map regression capture is implemented as `crates/cw-render/tests/regression.rs`
  (four scenarios, day and night; writes PNGs when `CW_RENDER_DIR` is set; skipped cleanly
  with no GPU adapter). It passes on this host's software Vulkan adapter.
- Phone UI render tests (`PhoneRenderTest`, `PhoneLargeTextTest`) and desktop Overview,
  Raids and other screens (`ProposalAfterRenderTest.roundTwoScreens`) pass.
- Human friction walkthrough is recorded qualitatively from the code and render pass:
  players lacked one prioritized answer to "what now", had 25 destinations with legacy
  duplicates, passive tutorial steps, hover-only explanations, multiple stacked phone banners
  and a 36 dp back bar. Those are the items addressed in Phase 1; remaining friction is listed
  in phase4-status.md.
