# Active TODO

Read [PLAN.md](PLAN.md) and [REFERENCES.md](REFERENCES.md) before starting a task. Verify every acoustic change with unit tests, objective metrics, and loudness-matched A/B listening on Friesach.

## Phase 1 · Source-level pipe physics

- [x] **A · Per-pipe `GrooveFootState` onset transients.** Wired `PipeOnsetTransient` (Koenig 2026 groove-to-foot RK4 ODE in `schwellwerk-dsp/src/wind.rs`) into `Voice` (`schwellwerk-engine/src/voice.rs`) and `OrganEngine` (`engine.rs`) using the recording-condition delta against a nominal solo reference:
  - Exact `(1.0, 0.0)` transparency at nominal wind + normal touch; organic amplitude & HF chiff softening under depressed groove/chest pressure or gentle tracker touch (`tau_omega_live` up to 55 ms); distinct flue vs. reed sensitivity; auto-deactivates after 120 ms for zero steady-state CPU cost.
  - Verified with `pipe_onset_transient_is_transparent_at_nominal_and_softens_under_sag_or_soft_touch`, `audio_callback_zero_alloc_and_hybrid_streaming_matches_resident` (0 RT allocs), and Friesach render (`16.9× RT`, `0` underruns, `0.9468` mean release NCC).

- [x] **B · Extinction pitch-droop & warm-pipe rapid restarts.** Grounded in `../schwellwerk-research/deep-dives/extinction-restart.md`:
  - Added pitch-scaled flue extinction droop (`extinction_droop_params` in `wind.rs`: `-2.5 c / 45 ms` bass → `-18 c / 20 ms` treble, zero on reeds/percussion) plus subtle HF jet darkening on pallet closure, gated by `allow_pitch_mod` so wet recordings never detune baked-in room reverb.
  - Added smooth warm-pipe rapid restart (`<150 ms` since last release when ODF lacks an authored hot-restrike sample): elevates initial `GrooveFootState` groove/foot pressure and advances `start_phase` past part of the cold initial chiff with a 6 ms equal-power fade-in while keeping the prior release voice undisturbed.

- [x] **C · Pipe-to-pipe mutual acoustic coupling.** Grounded in `../schwellwerk-research/08-pipe-interaction.md` and `deep-dives/coupling-evidence.md`:
  - Added delay-aware symmetric Adler/Kuramoto phase-oscillator model (`crates/schwellwerk-dsp/src/coupling.rs`) operating on near-unison flue pipes (`<= 3.5 cents`, `<= 1.2 m`) on the same windchest, excluding celeste/unda maris ranks and gated by `allow_pitch_mod` to protect wet recordings.
  - Wired into `OrganEngine` (propagating identical pull across all microphone perspectives of a pipe with zero RT allocations), `realtime.rs` (`SetPipeCouplingEnabled`), and Settings UI (`Natural pipe blending`).
  - Verified with `adler_three_way_lock_pull_and_celeste_preservation`, `celeste_name_detection`, `audio_callback_zero_alloc_and_hybrid_streaming_matches_resident` (0 RT allocs), and full UI check.

## Phase 2 · Format & sample-set fidelity

- [x] **D · GrandOrgue utility layers & voicing gain parity.**
  - Imported continuous `Blower` and `Ambient` utility noise layers into `OrganDefinition::utility_noises` and classified hidden `Key action ...` stops as `StopKind::KeyAction` (preserved across General Cancel & combinations, hidden from musical stop counts/UI, and controlled independently via `Blower & room ambience` and `Mechanical key action` toggles in `EngineConfig`, `realtime.rs`, CLI, and Settings UI).
  - Verified against GrandOrgue C++ (`GOPipeConfigNode`, `GOSoundingPipe`, `GOSoundProviderWave`) and loudness-matched Friesach prelude comparison: `20–120 Hz` now matches GrandOrgue within `0.03 dB` (`-4.86 dB` vs `-4.89 dB`) and `22–23.5 s` blower/ambient tail matches within `0.3 dB` (`-57.0 dBFS` vs `-57.3 dBFS`).
  - Excluded silent sustain tails (`BlankLoop.wav` in `Key action ... Release`) from release-alignment NCC telemetry so `mean_release_ncc` accurately reflects musical pipe seams.

- [x] **E · Swell-box, Reed, and Tremulant Friesach A/B benchmark.**
  - Added `--tremulants` support to `schwellwerk-cli render-midi` and generated a matched 20 s Romantic Swell-box + Reed + Tremulant excerpt (`~/Downloads/friesach-comparison/swell_reed_trem.mid`, `SW Principal 8'`, `SW Trompete harmonique 8'`, `SW Hautbois 8'`, `Tremulant 2 Man`, full CC 11 swell sweep).
  - Spectral analysis caught a critical acoustic bug in `SwellBoxProcessor`: the parallel `wall` + `slit` sum created a 250 Hz phase-cancellation notch (`22.57 dB` at 4% vs `17.42 dB` at 0%) and attenuated bass MORE than treble at partial openings (`60–250 Hz: +9.06 dB` vs `4–10 kHz: +3.42 dB`).
  - Replaced with a minimum-phase series Dal Moro/Braasch shutter chain + clean DRR split (`crates/schwellwerk-dsp/src/enclosure.rs`), verified with a new `swell_box_is_monotonic_in_frequency_and_position` test, `bench-swell`, and re-render on Friesach (`60–250 Hz: +4.03 dB` -> `4–10 kHz: +11.61 dB`, `39.2× RT`, `0.9844` mean release NCC, saved to `~/Downloads/friesach-comparison/04_schwellwerk_swell_reed_trem.wav`).

- [x] **F · WavPack (`.wv`) and `.orgue` package support.**
  - Added pure-Rust lossless WavPack v5 decoding (`wavicle`) in `crates/schwellwerk-formats/src/wav.rs` (`read_wavpack`) supporting 16/24/32-bit int and 32-bit float mono/stereo while extracting embedded RIFF `smpl` loops and `cue ` release markers from WavPack RIFF wrapper sub-blocks (`0x21`/`0x22`).
  - Added content-addressed `.orgue` ZIP archive package extraction & `organindex.ini` resolution (`crates/schwellwerk-formats/src/orgue.rs`), wired into `import_organ` and the UI Library scanner/file picker.
  - Verified with `imports_orgue_zip_package_with_wavpack_pipe_sample` round-trip test, zero-warning workspace test suite, and `schwellwerk-ui` check.

## Phase 3 · Breaking the wet-sample ceiling

- [x] **G · Direct/diffuse separation & hybrid spectral flue sustain for wet sample sets.**
  - Added zero-latency, allocation-free inter-channel coherence `DirectDiffuseSplitter` (`crates/schwellwerk-dsp/src/direct_diffuse.rs`) with bit-exact reconstruction (`direct + diffuse == input`) and wet release-tail swell isolation in `OrganEngine` (`enable_wet_direct_diffuse`).
  - Added parallel offline harmonic flue analyzer + 32-harmonic coupled-trig synthesizer (`crates/schwellwerk-dsp/src/spectral_sustain.rs`, `SampleBank::analyze_flue_spectral_sustains`, `bench-spectral`, Settings UI toggle `Harmonic flue sustain`): qualifies `1,487/1,749` Friesach flues (`0.55 s`) and `1,052/1,070` Lemmer flues (`0.31 s`) at `0.990` mean harmonicity (`544 B/pipe`), matching plain wet flue bands within `0.06–0.29 dB` (`17.5× RT`, `0.9598` mean release NCC) while unlocking wind pitch-sag, per-partial pressure brightening, and Adler pipe coupling on wet flues with zero room-tail wobble.
  - Completed full loudness-matched (`-20.0 dBFS`), time-aligned A/B listening suite in `~/Downloads/friesach-comparison/`:
    - `01_grandorgue_friesach.wav` vs `02_schwellwerk_friesach.wav` (refreshed with Blower/Ambient/KeyAction/GrooveFoot)
    - `03_grandorgue_swell_reed_trem.wav` vs `04_schwellwerk_swell_reed_trem.wav` & `05_schwellwerk_swell_direct_diffuse.wav` (`4–10 kHz` swell range `+10.25 dB` vs GO `+3.10 dB`)
    - `06_lemmer_uncoupled.wav` vs `07_lemmer_coupled.wav` (`-6.38 dB` Adler coupling delta)
    - `08_friesach_plain_flues.wav` vs `09_friesach_spectral_sustain.wav` (plain wet vs hybrid spectral sustain)

## Phase 4 · UI/UX Craft & Photorealistic Console

- [x] **H · Graphical organ console panels (GrandOrgue + Hauptwerk XML).**
  - Added `ConsolePanelDefinition` / `PanelControlDefinition` to `schwellwerk-core::model` and parsed real organ artwork in `grandorgue.rs` (Friesach Console + Left Jamb + Right Jamb + Info, zero missing assets) and `hauptwerk.rs` (Lemmer `Console orig` + `Console extend` with exact `KeyImageSet` key spacing and `TextInstance` piston labels, zero missing assets).
  - Built `panel_view.rs` with per-control `rune::memo`, aspect-preserving scaling, drag glissandi, wheel/drag swell shoes, right-click MIDI Learn, multi-panel pill switcher, and `Controls` fallback toggle.

- [x] **I · Determinate loading progress & cooperative cancel.**
  - Added `LoadProgress` + `SampleBank::load_all_ranks_with_progress` + parallel panel image decoding + floating `dialogs::loading_card` with live percentage & `Cancel` (`Esc`), keeping the previous organ untouched until replacement succeeds.

- [x] **J · Square-inch UI/UX overhaul, Settings scroll fix & headless visual audit.**
  - Strict No-Organ vs. Organ-Open toolbar separation, icon-backed Audio & Keyboard popovers with humanized device names (`names.rs`), hidden single-tab strip for zero double-header clutter, pruned internal DSP knobs from Settings, tightened copy across all views, fixed Settings scrolling (`settings_content_scrolls_cleanly_on_wheel_events`) and responsive `.flex_wrap()`, and verified GPU-rendered screenshots across Friesach, Lemmer, dark and light themes.

- [x] **K · Primary-source design research (`docs/ui-research.md`) & `v0.3.1` craft pass.**
  - Synthesized primary-source GNOME HIG, Apple HIG, Mario Guzmán, Tonsky, Craig Hockenberry, NN/g, Adam Silver, and MainStage/Logic/Pianoteq benchmarks into `docs/ui-research.md`.
  - Upgraded `LoadProgress` to a single atomic `Mutex<LoadState>` + `LoadSnapshot` with monotonic weighted phase progress (`Reading organ` -> `Loading pipes` `4–84%` -> `Preparing console` `84–96%` -> `Preparing audio` `96–98%` -> `Starting audio` `98–99%`) and immediate peer-worker short-circuit on decode error.
  - Added theme-aware Console matte surround (dark & light), scroll-wheel zoom (`1.0×–3.0×`) + pan-drag + reset pill, Hauptwerk `TextStyle` RGB piston overlay colors, GrandOrgue extra-panel manuals, right-click MIDI Learn for combinations, scrollable full Audio popover device list, whole-row click-to-open Library rows (`Active` badge), scrollable Settings sidebar + last-section memory, scoped QWERTY shortcut suppression, responsive glissando keyboard dock, deduped General Cancel, and plain-language Diagnostics health summary with format-aware import label.
  - Verified with 43/43 workspace tests, 10/10 UI tests (including `load_progress_composite_is_monotonic_and_never_stalls_at_100`), and 14/14 GPU-rendered screenshots.
