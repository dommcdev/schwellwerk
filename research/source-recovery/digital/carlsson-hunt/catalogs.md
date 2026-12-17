# Swedish catalog and institutional access-route hunt: Tobias Carlsson (2002)

## Does a Swedish public catalog expose the exact text or a scan?

### Takeaway
The Swedish Libris ISBN query returns a physical-volume bibliographic record plus a related SwePub publication metadata record, not a scan. The catalog evidence identifies the dissertation precisely, but provides no electronic-access field or verified text. No verified scan was found or saved.

### Cited Findings
- Exact query `isbn:9172911271` at [Libris xSearch MARCXML](https://libris.kb.se/xsearch?query=isbn:9172911271&format=marcxml) returned two records: Libris bib ID `8397417` and SwePub-linked record ID `sdchtt1kq11pk2m9`. The first is titled *On dynamic behaviour of wind systems for pipe organs*, by Tobias Carlsson, published Göteborg: Chalmers tekniska högskola / Chalmers reproservice, 2002; ISBN 9172911271; series no. 1809; extent `[2], vii, [1], 158 s. : ill. ; 30 cm`.
- The physical record identifies media as “Omedierad resurs” and carrier as “Volym”; it has no MARC 856 electronic-access field. This is bibliographic/physical-item evidence, not evidence of an online copy. [Libris xSearch MARCXML](https://libris.kb.se/xsearch?query=isbn:9172911271&format=marcxml)
- The exact direct catalog URI is [https://libris.kb.se/k2vsxwbw578wwsk](https://libris.kb.se/k2vsxwbw578wwsk), the canonical URI associated with Libris bib ID `8397417`. A direct fetch was intercepted by Libris's Anubis automated traffic check in this research environment; the machine-readable xSearch result was accessible.
- The companion [Libris xSearch JSON query](https://api.libris.kb.se/xsearch?query=isbn:9172911271&format=json) likewise returns a `book` record (Libris bib/identifier `8397417`) and a `text` record (identifier `sdchtt1kq11pk2m9`). The `text` value is a catalog type, not proof of digitized content.
- The [Chalmers Research publication page](https://research.chalmers.se/en/publication/579) independently confirms the exact thesis, author, 2002 date, ISBN and series number, and displays an abstract. The publicly rendered page contains no PDF/download link. Its abstract is not the thesis text.
- Search-engine calls for Libris/SwePub/Chalmers institutional access returned tool errors (“Unable to search the web”); these are search-tool failures, not evidence that no other record exists.

### Inferences
- Within the inspected Swedish catalog records, metadata and abstract text must not be represented as a recovered dissertation or scan.
- No verified scan was placed in `hunt/catalogs/`.

### Gaps
- Libris direct-record display could not be independently inspected because the site presented an automated bot check. No access was attempted around that check.
- A nationwide live holdings/availability state for the physical volume was not established by these record responses.

## Is Swedish National Library digitization publicly evidenced?

### Takeaway
No public KB digitized copy or title-specific digitization route was verified. KB public pages could not be inspected because the fetches presented an automated security check; this is an access limitation, not proof the item is absent from any KB collection.

### Cited Findings
- The exact ISBN query in [Libris MARCXML](https://libris.kb.se/xsearch?query=isbn:9172911271&format=marcxml) contains no electronic-access link in the physical record.
- Attempts to fetch the KB homepage, [KB “Beställ material” candidate URL](https://www.kb.se/sok-och-bestall/bestall-material.html), and [KB “Digitaliserat material” candidate URL](https://www.kb.se/sok-och-bestall/digitaliserat-material.html) returned the KB automated security-check page, not page content or a title result.
- Searches for `9172911271`, title and author in the Swedish catalog/digitization scope could not be completed via the web-search tool, which returned execution errors.

### Inferences
- There is no public evidence gathered here that KB has digitized this dissertation or offers a title-specific scan for direct public access.
- A failed automated fetch cannot establish that KB does not hold or digitize the work.

### Gaps
- No title-level KB digital collection result, digitization status, copyright/eligibility statement, or item-specific order eligibility was readable in this environment.
- Whether a scan can be requested from KB, and any restrictions or fees, remain unverified; no request was submitted.

## What public Chalmers Library electronic or on-demand route is evidenced?

### Takeaway
Chalmers Library publicly documents a general request route for books/articles, including a request form that asks for printed or digital format; it says it can try to borrow an item from another library or purchase it. This does not establish that this dissertation is held, eligible for scanning, obtainable digitally, or available without charge. No request was made.

### Cited Findings
- Chalmers Library's [Requesting books and articles](https://www.lib.chalmers.se/en/search-and-reserve/request-reserve-and-borrow/requesting-books-and-articles/) page says that if a needed book/article cannot be found, the library can try to borrow it from another library or purchase it. It instructs requesters to state format (printed or digital) in the form. The form requests personal details and consent; it is an unsubmitted route, not an availability guarantee.
- The same Chalmers page points users to [Libris](https://libris.kb.se/) to check whether a book is available in nearby libraries. The exact ISBN record is the physical-volume record cited above.
- Chalmers Library's [Student theses database description](https://www.lib.chalmers.se/en/search-and-reserve/search-services-and-databases/databases/student-theses/) says theses are often full text from 2010 onward, with some earlier theses registered, and older printed student theses are available from the library. It links the public [Chalmers ODR collection](https://odr.chalmers.se/handle/20.500.12380/1?locale=en), described as freely accessible to all, while noting that full-text content may be restricted.
- The direct public [Chalmers ODR API ISBN query](https://odr.chalmers.se/server/api/discover/search/objects?query=9172911271) returned zero objects (`totalElements: 0`). It is an empty repository search response, not a scan.
- The Chalmers Research record [publication/579](https://research.chalmers.se/en/publication/579) displays an abstract and metadata only; no full text/download link was present in the fetched public page.

### Inferences
- The general Chalmers request form is a publicly documented institutional on-demand route. Whether it can supply a digital scan for this particular 2002 dissertation is unconfirmed.
- The ODR zero-result ISBN query and the library's stated stronger post-2010 full-text coverage explain why ODR is not evidence of a copy here; they do not rule out a print holding or another institutional copy.

### Gaps
- No current Chalmers shelfmark, item-level holdings, loan status, scan-on-demand eligibility, copyright terms, price, delivery method, or non-affiliate eligibility was publicly evidenced for this title.
- The form requires personal details and consent. No login, form submission, email, payment, or request was attempted, as instructed.
- Chalmers Library pages describe general procedures; confirmation for this item would require contacting/requesting the library, which was outside the authorized scope.
