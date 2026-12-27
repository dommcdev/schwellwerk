# Active TODO

Read [PLAN.md](PLAN.md) and [REFERENCES.md](REFERENCES.md) before starting a task. Verify every acoustic change with unit tests, objective metrics, and loudness-matched A/B listening on Friesach.

## Phase 1 · Source-level pipe physics

- [ ] **A · Per-pipe `GrooveFootState` onset transients.** Wire `GrooveFootState` (Koenig 2026 ODE in `schwellwerk-dsp/src/wind.rs`) into `Voice` in `schwellwerk-engine/src/voice.rs` so each pipe's attack onset tracks live chest/groove pressure and tracker pallet velocity:
  - Slight pressure- and velocity-dependent speech onset shaping (softening/lengthening initial attack envelope and high-frequency chiff under depressed groove pressure or slow pallet opening, while staying transparent at nominal wind + normal touch).
  - Separate flue vs. reed transient behavior (reeds lock faster to tongue resonance; flues show mouth-jet build-up).
  - Unit tests verifying nominal-wind transparency, depressed-wind onset softening, zero RT allocations, and Friesach A/B listening check.

- [ ] **B · Extinction pitch-droop & warm-pipe rapid restarts.** Grounded in `../schwellwerk-research/deep-dives/extinction-restart.md`:
  - Track per-pipe `last_release_time` / residual pipe energy in `OrganEngine` (keyed by physical `PipeId`).
  - On note-off of a flue pipe (when dry or wet-pitch-enabled), apply a brief, subtle downward pitch/brightness droop (~5–15 cents over 15–35 ms) into the release transition as pallet flow cuts off.
  - On rapid re-attack (<150 ms after note-off) when the ODF lacks a dedicated hot-restrike sample, skip past the cold chiff transient into the warm-pipe attack body with a short smooth crossfade proportional to residual pipe energy.
  - Unit tests for cold vs. warm restart energy/timing and extinction droop bounds.

- [ ] **C · Pipe-to-pipe mutual acoustic coupling.** Grounded in `../schwellwerk-research/08-pipe-interaction.md` and `deep-dives/coupling-evidence.md`:
  - Detect active speaking flue pipes on the same windchest within a small pitch window (e.g., 0.3–3.0 cents apart, excluding intentional celeste stops).
  - Apply gentle Adler-style phase/frequency pulling proportional to acoustic proximity so near-unison pipes subtly lock/breathe rather than beating mechanically.
  - Keep toggleable (`enable_pipe_coupling`) and compare against uncoupled control in A/B listening.

## Phase 2 · Format & sample-set fidelity

- [ ] **D · GrandOrgue utility layers & voicing gain parity.**
  - Import Friesach's `Blower`, `Ambient`, and `Key action Attack/Release` noise layers cleanly in `schwellwerk-formats/src/grandorgue.rs` with independent console/settings toggles so users can hear authentic blower and key-action sound without breaking stop counts.
  - Audit `AmplitudeLevel` and `Gain` math in `grandorgue.rs` against `~/dev/external/grandorgue` to explain and fix the `+1.1 dB` bass difference measured on Friesach (`20–120 Hz: -5.6 dB` vs GO `-6.7 dB`).

- [ ] **E · Swell-box, Reed, and Tremulant Friesach A/B benchmark.**
  - Render a second matched Friesach comparison pair using Schwellwerk division stops (e.g., `SW Principal 8'`, `SW Trompete harmonique 8'`, `SW Hautbois 8'`) with a full swell-pedal sweep and `Tremulant 2 Man`, comparing GrandOrgue vs. Schwellwerk by ear and spectrum.

- [ ] **F · WavPack (`.wv`) and `.orgue` package support.**
  - Add native WavPack decoding and zip-backed `.orgue` archive reading in `schwellwerk-formats` so compressed GrandOrgue sample sets load directly.

## Phase 3 · Breaking the wet-sample ceiling

- [ ] **G · Direct/diffuse separation prototype for wet sample sets.**
  - Prototype lightweight direct-vs-diffuse separation (or early-window / late-tail split) so wind pitch-sag and swell-box filtering affect direct pipe speech on wet sample sets without wobbling or dulling the baked-in cathedral reverb.
  - Benchmark CPU cost and verify via blind A/B listening against unmodified wet playback.
