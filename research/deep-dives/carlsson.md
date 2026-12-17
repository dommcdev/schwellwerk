# Carlsson/GOArt and Scandinavian organ-wind evidence

**Research report — primary-source audit and quantitative extraction**  
**Scope:** Carlsson’s Chalmers thesis and GOArt work, Scandinavian-related sources, and the DAGA 1999 wind-pressure paper/traces. This report supplements `research/deep-dives/wind-evidence.md`; it does not repeat the local Koenig archive investigation. Primary PDFs retrieved for this report are kept under `findings/carlsson-work/` (well below the 1 GB limit). They are working copies; cite the public source URLs below.

## Findings at a glance

1. The DAGA 1999 paper is now available as a directly retrieved, two-page primary PDF. It **does** state the “about 28%” and “more than 50%” observations. Crucially, those are reported as maximum pressure fluctuation relative to stationary pressure in an example / faulty wind systems, not as a population mean, percentile, standardized statistic, or universal organ range. The paper gives no sample count for those figures and does not define the precise calculation of “maximum.”
2. Its pressure trace (Fig. 1, printed p. 396) is quantitative enough to read axes and approximate levels: pressure in Pa, time in seconds, with an apparent resting level near 545 Pa and attack/release excursions to roughly 440–450 Pa at their negative extrema and roughly 630–670 Pa at positive extrema. These are **visual approximations from the printed plot**, not tabulated source values. They indicate an oscillatory transient after key depression and release, with substantial decay within roughly 1–2 s. The graph lacks event markers precise enough to infer the valve opening waveform or a reproducible system time constant.
3. The paper quantifies the sound consequence using a single Kornett pipe: intonated at 600 Pa (60 mm water column), its measured spectrum is compared at 250 and 850 Pa; fundamental frequency changes by about 6.2% between 200 and 850 Pa; between 550 and 750 Pa, it changes by about 1%, while the second harmonic becomes stronger than the fundamental above 650 Pa. This is strong evidence of pressure-dependent pitch and timbre, but it is a stationary pressure sweep on that pipe—not a direct calibration of transient sound response or a universal cents/Pa law.
4. The primary Chalmers record for Tobias Carlsson’s 2002 doctoral thesis confirms significant qualitative findings and the full citation, but no public thesis PDF was exposed by that record. This retrieval therefore cannot provide thesis page/figure citations or independently verify its reported test-rig dimensions, trace ordinates, sensor specifications, or errors. The record’s abstract is still substantive: it describes a full-scale laboratory rig, measured and simulated dynamics, Örgryte section-valve layouts, strong trunk-length influence on pallet-box pressure, key-touch sensitivity of tone-channel pressure, and successful speed-controlled blower arrangement.
5. A directly retrieved DAGA 2000 paper adds a separate organ-scale case: measurements at eight organs across five countries; a cone-chest/register-channel instability around 11 Hz; approximately 10% pressure modulation around 10 Hz in a pipe foot; and approximately ±0.9% (about ±15 cents) frequency modulation together with about 20% amplitude modulation in the analyzed example. This is not the DAGA 1999 case and should not be merged into a single “typical” percentage.
6. Evidence gaps remain important: no Carlsson thesis PDF, raw time series, Carlsson acquisition metadata, or DAGA source data are public in the material retrieved here. The papers support useful bounds and validation phenomena, but not unique network parameters.

## Retrieval, source identity, and provenance

### Carlsson thesis record

The Chalmers record is [Tobias Carlsson, *On Dynamic Behaviour of Wind Systems for Pipe Organs*, doctoral thesis, 2002](https://research.chalmers.se/en/publication/579). Direct HTTP retrieval of the English record succeeded (200); its visible page provides title, author, year, abstract, ISBN **91-7291-127-1**, and the series *Doktorsavhandlingar vid Chalmers tekniska högskola. Ny serie: 1809*. It contains no full-text/download link in the returned page. A guessed Chalmers file endpoint failed with an application “DataObject not found” response, so it is not evidence of a thesis download.

The Chalmers abstract says the wind system sets pipe operating conditions; changing flows create propagating waves that interact and reflect at boundaries. It reports that the research is closely related to the reconstructed baroque organ at Örgryte Nya Kyrka; combines measurements and numerical simulations; and used a full-scale laboratory test rig for component and system behavior. It specifically says:

- wind-trunk length has a “very strong influence” on pallet-box pressure;
- tone-channel transient pressure, unlike pallet-box pressure, can readily be affected by sensitive fingering at key attack/release;
- simulations and test-rig measurements confirm this distinction and illustrate design-parameter effects;
- section valves permitted multiple Örgryte layouts; a speed-controlled blower arrangement performed very well;
- the simulations were judged “most informative and principally correct.”

These are **record-abstract statements**, not independently inspected thesis results. The abstract supplies no numerical effect sizes, figures, or validation residuals. Citation: Chalmers record, abstract, unpaginated web page.

### Direct DAGA downloads

- Angster, J., Pitsch, S., Zagyva, N. & Miklós, A. (1999), “Einfluß von Winddruckänderungen auf den Klang von Orgelpfeifen,” *Fortschritte der Akustik—DAGA 1999*, printed pp. 396–397. [Primary PDF](https://pub.dega-akustik.de/DAGA_1999-2008/data/articles/000732.pdf). Direct HTTP returned 200; the retrieved PDF is 64,521 bytes and two pages. Working copy: `findings/carlsson-work/000732.pdf`.
- Angster, J., Pitsch, S. & Miklós, A. (2000), “Untersuchung der Ursachen von instabilen Pfeifentönen bei Orgeln,” *Fortschritte der Akustik—DAGA 2000*, printed pp. 234–235 (pagination stated in the 1999 paper’s reference; PDF pages carry the relevant content). [Primary PDF](https://pub.dega-akustik.de/DAGA_1999-2008/data/articles/000074.pdf). Direct HTTP returned 200; working copy: `findings/carlsson-work/000074.pdf`.

The PDF pages were text-extracted and the DAGA 1999 first page inspected as a rendered image to check the plot axes and visible curve. The 1999 source is text-searchable; the 2000 source has malformed color-profile warnings during conversion, but its text and plots are legible. No additional downloadable raw data or supplement was linked from either paper.

## DAGA 1999: pressure trace, numerical claims, and sound response

### In-situ pressure transient

The authors frame the project as a systematic EC-supported investigation and say important data for their design software came from both laboratory and in-situ measurements. For this particular trace they illustrate pressure fluctuations associated with key depression and release (Fig. 1, printed p. 396). Axis labels are **Winddruck [Pa]** and **Zeit [s]**. The plotted baseline is around 540–550 Pa. A strong oscillatory transient follows each event; the visible extrema are roughly 440 Pa and 630 Pa following depression, and roughly 450 Pa and 670 Pa following release. Both oscillations decay toward baseline over the next second or two.

The caption describes “typical pressure fluctuations when depressing and releasing the keys of an organ.” The body says maximum pressure fluctuation relative to stationary pressure is about **28%** in this example, and that fluctuations of **more than 50%** were measured in faulty wind systems (p. 396). Do not state “28% typical” without qualification: “typical” is the figure caption’s characterization of one illustrative trace; the text gives an approximate maximum for the shown example. “More than 50%” is an asserted finding for faulty systems without an identified sample count, organ list, pressure reference, or accompanying trace distribution.

**Graph-derived estimate, not author-tabulated data:** from the plotted baseline and extrema the figure appears consistent with roughly 100 Pa peak excursions on a ~545 Pa base (about 18% one-sided) or a peak-to-peak range near 190 Pa (about 35% of base). This does not equal the paper’s ~28% maximum because the authors’ “Druckschwankung” convention may use a different reference/definition, and the low-resolution plot does not warrant exact digitization. Preserve the reported 28% as the authors’ value; do not recalculate it from the scan as if the metric were unambiguous.

The introduction proposes a practical listening screen: hold a high note, then add a short low-register three-part chord; audible pitch/loudness modulation indicates a wind system prone to pressure oscillation (p. 396). It attributes oscillations generally to mechanical regulation, e.g. a bellows with roller valve. It also distinguishes under-supply (a pipe fails to develop full sound) from pressure modulation that produces pitch and loudness fluctuations. This is a useful diagnostic protocol, but the article gives no repeat count, level matching, or blinded listening evaluation.

### Static pressure sweep on a Kornett pipe

The sound experiment varies steady wind pressure and examines a Kornett pipe’s spectrum and fundamental frequency:

| Evidence | Reported value | Interpretation / limitation |
|---|---:|---|
| Pipe’s stated intonation pressure | 600 Pa = 60 mm water column | The paper explicitly equates these approximately (printed p. 396). |
| Spectral examples in Fig. 2 | 250 Pa and 850 Pa | Figure spectra compare the same Kornett pipe at two steady pressure settings; these are not transient snapshots. |
| Fundamental shift over 200–850 Pa | about 6.2% | Reported on printed p. 397 as readily audible. No note/pitch, uncertainty, repetitions, or frequency table is given. |
| Fundamental shift over 550–750 Pa | about 1% | Reported on p. 397; local slope is much smaller than the full-range shift. |
| Relative harmonic balance | Above 650 Pa, second harmonic exceeds fundamental | The paper says the second partial becomes more prominent as pressure rises; at low pressure the fundamental is strongest. |

The paper’s Fig. 3 plots fundamental frequency versus wind pressure, with axes Winddruck [Pa] and Grundfrequenz [Hz] (printed p. 397). Fig. 4 plots sound-pressure level of the first seven partials against wind pressure (p. 397). The latter supports a dual effect: increased pressure raises partial amplitudes and changes their relative balance, producing timbral change, not merely a uniform gain increase. The authors explicitly note that these spectral changes can affect subjective sound impression (pp. 396–397).

The 1% shift over 550–750 Pa corresponds to about **17.2 cents** if interpreted as a frequency ratio \(1200\log_2(1.01)\). This is a derived conversion, not a value stated by the paper; the stated 6.2% over 200–850 Pa corresponds to about **104 cents**. Given the article’s rounded percentages, these cent conversions are approximate. The pressure intervals span substantial operating changes, so they cannot be interpreted as small-signal pitch sensitivity at a single working point.

### What DAGA 1999 does not publish

The two-page paper does not provide the organ identity for Fig. 1, sensor type/calibration/bandwidth, sample rate, filtering, repeat count, exact note/key-action profile, the faulty-system case records, or a formal definition of the fluctuation percentage. It gives no pressure-response table, per-pipe uncertainty, confidence interval, or audio recording. Figure 1’s time axis permits only broad visual timing; it does not identify reservoir compliance, trunk inertance, regulator delay, or a unique modal damping ratio. The 28% and >50% observations therefore establish that sizable pressure variations were measured, but do not alone determine a transfer function or a universal “acceptable” threshold.

## DAGA 2000: distinct instability mechanism and measured coupling

The 2000 paper reports in-situ measurements on **eight organs of different construction styles in five countries** (opening, printed p. 234). Examined quantities included maximum wind consumption, reservoir-pressure stability, low-frequency acoustic resonances, pressure modulation due to sudden drops through wind conduits/fittings/valves, and pressure influence on pipe sound (p. 234). This is useful Scandinavian/European field context, but the article’s examples must not be read as a statistical survey of all eight organs.

In its cone-chest/register-channel example (Fig. 1–2, printed pp. 234–235), the authors report a clear pressure oscillation at approximately **11 Hz** in the register channel, after the cone valve, and in the pipe foot; a pipe-foot pressure modulation of approximately **10% at around 10 Hz** is reported in the text. When the pipe’s own register was disabled and the cone valve was opened, the 11 Hz oscillation remained without wind reaching the pipe. They therefore attribute this “Zitterton” instability to acoustic resonance of the register channel excited by sudden cone-valve opening, not to sound generated by the pipe itself (p. 234).

For a separate pipe-sound example, pressure oscillation is followed by acoustic-signal change after a small delay; the authors explain the delay as resonator amplitude response, larger for higher-Q resonators (pp. 234–235). Three 6 ms windows of the audio were taken at stationary, pressure-minimum, and pressure-maximum phases. The frequency difference is reported as approximately **±0.9% or ±15 cents**, while amplitude modulation is approximately **20%** (p. 235). They conclude that although direct frequency modulation is present, amplitude change contributes more strongly to the perceived “pitch wobble” than the frequency shift alone. These figures belong to this particular example and should not be conflated with DAGA 1999’s 28% pressure fluctuation or Kornett pressure-sweep results.

**Model implication:** a wind network should permit component/channel resonances and valve-opening excitation, not encode all modulation as a single slow reservoir “sag.” Conversely, the 11 Hz value does not establish a universal register-channel mode: dimensions, boundary conditions, channel loading and sensor positions are not tabulated sufficiently to transfer it as a fixed target.

## Scandinavian / GOArt evidence and the 13.5 m trunk datum

Carlsson’s thesis is the central Scandinavian primary source found by the existing project notes and DAGA 1999’s own bibliography. Its abstract confirms that the work combines a full-scale test rig, simulation, and the Örgryte instrument; the abstract’s distinction between pallet-box and tone-channel pressure is especially important. It implies separate pressure states may respond differently to trunk geometry and touch dynamics, and that a model validated only at a bellows or chest tap could miss local channel behavior. However, without the thesis itself, no page-numbered numerical claim can responsibly be attributed to Carlsson here.

The existing `research/deep-dives/wind-evidence.md` records a secondary-source report attributed through Liljencrants of a test involving a **13.5 m** trunk of **15 cm square** cross-section, **8.6 L/s** flow, about **20%** initial pressure loss and a **4 Hz** oscillation. The DAGA 1999 paper references Carlsson’s 2002 thesis but does not contain these values. I did not locate the underlying thesis page or primary trace, so this remains **secondary-reported and unverified**. In particular:

- 15 cm square corresponds to 0.0225 m² area; at 8.6 L/s the mean velocity is about 0.382 m/s (derived).
- Neither that low mean velocity nor trunk length alone predicts the reported 4 Hz mode; a coupled source/load and boundary condition are required.
- A quarter-wave estimate is not an adequate substitute for the measured network mode. Do not convert this secondary report into a “Carlsson measured result” absent thesis page/figure inspection.

The broader Scandinavian evidence trail needs targeted retrieval rather than extrapolation: Carlsson/GOArt work at Örgryte; Cornell’s later experimental wind-system work noted in the project materials; and GOArt publications on historical bellows and windchests. These are promising primary or near-primary leads, but were not retrieved as full texts in this task. The Chalmers record points to GOArt as the program context; no independent full-text Scandinavian journal article with raw trace data was recovered through direct HTTP during this pass. The global search integration failed at the service level, so this statement is bounded to attempted sources and is not proof of nonexistence.

## Evidence classification and practical use

### Directly source-verified

- DAGA 1999 reports about 28% maximum pressure fluctuation relative to stationary pressure in an example and >50% in faulty systems (printed p. 396).
- Fig. 1 is an organ pressure-versus-time plot in Pa and seconds showing damped transients after key depression and release (p. 396).
- The Kornett pipe was intonated at 600 Pa; spectra are compared at 250/850 Pa; fundamental shift is reported as about 6.2% from 200–850 Pa and about 1% from 550–750 Pa; second harmonic exceeds the fundamental above 650 Pa (pp. 396–397).
- DAGA 2000’s eight-organs/five-countries scope, ~11 Hz register-channel instability, ~10%/~10 Hz pipe-foot modulation, and ±0.9%/~±15-cent frequency and ~20% amplitude modulation in its sound example (pp. 234–235).
- Chalmers record abstract claims about Carlsson’s rig, simulations, Örgryte, trunk length, tone-channel key-touch sensitivity and speed-controlled blower (unpaginated record).

### Figure-derived / calculated

- Approximate DAGA 1999 pressure extrema and decay interval read visually from Fig. 1; no exact digitization uncertainty is claimed.
- 15 cm-square area/mean velocity from the secondary 13.5 m datum.
- Percentage-to-cent conversions for DAGA’s rounded frequency changes.

### Not verified / evidence gaps

- Carlsson thesis full text and exact pages, plots, numerical results, instrumentation, or prediction errors.
- Primary provenance of 13.5 m / 15 cm / 8.6 L/s / 20% / 4 Hz values.
- Dataset and operational definition behind DAGA 1999’s “28%” and “>50%”; no basis for a population distribution.
- DAGA trace raw files, uncertainty, repetitions, sensor response, and event timing.
- A directly inspected Scandinavian full-text publication presenting the GOArt trace dataset beyond Carlsson’s unavailable thesis.

## References

1. Angster, J., Pitsch, S., Zagyva, N. & Miklós, A. (1999). “Einfluß von Winddruckänderungen auf den Klang von Orgelpfeifen.” *Fortschritte der Akustik—DAGA 1999*, 396–397. [PDF](https://pub.dega-akustik.de/DAGA_1999-2008/data/articles/000732.pdf).
2. Angster, J., Pitsch, S. & Miklós, A. (2000). “Untersuchung der Ursachen von instabilen Pfeifentönen bei Orgeln.” *Fortschritte der Akustik—DAGA 2000*, 234–235. [PDF](https://pub.dega-akustik.de/DAGA_1999-2008/data/articles/000074.pdf).
3. Carlsson, T. (2002). *On Dynamic Behaviour of Wind Systems for Pipe Organs*. Doctoral thesis, Chalmers University of Technology. ISBN 91-7291-127-1. [Chalmers research record](https://research.chalmers.se/en/publication/579). Record/abstract inspected; full thesis not retrieved.
4. Angster, J., Pitsch, S. & Miklós, A. (2007). “Design of New Wind Systems for Pipe Organs.” *ISMA 2007*. [Fraunhofer Publica PDF](https://publica-rest.fraunhofer.de/server/api/core/bitstreams/a5279bed-76e1-4333-ac24-27f4791b5ff2/content). Background/context; fuller extraction in `research/deep-dives/wind-evidence.md`.
