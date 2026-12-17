# Flue-pipe physics: jet, resonator, voicing and transient

## Summary

A flue pipe is a self-oscillating aeroacoustic system, not simply a resonant tube driven by a stationary air source. Wind pressure accelerates a sheet-like jet through the flue; the jet travels toward the labium (upper lip), where acoustic feedback from the pipe's resonator deflects the jet and modulates flow into/out of the mouth. Jet instability, transport delay and resonator phase combine to sustain an oscillation. At steady state the resonator largely sets the fundamental, while the jet/labium waveform, mouth geometry, pipe eigenmodes and radiation determine spectrum and timbre. The startup is a separate nonlinear event: pressure rise rate, initial jet trajectory and vortices at the edge strongly affect chiff, pitch glide and time-to-speech [1–5].

The practical consequence for Schwellwerk is to avoid treating each pipe as a static harmonic spectrum plus generic envelope. A high-quality engine should represent (or measure) the resonator's frequency-dependent response and the evolving jet/flow drive, with per-pipe attack, pressure, noise and radiation behavior. For a sample system, this means carefully designed multi-dimensional capture and transient preservation; for synthesis, use a reduced-order aeroacoustic model with calibrated geometry-to-parameters mappings and stable fallbacks.

## Detailed findings

### 1. Jet-drive excitation and feedback

The flue slot produces a jet with a nonuniform (approximately bell-shaped) velocity profile. The jet spreads and develops shear-layer instabilities as it moves across the mouth. A commonly used first approximation for its width is

\[
W(x) \simeq W_0 + 2x\tan\theta,
\]

where \(W_0\) is exit width and \(\theta\) is the jet half-spreading angle [1]. This is only a mean-flow approximation: turbulence, wall attachment and lip interaction make the actual jet strongly time-varying. Pressure drop sets characteristic exit speed approximately by Bernoulli, \(U_j\sim\sqrt{2\Delta p/\rho}\), with contraction and losses making measured speed lower than the ideal value.

A pipe's acoustic field perturbs the jet near the flue, and those perturbations convect downstream with a delay. At the labium, the jet's lateral motion changes the volume flow entering the resonator; the associated pressure reinforces or opposes the motion depending on phase. This feedback locks the jet oscillation to an acoustic mode. Coltman's classic experiments found that organ-pipe stage-I behavior and edge tones can be explained by jet volume displacement, including a phase delay; Fletcher's later jet-drive treatment distinguishes volume-flow drive from momentum drive [1,2]. Thwaites and Fletcher measured both mechanisms in organ-pipe jets, with momentum drive contributing more than earlier estimates suggested [3]. Thus a model should not assume the sound source is only an ideal periodically switched flow source.

The interaction is nonlinear. At low amplitude, linear jet admittance helps determine onset and mode selection; at larger amplitude, jet saturation, vortex shedding and nonlinear pressure-flow coupling limit growth. Fletcher formulated flue-pipe sound production as coupled nonlinear equations related to the Van der Pol oscillator [2]. The free edge-tone frequency is not simply the played pitch: in a pipe, resonator feedback can dominate and synchronize the jet to the pipe mode. The attack can nevertheless expose edge-tone-like behavior before lock-in [4,5].

### 2. Mouth, cut-up, languid and flue geometry

The languid forms the lower boundary of the flue and directs its sheet jet toward the upper lip. The mouth is the opening between the lower and upper lips; cut-up is conventionally the vertical distance from languid/lower lip to upper lip. The flue width is the narrow slot dimension and must be distinguished from the transverse width of the mouth. These dimensions affect jet thickness, travel time, feedback gain, acoustic loading, noise and spectral envelope simultaneously.

There is no universal optimal cut-up/flue-width ratio. Traditional rules are craft heuristics; the EU INNOSOUND program explicitly tested cut-up as a function of pipe diameter or length rather than imposing a rigid ratio to flue width. Adjustable-cut-up experiments produced different harmonic strengths and verified a correlation between cut-up and peaks in the mouth spectrum. Changing languid or upper-lip direction can materially alter both attack and steady sound [6]. Therefore any quoted ratio should be treated as a starting point for a particular scale, pressure and voicing tradition, not a physical constant.

The same report compared open-foot and more restricted-foot voicing. Similar tones could be obtained with both, but open-foot pipes tended toward louder sound, stronger fundamental and fewer harmonics; at low wind pressure they showed a noise-lowering effect, while being more sensitive to overblowing under pressure fluctuations. More restricted foot voicing generated more noise [6]. These are tendencies, not invariant laws: the report notes that flue width and cut-up must be rescaled to suit the foot opening.

Nicking breaks up or modifies the sharp edge/jet interaction. Measurements summarized in the MSU thesis and the INNOSOUND report associate nicking with reduced high-frequency harmonic energy and altered transient; flow visualization was used to investigate its action [7]. From a synthesis perspective, nicking should be encoded as more than a static brightness control: it may affect onset roughness, noise, stability and high partials.

### 3. Pipe resonator, open/stopped/chimney pipes and end correction

For an ideal open-open cylinder of effective length \(L_e\), modes are approximately \(f_n = nc/(2L_e)\), \(n=1,2,3...\). For an ideal stopped pipe, modes are approximately \(f_n=(2n-1)c/(4L_e)\), giving predominantly odd harmonics and a fundamental near an octave below an open pipe of the same length. Real pipes are not ideal cylinders: the mouth and open end load the resonator, and the effective boundary condition is frequency-dependent.

A simple open-end correction for a circular pipe is often estimated around \(0.3D\) (equivalently about 0.6 radius), but this is only a low-frequency approximation and depends on flange and geometry. Mouth correction can be much larger: Pykett's experimental case study describes a mouth correction roughly six times the open-top correction for a particular pipe, while warning against treating it as universal [8]. For a real pipe, write \(L_e=L+\Delta L_{mouth}(f)+\Delta L_{end}(f)\) for open pipes, and omit the top term for stopped pipes. Because each mode experiences a distinct correction, resonances need not be exactly harmonic.

A measured wooden pipe example in Pykett's article had internal dimensions 458 × 58 × 46 mm. Its open configuration had natural resonances with a first measured resonance at 286 Hz; stopped configuration's first resonance was about 143 Hz (when a small microphone hole was sealed, the sounding pitch was about 150 Hz). The lowest-mode inferred end corrections were about 31% of physical length in that specific specimen. Successive resonance spacings were unequal; higher modes were sharper relative to integer multiples of the first. These are valuable demonstrations, not population averages [8]. The same experiment found natural resonance amplitudes falling about 13 dB across roughly 2.5 kHz for the open configuration and about 43 dB for the stopped configuration. The observed stopped pipe sounded quieter, breathier/noisier and had fewer audible upper partials in that setup [8].

The distinction between natural resonances and sounding harmonics is critical. Self-oscillation fixes the output fundamental and its harmonics at integer multiples, but the resonator's own nonharmonic modes weight those harmonics according to their proximity to resonance and each mode's Q. Consequently a physically useful resonator model needs frequency, bandwidth/Q and amplitude per mode (or an equivalent measured transfer function), not just an ideal harmonic series [8].

A chimney or half-stopped pipe combines the main stopped resonator with a chimney resonator. The chimney admits even partials and adds a second coupled acoustic system. INNOSOUND reports systematic measurements and simulations to match the eigenfrequencies of the two resonators to desired partials; chimney length/diameter and the main pipe must be designed together [6]. The geometry cannot be reduced reliably to “stopped pipe plus a little open-end correction.”

### 4. Attack, speech, chiff and pressure rise

The onset is highly sensitive to the pressure ramp at the pipe foot. Mahu et al. visualized the initial jet and measured internal pressure: a fast pressure rise creates strong initial pressure buildup from volume injection and impulsive vortex shedding when the jet reaches the labium. With a slow rise, the initial response is weaker and the jet may initially deflect outward and miss the labium [4]. In other words, attack is not simply a short fade-in on a stationary waveform; the jet may start in a different aerodynamic state and then capture the resonator.

Nolle and Finch directly studied starting transients against supply-pressure rise time (JASA 91, 1992, pp. 2190–2202; DOI 10.1121/1.403653) [5]. Related transient work reports illustrative attack durations of approximately 160 ms, 45 ms and 26 ms for three different transient/pressure-rise cases, measured from pallet opening to steady pressure [9]. These values are examples, not register-specific norms. Attack varies with pitch, pipe scale, pressure, foot volume, pallet behavior, voicing and room/microphone position. Low notes generally involve larger air volumes and different aerodynamic/acoustic time constants; it is unsafe to impose one fixed attack time per stop.

“Chiff” includes several phenomena: broadband turbulent/vortex noise; transient resonances that differ from the steady spectrum; and an early unstable or mistuned oscillation before synchronization. Fletcher's transient theory and Mahu's visualization support treating the initial flow and acoustic build-up as physically coupled [4,10]. Castellengo's transient analyses also emphasize that pressure rise and pipe response produce distinct temporal-spectral signatures [9]. In practical recording, preserve the first tens to hundreds of milliseconds with sufficient pre-roll/context and do not gate away the quiet jet noise preceding stable tone.

### 5. Pressure, tuning, overblowing and noise

Wind pressure is customarily reported as millimeters of water column: 1 mm H₂O = 9.80665 Pa. Ideal jet speed scales as square root of pressure, so doubling pressure increases ideal speed by √2, not 2. Sound level, harmonic balance and onset stability do not follow a single universal scaling. Foot pressure may differ from windchest pressure because of toe and flue flow restriction; INNOSOUND specifically measured foot pressure, jet speed, spectra and attack for differing toe/foot configurations [6].

No reliable universal “cents per mm H₂O” coefficient was found in the sources reviewed. Pressure changes can shift pitch through altered jet phase/lock-in, effective mouth loading and proximity to a mode transition; near overblowing, the change may be abrupt rather than a smooth cents-per-pressure slope. INNOSOUND describes unstable regions with strong partial drops and pitch shifting during attack, sometimes taking seconds to settle at the intended fundamental; it also reports greater overblow sensitivity for open-foot voicing [6]. Therefore pressure-to-pitch needs to be measured per pipe/rank and may require hysteresis or state-dependent modeling.

Wind noise is flow noise generated at the foot, flue, mouth and turbulent jet, and is not merely recording hiss. It can be perceptually meaningful during speech and in quiet sustained tones. Open-foot voicing may reduce noise under some low-pressure conditions, while more restricted feet may increase it [6]. A clean sample library should separately characterize airflow/noise floor and preserve realistic noise without masking tone or introducing loop artifacts.

### 6. Spectra: principals, flutes and strings

A single label does not determine one spectrum. Pipe scale (cross-section/length), mouth dimensions, cut-up, lip offset, flue/languid direction, pressure, tuning hardware, pipe material/shape, nicking and resonator modes all contribute. The Acoustics Today review describes principal-type pipes with a conspicuous second partial, especially in the attack; wide flutes exhibit a formant-like spectral envelope/minimum whose position depends on diameter-to-length ratio; narrow strings tend to have weaker fundamental and richer upper partials [11]. These are useful families of tendency, not recipes or universal spectral templates.

Lip/jet alignment changes the duty cycle of flow injection. A symmetric jet crossing can approximate a 50:50 pulse (odd harmonics emphasized); offset or angled jets produce asymmetric pulses and stronger even harmonics [8]. This gives a physical interpretation for why languid direction and upper-lip position can change tone color. Spectral measurements should capture both mouth and open-end radiation, since the pipe radiates from different apertures and their transfer functions differ [11].

Wooden pipe wall dimensions matter too. INNOSOUND used FEM/BEM resonator simulations and anechoic measurements to show that width/depth scaling changes formant structure; chimney systems likewise require coupled resonance design [6]. Thus “same pitch, same stop name” does not guarantee the same timbral envelope.

## Implications for Schwellwerk

1. **Separate excitation, resonator and radiation.** Model a jet/flow source feeding a resonator transfer function and radiation paths. A static set of harmonics cannot reproduce onset, pressure dependence or mode interaction.
2. **Prioritize measured transfer functions.** For sampled pipes, record close-mouth pressure/sound and far-field output; estimate natural-mode frequencies, Q and amplitudes with a swept-sine/noise method while also capturing self-sustained sound. For synthesis, use a modal or digital-waveguide resonator with measured, frequency-dependent termination and mouth loading.
3. **Use geometry-aware reduced-order models.** Store flue width, mouth width/height, cut-up, foot/toe, lip offset, languid angle, pipe scale and open/stopped/chimney type. Map these to jet delay/gain, resonator poles, spectral weighting, noise and instability thresholds. Avoid hardcoded universal cut-up ratios.
4. **Treat attack as a control trajectory.** Model pallet/pressure ramp, foot-pressure lag and jet capture; derive per-pipe attack profiles or select measured attack states. Allow pressure-dependent onset noise, pitch glide and lock-in, rather than multiplying a steady waveform by an envelope.
5. **Capture pressure as a multidimensional axis.** Sample several stable wind pressures plus boundary cases near speech failure/overblowing; interpolate smoothly in normal regions and use explicit state transitions near mode jumps. The literature reviewed did not establish a universal cents/mm coefficient.
6. **Preserve controlled stochastic detail.** Wind turbulence and vortex shedding carry realism, particularly in chiff. Use correlated, pressure- and geometry-dependent noise or transient samples, not independent white noise. Keep it deterministic/repeatable where needed for ensemble stability.
7. **Differentiate pipe families through measurable features.** Principal second-partial attack, flute formant placement, string brightness and stopped/chimney even-partial behavior are better modeled from geometry and measured resonances than from stop-name EQ presets.
8. **Build a validation corpus.** For each representative pipe: measure pressure ramp, foot pressure, jet speed where feasible, mouth/endpoint spectra, attack waveform, pitch versus pressure, and listening tests. Include multiple voicers and pipe traditions; INNOSOUND shows the value of laboratory measurement plus craftspeople's evaluation.

## Open questions

- What distributions of pressure-to-pitch sensitivity (cents/mm H₂O) occur across real ranks, and where are the discontinuous overblow/mode-hop thresholds?
- Can recent 3-D CFD/LES coupled to acoustic boundary elements predict the jet/resonator interaction at useful computational cost, or is a calibrated low-order model superior for real-time polyphony?
- How should room coupling and neighboring pipes modify onset, synchronization and beating in a digital organ?
- What objective metrics correlate best with expert judgments of speech/chiff, especially across different national voicing traditions?
- How do temperature, humidity, aging, tuning slots/rolls and pipe-wall compliance modify modal Q and end corrections?
- Need broader measured datasets for principal/flute/string spectra, transient durations by pitch, and chimney dimensions. Published examples above are often individual pipes or project-specific conditions.
- The detailed Fabre–Hirschberg lumped-model review and some classic PDFs were discoverable by citation but not text-fetchable in this pass; equations beyond the sources directly inspected should be checked against original papers before implementation.

## Sources

[1] N. H. Fletcher, “Jet-drive mechanism in organ pipes,” *JASA* (1976). PDF: https://www.phys.unsw.edu.au/music/people/publications/Fletcher1976a.pdf . Also see Fletcher, “Sound production by organ flue pipes”: https://www.phys.unsw.edu.au/music/people/publications/Fletcher1976.pdf

[2] N. H. Fletcher, “Sound production by organ flue pipes,” *JASA* (1976), PDF above; overview of coupled nonlinear/Van der Pol-type behavior. Fletcher & Rossing, *The Physics of Musical Instruments*, Springer: https://link.springer.com/book/10.1007/978-1-4612-2980-3

[3] S. Thwaites and N. H. Fletcher, “Acoustic admittance of organ pipe jets” (1983), repository record: https://openresearch-repository.anu.edu.au/items/8f9b2621-3183-43b4-b2fd-e84f4ee3839e ; PDF: https://www.phys.unsw.edu.au/music/people/publications/Thwaitesetal1983.pdf

[4] W. E. A. Mahu et al., “Attack transient of a flue organ pipe,” *Topics in Applied Mechanics* (1993), pp. 163–171. DOI: https://doi.org/10.1007/978-94-011-2090-6_17

[5] A. Nolle and T. Finch, “Starting transients of flue organ pipes in relation to pressure rise time,” *JASA* 91(4) (1992), 2190–2202. DOI: https://doi.org/10.1121/1.403653

[6] INNOSOUND, “Final Report Summary: Innovative Methods and Tools for the Sound Design of Organ Pipes” (EU project 222104): https://cordis.europa.eu/project/id/222104/reporting

[7] R. Stilwell, “The effects of voicing changes on the harmonic spectrum of flue pipes,” MSU thesis, repository record/download: https://d.lib.msu.edu/etd/12259/FULL_TEXT/view (download access may be blocked)

[8] C. Pykett, “End Corrections, Natural Frequencies, Tone Colour and Physical Modelling of Organ Pipes” (2013, revised 2019): https://colinpykett.org.uk/end-correction-natural-frequency-timbre-physical-modelling-organ-pipe.htm

[9] M. Castellengo et al., “Transient pressure rise time…” ISMA 2004 paper: https://www.lam.jussieu.fr/Membres/Castellengo/publications/2004c-Transient_Pressure%20rise%20time-ISMA.pdf ; Castellengo, “Flute transients analysis”: https://www.lam.jussieu.fr/Membres/Castellengo/publications/1999a1-Flute%20transients%20Analysis.pdf

[10] N. H. Fletcher, “Transients in the speech of organ flue pipes—a theoretical study,” *Acustica* 34 (1976), 224–233. Citation visible at Springer chapter [4].

[11] J. Angster, A. Miklós and P. Rucz, “Acoustics of Organ Pipes and Future Trends in the Research,” *Acoustics Today* 13(1) (2017), article pages: https://acousticstoday.org/issues/2017AT/2017Spring/files/basic-html/page12.html (spectra discussion: pages 14–16)

[12] P. Rucz et al., “Scaling of wooden flue organ pipes…” *Acta Acustica* (2025), PDF: https://acta-acustica.edpsciences.org/articles/aacus/pdf/2025/01/aacus240117.pdf ; full article: https://acta-acustica.edpsciences.org/10.1051/aacus/2024084

[13] T. J. Sutton and S. J. Elliott, “Characteristics of air-jets in flue organ pipes,” IOA proceedings PDF: https://www.ioa.org.uk/system/files/publications/TJ%20SUTTON%20SJ%20ELLIOTT%20CHARACTERISTICS%20OF%20AIR-JETS%20IN%20FLUE%20ORGAN%20PIPES.pdf

[14] M.-P. Verge et al., “Jet formation and jet velocity fluctuations in a flue organ pipe,” *JASA* (1994). Citation/version context in Springer references [4]; author publication listing: https://independent.academia.edu/VergeMarcPierre

[15] M.-P. Verge et al., “Aeroacoustics of the flute” / flue instrument modeling context, 1996 chapter PDF: https://www-fourier.ujf-grenoble.fr/~faure/enseignement/musique/documents/chapter_3_production_of_musical_sounds/1996_Aeroacoustics_of_Musical_Instruments.pdf

[16] B. Fabre and A. Hirschberg, “Physical modeling of flue instruments: A review of lumped models,” *Acustica* 86 (2000), 599–610. Bibliographic confirmation: https://ccrma.stanford.edu/~jos/jnmr/Flutes_Recorders_Pipe_Organs.html

[17] N. H. Fletcher et al., “The nature of organ pipe sound” / pipe-jet feedback studies, 1980 PDF: https://www.phys.unsw.edu.au/music/people/publications/Fletcheretal1980.pdf

[18] J. Coltman, “Sounding mechanism of the flute and organ pipe,” *JASA* 44(4) (1968), 983–992. DOI: https://doi.org/10.1121/1.1911240 (citation listed by Springer [4]).

[19] J. Coltman, “Jet drive mechanisms in edge tones and organ pipes,” 1976 PDF: https://www.ece.uvic.ca/~bctill/papers/numacoust/Coltman_1976.pdf

[20] “Effect of voicing steps on the stationary spectrum and attack transient of a flue organ pipe,” IOA project/paper listing: https://www.ioa.org.uk/node/11541
