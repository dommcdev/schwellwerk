# MusicSphere St. Jakobus Part 1: SOFA file inspection and impulse-response analysis

**Scope.** This is a file-level inspection and signal analysis of the open MusicSphere / ROAM-JIL Part 1 omnidirectional room-impulse-response artifact. It deliberately does not repeat the local Koenig archive work. The downloaded bitstream is retained with the analysis code under [`acoustics-work/`](acoustics-work/); nothing binary is placed in the `findings/` root.

## Summary

The Part 1 file is a valid HDF5-backed NetCDF-4/SOFA file, 71,015,319 bytes, with the Zenodo-listed MD5 `bfa34477ad59db9e763b9fe9d6e80c0e`. The file identifies SOFA 2.1, `SingleRoomSRIR` 1.1, `DataType=FIR`, a reverberant room, 48 kHz sampling and a `Data.IR` array of **12 × 9 × 96,000**: 12 measurement records, nine receivers and 2 s per response. Thus the payload contains 108 source/receiver responses and about 10.37 million samples.

Across all 108 responses, the median fraction of total sampled response energy in the first 10 ms after the absolute peak is 24.3% (10th–90th percentile 7.2–65.5%); in the first 50 ms it is 52.9% (31.3–88.6%). A simple Schroeder-integrated-energy 20 dB decay interval estimator gives a median of 0.657 s (0.541–0.682 s, pairwise 10th–90th percentiles). These are **descriptive estimates from this file and estimator**, not the dataset authors’ official room-acoustic ratings. Bandwise medians vary: about 0.60 s at 125–250 Hz; 0.69–0.73 s from 250 Hz to 2 kHz; 0.64 s at 2–4 kHz; and 0.44 s at 4–8 kHz. The upper-band 20 dB decay interval distributions have extreme outliers, so their medians are more interpretable than their upper percentiles.

There are significant interpretation limits: the responses are loudspeaker-excited room transfers, not dry pipe recordings; `Data.IR` declares no physical units; the SOFA `Data.Delay` values are all zero; the file’s embedded receiver coordinates contain NaN entries for receiver indices 2–5 (zero-based); and 2 seconds of stored response limits decay-tail analysis. The first 10/50 ms energy shares are peak-aligned **total-energy fractions**, not calibrated direct-to-reverberant ratios.

## 1. Artifact retrieval, identity and rights

The artifact was retrieved directly from the Zenodo file-content endpoint:

```text
https://zenodo.org/api/records/19496982/files/ROAM-JIL-Omnidirectional.sofa/content
```

Record-level metadata and manifest were saved as [`acoustics-work/zenodo-record.json`](acoustics-work/zenodo-record.json). The record manifest gives the filename, 71,015,319-byte size and MD5 `bfa34477ad59db9e763b9fe9d6e80c0e`; the downloaded file matches that checksum. The record DOI is [10.5281/zenodo.19496982](https://doi.org/10.5281/zenodo.19496982), Part 1 of parent dataset [10.5281/zenodo.20037927](https://doi.org/10.5281/zenodo.20037927).

**Rights discrepancy to resolve before reuse:** the current Zenodo record’s `metadata.license.id` is `cc-by-nc-sa-4.0`, and the SOFA global `License` attribute says “Creative Commons Attribution-NonCommercial-ShareAlike 4.0.” This conflicts with `research/deep-dives/dataset-verification.md` §1.1, which reports Part 1 as CC BY 4.0. Treat the current record and file-embedded notice as the evidence to preserve; do not assume commercial-use permission. The distinction is consequential. If a downstream use depends on CC BY rather than CC BY-NC-SA, obtain clarification from the depositors / record maintainers instead of resolving the conflict by inference.

The record description calls the file SOFA v2.1, `SingleRoomSRIR` 1.1 and AES69-2022; the file itself independently records `Conventions=SOFA`, `Version=2.1`, `SOFAConventions=SingleRoomSRIR`, `SOFAConventionsVersion=1.1`, `DataType=FIR`, `RoomType=reverberant`, and API `SOFA Toolbox for Matlab/Octave` 2.4. The SOFA convention is intended to carry the measurement data and associated source/receiver metadata together; for this particular artifact, see the file variables and dimensions below rather than extrapolating from a generic SOFA summary.

## 2. Dimensions and stored metadata

Inspected with Python `netCDF4.Dataset` and numpy. These are the actual NetCDF dimensions, not assumptions from the record page:

| Dimension | Length | Observed use |
|---|---:|---|
| `M` | 12 | Measurement / source-record axis |
| `R` | 9 | Receiver axis |
| `N` | 96,000 | Samples per impulse response |
| `C` | 3 | Coordinate components |
| `I` | 1 | Singleton orientation / listener axes |
| `E` | 1 | Emitter axis |
| `S` | 0 | Empty dimension in this file |

| Variable | Dimensions / shape | Meaning and relevant metadata |
|---|---|---|
| `Data.IR` | `(M,R,N)` = `(12,9,96000)` | Float64 FIR response samples; no `units` attribute is present |
| `Data.SamplingRate` | `(I,)` = `(1,)` | 48,000 Hz; units `hertz` |
| `Data.Delay` | `(M,R)` = `(12,9)` | All 108 values are 0 |
| `SourcePosition` | `(M,C)` = `(12,3)` | Cartesian, metres |
| `ReceiverPosition` | `(R,C,M)` = `(9,3,12)` | Spherical, units `degree, degree, metre` |
| `ListenerPosition` | `(M,C)` | Cartesian, metres; all entries are zero |
| `SourceView` | `(M,C)` | Orientation vectors; records 0–8 point +x, records 9–11 point −x |
| `SourceUp` | `(I,C)` | Singleton orientation vector |

At 48,000 samples/s, `N=96,000` is **2.000 s** of stored response per pair. All `Data.IR` values were finite. The maximum absolute sample over the file and per-pair amplitudes are in `acoustics-work/analysis.json`.

`SourcePosition` has four distinct Cartesian positions in the 12 records: three repeated records at approximately `(-11.5, -0.94, 6.73) m`, three at `(-11.5, -2.94, 6.73) m`, three at `(-11.5, -3.40, 6.73) m`, and three at `(8, 0, 1.90) m`. In other words, the twelve `M` records are not twelve unique source coordinates. The record’s Part 1 description says two directional Genelec monitors and a subwoofer were placed near facade-pipe mouths, and an Outline omnidirectional source plus subwoofer was placed near the altar. It also says 15-s exponential sine sweeps and 4-s decay were used in the **excitation procedure**. That 4-s sweep/decay description should not be confused with the present file’s observed 2-s per-response sample length.

The record describes nine Earthworks M30 omnidirectional receivers: six near pipes, one at the key desk, one gallery position, and one ground-floor nave position. However, in this SOFA file, the raw spherical `ReceiverPosition` entries are NaN for receiver slots 2–5 (zero-based; four of the six purported in-organ positions). The remaining coordinate rows repeat across all `M` records. Do not substitute invented coordinates for those missing values. The Zenodo record itself warns that in-organ microphone positions are approximate because direct bearing to the origin was not possible.

The source positions, receiver array and `M` repetitions are metadata of the delivered SOFA object; the variable names alone do not establish what each repeated `M` record represents experimentally (e.g. speaker identity, sweep band, or take). The record narrative supports the overall loudspeaker setup and sweep ranges, but the inspected file/description did not provide a machine-readable per-`M` source label or an explicit source-to-record key. This is a real metadata gap for automated comparison.

## 3. Analysis method and reproducibility

**Decay convention:** the reported 0.657 s is the time for a 20 dB drop along the fitted line. Conventional T20 extrapolates that slope to 60 dB (three times this interval, about 1.97 s). Neither figure establishes the decay of the whole church from these truncated responses.

The complete script is [`acoustics-work/analyze_sofa.py`](acoustics-work/analyze_sofa.py); computed pair-level values and a schema/metadata dump are in [`acoustics-work/analysis.json`](acoustics-work/analysis.json). The script:

1. Verifies the downloaded file’s MD5 against the Zenodo manifest before analysis.
2. Reads `Data.IR`, `Data.SamplingRate`, `Data.Delay`, `SourcePosition`, and `ReceiverPosition`.
3. For each of 108 source/receiver responses, finds the absolute-amplitude peak, starts the analysis window at that peak, computes the percentage of total squared-sample energy within 10 ms and 50 ms, and computes a backward-integrated (Schroeder) energy decay curve.
4. Estimates 20 dB decay interval as `−20 / slope` for a linear regression of energy level in dB over the −5 to −25 dB interval. The same processing is applied to 4th-order Butterworth forward/backward bandpass outputs for six octave-like bands: 125–250, 250–500, 500–1,000, 1,000–2,000, 2,000–4,000 and 4,000–8,000 Hz.
5. Reports medians and 10th/90th percentiles across pairs, preserving each individual estimate in JSON.

Re-run with Python 3 plus `numpy`, `scipy`, and `netCDF4`:

```sh
# From research/deep-dives
curl -fL https://zenodo.org/records/19496982/files/ROAM-JIL-Omnidirectional.sofa -o acoustics-work/ROAM-JIL-Omnidirectional.sofa
python -m venv acoustics-work/.venv
acoustics-work/.venv/bin/pip install numpy scipy netCDF4
acoustics-work/.venv/bin/python acoustics-work/analyze_sofa.py
```

The checked-in working directory has a local venv already; it is not required to understand the script or JSON output. Total downloaded/derived payload is well below the 1 GB limit.

### Results: full-band simple metrics

| Metric over 108 pairs | Median | 10th–90th percentile |
|---|---:|---:|
| Energy in first 10 ms after response peak | 24.27% | 7.18–65.50% |
| Energy in first 50 ms after response peak | 52.87% | 31.28–88.60% |
| 20 dB decay interval estimator from −5 to −25 dB | 0.657 s | 0.541–0.682 s |

### Results: band-limited 20 dB decay interval estimator

| Band | Valid fits / 108 | Median 20 dB decay interval | 10th–90th percentile |
|---|---:|---:|---:|
| 125–250 Hz | 108 | 0.596 s | 0.513–0.648 s |
| 250–500 Hz | 108 | 0.685 s | 0.614–0.732 s |
| 500–1,000 Hz | 108 | 0.725 s | 0.702–1.273 s |
| 1,000–2,000 Hz | 108 | 0.729 s | 0.634–0.953 s |
| 2,000–4,000 Hz | 107 | 0.644 s | 0.366–18.399 s |
| 4,000–8,000 Hz | 106 | 0.436 s | 0.412–52.041 s |

Extremely long upper-percentile estimates are fitting pathologies / weak-tail estimates, not credible claims that the church has tens-of-seconds reverberation. With finite 2-s records, filtered responses that reach a noise floor, decay irregularly, or have insufficient −5-to−25-dB dynamic range can yield nearly flat regression slopes and arbitrarily inflated extrapolations. Interpret those bands by median and inspect individual curves before using fitted decay values. The script does not estimate uncertainty against background noise because no separate noise-only samples or calibrated noise floor are identified in the inspected artifact.

## 4. Acoustic interpretation and limits

The early-energy statistics show substantial variation between the 108 combinations: the 10-ms 10th-to-90th-percentile spread runs from about 7% to 66%. This is consistent with a dataset combining multiple source positions / source types and receiver locations, but it cannot be assigned to distance alone without resolving the source-record labels and receiver geometry. Likewise, the 50-ms energy share’s wide spread (31–89%) means a single early/late split would conceal meaningful pair-to-pair variability.

These metrics should be understood as **finite-window, peak-aligned response descriptors**:

- The peak is selected from the sampled response, not a separately detected direct-sound arrival. Peak alignment is convenient and reproducible but does not define a physical direct-arrival time.
- `Data.Delay` is identically zero, so no per-pair delay correction is encoded there. The measured absolute-peak sample times are retained per pair in `analysis.json`.
- Energy percentages divide energy in a short window by energy over the full 2-s stored response. They are not a direct/reverberant ratio because the response has no validated direct-field segmentation, and they are not calibrated SPL measures.
- 20 dB decay interval uses an algorithmic EDC fit, not a standards-compliant room survey procedure. It is not the authors’ stated `T20`, `T30`, or `RT60` unless a separate source explicitly says so.
- Forward/backward filtering has endpoint effects; late-tail estimates are particularly fragile in short truncated data. Reported bands are signal-processing summaries, not a substitute for inspection of individual decay curves and noise-floor handling.

The Part 1 dataset is useful for room-response and spatialization experiments: it gives a real church’s multi-source/multi-receiver impulse responses, source and receiver position metadata, and linked organ recordings elsewhere in MusicSphere. It is not an isolated pipe radiation measurement. Loudspeaker directivity is only an approximation to facade-pipe radiation, and the dataset page’s source calibration is explicit for Genelec 8341A (90 dB SPL at 1 m / 1 kHz) but describes the Outline and Genelec 7360A levels only as assumed similar. That is insufficient for treating every `Data.IR` value as equally SPL-calibrated. It is also not evidence that a particular pipe’s spectrum/attack/release has been captured by an impulse response.

## 5. Comparison with `dataset-verification.md`

The file check substantially verifies the concrete Part 1 facts stated in `research/deep-dives/dataset-verification.md` §1.1 and §1.1 “Record inspection / reproducibility” (lines 23, 28–30): exact filename and 71,015,319-byte payload; listed MD5; SOFA 2.1 / `SingleRoomSRIR` 1.1 / AES69-2022; nine M30 microphones; 15-s sweeps and nominal 4-s sweep decay; close-to-organ and audience/console/gallery receiver use; and approximate in-organ microphone positions.

This inspection adds measured file evidence that was previously only proposed as a Tier 1 smoke test in §5 “Tier 1 — quick smoke tests,” item 2 (line 121): actual NetCDF dimensions and variable shapes, 48 kHz / 2-s stored responses, finite sample count, source-coordinate repetition, zero delay values, missing receiver coordinates, basic early-energy distributions, and reproducible per-band decay estimates. It also confirms why the line 30 caveat matters: this is a room response driven by loudspeaker surrogates, not a clean independent measurement of pipe source radiation.

**Important correction:** §1.1 line 23 says Part 1 license CC BY 4.0. Current Zenodo API metadata and the SOFA global `License` attribute instead report **CC BY-NC-SA 4.0**. The note should be updated or the depositor asked to clarify; until then downstream work should preserve the stricter, file-embedded/current-record terms.

## 6. Primary sources

1. Georg Stolz, Lukas Treybig and Stephan Werner, *MusicSphere: Room and Organ Acoustic Measurements of St. Jakobus Church Ilmenau — Part 1: Omnidirectional Room Impulse Responses*, Zenodo record 19496982, DOI [10.5281/zenodo.19496982](https://doi.org/10.5281/zenodo.19496982). Primary source for the file manifest/checksum, rights field, stated SOFA version/convention, equipment, source setup, sweep frequencies and duration, receiver placement, calibration statement, and the approximate-location warning. Relevant locations: record **Files** manifest and **Description** paragraphs (mic configuration; source placement; sweep excitation / level).
2. *MusicSphere: Room and Organ Acoustic Measurements of St. Jakobus Church Ilmenau*, parent Zenodo record 20037927, DOI [10.5281/zenodo.20037927](https://doi.org/10.5281/zenodo.20037927). Primary source for four linked parts and Part 2’s array-position overview. Relevant location: record **Description**, dataset-parts list and room-measurement overview. API snapshot is not separately duplicated in this report; Part 1 API JSON is retained in the work folder.
3. SOFA file `ROAM-JIL-Omnidirectional.sofa` from the Part 1 record. Primary evidence for file-specific attributes and variables quoted here: global attributes `Conventions`, `Version`, `SOFAConventions`, `SOFAConventionsVersion`, `DataType`, `RoomType`, `License`; variables `Data.IR`, `Data.SamplingRate`, `Data.Delay`, `SourcePosition`, `ReceiverPosition`, `ListenerPosition`, and `SourceView`; dimensions `M`, `R`, `N`, `C`, `I`, `E`, and `S`. Exact shapes and values were read by the included script.
4. *Dataset verification: organ pipes, wind, microphones and rooms*, `research/deep-dives/dataset-verification.md`, §1.1 (MusicSphere Part 1 record and verification), §1.1 record inspection, §5 Tier 1 item 2, and §6 outstanding verification checklist. This is the specific comparison source, not a primary dataset citation.

## 7. Remaining gaps / recommended follow-up

- Ask the depositors to reconcile CC BY vs CC BY-NC-SA and to confirm whether the embedded license is authoritative for this release.
- Obtain or locate a mapping of the 12 SOFA measurement records (`M`) to physical loudspeaker, sweep band, and repeat. The current textual description lists four speakers but the machine-readable positions resolve to four coordinate groups, each repeated three times.
- Clarify missing receiver coordinates for four in-organ microphone slots and whether external receiver geometry is available in the measurement overview figure or another companion file.
- Establish the response-generation details for delivered samples: sweep deconvolution, any timing edits/windowing, and why a reported 4-s decay in excitation procedure yields 2-s SOFA responses.
- Do not call the reported median 20 dB decay interval a room-wide characteristic. For defensible room-acoustic parameters, preserve room/source/receiver stratification, inspect individual EDCs and noise floors, establish usable decay ranges, and apply the intended standard estimator with justified truncation and regression rules.
- For calibrated convolution/rendering, verify source sensitivity and level per loudspeaker/configuration. The explicit 90 dB SPL calibration applies to Genelec 8341A at 1 kHz / 1 m; the record describes other source levels as approximately similar, not identically calibrated.
