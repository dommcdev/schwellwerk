# Proceedings and thesis mining: overlooked organ-synthesis work

**Research note, 16 December 2026.** This is a targeted primary-source survey of DAFx, SMC, ICMC and international theses, intended to extend—not repeat—`research/deep-dives/synthesis-lineage.md`. It emphasizes methods, equations, reported tests and what those tests do *not* establish. Page references below use the printed page numbers when visible; section/table/figure references supplement them where pagination is unclear. PDFs retrieved for inspection are kept in `findings/proceedings-work/`; that directory is research scratch space, not part of the findings deliverable.

## Findings at a glance

1. **The proceedings literature is not empty, but it is fragmented by the meaning of “organ.”** DAFx has at least (a) direct organ emulation (Hammond), (b) calibration of commercial-style pipe-organ physical models, (c) reed–bore parameter studies, and (d) wind-instrument models whose equations apply to pipes. ICMC search results skew toward organ performance/electronics rather than sound-generation algorithms. SMC contains a genuinely organ-specific ICA study, but it is not a broad synthesis benchmark.
2. **The most actionable open synthesis result is the DAFx parameter-estimation pipeline**: learned global proposals, acoustic-metric candidate selection, then stochastic local search (Gabrielli et al., arXiv full text, §§II–IV). It demonstrates large improvements in its own metrics and a 14-listener rating comparison for a proprietary 58-parameter model. It does not establish robust cross-organ generalization or runtime rendering performance.
3. **The 2022 DAFx reed-induced-flow paper points to control parameters, not a complete organ-sound validation.** It is important for identifying where reed/flow models are sensitive and how to expose useful controls, but the accessible abstract and citation record alone do not justify quoting numerical results. The PDF itself must be examined before implementation-level claims.
4. **Theses contribute substantially more than most conference papers**: Rucz’s BME dissertation covers organ-specific flue/reed resonators and validation; Verge’s TU Eindhoven thesis is foundational jet/pipe aeroacoustics; Skordos’s MIT thesis is a computational fluid-dynamics route; Rioux’s IRCAM thesis connects voicing and sound quality. These are not all synthesis recipes, but they define constraints and validation targets that a synth paper may omit.
5. **Evidence gaps matter.** No retrieved proceedings study provides a modern, controlled comparison of sampled playback, additive/wavetable, and physical organ synthesis at equal sound quality and documented CPU/polyphony. The literature also lacks an established organ-specific perceptual threshold for loop repetition or a reproducible cross-rank interaction benchmark.

## Search protocol and scope

Searches covered exact phrases and variants: *pipe organ*, *organ pipe*, *organ sound synthesis*, *Hammond organ synthesis*, *flue pipe*, *reed-induced flow*, *digital waveguide organ*, *parameter estimation*, and *self-sustained organ pipe*. Sources were pursued through proceedings indexes, HAL/arXiv primary full-text records, University of Michigan’s ICMC proceedings repository, publisher/repository records, and thesis repositories. Primary text was inspected where it was directly retrievable; search snippets and bibliographic records are explicitly treated as discovery leads only.

This is a **systematic targeted mining pass, not proof of exhaustiveness**. DAFx has an online searchable archive; ICMC has a large searchable digitized archive. The older SMC05 archive is indexed but its paper files were not successfully retrieved in this environment. Some institutional sites also rate-limit or block direct downloads. A title appearing in a catalogue is not evidence that its full text was read.

## 1. DAFx papers with direct or close relevance

### 1.1 DAFx 2011: efficient Hammond tonewheel synthesis

Jussi Pekonen, Tapani Pihlajamäki and Vesa Välimäki, “Computationally Efficient Hammond Organ Synthesis,” DAFx-11, Paris (2011), paper #49. The DAFx archive provides the primary PDF, and Aalto’s companion page links poster material and project context. The paper’s target is an **electromechanical tonewheel organ**, not a pipe organ; it belongs in the survey because it addresses an organ-family synthesis architecture and exposes the trade between explicit components and efficient computation.

The title and archive listing establish scope, but I could not retrieve the full paper PDF from the archive host during this pass. Therefore I do **not** quote its equations, implementation details, or computational measurements here. This is an important retrieval gap: the work is likely valuable for phase, key-click/contact, tonewheel leakage and vibrato/chorus lineage, but claims about those particulars need page-level inspection of the actual paper.

Primary record: [DAFx-11 paper #49 (PDF)](https://www.dafx.de/paper-archive/2011/Papers/49_e.pdf); [Aalto companion page](https://research.spa.aalto.fi/publications/papers/dafx11-hammond/). The paper archive labels it *Computationally Efficient Hammond Organ Synthesis* and identifies the authors and DAFx-2011 ([archive search result](https://www.dafx.de/paper-archive/search?years%5B%5D=2011)).

### 1.2 DAFx 2017 / 2018 full article: fitting an organ physical model from sound

Leonardo Gabrielli, Stefano Tomassetti, Stefano Squartini, Carlo Zinato and Stefano Guaiana, “A Multi-Stage Algorithm for Acoustic Physical Model Parameters Estimation,” full text [arXiv:1809.05483v2](https://arxiv.org/html/1809.05483v2). The method extends earlier DAFx work and is applied to a patented digital-waveguide organ model. The paper is particularly valuable because it reports both objective acoustic metrics and a listening test, rather than merely proposing parameter estimation.

#### Model and fitting pipeline

The target is a parameter vector \(\boldsymbol{\theta}\) for a synthesizer \(f\), producing \(\hat{s}[n]=f(\boldsymbol{\theta})\). The pipeline has three stages (§II, Fig. 1):

* **Neural Stage (NS):** multiple fully connected networks predict alternative parameter vectors from hand-crafted acoustic features. The authors deliberately avoid relying only on coarse log-mel/STFT features: harmonic amplitudes, attack/sustain descriptors and periodic-to-stochastic ratio carry pipe-specific information (§II-B; §III-D, Table I).
* **Selection Stage (SS):** render each proposal and select with one or more acoustic metrics. For candidates \(i\), the paper writes \(d_i=\sum_{k=1}^K a_kJ_k(s,\hat{s}_i)\) (§II-C, Algorithm 1). The weights are designer-selected, not learned perceptual constants.
* **Random Iterative Search / MORIS:** sparsely perturb normalized parameters near the current best candidate, retaining a perturbation only if objective distance improves. The paper expresses the update as \(\boldsymbol{\theta}_i=\mu d_i\cdot(\boldsymbol{\theta}_b\circ[\mathbf r\circ\mathbf g])\) (Eq. 1, §II-D), where \(\mathbf r\) gates a random subset and \(\mathbf g\) is Gaussian. The typeset equation is potentially ambiguous if read as the entire candidate assignment: the surrounding text describes perturbing the best vector; reproduce the algorithm from the paper’s Algorithm 2, rather than implementing that compact expression literally. MORIS uses a weighted sum \(d_i=\sum_k b_kJ_k(s,\hat{s}_i)\) (Eq. 2).

The physical engine is a 58-parameter model (§III-B). Its tonal path uses a fundamental oscillator plus a squared/offset-removed second harmonic, separate envelopes and clipping/gains, then feedforward comb filtering and static nonlinearity; a bandpass limits added harmonics. A pink-noise source passes through a feedback delay network and nonlinear clipping to create periodically pulsed (“granulated”) pipe noise. Pitch perturbation emulates attack turbulence. A passive digital waveguide models bore loss and dispersion. Crucially, the paper says parameters are time-invariant after note onset: its model does **not** offer continuous post-onset expression control (§III-B). This is a model limitation, not a general conclusion about pipes.

#### Metrics (and a caution about scale)

For steady state the harmonic mean-square distance is
\[
H_L=\frac{1}{L}\sum_{\ell=1}^{L}\left(S_1(\ell\omega_0)-S_2(\ell\omega_0)\right)^2
\tag{3}
\]
with a target-amplitude-weighted form \(H_L^W\) in Eq. (4). Attack envelope distance is
\[
E_D=\sum_{n=0}^{T_s}\left(|\mathcal H(s_1[n])|-|\mathcal H(s_2[n])|\right)^2,
\tag{5}
\]
where \(\mathcal H\) denotes the Hilbert transform (§III-E). These are useful diagnostics, not perceptual units. In particular, the weighted equation as extracted from HTML has ambiguous parenthesization; consult the typeset PDF before copying it into code. The raw squared envelope metric depends on signal scaling and duration.

#### Dataset, results and limits

The authors trained on “contrived” tones generated by the same model and tested both those and “non-contrived” recordings from dry near-field Caen samples (§III-C). Recorded targets came from the Caen/Cavaillé-Coll sample set; 8′ stops span fundamentals 43.7–2960 Hz (§IV-B). This is a strong design choice: the non-contrived data probes model mismatch rather than merely testing interpolation inside the model’s own output space.

Across examples, MORIS reduced harmonic distances versus NS and SS; some contrived Principal/Flute cases reach around 0.5–1 dB on the paper’s reported metrics, while several non-contrived cases remain multiple dB or much worse (Table III, §IV-B). The authors interpret contrived-versus-recorded differences as evidence of model limitations. This is more defensible than treating low distance on generated targets as proof of realism.

The listening experiment was MUSHRA-inspired. It initially involved 20 participants, of whom six were excluded for failing the hidden-reference reliability criterion; the reported analysis uses 14 participants (§IV-C, Table V). Average scores were 49.7 for the earlier CNN output and 65.9 for the proposed multi-stage output; mean within-subject difference 16.2. The text reports statistical significance with \(p=0.1\), an unusually permissive threshold/possibly a typesetting issue. Do not silently report this as conventional \(p<0.05\) evidence. The sample is small, the test includes a hand-degraded anchor, and the proposal is compared to CNN—not to recorded playback, expert manual voicing, or another synthesis family. The authors themselves call the workflow impact assessment informal (§IV-D).

**Schwellwerk implication:** reuse the *methodology*—a small global proposal set followed by model-rendered metric selection and bounded local search—for offline fitting. Build metrics around separately measured sustain partials, attack envelopes and noise. Do not adopt the specific 58-parameter model as validated pipe physics, and do not claim the reported quality implies real-time efficiency: optimization rendered four-second waveforms and took seconds per iteration on an i7 CPU (§IV-A), while no real-time voice budget is given.

### 1.3 DAFx 2022: reed-induced flow and control parameters

Juliette Chabassier and Roman Auvray, “Control Parameters for Reed Wind Instruments or Organ Pipes with Reed Induced Flow,” DAFx20in22, Vienna. The proceedings record and author-repository record identify the work as a synthesis study about tuning physical parameters of a pipe coupled to a reed. The public HAL record supplies the full-paper link ([record](https://hal.science/hal-03794382); [PDF](https://hal.science/hal-03794382/file/DAFx20in22_paper_42.pdf)); the proceedings index lists it on its 2022 page-2 listing.

The abstract-level claim is narrow: sound synthesis of a reed-coupled pipe requires careful adjustment of physical parameters, and the paper addresses control parameters for reed wind instruments / organ pipes with reed-induced flow. HAL access presented an anti-bot interstitial during this pass, and the DAFx PDF host did not complete a download. **I have not verified its equations, numbered pages, test data, or numerical conclusions.** Do not infer from the title that it models a complete beating-reed organ pipe or validates a full reed stop. This paper is a priority for a follow-up primary-text retrieval; it is directly relevant to the difficult distinction between a reed as an excitation source and a reed whose flow is coupled to a resonator.

### 1.4 DAFx references that are often misclassified

Searches also surfaced papers about general wind-instrument physical modeling and acoustics, as well as Hammond vibrato/chorus modeling. These can inform components (waveguides, modal control, rotating-speaker effects), but are not evidence of pipe-organ synthesis unless the paper actually tests an organ pipe. Classify by the tested source, not by a bibliography containing “organ.”

## 2. SMC: one organ-specific ICA line, insufficiently retrievable

The SMC05 proceedings index lists Patricio da Silva and Adolfo Maia Jr., “Constrains [sic] on the Model for Self-Sustained Sounds Generated by Organ Pipe Inferred by Independent Component Analysis E…” ([SMC05 papers index](http://smc.afim-asso.org/smc05/papers.html)). A related 2011 journal article, “Modeling and Generating Organ Pipes Self-Sustained Tones by Using ICA,” is cited in `research/deep-dives/synthesis-lineage.md`, which already describes its narrow three-component oscillator claim and limited validation.

The SMC05 title indicates an earlier constraint-inference step, not an independent general synthesis validation. I could not retrieve its primary paper or confirm whether the journal paper reproduces or supersedes it. Consequently, **do not count the conference and journal records as two independent demonstrations** until their model, dataset and experiments are compared. The key follow-up is to acquire the SMC05 PDF, verify the exact title/authors/pages, and trace its equations into the journal version.

## 3. ICMC: distinguish pipe-organ performance systems from pipe synthesis

The University of Michigan ICMC archive indexes Christophe d’Alessandro et al., “The ORA Project: Audio-Visual Live Electronics and the Pipe Organ” (ICMC 2009) ([record](https://quod.lib.umich.edu/i/icmc/bbp2372.2009.108/--ora-project-audio-visual-live-electronics-and-the-pipe-organ?view=image)). This is a primary ICMC record, but the title and metadata concern a live-electronics/visual system with a pipe organ, not necessarily a synthetic pipe voice. It belongs in a survey of organ-related computer music, but should not be counted as an organ-synthesis algorithm absent evidence in its full text.

Other ICMC hits were similarly performance, augmented-instrument or composition work. The appropriate negative finding is **not** “ICMC has no organ work”; it is that this pass did not establish a primary-text ICMC paper proposing and validating a general virtual pipe-organ synthesis method. Archive text access is uneven (one direct full-text endpoint returned HTTP 403), so this is a bounded finding.

## 4. Theses and dissertations: primary technical foundations

### 4.1 Péter Rucz, *Innovative Methods for the Sound Design of Organ Pipes* (BME PhD)

Full dissertation: [BME-hosted PDF](http://www.hit.bme.hu/~rucz/pub/Rucz_-_PhD_Thesis.pdf). The repository/searchable full-text table of contents identifies organ-specific chapters on labial-pipe models, tuning-slot pipes, and “Modeling the resonators of reed organ pipes” (Chapter 8, beginning around p. 101). The existing organ research notes cite this thesis for an extended one-dimensional transmission-line treatment, FEM-derived radiation impedance for flared ends, and a reduced shallot length correction; those claims are from prior local work and are not recounted here as fresh verification.

The essential synthesis lesson is the distinction between **resonator characterization** and **self-sustained sound generation**. Transfer-function/resonator work can improve spectral prediction, but it does not by itself supply jet or reed excitation, attack, or dynamic control. The thesis’s own outlook reportedly identifies attack synthesis and strongly coupled reed mechanics/flow/acoustics as further work—an unusually candid statement of the gap between a well-characterized pipe resonator and a complete playable synthesis model. Before quoting specific equation numbers or error values from this dissertation, consult its printed pagination; this pass used the repository full-text listing and existing note citations, not a fresh line-by-line examination of every chapter.

### 4.2 Michel-Pierre Verge, *Aeroacoustics of Confined Jets, with Applications to the Physical Modeling of Recorder-Like Instruments* (TU Eindhoven, 1995)

Thesis record: [DOI 10.6100/ir445111](https://doi.org/10.6100/ir445111). It is foundational for jet-drive flue-instrument models. Its relevance to organ synthesis is mechanistic rather than a demonstration of a whole organ: flue pipes and recorders share a jet/edge oscillator, but the geometry, wind supply, voicing and pipe-scale regime differ. Use its jet-delay/feedback reasoning as candidate model structure; calibrate and validate against organ recordings rather than assuming recorder validation transfers unchanged.

The thesis was identified in the repository and cited in the existing physical-modeling note; no new page-specific equations or organ listening-test results were verified in this pass. That is a clear evidence boundary, not a claim that the thesis lacks them.

### 4.3 Paul A. Skordos, *Modeling Flue Pipes: Subsonic Flow, Lattice Boltzmann, and Parallel Distributed Computers* (MIT PhD, 1995)

Full-text record: [MIT DSpace PDF](https://dspace.mit.edu/bitstream/1721.1/36534/2/32890577-MIT.pdf). This is an unusually relevant computational-fluid-dynamics thesis, but its principal contribution is a high-fidelity numerical model and computational methods—not a deployable real-time VPO voice. Its strategic value is as an offline reference for reduced-order excitation models and for checking whether simplified jet/pipe equations reproduce onset and regime changes.

Specific grid sizes, boundary conditions, stability constraints and compute cost require page-level extraction from the thesis. They are deliberately not paraphrased here without verification. A useful future comparison is to fit a reduced-order model to the thesis simulation, then compare against measured organ-pipe onset/steady-state data; the numerical solver alone is not perceptual validation.

### 4.4 Valérie Rioux, *Sound Quality of Flue Organ Pipes* (IRCAM, 2001)

Full thesis PDF: [IRCAM article repository](http://articles.ircam.fr/textes/Rioux01b/index.pdf). The thesis directly addresses voicing and sound quality, making it valuable for target construction and evaluation even where it does not propose a digital synthesizer. The ending transient and its overlap with room reverberation are highlighted as often neglected in organ-pipe descriptions. For Schwellwerk, this supports treating release/offset as a measured event and separating direct pipe behavior from room tail where possible.

The repository copy is a primary source, but no precise page-level quantitative claim is made here because I did not fully inspect the PDF’s experimental chapters. Do not attribute a particular psychoacoustic ranking or voicing law to Rioux without checking the relevant page and protocol.

### 4.5 What theses add that proceedings do not

Across the thesis records, a consistent sequence emerges:

1. Determine passive resonator properties and radiation.
2. Characterize the nonlinear source (jet or reed) and its coupling to the resonator.
3. Fit parameters to measured pipes; geometry alone is not a complete timbre specification.
4. Validate transient, sustain, release and out-of-sample pipes separately.
5. Treat computational-fluid models as offline references unless a reduced model has explicit real-time measurements.

This is a synthesis of the verified scope and the prior local research notes, not a single thesis’s theorem.

## 5. Synthesis and engineering implications

### What appears genuinely reusable

* **Offline fitting can be a first-class product feature.** Gabrielli et al. show a practical coarse-to-fine workflow: learned initial parameters, metric-based selection, then stochastic refinement. The fitting engine can be expensive because it runs during authoring, not in the callback.
* **Feature design should encode pipe knowledge.** Harmonic amplitudes and trajectories, periodic/stochastic energy, and attack envelopes outperform an undifferentiated “audio embedding” as interpretable fit targets in this use case. They still need rank-family-specific extensions (e.g., odd-harmonic-aware Bourdon metrics).
* **Model error is useful information.** Large residuals for recorded non-contrived stops indicate missing model degrees of freedom. A sound-design tool should expose the residual (attack noise, spectral dips, inharmonic components, modulation) rather than force parameters to counterfeit it.
* **Keep source, resonator and room independently testable.** The thesis and DAFx evidence spans jet/reed excitation, pipe resonators, output radiation and captured recordings. A model that matches the final reverberant recording can be wrong about the pipe; conversely, a dry near-field match need not sound right in a church.
* **Treat attack, sustain and release as different identification problems.** A per-partial attack metric is not a release model, and steady-state harmonic matching cannot validate note-off behavior.

### What is not established

* **No “samples beaten” result.** The DAFx listener study compares two model-fitting outputs, not the physical model against the reference PCM as a competing renderer.
* **No broad organ-family generalization.** Caen examples cover several stop families, but one instrument/sample set does not establish transfer across historical styles, pressure systems, voicing or recording position.
* **No real-time polyphony claim.** Offline fitting time is not the per-voice cost of rendering; papers need target CPU, buffer, sample rate, voice mix and worst-case callback data.
* **No universal linearity or independence claim.** The existence of a fitted signal model or one-pipe physical model does not rule out shared-wind effects, inter-pipe coupling or acoustic synchronization in specific conditions.
* **No independent confirmation of the ICA “three modes” story.** Until the SMC and journal versions are compared and stimuli/protocol are independently reproduced, treat it as an interesting hypothesis.
* **No evidence that organ-related ICMC work equals organ synthesis research.** Live electronics, augmentation, spatialization and composition are valuable, but answer different questions.

## 6. Prioritized follow-up retrieval and experiments

1. **Retrieve and inspect DAFx 2022 paper 42** via a human-accessible HAL/DAFx mirror. Record printed page/figure citations, state equations, parameter definitions, model assumptions and any stability/sensitivity analysis. Do not cite only the abstract.
2. **Read the DAFx-11 Hammond PDF from a working mirror.** Extract oscillator/bandlimiting formulation, phase handling, key click, leakage, and the measured/estimated computation reduction; identify whether its “efficient” claim has reproducible timing.
3. **Download SMC05 ICA paper** from its proceedings index or author repository; compare its methods and data directly with the 2011 JSIP paper and separate claims from replication.
4. **Page-audit the four theses** in a stable workspace copy: Rucz (reed model, radiation impedance, validation), Verge (jet/edge feedback and geometry), Skordos (numerics and compute), Rioux (voicing measures and offset). Record thesis edition, printed page and PDF page because front matter often shifts them.
5. **Ablation benchmark the DAFx-style fit pipeline:** same held-out pipe with NS only, metric selection, local search, and a PCM reference. Report attack/sustain/release separately and include listener confidence intervals. Use proper stopping/odd-harmonic metrics for closed pipes.
6. **Cross-domain held-out test:** fit on one stop / one rank and evaluate adjacent notes, another stop in the same family, then a different organ. This distinguishes interpolation from transfer.
7. **Quantify model-versus-sample runtime** only after quality matching. Report p99.9 and worst callback duration, memory, voice count and buffer/sample-rate; offline optimizer seconds are not relevant to this number.

## Source register

### Proceedings / articles

* Pekonen, J., Pihlajamäki, T. & Välimäki, V. (2011). “Computationally Efficient Hammond Organ Synthesis.” DAFx-11, paper #49. [Primary proceedings PDF](https://www.dafx.de/paper-archive/2011/Papers/49_e.pdf); [Aalto companion](https://research.spa.aalto.fi/publications/papers/dafx11-hammond/). PDF inaccessible during this pass; bibliographic lead only.
* Gabrielli, L. et al. (2018; DAFx lineage, full version). “A Multi-Stage Algorithm for Acoustic Physical Model Parameters Estimation.” [Full text, arXiv HTML](https://arxiv.org/html/1809.05483v2). Primary text inspected; equations cited by section and equation number.
* Chabassier, J. & Auvray, R. (2022). “Control Parameters for Reed Wind Instruments or Organ Pipes with Reed Induced Flow.” DAFx20in22. [HAL record](https://hal.science/hal-03794382); [PDF](https://hal.science/hal-03794382/file/DAFx20in22_paper_42.pdf). Primary PDF blocked by anti-bot in this pass; abstract-level only.
* da Silva, P. & Maia Jr., A. “Constrains on the Model for Self-Sustained Sounds Generated by Organ Pipe Inferred by Independent Component Analysis.” SMC05 index: [conference papers page](http://smc.afim-asso.org/smc05/papers.html). Primary full text not retrieved.
* d’Alessandro, C. et al. (2009). “The ORA Project: Audio-Visual Live Electronics and the Pipe Organ.” ICMC proceedings record: [University of Michigan](https://quod.lib.umich.edu/i/icmc/bbp2372.2009.108/--ora-project-audio-visual-live-electronics-and-the-pipe-organ?view=image). Relevant to augmented organ practice; not counted as a synthesis model.

### Theses

* Rucz, P. *Innovative Methods for the Sound Design of Organ Pipes*, PhD thesis, Budapest University of Technology and Economics. [Full PDF](http://www.hit.bme.hu/~rucz/pub/Rucz_-_PhD_Thesis.pdf).
* Verge, M.-P. *Aeroacoustics of Confined Jets, with Applications to the Physical Modeling of Recorder-Like Instruments*, PhD thesis, TU Eindhoven (1995). [DOI](https://doi.org/10.6100/ir445111).
* Skordos, P. A. *Modeling Flue Pipes: Subsonic Flow, Lattice Boltzmann, and Parallel Distributed Computers*, MIT PhD thesis (1995). [MIT DSpace PDF](https://dspace.mit.edu/bitstream/1721.1/36534/2/32890577-MIT.pdf).
* Rioux, V. *Sound Quality of Flue Organ Pipes* (2001). [IRCAM PDF](http://articles.ircam.fr/textes/Rioux01b/index.pdf).

### Local material intentionally not duplicated

For previously researched organ-synthesis foundations, including Márkus/Bank signal models, the 2011 ICA journal paper, Aeolus, SMS, physical-model patent lineage and Gabrielli’s earlier context, see [`research/deep-dives/synthesis-lineage.md`](synthesis-lineage.md) and the existing topic notes. This report adds proceedings/thesis discovery and distinguishes bibliographic leads from newly verified primary text rather than repeating that archive.
