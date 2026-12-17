# Public archive hunt: Tobias Carlsson, Chalmers dissertation 1809 (2002)

## HathiTrust: record, scan, and eligibility

### Takeaway
No HathiTrust catalog record or reader/full scan for this exact dissertation was verified. Public search attempts did not establish whether a copy has ever been digitized; absent positive evidence, it is not appropriate to claim a scan exists or to infer access eligibility.

### Cited Findings
- Exact ISBN-targeted public catalog search URL: [HathiTrust catalog search by ISBN 9172911271](https://catalog.hathitrust.org/Search/Home?lookfor=9172911271&type=isbn&searchtype=all). Fetch returned HTTP 403 in this research environment, so its result set and any reader controls could not be observed.
- Exact-title public catalog search URL: [HathiTrust catalog search by exact title](https://catalog.hathitrust.org/Search/Home?lookfor=%22On+dynamic+behaviour+of+wind+systems+for+pipe+organs%22&type=title). Fetch likewise returned HTTP 403; no item record was read.
- Search-engine queries [site:hathitrust.org "9172911271"](https://www.google.com/search?q=site%3Ahathitrust.org+%229172911271%22) and [site:hathitrust.org "Tobias Carlsson"](https://www.google.com/search?q=site%3Ahathitrust.org+%22Tobias+Carlsson%22) produced no matching dissertation record in displayed results. Search-engine non-results are not proof of absence from HathiTrust's catalog.
- No HathiTrust item URL/record ID was identified; consequently no online reader was reached and no page image, downloadable text, or full text was verified.

### Inferences
- Since there is no positively identified HathiTrust volume record or reader, digitization status and public access eligibility remain undetermined. Any eligibility claim would require a matching item record and evidence of the applicable access state; this investigation found neither.

### Gaps
- HathiTrust search pages were inaccessible (HTTP 403) to the fetch client. A direct interactive catalog search, institutional access state, and any holdings-level record could not be checked.
- It is unknown whether HathiTrust has an unindexed bibliographic record, a non-public scan, or a copy under a variant title/catalog entry.

## Google Books by ISBN: metadata, edition variants, and reader

### Takeaway
Google Books returns a matching bibliographic entry for ISBN-10 9172911271 and ISBN-13 9789172911277, but explicitly says “No eBook available.” The public page exposed metadata and print-book/vendor/library links, not a readable full scan; no full text was verified.

### Cited Findings
- ISBN-10 lookup [https://books.google.com/books?vid=ISBN9172911271](https://books.google.com/books?vid=ISBN9172911271) resolved to “On Dynamic Behaviour of Wind Systems for Pipe Organ” by Tobias Carlsson. Google Books lists Chalmers University of Technology, 2002; series/issue 1809; ISBNs 9172911271 and 9789172911277; length 158 pages; and the notice “No eBook available.”
- ISBN-13 lookup [https://books.google.com/books?vid=ISBN9789172911277](https://books.google.com/books?vid=ISBN9789172911277) resolved to the same bibliographic entry and likewise displayed “No eBook available.” No separate edition/scan surfaced via this ISBN.
- The visible page offered “Get print book,” seller links, “Find in a library,” and Google Play promotional text, but no “Read,” “Borrow,” or page-preview controls and no page images/text were exposed in the fetched reader-facing output. This is direct page observation, not an inference from catalog metadata.
- An ISBN-reader probe URL [https://books.google.com/books?vid=ISBN9172911271&jscmd=SearchWithinVolume2&q=wind](https://books.google.com/books?vid=ISBN9172911271&jscmd=SearchWithinVolume2&q=wind) returned the same bibliographic page in the web fetcher, not searchable page text.
- Google search query ["9172911271" Google Books](https://www.google.com/search?q=%229172911271%22+site%3Abooks.google.com%2Fbooks) returned no relevant matching result in displayed results, while direct ISBN URLs did resolve. Search-engine indexing is not exhaustive.
- Variant title examined: Google Books uses singular “Pipe Organ” in its title, while the supplied/cataloged title uses plural “Pipe Organs.” This is a bibliographic title rendering for the same ISBN/author/year, not evidence of a distinct edition.

### Inferences
- Google Books metadata confirms a catalog entry but not digitization. Its explicit no-eBook notice and absence of reader/page content mean the web page does not establish a publicly readable scan.
- No alternate Google Books edition or publicly accessible copy was established through the ISBN-10/ISBN-13 routes. Do not equate the 158-page extent with possession of a scan.

### Gaps
- Google Books' underlying scan status beyond what the public page displays is unknown. No authenticated or restricted view was attempted; no access restrictions were bypassed.
- Search by non-ISBN metadata may find other catalog records not connected to this ISBN, but no verified alternate edition was found in scope.

## OCLC / WorldCat: catalog and full-text availability

### Takeaway
WorldCat's public ISBN and title search pages loaded but their fetched response exposed only the generic search shell, without item results or a readable record. No WorldCat full-text scan or reader was verified, and the available evidence does not establish digitization eligibility.

### Cited Findings
- Public ISBN lookup [https://search.worldcat.org/isbn/9172911271](https://search.worldcat.org/isbn/9172911271) returned the WorldCat “bn:9172911271 - Search Results” shell; the fetched text contained no item-result details.
- Public ISBN query [https://search.worldcat.org/search?q=bn%3A9172911271](https://search.worldcat.org/search?q=bn%3A9172911271) also returned a generic “bn:9172911271 - Search Results” page, with no visible matching item record in fetched text.
- Exact-title query [https://search.worldcat.org/search?q=%22On+dynamic+behaviour+of+wind+systems+for+pipe+organs%22](https://search.worldcat.org/search?q=%22On+dynamic+behaviour+of+wind+systems+for+pipe+organs%22) likewise exposed only the generic WorldCat search shell in fetched output.
- Search-engine query [site:worldcat.org "9172911271"](https://www.google.com/search?q=site%3Aworldcat.org+%229172911271%22) returned no exact record in displayed results. A separate prior attempt at WorldCat search via JSON was recorded as HTTP 403/Cloudflare in [the existing recovery notes](../recovery/notes/carlsson.md); the public HTML routes above were testable but yielded no item content.
- The title/ISBN information on the Google Books page and separate Chalmers/Libris catalog metadata identify the work bibliographically, but those are not OCLC evidence and do not show a WorldCat scan. (No external catalog was used to infer WorldCat holdings or digitization.)

### Inferences
- A WorldCat catalog listing, even if one is reachable in a normal interactive browser, would establish bibliographic/holding data only; it would not alone establish a full-text digitization. No WorldCat reader or full text was observed here.
- No public evidence gathered in the allowed OCLC/WorldCat scope establishes digitization, a public-domain/open-access status, or a specific access eligibility determination.

### Gaps
- The result payload may be rendered client-side or blocked from the text fetcher; a browser-visible WorldCat result/record and possible “Read online” links could not be inspected.
- No OCLC number or item-specific WorldCat page was obtained. Alternate WorldCat edition records and library-level access states remain unresolved.

## Search log and verification boundary

- Exact ISBN searches: Google Books via ISBN-10 and ISBN-13; HathiTrust catalog via ISBN; WorldCat ISBN path and `bn:` search.
- Title searches: HathiTrust exact-title URL; WorldCat quoted exact-title URL; Google Books by ISBN revealed singular-title variant. Queries specifically searched within the permitted archive/catalog scope; broader search-engine results were treated only as discovery aids and not as substitute evidence of a scan.
- Alternate identifiers checked: both ISBN forms (`9172911271`, `9789172911277`); series number 1809 is shown on Google Books entry. No distinct edition, other ISBN, or item-specific archive reader was verified.
- Reader verification standard: only a public item/page-image or full-text view actually opened and inspected would count as a verified scan. No such view was available in these checks. No files were downloaded or saved under `hunt/books/` because no actual scan was verified.
- Public evidence for eligibility: none found. The HathiTrust search was blocked, Google Books says no eBook available, and WorldCat search results were not exposed beyond generic shells. Therefore eligibility is **undetermined**, not “ineligible” and not “digitized.”
