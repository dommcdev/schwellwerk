# Academic Research Landscape of Organ Acoustics & Open Datasets

## 1. Executive Summary

Over the past six decades, the scientific study of the pipe organ has evolved from hand-measured laboratory observations of single labial pipes into a mature, multidisciplinary European and transatlantic research ecosystem spanning aeroacoustics, finite-element and finite-difference vibroacoustics, nonlinear dynamical systems, digital waveguide synthesis, room acoustics, and digital-twin cultural heritage. For **Schwellwerk**, this literature is not merely historical background—it is an engineering blueprint containing the exact equations, empirical measurements, perceptual thresholds, and open datasets required to leapfrog sample-playback engines like Hauptwerk and GrandOrgue.

Five overarching conclusions emerge from mapping this research landscape:

1. **The Physics of Expression Lives in Transients, Wind, and Coupling—Not Steady-State Spectra.** Foundational experimental work at **LAM/IRCAM Paris** (Castellengo, Fabre, Ernoult), **TU Eindhoven** (Hirschberg, Verge), **KTH Stockholm** (Sundberg, Liljencrants), and **Chalmers/GOArt** (Carlsson) proved that the unmistakable "living" character of a real pipe organ arises from pressure-dependent jet formation during the attack (*chiff*), acoustic wave propagation and pressure droop inside wind trunks and pallet boxes, and time-varying micro-instabilities during chords. Static, fixed-pressure looped WAV playback erases almost all of this physics.
2. **Pipes Do Not Sound in Isolation.** The **University of Potsdam** group (Abel, Bergweiler, Fischer, Sawicki, Schöll) demonstrated mathematically and experimentally that adjacent flue pipes on a windchest aeroacoustically couple through their radiated near-fields, producing mutual frequency locking (*Mitnahme-Effekt*), nonlinear Arnold tongues, and unexpected amplitude attenuation via destructive phase locking. Realistic virtual ensemble synthesis must model near-field pipe-to-pipe coupling rather than summing linearly independent oscillators.
3. **Applied Organ-Building Science Has Bridged Theory and Voicing.** The long-standing collaboration between **Fraunhofer IBP Stuttgart** (Angster, Miklós) and **Budapest University of Technology and Economics (BME)** (Rucz, Augusztinovicz)—backed by a twenty-year sequence of EU projects (**EU CRAFT Wind Systems**, **DEMORGPIPE**, **INNOSOUND**, **REEDDESIGN**, and now Horizon Europe's **MusicSphere**)—has quantified tuning slots, chimney resonators, wooden non-circular duct wall losses, blown-open lingual reeds, and room-organ acoustic matching.
4. **Real-Time Synthesis Has Converged on Hybrid Physics + Automated Parameter Estimation.** Pure 3D Navier-Stokes or FDTD simulations (such as **University of Edinburgh's NESS** project under Bilbao and Campbell) remain too expensive for 500-pipe real-time polyphony, while classic 1D digital waveguides (**Stanford CCRMA**'s Smith, Cook, Scavone, Smyth; **Aalto**'s Välimäki; **QUB**'s van Walstijn) and multi-stage optimization / ML parameter estimators (Gabrielli et al.) show how to achieve real-time, perceptually faithful physical and hybrid synthesis.
5. **Open Datasets Are Fragmented but Newly Transforming.** Historically, clean open datasets of pipe organs were scarce compared to piano or orchestral corpora. However, combining **University of York's OpenAIR** and **RWTH Aachen's AIR** impulse responses, the newly released **Horizon Europe MusicSphere** Zenodo datasets (2025–2026 SOFA spatial RIRs and individual organ pipe recordings), Cambridge's multimodal **ORgAN** performance dataset, **Creative Commons GrandOrgue sample sets** (Bureå, Piteå, Jeux d'Orgues), and structured metadata catalogs (**OHS Pipe Organ Database**, **MODAVIS/OrgMap**) provides Schwellwerk with a comprehensive, legally clean R&D and validation suite.

---

## 2. Research Groups & Key Papers (Annotated Bibliography)

### 2.1 Fraunhofer IBP Stuttgart (Germany)

The **Fraunhofer Institute for Building Physics (IBP)** in Stuttgart—specifically its Department of Acoustics led for decades by **Dr. Judit Angster** and **Dr. András Miklós**, alongside collaborators **Stephan Pitsch**, **Péter Rucz**, and **Tamás Trommer**—is the world's premier applied research hub bridging academic organ acoustics with European craft organ builders. Uniquely, Fraunhofer IBP houses a modular **Research Pipe Organ** (built in collaboration with Orgelbau Mühleisen) equipped with interchangeable windchests, switchable traditional vs. electronically regulated open wind systems, and adjustable wind pressures and rise times.

* **Miklós, A., & Angster, J. (2000).** *"Properties of the sound of flue organ pipes."* *Acustica united with Acta Acustica*, 86, 611–622.
  * *Significance:* A comprehensive synthesis of experimental measurements on flue pipe sound generation, covering steady-state spectra, attack transients, edge-tone coupling, and pipe-wall radiation. Serves as a core empirical reference for flue-pipe spectral envelopes.
* **Angster, J., Pitsch, S., & Miklós, A. (2004).** *"Development of an innovative open wind system for pipe organs."* *Proceedings of CFA/DAGA 2004*, Strasbourg. ([PDF](https://www.conforg.fr/cfadaga2004/master_cd/cd1/articles/000589.pdf); related Fraunhofer bitstream: [Fraunhofer Publica](https://publica.fraunhofer.de/bitstreams/a5279bed-76e1-4333-ac24-27f4791b5ff2/download))
  * *Significance:* Quantifies why traditional "closed" weighted-bellows wind systems suffer from bellows top-plate oscillations and polyphonic pressure drops, and details mechanically and electrically regulated "open" wind systems using hot-wire anemometer measurements. Directly informs how Schwellwerk should parameterize historic (unstable/compliant) vs. modern (regulated) wind supplies.
* **Miklós, A., & Angster, J. (2007/2008).** *"Matching pipe organs to room acoustics."* *Physics Today* (Quick Study). ([AIP Physics Today](https://physicstoday.aip.org/quick-study/matching-pipe-organs-to-room-acoustics))
  * *Significance:* Explains the interplay between organ voicing, windchest placement, directivity, and reverberant church acoustics, summarizing findings from Fraunhofer's Research Organ and multi-church measurements.
* **Angster, J., Rucz, P., & Miklós, A. (2017).** *"Acoustics of organ pipes and future trends in the research."* *Acoustics Today*, 13(1), 10–18. ([Full PDF](https://acousticstoday.org/wp-content/uploads/2021/08/Acoustics-of-Organ-Pipes-and-Future-Trends-in-the-Research-Judit-Angster-1.pdf))
  * *Significance:* The single best modern review article covering both labial (flue) and lingual (reed) pipe physics, numerical simulation (FEM/BEM/CFD), reed tongue-shallot interaction, tuning slots, and the EU project lineage (*DEMORGPIPE*, *INNOSOUND*, *REEDDESIGN*). Essential reading for every Schwellwerk DSP engineer.
* **Rucz, P., Angster, J., & Miklós, A. (2021).** *"Experimental investigation of dynamic lingual organ pipes with blown open tongue."* *Journal of the Acoustical Society of America (JASA)*.
  * *Significance:* Examines high-dynamic, blown-open reed pipes—a critical but historically under-studied counterpoint to standard beating-reed models—revealing how tongue elasticity, curvature, and resonator coupling control dynamic range and harmonic brightness.

---

### 2.2 Budapest University of Technology and Economics — BME (Hungary)

Working in tight partnership with Fraunhofer IBP, the **Laboratory of Acoustics** (Department of Networked Systems and Services / Telecommunications) at **BME Budapest**—led by **Prof. Fülöp Augusztinovicz**, **Dr. Péter Rucz**, and **Dr. Péter Fiala**—has produced the deepest modern body of work on **numerical simulation and resonator optimization** for organ pipes (1D waveguide, 3D FEM/BEM, and coupled hybrid models).

* **Rucz, P. (2009).** *Determination of acoustic parameters of organ pipes by means of numerical techniques.* M.Sc. Thesis, BME Budapest (supervisors: F. Augusztinovicz, P. Fiala, J. Angster). ([Direct PDF](http://www.hit.bme.hu/~rucz/pub/Rucz_-_Masters_Thesis.pdf))
  * *Significance:* Validates FEM, BEM, and coupled FEM/BEM predictions of organ pipe input impedance and end corrections against physical measurements.
* **Rucz, P., Trommer, T., Angster, J., Miklós, A., & Augusztinovicz, F. (2013).** *"Sound design of chimney pipes by optimization of their resonators."* *JASA*, 133(1), 529–537. ([JASA Article](https://pubs.aip.org/asa/jasa/article/133/1/529/929588/Sound-design-of-chimney-pipes-by-optimization-of))
  * *Significance:* Models *Rohrflöte* (chimney flute) resonators as coupled multi-section waveguides, showing how chimney diameter and length selectively boost specific upper partials (especially the 5th harmonic) without retuning the fundamental.
* **Rucz, P., Augusztinovicz, F., Angster, J., Preukschat, T., & Miklós, A. (2014).** *"Acoustic behavior of tuning slots of labial organ pipes."* *JASA*, 135(5), 3056–3065. ([JASA Article](https://pubs.aip.org/asa/jasa/article/135/5/3056/968189/Acoustic-behavior-of-tuning-slots-of-labial-organ))
  * *Significance:* Quantifies how side tuning slots (*Stimmrollen*) alter not only pitch (effective end correction) but also radiation efficiency and high-frequency harmonic roll-off—crucial for modeling Romantic French (*Cavaillé-Coll*) and English string/principal stops.
* **Rucz, P. (2015).** *Innovative methods for the sound design of organ pipes.* Ph.D. Dissertation, BME Budapest (supervisor: F. Augusztinovicz; co-promotor: J. Angster). ([Direct PDF](http://www.hit.bme.hu/~rucz/pub/Rucz_-_PhD_Thesis.pdf); Author page: [hit.bme.hu/~rucz](http://www.hit.bme.hu/~rucz/))
  * *Significance:* Comprehensive dissertation unifying 1D transfer-matrix/waveguide models, 3D FEM/BEM acoustics, fluid-flow modeling, resonator optimization, and software design tools developed under *INNOSOUND* and *REEDDESIGN*.
* **Rucz, P., Esteve Fontestad, E., Angster, J., & Miklós, A. (2025).** *"Wall losses in straight ducts with non-circular cross sections: a scaling rule of identical losses for wooden flue organ pipes."* *Acta Acustica*, 9, 10. ([Open Access Full Text](https://acta-acustica.edpsciences.org/articles/aacus/full_html/2025/01/aacus240117/aacus240117.html))
  * *Significance:* Derives exact viscothermal wall-loss scaling laws for rectangular/square wooden pipes (*Gedackt*, *Subbass*, *Principal* wood pipes) vs. cylindrical metal pipes. Provides exact attenuation filter coefficients for Schwellwerk's waveguide bore models.

---

### 2.3 GOArt Göteborg & Chalmers University of Technology (Sweden)

Founded in 1995 at the **University of Gothenburg**, the **Göteborg Organ Art Center (GOArt)**—led by **Hans Davidsson**, organ builder **Munetaka Yokota**, and research engineer **Carl Johan Bergsten**—pioneered **"process reconstruction"** of historic organs (most famously the 17th-century North German Baroque research organ in Örgryte Nya Kyrka). Through close collaboration with **Chalmers University of Technology** (Department of Thermo and Fluid Dynamics), GOArt produced the most rigorous fluid-dynamic investigations of **organ wind systems** ever undertaken, as well as the multi-historic wind system installed at Cornell University.

* **Carlsson, T. (2002).** *On Dynamic Behaviour of Wind Systems for Pipe Organs.* Ph.D. Dissertation, Chalmers University of Technology (in cooperation with GOArt), ISBN 91-7291-127-1. ([Chalmers Publication Record](https://research.chalmers.se/en/publication/579))
  * *Significance:* The definitive dissertation on pipe organ wind dynamics. Combines full-scale laboratory test-rig measurements and real measurements on the Örgryte North German organ with 1D/fluid-dynamic simulations. Demonstrates how wind-trunk dimensions, acoustic wave reflections inside trunks, bellows inertia, and key-attack velocity control pallet-box and tone-channel pressure trajectories—and thus pipe speech and pitch droop.
* **GOArt / Cornell Multi-Historic Wind System Documentation.** ([GOArt Portal](https://www.gu.se/en/research/goteborg-organ-art-center-goart); [Cornell Center for Historical Keyboards — Wind System](https://historicalkeyboards.as.cornell.edu/wind-system))
  * *Significance:* Documents practical engineering differences between 17th-century Schnitger wedge-bellows wind supplies (highly elastic, musically "breathing" wind), 18th-century Central German systems, and 19th-century parallel-reservoir systems.
* **COLLAPSE & SENSORGAN Consortia (GOArt-coordinated).** ([ECHO Symposium](https://echo-organs.org/symposium-24-goteborg); [CORDIS SENSORGAN](https://cordis.europa.eu/project/id/22695/reporting))
  * *Significance:* While primarily conservation-focused (identifying acetic acid emissions from oak windchests corroding lead-tin pipes), these studies cataloged pipe alloy compositions (high-lead vs. high-tin) and hygrothermal material dynamics relevant to historical organ behavior.

---

### 2.4 KTH Royal Institute of Technology, Stockholm (Sweden)

The **Department of Speech, Music and Hearing (TMH)** at **KTH Stockholm** (originally Gunnar Fant's Speech Transmission Laboratory, STL) launched quantitative European musical acoustics in the 1960s, with **Johan Sundberg**, **Johan Liljencrants**, **Erik Jansson**, **Anders Askenfelt**, and **Sten Ternström**.

* **Sundberg, J. (1966).** *Mensurernas betydelse i öppna labialpipor* (*Significance of scaling in open flue organ pipes*). Ph.D. Dissertation, Uppsala University / KTH Stockholm (preceded by STL-QPSR reports such as *"Measurements on organ pipes,"* 1964; related KTH acoustics lecture notes: [KTH Speech/Music PDF](https://www.speech.kth.se/music/acviguit4/part1.pdf)).
  * *Significance:* Before his famous voice-acoustics career, Sundberg systematically measured internal sound pressure, harmonic spectra, and starting transients across scaled open labial pipes, establishing quantitative scaling-to-timbre relationships.
* **Liljencrants, J. (1990s–2000s).** Technical monographs on organ air supply, acoustic wave propagation, and pipe sensitivity to pressure/temperature/sound-speed shifts (e.g., *Pushing and Bouncing Air* and the experimental *JoLi Organ*). ([Fonema Technical Notes](https://fonema.liljencrantz.se/soundspeed/soundspeed.html))
  * *Significance:* Applies linear acoustic transmission-line and lumped-element electrical-analog circuit modeling (capacitance for bellows/pallet boxes, inductance for wind-trunk air mass, resistance for valves/toe holes) directly to pipe organ wind supplies—a computationally lightweight framework ideal for real-time DSP in Schwellwerk.
* **Pollard, H. F., & Jansson, E. V. (1982).** *"Analysis and Assessment of Musical Starting Transients."* *Acustica*, 51(5), 249–262.
  * *Significance:* Collaborative KTH/UNSW work defining the **tristimulus method** for tracking time-varying harmonic energy (fundamental, mid-partials 2–4, upper partials 5+) during organ pipe attacks—an ideal perceptual metric for evaluating Schwellwerk's transient synthesis against real recordings.

---

### 2.5 IRCAM & LAM / Institut Jean le Rond d'Alembert, Paris (France)

The Parisian musical acoustics community—centering on the **Laboratoire d'Acoustique Musicale (LAM)** (now part of **Institut Jean le Rond d'Alembert**, Sorbonne Université / CNRS) and **IRCAM** (plus close ties to **LMA Marseille**)—produced the modern aeroacoustic theory of flue organ pipes and attack transients. Key figures include **Michèle Castellengo**, **Benoît Fabre**, **René Caussé**, **Jean-Loïc Le Carrou**, **Christophe Vergez**, **Soizic Terrien**, and **Augustin Ernoult**.

* **Castellengo, M. (1976).** *Contribution à l'étude expérimentale des tuyaux à bouche.* Doctoral Thesis, Université Pierre et Marie Curie (Paris VI). Followed by **Castellengo, M. (1999).** *"Acoustical analysis of initial transients in flute-like instruments."* *Acustica united with Acta Acustica*, 85, 387–400.
  * *Significance:* Pioneered high-resolution time-frequency analysis of flue pipe attacks, classifying transient regimes (precursor edge-tone / mouth-tone bursts, overblown octave/twelfth *chiff* spikes, and slow fundamental buildup) as functions of foot-pressure rise time and voicing geometry.
* **Fabre, B. (1992).** Doctoral research on flue organ pipe aeroacoustics at LAM / Université Paris VI; followed by **Fabre, B., Hirschberg, A., & Wijnands, A. P. J. (1996).** *"Vortex shedding in steady oscillation of a flue organ pipe."* *Acustica united with Acta Acustica*, 82(6), 811–823.
  * *Significance:* Established that **vortex shedding at the sharp labium edge** acts as the primary nonlinear amplitude-limiting (energy-dissipation) mechanism in steady-state flue pipe oscillation and generates characteristic broadband breath/turbulence noise.
* **Terrien, S., Blandin, R., Vergez, C., & Fabre, B. (2014).** *"Regime change thresholds in flute-like instruments: influence of the mouth pressure dynamics."* *Acta Acustica united with Acta Acustica* / arXiv preprint. ([arXiv:1403.7487](https://arxiv.org/abs/1403.7487))
  * *Significance:* Demonstrates **dynamic bifurcation delay**—the critical pressure at which a flue pipe jumps to an overblown mode depends strongly on the *rate* of mouth-pressure rise. Directly explains why tracker-action key velocity changes an organ pipe's transient *chiff*!
* **Ernoult, A. (2016).** *Régimes non-stationnaires dans les instruments à embouchure de type flûte.* Ph.D. Dissertation, Université Pierre et Marie Curie (Paris VI) / Institut d'Alembert (with B. Fabre).
  * *Significance:* Extends time-domain jet-drive modeling to non-stationary attack regimes and explicitly couples the pipe foot cavity and windchest pressure ramp to jet formation, allowing realistic simulation of how pallet opening speed governs attack character.

---

### 2.6 Eindhoven University of Technology — TU/e (Netherlands)

The Fluid Dynamics Laboratory at **TU Eindhoven**, led by **Prof. Avraham Hirschberg** with **Marc-Pierre Verge**, **A. P. J. Wijnands**, **R. R. van Hassel**, and **C. J. Hogendoorn**, partnered closely with Paris (LAM/IRCAM) to bring rigorous fluid mechanics and flow visualization (Schlieren optics, laser-Doppler velocimetry) to flue organ pipes and recorders.

* **Verge, M.-P., Fabre, B., Mahu, W. E. A., Hirschberg, A., van Hassel, R. R., Wijnands, A. P. J., de Vries, J. J., & Hogendoorn, C. J. (1994).** *"Jet formation and jet velocity fluctuations in a flue organ pipe."* *JASA*, 95(2), 1119–1132.
  * *Significance:* Visualized the initial jet-formation vortex pair emerging from the flue slit during pipe attack, showing how the acoustic field inside the pipe deflects the jet and couples with the labium.
* **Verge, M.-P. (1995).** *Aeroacoustics of Confined Jets, with Applications to the Physical Modeling of Recorder-Like Instruments.* Ph.D. Dissertation, TU Eindhoven / IRCAM. ([Direct PDF — TU/e Repository](https://pure.tue.nl/ws/files/3429613/445111.pdf))
  * *Significance:* One of the most cited dissertations in wind-instrument physical modeling. Synthesizes jet-drive dipole sources, vortex-shedding losses, pipe-mouth acoustic impedance, and discrete-time physical synthesis equations.
* **Hirschberg, A., et al. (1995).** Aeroacoustics of wind instruments and flue pipes. ([IRCAM Archive](http://articles.ircam.fr/textes/Hirschberg95c/))
* **Verge, M.-P., Fabre, B., Hirschberg, A., & Wijnands, A. P. J. (1997).** *"Sound production in recorderlike instruments. I. Dimensionless amplitude of the internal acoustic field."* *JASA*, 101(5), 2914–2924. ([JASA Article](https://pubs.aip.org/asa/jasa/article/101/5/2914/563484/Sound-production-in-recorderlike-instruments-I)); and **Verge, M.-P., Hirschberg, A., & Caussé, R. (1997).** *"II. A simulation model."* *JASA*, 101(5), 2925–2939.
  * *Significance:* Delivers a complete, experimentally verified time-domain physical simulation model of flue pipes/recorders incorporating jet delay, nonlinear jet-labium deflection (tanh-like saturation), vortex-shedding damping, and pipe resonator reflections.
* **Ségoufin, C., Fabre, B., Verge, M.-P., & Hirschberg, A. (2000).** *"Experimental study of the influence of the mouth geometry on sound production in a recorder-like instrument: windway length and chamfers."* *Acta Acustica united with Acta Acustica*, 86(4), 649–661.
  * *Significance:* Quantifies how micro-geometric voicing parameters (flue windway length, bevels/chamfers, nicking) shape turbulence noise and harmonic stability.

---

### 2.7 University of Edinburgh & Queen's University Belfast (UK)

The UK axis of **University of Edinburgh** (Acoustics and Audio Group / School of Physics and Astronomy) and **Queen's University Belfast** (Sonic Arts Research Centre / EEECS) leads the world in **high-accuracy time-domain numerical physical modeling** for musical instruments.

* **Murray Campbell (University of Edinburgh):** Renowned experimental musical acoustician ([Edinburgh Publications](https://www.ph.ed.ac.uk/people/murray-campbell/publications)) whose experimental work on wind, brass, reed, and organ pipe acoustics provides physical validation for Edinburgh's numerical synthesis models.
* **Stefan Bilbao & The NESS Project (University of Edinburgh, ERC Grant 2012–2018):** Led by **Prof. Stefan Bilbao** ([Edinburgh Profile](https://www.acoustics.ed.ac.uk/people/dr-stefan-bilbao/); [NESS Publications](https://www.ness.music.ed.ac.uk/music-and-tools/publications.html)), the **Next Generation Sound Synthesis (NESS)** project combined the Reid School of Music with the Edinburgh Parallel Computing Centre (EPCC) to run large-scale **Finite-Difference Time-Domain (FDTD)** simulations of 1D/2D/3D acoustic instruments and rooms on GPUs and supercomputers.
  * *Did NESS explicitly model pipe organs?* Rather than focusing on flue organ pipes as a dedicated sub-project, NESS's wind-instrument work focused heavily on **brass bores, valves, and arbitrary variable-cross-section acoustic tubes** (with **Reginald Harrison-Harsley** and **John Chick**), alongside 3D FDTD room acoustics. However, its numerical formulations for **passive viscothermal wave propagation in variable-cross-section bores** and nonlinear excitation apply directly to conical/flared organ reed resonators (Trumpets, Oboes, Vox Humana, Krummhorn) and flared flue pipes (*Spitzflöte*, *Gemshorn*).
  * **Bilbao, S., & Chick, J. (2013).** *"Finite difference time domain simulation for the brass instrument bore."* *JASA*, 134(5), 3860–3871. ([PubMed Record](https://pubmed.ncbi.nlm.nih.gov/24180795/))
  * **Bilbao, S., & Harrison, R. (2016).** *"Passive time-domain numerical models of viscothermal wave propagation in acoustic tubes of variable cross section."* *JASA*, 140(1), 728–740. (Related open-access HAL formulation: [HAL Document](https://inria.hal.science/hal-03230082/document))
  * **Harrison-Harsley, R. (2017).** *Physical Modelling of Brass Instruments using Finite-Difference Time-Domain Methods.* Ph.D. Thesis, University of Edinburgh.
  * **Bilbao, S., Desvages, C., Ducceschi, M., Hamilton, B., Harrison-Harsley, R., Torin, A., & Webb, C. (2019).** *"The NESS Project: Physical Modeling, Algorithms and Sound Synthesis"* & *"Large Scale Physical Modeling Synthesis, Parallel Computing and Musical Experimentation."* *Computer Music Journal*, 43(2–3).
* **Maarten van Walstijn (Edinburgh Ph.D. → Queen's University Belfast):** Developed energy-conserving, passive discrete-time models of single-reed, lip-reed, and woodwind bore systems that avoid numerical instability under extreme transients.
  * **van Walstijn, M. (2002).** *Discrete-time modelling of brass and reed woodwind instruments with application to musical sound synthesis.* Ph.D. Thesis, University of Edinburgh; and **van Walstijn, M., & Avanzini, F. (2007).** *"Modelling the mechanical response of the reed-mouthpiece-lip system of a clarinet."* *Acta Acustica united with Acta Acustica*, 93(3), 435–446. ([QUB Repository PDF](https://pureadmin.qub.ac.uk/ws/files/2151828/aca07.pdf))
  * *Significance:* Provides unconditionally stable discrete-time reed-collision and bore-coupling algorithms directly adaptable to beating organ reeds (*Trompette*, *Posaune*, *Cromorne*).

---

### 2.8 University of Potsdam & Collaborators (TU Berlin / University of Hamburg)

The **University of Potsdam** (Department of Physics — **Prof. Markus Abel**, **Dr. Steffen Bergweiler**, **Dr. Jost Leonhardt Fischer**, **Karsten Ahnert**, **Prof. Arkady Pikovsky**), working with **Prof. Eckehard Schöll** (TU Berlin) and **Prof. Rolf Bader** (University of Hamburg), revealed one of the most overlooked phenomena in VPO design: **aeroacoustical coupling and synchronization of organ pipes** (*Mitnahme-Effekt*).

* **Bergweiler, S. (2005).** *Körperoszillation und Schallabstrahlung akustischer Wellenleiter unter Berücksichtigung von Wandungseinflüssen und Kopplungseffekten.* Ph.D. Dissertation, University of Potsdam.
  * *Significance:* Investigated pipe wall oscillations, acoustic radiation, and early experimental evidence of synchronization between neighboring flue pipes.
* **Fischer, J. L. (2014).** *Nichtlineare Kopplungsmechanismen akustischer Oszillatoren am Beispiel der Synchronisation von Orgelpfeifen.* Ph.D. Dissertation, University of Potsdam.
* **Fischer, J. L., Bader, R., & Abel, M. (2016).** *"Aeroacoustical coupling and synchronization of organ pipes."* *JASA*, 140(4), 2344–2351. ([JASA Issue](https://pubs.aip.org/asa/jasa/issue/140/4))
  * *Significance:* Experimentally maps **Arnold tongues** (synchronization regions in frequency-detuning vs. pipe-spacing space) for two neighboring flue pipes. Crucially, unlike a pipe driven by a loudspeaker, two coupled organ pipes exhibit asymmetric, nonlinear Arnold tongues and **anti-phase locking** ("sound weakening"), where the combined acoustic output drops sharply when pipes are placed too close together at nearly identical pitch.
* **Sawicki, J., Abel, M., & Schöll, E. (2018).** *"Synchronization of organ pipes."* *European Physical Journal B* (preprint 2017). ([arXiv:1708.06571](https://arxiv.org/abs/1708.06571))
  * *Significance:* Models coupled organ pipes as delay-coupled Van der Pol oscillators, reproducing both in-phase and anti-phase locking, amplitude death/attenuation, and distance-dependent coupling thresholds. This compact ODE formulation is cheap enough to run in real time inside Schwellwerk!

---

### 2.9 Paderborn, Detmold & German Acoustic Hubs (TU Ilmenau / Fraunhofer IDMT)

In Germany outside Stuttgart and Potsdam, pipe organ acoustics and organ-tech research cluster around three connected poles:

* **Erich-Thienhaus-Institut (HfM Detmold) & Detmold/Paderborn Musicology Seminar:** Located immediately adjacent to **Paderborn University** (sharing the joint *Musikwissenschaftliches Seminar Detmold/Paderborn*), **Prof. Dr. Malte Kob** (with **Timo Grothe** and **Jithin Thilakan**) has conducted seminal work on **pipe-wall vibroacoustics** and **organ pipe directivity**:
  * **Kob, M. (2000).** *"Influence of wall vibrations on the transient sound of a flue organ pipe."* *Acustica united with Acta Acustica*, 86(4), 642–648.
    * *Significance:* Clarifies a century-old organ-building debate: pipe wall material (tin-lead alloy vs. wood vs. brass) measurably alters the *starting transient* and specific structural resonance notches, even when steady-state harmonic differences are subtle.
  * **ISMA 2019 (Detmold):** Hosted directly by Detmold/Paderborn, featuring extensive sessions on organ pipe directivity, point-source radiation models, and vibroacoustics ([ISMA 2019 Program PDF](http://isma2019.de/program.pdf)).
* **Paderborn University & Paderborn Cathedral ("Orgel 4.0"):** Paderborn University's Digital Humanities and Music Informatics researchers have collaborated on the monumental three-division **Paderborner Domorgel** (Tower, Choir, and Crypt organs, >10,000 pipes) to explore distributed spatial acoustics, modern digital console protocols, and networked control ("Orgel 4.0") ([Uni Paderborn Announcement](https://www.uni-paderborn.de/forschung/forschung-im-profil/digital-humanities/nachricht/expedition-wissenschaft-2023-orgel-40-im-paderborner-dom-1)).
* **TU Ilmenau & Fraunhofer IDMT (Ilmenau):** As the acoustic measurement and digital-twin engine behind the 2025–2026 EU Horizon **MusicSphere** project ([Fraunhofer IDMT MusicSphere](https://www.idmt.fraunhofer.de/en/institute/projects-products/projects/musicsphere-digital-twin-musical-instruments.html)), TU Ilmenau's Electronic Media Technology (EMT) group has emerged as Europe's newest powerhouse for robotic spatial room impulse response (SRIR) mapping and individual pipe digitization.

---

### 2.10 Stanford CCRMA (USA)

The **Center for Computer Research in Music and Acoustics (CCRMA)** at Stanford University created the DSP foundations of real-time physical modeling synthesis—specifically **Digital Waveguide Synthesis (DWS)**—which remains the computational backbone of real-time wind/pipe synthesis.

* **Smith, J. O. (1992–present).** *Physical Audio Signal Processing: For Virtual Musical Instruments and Audio Effects.* W3K Publishing / CCRMA Online Book. ([CCRMA Online Book](https://ccrma.stanford.edu/~jos/pasp/))
  * *Significance:* The canonical engineering textbook for 1D acoustic tube waveguides, bidirectional pressure/volume-velocity delay lines, reflection filters, viscothermal loss filters, fractional delays, and reed/jet nonlinear exciters.
* **Cook, P. R., & Scavone, G. P. (1999).** *The Synthesis ToolKit (STK) in C++.* (Building on Cook's 1992–1995 physical models of flutes, clarinets, and organ-like pipes and Scavone's 1997 CCRMA Ph.D. on woodwind acoustics).
  * *Significance:* Demonstrated ultra-low-CPU waveguide flue (`Flute`) and single-reed (`Clarinet`) algorithms running in real time on consumer CPUs; useful as baseline architectures (though requiring upgrades from Verge/Fabre/Rucz physics to reach true organ-grade realism).
* **Smyth, T., Abel, J. S., & Smith, J. O. (2003–2005).** Research on pressure-controlled beating-reed valves ("feathering collisions" against curved lays/shallots) and conical/cylindrical bore wall losses ([ASA Press Summary](https://acoustics.org/pressroom/httpdocs/146th/Smyth.htm); Smyth Ph.D., CCRMA, 2004).
  * *Significance:* Organ reed pipes rely on a curved brass tongue rolling progressively against a flat or leathered shallot (*Becher/Kehle*). Smyth's "feathering" collision model directly prevents the harsh, buzzy aliasing of naive hard-clipping reed models.

---

### 2.11 Aalto University (Finland) & Industrial-Academic Parameter Estimation

At **Aalto University** (formerly Helsinki University of Technology), **Prof. Vesa Välimäki**, the late **Prof. Matti Karjalainen**, **Dr. Jyri Pakarinen**, and **Prof. Sebastian J. Schlecht** established the standard DSP methods for both **fractional-delay waveguide acoustics** and **modern artificial reverberation**.

* **Välimäki, V. (1995).** *Discrete-Time Modeling of Acoustic Tubes Using Fractional Delay Filters.* Ph.D. Dissertation, Helsinki University of Technology. ([Author Publication Index](http://users.spa.aalto.fi/vpv/publications/))
  * *Significance:* Solved exact sub-sample tuning for waveguide pipes (critical for historic unequal temperaments like Werckmeister III, Kirnberger, and Meantone, as well as continuous pitch modulation from wind-pressure droop and pipe synchronization).
* **Välimäki, V., Pakarinen, J., Erkut, C., & Karjalainen, M. (2006).** *"Discrete-time modelling of musical instruments."* *Reports on Progress in Physics*, 69(1), 1–78.
  * *Significance:* Authoritative review comparing waveguides, modal synthesis, and finite-difference schemes across instrument families, detailing computational complexity vs. physical fidelity trade-offs.
* **Välimäki, V., Parker, J. D., Savioja, L., Smith, J. O., & Abel, J. S. (2012).** *"Fifty Years of Artificial Reverberation."* *IEEE Transactions on Audio, Speech, and Language Processing*, 20(5), 1421–1448. (Alongside subsequent Aalto/Schlecht work on Feedback Delay Networks, Scattering Delay Networks, and Velvet Noise).
  * *Significance:* Essential blueprint for Schwellwerk's acoustic space engine—showing how to blend measured early-reflection IRs with parametric FDN or velvet-noise late reverberation tails for low-latency, editable cathedral acoustics.
* **Adjacent Milestone — Automated Organ Pipe Parameter Estimation:** **Gabrielli, L., Tomassetti, S., Squartini, S., Zinato, C., & Guaiana, S. (2018).** *"A Multi-Stage Algorithm for Acoustic Physical Model Parameters Estimation."* ([arXiv:1809.05483](https://arxiv.org/abs/1809.05483))
  * *Significance:* A landmark collaboration between **Università Politecnica delle Marche** and **Viscount International** (makers of the Physis physical-modeling organs). Presents a multi-stage optimization and machine-learning pipeline that automatically estimates physical-model parameters from recorded pipe organ audio to match target timbres. Demonstrates how Schwellwerk can build an automated **"voicing-by-analysis"** tool that turns real pipe recordings into editable physical/hybrid models!

---

### 2.12 Foundational Pioneers & Specialized Centers

No organ-acoustics bibliography is complete without the classical Anglo-American, Japanese, and Dutch pioneers whose equations underpin modern work:

* **Neville H. Fletcher & Thomas D. Rossing:**
  * Fletcher, N. H. (1976). *"Sound production by organ flue pipes,"* *JASA*, 60(4), 926–936; *"Nonlinear interactions in organ pipes,"* *JASA*, 56(2), 645–652; *"Scaling rules for organ flue pipe ranks,"* *Acustica*, 37(2), 118–125; and the bible of the field, *The Physics of Musical Instruments* (Springer, 2nd ed. 1998).
* **John W. Coltman:**
  * Coltman, J. W. (1968). *"Sounding mechanism of the flute and organ pipe,"* *JASA*, 44(4), 983–992; and *"Jet drive mechanisms in edge tones and organ pipes,"* *JASA*, 60(3), 725–733 ([JASA PDF](https://pubs.aip.org/asa/jasa/article-pdf/60/3/725/12069745/725_1_online.pdf)). Established the momentum-transfer jet-drive equation and mouth radiation impedance.
* **Augustus W. Nolle:**
  * Nolle, A. W. (1979). *"Some voicing adjustments of flue organ pipes,"* *JASA*, 66(6), 1612–1626 ([JASA Article](https://pubs.aip.org/asa/jasa/article/66/6/1612/667760/Some-voicing-adjustments-of-flue-organ-pipes)); Nolle, A. W. (1983). *"Flue organ pipes: Adjustments affecting steady waveform,"* *JASA*, 73(5), 1821–1832 ([JASA Article](https://pubs.aip.org/asa/jasa/article/73/5/1821/669285/Flue-organ-pipes-Adjustments-affecting-steady)); and Nolle & Finch (1992), *"Starting transients of flue organ pipes in relation to pressure rise time,"* *JASA*, 91(3), 2190–2202. Quantified cut-up ratio, languid position, and rise-time effects on harmonic structure.
* **Howard F. Pollard:**
  * Pollard, H. F. (1999). *"Tonal portrait of a pipe organ,"* *JASA*, 106(1), 360–370 ([JASA Issue](https://pubs.aip.org/asa/jasa/issue/106/1)). Introduced systematic spectral/transient "tonal portraits" for documenting an entire organ's ranks.
* **Shigeru Yoshikawa:**
  * Yoshikawa, S. (1998). *"Jet-wave amplification in organ pipes,"* *JASA*, 103(5), 2706–2717 ([JASA Article](https://pubs.aip.org/asa/jasa/article/103/5/2706/557666/Jet-wave-amplification-in-organ-pipes)). Detailed exponential amplification of transverse disturbances along the air jet across the mouth cut-up.
* **Colin Pykett (UK — Independent Organ Acoustician):**
  * Published widely cited empirical engineering studies of **swell boxes (*Schwellkästen*)**, shutter attenuation curves, high-frequency shadowing, and swell-pedal transfer functions ([Swell Boxes Part 1](http://www.colinpykett.org.uk/swell-boxes-and-swell-pedals-part1.htm)).
* **Het Orgelpark Amsterdam (Hans Fidom & Peter Peters):**
  * Research center investigating **hyperorgans** (notably the 2018 *Utopa Baroque Organ* combining 18th-century Hildebrandt pipes with proportional digital key/wind/valve control), telematic networked organs, and *Digital Historicism* ([Orgelpark Research Reports](https://www.orgelpark.nl/en/research-reports/the-new-baroque-organ)).

---

### 2.13 European Union Collaborative Organ Research Projects

Europe has funded an extraordinary two-decade chain of SME and cultural-heritage research grants specifically targeting pipe organs. Note also three common **naming traps** in literature searches so the Schwellwerk team avoids dead ends.

| Project Acronym | EU Program / Grant ID | Period | Coordinator / Key Partners | Core Technical Focus & Deliverables |
| :--- | :--- | :--- | :--- | :--- |
| **EU CRAFT Organ Wind Systems** | FP5 / CRAFT (12 organ-building SMEs, 9 countries) | ~2000–2004 | Fraunhofer IBP (Angster, Miklós, Pitsch) | Hot-wire anemometry of wind trunks; elimination of bellows oscillation; mechanically & electronically regulated **open wind systems**; modular Research Organ testbed ([CFA/DAGA 2004 PDF](https://www.conforg.fr/cfadaga2004/master_cd/cd1/articles/000589.pdf)). |
| **DEMORGPIPE** | FP5/FP6 CRAFT (`G1ST-CT-2002-50267`) | 2002–2005 | Fraunhofer IBP & European SMEs | Acoustic analysis & scaling-rule database of **12 historical and contemporary European pipe organs**; in-situ church acoustics, pipe recordings, and perceptual voicing tests ([CORDIS Brief](https://cordis.europa.eu/article/id/84122-analysing-the-sound-of-pipe-organs); [DEGA Paper](https://pub.dega-akustik.de/DAGA_1999-2008/data/articles/002631.pdf)). |
| **COLLAPSE** | FP5 (`EVK4-CT-2002-00088`) | 2002–2005 | GOArt (Gothenburg), Chalmers, European labs | Diagnosed sudden lead/lead-tin pipe corrosion in historic organs as driven by organic (acetic) acids emitted by oak windchests ([ECHO Summary](https://echo-organs.org/symposium-24-goteborg)). |
| **SENSORGAN** | FP6 (`22695`) | 2006–2008 | GOArt & Conservation Partners | Built real-time piezoelectric corrosion dosimeters and acoustic-emission wood-crack sensors for historic organs ([CORDIS Project](https://cordis.europa.eu/project/id/22695/reporting); [CORDIS Article](https://cordis.europa.eu/article/id/87634-keeping-the-european-organ-heritage-alive-and-well)). |
| **INNOSOUND** *(linked to INNOPIPEORG)* | FP7-SME (`222104`) | 2008–2010 | Fraunhofer IBP, BME Budapest, European SMEs | Scientific scaling & sound-design software (*SoundAnalysis*) for flue organ pipes, tuning slots, chimney flutes, lead-free alloys, and custom timbres ([CORDIS Article](https://cordis.europa.eu/article/id/92635-a-sound-appreciation-of-pipe-organ-design)). |
| **REEDDESIGN** | FP7-SME (`286539`) | 2011–2013 | Fraunhofer IBP, BME Budapest, Organ SMEs | Physical modeling, dimensioning software, and tongue-elasticity/curvature QC demonstrators specifically for **reed (lingual) organ pipes** ([CORDIS Results](https://cordis.europa.eu/project/id/286539/results)). |
| **MusicSphere** | Horizon Europe ECCCH (`101233618`) | 2025–2028 | CERTH, Fraunhofer IDMT & IBP, TU Ilmenau, Klais, Schumacher, Univ. Málaga | **Digital twins of historic pipe organs** & ancient *hydraulis*: 3D scanning, robotic SRIR mapping, vibroacoustic simulation, AI synthesis, and **open Zenodo acoustic datasets** ([CORDIS](https://cordis.europa.eu/project/id/101233618); [IDMT](https://www.idmt.fraunhofer.de/en/institute/projects-products/projects/musicsphere-digital-twin-musical-instruments.html); [Pilots](https://musicsphere-eccch.eu/pilots/)). |

> **Important Literature Disambiguation (Avoiding False Leads):**
> * **"INNOPIPES" vs. INNOPIPEORG / INNOSOUND:** In EU CORDIS records, *INNOPIPES* refers to an unrelated industrial project on non-destructive testing and composite repair of **oil and gas steel pipelines**. The Fraunhofer pipe-organ projects are **INNOSOUND** (`222104`) and **INNOPIPEORG**.
> * **"Smart Organ" (EU Horizon / Fraunhofer):** Most EU/Fraunhofer hits for "Smart Organ" (*SMART-OoC*, *SmOoC*) refer to biomedical **Organ-on-a-Chip** microfluidics using acoustic Lamb waves—not musical organs. The musical equivalents are **Orgel 4.0** (Paderborn), **Hyperorgans** (Orgelpark Amsterdam), and **MusicSphere** (Horizon Europe).
> * **"DIAPASON":** Primarily denotes the flagship American/international organ-building journal (*The Diapason*), rather than a dedicated EU Horizon acoustic grant.

---

## 3. Open Datasets & Acoustic Repositories

High-quality open data for pipe organs falls into four distinct tiers: **(1) Spatial Room Impulse Responses**, **(2) Dedicated Organ Audio, Performance & Metadata Datasets**, **(3) General MIR & Orchestral Libraries**, and **(4) Open-License Virtual Pipe Organ (VPO) Sample Sets**.

### 3.1 Room & Spatial Impulse Response (IR / SRIR) Datasets

| Dataset / Repository | Curator | Relevant Ecclesiastical / Organ Spaces | Formats & Technical Specs | License / Access & Link |
| :--- | :--- | :--- | :--- | :--- |
| **OpenAIR Library** | University of York (Damian Murphy, AudioLab) | **York Minster** (~150k–200k m³, $T_{30} \approx 7.8\text{–}8.0\text{ s}$), **St. Patrick's Church Patrington** ($T_{30} \approx 1.9\text{ s}$), **St. Margaret's Church (NCEM York)**, plus **St. Albans Cathedral / Lady Chapel** benchmarks | 24-bit WAV; Stereo ORTF, 1st-order Ambisonics (B-format), 5.1 surround | Open / CC licenses ([York OpenAIR Project](https://www.york.ac.uk/physics-engineering-technology/research/communication-technologies/projects/open-acoustic-impulse-response-library/)) |
| **MusicSphere: St. Jakobus Church Ilmenau (Parts 1–3)** | TU Ilmenau & Fraunhofer IDMT (Horizon Europe) | **St. Jakobus Church, Ilmenau** (historic Walcker organ). **Part 1:** Omnidirectional RIRs (inside organ near pipes, key desk, nave, gallery). **Part 2:** Robotic spherical-array **SRIRs** across 37 nave points (with/without rear glass wall). **Part 3:** **Individual organ pipe tone recordings!** | Exponential Sine Sweep; **SOFA (AES69-2022 / SingleRoomSRIR 1.1)** & WAV | Open Access on Zenodo: [Part 1](https://zenodo.org/records/19496982), [Part 2](https://zenodo.org/records/19497219), [Part 3](https://zenodo.org/records/19497225) |
| **MusicSphere: Sint-Martinus Church Heers (Part 1)** | MusicSphere Consortium | **Sint-Martinus Church, Heers (Belgium)** — 152 robot-driven spatial grid points (pews, under organ, entrance, behind columns) with multiple loudspeaker source positions | Multi-channel / SOFA Spatial RIRs | Open Access on Zenodo ([Record 22686848](https://zenodo.org/records/22686848)) |
| **Aachen Impulse Response (AIR) Database** | IKS, RWTH Aachen University | **Aula Carolina** (former church, high reverberation), **St. Nicholas Chapel** (Aachen Cathedral), lecture halls, stairways | Binaural (KEMAR dummy head) & multi-mic RIRs (48 kHz WAV/MAT) | Free for research ([RWTH Aachen AIR](http://www.iks.rwth-aachen.de/forschung/tools-downloads/databases/aachen-impulse-response-database/)) |

*Why MusicSphere's Zenodo datasets are a breakthrough for Schwellwerk:* Prior IR libraries placed a single dodecahedron speaker in the nave or chancel. **MusicSphere St. Jakobus Part 1–3** places microphones *inside the organ case near the pipes*, at the *organist's key desk*, and across *37–152 spatial listener positions in SOFA format*—AND pairs them with individual pipe tone recordings from the exact same instrument! That gives Schwellwerk direct empirical ground truth for **multi-position organ-to-listener spatialization** and **console-vs-nave acoustic perspectives**.

---

### 3.2 Dedicated Pipe Organ Audio, Performance & Metadata Datasets

* **The ORgAN Dataset (University of Cambridge, Centre for Music and Science):** Led by Katelyn Emerson and Peter M. C. Harrison. An open-access multimodal corpus capturing **30 professional organists** performing identical repertoire on **two contrasting pipe organs** in Cambridge college chapels, with synchronized **audio, video, MIDI, demographic data, and structured interviews**. ([Cambridge CMS](https://cms.mus.cam.ac.uk/explore/organ-dataset/))
  * *Use for Schwellwerk:* Real-world MIDI performance testbed (articulation, key overlap, polyphony profiles, registration changes, touch timing) to stress-test Schwellwerk's wind engine and tracker-action response against human organists.
* **Pipe Organ Sound Classification & Registration Dataset (Zenodo / CMMR):** Associated with *"Exploring the Classification of Pipe Organ Sounds: Recognizing Instruments, Organ Types, and Registrations"* using audio embeddings (BYOL-A). Specifically annotates organ types, individual instruments, and **stop registrations**. ([Zenodo Record 17498163](https://zenodo.org/records/17498163))
  * *Use for Schwellwerk:* Useful for training/validating perceptual timbre metrics and automated registration/voicing classifiers.
* **DEMORGPIPE 12-Organ Acoustic Database (Fraunhofer IBP):** Captured individual pipe recordings, scaling measurements, and church acoustics across 12 European Baroque, Romantic, and contemporary organs under EU grant `G1ST-CT-2002-50267` ([CORDIS](https://cordis.europa.eu/article/id/84122-analysing-the-sound-of-pipe-organs)).
  * *Caveat:* Built primarily for European SME consortium partners rather than released as a CC0 public zip; published acoustic metrics and spectral analyses appear in Fraunhofer/BME papers, while raw audio requires institutional collaboration.
* **Pipe Organ Database (Organ Historical Society) & MODAVIS / OrgMap (Zenodo):** The OHS **Pipe Organ Database** ([pipeorgandatabase.org](https://pipeorgandatabase.org/)) catalogs tens of thousands of instruments with complete stoplists, divisions, wind pressures, builders, and historical dispositions. Complementary Zenodo open-science packages (**MODAVIS Pipe Organ Dataset / OrgMap / OrgRec**, [Zenodo Record 22698744](https://zenodo.org/records/22698744)) provide machine-readable organ specification schemas and field-recording/partial-analysis tooling.
  * *Use for Schwellwerk:* Ideal structured reference for designing Schwellwerk's organ disposition schema, stop-family taxonomy, and automatic scaling presets.

---

### 3.3 General MIR & Orchestral Sample Databases Containing Pipe Organ

* **McGill University Master Samples (MUMS):** Classic commercial/academic benchmark CD library containing a dedicated **Pipe Organ** volume recorded on a Rudolf von Beckerath Baroque organ. Still widely cited in MIR timbre studies, though commercially licensed rather than open.
* **Philharmonia Orchestra Sound Samples:** Free, isolated note recordings of orchestral instruments including pipe organ registrations, wrapped in clean Python/PyTorch loaders by the open-source community ([GitHub Loader](https://github.com/hugofloresgarcia/philharmonia-dataset)). Good for quick unit-test benchmarks, though lacking per-pipe physical metadata.
* **University of Iowa Musical Instrument Samples (UIowa MIS):** Free anechoic/studio chromatic instrument database maintained by Lawrence Fritts ([UIowa MIS](https://theremin.music.uiowa.edu/mis.html)); widely paired with MUMS in MIR benchmarks (note: primarily orchestral winds/strings/brass/piano—useful as clean non-organ contrast/woodwind/brass reed comparisons).
* **RWC Music Database (Instruments — RWC-MDB-I):** Standardized, copyright-cleared Japanese MIR database containing isolated chromatic scales of instruments including pipe organ (metadata/derived archives on Zenodo, e.g., [Zenodo Record 18656623](https://zenodo.org/records/18656623)).
* **Google Magenta NSynth:** >300,000 4-second monophonic notes at 16 kHz across 11 instrument families including an `organ` family (note: mixes electronic, Hammond, and pipe organs and is band-limited to 8 kHz Nyquist—insufficient for high-fidelity organ acoustics, though useful for coarse MIR pretraining).
* **ISMIR / OpenMIC-2018 & Freesound / FSD50K:**
  * **OpenMIC-2018** (Spotify Research / FMA, [Spotify Research](https://research.atspotify.com/publications/openmic-2018-an-open-dataset-for-multiple-instrument-recognition)) includes polyphonic `organ` tags but does not distinguish pipe vs. electronic organs or individual stops.
  * **Freesound.org** and **FSD50K** (MTG-UPF, [FSD Organ Ontology](https://fsannotator.upf.edu/fsd/explore/%252Fm%252F013y1f/?page=36)) host thousands of CC0 and CC-BY clips including pipe-organ stops, mechanical action clicks, tuning sessions, and church ambiences (e.g., packs by *reinsamba*, *klankbeeld*, *hazarmavethrec*). Best used for **mechanical noise modeling** (blower hum, tracker key clatter, stop-knob draw noise) rather than calibrated musical ranks.

---

### 3.4 Open-License Virtual Pipe Organ (VPO) Sample Sets (Engineering Goldmine)

Often overlooked by pure MIR researchers, **Creative Commons and free VPO sample sets** are by far the richest, highest-resolution (24-bit / 48 kHz, multi-release, every single pipe across 61-note manuals and 32-note pedals!) acoustic datasets of real pipe organs available on the internet:

* **Lars Palo's Swedish Organs (CC BY-SA 2.5 / 4.0):**
  * **Bureå Church** (3-manual, 33-stop Hammarbergs organ), **Bureå Funeral Chapel** (intimate 1-manual), and **Piteå School of Music** (3-manual, 35+ stop Grönlunds organ). Recorded pipe-by-pipe with multiple release tails and clean GrandOrgue ODFs. ([Lars Palo VPO Downloads](https://familjenpalo.se/vpo/download/))
* **Jeux d'Orgues (Creative Commons):**
  * French historical organs (e.g., Stiehr-Mockers) offering classic French reeds, cornets, and mixtures under open licenses ([jeuxdorgues.com](https://jeuxdorgues.com/)).
* **Piotr Grabowski's Freeware Symphonic Sets (e.g., Friesach Eisenbarth):**
  * 3-manual, 44-stop modern Austrian symphonic organ (Hauptwerk, Schwellwerk, Solowerk with *Trompette en chamade*, 32' Pedal) with wet/dry perspectives—free for personal/non-commercial testing ([Piotr Grabowski — Friesach](https://piotrgrabowski.pl/friesach/)).
* **GrandOrgue Sample Set Index:** Community-maintained directory tracking open-license ODFs and sample libraries ([GrandOrgue GitHub Wiki](https://github.com/GrandOrgue/grandorgue/wiki/Sample-Sets)).

*Why these matter for Schwellwerk:* Every CC BY-SA sample set like **Bureå** or **Piteå** contains **2,000+ isolated, in-situ pipe recordings with authentic attack transients, loops, and multi-duration release tails**—perfect for training/validating Schwellwerk's **hybrid spectral/physical models**, **auto-voicing parameter estimators**, and **A/B perceptual blind tests** against GrandOrgue and Hauptwerk!

---

## 4. Implications for Schwellwerk

Translating this 60-year research landscape into concrete engineering decisions gives Schwellwerk a decisive advantage over Hauptwerk and GrandOrgue—both of which remain fundamentally 2000s-era static sample players with bolted-on wind-droop LFOs and generic convolution reverbs.

### 4.1 Hybrid Sound Engine Architecture (Best of Waveguides, Modal, and Spectral Modeling)
* **Avoid Pure 3D FDTD in Real Time:** Edinburgh's NESS project proved that full 3D FDTD is stunningly accurate for offline reference rendering and validation, but vastly too expensive for 500–1,000 simultaneous organ pipes at <5 ms latency.
* **Use 1D Fractional-Delay Waveguides + Non-Circular Wall-Loss Filters:** Combine **Julius Smith's** digital waveguides and **Vesa Välimäki's** fractional-delay filters (for arbitrary historical temperaments and continuous micro-pitch glides) with **Péter Rucz's (2013, 2014, 2025)** exact transfer-matrix models for **chimney resonators**, **tuning slots**, and **non-circular wooden duct wall losses**.
* **Physically Informed Flue Exciter:** Implement the **Verge–Fabre–Hirschberg (1996–1997)** jet-drive + vortex-shedding model, augmented by **Terrien/Ernoult's (2014–2016)** dynamic bifurcation delay so that pallet-opening speed (or MIDI key velocity on velocity-sensitive keyboards) physically shifts the transient *chiff* and overblow precursor—something sample playback can never do cleanly without exploding RAM.
* **Physically Informed Reed Exciter:** Adopt **Tamara Smyth's** "feathering" tongue-shallot collision model and **Maarten van Walstijn's** passive discrete-time reed-bore coupling, calibrated against **Fraunhofer's REEDDESIGN** and **Rucz/Angster/Miklós (2021)** measurements of beating and blown-open lingual pipes.
* **Pipe Wall & Voicing Transients:** Following **Malte Kob (2000)** and **Augustus Nolle (1979–1992)**, include a lightweight per-rank modal/biquad transient coloration stage to model wall-material resonances (high-tin vs. high-lead vs. wood) and voicing controls (cut-up, nicking turbulence noise, toe-hole pressure).

### 4.2 Coupled Wind-Supply & Pipe-Synchronization Engine (The "10x Realism" Differentiator)
* **Lumped-Element + 1D Wind-Trunk Solver:** Model each division's wind system using **Tobias Carlsson's (2002, GOArt/Chalmers)** and **Johan Liljencrants's (KTH)** electrical-analog / 1D acoustic trunk network (bellows compliance & inertia, trunk wave propagation, pallet-box volume, and per-pipe airflow consumption). Expose authentic historical wind presets drawn from **GOArt/Cornell** and **Fraunhofer's Open Wind System** research (e.g., *17th-c. Schnitger Wedge Bellows* vs. *19th-c. Cavaillé-Coll High-Pressure Barker* vs. *Modern Regulated Open Wind*).
* **Real-Time Pipe-to-Pipe Coupling (*Mitnahme-Effekt*):** Implement **Potsdam's (Fischer, Bader, Abel 2016; Sawicki, Abel, Schöll 2018)** lightweight delay-coupled oscillator coupling matrix across adjacent pipes on the same windchest (within ~1–2 semitones or unison/octave harmonic overlap across stops). When an organist draws two 8' Principals or a Principal + Celeste, nearby pipes will naturally phase-pull, soften slightly at near-unison detunings, or lock into acoustic chorus without artificial chorus effects. This single feature will immediately distinguish Schwellwerk's tutti sound from the sterile linear summation of Hauptwerk and GrandOrgue.

### 4.3 Next-Generation Spatial Acoustics & Swell-Box Modeling
* **Multi-Source Spatialization (Not Single Stereo Convolution):** Leverage the **MusicSphere Zenodo SRIR datasets (St. Jakobus & Sint-Martinus)** and **OpenAIR (York Minster, Patrington)** to separate **division-specific early reflections** (e.g., Rückpositiv close to the nave, Hauptwerk elevated, Swell enclosed, Pedal on side towers, plus optional **console vs. nave** listening positions) from a **shared, low-CPU FDN/velvet-noise late reverberation tail** (following **Välimäki & Schlecht, Aalto**).
* **Physical Swell-Box Acoustics:** Following **Colin Pykett** and **Fraunhofer IBP**, model the *Schwellkasten* not as a crude 1-pole low-pass filter, but as an angle-dependent multi-band transfer function with internal box cavity resonances, shutter diffraction shadowing, and direct-to-reverberant ratio shift as shutters open.

### 4.4 Automated "Voicing-by-Analysis" & Continuous Acoustic QA Pipeline
* **Turn Real Recordings into Schwellwerk Models:** Follow the **Gabrielli et al. (2018)** multi-stage parameter-estimation paradigm to build an offline ingestion tool that analyzes CC BY-SA sample sets (**Bureå**, **Piteå**, **Jeux d'Orgues**) and **MusicSphere St. Jakobus Part 3** pipe recordings to automatically fit physical/hybrid pipe parameters (bore losses, jet delay, harmonic voicing, transient noise, wall coloration).
* **Objective + Perceptual Validation Suite:** Build an automated CI benchmark using:
  1. **Pollard & Jansson's (1982) Tristimulus transient trajectories** comparing Schwellwerk attacks against real pipes in **MusicSphere** and **Bureå**;
  2. **Cambridge's ORgAN Dataset** MIDI performances replayed through Schwellwerk to test wind-pressure stability, voice allocation, and polyphonic CPU/latency bounds under real concert-organist fingerings;
  3. **Rucz (2014, 2025) & Verge (1997)** analytical impedance and wall-loss curves as mathematical unit tests for the waveguide solver;
  4. **Freesound CC0** recordings as reference textures for procedural blower, wind-leak, pallet, and tracker mechanical action noise.

---

## 5. Sources

1. Angster, J., Rucz, P., & Miklós, A. (2017). *Acoustics of organ pipes and future trends in the research.* Acoustics Today, 13(1), 10–18. — https://acousticstoday.org/wp-content/uploads/2021/08/Acoustics-of-Organ-Pipes-and-Future-Trends-in-the-Research-Judit-Angster-1.pdf
2. Fraunhofer IBP — *Pipe organ research publication archive* (Publica). — https://publica.fraunhofer.de/entities/publication/3f3c78da-0b11-4cb4-91a0-dad3cb289b52
3. Angster, J., Pitsch, S., & Miklós, A. (2004). *Development of an innovative open wind system for pipe organs.* CFA/DAGA 2004. — https://www.conforg.fr/cfadaga2004/master_cd/cd1/articles/000589.pdf
4. Fraunhofer IBP — *Open wind system research report bitstream.* — https://publica.fraunhofer.de/bitstreams/a5279bed-76e1-4333-ac24-27f4791b5ff2/download
5. Miklós, A., & Angster, J. — *Matching pipe organs to room acoustics.* AIP Physics Today (Quick Study). — https://physicstoday.aip.org/quick-study/matching-pipe-organs-to-room-acoustics
6. European Commission CORDIS — *DEMORGPIPE: Analysing the sound of pipe organs* (`G1ST-CT-2002-50267`). — https://cordis.europa.eu/article/id/84122-analysing-the-sound-of-pipe-organs
7. DEGA DAGA Proceedings — *DEMORGPIPE acoustic database & evaluation paper.* — https://pub.dega-akustik.de/DAGA_1999-2008/data/articles/002631.pdf
8. European Commission CORDIS — *INNOSOUND: A sound appreciation of pipe organ design* (`FP7-222104`). — https://cordis.europa.eu/article/id/92635-a-sound-appreciation-of-pipe-organ-design
9. European Commission CORDIS — *REEDDESIGN: Sound Design of Reed Organ Pipes with Innovative Tools* (`FP7-286539`). — https://cordis.europa.eu/project/id/286539/results
10. European Commission CORDIS — *SENSORGAN: Sensor system for detection of harmful environments for pipe organs* (`FP6-22695`). — https://cordis.europa.eu/project/id/22695/reporting
11. European Commission CORDIS — *Keeping the European organ heritage alive and well* (COLLAPSE & SENSORGAN overview). — https://cordis.europa.eu/article/id/87634-keeping-the-european-organ-heritage-alive-and-well
12. European Commission CORDIS — *MusicSphere: A Multimodal Approach for Digitizing, Analyzing, and Simulating Traditional Musical Organs* (Horizon Europe `101233618`). — https://cordis.europa.eu/project/id/101233618
13. Fraunhofer IDMT — *MusicSphere: Digital Twin of Musical Instruments.* — https://www.idmt.fraunhofer.de/en/institute/projects-products/projects/musicsphere-digital-twin-musical-instruments.html
14. MusicSphere Project Portal — *Pilots (St. Jakobus Ilmenau & Sint-Martinus Heers).* — https://musicsphere-eccch.eu/pilots/
15. Rucz, P. (2015). *Innovative methods for the sound design of organ pipes.* Ph.D. Thesis, BME Budapest. — http://www.hit.bme.hu/~rucz/pub/Rucz_-_PhD_Thesis.pdf
16. Rucz, P. (2009). *Determination of acoustic parameters of organ pipes by means of numerical techniques.* M.Sc. Thesis, BME Budapest. — http://www.hit.bme.hu/~rucz/pub/Rucz_-_Masters_Thesis.pdf
17. Rucz, P. — *Personal academic homepage & publications (BME).* — http://www.hit.bme.hu/~rucz/
18. Rucz, P., Trommer, T., Angster, J., Miklós, A., & Augusztinovicz, F. (2013). *Sound design of chimney pipes by optimization of their resonators.* JASA, 133(1), 529–537. — https://pubs.aip.org/asa/jasa/article/133/1/529/929588/Sound-design-of-chimney-pipes-by-optimization-of
19. Rucz, P., Augusztinovicz, F., Angster, J., Preukschat, T., & Miklós, A. (2014). *Acoustic behavior of tuning slots of labial organ pipes.* JASA, 135(5), 3056–3065. — https://pubs.aip.org/asa/jasa/article/135/5/3056/968189/Acoustic-behavior-of-tuning-slots-of-labial-organ
20. Rucz, P., Esteve Fontestad, E., Angster, J., & Miklós, A. (2025). *Wall losses in straight ducts with non-circular cross sections: a scaling rule of identical losses for wooden flue organ pipes.* Acta Acustica, 9, 10. — https://acta-acustica.edpsciences.org/articles/aacus/full_html/2025/01/aacus240117/aacus240117.html
21. University of Gothenburg — *Göteborg Organ Art Center (GOArt).* — https://www.gu.se/en/research/goteborg-organ-art-center-goart
22. Carlsson, T. (2002). *On Dynamic Behaviour of Wind Systems for Pipe Organs.* Ph.D. Thesis, Chalmers University of Technology / GOArt. — https://research.chalmers.se/en/publication/579
23. Cornell Center for Historical Keyboards — *Multi-Historic Wind System (GOArt collaboration).* — https://historicalkeyboards.as.cornell.edu/wind-system
24. ECHO European Cities of Historical Organs — *Göteborg Symposium / COLLAPSE Heritage.* — https://echo-organs.org/symposium-24-goteborg
25. KTH Stockholm (TMH) — *Musical Acoustics & Organ Pipe Measurement Tradition.* — https://www.speech.kth.se/music/acviguit4/part1.pdf
26. Liljencrants, J. — *Organ Acoustics, Sound Speed & Air Supply Technical Notes (Fonema).* — https://fonema.liljencrantz.se/soundspeed/soundspeed.html
27. Verge, M.-P. (1995). *Aeroacoustics of Confined Jets, with Applications to the Physical Modeling of Recorder-Like Instruments.* Ph.D. Thesis, TU Eindhoven / IRCAM. — https://pure.tue.nl/ws/files/3429613/445111.pdf
28. Hirschberg, A., et al. (1995). *Aeroacoustics of Wind Instruments (IRCAM Archive).* — http://articles.ircam.fr/textes/Hirschberg95c/
29. Verge, M.-P., Fabre, B., Hirschberg, A., & Wijnands, A. P. J. (1997). *Sound production in recorderlike instruments: I. Dimensionless amplitude of the internal acoustic field.* JASA, 101(5), 2914–2924. — https://pubs.aip.org/asa/jasa/article/101/5/2914/563484/Sound-production-in-recorderlike-instruments-I
30. Terrien, S., Blandin, R., Vergez, C., & Fabre, B. (2014). *Regime change thresholds in flute-like instruments: influence of the mouth pressure dynamics.* — https://arxiv.org/abs/1403.7487
31. University of Edinburgh — *Prof. D. Murray Campbell Publications.* — https://www.ph.ed.ac.uk/people/murray-campbell/publications
32. University of Edinburgh — *Prof. Stefan Bilbao & Acoustics and Audio Group.* — https://www.acoustics.ed.ac.uk/people/dr-stefan-bilbao/
33. University of Edinburgh — *The NESS Project Publications Archive.* — https://www.ness.music.ed.ac.uk/music-and-tools/publications.html
34. Bilbao, S., & Chick, J. (2013). *Finite difference time domain simulation for the brass instrument bore.* JASA, 134(5), 3860–3871 (PubMed). — https://pubmed.ncbi.nlm.nih.gov/24180795/
35. Bilbao, S., Harrison, R., et al. — *Passive time-domain modeling of acoustic tubes (HAL Archive).* — https://inria.hal.science/hal-03230082/document
36. van Walstijn, M., & Avanzini, F. (2007). *Modelling the mechanical response of the reed-mouthpiece-lip system.* Acta Acustica (Queen's University Belfast Repository). — https://pureadmin.qub.ac.uk/ws/files/2151828/aca07.pdf
37. Fischer, J. L., Bader, R., & Abel, M. (2016). *Aeroacoustical coupling and synchronization of organ pipes.* JASA, 140(4). — https://pubs.aip.org/asa/jasa/issue/140/4
38. Sawicki, J., Abel, M., & Schöll, E. (2017/2018). *Synchronization of organ pipes.* — https://arxiv.org/abs/1708.06571
39. ISMA 2019 (Detmold/Paderborn) — *International Symposium on Musical Acoustics Program (incl. Malte Kob / organ pipe vibroacoustics & directivity).* — http://isma2019.de/program.pdf
40. University of Paderborn — *Orgel 4.0 im Paderborner Dom (Digital Humanities / Spatial Organ Control).* — https://www.uni-paderborn.de/forschung/forschung-im-profil/digital-humanities/nachricht/expedition-wissenschaft-2023-orgel-40-im-paderborner-dom-1
41. Smith, J. O. — *Physical Audio Signal Processing: For Virtual Musical Instruments and Audio Effects* (Stanford CCRMA). — https://ccrma.stanford.edu/~jos/pasp/
42. Smyth, T., Abel, J., & Smith, J. O. — *Pressure-controlled reed valve / beating-reed research summary (ASA).* — https://acoustics.org/pressroom/httpdocs/146th/Smyth.htm
43. Välimäki, V. — *Aalto University Publications Archive (Digital Waveguides, Fractional Delays, Artificial Reverberation).* — http://users.spa.aalto.fi/vpv/publications/
44. Gabrielli, L., Tomassetti, S., Squartini, S., Zinato, C., & Guaiana, S. (2018). *A Multi-Stage Algorithm for Acoustic Physical Model Parameters Estimation* (Pipe Organ Physical Modeling). — https://arxiv.org/abs/1809.05483
45. Coltman, J. W. (1976). *Jet drive mechanisms in edge tones and organ pipes.* JASA, 60(3), 725–733. — https://pubs.aip.org/asa/jasa/article-pdf/60/3/725/12069745/725_1_online.pdf
46. Nolle, A. W. (1979). *Some voicing adjustments of flue organ pipes.* JASA, 66(6), 1612–1626. — https://pubs.aip.org/asa/jasa/article/66/6/1612/667760/Some-voicing-adjustments-of-flue-organ-pipes
47. Nolle, A. W. (1983). *Flue organ pipes: Adjustments affecting steady waveform.* JASA, 73(5), 1821–1832. — https://pubs.aip.org/asa/jasa/article/73/5/1821/669285/Flue-organ-pipes-Adjustments-affecting-steady
48. Pollard, H. F. (1999). *Tonal portrait of a pipe organ.* JASA, 106(1), 360–370. — https://pubs.aip.org/asa/jasa/issue/106/1
49. Yoshikawa, S. (1998). *Jet-wave amplification in organ pipes.* JASA, 103(5), 2706–2717. — https://pubs.aip.org/asa/jasa/article/103/5/2706/557666/Jet-wave-amplification-in-organ-pipes
50. Pykett, C. — *Swell Boxes and Swell Pedals (Part 1): Acoustic Measurements and Filtering.* — http://www.colinpykett.org.uk/swell-boxes-and-swell-pedals-part1.htm
51. Het Orgelpark Amsterdam — *Research Reports: The New Baroque Organ (Utopa Hyperorgan).* — https://www.orgelpark.nl/en/research-reports/the-new-baroque-organ
52. University of York — *Open Acoustic Impulse Response (OpenAIR) Library.* — https://www.york.ac.uk/physics-engineering-technology/research/communication-technologies/projects/open-acoustic-impulse-response-library/
53. MusicSphere Zenodo Dataset — *Room and Organ Acoustic Measurements of St. Jakobus Church Ilmenau, Part 1 (Omnidirectional RIRs).* — https://zenodo.org/records/19496982
54. MusicSphere Zenodo Dataset — *Room and Organ Acoustic Measurements of St. Jakobus Church Ilmenau, Part 2 (Spatial RIRs in SOFA).* — https://zenodo.org/records/19497219
55. MusicSphere Zenodo Dataset — *Room and Organ Acoustic Measurements of St. Jakobus Church Ilmenau, Part 3 (Individual Pipe Tones).* — https://zenodo.org/records/19497225
56. MusicSphere Zenodo Dataset — *Room and Organ Acoustic Measurements of Sint-Martinus Church Heers, Part 1 (152-position SRIRs).* — https://zenodo.org/records/22686848
57. RWTH Aachen (IKS) — *Aachen Impulse Response (AIR) Database.* — http://www.iks.rwth-aachen.de/forschung/tools-downloads/databases/aachen-impulse-response-database/
58. University of Cambridge (Centre for Music and Science) — *The ORgAN Dataset.* — https://cms.mus.cam.ac.uk/explore/organ-dataset/
59. Zenodo Record — *Exploring the Classification of Pipe Organ Sounds: Recognizing Instruments, Organ Types, and Registrations.* — https://zenodo.org/records/17498163
60. Zenodo Record — *MODAVIS Pipe Organ Dataset (POD) / OrgMap / OrgRec.* — https://zenodo.org/records/22698744
61. Organ Historical Society — *The Pipe Organ Database.* — https://pipeorgandatabase.org/
62. Philharmonia Sound Samples — *Open-Source Python/PyTorch Dataset Wrapper.* — https://github.com/hugofloresgarcia/philharmonia-dataset
63. University of Iowa Electronic Music Studios — *Musical Instrument Samples (MIS).* — https://theremin.music.uiowa.edu/mis.html
64. Spotify Research — *OpenMIC-2018: An Open Dataset for Multiple Instrument Recognition.* — https://research.atspotify.com/publications/openmic-2018-an-open-dataset-for-multiple-instrument-recognition
65. Music Technology Group (UPF) — *Freesound Datasets (FSD50K / Organ Ontology Explorer).* — https://fsannotator.upf.edu/fsd/explore/%252Fm%252F013y1f/?page=36
66. Lars Palo — *Creative Commons GrandOrgue Virtual Pipe Organ Sample Sets (Bureå, Piteå).* — https://familjenpalo.se/vpo/download/
67. Piotr Grabowski — *Friesach Eisenbarth Freeware Pipe Organ Sample Set.* — https://piotrgrabowski.pl/friesach/
68. Jeux d'Orgues — *Creative Commons French Historical Pipe Organ Sample Sets.* — https://jeuxdorgues.com/
69. GrandOrgue Community — *Open-Source Sample Sets Directory (GitHub Wiki).* — https://github.com/GrandOrgue/grandorgue/wiki/Sample-Sets
