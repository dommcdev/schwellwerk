# Friesach organ sample survey

**Purpose.** Extend `research/34-friesach-sample-analysis.md` from three mid-C pipes to a reproducible census of the installed Friesach material, plus a bounded, pitch-stratified audio sample. This is an empirical file survey, not a claim to characterize every performance or the recording venue. The source organ definition and samples under `~/programs/GrandOrgue/Organs/` were only read. No audio is copied into this project.

## Results at a glance

The source tree contained **12,148 WAVs in 50 immediate directories**. All 12,148 were readable by libsndfile and passed the script's RIFF chunk-boundary walk. Of these, 12,144 were stereo 24-bit PCM at 48 kHz; four tremulant-control waveforms were floating-point at 22.05 kHz (two stereo, two mono). The full inventory is `deep-dives/friesach/wav-inventory.csv`, including frames, duration, byte size, and `smpl` loop tuples. It records **2,277 files with one loop region each**. The script found no files with multiple loop regions.

ODF parsing found **44 rank sections**, **2,392 attack pipe entries**, and **9,625 release entries** in those ranks. The whole-Odf pipe index is available in `odf-pipes.csv`, including rank and source paths, release count and release paths, and release key-press thresholds where present. Those counts are ODF references, not necessarily unique files: ranks may share a source path and the definition also references non-rank effect/noise assets. WAV filesystem census and ODF reference counts therefore have different denominators.

For audio measurement, the script deterministically selected up to five attacks per rank, spread across the rank's ordered pipe entries. The result has **220 files across all 44 ranks** and is tabulated in `pitch-sample.csv`; no pitch rows failed. Samples include flues, reeds, mutations and mixtures, and the rank names preserve the ODF's divisions. This is a balanced *rank* sample, not a random sample of all audio, and mixtures are not single-pipe timbres.

## Reproduction and artifacts

Requires the existing `/tmp/schwellwerk-analysis/v` environment with NumPy and SoundFile. Run from any directory:

```sh
/tmp/schwellwerk-analysis/v/bin/python -I \
  ~/dev/projects/schwellwerk/research/deep-dives/friesach/survey.py
```

The script reads `Friesach.organ` and `Data - Friesach` in place, writes only the three derived CSVs and `summary.json` alongside itself, and holds one decoded file at a time. Its pitch pass is bounded to at most five attack files per ODF rank, reads each selected file, converts to mono, and analyzes a short excerpt. No FLAC encoding or temporary copies are made. The CSV inventory is intentionally detailed (12,148 rows); `summary.json` is compact and reports the format histogram and audit totals.

The inventory uses libsndfile's subtype/rate/channel/frame header fields, then independently walks RIFF chunks to extract `smpl` loop records and reject chunks extending beyond the declared RIFF extent. The tuple contains loop cue identifier, inclusive start/end as stored, fraction, and play count. Preserve the source convention as raw metadata; consumers should verify the WAV `smpl` semantics they implement rather than silently treating end as exclusive. The script is not a general-purpose RF64/WAVE extensible validator.

## Audio and pitch interpretation

`pitch-sample.csv` reports a mono-averaged, 0.25–2.25 s excerpt; downsampled by integer stride to roughly 12 kHz; a Hann-windowed FFT; and a harmonic-product-style candidate score over six harmonics, followed by local parabolic interpolation. `nearest_et_cents` is relative to the nearest equal-tempered MIDI note, not an ODF tuning target. The `frame_peak_frequency_sd_hz` is the standard deviation of strongest local spectral peaks in up to four consecutive half-second windows. It is a coarse stability diagnostic, **not** a confidence interval or calibrated vibrato measure. It is also vulnerable to harmonic selection, mixtures, tremulant modulation, transient contamination, inharmonicity, octave errors and low-frequency FFT resolution. `f0_hz_hps` should be treated as a candidate estimate only; do not claim cent-level tuning accuracy from this method.

This pass establishes that pitch/family-stratified, multi-rank analysis is feasible and gives reproducible candidate data for selecting validation cases. Before using tuning statistics as a product target, validate against manually inspected spectra or a second estimator (e.g. autocorrelation/YIN with harmonic checks), inspect both stereo channels, mask attack/release boundaries, and report errors/uncertainty against those references. The current rank-entry ordering is the sampling stratum; it may include repeated attacks or multiple pipe layers, and is not proof that every MIDI pitch or each attack layer was covered evenly. The five-per-rank cap intentionally bounds compute but does not support population claims about intra-rank variance.

The earlier three-pipe observations in `34-friesach-sample-analysis.md` remain useful as individual examples only. This survey does not recompute its envelope/spectral tables, nor generalize those measurements. It inventories variation of file size, duration, loop metadata, pitch candidates and amplitude for the selected attack subset; it does not establish that level differences are artistic dynamic layers because gain, recording, rank, pitch and mixture composition are confounded. Release recordings and ODF release key-duration choices are catalogued, but this is not a controlled release-decay study.

## Release and loop behavior

Release choices are rank/key-level ODF data, not a single organ-wide release policy. The detailed row file preserves each pipe's release references and any associated `MaxKeyPressTime` fields so importer tests can use the actual per-entry thresholds and ordering. Do not infer thresholds for entries where the ODF omits them. Likewise, an ODF release reference count is not evidence of a distinct recording for each variant until paths are compared.

The loop census confirms that `smpl` metadata is widespread (2,277 WAVs), not an edge case. Keep the sample boundaries and play-count metadata available to the playback layer; zero play count conventionally denotes indefinite repetition, while finite counts need explicit semantics. Validate endpoint inclusivity and loop crossfade behavior on playback. This scan verifies stored region bounds and RIFF containment, not audible seam quality or whether loops sound natural at all rates.

## Coverage, audit and limitations

- **WAV coverage:** all 12,148 discovered `*.wav` files have libsndfile-readable headers; zero header/chunk-walk errors. The filesystem scan is limited to WAV suffixes and the installed data directory. Non-WAV resources are not included.
- **Format census:** overwhelmingly stereo PCM-24/48 kHz; four float control waveforms are deliberately retained rather than discarded as malformed. No sample content is modified.
- **ODF coverage:** rank sections and `PipeNNN` entries with WAV paths are extracted. This is targeted ODF parsing, not a full semantic validation of every GrandOrgue object, key map, attack layer, release rule, or referenced non-WAV asset. The report's rank count covers only sections named `Rank...`.
- **Pitch coverage:** 220 selected attack files, up to five per rank, with no processing errors. Release files, alternate attack layers beyond the chosen path, tremulant waveforms, and all remaining pipes are not pitch-tracked. Candidate estimator uncertainty is uncalibrated.
- **Not measured:** perceptual onset, noise floor, stereo image, room impulse response, wet/dry status, or RT60. In particular, release WAVs are prepared pipe-release samples, not isolated room impulse responses. No reverberation time is inferred from arbitrary musical samples.
- **Reproducibility:** results depend on the local installed organ/sample version and library versions. The script does not currently hash inputs or pin dependencies; preserve the compact output with its generation environment if exact archival reproducibility is required.

## Implications for Schwellwerk

1. Model attack and release references independently, including per-pipe variant selection criteria; do not reduce 9,625 rank release references to one global curve.
2. Treat loop regions as first-class imported metadata and test real `smpl` files for endpoint and indefinite-loop behavior.
3. Make pitch analysis family-aware and confidence-bearing. Harmonic-rich reeds, mixtures, low bass notes, and tremulated ranks need distinct validation and rejection rules rather than a single dominant-bin tracker.
4. Preserve source sample rate/channel/subtype metadata. Even a mostly uniform set contains a small but meaningful non-PCM control-waveform class.
5. Do not synthesize room behavior from these release samples. Use controlled impulse responses or documented captures for room/reverb evaluation.
