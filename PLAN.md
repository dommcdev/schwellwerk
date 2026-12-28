# Schwellwerk project plan

This is the durable record of Dominic's decisions and the sound-quality, performance, and usability roadmap. Add a dated entry when direction changes. Keep the active task queue in [TODO.md](TODO.md) and supporting paths, commands, and sources in [REFERENCES.md](REFERENCES.md).

## Product decisions · 27 December 2026

1. **Ground every acoustic feature in physics and measurements.** Keep the full research library in the sibling `../schwellwerk-research` repository. Never claim an improvement without objective metrics and loudness-matched A/B listening against GrandOrgue or bypass.
2. **Respect the recording.** On wet sample sets (like Friesach), preserve the recorded room and avoid naive pitch-shifting or filtering that wobbles or muffles baked-in reverberation. Unlock deeper physics on wet sets only via clean direct/diffuse separation or source-level modeling.
3. **Zero allocations on the real-time audio thread.** Every DSP change must preserve lock-free, allocation-free callback execution and pass real-time safety tests.
4. **Honest parity before claiming superiority.** On our 27 December Friesach A/B comparison, Schwellwerk matched GrandOrgue's tone with slightly cleaner staccato release seams (`0.947` mean NCC) and ~10× faster load/render, but missed GrandOrgue's blower/ambient/key-action utility layers and had not yet wired several high-impact acoustic models from the research library.

## Roadmap (Status · 28 December 2026 — Phases 1–4 Complete)

### Phase 1 · Source-level pipe physics (Done)

1. **Per-pipe foot-pressure onset transients (`GrooveFootState`).** Wired the validated Koenig (2026) groove-to-foot ODE (`Pg/Pf RMSE 0.0000 Pa`, `PRT_grv 0.27–0.30 ms`) per voice with exact recording-condition delta transparency at nominal wind/touch.
2. **Extinction pitch-droop & warm-pipe rapid restarts.** Pitch-scaled flue extinction droop on pallet closure + `<150 ms` warm-pipe restart skipping cold chiff while keeping prior release tails undisturbed.
3. **Pipe-to-pipe mutual acoustic coupling.** Delay-aware symmetric Adler/Kuramoto phase-oscillator coupling (`coupling.rs`) for near-unison flue pipes on the same windchest, excluding celeste ranks; verified by 3-way lock/pull/celeste unit tests and Lemmer A/B renders (`-6.38 dB` audible chorus delta, `0.9495` mean release NCC).

### Phase 2 · Format & sample-set fidelity (Done)

4. **GrandOrgue utility sound layers & voicing parity.** Imported `Blower`, `Ambient`, and `Key action Attack/Release` layers (`StopKind::KeyAction`, `UtilityNoiseDefinition`) with independent UI/CLI controls; matched GrandOrgue Friesach bass within `0.03 dB` (`-4.86` vs `-4.89 dB`) and blower/ambient tail within `0.3 dB` (`-57.0` vs `-57.3 dBFS`).
5. **WavPack (`.wv`) and `.orgue` archive packages.** Pure-Rust lossless WavPack v5 decoding (`wavicle`) preserving RIFF `smpl`/`cue ` metadata plus content-addressed `.orgue` ZIP extraction (`orgue.rs`).

### Phase 3 · Breaking the wet-sample ceiling (Done)

6. **Direct/diffuse split & hybrid spectral flue sustain.** Built zero-latency inter-channel coherence `DirectDiffuseSplitter` + wet release-tail swell isolation (`direct_diffuse.rs`) AND parallel offline harmonic flue analyzer + 32-harmonic coupled-trig synthesizer (`spectral_sustain.rs`: `1,487/1,749` Friesach flues and `1,052/1,070` Lemmer flues at `0.990` mean harmonicity, `544 B/pipe`, `0.31–0.55 s` analysis, matching plain wet flues within `0.06–0.29 dB` across all bands while unlocking living wind pitch-sag and pipe coupling on wet flues with zero room-tail wobble).
7. **Swell-box, Reed, and Tremulant A/B verification.** Caught and fixed a 250 Hz parallel phase-cancellation notch in `SwellBoxProcessor` with a strictly monotonic minimum-phase Dal Moro/Braasch shutter chain, and rendered loudness-matched (`-20.0 dBFS`), time-aligned GrandOrgue vs. Schwellwerk comparisons in `~/Downloads/friesach-comparison/` (`4–10 kHz` swell range `+10.25 dB` vs GrandOrgue `+3.10 dB`, `35.6× RT`, `0.9844` mean release NCC).

### Phase 4 · Apple/GNOME-grade UI/UX & Photorealistic Console Artwork (Done)

8. **Native organ console artwork (`panel_view.rs`).** Imported graphical console panels from both GrandOrgue `.organ` (`[Organ]`, `[Panel001..N]`, switches, enclosures, manual keys) and Hauptwerk XML (`DisplayPage`, `ImageSet`/`ImageSetInstance`, exact `KeyImageSet` spacing, `TextInstance` piston labels) into `OrganDefinition::panels`, rendered aspect-preserved with per-control `rune::memo`, drag glissandi, wheel swell shoes, right-click MIDI Learn, and a clean **Controls** fallback toggle.
9. **Determinate organ loading progress & cooperative cancellation.** Added atomic `LoadProgress` in `SampleBank::load_all_ranks_with_progress`, parallel panel image decoding, and a single floating modal progress card (`dialogs.rs`) with live percentage and working `Cancel` (`Esc`) that preserves the previously open organ if cancelled.
10. **Toolbar, Library, Stops, Settings overhaul, primary-source research & visual audit.** Backed every UI decision with primary-source guidelines and critiques in [docs/ui-research.md](docs/ui-research.md) (GNOME HIG, Apple HIG, Mario Guzmán, Tonsky, NN/g, Adam Silver, MainStage/Logic/Pianoteq). Enforced strict No-Organ vs. Organ-Open toolbar separation with icon-backed Audio & Keyboard popovers (`names.rs` device humanizer, scrollable full device list), whole-row Library open affordance, atomic monotonic composite loading progress (`LoadSnapshot`) with peer-worker error short-circuit, theme-aware Console matte + zoom/pan (`1.0×–3.0×`) + Hauptwerk `TextStyle` colors + GO extra-panel manuals, scrollable Settings sidebar & content (`settings_content_scrolls_cleanly_on_wheel_events`), responsive `.flex_wrap()`, plain-language Diagnostics health summary, and 14 headless GPU screenshots verified across Friesach, Lemmer, and dark/light themes with zero compiler or a11y warnings.

## How we verify progress

Every acoustic or DSP change must pass three checks:

1. **Deterministic unit & RT-safety tests** (`cargo test --workspace`) verifying physical bounds and zero audio-thread allocations.
2. **Objective benchmarks** (`schwellwerk-cli bench-release`, `bench-wind`, `bench-swell`, `bench-room`, `bench-stream`).
3. **Loudness-matched A/B listening** (`-20.0 dBFS` active RMS, time-aligned) comparing before/after or Schwellwerk vs. GrandOrgue on real sample sets (`Friesach.organ`, `Lemmer`), keeping changes only when they demonstrably improve realism without introducing artifacts.
