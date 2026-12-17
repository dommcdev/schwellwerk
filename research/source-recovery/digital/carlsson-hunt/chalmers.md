# Chalmers CPL / Research / Wayback hunt: Tobias Carlsson (2002)

## Did Chalmers expose the exact thesis as text or a scan?

### Takeaway
No full text or verified scan of Tobias Carlsson’s *On dynamic behaviour of wind systems for pipe organs* (Chalmers dissertation series 1809, 2002; ISBN 91-7291-127-1) was found in the public Chalmers Research record, the tested ODR API queries, old CPL record routes, or the targeted Wayback checks. No file was downloaded; therefore no scan/text was available for content verification.

### Cited findings
- Chalmers Research’s live publication record identifies the title, author, doctoral thesis, 2002, and thesis abstract. The record’s URL is https://research.chalmers.se/en/publication/579. Direct request to the alternate-looking `/publication/579` route resolves to this canonical record. [Chalmers Research](https://research.chalmers.se/en/publication/579)
- The live record supplies descriptive abstract metadata but the examined page did not expose a full-text/PDF link. Treat the abstract as metadata, not a recovered thesis.
- Chalmers ODR DSpace API exact ISBN query returned HTTP 200 and `totalElements: 0`: https://odr.chalmers.se/server/api/discover/search/objects?query=9172911271
- Chalmers ODR API exact quoted-title query returned HTTP 200 and `totalElements: 0`: https://odr.chalmers.se/server/api/discover/search/objects?query=%22On%20dynamic%20behaviour%20of%20wind%20systems%20for%20pipe%20organs%22
- Direct legacy URL candidate `https://publications.lib.chalmers.se/publication/579` redirected to the current Research site’s canonical `/en/publication/579` record (HTTP 200), not a PDF.
- Google-index search constrained to Chalmers publications, exact ISBN: https://www.google.com/search?q=site%3Apublications.lib.chalmers.se+%229172911271%22 . Results included unrelated full-text PDFs, but no thesis result; none was treated as a candidate copy.
- Google-index search constrained to old Chalmers publications, Carlsson/1809: https://www.google.com/search?q=site%3Apublications.lib.chalmers.se+%22Carlsson%22+%221809%22 . No exact thesis scan surfaced.
- Google-index search constrained to Chalmers Research, title/author/PDF: https://www.google.com/search?q=site%3Aresearch.chalmers.se+%22On+Dynamic+Behaviour%22+Carlsson+579+PDF . Search results returned the record but not a thesis file; unrelated Research PDFs were excluded.

### Inferences
- The tested public Chalmers repository API does not currently return this title or ISBN as an ODR item. This does not prove that no unindexed, offline, or otherwise separately hosted copy exists.
- The legacy CPL route’s redirect confirms that this route is now a metadata endpoint and is not itself a scan.

### Gaps
- No full text, scan, or page images were found or verified. No output was placed under `hunt/chalmers/` because there was no candidate file.
- API exploration was limited to the DSpace discovery API’s ISBN/title searches; no private, authenticated, or bypassed access was attempted.

## What do Chalmers legacy URLs, old thesis filenames, and Wayback captures establish?

### Takeaway
The targeted Wayback/CDX checks did not reveal an archived thesis page or scan. Exact old-domain routes tested had no captures; broader CDX calls were incomplete because Internet Archive returned timeouts, 503, or connection refusal. No legacy PDF filename can be established from these results.

### Cited findings
- Exact Wayback CDX request `https://web.archive.org/cdx/search/cdx?url=publications.lib.chalmers.se/publication/579&output=json` returned an empty array (HTTP 200, body `[]`).
- CDX request `https://web.archive.org/cdx/search/cdx?url=www2.lib.chalmers.se/cth/diss/doc/2002/*&output=json&filter=statuscode:200` for a plausible legacy thesis directory returned `[]`.
- CDX request `https://web.archive.org/cdx/search/cdx?url=lib.chalmers.se/cth/diss/doc/2002/*&output=json&filter=statuscode:200` for the alias returned `[]`.
- CDX for the current Research record returned three archived HTML captures, timestamps 2026-02-12 and 2026-10-31, all `text/html`/200, lengths 7780, 9885, and 10256 bytes. This is capture evidence for the metadata page only, not a thesis file: `https://web.archive.org/cdx/search/cdx?url=research.chalmers.se/en/publication/579&output=json&filter=statuscode:200`.
- Broad CDX query for the publications host timed out; a later broad wildcard route query returned HTTP 503 “Internet Archive: Temporarily Offline”; another query ended in connection refusal. Thus those broad searches are not negative evidence.
- Chalmers search index checks additionally used these exact query URLs: https://www.google.com/search?q=site%3Alib.chalmers.se%2Fcth%2Fdiss+%22Tobias+Carlsson%22 and https://www.google.com/search?q=site%3Aresearch.chalmers.se+%22On+Dynamic+Behaviour%22+Carlsson+579+PDF . They exposed the current metadata record, not a specific historic dissertation filename or downloadable thesis.

### Inferences
- Captures of the current metadata record do not establish that the dissertation file was ever hosted at that URL or captured by the Archive.
- Empty CDX results apply only to the exact tested routes/directories; they do not establish that all possible historic Chalmers hosts or URL patterns are absent.

### Gaps
- Could not enumerate every historical CPL URL pattern or PDF filename because broad CDX requests were intermittently unavailable, and no authoritative legacy filename surfaced from accessible records.
- No Wayback capture containing the dissertation’s pages, OCR, or downloadable scan was verified.

## Queries, working URLs, identifiers, and verification record

### Takeaway
The identity match is Chalmers Research publication ID `579`; the requested bibliographic identifiers are ISBN `9172911271` (ISBN-10 formatting `91-7291-127-1`) and dissertation series number `1809`. The live Chalmers record is verified as metadata only.

### Cited Findings
- Exact legacy/current route request: `https://publications.lib.chalmers.se/publication/579` → HTTP 200 after redirect to `https://research.chalmers.se/publication/579` (canonical in HTML: `https://research.chalmers.se/en/publication/579`). Page title and citation metadata matched the dissertation; no `file` link was verified.
- Research API route probes: `https://research.chalmers.se/api/publication/579` and `https://research.chalmers.se/api/publication?id=579` both returned HTML 404 pages, not API records. These were unsuccessful endpoint guesses, not evidence about the record’s file holdings.
- ODR exact queries: ISBN `9172911271` and quoted full title as above; both successful HTTP API responses with zero objects.
- Wayback exact CDX queries: `publications.lib.chalmers.se/publication/579`, `www2.lib.chalmers.se/cth/diss/doc/2002/*`, `lib.chalmers.se/cth/diss/doc/2002/*` returned empty results. Current Research URL had HTML captures as specified above.
- Additional Wayback probes: `publications.lib.chalmers.se/publication/*` with a `579` URL-key filter and `publications.lib.chalmers.se/records/fulltext/579/*` were attempted; IA returned 503 Temporarily Offline. `research.chalmers.se/publication/579/file/*` failed with connection refusal. They provide no positive or reliable negative result.
- Google query strings were the exact URLs listed in the preceding sections (ISBN; Carlsson/1809; legacy thesis directory + Tobias Carlsson; Research title/author/579/PDF). Result pages were searched for candidate Chalmers-hosted scan links. Search snippets/results are discovery only; no scan was opened or validated.

### Inferences
- No historic Chalmers-hosted PDF filename should be asserted from the available evidence. The CPL `records/fulltext/{number}` pattern is known to exist for unrelated indexed works, but there is no evidence that this thesis had a CPL record number or file at that route.

### Gaps
- Historic CPL publication identifier (if distinct from Research ID 579), original PDF filename, and any archived copy remain unknown.
- No scan/text is verified, and no file was saved under `/home/dominic/schwellwerk-research.m12pKtaH/hunt/chalmers/`.
