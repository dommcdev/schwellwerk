# Tobias Carlsson, *On dynamic behaviour of wind systems for pipe organs*

## Result

Identified the exact 2002 Chalmers doctoral dissertation and its persistent catalog/research identifiers. The old Chalmers publication record is still live as bibliographic metadata, but neither it nor the current Chalmers ODR yielded a downloadable full text. No file was saved: no candidate PDF was available to verify by reading its body or checking page figures.

## Verified bibliographic record

- **Author/title:** Tobias Carlsson, *On dynamic behaviour of wind systems for pipe organs*.
- **Publication:** Göteborg: Chalmers tekniska högskola, 2002; printed by Chalmers reproservice.
- **Extent/physical description:** `[2], vii, [1], 158 s. : ill. ; 30 cm` (Libris MARC21).
- **Series:** *Doktorsavhandlingar vid Chalmers tekniska högskola. Ny serie*, ISSN 0346-718X, no. 1809.
- **ISBN:** 91-7291-127-1 (ISBN-10).
- **Libris bib ID:** `8397417`; current canonical Libris URI redirects to `https://libris.kb.se/k2vsxwbw578wwsk`.
- **Libris related SwePub record ID:** `sdchtt1kq11pk2m9`.
- **Chalmers research publication ID:** `579`, persistent record URL `https://research.chalmers.se/en/publication/579`.
- **Chalmers ODR search:** `https://odr.chalmers.se/server/api/discover/search/objects?query=9172911271` returned zero items; a name search for Tobias Carlsson returned no matching wind-organ thesis among the results.

## Sources and what they establish

1. **Libris xSearch, machine-readable MARC21**
   - Exact query: <https://libris.kb.se/xsearch?query=isbn:9172911271&format=marcxml>
   - Direct bib: <https://libris.kb.se/k2vsxwbw578wwsk>
   - Record 1 has ISBN, full imprint, extent, illustration note, thesis statement, series, author and title. It is cataloged as a physical, unmediated volume; no 856 electronic-access field appears in the record.
   - The query returns two records: physical dissertation `8397417` and associated SwePub text record `sdchtt1kq11pk2m9`.
2. **Libris xSearch, JSON**
   - <https://api.libris.kb.se/xsearch?query=isbn:9172911271&format=json>
   - Confirms title, creator, ISBN, 2002 date, Göteborg publishers and both IDs.
3. **Chalmers Research**
   - <https://research.chalmers.se/en/publication/579>
   - Live record metadata identifies title and Tobias Carlsson; its abstract describes measurements and numerical simulations, with particular emphasis on wind-trunk length's strong influence on pallet-box pressure, player influence on tone-channel transients through sensitive key attack/release, the Örgryte Nya Kyrka installation, and blower/bellows comparison. This is abstract-level description, not inspection of the thesis body.
4. **Chalmers ODR API**
   - Exact ISBN query and title/name queries were made against the public DSpace API. ISBN query yielded no object; name search did not disclose this dissertation.

## Access status / unsuccessful paths

- `https://research.chalmers.se/en/publication/579` is accessible (HTTP 200) but the page exposes bibliographic/abstract metadata only; no download link or PDF citation field was present in its HTML.
- `https://odr.chalmers.se/server/api/discover/search/objects?query=9172911271` returned a valid empty search result.
- Libris MARCXML has no electronic full-text link (`856`) for this title.
- WorldCat direct search (`https://search.worldcat.org/search?q=bn%3A9172911271&format=json`) was blocked at the HTTP edge (403/Cloudflare), so no WorldCat record/holding could be independently confirmed here.
- Open Library ISBN API returned zero matches. Google Books API returned HTTP 429 quota exhausted.
- Consequently there is no confirmed public full-text download, no local file, and no pages/figures to cite. Do not treat the abstract or bibliographic record as a recovered copy.

## Useful citation for a library request

Request by **ISBN 9172911271** and **Libris ID 8397417**:

> Carlsson, Tobias. *On dynamic behaviour of wind systems for pipe organs*. Göteborg: Chalmers tekniska högskola, 2002. Doctoral dissertation, *Doktorsavhandlingar vid Chalmers tekniska högskola. Ny serie* 1809. [2], vii, [1], 158 pages, illustrations, 30 cm. ISBN 91-7291-127-1.

The Libris physical-volume record is the strongest confirmed catalog evidence. Chalmers University Library is the natural first holding/request target because the work is a Chalmers dissertation, but this search did **not** establish a current shelfmark, item availability, or a public holding record. Ask for the dissertation by ISBN and series number and mention Chalmers publication ID 579. GOArt is named in the dissertation abstract as the research-program context, not as a confirmed repository holding.
