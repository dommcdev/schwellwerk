# Enclosure measurements: primary-source recovery

Scope: task 5 only — recover and inspect the original Braasch 2008, DAGA 2004, Meyer & Wayne 1961, and related measurement records. Checked 2026-12-16. Public files are in `recovery/downloads/enclosure/`.

## Recovered primary full text: DAGA 2004

**Jonas Braasch and Sebastian Schmidt, “Expression Devices in Pipe Organs,” CFA/DAGA’04, Strasbourg, 22–25 March 2004, pp. 1231–1232.**

- Stable proceedings PDF: <http://pub.dega-akustik.de/DAGA_1999-2008/data/articles/001750.pdf>
- HTTPS equivalent also returned the same bytes: <https://pub.dega-akustik.de/DAGA_1999-2008/data/articles/001750.pdf>
- Local verified full text: `../downloads/enclosure/001750.pdf`; text extraction: `../downloads/enclosure/daga.txt`.
- Downloaded directly from the DAGA proceedings host; HTTP 200, `application/pdf`, 173,964 bytes. PDF has two A4 pages, title and authors match, and the body was read with `pdftotext -layout`. Both pages were rendered and inspected; Figure 1 and Figure 2 are present in the PDF, not inferred from search snippets.
- PDF metadata: title “Expression Devices in Pipe Organs,” authors J. BRAASCH, S. SCHMIDT. Proceedings header is CFA/DAGA’04; the paper itself gives the conference dates and venue. Text extraction shows page numbers 1231 and 1232.

### Measurements recovered from the paper

- Seven instruments were included: four organs, one Mustel harmonium, and two physharmonika prototypes. Named organ cases include Klais (Audimax, Ruhr University Bochum, built 1998), Eggert (1905, Wattenscheid-Höntrop), Sonreck (1874; later modified by Klais), and Steinmeyer (1883, Gebsattel). The Steinmeyer free-reed physharmonika was the wind-swell organ measurement.
- Ordinary organ measurements used an AKG C-414 microphone and Tascam DA-P1 DAT recorder, outside the organ case. Most conditions used a C-major chord at the lowest and highest swell settings; prototype c-tone reeds were measured separately and their sound added afterward. Spectra were FFT-derived; the reported dynamic range is the difference between lowest- and highest-setting spectra, averaged across instruments by device.
- For the Klais organ, the authors additionally measured loudspeaker-to-receiver transfer functions at several door settings, with a loudspeaker inside the box and a dummy head near the keyboard. They describe a custom cross-correlation algorithm. The figure caption labels the receiver as the dummy head’s left ear; the Results paragraph calls it a microphone in front of the organ. This internal description discrepancy should be preserved rather than silently resolved.
- **Figure 1 (p. 1232):** Klais swell-box response relative to fully closed; the solid curve is fully open and dashed is the doors at 45°. Largest reported increase is about **7.5 dB at 1 kHz**; the increase falls toward lower frequencies and declines above 6 kHz. The plotted curve covers roughly 100 Hz–10 kHz. Caption says the shown transfer is loudspeaker inside the box to dummy head left ear.
- **Figure 2 (p. 1232):** octave-band spectral differences from lowest to loudest setting, averaged for instruments as described in the text. Around 2 kHz, the DAGA paper’s abstract says the **door swell and wind swell are approximately 10 dB**, while the crescendo wheel reaches up to 50 dB. These are this paper’s tested-device averages/ranges, not universal enclosure limits.
- The authors say the tested wind swell and swell-box have similar overall dynamic range; swell-box is continuous and works across stops, whereas the wind swell is limited to free reeds.

### Important distinction from the 2008 result

DAGA 2004’s abstract reports approximately 10 dB for wind swell and door swell around 2 kHz. Braasch’s later 2008 JASA abstract reports **10–20 dB maximum** for wind swell and swell box in that frequency region. Those values are not interchangeable: the later work is a distinct publication/measurement comparison; do not attribute its 10–20 dB to the 2004 graph.

## Braasch 2008: identity and abstract recovered; full article not acquired

**Jonas Braasch, “Acoustical measurements of expression devices in pipe organs,” Journal of the Acoustical Society of America 123(3), March 2008, pp. 1683–1693.**

- DOI/stable landing: <https://doi.org/10.1121/1.2828062>
- PubMed record: <https://pubmed.ncbi.nlm.nih.gov/18345856/> (PMID **18345856**; verified through NCBI E-utilities).
- Crossref API record: <https://api.crossref.org/works/10.1121/1.2828062>
- OpenAlex record: <https://api.openalex.org/works/https://doi.org/10.1121/1.2828062> marks the work not open access and gives no PDF URL.
- The Crossref abstract explicitly compares swell box, crescendo wheel, and historic wind swell. It reports up to 50 dB near 2 kHz for the crescendo wheel and maximum **10–20 dB** in that frequency region for wind swell and swell box. It interprets the wheel as a stepped addition of stops and the other devices as continuous dynamic movement of individual sound sources.
- **Full text not obtained.** The obvious publisher PDF URL pattern, `https://pubs.aip.org/asa/jasa/article-pdf/123/3/1683/15529470/1683_1_online.pdf`, returned HTTP 403 with a Cloudflare challenge HTML page, not a PDF. The article landing page is an identified stable DOI path, but no public full-text mirror was found in the records checked. No file for this article is represented as downloaded.
- Therefore the paper’s figures, apparatus details, and exact mapping between individual devices and the stated upper range remain unverified here; use the abstract only for the numeric summary above.

## Meyer & Wayne 1961: abstract recovered; one-page proceedings record only

**Albert Meyer and William C. Wayne Jr., “Attenuation of Pipe-Organ Tone by Swell Shutters,” JASA 33(11 Supplement), November 1961, p. 1652.**

- DOI: <https://doi.org/10.1121/1.1936597> (verified via Crossref title search; do **not** use `10.1121/1.1908506`, which is an unrelated 1956 speech-perception paper).
- Publisher record: <https://pubs.aip.org/asa/jasa/article/33/11_Supplement/1652/740797/Attenuation-of-Pipe-Organ-Tone-by-Swell-Shutters>
- Crossref API: <https://api.crossref.org/works/10.1121/1.1936597>
- Crossref identifies the authors, JASA issue, and page. Its abstract states: “The attenuation-frequency characteristic of typical pipe-organ swell shutters was measured, using pipe tones as the source of signal. For shutters fully closed, relative to fully open, the average response shows a uniform negative slope. Several ‘swell shutter volume control’ circuits have been synthesized to achieve this response.”
- This is a single-page meeting-supplement item (1652–1652), not a conventional multi-page research paper in the metadata. The abstract confirms pipe tones, fully closed versus fully open, an average response and a negative frequency slope, but supplies no numeric ordinates, frequencies, instrument identity, shutter geometry, or figure.
- **No downloadable primary full-text/scan was recovered.** Publisher landing URL returned HTTP 403 Cloudflare challenge HTML; guessed publisher PDF path ending `1652_1_online.pdf` also returned 403 HTML. Do not treat those HTML challenge responses as full text or save them as PDFs. The DOI/metadata and abstract remain usable; page figure and underlying values remain unknown.

## Acquisition log / dead ends

| Target | Exact attempted path | Result |
|---|---|---|
| DAGA proceedings | `http://pub.dega-akustik.de/DAGA_1999-2008/data/articles/001750.pdf` | HTTP 200; acquired and body/figures verified as `downloads/enclosure/001750.pdf`. |
| DAGA HTTPS mirror | `https://pub.dega-akustik.de/DAGA_1999-2008/data/articles/001750.pdf` | HTTP 200; same PDF bytes. Duplicate removed; use canonical filename above. |
| Braasch 2008 full PDF | `https://pubs.aip.org/asa/jasa/article-pdf/123/3/1683/15529470/1683_1_online.pdf` | HTTP 403 Cloudflare challenge HTML; no PDF acquired. |
| Meyer & Wayne landing page | `https://pubs.aip.org/asa/jasa/article/33/11_Supplement/1652/740797/Attenuation-of-Pipe-Organ-Tone-by-Swell-Shutters` | HTTP 403 challenge HTML. |
| Meyer & Wayne guessed PDF | `https://pubs.aip.org/asa/jasa/article-pdf/33/11_Supplement/1652/740797/1652_1_online.pdf` | HTTP 403 challenge HTML; no PDF acquired. |
| NCBI record | `https://eutils.ncbi.nlm.nih.gov/entrez/eutils/esummary.fcgi?db=pubmed&id=18345856&retmode=json` | HTTP 200; confirms Braasch title, date, volume, issue, pages, PMID and DOI. Metadata, not full text. |
| Crossref Braasch | `https://api.crossref.org/works/10.1121/1.2828062` | HTTP 200; metadata and abstract recovered. |
| Crossref Meyer title lookup | `https://api.crossref.org/works?query.title=Attenuation%20of%20Pipe-Organ%20Tone%20by%20Swell%20Shutters&rows=5` | HTTP 200; establishes correct DOI `10.1121/1.1936597` and abstract. |
| OpenAlex Braasch | `https://api.openalex.org/works/https://doi.org/10.1121/1.2828062` | HTTP 200; record says not open access and PDF URL null. |
| Unpaywall Braasch | `https://api.unpaywall.org/v2/10.1121/1.2828062?email=test@example.com` | HTTP 422 because Unpaywall requires the caller’s real email. No fabricated identity or further attempt. |

## Download inventory

- `recovery/downloads/enclosure/001750.pdf` — DAGA 2004 original two-page full text.
- `recovery/downloads/enclosure/daga.txt` — layout-preserving text extraction used to inspect both pages. The PDF remains the authoritative source.
