# DOI 10.1016/S0022-460X(03)00643-6: public full-text search

## Exact work identification

The DOI identifies C. J. Nederveen and J.-P. Dalmont, “Pitch and level changes in organ pipes due to wall resonances,” *Journal of Sound and Vibration* 271 (2004), 227–239, published 22 March 2004. Publisher record identifies it as a research article, gives title, authors, journal, date, volume/pages and DOI; the abstract concerns wall-resonance interaction in a thin-walled metal organ pipe.

- Publisher article page (metadata and abstract, no open full text; offers institutional access or purchase): https://www.sciencedirect.com/science/article/abs/pii/S0022460X03006436
- Publisher full-text route (access restricted): https://www.sciencedirect.com/science/article/pii/S0022460X03006436
- DOI resolver: https://doi.org/10.1016/S0022-460X(03)00643-6

## Public-source searches and findings

Searches used direct web queries for the DOI, exact title, title + PDF, HAL, Le Mans, theses.fr, TU Delft, Dutch repositories, Nederveen/Dalmont author copies, and conference proceedings.

- DOI exact-phrase query: returned the ScienceDirect record above. No public full text surfaced.
- HAL / Le Mans queries: no record or full text for this article surfaced. HAL results were unrelated Dalmont publications. Le Mans institutional material located discusses the general research group, not this article.
- Dutch repository query: TU Delft result for Nederveen’s 1969 dissertation *Acoustical Aspects of Woodwind Instruments*, not this DOI article. The public thesis is https://repository.tudelft.nl/record/uuid:01b56232-d1c8-4394-902d-e5e51b9ec223 (file https://repository.tudelft.nl/file/File_93634b71-ef90-4077-bbcb-57bf56007471); it is bibliographically and temporally distinct.
- Author-copy queries: no publicly hosted copy by either author found.
- Proceedings query: no proceedings version of this exact work found. Search surfaced the 2006 French Acoustics Congress paper by Nief, Dalmont, Gautier and Gilbert, “Influence des vibrations de parois d’un tuyau sur son impédance d’entrée: Application aux instruments à vent,” *Actes du 8ème Congrès Français d’Acoustique*, Tours (2006), cited in a later AIP article’s references. Different authors/title, later date, and no evidence of equivalence; not treated as the requested article.
- Related but distinct public works: Whitehouse’s 2003 Open University thesis on wall vibrations in lip-reed instruments (https://oro.open.ac.uk/44493/1/james_whitehouse_thesis.pdf); and Nief et al.’s 2008 JASA paper on a simplified reed instrument (https://pubs.aip.org/asa/jasa/article/124/2/1320/841549/Influence-of-wall-vibrations-on-the-behavior-of-a). Neither is the DOI article or an equivalent report.
- Bibliographic cross-check: Rucz’s 2015 doctoral thesis lists the DOI article as a separate 2004 journal publication, pages 227–239: http://www.hit.bme.hu/~rucz/pub/Rucz_-_PhD_Thesis.pdf. This confirms identity but is not a copy of it.

## Recovered full text (December 2026 — author fulfillment via ResearchGate)

The complete **13-page published article** (*Journal of Sound and Vibration* 271 (2004) 227–239, DOI `10.1016/S0022-460X(03)00643-6`, 211,589 bytes) was received from J.-P. Dalmont via ResearchGate and archived at `~/Downloads/Schwellwerk/sources/Nederveen-Dalmont-2004-JSV-Wall-Resonances.pdf` (SHA-256 `e95c8661757cac8647643bb987222136007ea993038718a98380b0f787ce6c9d`).

### Verified experimental findings

- **Test specimen:** One thin-walled metal organ flue pipe lent by Judit Angster (Fraunhofer IBP): length `L = 600 mm`, mean radius `r = 23 mm`, wall thickness `h = 0.5 mm`, with a **slightly elliptical cross-section** (rest semiaxes `a = 24 mm`, `b = 22 mm`).
- **Blowing pressure range:** Threshold `~0.3 kPa`, steady sound `~1.5 kPa`, overblowing `~4 kPa` (note: unusually high compared to typical organ chest wind, ~0.7–1.0 kPa, used to sweep pitch across the wall mode; temperature/hot air was also used to sweep air resonance).
- **Near-coincidence condition:** Stable air fundamental at `259.7 Hz`; shaker-measured `n = 2` ovalizing wall mode at `259.5 Hz` (`Q ≈ 60`). Grasping the pipe with the hand shifted the wall mode to `263 Hz`, dropped `Q` to `~12`, and reduced wall vibration amplitude by `13 dB` (maximum free-end wall amplitude `20 μm`).
- **Observed audible effects:** **Level changes of `6 dB`**, **frequency shifts of `20 cents`**, and **wolf-note-like mode splitting / beating** (Fig. 2: single peak at `259.7 Hz` vs. split double peak).
- **Coupling mechanism (Section 4):** Direct sound radiation from the pipe wall is negligible (≥25 dB below air radiation, citing Backus & Hundley). Instead, **slight cross-sectional ellipticity** (`a ≠ b`) produces a first-order area change `ΔS ≈ π(b − a)Δa` under internal acoustic pressure, coupling the air column to the `n = 2` shell resonance (`C2/C1 ≈ 0.002`, theoretical air `Q1 ≈ 120`, critical buckling pressure `pcr ≈ 57 kPa`). Increasing wall damping (`Q2 = 15`, Fig. 8) or stiffening the cross-section removes peak splitting.
- **Implication for Schwellwerk:** Do **not** generalize the 20-cent shift or 6 dB change into generic rank-wide pitch scatter or wall-radiation EQ. Wall coupling is a localized near-coincidence impedance perturbation specific to thin-walled non-circular pipes whose shell mode happens to land on an air mode.
