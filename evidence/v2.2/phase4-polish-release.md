# Phase 4 status: polish, accessibility and release gates (2026-12-19)

## Implemented in this slice

- **4A.1 Map-linked focus**: selecting a division from a 2.0 table or board sets `openDivision`,
  and the docked/full 3D map now flies to that player building and outlines it (with an
  animations-off immediate jump). The selected division also remains highlighted.
- **4A.2 Compact hover tooltips**: the GPU map hover card now shows owner (`You` or firm),
  sector and strategy, plant count, average capacity utilisation, division weekly operating
  profit and margin from the engine report when available (otherwise market share and blocks),
  and a warning line with warning border colour for a bottleneck or losing site.
- **4A.3 Pinned compare**: side-by-side figures already exist in `SidePanes` with Pin/Close and
  the Swift Regions and Rivals compare views; no new work was required beyond retaining them.
- **4A.4 Keyboard completeness**: existing Enter/Esc handling in grids, search, Find palette and
  Escape game menu was reviewed; no regression found.
- **4B.1 Dynamic Type / font scaling**: `PhoneLargeTextTest` at 130 percent font scale passes
  across all main tabs and full screens. New defense and sound controls use the same text and
  touch sizing.
- **4B.2 Screen readers**: existing `described` semantics remain on charts, map controls and
  icon-only controls; the new `?` explanation chip now carries a button description. New
  panels use visible text labels.
- **4B.3 Colour-blind and Reduce Motion**: priority cards, warning tooltips and deltas carry
  words and +/− signs as well as colour; both platforms already honour Reduce Motion /
  animations-off for map flights and global animation.
- **4C.3 Render regression suite**: `crates/cw-render/tests/regression.rs` captures all four
  scenarios day and night offscreen and fails if frames are missing or mostly dark; PNGs are
  written when `CW_RENDER_DIR` is set for CI artifacts. It passes here.
- **4C.4 Save compatibility**: `save_history` and `save_compat` pass with the new `PILL` trailer;
  saves from 1.9.0 onward load, play 52 weeks and re-save. Offline device checks remain manual.
- **4C.1 Android smoke test**: `ShrunkEngineTest` now includes a v2.2 shrunk-release smoke
  that starts a Great Lakes career, waits for the advisor and defense store surfaces, opens
  every `Place` through `PhoneNav`, and toggles the Sound settings. Building and running it
  requires the Android SDK and an emulator or device, which this host does not have.
- **4C.2 Store screenshots** and **4D.1 human playtest / 4D.2 physical device checks** are not
  run because this host has no Android SDK/emulator, macOS runner, App Store/Play credentials
  or human testers; the release gates have not all passed, so version strings were not bumped
  to 2.2.0.

## Remaining before release

- Apple build on the macOS CI runner (Swift changes in this branch are unvalidated by a Swift
  compiler here).
- Android NDK/Vulkan 3D map host plus emulator and device fallback checks.
- Android instrumentation smoke over every 2.0 tab and refreshed store screenshots.
- Human comprehension playtest and physical device thermal/performance checks.
- Decision on the 2.2.0 version bump after the remaining Phase 3 and device gates close.
