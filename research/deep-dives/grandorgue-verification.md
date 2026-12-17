# GrandOrgue tuning/playback claims: verification deep dive

## Scope, pins, and evidence labels

Audited the checked-out trees read-only:

| Tree | Commit |
|---|---|
| upstream `~/dev/external/grandorgue` | [`2bdd789c4672dfa61808ef98eb343c0582c515ae`](https://github.com/GrandOrgue/grandorgue/tree/2bdd789c4672dfa61808ef98eb343c0582c515ae) |
| fork `~/dev/projects/grandorgue-rune` | [`6a0a2cb4238d932c4d3c748ec9bdcc8420b7a55f`](https://github.com/GrandOrgue/grandorgue/tree/6a0a2cb4238d932c4d3c748ec9bdcc8420b7a55f) |

Inline citations link to immutable commit permalinks, with line ranges. **Source fact** means directly visible in that revision. **Numerical probe** means arithmetic reproduced from the stated formula (not listening or organ measurement). **Inference** means a consequence of the source/math, not an observed sound-quality result. I did not benchmark, load a sample set, or test an acoustic instrument.

## Findings at a glance

1. The fixed-point resampling increment and the phase-table grid are distinct quantizers. `UPSAMPLE_BITS=13` does **not** mean pitch is always quantized in 1/8192-semitone or 1/8192-cent steps. Increment quantization is `round(rate*8192)`; phase addressing is 8192 phases/source-frame. At unity, adjacent increment values differ by about **0.211 cents**. At other source/session ratios, one increment count has a different pitch step. The notes' “0.21–0.46 cent” examples are plausible at the specified rates, but “coarse quantizes every pipe's pitch” needs this qualification.
2. Upstream computes temperament retuning relative to sample pitch metadata. The fraction subtraction is real, but does **not** prove that every sample’s natural per-pipe mistuning is erased. It only subtracts the declared/parsed metadata fraction and adjusts by declared key/harmonic/ODF corrections; it does not measure the WAV’s actual fundamental. If metadata describes actual measured pitch exactly, then that measured deviation is indeed canceled. If metadata is absent/defaulted, not exact, or describes nominal pitch, residual scatter remains. The strong “completely erases natural imperfections” claim in note 12 is conditional, not universal.
3. Pitch correction, tuning, and temperament are different paths. In non-original temperament, auto correction uses the pitch-correction tree plus auto-tuning correction and target temperament; manual `PitchTuning`/GUI tuning is separately combined by `GetManualTuningPitchOffset()`. Be careful not to call all config tuning “stripped out.”
4. The attack random factor is a **frequency ratio** drawn at note creation, not sample-choice randomization. Attack/release alternative selection is a separate randomized circular scan. It may select the same candidate again; but qualified candidates are not necessarily equiprobable in every case because scan order interacts with “best match” updates.
5. Release selection is based on the held duration and matching tremulant state, with shortest sufficient `max_playback_time`; its tie resolution depends on randomized scan order. Release pitch is not necessarily discontinuous: aligned release initialization inherits source-position fraction / increment state (with sample-rate conversion), whereas the non-aligned path starts at index zero with provider tuning. Attack random pitch factor is not explicitly passed to that non-aligned release initialization. Whether this is audible depends on release metadata and alignment, not guaranteed by source alone.
6. Release alignment is **not** general phase locking across perspectives. It maps a summed mono amplitude/slope-sign observation to a release start index. The stream’s resampling position is inherited, but this is continuity of playback rate/fraction, not waveform phase matching across different files or microphone perspectives.
7. GrandOrgue’s source represents at most two channels per sample in these trees; the “separate microphone perspectives beating due to independently randomized pitch” issue is a plausible warning about architectures that instantiate perspectives as separate voices, but it is not demonstrated as a GrandOrgue defect by these code paths. The single-pipe-coherence invariant in note 32 is a design proposal, not evidence about GO.
8. Interpolation claims about alias attenuation (e.g. “−45 to −55 dB”) are not established by tap count alone. The source proves 8 taps, a Lanczos window, fixed Nyquist-style kernel and finite phase table. Actual attenuation requires a defined frequency/rate/phase sweep; no such spectral measurement was performed here.

## 1. Pitch conversion and tuning paths

### What the code actually computes

In upstream, `GOSoundingPipe::GetAutoTuningPitchOffset()` starts from zero. If pitch is not ignored and a sample MIDI key exists, it adds:

`1200*log2(HarmonicNumber/8) + 100*(pipe MIDI key - sample MIDI key) - sample MIDI pitch fraction`

Then it adds effective `PitchCorrection` and `AutoTuningCorrection`. This is the *auto* path. The formula is at [upstream `GOSoundingPipe.cpp`, lines 375–390](https://github.com/GrandOrgue/grandorgue/blob/2bdd789c4672dfa61808ef98eb343c0582c515ae/src/grandorgue/model/GOSoundingPipe.cpp#L375-L390). Effective sample key/fraction selection, including the ODF override and the rule that an ODF MIDI key suppresses sample fraction unless separately overridden, is at [lines 400–414](https://github.com/GrandOrgue/grandorgue/blob/2bdd789c4672dfa61808ef98eb343c0582c515ae/src/grandorgue/model/GOSoundingPipe.cpp#L400-L414). WAV `smpl` pitch fraction parsing converts the unsigned fraction to cents at [upstream `GOWave.cpp`, lines 109–116](https://github.com/GrandOrgue/grandorgue/blob/2bdd789c4672dfa61808ef98eb343c0582c515ae/src/core/GOWave.cpp#L109-L116).

The tuning tree is additive over config ancestors: [upstream `GOPipeConfigNode.h`, lines 25–94](https://github.com/GrandOrgue/grandorgue/blob/2bdd789c4672dfa61808ef98eb343c0582c515ae/src/grandorgue/model/pipe-config/GOPipeConfigNode.h#L25-L94). `GetManualTuningPitchOffset()` returns effective `PitchTuning + ManualTuning`; `GetAutoTuningPitchOffset()` returns pitch correction + auto tuning (after its metadata/harmonic calculation) [upstream `GOSoundingPipe.cpp`, lines 367–390](https://github.com/GrandOrgue/grandorgue/blob/2bdd789c4672dfa61808ef98eb343c0582c515ae/src/grandorgue/model/GOSoundingPipe.cpp#L367-L390). Therefore describe these as two parallel user/config paths, not one universally applied sum.

The harmonic term is mathematically exact for a declared harmonic number relative to 8: `H=24` contributes `1901.955...` cents and `H=40` contributes `2786.314...` cents. This says what correction is requested; it does not independently establish that a real mutation sample is tuned purely relative to its key. Source inference: the target temperament offset indexed by the pipe key can preserve the intended harmonic relation when ODF metadata is correct. It cannot correct mislabeled sample pitch or special celeste behavior automatically.

### Is original pipe mistuning removed?

For a WAV whose sample pitch metadata encodes its true measured pitch, subtracting the full `m_SampleMidiPitchFraction` does remove that fractional deviation from the auto-retuning calculation. But the engine does not estimate true pitch from the waveform here. It trusts `smpl` metadata or ODF values, and permits no sample fraction when the effective MIDI key is explicitly supplied absent an ODF fraction. Thus the “all authentic imperfections disappear” claim in research note 12 §6.1/6.3 is too categorical.

More precisely: any measured difference represented in the pitch fraction (and key/harmonic metadata) is normalized out by this formula; unrepresented deviations in the actual waveform survive. If the ODF pitch correction has been authored to include or cancel a pipe deviation, the result differs again. Moreover, the code path says nothing about “all unison ranks collapse to identical frequencies” unless their providers, config corrections and actual sample data meet those assumptions. `GetManualTuningPitchOffset()` is separate. See the actual calculation above and the use of these offsets in [upstream `GOSoundingPipe.cpp`, lines 441–462](https://github.com/GrandOrgue/grandorgue/blob/2bdd789c4672dfa61808ef98eb343c0582c515ae/src/grandorgue/model/GOSoundingPipe.cpp#L441-L462).

### Fork status

The fork retains the same conceptual auto-tuning formula and metadata inputs, while refactoring resampling into `sound/dsp-kernels/`. Its fraction is still 13-bit (`UPSAMPLE_BITS=13`); the fork header documents the scale and rounding explicitly [fork `GOSoundResample.h`, lines 81–115, 197–214](https://github.com/GrandOrgue/grandorgue/blob/6a0a2cb4238d932c4d3c748ec9bdcc8420b7a55f/src/grandorgue/sound/dsp-kernels/GOSoundResample.h#L81-L115). It also adds a bandlimited path (`BANDLIMITED_POINTS` and related banks); “fork uses a 96-point Kaiser sinc in several cutoff banks” should be pinned to the exact class/configuration path rather than generalized to every interpolation mode [fork header, lines 38–83](https://github.com/GrandOrgue/grandorgue/blob/6a0a2cb4238d932c4d3c748ec9bdcc8420b7a55f/src/grandorgue/sound/dsp-kernels/GOSoundResample.h#L38-L83).

## 2. Resampling math: quantization is ratio-dependent

Upstream defines eight polyphase taps and 8192 phase units [header, lines 25–40](https://github.com/GrandOrgue/grandorgue/blob/2bdd789c4672dfa61808ef98eb343c0582c515ae/src/grandorgue/sound/playing/GOSoundResample.h#L25-L40). `Init(factor)` rounds `factor*8192` to an integer increment, optionally scaled by an existing increment [source, lines 34–40](https://github.com/GrandOrgue/grandorgue/blob/2bdd789c4672dfa61808ef98eb343c0582c515ae/src/grandorgue/sound/playing/GOSoundResample.cpp#L34-L40). Separately, the current fractional source position indexes the coefficient phase. Consequently:

* The **phase grid** is `1/8192` source frame.
* The **increment grid** is `1/8192` source frames per output frame, and its relative ratio quantum is approximately `1/(8192*R)` around ratio `R`.
* Pitch step in cents near rate `R` is approximately `1200/ln(2)/(8192*R)`.

Numerical probes (formula only):

| Ratio before increment rounding | Increment | Adjacent increment pitch step |
|---:|---:|---:|
| 1.000000 (unity) | 8192 | 0.2113 cents |
| 44100/96000 = 0.459375 | 3763 (rounded) | 0.4599 cents |
| 48000/96000 = 0.5 | 4096 | 0.4227 cents |

This supports note 12’s specific illustrative figures, but they are *not* a universal single “pipe tuning resolution”. For the 44.1→96 case the nearest increment is 3763; the rate rounding error depends on both the requested pitch ratio and sample-rate ratio. The cents per LSB table here is the adjacent-step spacing; maximum rounding error is about half of that, away from endpoint quirks. The executable arithmetic companion is `go-checks/pitch_increment.py`.

The resampler kernel is created from sinc samples and multiplied by a Lanczos window [upstream `GOSoundResample.cpp`, lines 48–84](https://github.com/GrandOrgue/grandorgue/blob/2bdd789c4672dfa61808ef98eb343c0582c515ae/src/grandorgue/sound/playing/GOSoundResample.cpp#L48-L84). The fractional phase indexes the table [upstream header, lines 240–277](https://github.com/GrandOrgue/grandorgue/blob/2bdd789c4672dfa61808ef98eb343c0582c515ae/src/grandorgue/sound/playing/GOSoundResample.h#L240-L277). Source establishes finite support and phase quantization, not the generic stop-band figures claimed in the notes. For downsampling, the fixed kernel’s anti-alias performance should be measured against ratio and test tone; do not assert a particular dB result from “8 taps” alone.

## 3. Randomization and attack/release selection

`GetRandomFactor()` returns 1 when disabled; otherwise it applies an approximately uniform ±1-cent multiplicative rate offset [upstream engine, lines 256–263](https://github.com/GrandOrgue/grandorgue/blob/2bdd789c4672dfa61808ef98eb343c0582c515ae/src/grandorgue/sound/GOSoundOrganEngine.cpp#L256-L263). It is sampled when a sampler’s attack stream is initialized [lines 426–461](https://github.com/GrandOrgue/grandorgue/blob/2bdd789c4672dfa61808ef98eb343c0582c515ae/src/grandorgue/sound/GOSoundOrganEngine.cpp#L426-L461). The random variable is not re-evaluated each output sample; describing it as per-keystroke/per-note-on is right. The endpoint distribution is only approximately uniform in cents because the code is uniform in a linear factor derived from one cent.

Attack choice has separate qualification rules (velocity, elapsed time since release, wave-tremulant state) and randomized circular scan [upstream provider, lines 199–226](https://github.com/GrandOrgue/grandorgue/blob/2bdd789c4672dfa61808ef98eb343c0582c515ae/src/grandorgue/sound/providers/GOSoundProvider.cpp#L199-L226). The scan starts at `abs(rand())`, then picks a candidate by comparison of velocity/time constraints. Release choice separately filters tremulant state and max playback duration, preferring the shortest sufficient duration [lines 227–250](https://github.com/GrandOrgue/grandorgue/blob/2bdd789c4672dfa61808ef98eb343c0582c515ae/src/grandorgue/sound/providers/GOSoundProvider.cpp#L227-L250). Random start does not guarantee uniform choice among all equally valid choices where comparison order changes which candidate remains “best”; nor does the code enforce no immediate repeat.

Research note 32’s “random circular sample/loop selection” is broadly true but combines two mechanisms. `PickEndSegment` is loop-end selection, separately [upstream `GOSoundAudioSection.cpp`, lines 205–218](https://github.com/GrandOrgue/grandorgue/blob/2bdd789c4672dfa61808ef98eb343c0582c515ae/src/grandorgue/sound/playing/GOSoundAudioSection.cpp#L205-L218). A circular scan that chooses among alternatives does not itself establish a round-robin bag or consecutive-repeat probability exactly `1/N`; that probability only follows under uniform independent choice among N equivalent candidates.

### Release pitch and onset/release continuity

Release selection uses actual elapsed key-hold time and the active wave-tremulant state, as above. The release starts either with alignment or a regular stream. The regular path receives `this_pipe->GetTuning()/sampleRate`, while the attack path received `GetRandomFactor()*GetTuning()/sampleRate` [upstream engine, release lines 533–660](https://github.com/GrandOrgue/grandorgue/blob/2bdd789c4672dfa61808ef98eb343c0582c515ae/src/grandorgue/sound/GOSoundOrganEngine.cpp#L533-L660). This is a genuine difference in initialization. It is not sufficient to conclude a perceptible jump: alignment may be used, release material can have independent pitch, and the old attack voice is faded out while the release voice fades in. Phrase as “potential pitch-factor discontinuity on the unaligned path,” not unconditional audible pitch jump.

Aligned initialization inherits the existing stream state and uses release alignment’s chosen sample offset [upstream `GOSoundStream.cpp`, lines 326–355](https://github.com/GrandOrgue/grandorgue/blob/2bdd789c4672dfa61808ef98eb343c0582c515ae/src/grandorgue/sound/playing/GOSoundStream.cpp#L326-L355). The alignment table is built/looked up from amplitude and derivative-sign bins, not harmonic phase or cross-correlation [upstream `GOSoundReleaseAlignTable.cpp`, lines 53–215](https://github.com/GrandOrgue/grandorgue/blob/2bdd789c4672dfa61808ef98eb343c0582c515ae/src/grandorgue/sound/playing/GOSoundReleaseAlignTable.cpp#L53-L215). `GetHistory()`’s end-segment indexing uses the virtual end pointer and is subtle; fork history specifically includes a loop-transition/release-alignment fix. Treat the upstream indexing concern as a source-derived suspected defect unless exercised with a reproducer; not verified acoustically here. Fork implementation is [fork `GOSoundStream.cpp`, lines 435–452](https://github.com/GrandOrgue/grandorgue/blob/6a0a2cb4238d932c4d3c748ec9bdcc8420b7a55f/src/grandorgue/sound/playing/GOSoundStream.cpp#L435-L452).

## 4. Perspectives and phase locking

These concepts should not be conflated:

* **Shared pitch ratio**: voices representing the same physical pipe/perspective could share one control state. If independently instantiated perspectives get independent random factors, they can beat; that is a mathematically valid inference.
* **Shared resampling phase accumulator**: within a stream, one accumulator advances the source position. Stereo channels are sampled at that same position (not separate pitch trajectories).
* **Waveform phase alignment**: distinct recordings of the same pipe need not have matching absolute phase, sample start, room response, or microphone delay. Sharing a rate trajectory does not align them.
* **Acoustic phase locking**: coupled real pipes’ nonlinear synchronization is not implemented by merely sharing the same static pitch offset.

GrandOrgue’s inspected sample format permits up to two channels, so they are stereo channels of a sample rather than the documented separate Close/Main/Rear perspective set [upstream `GOSoundDefs.h`, lines 20–30](https://github.com/GrandOrgue/grandorgue/blob/2bdd789c4672dfa61808ef98eb343c0582c515ae/src/grandorgue/sound/GOSoundDefs.h#L20-L30). No evidence here establishes independent perspective voices in GO. Notes 32’s single-pipe multi-perspective invariant is a reasonable Schwellwerk requirement, while the claim that Hauptwerk’s random detuning actually makes perspectives beat is sourced to external sample-set guidance and is outside this source audit.

## 5. Release scaling and timing claims

Source confirms release selection by key duration, release alignment option, detached release routing, and scaled release heuristics [upstream engine, lines 533–660](https://github.com/GrandOrgue/grandorgue/blob/2bdd789c4672dfa61808ef98eb343c0582c515ae/src/grandorgue/sound/GOSoundOrganEngine.cpp#L533-L660). There is a concrete comment/code mismatch: code uses 500 ms below MIDI 24 despite comment saying 800 ms; interpolation uses the code’s 500-ms endpoint. Keep that factual discrepancy.

Crossfade lengths: the release section’s ODF length is selected when present; otherwise provider attack-switch crossfade is used. The separate key-dependent default `get_fader_length()` is not unconditionally the release crossfade if explicit metadata exists [upstream provider, lines 185–199](https://github.com/GrandOrgue/grandorgue/blob/2bdd789c4672dfa61808ef98eb343c0582c515ae/src/grandorgue/sound/providers/GOSoundProviderWave.cpp#L185-L199). Avoid presenting the default as every release’s actual fade length.

## 6. Claims from the four notes: disposition

| Claim | Audit disposition |
|---|---|
| 13-bit position, 8-tap Lanczos polyphase | Verified upstream. Distinguish phase grid from increment quantization. |
| 0.211 cent at unity; ~0.46 at 44.1→96; ~0.423 at 48→96 | Reproduced from the increment formula. These are adjacent rate-grid spacings, not max errors (roughly half-step), and vary with ratio. |
| 8-tap filter gives −45 to −55 dB alias rejection | Not verified; requires transfer/alias sweep and exact definition. |
| Every non-original temperament erases all natural per-pipe mistuning | Overstated. It cancels metadata-encoded fractional pitch; it does not measure waveform pitch. Conditional on metadata semantics/accuracy. |
| `RandomizeSpeaking` is ±1 cent per note-on | Verified as approximate cent range and per sampler initialization; not steady drift. |
| Release lacks attack random factor | Verified for unaligned path; aligned path inherits stream resampling state. “Audible jump” is inference, not measured. |
| Attack/release/loop alternatives can repeat | Source permits repeat; exact `1/N` probability requires equivalent uniform choices and is not guaranteed by general selection logic. |
| Release alignment is crude amplitude/slope-bin matching | Verified; not waveform/harmonic phase correlation. |
| Multi-perspective phase-coherence bug in GrandOrgue | Not shown in the audited GO implementation; distinguish theoretical risk from code fact. |
| Mutations become mathematically pure under harmonic-number correction | Formula supports harmonic interval correction relative to note and target key class, assuming metadata/ODF is correct; not a blanket acoustic result for every stop. |
| Temperature, natural scatter, Arnold locking values | Not verified by GO source. They are physical/literature claims and should remain explicitly sourced to empirical literature, not attributed to this audit. |

## Remaining gaps

* No rendered waveform test of upstream/fork interpolation or release transition; no quantitative alias-rejection sweep. The tap count/kernel inspection cannot replace this.
* No synthetic release-alignment fixture was built. The claimed upstream history pointer defect merits a minimal C++ test using a loop that is already in its end segment, comparing expected source indices to `GetHistory()`.
* No organ/sample measurement validates how sample-set authors encode `smpl` fractions; that metadata interpretation is pivotal to the “imperfection loss” claim.
* Fork interpolation banks and exact quality-selection wiring were only source-inspected at the constants/header level, not runtime tested.

## References

Research notes reviewed: `12-tuning-temperaments.md`, `16-grandorgue-architecture.md`, `22-sample-playback-engineering.md`, `32-natural-variation.md`. All code citations above use immutable commit permalinks so line references remain tied to the audited tree.
