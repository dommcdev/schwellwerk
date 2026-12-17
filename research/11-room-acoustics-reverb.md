# Room acoustics and reverberation for virtual pipe organs

## Summary

Organ reverberation is not a cosmetic “wet” effect: it is a defining part of the instrument’s sound and the room’s response to it. A church organ couples a large, distributed, directional set of sources to a large, often highly reverberant enclosure. Reproduction quality therefore depends on more than matching a single RT60 or adding a stereo reverb. The most valuable ingredients are (1) realistic direct sound and early-reflection timing/direction, (2) a plausible, frequency-dependent diffuse tail, (3) independent control over source and listener positions, and (4) correct note-off/release behavior when the dry pipe excitation and room decay are handled separately.

Measured church mid-frequency reverberation spans a broad range: English church examples report roughly 1.2–3.5 s, one cathedral about 5.1 s; Bath Abbey is reported at 4.5 s unoccupied and 3.9 s occupied; some Spanish cathedrals span 4.32–8.96 s. The exact value depends on room, occupancy, frequency, and measurement method. Very large spaces may have particularly long low-frequency decay. Early reflection structure and clarity (e.g. C80) matter as much as a headline RT60: two spaces with the same decay time can feel markedly different.

For Schwellwerk, the strongest architecture is **dry, spatially annotated pipe/rank sources plus a hybrid, spatial room renderer**. Preserve captured room perspectives as optional source material, but do not bake one room irreversibly into the canonical samples. Use a direct-path renderer with per-rank (or per-division) positions, frequency-dependent radiation/level, and optional per-pipe positions; add geometrical early reflections or measured spatial IRs; feed a compact FDN or decorrelated late-field engine for efficient, smoothly adjustable tails. Offer measured multichannel/SRIR convolution for “place this organ in this church” and research-grade fidelity. Provide a first-class zero-added-latency/low-latency mode, because uniform block convolution can impose avoidable buffering delay.

Full per-pipe, per-listener, multichannel convolution is prohibitively expensive as the default. Start with one source per rank/pipe group, amortize shared room responses, and render direct sound and early reflections using sparse paths. A spatial decomposition method (SDM) can turn measured SRIRs into directional time samples suitable for multichannel or binaural decoding, but its direction estimates are approximate and should be paired with a robust late-field representation. GrandOrgue’s implementation is a useful baseline, not the architectural endpoint: it wraps zita-convolver in per-output 1×1 engines; this is useful conventional convolution but does not itself solve position-dependent spatialization.

## Detailed findings

### 1. What “church reverb” means acoustically

**RT60** is the time for reverberant sound energy to decay by 60 dB after the source stops; practical measurements often estimate it from a smaller decay range (T20/T30) and extrapolate. It is not a complete description of a room. The decay can differ by frequency band, and the direct-to-reverberant ratio, early decay time, clarity, lateral energy, and discrete reflection pattern all shape perceived size, intimacy, blend, and articulation. For organ playing, a long tail can provide the sustained grandeur expected in a cathedral, but excessive late energy can obscure fast counterpoint and muddy bass.

Reported values illustrate the variety:

| Space / evidence | Reported reverberation | Interpretation |
|---|---:|---|
| Survey of English churches | about 1.2–3.5 s mid-frequency; a cathedral about 5.1 s | Not all churches are “cathedral wet”; source and receiver placement matter. [1] |
| Bath Abbey | 4.5 s unoccupied; estimated 3.9 s occupied, mid-frequency | Audience absorption changes the response materially. [2] |
| Murcia to Cádiz cathedral measurements | 4.32–8.96 s mid-frequency across surveyed Spanish cathedrals | A genuinely broad range; avoid one generic cathedral preset. [3] |
| Lichfield Cathedral quire historical auralisation | usually above 2 s; high-frequency decay falls relatively steadily | A localized part of a cathedral need not behave like its nave. [4] |
| Cathedral of Christ the Saviour, Moscow | reported over 10 s | Exceptional example, not a representative design target. [5] |

These values are best treated as examples, not a universal taxonomy. Occupancy, temperature/humidity, furnishing, organ location, measurement geometry, and the choice of EDT/T20/T30/RT all affect the result. The long low-frequency decay reported in cathedral-like simulations is particularly relevant to organ fundamentals and pedal stops: air absorption and seating affect high frequencies differently, while modal behavior and large dimensions can retain bass energy. A one-number “RT60” slider cannot reproduce that balance.

**Early sound matters.** In large churches, a strong late reverberant field can coexist with weak early energy. Columns and complex geometry scatter or block reflections; high ceilings can produce reflections arriving late rather than reinforcing clarity. C80 (energy in the first 80 ms relative to later energy) is a useful music-oriented descriptor, though it cannot replace listening. The distinction is important for virtual organs: an IR with the right decay time but smeared or missing first reflections may sound like generic reverb rather than a plausible seat in a particular church. [2]

The direct sound also remains musically important. Even when listeners want the “inside the church” perspective, organists value enough pipe speech and attack definition to connect key action to sound. A design should expose distance/clarity as continuous controls rather than force a choice between close-miked dryness and a distant wet recording.

### 2. Wet, dry, and multi-perspective sample sets

**Wet recordings** capture pipe sound together with the original room. They can be immediately convincing in the recorded church, and their release samples include natural room decay. The cost is that reverberation is inseparable from the recording: adding another room can double-reverb the result, shortening tails is imperfect, and changing the listener position or room is constrained. The wet sound also includes the original microphone’s position, direct-to-reverberant balance, and room coloration.

**Dry recordings** (or close recordings with very little room sound) are flexible: the same organ can be placed in different simulated spaces, and their acoustic tail can be controlled independently. They expose artifacts in the dry capture and can sound unnaturally close until the renderer supplies appropriate early and late energy. “Dry” is never perfectly anechoic in an actual organ room; the degree of residual room sound must be measured and disclosed.

**Semi-dry / multi-perspective recordings** are a practical compromise. A widely used six-channel convention comprises stereo front-direct, stereo front-diffuse, and stereo rear perspectives. The vendor’s descriptions characterize the direct pair as close to the pipes with little reverb, the diffuse pair as farther away with church acoustics more prominent, and the rear pair as largely room response with little direct pipe sound. Users can blend perspectives, route front/rear separately, or use the diffuse pair alone. This provides a real acoustic image and familiar tonal blend, but six channels require roughly three times the sample RAM of a stereo set, all else equal. [6]

Perspectives should not be casually summed. Different microphone distances have different propagation delays and comb filtering; simultaneously mixing correlated channels may create coloration. A good set is recorded and phase/time aligned with intended blending in mind. Independent buses for direct, diffuse, and rear signals give users more control and allow room processing per perspective. Vendor examples demonstrate routing separate front/rear channels through distinct IRs and using shortened releases before convolution. [7]

### 3. Release-tail problem: the acoustic room outlives the pipe

An organ note-off is not equivalent to “stop the sample.” The pipe’s acoustic radiation ceases or changes according to its recorded release behavior; then the room continues to ring. If a wet note sample already contains room response and its release waveform includes that decay, adding a separate reverb duplicates the room tail. If the wet sample is truncated too aggressively, the room response can be cut unnaturally. Truncating too late wastes sample memory and can leave old wet energy audible after the virtual room or perspective changes.

For dry samples, the clean signal model is:

`output(t) = dry_pipe(t) * room_IR(t)`

where `*` denotes convolution. Note-off changes the pipe input/excitation envelope; it should not reset the room convolver. The tail after note-off is the convolution state continuing to decay. This preserves overlap between successive notes and lets a user switch to another room without hidden reverberant material inside every rank release.

Practical complications:

* Many sample sets contain separate release recordings that already include some ambience; feeding them into a full IR is still double-counting unless that ambience is negligible or deliberately compensated.
* A convolution engine must retain the tail after a voice’s dry input ends. Voice stealing or stopping a rank must not kill the shared room state.
* Per-note convolution engines are wasteful. Sum appropriate dry sources into room buses before convolution; keep bus separation only where it contributes spatial realism (e.g., source divisions / location clusters).
* “Tail length” and room RT are different parameters. A sample-release truncation control is not a reverberation-time control.

Sonus Paradisi’s practical guidance recommends shortening wet releases to around 250 ms when adding a new convolution room, while warning that the exact choice is a workflow, not a universal value. The general lesson is to label the residual wetness and make the tail policy explicit, not to treat 250 ms as a standard. [7]

### 4. Convolution reverb and low-latency partitioning

Convolution reproduces a measured linear, time-invariant room response: `y[n] = Σ h[k]x[n-k]`. It excels at exact early-reflection patterns, modal coloration, and the characteristic late decay of a particular room. A true multichannel IR can map several source channels to several output channels; the number of paths can quickly multiply with source groups and output channels.

Direct FIR convolution costs approximately proportional to input channels × output channels × IR length per sample, so long responses are typically partitioned and processed with FFTs. Uniform partitioning is straightforward and efficient but block processing introduces latency tied to the block size. Non-uniform partitioning uses small early partitions for prompt response and larger late partitions for efficiency. Gardner’s “Efficient Convolution without Input/Output Delay” combines direct processing of the onset with block/FFT processing of later response to avoid the conventional block delay. [8] Wefers’ thesis treats unpartitioned, uniformly partitioned, and non-uniformly partitioned convolution for real-time auralization; Wefers and Vorländer analyze partition choices for real-time filtering. The central trade-off is consistent: smaller early partitions reduce latency but cost more CPU; larger late partitions improve throughput. [9]

The **zero-latency** phrase means no additional algorithmic block delay at the output onset, not zero computation time or zero system audio-buffer latency. A practical real-time design should measure end-to-end latency and deadline misses, rather than advertise a partition size alone. Precompute IR transforms off the audio thread, avoid allocations and locks in callback processing, and schedule late partitions so they cannot block the direct path.

Convolution limitations include fixed spatial configuration per IR, potentially large memory/CPU for many source-listener combinations, and awkward smooth changes between rooms. Crossfading old and new convolvers avoids clicks but temporarily doubles work. Parametric IR morphing or hybrid late reverberation can reduce those costs.

### 5. Algorithmic reverb: FDNs and hybrid models

A **feedback delay network (FDN)** consists of delay lines connected through a feedback matrix, usually with frequency-dependent damping filters. It can create dense, smooth, long tails at a fraction of the cost of a long multichannel convolution. Jot’s work established efficient, controllable reverberation and distance-rendering techniques; his FDN methodology allows reverberation time to be controlled by frequency band. [10]

An FDN is not automatically a physically correct room. Without a suitable early response, its onset can sound diffuse, metallic, or generic; its late field may not reproduce the particular modal/decay fingerprint of a church. Modern FDNs can be high quality, but their parameters need to be derived or tuned carefully (delay lengths, feedback matrix, damping, modulation, and channel decorrelation).

**Hybrid reverb** is a strong match for an organ: convolve the direct sound and measured early reflections, then transition around the mixing time into an FDN or stochastic/diffuse tail. Carpentier, Noisternig, and Warusfel describe a perceptually controlled hybrid combining convolution for early reflections with an FDN for late reverberation. [11] It retains the room’s identifiable onset while making decay time, spectral slope, and modulation controllable and affordable. The transition must avoid a discontinuity in energy, spectrum, and spatial width.

For every room preset, store frequency-band decay targets, early-reflection timing/gains/directions, and late-field characteristics—not only a single RT60. Let users adjust global RT and spectral damping without destroying the measured character. Include deterministic and subtly modulated variants: modulation can reduce metallic artifacts but may be undesirable when a historically faithful static response is wanted.

### 6. Spatial room responses, SDM, and binaural rendering

A **spatial room impulse response (SRIR)** records not only pressure over time but directional information. Microphone arrays capture multiple channels; analysis can encode each time sample with a direction of arrival (DOA) and pressure. Tervo, Pätynen, and Lokki’s Spatial Decomposition Method (SDM) treats the SRIR as time-varying directional “image sources,” and Aalto’s research page notes it can be applied to arbitrary compact microphone arrays and used for room analysis or multichannel convolution rendering. It correctly localizes the direct sound and prominent first reflections in illustrated comparisons. [12]

SDM is not literal tracking of every physical ray: each sample’s estimated direction represents a dominant/average arrival direction at the array. It is especially useful for spatial impression and early reflections; the diffuse late field contains many overlapping directions and is less accurately represented by a single DOA per sample. A robust renderer can use SDM or related directional decomposition for the onset, then higher-order Ambisonics (HOA), diffuse-field decorrelation, or FDN-based late energy.

**Ambisonics** represents a sound field in spherical harmonics. It offers a compact intermediate format: encode sources and room responses to a chosen order, then decode for loudspeaker arrays or binaural headphones. Increasing order improves spatial resolution but increases channel count and filter/matrix cost. Binaural rendering applies head-related transfer functions (HRTFs); personalized or selectable HRTFs matter because externalization and front/back localization vary by listener. For headphones, include head tracking as a future option; room response and head-related filters must be separated to avoid accidental double application.

Measured binaural room impulse responses (BRIRs) directly represent one head/listener position and are often convincing at that position, but they do not generalize to different head orientations or source positions. A spatial renderer based on SRIR/ambisonics offers more flexibility at added DSP complexity. One can also use measured multi-position IRs and interpolate, but interpolation can alter phase and create combing unless designed carefully.

### 7. Source position: organ is an array, not a point

A pipe organ is spatially distributed across cases, divisions, towers, and chambers. A single point source loses source width and division placement. Conversely, simulating every pipe as a fully independent source is expensive and may be perceptually unnecessary. A 2023 pipe-organ auralisation study compared virtual source configurations and discusses the trade-off: per-pipe simulation is impractical; a source per rank is a reasonable starting point, with complexity increasing to more detailed layouts. [13]

Use a hierarchy:

1. **One source for the entire organ**: economical, but weakest spatial realism.
2. **One source per division / case / windchest**: captures major physical separation and offers manageable routing.
3. **One source per rank**: finer placement and registration-dependent image; likely a good high-quality mode.
4. **Per-pipe positions**: maximum geometric detail, useful for near-field visual/aural applications, but poor default economics and little benefit for distant listeners when adjacent pipes are acoustically unresolved.

For each rank (and optionally pipe), model position, orientation/directivity, radiation level, and output group. Approximate high-frequency pipe directivity by frequency-dependent gain/patterns; low frequencies are generally less directional. The source position should govern direct delay/pan and early reflection paths. Organ stops combine pipe sources, so the model naturally supports spatially distinct mixtures and divisions.

### 8. Image sources and computational cost

The image-source method mirrors a source across reflective room boundaries to generate specular reflections. It is physically interpretable, supports movable sources/listeners, and makes direct/early paths inexpensive when only a limited reflection order is rendered. But the count grows rapidly with reflection order and room dimensionality; an all-orders image-source model is not a sensible default for many pipe sources and output channels.

Use geometry selectively: render direct sound and a limited set of first-order/early paths, cull inaudible or occluded paths, and represent later energy statistically or with an FDN. Cache path geometry for fixed source/listener positions; recompute only when a position or room changes. A GPU can accelerate large ray/image workloads, but should not be required for ordinary organ playback. Quantized propagation delays are generally sufficient for late reflections; fractional-delay filters and interpolation are important where onset timing or comb coloration is audible.

Illustrative cost accounting helps guide scale. If there are `S` source groups, `O` outputs, `K` room partitions, and `B` samples per processing block, frequency-domain convolution scales approximately with `S × O × K` complex multiply-accumulates per frequency bin and block (plus FFTs). Naively giving every pipe its own full multichannel IR makes `S` enormous. Instead, share room-response filters where possible, group sources by location, use sparse direct/early paths, and encode sources in a low-order spatial basis before the late-field renderer. Benchmark the worst case (large registration, many voices, surround output, longest IR) at real-time priority.

### 9. What existing VPO software provides

**GrandOrgue.** Source inspection in this repository shows `GOSoundReverbProcessorState` creating one zita `Convproc` per output channel, configured as 1 input × 1 output; it loads the IR data and starts processing. This supports conventional per-channel convolution and makes reverb processing a dedicated effect stage. The repository’s current settings configure a maximum partition size and use zita’s `OPT_LATE_CONTIN` behavior so the reverb engine does not stop when the system is overloaded. This is an implementation detail rather than a claim that zita inherently offers spatial source rendering. The current pattern is a useful reference for integration, but its 1×1 channel path is not a general source-position-dependent matrix convolver. [14]

**Hauptwerk.** Public vendor/community guidance describes a convolution engine, rank-release truncation, mixer routing, and separate front/rear buses that can receive different IRs. This is evidence for user-facing workflows, not a complete account of Hauptwerk’s proprietary internal DSP or exact algorithm/latency guarantees. Multi-perspective sample sets and convolution can be mixed creatively; the same vendor material notes that using close/direct samples with shortened releases plus an IR can move the organ to another room. [6][7]

### 10. IR and data resources

* **OpenAIR** is a University of York-hosted impulse-response resource with downloadable room responses and auralisation material; indexed entries include St Patrick’s Church, Patrington. Verify channel format, source/receiver positions, licenses, and capture metadata per item before shipping any data. [15]
* **TU Ilmenau / St. Jakobus** has published room and organ acoustic measurements, including room impulse responses and organ recordings. The data is particularly valuable because it combines room and instrument material rather than being a generic plugin IR pack. Verify the record’s license and version before distribution. [16]
* **Aalto SRIR datasets and methods** provide spatial measurement and analysis references; a variable-acoustics-room SRIR dataset offers a method resource, though not an organ-specific church recording. [17]
* **Sonus Paradisi IRs** are explicitly marketed for organ use, with church/cathedral IRs and front/rear perspectives. These are useful listening and workflow references, but licensing is commercial and the data should not be assumed redistributable. [18]
* **AIR (Aachen Impulse Response Database)** and other room-acoustics libraries offer valuable general-purpose IRs; assess source directivity, measurement position, channel count, noise floor, and usage terms. [19]

Every Schwellwerk room asset should include provenance, license, coordinate conventions, sample rate, microphone/array geometry, source and receiver positions, calibration, channel order, measurement method, occupancy, temperature, decay metrics per octave band, and any processing performed.

## Implications for Schwellwerk

### Concrete architecture proposal

**Canonical asset model**

* Store dry/low-room pipe samples as the canonical source wherever possible. Preserve native recorded releases as pipe behavior but tag each recording with estimated residual room content and decay; do not falsely label “near” as “dry.”
* Add an optional set-level multi-perspective capture: direct, diffuse, rear (and potentially organist/listener positions). Metadata should describe mic positions and what each perspective contains.
* Model source transforms by pipe/rank/division. Authoring tools can begin with one position per division/rank and inherit positions to pipes; allow hand edits or imported CAD/3D coordinates.
* Treat source radiation, room response, and listener rendering as distinct stages. This enables a sampleset to be rendered in its original church, another room, or a user’s living room.

**Real-time DSP graph**

1. Voice sampler and release produce dry pipe signals.
2. Apply per-source gain, fractional delay, directivity, and spatial encoding. Keep the immediate direct path independent of long reverb buffering.
3. Render a sparse direct-plus-early-reflection stage using measured SRIR/SDM taps or room geometry/image sources. Use rank/position groups as inputs and stereo, surround, HOA, or binaural as output targets.
4. Render late energy with a frequency-dependent FDN, preferably parameterized from measured decay curves and smoothly matched to the measured IR’s late segment. Optionally support full multichannel convolution for fixed high-fidelity rooms.
5. Decode to loudspeakers or binaural headphones. Provide output calibration, channel mapping, and per-output distance/level controls.

**Quality tiers**

* **Low CPU / “Classic”**: stereo or 5.1 FDN, one source per division, adjustable RT and damping.
* **Balanced / “Spatial”**: rank sources, sparse early reflections, multichannel late FDN, stereo/surround/binaural decode.
* **Reference / “Measured room”**: measured multi-input/multi-output convolution or SDM/HOA room rendering, optional rear perspectives, larger IRs and higher spatial order.
* **Studio / “Auralisation”**: move organ/listener positions, select occupancy/room state, compare measured and simulated IRs, export rendered audio and diagnostics.

**Latency and real-time discipline**

* Make the direct sound path sample-accurate; use direct-form onset processing or Gardner-style zero-delay partitioning for convolution.
* Use non-uniform partitions: short early blocks (e.g. 64–256 samples as a tunable engineering range, not a universal optimum), longer late partitions. Benchmark at 44.1/48/96 kHz and common audio block sizes.
* Perform IR import, FFT preparation, partition allocation, and crossfade setup off the audio thread. Use preallocated buffers and bounded work in callbacks.
* Cap source groups and spatial order adaptively under load, preserving direct sound and early reflections before reducing late-tail detail. Degrade gracefully rather than abruptly disabling all reverb.
* Provide a “tail survives stop” invariant: releasing/stealing a sampler never truncates energy already injected into shared room buses.

**User-facing controls**

Expose understandable controls—listener distance, room size/RT, clarity (early/late balance), width, rear level, and source-presence—while offering an advanced editor for octave-band decay, early-reflection level/time, FDN size, and IR routing. Avoid a single “wet” knob as the only control. Include a visual room map with organ source groups, listener, first-reflection paths, and measured/simulated room response. Let users A/B direct, diffuse, rear, and virtual perspectives without restarting the organ.

**Validation**

Build a test suite from dry organ excerpts and measured IRs. Compare objective decay curves by octave band, onset timing, C80/EDT, energy decay relief, interaural cross-correlation, and loudness-normalized listening tests. Include fast repeated notes, staccato releases, large registrations, tremulants, division changes, and room switching while tails are active. Evaluate both loudspeakers and headphones; a room effect optimized for stereo speakers may not externalize correctly binaurally.

## Open questions

1. How much room sound is acceptable in Schwellwerk’s canonical pipe captures, and how should residual ambience be measured and encoded in metadata?
2. What source granularity produces a perceptible improvement for realistic registrations: division, rank, rank cluster, or per pipe? This should be tested through controlled listening, not assumed.
3. Which spatial target is first-class: stereo speakers, 5.1/7.1, HOA, binaural, or all with a shared internal representation?
4. Should measured room assets be licensed/curated by Schwellwerk, user-imported, or both? What source licenses permit bundling?
5. What is the desired latency budget from MIDI key event to direct output, and how much additional latency is tolerable for convolution modes?
6. How should room configuration morphing work without doubling worst-case CPU: dual-engine crossfade, late-field-only morph, or parameter interpolation?
7. Should the default room model target a particular seat (organist, nave center, rear nave) or offer listener-position presets?
8. How should seat occupancy, temperature, and humidity affect the simulation? Are measured alternate room states available?
9. What is the preferred compromise for release recordings that already contain some room response? Automated tail estimation, author-provided tags, or capture-time deconvolution?
10. How much modeling of pipe radiation/directivity is worth the added authoring burden?

## Sources

1. P. Mapp, “An Acoustic and Audio Survey of Some English Churches.” https://www.ioa.org.uk/system/files/proceedings/p_mapp_an_acoustic_and_audio_survey_of_some_english_churches.pdf
2. M. Barron, “Converting a Historic Chapel to a Performance Space: Both Grand and Intimate” (Bath Abbey acoustics cited in search result). https://www.ioa.org.uk/system/files/publications/M%20Barron%20CONVERTING%20A%20HISTORIC%20CHAPEL%20TO%20A%20PERFORMANCE%20%20SPACE%20BOTH%20GRAND%20AND%20INTIMATE.pdf
3. S. Girón, L. Álvarez-Morales, M. Galindo, T. Zamarreño, “Acoustic Evaluation of the Cathedrals of Murcia and Toledo, Spain.” https://www.ioa.org.uk/system/files/publications/S%20GIR%C3%93N%20L%20%C3%81LVAREZ-MORALES%20M%20GALINDO%20T%20ZAMARRE%C3%91O%20ACOUSTIC%20EVALUATION%20OF%20THE%20CATHEDRALS%20OF%20MURCIA%20AND%20TOLEDO%2C%20SPAIN.pdf
4. G. Moore, B. West, I. Ali-Maclachlan, “The Historical Auralisation of Lichfield Cathedral’s Quire.” https://www.ioa.org.uk/system/files/publications/G%20MOORE%20B%20WEST%20ISLAH%20ALI-MACLACHLAN%20%20THE%20HISTORICAL%20AURALISATION%20OF%20LICHFIELD%20CATHEDRAL%27S%20QUIRE.pdf
5. Meyer Sound, “Cathedral of Christ the Savior.” https://meyersound.com/news/cathedral-of-christ-the-savior/
6. Sonus Paradisi, “How to Use 6-Channel Surround Sample Sets.” https://www.sonusparadisi.cz/en/blog/how-to-use-6-channel-surround-sample-sets/
7. Sonus Paradisi, “Convolution Reverb Enhances Older Sample Sets.” https://www.sonusparadisi.cz/en/blog/convolution-reverb-enhances-older-sample-sets/
8. W. G. Gardner, “Efficient Convolution without Input/Output Delay.” AES E-Library. https://www.aes.org/e-lib/browse.cfm?elib=6335
9. F. Wefers and M. Vorländer, “Optimal Filter Partitions for Real-Time FIR Filtering using Uniformly-Partitioned FFT-based Convolution in the Frequency-Domain.” https://www.dafx.de/paper-archive/2011/Papers/74_e.pdf ; F. Wefers, *Partitioned Convolution Algorithms for Real-Time Auralization* (thesis). https://audiolabs-erlangen.com/fau/professor/wefers/publications
10. J.-M. Jot, “Efficient Models for Reverberation and Distance Rendering in Computer Music and Virtual Audio Reality.” https://hal.archives-ouvertes.fr/hal-01106168
11. T. Carpentier, M. Noisternig, and A. Warusfel, “Hybrid Reverberation Processor with Perceptual Control.” https://dafx14.uni-erlangen.de/papers/dafx14_thibaut_carpentier_hybrid_reverberation_proc.pdf
12. S. Tervo, J. Pätynen, and T. Lokki, “Spatial Decomposition Method for Room Impulse Responses”; Aalto overview. https://research.cs.aalto.fi/acoustics/virtual-acoustics/research/acoustic-measurement-and-analysis/82-sdm.html
13. “Comparing Virtual Source Configurations for Pipe Organ Auralization.” https://hal-imt.archives-ouvertes.fr/IJLRDA-LAM/hal-04306196v1
14. GrandOrgue source, `GOSoundReverbProcessorState.cpp` (zita-convolver per-channel implementation). https://github.com/GrandOrgue/grandorgue/blob/master/src/grandorgue/sound/effects/GOSoundReverbProcessorState.cpp
15. University of York, Open Acoustic Impulse Response Library; St Patrick’s Church, Patrington. https://www.openair.hosted.york.ac.uk/?page_id=2 ; https://www.openair.hosted.york.ac.uk/?p=722
16. “Room and Organ Acoustic Measurements of St. Jakobus Church Ilmenau.” https://zenodo.org/records/20037928
17. “Dataset of Spatial Room Impulse Responses in a Variable Acoustics Room for Six Degrees-of-Freedom Rendering and Analysis.” https://arxiv.org/pdf/2111.11882
18. Sonus Paradisi, “Impulse Responses.” https://www.sonusparadisi.cz/en/irs.html
19. RWTH Aachen, “Aachen Impulse Response Database.” https://www.iks.rwth-aachen.de/en/research/tools-downloads/databases/aachen-impulse-response-database
