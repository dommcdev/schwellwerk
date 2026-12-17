# Historical organbuilding sources and instrument-specific profiles

Research deep dive for Schwellwerk. Scope: primary treatises, surviving/restored instruments, evidence quality, and historically bounded virtual-instrument profiles. This supplements `01-organ-anatomy.md`, `04-voicing-and-scaling.md`, and `30-stops-styles-registration.md`; it does not convert a period treatise into a universal “national sound.”

**Evidence key:** **Primary text** = builder/contemporary treatise or contract; **instrument evidence** = surviving fabric, archival disposition, measurements, conservation/restoration report; **scholarship** = modern interpretation. A digitized scan is linked to the specific volume/page where possible. Search interfaces and catalog records are identified as such, not represented as page-level evidence.

## Method and cautions

Historical organ data are uneven. A treatise prescribes, an organ contract promises, a surviving pipe records construction, and a restored instrument represents a documented modern intervention as well as old material. Keep these evidence classes separate. For every numeric value below, retain the original unit and state what it measures: nominal wind pressure is not necessarily pipe-foot pressure; a pipe length is not its speaking length; “pouce” and “inch” are not unambiguous without date, locality, and convention.

Useful exact conversions (modern definitions, not claims about the precision of historical gauges):

| Original measure | Conversion | Caution |
|---|---:|---|
| 1 English inch | 25.4 mm exactly | Modern English inch; historical measuring sticks may differ. |
| 1 Parisian pouce / *pouce du Roi* | about 27.07 mm | Use only when the source actually means the Paris foot (12 pouces ≈ 324.84 mm); do not silently convert a generic *pouce*. |
| 1 Parisian ligne | about 2.256 mm | 12 lignes per pouce; manuscript rounding and instrument-specific rules remain. |
| 1 French pied du Roi | about 324.84 mm | Not the English foot (304.8 mm). |
| 1 Prussian/Rhenish foot (historical) | about 313.85 mm | Regional and period definitions vary; identify the source's standard before applying. |
| 1 mm water column | 9.80665 Pa | Pressure unit conversion; old manometers and “water inches” may be calibrated differently. |
| 1 inch water (conventional) | 249.09 Pa | Do not assume a builder's historical “inch” used this convention. |

Conversion formulae: inches × 25.4 = mm; Paris lignes × 2.256 = mm (approx.); mm H₂O × 9.80665 = Pa. Preserve the source figure alongside the conversion and avoid false precision.

## 1. Dom Bédos de Celles: an encyclopedic workshop text, not a single sound

Dom François Bédos de Celles, *L’art du facteur d’orgues* (Paris, 1766–78), is the most systematic French-language historical source in this set. It is a Benedictine author's compilation of practice and design, with plates as important as prose. It should be read as an 18th-century technical witness and prescription, not as proof that every French builder followed every dimension.

**Digitized primary source.** Gallica's digitized copies and searchable bibliographic record: [BnF/Gallica search for “L’art du facteur d’orgues”](https://gallica.bnf.fr/ark:/12148/cb30076279p); [Internet Archive catalog search](https://archive.org/search?query=%22L%27art+du+facteur+d%27orgues%22+Bedos). The Gallica record is a catalog entry, and its viewer should be used to cite the exact edition/volume and folio before extracting a measurement. Hathi/Google Books copies can differ in pagination; cite printed page and scan image number when quoting.

### What the plates can establish

The treatise's construction plates document the geometry and relationships of bellows, windchests, trackers, keyboards, pipe mouths, and workshop tools. For a virtual organ, these are unusually valuable as evidence of *mechanism and work practice*: wind delivery and pallet layout, slider operation, division organization, and the maker's dimensional vocabulary. A drawing is not automatically a scale drawing. Plate dimensions should be measured only where a scale or a dimension is explicitly given; perspective and engraving distortions make ruler-on-screen estimates unsafe.

The pipe-scale tables are family-specific. Published transcriptions/compilations of Bédos scales (including Blair Batty's [Dom Bédos scale tables PDF](https://blairbatty.ca/tonal/french/dom-bedoes-scales.pdf)) are useful indexes, but secondary transcriptions must be checked against the plate/table image before treating a digit as primary evidence. Values commonly circulated for an 8′ Principal are approximately 155.7 mm at C1, 84.1 mm at C13, 48.3 mm at C25, 30.4 mm at C37, 21.4 mm at C49. These figures are *converted/transcribed scale data*, not a single “French principal law”; the source's pitch numbering and pipe convention must be matched before direct comparison. The cited scale table is consistent with a distinctly non-linear progression and must not be collapsed into Töpfer's later Normalmensur.

**Wind and voicing.** Bédos treats wind, pipe proportions and voicing as coupled craft decisions. The inherited rule that mouth cut-up should relate to pipe length rather than simply to diameter is reported in modern analysis (Steenbrugge, [“Flow acoustical determinants…”](https://www.acoustics.asn.au/conference_proceedings/ICA2010/cdrom-ISMA2010/papers/p57.pdf)); recover the exact wording and table location from the scan before quoting it as Bédos's own formula. Pressure values must not be inferred from later instruments merely because they are called French Classical. Record instrument-specific manometer evidence where extant.

**Profile proposal — French classical, Bédos-informed, not “Bédos organ.”**

* Mechanical slider-and-pallet action; separate divisions with independent choruses; no default swell enclosure.
* Build a rank-by-rank principal chorus and mixtures with documented break tables; Cornet/mixture structure is instrument- and compass-specific.
* Use French pitch/length conventions only when verified for the selected instrument. Make temperament and wind pressure independent profile fields.
* Voicing preset should encode family-specific scales, mouth/cutup curves and regulation as editable hypotheses. No blanket “nicked” or low-pressure switch.
* Provide registration grammar (Plein Jeu, Grand Jeu, Tierce en taille) as actual stop/rank recipes, not synthesized fixed timbres.

## 2. Michael Praetorius: *Syntagma Musicum II*, the 1619 organ atlas

Praetorius's *De Organographia* (Wolfenbüttel, 1619), part II of *Syntagma Musicum*, is an exceptionally early printed survey of instruments and organ dispositions. Its descriptions and plates are contemporary evidence for early 17th-century German organ culture, but not a unified construction manual: the atlas includes named existing organs and normative/idealized designs. Distinguish the two.

**Digitized primary source:** [Bayerische Staatsbibliothek digital, *Syntagma musicum* (1619)](https://www.digitale-sammlungen.de/en/search?query=Syntagma%20musicum%20Praetorius); [Internet Archive full-text search](https://archive.org/search?query=Praetorius+Syntagma+Musicum+1619); [Duke University Library, Praetorius resources](https://library.duke.edu/rubenstein/scriptorium/praetorius/). The Duke resource provides a useful transcription/translation and plate access; use its plate labels to locate the corresponding image in the original scan. Cite folio/plate rather than modern PDF page alone.

### Evidence and limits

The famous organ plates (including the idealized large organ and the Halberstadt organ) preserve stop names, compass/disposition, case/division arrangements and contemporary terminology. They support modeling a *Werk-like spatial organization* and the broad rank palette; they do not provide pipe scales, cut-ups, actual wind pressures, or a complete record of the surviving sound. Praetorius's stop nomenclature must be interpreted in its local historical usage. “Principal,” “Quint,” “Mixtur,” and “Trommet” are not acoustically invariant labels.

The Halberstadt organ is commonly dated to Heinrich Compenius's 1361 instrument, later modified; Praetorius describes the instrument as he encountered it in the early 17th century, not as an untouched medieval original. Its unusually wide key layout and disposition are evidence about historical practice and performance ergonomics. Do not present a modern reconstruction or a later state as a direct recording of the 1361 instrument.

**Profile proposal — Praetorius-era North/Central German survey profile.** Treat it as a documented disposition family with configurable case placement, compass and ranks; avoid invented “Praetorius voicing.” Use multiple independent divisions and a principal-led chorus, period-specific nomenclature and temperament options. Save an organ's particular disposition as a separate instrument instance.

## 3. Jakob Adlung: 18th-century synthesis and retrospective testimony

Adlung's *Musica mechanica organoedi* (Berlin, 1768; edited/published posthumously by Johann Lorenz Albrecht) is a major German-language account of organ construction and practice. Its value lies in technical description and in reporting traditions; because it was published after Adlung's death and is a compilation, distinguish the author's firsthand observation from editorial arrangement and inherited information.

**Digitized source:** [Internet Archive search for digitized *Musica mechanica organoedi*](https://archive.org/search?query=%22Musica+mechanica+organoedi%22); [Google Books search](https://books.google.com/books?q=%22Musica+mechanica+organoedi%22); [WorldCat bibliographic search](https://search.worldcat.org/search?q=%22Musica+mechanica+organoedi%22). Digitizations differ in volume and page numbering; cite the printed page and volume, and identify translation edition where used.

Adlung is useful for action, wind, pipes, tuning and the practical vocabulary of German organbuilding, and for comparison with Praetorius and later theorists. It is not a substitute for a surviving builder's contract or direct measurements. Claims such as “all German organs used X pressure” or “Adlung's recipe defines Baroque sound” overreach the source. A strong follow-up is a page-by-page collation of the 1768 scan against translated excerpts, especially for stated units and attribution.

**Profile proposal — Adlung-informed Central German workshop profile.** Parameterize rather than prescribe: action and chest architecture from an identified instrument; a choice of temperament; division-specific ranks and pressure only where separately evidenced. Use Adlung for plausible construction vocabulary and alternative mechanisms, not as a single acoustic preset.

## 4. Johann Gottlob Töpfer: Normalmensur and the danger of treating a norm as a specimen

Töpfer's 19th-century theoretical and practical works systematize organbuilding, especially the Normalmensur scale. The commonly cited reference is an 8′ C open pipe of 155.5 mm internal diameter, with the diameter halved at the 17th note—16 semitones. That gives an octave diameter ratio of 2^(3/4) ≈ 1.6818 and area ratio 1:8. At 8′ C the value is 155.5 mm; octave-related C values in the referenced table are approximately 92.4 mm at 4′, 54.9 mm at 2′, and 32.6 mm at 1′. These are a standardizing reference curve, not measurements of one historic rank and not a tonal recipe.

**Digitized primary source:** [Internet Archive search: Johann Gottlob Töpfer organbuilding works](https://archive.org/search?query=Johann+Gottlob+T%C3%B6pfer+Orgelbau); [Google Books search](https://books.google.com/books?q=Johann+Gottlob+T%C3%B6pfer+Orgelbau); [Biodiversity Heritage Library/Google scans may index editions under *Die Theorie und Praxis des Orgelbaues*](https://archive.org/search?query=%22Theorie+und+Praxis+des+Orgelbaues%22). The exact edition matters; later tables can normalize or reproduce values with altered typography.

**Audit.** The source notes in `04-voicing-and-scaling.md` currently cite Wikipedia for the scaling table. Treat the numerical formula as mathematically checkable, but upgrade provenance to a page/plate in a named Töpfer edition before shipping values. “17th-note halving” means diameter halves across 16 chromatic semitones (not 17 semitone intervals); retain the distinction. A scale “halftone” in later comparisons is not a fixed change in decibels.

**Profile proposal — Töpfer reference ruler.** Use Normalmensur as a neutral plotting baseline in a voicer's bench, with each historical rank displayed as deviations by pitch. Do not expose it as a “German sound” preset.

## 5. George Ashdown Audsley: influential synthesis, late-Victorian/Edwardian standpoint

Audsley's *The Art of Organ-Building* (1905) and *The Art of Organ-Building*, vol. II, *The Art of Voicing* are richly illustrated, prescriptive sources reflecting late 19th/early 20th-century English-speaking practice and Audsley's own preferences. The work is valuable precisely because it makes dimensions and workshop operations explicit; it should not be retrojected as a neutral account of 17th-century practice.

**Digitized scans:** [Internet Archive search for Audsley, *The Art of Organ-Building*](https://archive.org/search?query=creator%3A%22Audsley%2C+George+Ashdown%22+%22Art+of+Organ-Building%22); [Craftsman Pipe Organs transcription, “The Art of Voicing”](https://www.craftsmanpipeorgans.com/library/audsley-art-of-organ-building-1905/39-art-of-voicing/). The latter is a searchable transcription, not a page image; verify quotations against the scan and cite volume/page/plate.

Examples carried into modern summaries include mouth widths around one quarter circumference for open diapasons, 1/4–2/9 for gambas, and around 1/5 for soft flutes; Audsley also gives detailed nicking counts and workshop methods. These should be treated as his reported practice/advice, not universal proportions. His disagreement with Robertson over whether nicking is indispensable is evidence that voicing practice was contested even within his own period.

**Profile proposal — Audsley-style workshop model (c. 1905).** This is an *authorial/period profile*, not “Victorian English organ.” Include a transparent geometry sheet, mouth/cutup and nicking values where the scan supports them, plus a smooth, regulated attack option. Keep pipe and action behavior attached to a specific instrument/firm; Audsley's preferences do not identify Willis, Hill, or any one builder.

## 6. Cavaillé-Coll: workshop documentation, surviving organs, and restorative states

Aristide Cavaillé-Coll's *De l’orgue et de son architecture* (Paris, 1872) and his technical publications/notes are primary evidence for his design thinking, while surviving instruments supply the necessary correction to a generalized “symphonic” narrative. His organbuilding combines mechanical inventions (notably Barker lever in larger actions), wind systems, expressive divisions, harmonic flutes, reeds, and a carefully coordinated foundation chorus. These features belong to particular projects and build dates.

**Digitized primary-source leads:** [Gallica search: Cavaillé-Coll, *De l’orgue et de son architecture*](https://gallica.bnf.fr/services/engine/search/sru?operation=searchRetrieve&query=%28gallica%20all%20%22De%20l%27orgue%20et%20de%20son%20architecture%22%29&maximumRecords=10); [Internet Archive search](https://archive.org/search?query=%22De+l%27orgue+et+de+son+architecture%22); [BnF catalog search for Cavaillé-Coll](https://catalogue.bnf.fr/rechercher.do?motRecherche=Cavaill%C3%A9-Coll+orgue). Primary material must be cited by printed page/plate and original unit. Bédos's Parisian units cannot automatically be assumed for every 19th-century measurement.

**Surviving/restored case studies.**

* **Saint-Sulpice, Paris (1862–65):** Cavaillé-Coll's large instrument remains a central reference, but its present state incorporates subsequent maintenance and intervention. Separate the 1860s specification from current console, action, tuning, and tonal state. Builder documentation and parish/organist records are preferable to generic stoplist summaries.
* **Notre-Dame de Paris (1868–69; major subsequent work):** the organ survived the 2019 fire, but the restoration campaign and reopening in 2024 make “the Cavaillé-Coll sound” especially state-dependent. The 1868 instrument's disposition is not identical to the restored 21st-century instrument; specify surviving historic pipework, later additions and modern intervention before using recordings as reference.
* **La Madeleine / Saint-Ouen / Rouen:** useful contrasting projects; each has a distinct disposition, acoustic and intervention history. A named builder plus date is necessary, not sufficient, for a tonal claim.

Modern scholarly framing: Stephen Bicknell's discussion of the four fonds (linked in `04-voicing-and-scaling.md`) emphasizes a family of 8′ foundations—Montre, Flûte harmonique, Bourdon, string—whose blend is a system, not a single stop spectrum. Bicknell's interpretation should be tested against each surviving instrument's actual scales, wind, pipework and restoration record. A harmonic flute is an architectural design (overlength body and harmonic hole) with a pitch/timbre mechanism; it is not an EQ preset.

**Profile proposal — Cavaillé-Coll project-specific symphonic instrument.** Define a dated project (e.g., a stated historical state at Saint-Sulpice) with separate Grand-Orgue/Récit/Pédale, wind zones, expressive shutters and action latency. Foundation ranks must retain distinct scale, speech and power curves. Reeds, harmonic flutes and strings need individual recordings/models and chest pressures from project evidence. Offer a *documented present restoration state* as a separate profile, never silently merging it with the original specification.

## 7. Iberian traditions: divided stops, horizontal reeds, and regional diversity

“Spanish organ” is too broad to be a single profile. The Iberian corpus includes regional and chronological variation across Spain and Portugal, with divided registers, short compass, cadereta and horizontal reeds prominent in many surviving instruments. The divided stop is a console/chest fact with direct musical consequences: a bass/treble split lets two hands deploy different stops without assuming a modern full-length keyboard.

**Sources and scans:** Praetorius does not cover the later Iberian tradition comprehensively. Useful primary evidence includes individual contracts, dispositions, organ fronts and restoration dossiers; modern surveys include the OrganArt Media [Historic Spanish Organs PDF](https://www.organartmedia.com/downloads/Historic_Spanish_organs.pdf) and the Santanyí registration study at [Sonus Paradisi](https://www.sonusparadisi.cz/en/blog/notes-about-historical-registration-on-the-santanyi-organ/). These are secondary guides; use their bibliographies to locate archival specifications and restoration records before asserting maker-level facts.

**Surviving/restored anchors.**

* **Santanyí, Mallorca:** a valuable instrument-specific sample/reference, but the current state and the historical state must be distinguished. Published registration notes explicitly warn that surviving directions describe local practice, not a universal Baroque code. Do not turn suggested registration into an immutable prohibition.
* **Torre de Santa María, Xàtiva; Covarrubias; Daroca; El Escorial and other Iberian instruments:** each offers a distinct regional case. Confirm original builder/date, compass, split point, surviving pipework, rebuilt action, modern blower/wind pressure, and reed restoration from instrument-specific reports.
* **Horizontal reeds (“en chamade” appearance):** placement is architectural and acoustical as well as visual; do not infer exact pressure or tonal function from the façade alone. The *Trompetería de batalla* may include several ranks and different pressure systems.

**Profile proposal — Iberian divided-register organ (named instrument required).** Store split point per stop, not merely per manual; model bass and treble stop control independently. Preserve short compass and historical pitch where documented. Represent Lleno/Címbala, Corneta and lengüetería as explicit rank compositions; do not assume mixtures and reeds are always combined or always segregated. Add horizontal reed radiation/directivity only when the instrument's placement and recording support it.

## 8. Italian instruments: ripieno as a player-assembled chorus

Italian Renaissance and Baroque organs often organize the principal chorus as separately controlled ranks—Principale, Ottava, Decimaquinta, Decimanona and higher ranks—rather than requiring a single compound mixture control. That is a structural distinction with consequences for registration and wind demand. The *Voce Umana/Fiffaro* is an undulating flue rank paired with a principal, not the northern short-resonator reed Vox Humana.

**Primary treatises and scans.**

* **Costanzo Antegnati, *L’arte organica* (Brescia, 1608):** a builder-authored source with organbuilding and registration advice. Digitized copies are discoverable via [Internet Archive](https://archive.org/search?query=%22L%27arte+organica%22+Antegnati) and [Google Books](https://books.google.com/books?q=Antegnati+%22L%27arte+organica%22). Verify scan edition, folio and translation; the 1608 text speaks from a specific Italian practice and should not be universalized.
* **Girolamo Diruta, *Il Transilvano* (1593/1609):** performance and registration evidence, not a construction specification. Search [Internet Archive](https://archive.org/search?query=Diruta+Transilvano) and [Biblioteca Italiana](https://www.bibliotecaitaliana.it/). Cite dialogue/part and folio in the original, not a modern reprint page alone.
* **Dom Bédos and Praetorius** provide comparison points, not substitutes for Italian primary sources.

The research note `30-stops-styles-registration.md` cites a modern account of the ripieno and Antegnati/Diruta; this deep dive strengthens the lead but leaves exact original folio verification outstanding. The safest sound-model conclusion is the architectural one: a rank-by-rank chorus assembled by the player, plus local mutations and undulating stops. Pipe scale, pressure and temperament need an instrument-specific file.

**Surviving/restored anchors.** Historic Italian organs at San Petronio (Bologna; Lorenzo da Prato, late 15th century, later work), the Antegnati organ at San Giuseppe (Brescia; surviving/restored fabric), and later instruments such as those at Pistoia or Venice offer distinct case studies. Do not call a present instrument “unaltered”: document rebuilds, added ranks, changed pitch, wind and action. Archival disposition plus conservation report is the minimum evidence bundle.

**Profile proposal — Italian ripieno, e.g. a named Antegnati-state instrument.** Model separately drawn ranks and non-fixed combinations; use local compass, split or pedal limitations where documented. Temperament and Voce Umana offset should be explicit. Keep the wind supply and principal rank scaling instrument-specific. Provide organist-authored ripieno recipes as registrations, not baked-in mixture spectra.

## 9. Cross-tradition audit: inherited claims to constrain

1. **“Baroque = low pressure, tracker, unnicked.”** False as a global rule. Silbermann evidence in `04` and `30` documents substantial pressure and wide mouths; Schnitger, Clicquot and Silbermann used varying degrees of nicking. Treat revival-era ideals as 20th-century interpretations, not period-wide facts.
2. **“The treatise tells us how the surviving organ sounds.”** It tells us what an author described or prescribed. An instrument's later rebuilding, changed pitch, wind supply, room and tuning can be decisive.
3. **“A scale number uniquely determines tone.”** It does not. Scale tables need pitch convention, internal/external diameter, material, mouth, cut-up, toe, flueway, pressure and regulation.
4. **“Original pressure equals current pressure.”** Often unsafe: modern blowers, regulators and restorations can change operating conditions. Preserve original measurement and current measured state separately.
5. **“Registration directions are universal rules.”** They are tied to local disposition, tuning, compass, liturgy and room. Record source and scope.
6. **“One national sound profile is historically accurate.”** A profile should be a bounded, inspectable instrument/state or a clearly labeled hypothesis. Avoid marketing names that bundle unrelated mechanisms.

## 10. Recommended Schwellwerk historical-data model

Every imported or authored historical profile should carry:

* `instrument_id`, builder, location, build dates and state date;
* evidence class and source locator (scan URL, edition, volume, printed page/folio/plate, image number);
* original value + original unit + conversion method + uncertainty;
* measurement target (chest, regulator, foot, pipe dimension, compass note, etc.);
* surviving-original / rebuilt / restored / conjectural flags, with intervention date;
* rank and stop identities separated, with pitch, compass, breaks, split points, action, chest, wind zone, enclosure and tremulant;
* provenance and confidence for every inferred field; no inferred value should appear indistinguishable from a measured one.

For synthesis, use layered profiles: (A) documented instrument data; (B) explicit restoration/current-state variant; (C) interpolation for missing pipe data; (D) user-edited voicing. A missing historical value is not permission to fabricate a national-style default.

## Open research gaps

* This draft provides stable catalog/search links and selected scan portals, but not verified page-image URLs for every treatise. Before product use, resolve exact edition, printed page/folio, and image number for all numerical claims—especially Bédos table readings, Töpfer Normalmensur, Audsley mouth/nick dimensions, Adlung action/wind passages, and Antegnati/Diruta registrations.
* Need instrument-specific conservation reports and current measurements for each proposed Cavaillé-Coll, Iberian and Italian anchor. Public stoplists alone cannot establish original wind pressure, scales, or what is original versus replacement.
* Need explicit primary-source collation for Iberian contracts and Italian rank dimensions; present citations are discovery leads, not a complete archival dossier.
* Need reliable documentation of old unit standards by locality/date. The conversion table above is for transparent modern arithmetic, not a claim that every historical “pouce,” “foot,” or pressure-inch had one value.
* Recordings are not direct evidence of original sound when they use modern tuning, altered wind, restoration work, a changed room, or close microphone placement. Log recording state and chain.

## Further source portals

* BnF Gallica (French printed books and plates): https://gallica.bnf.fr/
* Bayerische Staatsbibliothek digitized holdings: https://www.digitale-sammlungen.de/
* Internet Archive full scans: https://archive.org/
* Duke University Praetorius project: https://library.duke.edu/rubenstein/scriptorium/praetorius/
* The Diapason, Silbermann studies (McNeil): https://www.thediapason.com/content/sound-gottfried-silbermann-part-1 ; https://thediapason.com/content/sound-gottfried-silbermann-part-2
* Dom Bédos scale compilation (secondary transcription): https://blairbatty.ca/tonal/french/dom-bedoes-scales.pdf
* Audsley transcription (secondary transcription): https://www.craftsmanpipeorgans.com/library/audsley-art-of-organ-building-1905/39-art-of-voicing/
* Cavaillé-Coll four fonds (modern scholarship): https://www.stephenbicknell.org/3.6.03.php
* Historic Spanish organs (modern survey): https://www.organartmedia.com/downloads/Historic_Spanish_organs.pdf

## Source-reading addendum (direct scan/OCR verification)

The entries below were checked against Internet Archive's item metadata and downloaded OCR (`*_djvu.txt`), not merely against title/catalog search results. OCR is a finding aid, not a diplomatic transcription: long-s and ligatures, numerals, tables and column order are particularly error-prone. In citations use printed page/section and the scan image locator; do not cite an OCR token as if it were an exact reading where the image is needed to disambiguate.

### Adlung, *Musica mechanica organoedi* (1768): treatise text, unit warning and wind measurement

Direct scans/OCR:

* [Vol. I, BSB/Internet Archive item 10622187bsb — PDF](https://archive.org/download/10622187bsb/10622187bsb.pdf) · [OCR text](https://archive.org/download/10622187bsb/10622187bsb_djvu.txt) · [page-image viewer](https://archive.org/details/10622187bsb)
* [Vol. II, item 10622188bsb — PDF](https://archive.org/download/10622188bsb/10622188bsb.pdf) · [OCR text](https://archive.org/download/10622188bsb/10622188bsb_djvu.txt) · [viewer](https://archive.org/details/10622188bsb)

The volume-I contents place “Von der Windlade” (chapter 3), “Von den Bälgen und Windführungen” (chapter 5), “Von den Registern” (chapter 8), and “Von der Windprobe und andern Instrumenten eines Organisten” (chapter 17) in distinct sections. This is useful: Adlung does not collapse chest construction, bellows, stop names and measurement into one recipe.

In the scan's chapter 17, §441–442 (vol. II, printed pp. 357–358 in this digitization; the title/leaf and image sequence should be checked in viewer), Adlung instructs that a water-filled wind gauge be connected to a suitable hole in the wind channel. He says pressure should be checked for adequacy and equality by testing each bellows individually, and expressly says the required wind depends on pipework and church size. The OCR reports his scale of approximately 60 divisions over 6 Zoll and gives examples: 15°/20° as weak, 30° as passable, 35° or 40° as best; the old word *Grad* here means gauge divisions, not degrees of angle or temperature. OCR around the examples is imperfect, so the scan image must govern any exact quotation.

Most important for unit handling, Adlung's §38 discussion of the wind gauge says the measure is graduated in **four Weimar inches** (OCR: “4 Zoll Weimariſches Maaß”) and separately describes local “Rheinländische” measures in another context. This is direct evidence against converting every historical German Zoll with a single modern inch factor. A “35°” reading on that instrument is a fraction of its water-column scale; to turn it into millimetres or pascals one needs the gauge's actual calibration/scale length and zero, not the number 35 alone. Accordingly, do **not** convert Adlung's 35° to 35 mm H₂O.

Other passages in vol. I describe wind leakage, bellows weights and variation between organs; they are practical witness, not evidence that all German organs used the same pressure. These verified distinctions support the addendum's caution while leaving precise facsimile quotation of the pressure paragraph dependent on visual OCR correction.

### Praetorius, *Syntagma musicum* II (1619): full scan verified; disposition data need plate-by-plate citation

Direct item: [1615 volume-I scan](https://archive.org/details/syntagmamusicume00prae) is **not** the organ atlas. The correct 1619 part-II item is [Internet Archive item `SyntagmaMusicumBd.21619`](https://archive.org/details/SyntagmaMusicumBd.21619); its directly downloaded [PDF](https://archive.org/download/SyntagmaMusicumBd.21619/PraetoriusSyntagmaMusicumB2.pdf) and [OCR](https://archive.org/download/SyntagmaMusicumBd.21619/PraetoriusSyntagmaMusicumB2_djvu.txt) were read. A 1949 edited/translated reprint also exists at [item `syntagmamusicumv0000prae`](https://archive.org/details/syntagmamusicumv0000prae); it is not the 1619 original.

Correction to the earlier source note: `syntagmamusicume00prae` is a 1615 scan of the first part and must not be cited as the source of *De organographia*'s 1619 organ plates. The 1619 item identifier above is the correct target. The OCR has printed page numbers, enabling the following page-located readings in the original scan:

* **Printed pp. 97–101, chapters VI–VII:** Praetorius quotes the Halberstadt inscription: “Anno Domini M. CCC. LXI. Compfetum in Vigilia Matthæi Apostoli, per manus Nicolai Fabri Sacerdotis. Anno Domini M. CCCC. XCV. renovatum … per manus Gregorij Kleng.” In modern numbering: completed in 1361 and renovated in 1495. These are the dates recorded on the instrument as reported by Praetorius, not proof that all of the 1619 pipework was from 1361.
* **Printed pp. 97–100:** Praetorius describes four keyboards: two upper “Discant” manuals, a lower bass keyboard used by hand or perhaps knees in lieu of pedal, and a foot pedal. He describes the uppermost and lowest keyboards as used for the full ensemble with front Principals and rear Mixture (*Hindersatz*); the two middle keyboards allow separate Principal playing. He reports ranks of 32, 43 and 36 pipes per note in the treble Hindersatz and 16, 20 and 24 in the bass Hindersatz. These are his account of the historical instrument's arrangement, not a modern stoplist in contemporary pitch notation.
* **Printed pp. 101–103, chapters VIII–IX:** he says the largest front pipe was 16½ Ellen in body length (excluding its pointed foot), and gives the circumferential measure as 7¼ “viertel einer Ellen” (the OCR needs visual verification for the fraction). He equates the pipe's tone to 32-foot, then discusses old pitch as considerably higher than his contemporary choir pitch. Preserve the source's *Ellen* and reported tonal equivalence; do not convert the pipe length into modern feet without identifying the local ell and distinguishing total/body/speaking length.
* **Printed pp. 103–104:** Praetorius reports 20 small bellows at Halberstadt and 24 at Magdeburg, worked in pairs by treaders; he contrasts this with later expectations of regulated bellows. His passage questions how an unstable wind could have supported tuning, then reasons that the ancient instrument was principally used for plainchant and that each key's mixture was tuned internally. This is contemporary interpretation, not a measured pressure trace.
* **Printed pp. 105–108:** he records a 26-stop Torgau disposition and lists Halberstadt Martinikirche separately. These should not be conflated with the Halberstadt Cathedral instrument in chapters VI–IX.

This is now direct primary-source evidence for the Halberstadt's reported layout, keyed divisions, mixture structure, bellows count and changing state. It does **not** prove the modern received idea of a coherent medieval sound. Praetorius himself presents a sixteenth-century renovation inscription, reports high pitch, and interprets the early tonal system through his own early-17th-century understanding. The older assertion that Praetorius provides no wind evidence is therefore too strong: he provides bellows count and operation, but no numerical pressure.

### Antegnati, *L’arte organica* (1608): direct OCR confirms rank-by-rank ripieno and fiffaro use

Direct scan: [Internet Archive item `arte-organica` — original scan and files](https://archive.org/details/arte-organica); [PDF](https://archive.org/download/arte-organica/Arte_organica.pdf); [OCR](https://archive.org/download/arte-organica/Arte_organica_djvu.txt). The digitized text identifies the 1608 Brescia *L’Arte Organica*; the item's scan should be consulted for original folio/image because the small OCR file suppresses reliable page boundaries.

Under “Modo di registrar li Organi, cioè di comporre li registri,” Antegnati introduces a disposition “del Duomo” and lists separate controls including Principale, Ottava, Quinta decima, Decima nona, Vig[e]sima seconda, Vig[e]sima sesta, Vig[e]sima nona and Trig[e]sima terza, alongside Flauto ranks. The OCR then gives a recommended ripieno combination: Principale primo, Ottava, Quinta decima, Decima nona, Vig[e]sima seconda, Vig[e]sima sesta and Trig[e]sima terza, leaving out the second Principal and other ranks. Asked why not draw all ranks that are “accordati,” the speaker answers that the ripieno is more “vivace, & spiritoso” and gentler in harmony if some are omitted. This is clear primary evidence that the player-assembled Italian ripieno was selective—not simply every available rank at once.

Later in the same registration section Antegnati says the *fiffaro*—which some call *registro de voci humane*—is to be played with the Principal alone, slowly and legato; combining another stop makes the whole sound seem out of tune. The passage explicitly disambiguates this Italian undulating flue stop from a short-resonator reed Vox Humana. These are local prescriptions for the instrument/practice Antegnati is discussing, not universal bans on mixing or a general acoustic law.

**Schwellwerk implication (verified):** encode Italian ripieno as selectable independent ranks and preserve composer/source recipes as combinations; allow omitted ranks. Represent Fiffaro as its own flue rank with a pitch offset and slow-beating behavior, paired by default with Principale in an Antegnati-inspired registration template.

### Töpfer and Normalmensur: primary-source correction

The readily retrievable Internet Archive scan [Töpfer, *Die Orgel* (1843), item `10599616bsb`](https://archive.org/details/10599616bsb) was read by OCR. It has a section “Von der Mensur der Labialstimmen” and discusses a Normalmensur and deriving other scales from it; however, it is **not** itself proof of the later-circulated exact 155.5 mm reference unless that value is read from the relevant original table and its units are established. OCR on the table is too garbled to validate the exact diameter figures.

The scan also gives a relevant explicit unit warning (vol. I, printed p. 79 in the OCR sequence): it distinguishes Rhenish *Schuh/Fuß* and *Zoll* and says calculations use “geometrische” measure for decimal convenience. Thus the 155.5 mm value in `04-voicing-and-scaling.md` should remain labeled as a modernized reference pending a pinpoint citation to a named Töpfer edition/table, not silently be presented as an unqualified primary measurement. The mathematical ratio 2^(3/4) follows from the stipulated halving over 16 semitones; it does not authenticate the underlying 155.5 mm value.

### Audsley: direct 1905 scan identified; relevant cited “Audsley” webpage is secondary transcription

Internet Archive identifies an original 1905 volume-I scan as [`gri_33125010939367`](https://archive.org/details/gri_33125010939367); direct [PDF](https://archive.org/download/gri_33125010939367/gri_33125010939367.pdf) and [OCR](https://archive.org/download/gri_33125010939367/gri_33125010939367_djvu.txt) are available. The separately cataloged item [`artoforganbuildi00auds`](https://archive.org/details/artoforganbuildi00auds) has restricted file access (HTTP 401 to OCR in this retrieval), so use the public volume-I scan where relevant.

The volume-I OCR was read and includes Audsley's discussion of Cavaillé-Coll's method of overcoming treble weakness: he describes increased wind pressure as one of several approaches and says Cavaillé-Coll applied it at Saint-Denis in 1841; his quoted report says divided reservoirs and pressures allow separation between bass/treble and labial/reed pipework. This directly supports the principle that pressure zones are instrument-specific and that “one organ pressure” is an oversimplification. It does **not** verify the mouth fractions or nick-count figures attributed to Audsley in the earlier note, which concern *The Art of Voicing* (vol. II); those figures remain to be checked against that volume's page images.

The exact scan link for volume I is evidence of edition and availability, but no page-level citation to Audsley's volume-II mouth/nicking table is supplied here. Keep those measurements provisional rather than treating the search result or the Craftsman transcription as primary evidence.

### Bédos: locate relevant later reprint, but do not mistake it for the 1766–78 original

Internet Archive search found Hamel's *Nouveau manuel complet du facteur d’orgues* (1849), item [`bub_gb_61sDXGrAtpEC`](https://archive.org/details/bub_gb_61sDXGrAtpEC), whose title explicitly says it contains Dom Bédos's organ and later progress. Direct [PDF](https://archive.org/download/bub_gb_61sDXGrAtpEC/bub_gb_61sDXGrAtpEC.pdf) and [OCR](https://archive.org/download/bub_gb_61sDXGrAtpEC/bub_gb_61sDXGrAtpEC_djvu.txt) are available, but its short OCR does not furnish a reliable transcription of Bédos's original tables. It is a 19th-century derivative and cannot authenticate an 18th-century measurement without collation.

Gallica requests to the candidate ARK/search endpoints returned Cloudflare HTTP 403 in this research environment. Consequently the earlier Gallica ARK is not claimed here as a successfully read scan or verified item-level stable link. The exact original Bédos page/plate links and the often-repeated converted Principal diameters remain unresolved; no new exact value is promoted to primary-source fact.

### Bédos-informed modern builds: a useful control case, not historical survival

The Sonus Paradisi page [Dom Bédos Organ Model](https://www.sonusparadisi.cz/en/organs/france/dom-bedos-organ-model.html) was read directly. It identifies its source instrument as a **new 2007 organ by Bartolomeo Formentelli at San Domenico, Rieti**, explicitly saying it is “in no way a replica of any Dom Bédos instrument”; rather, it follows selected instructions in Bédos and Roubo. The page describes a five-manual, 32′ Montre instrument, 415 Hz, “meantone after Formentelli and Jourdan,” with 3-second reverberation and a stated specification. These are useful, checkable properties of the modern Rieti organ/sample set, but they are not direct measurements or sound of an 18th-century Bédos instrument. Its own text says the expressive chiff and near-instability of the flue voicing may reflect both period ideas and Formentelli's own choices. This is a welcome acknowledgment against simple attribution.

The page also points to the actual Dom Bédos-built organ at Sainte-Croix, Bordeaux. A “Dom Bédos” sample/profile should therefore distinguish at least: (1) historical Bordeaux instrument/state, (2) Rieti 2007 Formentelli interpretation, and (3) any synthetic reconstruction from treatise drawings. Do not use Rieti's 415 Hz, five-manual disposition, 32′ case or individual voicing as Bédos's universal specification.

**Link:** [Rieti modern organ / sample-set maker documentation](https://www.sonusparadisi.cz/en/organs/france/dom-bedos-organ-model.html). The evidence here is a builder/sample-set maker's instrument description, not an independent conservation report.

### Cavaillé-Coll and instrument-state evidence: McNeil's scholarly collation read directly

Michael McNeil, “The Sound of Gottfried Silbermann, Part 1,” was read directly at [The Diapason](https://www.thediapason.com/content/sound-gottfried-silbermann-part-1). It is modern scholarship synthesizing Greß's measurements, not a primary source. It explicitly warns that older organs have been revoiced, repitched, retuned and had wind pressures changed during restorations, sometimes repeatedly. McNeil's note 14 says Freiberg's **85 mm shown in his figures is the current pressure**, while Greß reports **97 mm original**; this is direct example of why a single pressure label cannot be applied across states. The paper states Marmoutier is 69 mm, Rötha 76 mm and Freiberg historically 97 mm manuals/109 mm pedal (citing Greß, *Die Orgeln Gottfried Silbermanns*, p. 36); the article's source is explicit enough to preserve original mm values, though a profile must cite Greß itself for primary instrument documentation.

The article additionally reports Andreas Silbermann Marmoutier 4′ Prestant tenor G: 0.7 mm flueway, no ears, alternating fine/deep nicks; it contrasts a modern neo-Baroque example at 0.27 mm. This is a specific pipe comparison, not a universal “French vs German” dimension. Its notes give a reconstructed demonstration pipe's detailed dimensions; that pipe is a Fisk recreation, **not** surviving Silbermann fabric.

The Notre-Dame institutional page was blocked (HTTP 403) during direct fetch. This file therefore retains the restoration distinction as a caution but does not claim verification of specific post-2019 pipework percentages or intervention details. Use the organ's official restoration dossier and builder documentation before making such claims.

### Iberian restoration/registration evidence: Santanyí text read; scope and contradictions

The [Sonus Paradisi Santanyí article](https://www.sonusparadisi.cz/en/blog/notes-about-historical-registration-on-the-santanyi-organ/) was read in full. It states its registration suggestions are drawn from historical sources unless marked “presumably/probably,” but also cautions that these are not universal rules, that Iberian organs were expected to be unique, and that directions are often basic or instrument-specific. It supplies a three-manual “original specification” and says the Echo was omitted at the present location and eventually destroyed; pedal is listed as eight notes with 16′ Contras “always on” and Bombarda 16′. The author explicitly attributes the echo information to Martin Doering and names Gerhard Grenzing as restorer. These are valuable leads and should be cited as the author's compilation, not as a restoration report or a direct archival transcription.

Its disposition shows exact split/manual evidence: Orgue Major Octava is listed as divided 4′ bass and treble ranks (treble includes a 4′/4′/8′ composition in the article's notation); the Nasards and reeds differ between hands; the 10-rank Corneta Magna is treble-only. In the author's account, *Ple* is a compound mixture and is not to be combined with reeds in the cited registrations; the author notes the exceptional size of Santanyí's Ple and uncertainty about appropriate combinations. This corrects the temptation to assert “Iberian organs never mix Ple and reeds”: it is an instrument-specific recommendation, and the same author says historical direction is heterogeneous.

The same article says Santanyí's original Echo has not survived in the current location. Therefore a present sample set with only two manuals cannot be described as a complete reproduction of the original three-manual disposition. The instrument is an 18th-century state with additions and historical evolution, and earlier music performed on it should not be assumed to have been registered as on the composers' earlier instruments.

The sample-set maker's [Santanyí instrument page](https://www.sonusparadisi.cz/en/organs/spain/santanyi.html) gives a specific alteration chronology and makes an important distinction between historic organ and virtual convenience:

* Jordi Bosch built the organ in 1762 for Santo Domingo, Palma; it was moved to Santanyí after the Dominican house was abolished in 1837, and Guillem Puig reassembled only part because the new church was smaller.
* It reports that the Cadireta was reinstalled in 1873, the great Corneta added in 1888, and 1957 work introduced pneumatic action and new stops.
* It reports Gerhard Grenzing's restoration in 1984–86 and links his account, [“The monumental organ of Jordi Bosch in Santanyi”](https://www.grenzing.com/pdf/Jordi_Bosch_ISO.pdf). The linked PDF is the restorer's report and is a much better source for intervention detail than the product-page summary; it should be read alongside, not replaced by, the sample-set maker's account.
* The sample-set documentation describes a two-manual 48-key organ and a Pedal with eight diatonic notes; it states the absent low C♯ was added digitally, the always-on 16′ Contres was given a virtual drawstop, and combination pistons were added digitally. These are sample-set modifications, not historical physical features.
* The maker reports the 25-rank Ple has 1,104 pipes and a separate windchest, with each note fed by a 2.5 m conduit; it describes nine ranks of horizontal trumpets and radial trumpet placement. These are secondary technical claims, attributed to the sample-set maker; verify against Grenzing's restoration report before using as measured geometry.

This source resolves a factual ambiguity in the earlier draft: “original specification” is not the same thing as the organ currently recorded. The original three-manual claim is described as inferred from a 1932 report and is explicitly called confused by the sample-set maker; the surviving/recorded two-manual configuration has a documented sequence of partial reassembly and interventions. An instrument schema should encode the known 1762, 19th-century, 1957, 1984–86, and sample-set states separately, with uncertainty on the missing Echo.

### Isnard, Saint-Maximin: surviving fabric is not synonymous with untouched sound

The [Sonus Paradisi St-Maximin documentation](https://www.sonusparadisi.cz/en/organs/france/st-maximin-france.html) was read directly. It identifies the instrument as Jean-Esprit Isnard and nephew Joseph's work of 1772–75, and reports that it survived the Revolution and the 19th-century modernization wave unusually well. But it also gives a concrete limit: the original wooden bass-octave Bourdon pipes are now display-only; metal Bourdon pipes replaced them “during the last reconstruction.” The page dates the last overhaul to Yves Chabourdin, 1986–91. Thus “original material preserved in its entirety” in the same page is qualified by the explicit Bourdon replacement and cannot be read literally without checking the referenced 2000 monograph and conservation records.

The product page provides both a sample-set “Original Version ODF” and an “Extended Version ODF.” The extended version changes the Positif Flûte 4′ back to what the site says the 1772 contract specified, and modifies Fourniture composition; it also adds intramanual couplers. This is unusually useful provenance disclosure: the recording's default/current stop layout and reconstructed-contract option are not identical. The page says St-Maximin tuning is a proprietary modified fifth-comma meantone chart and that digital correction was applied to some flue pipes. This is evidence about this sample-set implementation, not necessarily about the restoration's physical state.

**Profile proposal:** St-Maximin should be represented with at least (a) post-1986 sampled state, with its recorded voicing/tuning and replacement wood-bass Bourdon; (b) contract-based expanded reconstruction, with each disputed rank flagged conjectural; and (c) optional sample-set DSP corrections documented separately. Do not call the extended configuration the restored original without consulting the contract and restoration file.

## Verification status after direct reading

**Now directly checked:** Adlung 1768 scan/OCR (both volumes); Antegnati 1608 scan/OCR; Praetorius 1619 scan/OCR including Halberstadt chapters VI–IX and page-numbered passages; Töpfer 1843 scan/OCR and unit distinction; Audsley volume-I scan/OCR; McNeil's Silbermann/restoration-state discussion; full Santanyí registration article.

**Additional instrument records now checked:** Sonus Paradisi's full Santanyí history/specification/sample-set disclosure; its St-Maximin instrument page, including replacement wood Bourdon and original-versus-extended ODF distinctions; and the Rieti 2007 Bédos-informed modern-build page, which explicitly denies that the instrument is a replica.

**Still not closed:** exact original Bédos plate/table page; exact Töpfer table cell for 155.5 mm; Audsley's vol.-II mouth/nicking values; visual verification of Praetorius OCR's disputed fraction and plate/table mapping; Grenzing's Santanyí PDF is linked by the instrument page but a direct HTTP request returned 403, so its contents have not been collated here; Cavaillé-Coll official restoration dossiers; and conservation records for Italian anchor instruments beyond the primary Antegnati text. These are explicitly not silently treated as “verified findings.”
