# Friesach sample set: empirical sample analysis

## Scope and method

Read-only inspection of `~/programs/GrandOrgue/Organs/Friesach.organ` and `Data - Friesach`. The installation directory reports 17 GB (`du -sh`, rounded; the parent installation is reported as 18 GB). The set contains 12,148 `.wav` files. A deliberately narrow representative sample was used: MIDI 60 (`060-c.wav`) from HW Principal 8, HW Rohrflote 8, and HW Trompete 8, plus matching release files R0–R3. Python analysis used NumPy/SciPy/soundfile; WAV chunk metadata was parsed directly. No full-set audio pass was made.

Reproduce with Python containing NumPy and soundfile:

```sh
python3 -m venv /tmp/schwellwerk-analysis/v
/tmp/schwellwerk-analysis/v/bin/pip install numpy soundfile
/tmp/schwellwerk-analysis/v/bin/python -I ~/dev/projects/schwellwerk/research/scripts/analyze.py
/tmp/schwellwerk-analysis/v/bin/python -I ~/dev/projects/schwellwerk/research/scripts/chunks.py
```

The scripts expect the installation at `~/programs/GrandOrgue/Organs`; they only read sample files. `analyze.py` additionally requires the `flac` executable and writes its temporary encoded test outside the sample set.

## Measurements

### Format and representative attacks

All three sampled attacks were WAV Microsoft PCM, 48,000 Hz, stereo, signed 24-bit. Values below are individual MIDI-60 files, not family averages. The attack rise metric is the difference between first 10 ms RMS windows reaching 10% and 90% of the maximum 10 ms RMS; it is a reproducible envelope proxy, not a perceptual onset judgment.

| Stop | Duration | Peak (normalized) | RMS | 10–90% rise | Dominant frequency | Deviation from nearest ET note | 50 ms RMS CV* | FLAC / WAV bytes |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| HW Principal 8 | 7.098 s | 0.1026 | 0.03988 | 430 ms | 262.5 Hz | +5.8 cents | 6.10% | 0.540 |
| HW Rohrflote 8 | 7.541 s | 0.1069 | 0.06685 | 930 ms | 262.5 Hz | +5.8 cents | 4.80% | 0.425 |
| HW Trompete 8 | 6.638 s | 0.2354 | 0.07632 | 170 ms | 263.5 Hz | +12.4 cents | 1.62% | 0.641 |

\*CV is the coefficient of variation of overlapping 50 ms RMS windows stepped by 10 ms over the analysis segment (0.5–2.5 s). It measures level variation, not perceptual shimmer. No vibrato/pitch-jitter estimate is claimed.

Each attack file has one `smpl` loop. Stored loop start/end indices (inclusive, as present in chunk) were: Principal 88,425–306,126 (217,702 frames; 4.54 s); Rohrflote 122,823–353,068 (230,246 frames; 4.80 s); Trompete 181,613–313,868 (132,256 frames; 2.76 s). Loop play counts were 1, 0, and 1 respectively (zero denotes indefinite looping in standard `smpl` semantics). WAV readers warned about unknown `smpl` and trailing data; direct RIFF chunk parsing was used to recover metadata.

| Stop / key | Release variants in ODF | Release WAV durations (R0, R1, R2, R3) |
|---|---:|---|
| Principal / MIDI 60 | 4 | 5.000, 5.142, 4.118, 5.278 s |
| Rohrflote / MIDI 60 | 4 | 5.406, 4.949, 4.793, 4.967 s |
| Trompete / MIDI 60 | 4 | 5.834, 5.334, 4.737, 5.110 s |

`chunks.py` confirms `Pipe025ReleaseCount=4` for each matching rank/key. In ODF entry order (001–004), the `MaxKeyPressTime` values in milliseconds are:

| Stop | 001 (unbounded) | 002 | 003 | 004 |
|---|---:|---:|---:|---:|
| Principal | −1 | 142 | 225 | 271 |
| Rohrflote | −1 | 134 | 149 | 298 |
| Trompete | −1 | 129 | 188 | 258 |

This gives a useful importer test. At 160 ms the smallest applicable finite maximum is **225 ms for Principal, 298 ms for Rohrflote and 188 ms for Trompete**. A single keyboard-wide split would lose the author's choices. Test right on either side of each boundary, and check that the unbounded first entry does not mask the others. These are release variants, not alternate attacks. Global system noises have separate samples.

### Spectra and tuning

FFT measured on the 0.5–2.5 s mono-averaged attack segment, Hann-windowed; harmonic values below are approximate bins relative to the fundamental, in dBc. Frequency resolution is limited by the two-second window. These are three individual samples, so they should not be treated as population characterization.

| Harmonic | Principal | Rohrflote | Trompete |
|---:|---:|---:|---:|
| 2 | -13.5 | -45.0 | -3.8 |
| 3 | -3.3 | -26.9 | -3.2 |
| 4 | -10.1 | -50.5 | -3.0 |
| 5 | -19.9 | -32.4 | -16.0 |
| 6 | -28.3 | -56.2 | -15.5 |
| 7 | -41.1 | -48.1 | -3.9 |
| 8 | -35.8 | -70.5 | -6.0 |

The filename/ODF maps these to MIDI 60, but estimated measured pitch sits about +5.8 cents for the two flues and +12.4 cents for Trompete in this interval. This is one spectral estimate per pipe; tuning across pipes requires broader measurement and robust harmonic tracking, especially for inharmonic/noisy components.

### Compression, noise and room characteristics

FLAC was run on these three complete attack WAVs; compressed sizes were respectively 54.0%, 42.5%, and 64.1% of WAV. This indicates lossless coding can reduce these examples by 36–58%, but extrapolating to all 17 GB is unsafe because sample entropy varies by stop, release, noise and loop. The scripts report ratios for their current three-file subset only.

Noise floor was not reported: the sampled attacks are looped musical recordings, and a valid floor requires a defined silent/pre-onset interval and calibrated channel/noise separation. Wet/dry status and RT60 are also unavailable from this sample: the four release files are short, prepared release recordings, not a documented room impulse response or isolated natural decay. Estimating RT60 from them would conflate pipe cessation, release articulation, loop/sample boundaries, and room response. No reliable wet/dry conclusion is made.

## Limitations and unavailable assets

Only three pipes at one pitch and their four releases were measured. Attack/transient timings are therefore representative examples, not per-stop-family statistics. No full ODF enumeration of attack multiplicity, all pitches, every loop, or all audio formats was performed. A direct silence-floor measurement, room RT60, wet/dry comparison, pitch jitter, and population tuning distribution remain unavailable from this subset. The installation is present and readable; none of the requested source assets were missing for the subset.

## Implications for Schwellwerk

- Preserve original stereo 24-bit/48 kHz source capability, but make lossless compression a benchmarked storage/cache option: FLAC materially reduced these files, with stop-dependent ratios.
- Treat loop metadata as first-class data: these samples carry important `smpl` loops and readers may silently skip the chunk. Validate loop boundaries and semantics at ingest, and support explicit indefinite-loop representation.
- Model attack and release as distinct events/segments; Friesach has four release variants per sampled pipe, with ODF key-duration thresholds. A single generic release is not equivalent.
- Use family- and pitch-specific envelopes and spectra rather than a universal transient or harmonic template: these three stops show substantially different rise times, harmonic balance, and measured tuning offsets.
- Do not infer room acoustics or noise floor from musical release recordings. For a future benchmark, obtain isolated room responses or controlled dry/wet captures and calibrated silence/noise recordings.
