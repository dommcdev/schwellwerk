# Primary source recovery

## First look: the missing Koenig paper

[Full paper from Sorbonne HAL](https://hal.sorbonne-universite.fr/hal-05767150v1/document)
· [Findings and figure guide](koenig.md) · [Measurements and scripts](../deep-dives/koenig/README.md).
This is the companion to the numerical dataset. Start with Figures 1–3 for
probe placement and event timing, then Figures 9–13 for the model comparison.
The 22 pipes were tested individually with 40 repetitions each. This makes
it a valuable single-pipe baseline, not a validation of coupled chord behavior.

## Digital-only follow-up

Carlsson: author request sent by the project owner (awaiting response); exhaustive five-route digital archive hunt found no public scan online — see [updated Carlsson notes](digital/carlsson.md) and [detailed hunt logs](digital/carlsson-hunt/).
For the other three missing works see [free digital routes and related readings](digital/alternatives.md).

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

**Exact full text still unverified:** [Carlsson](digital/carlsson.md),
[Pitsch](digital/pitsch.md), [Nolle & Finch](digital/nolle.md) and
[Nederveen & Dalmont](digital/walls.md). These logs describe searches, not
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

Twelve PDFs plus six supporting documents in `related/` are under `~/Downloads/Schwellwerk/primary-sources/` outside Git.
Paths in the original search notes under `recovery/downloads/` refer to the
same topic folders on Pikachu. From the local PDF directory run
`sha256sum -c ~/dev/projects/schwellwerk/research/source-recovery/SHA256SUMS`.

- [Koenig wind study](koenig.md) and [IBP Mitteilung 444](pitsch.md).
- [Five transient and jet studies](flue.md), including Verge's thesis and
  two Castellengo papers. Recorder studies are comparative evidence.
- [The DAGA 2004 enclosure paper](enclosure.md) and the [2008 article](digital/braasch.md).
- [Miklós et al. on reed vibration](digital/reed.md).
- [DAFx 2022 and SMC 2005](synthesis.md): reed modeling and independent
  component analysis. Numerical simulations are not measurements of real pipes.
