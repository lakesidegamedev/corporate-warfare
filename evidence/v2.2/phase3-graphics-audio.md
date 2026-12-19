# Phase 3 progress: graphics, audio and haptics (2026-12-19)

## Implemented

### 3B Diegetic 3D map storytelling

- Bottleneck/losing plant warning: `MapPlantDto` now carries `bottleneck` when a running plant
  is short of inputs or crew, runs under 40 percent of capacity, or belongs to a division with
  a negative margin. `gpu_map` sends it, plant placement marks the site `SiteStatus::Warning`,
  and the renderer draws a small pulsing red signal beacon even in daylight and in still mode.
  Warning sites still smoke and take running traffic routes. Covered by
  `a_warning_plant_shows_a_signal_beacon_even_still`.
- Freight congestion: vehicle spacing on a lane now responds more strongly to volume
  (`base / (0.25 + 1.45 * volume)`, floor at 35 percent of base), so saturated corridors show
  denser queues alongside harbour cranes and berth sizing that already followed volume.
- Rival dossier outlook and plant status fields feed the map and UI consistently.

### 3C Synthesized audio and haptics

- `tools/gen_sounds.py` deterministically synthesizes seven mono WAV clips (week tick, build,
  cash/deal, paper, alert, medal, quiet ambient loop) into `apple/Resources/sounds/` and the
  Android raw resources. Total bank is 268 KB and needs no licence.
- `Sound.kt` is the cross-platform client layer: master, effects, ambience and mute-in-
  background settings, command cue mapping, and silent no-op behaviour without a host.
- Settings has a Sound section on Compose (`Sound`, `UI and effects`, `Ambience`,
  `Mute in the background`) and Apple (`SoundSettingsPanel`).
- Desktop `SoundDesktopHost` uses preloaded `javax.sound.sampled` clips and degrades silently
  when headless or without an audio device; `build-engine.sh` copies the WAVs into desktop and
  shared resources. Android `AndroidSoundHost` uses SoundPool effects, a quiet looping
  MediaPlayer bed and `performHapticFeedback`; MainActivity attaches it and forwards
  start/stop background state. Apple `SoundCenter` uses one AVAudioEngine with preloaded
  AVAudioPCMBuffers, a looping ambient node, UIImpactFeedbackGenerator haptics, and scene
  phase background handling.
- Cues are fired on accepted material commands (build and cash), week ticks, urgent pauses
  and new letters.

## Not implemented / blocked in this environment

- **3A Android 3D GPU map**: no Android SDK or NDK is installed here, so the wgpu Vulkan
  Android build, `ANativeWindow` JNI bridge, SurfaceView host and real-device opt-in and
  fallback cannot be compiled or validated. This remains the main Phase 3 gap.
- **3B.1 raid warning arcs**, model silhouette audit and night community lights, and **3B.3
  full lighting/shoreline polish** are not implemented in this slice.
- **3D mobile texture caps and performance budgets**: asset measurements are recorded in
  phase0-baseline.md; per-scenario lazy loading is already used for earth and cloud images,
  but Low/Medium texture downscaling and a real mobile frame budget were not validated.
