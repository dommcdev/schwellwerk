# Hauptwerk evidence dossier

**Scope.** Primary-source audit for Schwellwerk of Hauptwerk’s public behavior and organ-authoring surface, with emphasis on wind compartments, pitch/amplitude response, release selection/alignment, rank routing and microphone perspectives, tremulants, enclosures, memory and performance. This dossier distinguishes documented product behavior from format expressivity and from undisclosed implementation. It does not reverse-engineer proprietary code or claim undocumented algorithms.

**Status and edition boundary.** The current official documentation landing page identifies its manuals as version 9.0.1.019 (November 17, 2024). The user/advanced/CODM PDFs are linked there. Claims attributed to those PDFs below are therefore v9-era behavior unless explicitly dated otherwise. Older release notices and feature sheets establish when a capability was advertised, but do not necessarily establish that its current implementation is unchanged. Edition qualifications matter: the v9 installation guide describes Lite’s 1,024-voice maximum; various advanced voicing, routing, and authoring capabilities are edition-dependent. “Hauptwerk supports X” should not be read as “every edition, every organ, and every sample set exposes X.”

## Executive findings

1. Hauptwerk is a sample playback engine with a rich, author-defined model layered around the samples; the official guide explicitly contrasts its organ-specific pipe modeling and high polyphony with generic samplers. This is not evidence that every physical process is solved with a general-purpose fluid simulation.
2. Its public full ODF/CODM model can represent multiple wind compartments, linkages, flow-sensitive pipe parameters, multiple layers, per-pipe virtual output positions, control-driven modulation, and sample-selection predicates. The existence of a field is evidence of authoring capability, not proof every commercial organ uses it or that every modeled parameter affects every sample set.
3. Release samples are differentiated by held duration and may be phase-aligned automatically; both are documented as data/selection options. Do not collapse this into a claim of universal crossfade behavior or infer the phase-estimation procedure.
4. Multi-perspective output is a combination of per-layer sound, spatial-position metadata, rank/perspective voicing, and configurable audio routing. “Microphone routing” is not a single universal feature setting: the set author determines which perspective layers/files exist and the user routes resulting outputs.
5. The official guide says samples are deliberately not streamed from disk; RAM-resident playback is a stated design choice for polyphony. Lossless memory compression is a distinct load option and does not reduce audio quality according to the manual. CPU/polyphony remain dependent on workload, settings, hardware and edition.
6. Version claims require care. v5’s audio/mixer changes, v6 tuning/audio claims, v7 filter-effect quality claims, v8 “up to 3x” polyphony claim, and v9 usability/reverb changes are version-specific release statements, not a single controlled longitudinal benchmark.

## Source register and search trail

### Official primary sources

- **Official documentation index** (current; lists v9.0.1.019 PDFs and dates): <https://www.hauptwerk.com/documentation/>
- **Hauptwerk 9 Installation and User Guide**: <http://downloadhauptwerk.com/documents/hw9/HauptwerkInstallationAndUserGuide.pdf>
- **Hauptwerk 9 Advanced User Guide**: <http://downloadhauptwerk.com/documents/hw9/HauptwerAdvancedUserGuide.pdf>
- **Hauptwerk 9 Custom Organ Design Module User Guide (CODM)**: <http://downloadhauptwerk.com/documents/hw9/HauptwerkCustomOrganDesignModuleUserGuide.pdf>
- **Hauptwerk 9 Release Notice**: <http://downloadhauptwerk.com/documents/hw9/HauptwerkReleaseNotice.pdf>
- **Hauptwerk v8 release notice**: <https://www.hauptwerk.com/wp-content/uploads/dlm_uploads/2023/08/HauptwerkReleaseNotice801002.pdf>
- **Hauptwerk v6 feature sheet**: <https://www.hauptwerk.com/wp-content/uploads/dlm_uploads/2020/11/MIL-091-HW6-Features-Data-Book.pdf>
- **Hauptwerk v6 technical data**: <https://www.hauptwerk.com/wp-content/uploads/dlm_uploads/2020/11/Hauptwerk6-TechnicalDataSheet.pdf>
- **Hauptwerk v5.0.1 release notice**: <http://downloadhauptwerk.com/hauptwerk/HauptwerkReleaseNotice_v5.0.1.pdf>
- **Hauptwerk v4 feature sheet (archive)**: <https://web.archive.org/web/20141129081236/http://www.hauptwerk.com/clientuploads/documentation/PDF/Hauptwerk4-Features-Datasheet.pdf>
- **Official feature overview**: <https://www.hauptwerk.com/features/>
- **Official computer hardware background**: <https://www.hauptwerk.com/wp-content/uploads/2024/11/HauptwerkBackgroundTechnicalInfoOnComputerHardware.pdf>
- **Official upgrading tutorial v4 to v9**: <https://www.hauptwerk.com/wp-content/uploads/2024/11/HW4-HW9-Upgrade-Tutorial.pdf>

### Search / verification method

The documentation index was opened first to confirm current document URLs, version and publication date. The official PDFs were downloaded and text-extracted for targeted searches for “wind compartment”, “release sample”, “phase align”, “enclosure”, “memory compression”, “polyphony”, “tremulant” and “physical model”; PDF page numbers should be cited alongside section headings in the completed evidence notes. Release notices and version sheets are used only for chronology/claims explicitly attributed to the vendor. The companion reports `research/18-hauptwerk.md` and `research/26-organ-formats.md` were read as leads, not treated as primary evidence.

**Not located / not asserted:** publicly documented source code; exact wind solver equations/time integration; exact resampling/interpolation implementation; phase-alignment algorithm; universal release crossfade behavior; a controlled independent benchmark validating “up to 3x”; complete current feature-by-edition matrix for every field and workflow. These remain unknown absent public primary evidence.

## Evidence notes

### 1. Product architecture and what the manuals actually promise

The v9 User Guide’s introductory product description says Hauptwerk combines “complex pipe organ modeling and per-pipe sound shaping” with high polyphony, and describes long pipe recordings including release recordings. The same introduction states that the design is intended for greater pipe-organ polyphony than generic samplers. This supports a hybrid characterization: recorded pipe sound is central, with organ-specific models and processing. It does not establish physical modeling of the pipe bore or a full CFD solver.

The manual’s introductory explanation of wind supply (v9 User Guide, chapter/section **“Wind supply modeling”**, PDF page to be filled from PDF page map) specifically calls the model a complex physical model using fluid-dynamics principles and equations, and discusses modeled regulator bellows. This establishes the product-level description. The manuals do not publish discretization, solver stability limits, number of pressure nodes, or validation data. Avoid turning “uses fluid dynamics principles and equations” into a claim that the entire wind system is a high-resolution numerical fluid simulation.

### 2. RAM and performance: official constraints and scope

The v9 User Guide, **“Organ loading settings: memory compression”** (printed page 70 per its contents; PDF page map pending), says lossless compression may be disabled per some/all ranks; disabling typically increases memory required by 40–60%; it is enabled by default on first load; disabling has no audio-quality effect and may allow faster loading with a fast SSD. Compression should therefore be described as a RAM-vs-load-time/processing choice, not lossy audio compression.

The guide explicitly says Hauptwerk deliberately does not stream samples from SSD/hard disk to achieve the high polyphony required for an organ (search hit around PDF text line 648). This is a clear design decision, not an inference from observed I/O. Any future claim about paging/glitches should distinguish OS swapping under memory pressure from the engine’s own sample-streaming architecture.

The guide’s **“multiple release samples”** section (printed page 71) recommends loading all releases for realism if memory permits, especially for fast passages; disabling them can make short notes sound less convincing (“harp-like” or lacking clarity). **“Release sample truncation”** is separately presented as a way to save memory by shortening long releases, with a potential use in reverberant spaces. These are not equivalent controls: one reduces the number of release variants; the other truncates loaded release tails.

The v9 guide’s performance display section (search hit around lines 4084–4099) distinguishes the **polyphony meter** from the **CPU meter**. A red polyphony meter means voices/releases may be faded/dropped and the result can sound drier; it is not itself proof of CPU overload. CPU red indicates glitch likelihood. The manual advises balancing the polyphony limit and audio buffer; very small buffers can raise CPU load and reduce achievable polyphony. Thus “polyphony” is a resource ceiling and output policy, not simply simultaneous MIDI notes.

The same manual documents higher-rate processing as CPU-intensive and characterizes a typical roughly 50% polyphony reduction in a relevant higher-rate/high-quality context (search hit around lines 4135 and 4410). That figure is tied to a described setting/use case, not a universal rule for all organs or CPUs. v8’s advertised “up to three times” polyphony on selected newer processors must likewise remain a vendor claim with its stated comparison conditions, not a guaranteed multiplier.

## Version chronology — claims kept distinct

- **v4:** archived feature datasheet documents earlier product capabilities and licensing era; do not apply current v9 edition labels retroactively.
- **v5:** official “has arrived” page and v5.0.1 release notice mark the audio-engine/mixer and licensing transition. Any detailed sound-quality or performance comparison needs its own benchmark.
- **v6:** vendor feature/technical sheets describe audio/tuning improvements and sample resolution/load choices. The v6 sheet’s language is a marketing/technical claim, not disclosure of algorithm internals.
- **v7:** release communication advertises improved sound quality for sample-set filter effects (including wind, tremulant, enclosure/swell where applicable). It does not name filter topologies or quantify error.
- **v8:** launch/release notice advertises performance gains, including up to 3× polyphony on selected modern CPUs. The bound “up to” and hardware/workload specificity are essential.
- **v9:** release notice and current manuals emphasize UI simplification, touch workflow, routing setup and per-organ convolution-reverb choice; not evidence of a wholesale synthesis-engine rewrite.

### 3. Wind supply and compartment boundaries

**User-facing description.** The v9 Advanced User Guide’s **“Wind supply model tab (Advanced Edition only)”** (printed page 33; around extracted text lines 1068–1079) states that the model uses fluid-dynamics principles and equations to model movement of air through a model wind system. The guide exposes model-quality/time-resolution choices and a “Wind model organ pipe flow adjustment” for stability when the higher model-quality option is used. The manual explicitly acknowledges that changing processing resolution may change model behavior; it does not specify the solver or promise identical results across quality modes. This is an important quality/performance tradeoff, and also a direct warning against asserting one fixed accuracy for all settings.

CODM v9 describes its custom-organ scope as a **simplified subset** and not a complete arbitrary ODF authoring environment. The CODM overview (printed pages approximately 5–7; extracted lines 309–343) has fixed standard divisions/enclosure choices and the Rank table fields for the generated pipework. CODM’s own rank-model prose says wind and tremulant modulation can be configured through rank attributes, but its user-facing authoring constraints must not be conflated with the full engine’s ODF capability.

The full Hauptwerk ODF model’s `WindCompartment` and `WindCompartmentLinkage` objects, plus pipe-level wind source/output compartment and flow parameters, are described in the format audit in `research/26-organ-formats.md` (based on the public CODM/format dictionary and observed ODF). The crucial distinction: **CODM authoring docs, full ODF schema/model, and runtime behavior are three separate evidence levels.** A field name in full ODF proves it can be represented; the v9 user guide supports a runtime wind model; neither proves every set has a multi-compartment graph or that every pipe’s flow is independently simulated.

CODM’s own **Ranks and audio samples** section (printed page 12; extracted lines 518–548) says rank entries determine virtual pipes, samples, original and playback pitches, voicing and modulation by wind/tremulants. Rank attributes at MIDI note 36 and 96 are linearly projected to other notes. Thus the documented CODM pitch/voicing curve is a two-anchor linear interpolation for its editable rank-level parameter fields—not evidence that the wind solver itself is linear, nor proof the full ODF uses only two points.

**What remains unknown:** exact compartment-linkage semantics and solver in each engine version; whether enclosure pressure and wind compartments are coupled in a given organ; how CODM defaults map into generated full ODF; solver update rate beyond the exposed quality/resolution controls; measured stability or acoustic validation. Producer ODFs and their manuals should be inspected organ by organ before attributing a particular response curve to Hauptwerk generally.

### 4. Pitch, amplitude, and control-response curves

CODM’s rank table (printed p. 12) explicitly supplies parameters at MIDI notes 36 and 96 with linear projection to other present notes. The feature set includes output pitch, amplitude, harmonic content and modulation by wind/tremulants. The two anchor notes are a CODM authoring convenience; they are not a claim that a pipe’s recorded tuning or every sound-engine parameter is globally linear.

The v9 Advanced User Guide’s **audio engine preferences** (printed pages 28–31; extracted lines 1022–1062) presents processing-quality options. “Higher” pitch-shifting/interpolation is described as higher quality, with particularly audible benefits for upward pitch shifts, deep modeled tremulants and dynamic wind supplies. Higher model quality also increases CPU cost and can reduce polyphony; the guide says a lower mode may achieve higher polyphony at the cost of realism/voicing flexibility. Treat this as vendor-documented qualitative tradeoff, not an independently measured spectral-error curve.

The v9 User Guide’s **rank voicing** screens (around printed pages 146–150; headings in contents) include per-rank/per-pipe adjustments. It documents adjustments for wind/tremulant/enclosure modulation depth (including amplitude, pitch and brightness) and stereo balance. This is user-adjustable depth on a set’s configured model—not evidence that the underlying recorded sample contains all such variations or that the same curve applies to all ranks. The Advanced User Guide also identifies distinct “rank voicing/panning” versus “rank routing to audio mixer buses/groups” stages.

For claims about a *curve* rather than an adjustment amount, prefer CODM’s explicit note-36/note-96 interpolation evidence. For full ODF, preserve its documented per-layer/per-pipe fields and control linkage; do not invent one generic amplitude-vs-pressure transfer curve from names like `AmpLvl_*` or `WindSupply_*`. Neither user manuals nor CODM disclose internal interpolation formulas for all parameters.

### 5. Release samples, duration selection, alignment and crossfading

The v9 Installation and User Guide, **Organ loading settings: multiple release samples** (printed p. 71), says multiple real release samples can be provided per pipe and are valuable especially for fast passages; it recommends loading all where memory permits. **Release sample truncation** is adjacent and separate. Both are memory/load choices.

The official CODM v9 guide’s **Ranks and audio samples** section (printed p. 12; lines 539–545) is unusually specific: sustaining pipes loop while held; a phase-aligned cross-fade is performed to the section beginning at the release marker on note-off; multiple release samples can be specified for short/medium notes with maximum note times, after which Hauptwerk chooses the best release. This directly corrects a conservative uncertainty in report 18: phase-aligned release transition is not merely unverified community language in the CODM-described workflow. However the documented statement is about the CODM manual’s modeled sustaining-pipe sample structure, and does not establish identical handling of every legacy/full ODF or every source asset.

The full ODF attack/release objects provide more detailed predicates than CODM’s simplified folder/max-time interface. Public ODF field descriptions include release-specific `PhaseAlignAutomatically`, `ReleaseCrossfadeLengthMs`, latest key-release-time criteria, velocity and continuous-control ceilings, and `PreferThisRelForAttackID`. These prove the authored ODF can request/describe alignment and crossfade behavior and constrain release selection. They do **not** reveal the phase metric, alignment search window, window shape, algorithm, whether “automatic” is always enabled, or what happens when metadata is absent. Do not infer that `PhaseAlignAutomatically` means cross-correlating full samples, nor assert every release uses a crossfade of a fixed duration.

The CODM v9 user guide demonstrates an attack loop with a cue-point release transition, explicitly described as phase-aligned cross-fade. This resolves the report-18 tension narrowly: **the capability exists and is officially described; universality/implementation details remain undocumented.** CODM describes multi-release selection by note duration; full ODF supports additional selection dimensions. Report 26’s richer field inventory should be read as schema expressivity, not as a statement that CODM exposes all those predicates.

### 6. Rank routing, output perspectives and microphone layers

The v9 Advanced User Guide’s audio-routing chapter (printed pages 40 onward; contents calls out **“The Rank Routing to Audio Mixer Buses/Groups screen, and the Rank Voicing/Panning screen”**, p. 40) explains a two-stage model: rank/perspective mix and voicing, then route to mixer buses/groups, then mixer outputs. Its conceptual flow appears around extracted lines 1171–1175. The v9 User Guide likewise says four output perspectives for a rank can feed the corresponding mixer buses; **perspectives are logical routing/voicing destinations**, not a claim that there are always four recorded microphone tracks.

The v9 guide describes four perspectives independently voiced and routed, and permits routing one rank to several perspectives simultaneously (User Guide section **“Routing a rank to several output perspectives simultaneously and voicing them differently”**, printed page 148; lines 5256 onward). Advanced Guide’s “up to four perspectives” must be distinguished from audio device channels and mixer buses: each perspective may be mapped to speaker pairs/groups; bus groups and mixer presets are another layer. Up to four perspectives is engine routing capacity in the described workflow, not proof each organ supplies four mic perspectives.

An ODF’s layers and perspective assignments may describe close/rear or other sample sources; this is set-author data. The user can adjust layer/perspective gains, balance, pan and destinations, but routing does not synthesize missing microphone captures. In CODM, each rank appears in rank-routing options and can be enabled/disabled and assigned a memory format/audio routing (CODM lines 524–538). Do not conflate “rank” with “layer”: one rank may yield multiple perspectives/layers, and output perspective is the routing stage, while the sample producer chooses which recordings populate that stage.

### 7. Tremulants and enclosures

The CODM introduction (printed pp. 2–3; lines 31–34) identifies special tremulant waveform samples that can describe time-varying **pitch, amplitude and harmonic content** for affected pipes. CODM’s overview says the rank definition controls modulation by wind and tremulants and enclosure acoustics (lines 339–343). Its fixed table workflow and fields are not equivalent to arbitrary hand-authored full ODFs.

The v9 User Guide’s tremulant voicing sections (Advanced Edition restriction noted in contents, p. 130 and p. 140) allow adjusting modeled tremulant rates; advanced voicing also exposes modulation depths for pitch, amplitude, brightness and stereo balance. The manual says these apply only if the relevant modeled tremulant is engaged (lines 4908–4921). Distinguish **modeled tremulants** from **recorded waveform sample variants**: the CODM describes waveform samples; the user voicing page discusses the engine’s modulation models. Depending on set configuration the sound may derive from waveform samples, a modeled effect, or layered/alternate samples. Avoid saying all tremulants are generic LFOs or all are waveform playback.

The CODM v9 guide says an enclosure (swell box) can be assigned to each of certain fixed standard divisions, and the console enclosure page can show expression/shutter position and optionally wind pressure inside the swell box; the wind model can be enabled/disabled for an enclosure (lines 309–312 and 422–423). This establishes a user-visible association/optional model, not that every enclosure has a coupled pressure simulation.

Full ODF enclosure objects plus per-pipe `EnclosurePipe` data establish that enclosure influence may be specified per pipe and may include modulation/filter parameters. The v9 manual’s general “swell box” quality/resolution setting places it among time-resolved models, but published material does not identify a canonical filter topology or give a universal shutter-position-to-frequency/gain curve. A producer may supply a specific set of per-pipe behavior. Treat every such curve as set-authored/voiced unless official evidence shows otherwise.

### 8. CODM boundaries and what the format does not mean

The CODM guide explicitly describes itself as a custom-organ module for building organ definitions from source samples, with simplified input tables and generated ODF output. It is not a full general ODF editor and not a sample-set audio format. The CODM rank table covers pipe/sample mapping, voicing, modulation and per-rank options; several console structures are constrained to fixed standard choices. The public CODM guide link is version 9.0.1.019 as hosted on the official docs page. The earlier `wp-content/.../2023/08/...` URL listed in report 18 returned HTTP 403 during this audit; the official `downloadhauptwerk.com/documents/hw9/...` link succeeded.

CODM’s supported demonstration organ is an example of the generated framework, not a normative catalog of all engine features. Conversely, seeing a parameter in a full ODF or converter dictionary does not establish it is editable in CODM. Use labels:

| Evidence layer | Safe inference | Unsafe inference |
|---|---|---|
| v9 user guide/UI | User can access a documented function in the stated edition/workflow | Every organ provides source data for it |
| v9 CODM table/workflow | CODM producer can specify the documented field/relationship | Full ODF exposes only these choices |
| ODF attributes / public format description | Organ definition can encode the value/relationship | The engine executes it exactly as an intuitive name suggests |
| Release note/feature sheet | Vendor announced a version-specific change/claim | Controlled performance proof or unchanged behavior forever |
| Sample producer manual | That producer’s set uses/recommends a particular setting | Universal Hauptwerk behavior |

### 9. Contradiction ledger and resolution

| Apparent conflict | Resolution |
|---|---|
| Report 18 says release cross-fades were not verified as a universal named feature; CODM says a phase-aligned cross-fade transitions to release. | CODM establishes this behavior in its documented sustaining-pipe workflow. Universal application across every ODF/sample set and exact phase algorithm remain unknown. |
| Report 18 suggests wind model affects pipe pitch/behavior; report 26 lists extensive pipe wind-flow fields. | Both are compatible with official model description. Keep the causal claim at documented level: wind model exists and organ definitions can set pipe responses. Do not generalize to all ranks or specify equations. |
| “Hauptwerk uses physical modeling” vs “Hauptwerk is sample-based.” | Not contradictory: recorded pipe samples form the source; wind/tremulant/swell and per-pipe shaping are model layers. “Physical model” is specifically a vendor claim for wind supply, not a blanket claim about all pipe acoustics. |
| Four perspectives vs actual multiple microphones. | Four is the engine’s configurable routing/voicing concept. Actual microphone perspectives require source layers/recordings in the set. |
| “Memory compression is lossless/no quality impact” vs third-party claims of CPU/polyphony penalty. | Official v9 says disabled compression increases memory and may improve loading speed on fast SSDs, no audio-quality change. Third-party performance reports are version/hardware/workload-specific and should not override that sound-quality statement. A CPU cost mechanism/size is not fully specified in the cited user guide. |
| v8 “up to 3x polyphony” vs guide tradeoffs or reports of lower polyphony. | The vendor claim is a best-case version/hardware comparison. Voice limit, buffer, sample rate, model quality, reverb, sample configuration and CPU create other outcomes. No contradiction without matched benchmark conditions. |
| CODM linear interpolation at notes 36/96 vs richer per-pipe full ODF fields. | CODM authoring convenience and engine ODF expressivity are different levels. Do not extrapolate the CODM rule to arbitrary full ODF or to hidden runtime model. |

### 10. What remains genuinely unknown

- Wind numerical method, solver topology, timestep, boundary conditions, calibration dataset, model-quality error, and per-version changes beyond release descriptions.
- Whether all or only selected engine calculations operate in real time; CODM states some sample processing is offline, while wind/tremulant/swell models are runtime controls.
- Exact release phase alignment and crossfade algorithm, and whether/how older organ definitions opt out.
- Full mapping between ODF fields, CODM editable fields and runtime GUI controls for current v9.
- Whether “pitch curve” means tuning vs flow-dependent modulation for any particular set; per-set ODF/manual evidence is needed.
- Per-edition limits and hidden restrictions for every advanced voicing/audio-routing function. Manuals state some sections are Advanced Edition only, but this dossier is not a complete licensing matrix.
- Independently reproduced, workload-normalized v8 polyphony claim; no such benchmark is cited here.

## Page-level index (v9 current documents)

These are direct official PDF links; page numbers below are printed page numbers where the PDF text/contents identifies them. PDF viewers may show a different 1-based page due to cover/title pages.

| Topic | Document section / printed page |
|---|---|
| Product architecture, non-streaming decision | Installation and User Guide, introduction / computer requirements; non-streaming statement near text extraction line 648 |
| Memory compression | Installation and User Guide, “Organ loading settings: memory compression”, p. 70 |
| Multiple releases / truncation | Installation and User Guide, “Organ loading settings: multiple release samples” and “release sample truncation”, p. 71 |
| Output routing/perspectives | Installation and User Guide, “Routing a rank to several output perspectives simultaneously and voicing them differently”, p. 148; Advanced User Guide, rank routing/panning, p. 40 onward |
| Audio engine quality and model resolution | Advanced User Guide, audio engine preferences, pp. 28–31 |
| Wind model | Advanced User Guide, “Wind supply model tab (Advanced Edition only)”, p. 33 |
| Tremulant rate voicing | Installation and User Guide contents: p. 130; “Adjusting tremulant rates”, p. 140 |
| CODM sample structure and phase transition | CODM User Guide, “Ranks and audio samples”, p. 12 |
| CODM divisions/enclosures/ranks overview | CODM User Guide, organ model/database description, pp. 7–9 |
| CODM enclosure page | CODM User Guide, console/display pages, p. 10 (section around extracted lines 422–423) |

## Additional source leads and limits

The two source reports read at task start are useful indexes, but are not substituted for the primary evidence above:

- `research/18-hauptwerk.md`, especially its version chronology, memory summary, and links [1]–[21].
- `research/26-organ-formats.md`, especially its distinctions between CODM, full ODF, and object-table expressivity.

Producer-specific manuals that merit organ-by-organ review (not universal engine documentation):

- Lavender Audio, Haverhill full set manual: <https://www.lavenderaudio.co.uk/oic/usermanualfull.pdf> (third-party producer instructions; useful for that set’s load choices, not proof about all sets).
- Sonus Paradisi’s article on v6/v7 audio improvements: <https://www.sonusparadisi.cz/en/blog/audio-improvements-in-hauptwerk-6-and-hauptwerk-7/> (producer commentary; separate from MDA release notes).
- Inspired Acoustics, Pusztaszabolcs hardware requirements: <https://inspiredacoustics.com/en/helpcenter/question/psz-hardware-and-software-requirements> (set-specific hardware guidance).

The accessed official manuals and documentation index are the basis for the page-level claims. Public developer statements are sparse in the reviewed materials: release notices communicate feature changes, but the sources located here do not provide engineering notes with implementation detail. Where no direct MDA statement exists, this document labels implementation unknown rather than laundering producer or community observations into an official claim. The v9 guide URLs are primary references; editions and page references above should be revisited if MDA replaces the hosted PDFs. The historical sources linked in the version reports should not be treated as current manuals.

