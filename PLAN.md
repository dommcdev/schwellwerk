# Schwellwerk project plan

This is the durable record of Dominic's decisions and the sound-quality, performance, and usability roadmap. Add a dated entry when direction changes. Keep the active task queue in [TODO.md](TODO.md) and supporting paths, commands, and sources in [REFERENCES.md](REFERENCES.md).

## Product decisions · 27 December 2026

1. **Ground every acoustic feature in physics and measurements.** Keep the full research library in the sibling `../schwellwerk-research` repository. Never claim an improvement without objective metrics and loudness-matched A/B listening against GrandOrgue or bypass.
2. **Respect the recording.** On wet sample sets (like Friesach), preserve the recorded room and avoid naive pitch-shifting or filtering that wobbles or muffles baked-in reverberation. Unlock deeper physics on wet sets only via clean direct/diffuse separation or source-level modeling.
3. **Zero allocations on the real-time audio thread.** Every DSP change must preserve lock-free, allocation-free callback execution and pass real-time safety tests.
4. **Honest parity before claiming superiority.** On our 27 December Friesach A/B comparison, Schwellwerk matched GrandOrgue's tone with slightly cleaner staccato release seams (`0.947` mean NCC) and ~10× faster load/render, but missed GrandOrgue's blower/ambient/key-action utility layers and had not yet wired several high-impact acoustic models from the research library.

## Roadmap

### Phase 1 · Source-level pipe physics (highest sound-quality impact)

1. **Per-pipe foot-pressure onset transients (`GrooveFootState`).** Wire the validated Koenig (2026) groove-to-foot ODE per voice so pallet opening velocity, groove pressure sag, and voicing shape attack chiff, speech delay, and onset envelope organically—without replaying identical mechanical attacks.
2. **Extinction pitch-droop & warm-pipe rapid restarts.** Model slight flue pitch/brightness droop during pallet closure and residual pipe oscillation on fast repetitions (<150 ms) so rapid notes re-excite a warm pipe with reduced chiff rather than triggering a cold attack.
3. **Pipe-to-pipe mutual acoustic coupling.** Model subtle acoustic phase/frequency pulling between closely pitched pipes on the same windchest (within ~1–3 cents) while preserving intentional celeste beats and recorded tuning.

### Phase 2 · Format & sample-set fidelity

4. **GrandOrgue utility sound layers & voicing parity.** Import and control `Blower`, `Ambient`, and `Key action Attack/Release` noise layers from GrandOrgue `.organ` files, and audit `AmplitudeLevel`/`Gain` scaling against GrandOrgue's mixer (resolving the measured `+1.1 dB` low-end delta on Friesach).
5. **WavPack (`.wv`) and `.orgue` archive packages.** Native decoding for compressed GrandOrgue sample sets so users can open standard `.orgue` packages directly without manual extraction.

### Phase 3 · Breaking the wet-sample ceiling

6. **Direct/diffuse split & hybrid spectral sustain.** Separate direct pipe speech from diffuse room tail (or synthesize steady sustain harmonically for well-behaved flues) so living wind pitch-sag, swell-box filtering, and pipe coupling work naturally even on wet sample sets without wobbling the room.
7. **Tremulant & swell-box A/B verification.** Render loudness-matched Swell-box, Reed, and Tremulant comparisons against GrandOrgue on Friesach and Lemmer, verifying Dal Moro two-path enclosure realism and wave-tremulant modulation dynamics.

## How we verify progress

Every acoustic or DSP change must pass three checks:

1. **Deterministic unit & RT-safety tests** (`cargo test --workspace`) verifying physical bounds and zero audio-thread allocations.
2. **Objective benchmarks** (`schwellwerk-cli bench-release`, `bench-wind`, `bench-swell`, `bench-room`, `bench-stream`).
3. **Loudness-matched A/B listening** (`-20.0 dBFS` active RMS, time-aligned) comparing before/after or Schwellwerk vs. GrandOrgue on real sample sets (`Friesach.organ`, `Lemmer`), keeping changes only when they demonstrably improve realism without introducing artifacts.
