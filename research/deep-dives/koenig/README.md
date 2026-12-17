# Empirical verification of the Koenig organ-wind dataset

## Result

The Zenodo identifier cited in the earlier dataset survey (`20445755`) is the
**concept record**, not the version inspected here. Its API resolves to version
record **20445756**, DOI
[10.5281/zenodo.20445756](https://doi.org/10.5281/zenodo.20445756). This
version contains `README.md` (4,250 bytes) and `Archive.zip` (14,914,825,360
bytes; MD5 `c78b146aba6afd8a195332b5ee4b5c2e`). The version's README was fetched
and checked against its API checksum. No archive or raw acquisition was
downloaded.

The actual README reports 22 MAT acquisitions, one per pipe, each with
`PR_data` of shape `6 × 15,360,000`; its stated duration is 300 s. The implied
sample rate is therefore **51,200 samples/s/channel** (`15,360,000 / 300`).
This is arithmetic from the documented dimensions and duration, not an
independent inspection of `PR_params.SR` or `tvec`. The README says the six
channels are pressure in Pa (bellows, pallet box, groove, foot, and radiated
pressure 20 mm before the labium) and key velocity in m/s. It describes
`PR_params.sens` as conditioner output sensitivity after probe calibration,
but does not provide numeric sensitivities or uncertainty budgets in the
README itself.

## Extracted numerical results

Targeted HTTP byte ranges worked on both
`https://zenodo.org/records/20445756/files/Archive.zip` and
`https://zenodo.org/api/records/20445756/files/Archive.zip/content`. The script
uses the API endpoint, checks HTTP 206 and exact `Content-Range` on every
request, reads the ZIP64 end records and central directory, then requests only
the compressed byte ranges for the two `MetricsExtracted` members. It checks
uncompressed size and CRC-32 before passing the MAT files to SciPy. No raw
acquisition or large archive segment was fetched. The two small payloads were
2,839 bytes (`data_proc.mat`, CRC `dfba74a0`) and 6,991 bytes
(`MaxNegKeyVelocities.mat`, CRC `04a42dcc`).

The initial 512-byte tail probe returned `206` with
`Content-Range: bytes 14914824848-14914825359/14914825360` on each URL. The
central-directory range was `bytes 14914821752-14914825261/14914825360`
(3,510 bytes); the ZIP64 end record points to offset 14,914,825,262. Member
data requests were checked for `206`, exact range, and total size. The
record-file URL redirected to the same Zenodo object and honored the range;
the API content route is used in the reproducible script.

SciPy confirms that the metrics struct has 22 values per field. All values in
the listed fields are finite. The key-velocity array is 50 × 22, with 190 NaNs
and 910 finite trial values. Its finite values are negative (−0.5185 to
−0.3547 m/s); the negative sign is consistent with downward velocity as
described in the dataset README.

The following are descriptive summaries **across the 22 pipe/acquisition
entries**, not pooled samples or population estimates. Means and ranges are
calculated from `data_proc.mat`; Pa and seconds are as specified by the
dataset README. Pressure SDs below are the dataset's per-entry steady-state
SD summaries, not uncertainty of calibration.

| Metric | Across-entry mean | Across-entry range |
|---|---:|---:|
| Pallet-box pressure (`Ppall_mean`) | 820.68 Pa | 794.24–840.97 Pa |
| Groove pressure (`Pgrv_mean`) | 762.86 Pa | 690.65–788.52 Pa |
| Foot pressure (`Pf_mean`) | 310.16 Pa | 213.81–573.40 Pa |
| Pallet-box steady SD (`Ppall_std`) | 2.94 Pa | 2.22–4.09 Pa |
| Groove steady SD (`Pgrv_std`) | 2.90 Pa | 2.20–4.04 Pa |
| Foot steady SD (`Pf_std`) | 1.38 Pa | 0.84–3.04 Pa |
| Groove rise time (`PRTgrv_mean`) | 4.293 ms | 2.628–7.089 ms |
| Foot rise time (`PRTf_mean`) | 3.530 ms | 1.484–6.872 ms |
| Foot rise time (`PRTft`) | 3.528 ms | 1.484–6.836 ms |
| Groove rise-time SD (`PRTgrv_std`) | 0.122 ms | 0.023–0.527 ms |
| Foot rise-time SD (`PRTf_std`) | 0.079 ms | 0.011–0.388 ms |
| Groove `t10` (`t10grv`) | 4.683 ms | 3.867–6.270 ms |
| Foot `t10` (`t10ft`) | 6.237 ms | 5.146–8.643 ms |
| Radiated-pressure `t10` (`t10rad`) | 16.420 ms | 7.070–47.656 ms |
| Radiated-pressure rise time (`PRTrad`) | 60.103 ms | 13.691–170.410 ms |
| Radiated pressure envelope maximum (`Prad`) | 17.237 Pa | 6.382–29.434 Pa |
| Yin-derived radiated fundamental (`F1`) | 532.89 Hz | 146.72–1552.71 Hz |

Important discrepancy: the README enumerates `PRTf` as the foot rise-time
field, but the MAT struct contains `PRTf_mean`/`PRTf_std` **and** a separate
`PRTft` field. The latter's 22 values closely match the foot timing means, but
the name is not the same. Both are reported above; scripts do not silently
substitute one for the other. Confirm this naming/definition against the paper
or authors before treating either as the definitive foot rise-time variable.

In the extracted summary values, groove pressure exceeds foot pressure for all
22 entries. The paired difference `Pgrv_mean − Pf_mean` averages 452.70 Pa
(range 193.24–531.34 Pa). Paired `t10ft − t10grv` averages 1.554 ms
(1.055–2.373 ms), while `t10rad − t10ft` averages 10.182 ms
(0.879–41.680 ms). These are paired entry-level differences, not independent
trial-level latency distributions. The mean `PRTf_mean − PRTgrv_mean` is
−0.763 ms (range −5.225 to +3.037 ms): the summary does **not** support the
simple claim that foot pressure rise time is uniformly slower than groove
pressure rise time. `PRTrad` is much longer on average than the pressure
channel rise-time summaries, but the precise threshold definitions and
measurement/processing conventions were not available in the small README.

The mean maximal downward key velocity per acquisition (averaging available
trials in each of the 22 columns) ranges from −0.515 to −0.366 m/s; across
columns its mean is −0.461 m/s. These are trial-averaged maxima, not individual
key-stroke velocities paired to pressure timing metrics.

Exploratory Pearson correlations across the 22 matching columns (one pipe
acquisition per column) quantify this limitation. Mean key velocity versus
`t10rad` is `r = −0.066` (Fisher 95% interval −0.474 to 0.366), and versus
`PRTrad` is `r = 0.075` (−0.358 to 0.482). These broad intervals do not show a
clear linear association at this sample size; they are not trial-level
uncertainty intervals and do not demonstrate absence of a physical
relationship. Groove steady pressure versus groove `t10` is `r = −0.288`
(−0.633 to 0.152). Foot pressure versus `PRTrad` is `r = −0.433`
(−0.723 to −0.014), an exploratory association only: nominal Pearson
`p = 0.044` before multiple comparisons and potentially confounded by pipe,
pitch, or acoustic properties. No causal interpretation is warranted.

Paired entry differences have mean ± 95% t interval across the 22 entries:
groove-minus-foot steady pressure 452.70 Pa [418.74, 486.66];
`t10ft − t10grv` 1.554 ms [1.437, 1.671];
`t10rad − t10ft` 10.182 ms [5.776, 14.589]; and
`PRTf_mean − PRTgrv_mean` −0.763 ms [−1.009, −0.517]. These intervals
describe the mean of this selected set under a t-model, not calibration
uncertainty or a confidence statement about all organ pipes.

Although the dataset README states physical pressure units and applied
conditioner sensitivities, numeric sensitivity/calibration certificates and
uncertainty budgets are not contained in the extracted metrics MAT file. The
values are appropriately described as the dataset's calibrated Pa values,
but no independent traceability or absolute SPL uncertainty can be verified
from these files. The metrics alone do not establish the definition of the
rise-time thresholds, the `t0` estimator, or synchronization uncertainty.

## Provenance and evidence

The record's own README is the evidence for the following descriptions:

* `AcquisitionsRaw`: 22 files, one per pipe, with 300-second acquisitions.
* `PR_data`: six channels and the shape/units/channel identities summarized
  above; `tvec` is in seconds.
* `PR_metadata`: temperature, relative humidity, probe serial numbers, device
  details, and source filename.
* `PR_params`: duration, sample rate, channel count, applied conditioner
  sensitivities, and mouth cut-up.
* `MetricsExtracted/data_proc.mat`: steady-state means/SDs for pallet-box,
  groove and foot pressures; pressure-rise-time metrics; radiated-pressure
  envelope maximum; Yin-derived F1; and `t10` groove/foot/radiated timings.
* `MetricsExtracted/MaxNegKeyVelocities.mat`: 50 × 22 maximal downward key
  velocity matrix, with missing entries represented by NaN.
* Geometry MAT files document dimensions and volumes in SI units.

API metadata (saved transiently at `/tmp/opencode/koenig/record.json`) reports
the version DOI and exact file sizes/checksum above. The small README was
downloaded from the versioned Zenodo API content endpoint. Its MD5 was
`71925306077a3942735473346615d1be`, matching the API.

The README attributes the pipes to a Principal bought in Stoke-on-Trent and
quotes the seller's report that they were made by Wadsworth for Stanley Street
Methodist Church. This is reported provenance, not independently authenticated
history.

## Retrieval and reproducibility

Run (Python 3; install `scipy` in the environment):

```sh
python3 fetch_metadata.py --output /tmp/opencode/koenig
python3 fetch_extract_analyze.py --output /tmp/opencode/koenig
```

`fetch_metadata.py` downloads only versioned metadata and README. The second
script downloads the two tiny metrics members by checked ranges, verifies ZIP
CRC/size, reads them with SciPy, and emits summaries and paired differences.
The report's correlation and t-interval calculations are reproducible from
these extracted arrays. No raw acquisition is downloaded; fetched MAT
payloads are kept outside this research directory.

Paper context: G. Villegas Curulla et al., “From bellows to pipe foot:
experimental and lumped-parameter analysis of steady-state and transient
pressure in a flue pipe organ wind system,” *Acta Acustica*,
doi:[10.1051/aacus/2026089](https://doi.org/10.1051/aacus/2026089).
The dataset record is the primary source for its files and field descriptions;
the article should be consulted for definitions, experimental setup and model
interpretation before deriving mechanisms.

## Further verification needed

1. Retrieve and inspect the small geometry MAT files by checked ranges; validate
   their CRCs and connect geometry to the corresponding acquisition ordering.
2. Inspect raw MAT metadata only if needed, including numeric `SR`, `tvec`,
   pressure units, applied `sens`, sample count, and time origin/synchronization.
   Compare `SR × Tacq` to sample count.
3. Define the README metrics operationally from the article/code (especially
   rise-time thresholds and key-stroke `t0`); do not infer definitions from
   field names.
4. For each pipe/acquisition, quantify pressure levels and dispersion and
   paired timing offsets (groove-to-foot, foot-to-radiated, key-to-pressure,
   key-to-radiated). Use acquisition/pipe as the replication unit; report
   within-acquisition SD separately from between-pipe uncertainty. Treat the
   50×22 velocity matrix's missing values explicitly and avoid assuming rows
   align with pressure metrics without verifying their ordering.
5. Propagate calibration and synchronization uncertainty where documented.
   If no uncertainty is supplied, report that limitation rather than calling
   sample variability total measurement uncertainty.

## Limitations

The archive API reports the 15 GB file's MD5, but it was intentionally not
downloaded in full and that whole-file checksum was therefore not verified.
The metrics member CRCs were verified against the ZIP central directory.
The archive directory revealed the listed small metric members and many
large raw acquisitions; no raw acquisition was read. The inference of
51.2 kHz still depends on documented sample count and duration and should be
cross-checked against a raw MAT file. The record's current license/rights text
was not established during these HTTP requests. Calibration uncertainty,
time synchronization, rise-time definitions, and the field-name discrepancy
remain open verification points.
