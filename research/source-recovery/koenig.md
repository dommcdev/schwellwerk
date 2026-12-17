# Full-text recovery: “From bellows to pipe foot”

## Recovery result

Recovered the complete 16-page open-access author deposit (CC BY 4.0) from HAL. Saved as:

- `recovery/downloads/koenig/Curulla-et-al-2026-From-bellows-to-pipe-foot.pdf`
- Size: 1,969,623 bytes; PDF metadata/title and extracted body text verified.
- Stable public deposit: https://hal.sorbonne-universite.fr/hal-05767150v1
- Direct download that succeeded: https://hal.sorbonne-universite.fr/hal-05767150v1/document
- HAL ID: `hal-05767150`, version `v1`; OpenAlex work `W7204087811`.
- DOI: https://doi.org/10.1051/aacus/2026089

The direct document endpoint on the Sorbonne HAL host delivered `application/pdf` (HTTP 200). The equivalent `hal.science` endpoint returned an anti-bot challenge in this run; HAL `file/...pdf` routes also returned an HTML bot challenge. The EDP Sciences publisher PDF route returned HTTP 403. No login or contact was attempted.

## Verification

`pdfinfo` reports 16 pages. `pdftotext -layout` produced the full article body, including sections 1–7, four data/model tables, references, and figure captions. Rendered page 4 of the PDF and visually confirmed Figure 1: photograph of the instrument plus labeled wind-path diagram and sensor locations; Figure 2 shows pallet opening geometry. Figure 3 (PDF page 5) captions the measured transient signals, and Figures 9–13 cover model sensitivity, measured/simulated comparisons and fitted effective areas. The PDF carries the article title, all five authors, DOI, HAL identifier, and CC BY 4.0 notice.

## Useful recovered measurements and model results

- Instrument: P.-M. Koenig small organ, built toward the end of his active life; commissioned by Jacques Chailley in 1971. Five ranks, 56 notes each, 4.5-octave range, one windchest and parallel top-plate bellows.
- Air supply: replacement centrifugal ventilator rated 3 m³/min. Reservoir bellows volume 85–200 L, about 145 L at steady state; trunk plus pallet-box volume about 31 L. Trunk is 1 m long with 8 × 15 cm² cross-section. Grooves are 51 cm long, 58 mm high, 7–16 mm wide.
- 22 pipes, 40 repetitions of a 3 s note per pipe. Key motion: 22 ± 4 ms downstroke; mean maximum downward speed 461 ± 42 mm/s.
- Sensors measured bellows and pallet-box pressures, groove pressure, foot pressure, radiated pressure (microphone 20 mm before labium), and key velocity. At rest, windchest pressure was 850 ± 5 Pa; while a pipe played, typically 800–840 Pa.
- Across pipes, geometric quantities: groove volume 2–4 × 10⁻⁴ m³; foot volume 0.1–3 × 10⁻⁴ m³; foot inlet/toe-hole area 5–50 × 10⁻⁶ m²; flue/jet area 1–62 × 10⁻⁶ m²; pallet opening estimate 513–1105 × 10⁻⁶ m².
- In steady state, measured pressure drop is <10% across the pallet channel, about 60% across the foot inlet, and about 40% across the flue. Lowest pipe has approximately 60% drop at foot inlet and 30% at flue; higher pipes have more balanced drops.
- Proposed reduced model is three cavities and three channels: upstream reservoir/bellows/pallet-box pressure imposed as quasi-steady; groove and foot are dynamic cavities; pallet, toe-hole and flue are channels. Channel inertia terms are small and omitted in the final transient model, leaving four filling/emptying times and groove-flow parameter Σ. Reference ranges: channel inertial times τp≈0.2 ms, τin≈0.06 ms, τj=0.02–0.1 ms; cavity times Ta=0.7–16 ms, Tb=2–49 ms, Tc=0.8–2.0 ms, Td=1.1–1.7 ms.
- Groove pressure rise time is approximately `PRTg ≈ 1.45 Ta` for fast key actuation. Measured groove rise times agree well with model estimates across the rank. Foot-pressure rise exhibits an approximately 2 ms delay after groove pressure that the spatially uniform cavity model does not reproduce. Mechanical delay is about 5 ms.
- Estimated effective/geometric area ratios: pallet area about 3×10⁻²; toe-hole and jet ratios rise from about 0.1 at low pitches to >1 at high pitches (the >1 results are nonphysical and indicate estimation/geometry limitations). The paper cautions that effective areas cannot be predicted from geometric measurements alone.

The article states the associated raw measurements are openly available at Zenodo, DOI `10.5281/zenodo.20445756` (record URL: https://doi.org/10.5281/zenodo.20445756). This task recovered the article only; no dataset files were downloaded.

## Bibliographic metadata and API checks

Crossref API confirmed title, authors, DOI, volume 10, article/page 90, online publication 2026-09-28, and CC BY 4.0 metadata: https://api.crossref.org/works/10.1051/aacus/2026089

OpenAlex API confirmed OA status and HAL location: https://api.openalex.org/works/https://doi.org/10.1051/aacus/2026089

HAL search API returned the deposited record and its full-text file metadata: https://api.archives-ouvertes.fr/search/?q=doiId_s:10.1051/aacus/2026089&fl=title_s,uri_s,files_s,authFullName_s,doiId_s&wt=json

## Failed delivery paths

- Publisher HTML and PDF at `acta-acustica.edpsciences.org` (including likely article PDF path `.../aacus260089.pdf`): HTTP 403.
- HAL `hal.science` and `hal.sorbonne-universite.fr` `file/...pdf` paths: HTTP 200 but served anti-bot HTML, not PDF.
- HAL direct `/document` on `hal.science`: anti-bot HTML during this attempt.
- Successful fallback was the same `/hal-05767150v1/document` route on `hal.sorbonne-universite.fr`.

