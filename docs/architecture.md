# Schwellwerk Architecture Specification

**Status:** Living architectural baseline for Milestone 1+ (Rust core + Rune native UI).  
**Primary goal:** Surpass Hauptwerk and GrandOrgue on **sound quality, real-time performance, memory footprint, and usability** — grounded in acoustic physics, objective DSP verification, and real open measurements rather than folklore.

---

## 1. Guiding Principles

1. **Physical pipe identity first.** Every physical pipe has one canonical identity (`PipeId`). Keys, manuals, couplers, borrowed/unified stops, and combination pistons resolve to a reference-counted demand set on `(RankId, PipeIndex)` *before* audio synthesis. Removing one route while another holds the same pipe never triggers a premature release; a multi-perspective pipe charges the wind system **once**.
2. **Strict real-time / non-real-time separation.** The audio callback never allocates, blocks, locks mutexes, touches the filesystem, decodes compressed audio, or runs UI logic. All organ loading, sample decoding, streaming I/O, and snapshot construction live on dedicated worker threads and cross into the audio engine via lock-free SPSC rings and deferred reclamation.
3. **Physics-grounded, quantitatively verified DSP.** Because development does not rely on manual "tune-by-ear" voicing, every DSP stage must be:
   - derived from primary acoustic literature or measured datasets (Koenig 2026 wind data, MusicSphere St. Jakobus paired room/pipe captures, Braasch 2008 & Dal Moro 2023 swell-box acoustics, Verge 1995 / Castellengo / Woolley 2006 onset/action dynamics),
   - **strictly non-destructive when bypassed** (bit-clean reference playback of existing sample sets first), and
   - backed by automated quantitative tests (stopband alias rejection, continuous pitch accuracy, release seam cross-correlation & RMS dip, wind RMSE in Pa, room decay/early-energy error, p99.99 callback latency).
4. **Hauptwerk-first realism strategy:**
   - *Track 1 (Primary):* Load unencrypted Hauptwerk XML (`*.Organ_Hauptwerk_xml`, compact/expanded/composite `_Include`, and CODM `*.CustomOrgan_Hauptwerk_xml`) directly, unlocking Hauptwerk's richer physical metadata (3-D pipe coordinates, up to 8 phase-locked microphone perspectives, physical `WindCompartment` + bellows + per-pipe mass flow rates, per-pipe enclosures, and `SwitchLinkage` / `Combination` pistons).
   - *Track 2 (Next-gen realism):* Support a native, versioned Schwellwerk organ IR (`OrganDefinition`) carrying explicit pipe/chest/wind-network topology, dry/multi-perspective metadata, spatial coordinates, and SRIR room routing — enabling causal wind modeling, dry-source enclosures/tremulants, and persistent distributed room acoustics without double ambience.

---

## 2. Crate & Module Architecture (Rust Workspace + Rune UI)

```text
schwellwerk/
├── Cargo.toml                      # Rust 2024 workspace
├── docs/
│   └── architecture.md             # This document
└── crates/
    ├── schwellwerk-core/           # Pure domain model & deterministic console state machine
    │                               # Zero audio-I/O, zero OS/UI deps. Fully property-testable.
    ├── schwellwerk-dsp/            # RT-safe DSP kernels & physical models
    │                               # (polyphase sinc resampler, multichannel release aligner,
    │                               #  lumped wind network ODE solver, enclosure shelf/LPF,
    │                               #  tremulant/wind modulation, FTZ/DAZ utilities)
    ├── schwellwerk-formats/        # WAV/RIFF reader (`smpl` loops, `cue ` markers, PCM 8/16/24/32f),
    │                               # GrandOrgue `.organ` importer -> typed Organ IR + conversion report,
    │                               # (Milestone 2: `.orgue`, WavPack, unencrypted Hauptwerk XML, native JSON)
    ├── schwellwerk-engine/         # Lock-free polyphonic audio engine + deterministic offline renderer
    │                               # (voice pool, duration-aware release selection, aligned handoff,
    │                               #  windchest/enclosure/tremulant routing, telemetry counters)
    ├── schwellwerk-cli/            # Headless CLI: inspect ODFs, deterministic MIDI/script -> WAV render,
    │                               # automated DSP verification & GrandOrgue-comparison benchmarks
    └── schwellwerk-ui/             # Native Rune GUI (github.com/anomalyco/rune), docked console tabs,
                                    # PipeWire/JACK/ALSA/WASAPI/CoreAudio device setup (Milestone 2+)
```

### Dependency DAG (strictly acyclic)
- `schwellwerk-core` → `serde` (pure data & deterministic state machine)
- `schwellwerk-dsp` → pure `std` (optional SIMD via `wide`/`pulp` once benchmarked)
- `schwellwerk-formats` → `schwellwerk-core`
- `schwellwerk-engine` → `schwellwerk-core`, `schwellwerk-dsp`
- `schwellwerk-cli` → `schwellwerk-core`, `schwellwerk-dsp`, `schwellwerk-formats`, `schwellwerk-engine`
- `schwellwerk-ui` → `schwellwerk-core`, `schwellwerk-formats`, `schwellwerk-engine`, `rune`, `rune-kit`

---

## 3. Core Subsystem Specifications

### 3.1 Console Semantics & Physical Pipe Identity (`schwellwerk-core`)
Implements the four-layer state model from `research/deep-dives/console-semantics.md`:
1. **Physical inputs:** Device-scoped key states `(DeviceId, ManualId, PhysicalKeyIndex)`, continuous controllers (enclosure shoes, crescendo), latching/momentary stops, ventils, reversible pistons, combination setter.
2. **Logical registration:** Hand-drawn stops, combination recall (explicit scoped replace/add/toggle policies), crescendo overlay (additive or Walze override), ventil gates.
3. **Coupler & routing resolution:** Cycle-safe bounded graph traversal (`Unison`, `SubOctave`, `SuperOctave`, `UnisonOff`, `Bass`, `Melody`, key windows, cascade rules) resolving to destination key demand sets.
4. **Physical pipe demand:** Reference-counted origin set per `(RankId, PipeIndex)`.
   - `0 → >0` emits `PipeEvent::NoteOn { pipe, velocity, timestamp }`.
   - `>0 → 0` emits `PipeEvent::NoteOff { pipe, timestamp }`.
   - Device disconnect cleanly removes only that device's origins, never killing another device's held key on the same pipe and never jumping enclosure shoes to zero.

### 3.2 High-Precision Resampling (`schwellwerk-dsp::resampler`)
Directly fixes GrandOrgue's documented 13-bit fixed-point rate quantization (`0.21–0.46 cents` step) and fixed 8-tap Lanczos aliasing:
- **Phase accumulator:** `f64` continuous source position integrated every sample from instantaneous pitch ratio (`pos += ratio`), giving sub-0.0001 cent pitch accuracy and click-free continuous FM (wind sag, tremulant, tuning drift) with zero block-boundary stepping.
- **Filter bank:** Precomputed Kaiser-windowed sinc polyphase table (`N = 32` taps default High quality, `16` taps Balanced, `4` taps Hermite Fast; `M = 256` fractional phases with linear phase-table interpolation → equivalent to >120 dB phase precision).
- **Adaptive anti-aliasing:** Multiple cutoff-scaled filter banks (`1.0`, `0.85`, `0.70`, `0.55`, `0.40` Nyquist) selected by instantaneous upward playback ratio so upward transposition and temperament shifts do not fold upper partials back into the audible band.
- **Multi-perspective phase lock:** One shared phase accumulator per physical pipe drives all stereo/microphone perspectives together.

### 3.3 Multichannel Cross-Correlated Release Alignment (`schwellwerk-dsp::release_align`)
Replaces GrandOrgue's 64-bin mono amplitude/derivative lookup table:
- At note-off, capture the last `W` frames (default `W = 64` frames ≈ 1.33 ms at 48 kHz) of the active sustain buffer across **all channels** of the stream.
- Search a bounded window `[0, S_max]` at the start of the selected release sample (default `S_max = min(release_len - W, period_samples * 1.5)`, capped at ~2400 frames = 50 ms for 20 Hz bass pipes; configurable per pipe) for the offset maximizing **multichannel normalized cross-correlation (NCC)** with an energy-ratio and small-offset preference penalty:
  $$\text{score}(\tau) = \text{NCC}(\mathbf{x}_{\text{sus}}, \mathbf{y}_{\text{rel}}[\tau]) - \lambda_E \left|\ln\frac{\|\mathbf{y}_{\text{rel}}[\tau]\|}{\|\mathbf{x}_{\text{sus}}\|}\right| - \lambda_\tau \frac{\tau}{S_{\max}}$$
- **Correlation-adaptive crossfade:**
  - High correlation ($\text{NCC} > 0.7$): complementary linear crossfade (`1 - t`, `t`) so coherent signals do not get a +3 dB hump.
  - Low/uncorrelated ($\text{NCC} < 0.3$, e.g. noisy chiff or dense diffuse wet tail): equal-power cosine/sine crossfade (`cos(πt/2)`, `sin(πt/2)`) so uncorrelated tails do not dip −3 dB.
  - Intermediate: smooth blend between linear and equal-power weights.
- **Offline/RT budget:** For RT playback, search runs in O(W·S_max) with coarse-to-fine 2-stage search (stride-4 coarse scan + ±4 fine scan → ~20 µs per note-off, or pre-indexed multi-frame fingerprint for ultra-dense staccato chords). Release streams inherit the pipe's instantaneous pitch ratio so there is never an unaligned pitch jump.

### 3.4 Lumped Pneumatic Wind Network (`schwellwerk-dsp::wind`)
Structured directly on the verified cavity-and-channel topology from Villegas Curulla et al. (*Acta Acustica* 2026) and the multi-chest hierarchy from `06-wind-modeling.md`:
- Explicit node graph: `Regulator (bellows mass-spring-damper + supply valve)` → `Trunk (inertance L, quadratic resistance R)` → `PalletBox / Windchest (compliance C)` → `ToneChannel / Groove (shared per key on slider chests, optional)` → `PipeFoot`.
- Units are strictly SI (`Pa` gauge pressure, `m³/s` volumetric flow, `m³` cavity volumes, `m²` effective areas).
- **Recording-condition delta rule** (from `00-first-experiment.md`): for sampled pipes whose recording already contains their solo startup transient, compute `Δp(t) = p_ensemble(t) − p_solo_baseline(t)` so isolated solo notes play unchanged and wind sag acts strictly on *coupled* demand changes.
- **Wet-sample safety guard:** Pitch-bending a wet recording also bends its captured room tail; wind-induced pitch modulation is disabled by default on wet-tagged sets unless explicitly opted in.

### 3.5 Enclosure & Tremulant Processing (`schwellwerk-dsp::enclosure`, `tremulant`)
- **Enclosure:** Separates pedal position → mechanical shutter-angle slew (configurable velocity/time constant, never hard-jumping on MIDI disconnect) → frequency-dependent transfer filter (cascaded smooth shelving/low-pass biquads fitted to measured closed/open transfer curves like Braasch 2008 / Dal Moro 2023, rather than GrandOrgue's single flat gain or naive 1-pole).
- **Tremulant:** Supports both recorded wave-tremulant sample selection and causal pressure-driven modulation sharing one clock per tremulant mechanism with smooth startup/shutdown ramps and zero note retriggering.

### 3.6 Formats & Importer (`schwellwerk-formats`)
- **WAV/RIFF reader & frame-range streamer:** Strict chunk-boundary-validated reader parsing `fmt `, `data`, `smpl` (all loop tuples, MIDI unity note, MIDI pitch fraction), and `cue ` (release marker offsets), supporting PCM 8/16/24/32-bit and 32-bit float, mono/stereo/multichannel, plus header-only scanning and zero-alloc frame-range streaming.
- **Unencrypted Hauptwerk XML importer (`hauptwerk.rs`):** Handles expanded, compact single-letter, composite `_Include`, and CODM definitions, extracting playable divisions/keyboards, all 8 microphone perspective layers, 3-D pipe coordinates, physical `WindCompartment` + bellows + per-pipe mass flow conductance, `SwitchLinkage` + `Combination` pistons, duration-aware releases, enclosures, tremulants, and `KeyAction` couplers — while strictly refusing encrypted `.hbx`/`.hbw` files.
- **Explicit `ImportReport`:** Every imported object, 3-D position, wind-flow pipe, and licence/compatibility warning is counted and surfaced — zero silent drops.

---

## 4. Verification & Benchmark Plan (Objective, Ear-Independent)

Every milestone ships with reproducible automated verification in `schwellwerk-cli`:

| Milestone | Deliverable | Automated Acceptance Gates & Verified Results |
|---|---|---|
| **M1 (Done)** | Workspace + `core` + `dsp` + `formats` + `engine` + `cli` | 1. All console semantics invariants pass (`0→>0`, `>0→0`, shared-rank release, coupler cycles, device disconnect).<br>2. Resampler passes >90 dB stopband alias rejection at +1/+2/+7 semitones and <0.001 cent pitch error.<br>3. Release aligner beats GO-style 2-sample bin aligner on Friesach (`NCC 0.9251 vs 0.6242`, mean seam err `0.15 dB vs 0.76 dB` over 1,000 seams).<br>4. Full `Friesach.organ` parses in `~27 ms` (2,928 pipes, 9,976 releases) and renders deterministically at >60× RT with 0 NaNs. |
| **M2 (Done)** | Koenig wind validation + Dal Moro swell + hybrid streaming + RT audio/MIDI + Rune UI | 1. Lumped groove+foot ODE validated against all 22 Koenig 2026 pipes @ 51.2 kHz (`Pg/Pf RMSE < 0.001 Pa`, `PRT_grv RMSE = 0.27–0.30 ms`, `PRT_f RMSE = 1.02 ms` at `Σ = 0.85`).<br>2. Dal Moro two-path swell box (wall LP + slit HP + internal cavity buildup + direct/diffuse DRR split) verified quantitatively.<br>3. Hybrid attack-resident + async disk streaming cuts full Friesach RAM by `67.7%` (`7.45 GB vs 23.10 GB`), loads in `3.95 s`, meets `64-frame @ 48 kHz` deadlines (`418` peak voices, `677` stream opens, `0` underruns, `883 µs` max < `1,333 µs` budget, `0/3000` misses) with mathematically verified **0 heap allocations** (`rt_no_alloc`).<br>4. Playable native Rune standalone app (`crates/schwellwerk-ui`) with `cpal` audio, `midir` MIDI hotplug, live wind/voice/latency telemetry, interactive manual, and drag-and-drop `.organ` loading. |
| **M3 (Done)** | Hauptwerk XML + Spatial/Room engine + blind A/B kit | 1. Unencrypted Hauptwerk XML importer (`crates/schwellwerk-formats/src/hauptwerk.rs`) covering expanded, compact single-letter, and CODM formats with 3-D pipe coordinates and strict `.hbx`/`.hbw` refusal.<br>2. Multi-source image-source early reflections + partitioned FFT stereo convolver (`< 1e-4` vs direct convolution) + 8-channel unitary Hadamard FDN validated against MusicSphere St. Jakobus Church Ilmenau (`D20 = 0.654 s` vs `0.657 s` median, `E10 = 21.3%`, `E50 = 40.8%`, 6-band RMSE `0.122 s`), coupled directly to Dal Moro direct/diffuse swell sends.<br>3. Loudness-matched randomized blind A/B WAV kit (`schwellwerk-cli ab-kit`) with listener sheet and sealed objective telemetry `answer_key.json`. |
