# Primary source recovery

## First look: the missing Koenig paper

[Full paper from Sorbonne HAL](https://hal.sorbonne-universite.fr/hal-05767150v1/document)
· [Findings and figure guide](koenig.md) · [Measurements and scripts](../deep-dives/koenig/README.md).
This is the companion to the numerical dataset. Start with Figures 1–3 for
probe placement and event timing, then Figures 9–13 for the model comparison.
The 22 pipes were tested individually with 40 repetitions each. This makes
it a valuable single-pipe baseline, not a validation of coupled chord behavior.

## Digital-only follow-up

**Pending author requests (submitted by project owner):**
- **Carlsson (2002):** ResearchGate request sent; exhaustive five-route digital hunt found no public scan online — see [updated Carlsson notes](digital/carlsson.md) and [detailed hunt logs](digital/carlsson-hunt/). Fallback contact: GOArt's Joel Speerstra (`joel.speerstra@hsm.gu.se`) or Chalmers Library digitization inquiry.

**Remaining digital routes (not yet requested):** see [free digital routes and related readings](digital/alternatives.md) (email Prof. Stephan Pitsch for Pitsch 2005; $0 electronic-only article ILL via Blume for Nolle & Finch 1992).

**Recovered:** [Braasch 2008, complete article from RPI](https://symphony.arch.rpi.edu/~braasj/.inside/.publications/Braasch2008JASA_PipeOrgan.pdf)
· [verification](digital/braasch.md). In Figs. 1–4, separate opening a box
from adding stops with the crescendo wheel. The Klais example's roughly
50 dB change near 2 kHz is for the latter, not the shutter attenuation.
The open–closed difference depends on band and measurement position.

**Recovered:** [Miklós et al., Academia.edu](https://www.academia.edu/18418667/Reed_vibration_in_lingual_organ_pipes_without_the_resonators).
The 11-page download on Pikachu contains DOI 10.1121/1.1534101, the experimental
sections, figures and final references. See the [measurement notes](digital/reed.md).
OpenAlex
and Semantic Scholar both point to the same [archived EPFL record](https://web.archive.org/web/20200626013118/https://infoscience.epfl.ch/record/80655).
Its Files tab has no link and the archive index yielded HTML only.
[Fraunhofer](https://publica.fraunhofer.de/handle/publica/204134) supplied
the abstract but its public ORIGINAL file list was empty.

**Recovered:** [Nederveen & Dalmont (2004)](digital/walls.md) (author ResearchGate fulfillment, complete 13-page JSV 271 article, DOI `10.1016/S0022-460X(03)00643-6`). Verifies the `6 dB` level change, `20 cents` pitch shift, and wolf-note mode splitting on one thin-walled slightly elliptical metal flue pipe (`L = 600 mm, r = 23 mm, h = 0.5 mm, a = 24 mm, b = 22 mm`) only when the `n = 2` shell mode (`259.5 Hz, Q ≈ 60`) nearly coincides with the air mode (`259.7 Hz`).

**Exact full text still unverified:** [Carlsson](digital/carlsson.md),
[Pitsch](digital/pitsch.md), and [Nolle & Finch](digital/nolle.md). These logs describe searches, not
proof of absence. Only electronic delivery is useful for this project.

## Original priority list and catalog references

The Blume links below are **individual WorldCat records**. All six showed
“Request Item through Interlibrary Loan” in St. Mary's worldwide view.
Carlsson's record listed nine libraries including University of North Texas;
Pitsch's listed ten including Stanford and Eastman. These are catalog
holdings, not confirmation that any specific copy is available to lend.
Blume's DOI resolver returned no direct full text for the four articles.
The separate “Access Online” link for Miklós led to a missing EPFL record
(legacy ID 80655); title search there also returned no results.

For off-campus
access, [sign in to Gateway or Canvas first](https://lib.stmarytx.edu/remote)
and open Blume in that browser. Search by title if identifier search fails.
If there is no immediate access, use **Request item through Interlibrary Loan**
on the record. See [Blume instructions](https://lib.stmarytx.edu/ILL) and
[research help](https://lib.stmarytx.edu/researchhelp) for unindexed titles.
No requests have been submitted.

| Priority | Exact work and retrieval route | Why it matters |
|---|---|---|
| 1 | Tobias Carlsson (2002), *On Dynamic Behaviour of Wind Systems for Pipe Organs*. [Blume ISBN 9172911271](https://stmarytx.on.worldcat.org/search/detail/49754149) · [Swedish record 8397417](https://libris.kb.se/k2vsxwbw578wwsk) · [request citation](carlsson.md) | Full-scale rig and Örgryte layout changes. Seek trunk dimensions, pressure traces and model errors. Catalogued in print. |
| 2 | Nolle & Finch (1992), *Starting transients of flue organ pipes in relation to pressure rise time*, JASA 91, 2190–2202. [DOI](https://doi.org/10.1121/1.403653) · [Blume](https://stmarytx.on.worldcat.org/search/detail/4630731095) | Test when pressure rise changes attack regime rather than just volume. |
| 3 | Stephan Pitsch (2005), *Entwicklung von neuartigen offenen Windsystemen für Kirchenorgeln*, Siegen, Logos Verlag. [Blume ISBN 9783832509217](https://stmarytx.on.worldcat.org/search/detail/76774186) · [citation and short report](pitsch.md) | Distinguish design rules for open wind supplies from observations on one layout. |
| 4 | Braasch (2008), *Acoustical measurements of expression devices in pipe organs*, JASA 123, 1683–1693. [DOI](https://doi.org/10.1121/1.2828062) · [Blume](https://stmarytx.on.worldcat.org/search/detail/264108432) | Recover frequency and position dependence behind the quoted attenuation ranges. |
| 5 | Miklós et al. (2003), *Reed vibration in lingual organ pipes without the resonators*, JASA 113, 1081–1091. [DOI](https://doi.org/10.1121/1.1534101) · [Blume](https://stmarytx.on.worldcat.org/search/detail/112257501) | Separate tongue behavior from resonator effects before fitting the reed model. |
| 6 | Nederveen & Dalmont (2004), *Pitch and level changes in organ pipes due to wall resonances*, JSV 271, 227–239. [Publisher](https://www.sciencedirect.com/science/article/pii/S0022460X03006436) · [Blume](https://stmarytx.on.worldcat.org/search/detail/4646784659) | Check the geometry and resonant conditions behind the reported pitch shifts. |

[Meyer & Wayne (1961)](https://doi.org/10.1121/1.1936597) is listed on
page 1652 only. Check whether a longer account exists before ordering what
may be just the meeting abstract. The [synthesis log](synthesis.md) also
records a lower-priority Hammond paper timeout.

## Acquired files

All **30 verified unique PDFs** are consolidated in `~/Downloads/Schwellwerk/sources/` outside Git (synced across machines).
From that directory run `sha256sum -c ~/dev/projects/schwellwerk/research/source-recovery/SHA256SUMS`.

| File | Work | Topic / Notes |
|---|---|---|
| `Angster-et-al-1999-DAGA-Winddruckaenderungen.pdf` | Angster, Pitsch, Zagyva & Miklós (DAGA 1999) | Wind-pressure changes on pipe sound (2 pp.) |
| `Angster-Pitsch-Miklos-2007-ISMA-Wind-System-Design.pdf` | Angster, Pitsch & Miklós (ISMA 2007) | Open wind-system measurements & chest regulator ([notes](digital/alternatives.md)) |
| `Angster-2020-Akustik-Journal-Fraunhofer-Orgelforschung.pdf` | Angster (Akustik Journal 03/2020) | Fraunhofer IBP organ research overview (76 pp.) |
| `Braasch-Ahrens-2000-Acustica-Free-Reed-Attack-Transients.pdf` | Braasch & Ahrens (Acustica 86, 2000) | Attack transients of free reeds vs. striking reed & diapason (9 pp.) |
| `Braasch-Schmidt-2004-DAGA-Expression-Devices.pdf` | Braasch & Schmidt (CFA/DAGA 2004) | Expression devices short paper ([notes](enclosure.md)) |
| `Braasch-2008-JASA-Expression-Devices.pdf` | Braasch (JASA 123, 2008) | Full 11-page swell-box & crescendo study ([notes](digital/braasch.md)) |
| `Canfield-Dafilou-Katz-2023-AES-Pipe-Organ-Auralization.pdf` | Canfield-Dafilou & Katz (AES 155, 2023) | Virtual source configurations for pipe organ auralization (10 pp.) |
| `Castellengo-1999-Acustica-Initial-Transients.pdf` | Castellengo (Acustica 85, 1999) | Initial transients in flute-like instruments ([notes](flue.md)) |
| `Castellengo-2004-ISMA-Pressure-Rise.pdf` | Castellengo (ISMA 2004) | Pressure rise and attack regimes ([notes](flue.md)) |
| `Chabassier-Auvray-2022-DAFx-Reed-Control-Parameters.pdf` | Chabassier & Auvray (DAFx 2022) | Reed physical-model control parameters ([notes](synthesis.md)) |
| `Dal-Moro-et-al-2022-CFA-Boite-Expressive.pdf` | Dal Moro, Villegas Curulla, Fabre et al. (CFA 2022) | Swell box pipe density & variable facade aperture (8 pp.) |
| `Dal-Moro-2023-PhD-Buffet-and-Swell-Box.pdf` | Priscila M. M. Dal Moro (PhD thesis, Sorbonne 2023) | Acoustic radiation of great organs: buffet & swell box (142 pp.) |
| `De-Lauro-et-al-2005-SMC-Organ-Pipe-ICA.pdf` | De Lauro et al. (SMC 2005) | Independent component analysis of organ pipes ([notes](synthesis.md)) |
| `Ernoult-et-al-2014-ISMA-Attack-Transients.pdf` | Ernoult, Fabre, Terrien & Vergez (ISMA 2014) | Attack transients in flute-like instruments ([notes](flue.md)) |
| `Fidom-2020-Making-Musicians-Think.pdf` | Hans Fidom (2020) | Organ design, wind & historical reconstruction (19 pp., cites Carlsson) |
| `Fischer-2014-PhD-Synchronisation-Orgelpfeifen.pdf` | J. L. Fischer (PhD thesis, Potsdam 2014) | Nonlinear coupling & synchronization of organ pipes (261 pp.) |
| `Giordano-Saenger-2023-FA-Air-Jet-Dynamics.pdf` | Giordano & Saenger (Forum Acusticum 2023) | Air jet dynamics in a flue instrument ([notes](flue.md)) |
| `Miklos-et-al-2003-JASA-Reed-Vibration-Without-Resonators.pdf` | Miklós, Angster, Pitsch & Rossing (JASA 113, 2003) | Bare reed vibration & pressure sweep ([notes](digital/reed.md)) |
| `Nederveen-Dalmont-2004-JSV-Wall-Resonances.pdf` | Nederveen & Dalmont (JSV 271, 2004) | Thin-walled elliptical pipe wall resonance & wolf-note splitting ([notes](digital/walls.md)) |
| `Pitsch-et-al-2004-IBP-444-Offene-Windsysteme.pdf` | Pitsch, Schaupp, Angster & Miklós (IBP 444, 2004) | Fraunhofer summary of open wind systems ([notes](pitsch.md)) |
| `Rioux-2001-PhD-Sound-Quality-Flue-Organ-Pipes.pdf` | Vincent Rioux (PhD thesis, Chalmers 2001) | Flue voicing & sound quality (210 pp.) |
| `Rucz-2015-PhD-Sound-Design-Organ-Pipes.pdf` | Péter Rucz (PhD thesis, BME 2015) | Organ pipe acoustics, wall vibration & reeds (176 pp.) |
| `Rucz-et-al-2023-FA-Wooden-Flue-Scaling.pdf` | Rucz, Esteve Fontestad, Angster & Miklós (FA 2023) | Wooden flue pipe scaling (8 pp.) |
| `Taylor-2016-EuroRegio-Blower-Reservoir-Flutter.pdf` | Alan J. Taylor (EuroRegio 2016) | Centrifugal blowers, reservoir resonance & flutter (8 pp., cites Carlsson) |
| `Thibault-2021-Inria-Wind-Instrument-Physical-Modeling.pdf` | Alexis Thibault (Inria report, 2021) | Passive time-domain wind-instrument physical modeling (62 pp.) |
| `Verge-1995-PhD-Aeroacoustics-Confined-Jets.pdf` | Marc-Pierre Verge (PhD thesis, TU Eindhoven 1995) | Aeroacoustics of confined jets (255 pp., [notes](flue.md)) |
| `Villegas-Curulla-et-al-2022-CFA-Multiple-Slit-Buffet.pdf` | Villegas Curulla, Dal Moro, Fabre & Katz (CFA 2022) | Radiation patterns of a multiple-slit organ buffet (8 pp.) |
| `Villegas-Curulla-Fabre-2022-CFA-Reservoir-Foot-Model.pdf` | Villegas Curulla & Fabre (CFA 2022) | Reservoir & pipe-foot time-domain simulation (8 pp.) |
| `Villegas-Curulla-et-al-2026-ActaAcustica-From-Bellows-to-Pipe-Foot.pdf` | Villegas Curulla et al. (Acta Acustica 2026) | Full Koenig flue wind-system measurements & lumped model ([notes](koenig.md)) |
| `Woolley-2006-PhD-Mechanical-Pipe-Organ-Actions.pdf` | Alan G. Woolley (PhD thesis, Edinburgh 2006) | Mechanical pipe organ actions, pallets & musical performance (372 pp.) |
