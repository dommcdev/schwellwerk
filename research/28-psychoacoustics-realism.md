# 28 — Psychoacoustics of organ sound and perceived realism

Research note for Schwellwerk (virtual pipe organ). Topic: what makes listeners hear "real pipe organ" versus "digital organ", with the perceptual thresholds that decide how much DSP fidelity is worth paying for.

Scope and honesty note: the literature that directly compares pipe organs with digital or virtual organs under controlled listening is **thin**. Most claims in the organ world are anecdotal (builder essays, forums). I separate three things below:

- measured psychoacoustic facts (thresholds, JNDs);
- organ-specific studies (transients, warmth, detuning, hiss and cough);
- engineering inferences I draw from them, marked **[inference]**.

Where I give a number from general psychoacoustics that I did not see in a fetched source, I flag it **[textbook]**.

---

## 1. Summary

1. **No rigorous modern blind study of VPO vs pipes exists in the literature I could find.** The closest evidence:
   - Fletcher et al. (1962/63) found juries could not tell a *synthesised-from-analysis* organ tone from the real one, but could tell a commercial electronic organ from pipes and preferred the pipes [1][2].
   - A Viscount quiz of "digital or pipe?" averaged 5.5/10 (chance is 5.0) [3]. This is a self-selected, loudspeaker-based, uncontrolled quiz, but it shows that recordings of good digital organs are near chance.
   - Pykett and others argue that live, in-room listening is where digital organs fail: too few loudspeakers, intermodulation and mixing distortion, "double ambience" [4][5][6].
   - **Implication:** the realism gap is mostly *not* single-note timbre. It is **many-source behaviour** (spatial spread, decorrelation, interaction and aggregate dynamics), **time variation**, and **playback-chain physics**.

2. **Fletcher's central finding on "warmth":** warmth of organ tone is tied to *level variation of the partials over time*, caused by beating among many nearly coincident partials from slightly detuned pipes and ranks. A chord of 3 keys on full organ had 228–229 measured partials [1][2]. Static spectra sound thin and "electronic". This is the oldest quantitative statement of the realism problem and still the most useful one.

3. **Transients carry identity.**
   - Replacing a pipe's real onset with an amplitude ramp reduced both coarse and fine stop identification by expert listeners [7].
   - Chiff makes attacks sound *shorter*. Free-reed pipes sound "slower" than flue pipes with similar rise times because their partials start with increasing delay and no chiff [8][9].
   - Chiff, "hiss" and "cough" are perceptually separable noise bursts that listeners (musicians and acousticians) can pull apart from the harmonic part [10][11].
   - The real onset is nonlinear and *not exactly repeatable* pipe to pipe and strike to strike [12].

4. **Repetition detection is easy.**
   - Random spectral alteration of sustained tones is poorly discriminated below about 10% relative-amplitude error, moderate at 15–25%, and very good at 30–50% (75% threshold at about 16%) [13][14].
   - But the same alteration is *more* discriminable in repeated notes than in a single long tone. Non-uniform repeats (new random instance each note) are even more discriminable than uniform repeats [15][16].
   - Practical reading: a slightly different-but-wrong spectrum on each repetition is *noticed*. What matters is the *right kind* of variation, not just any variation.

5. **Spatial impression is dominated by source decorrelation and room, not by per-pipe timbre.**
   - ASW follows interaural cross-correlation (IACC) and early lateral energy. LEV follows late lateral energy and its angular distribution [17][19].
   - Many identical or highly correlated signals from one point sound narrow and "flat". Decorrelated multi-point sources sound wide [20][21].
   - Multi-source auralization of an organ is rated more realistic and plausible than a single source (AES 2023) [22]. I could not retrieve its numeric results.
   - For single instruments, more virtual source channels make the source sound more realistic [23].

6. **Pitch and amplitude JNDs are tight, so detuning, wind sag and beating are audible well below what a "random ±few cents" jitter would imply:**
    - frequency JND is often about 0.1–0.3% (roughly 2–5 cents) for mid-frequency tones under favourable conditions; thresholds depend strongly on stimulus and task [25][81][82];
   - amplitude JND is about 1 dB, and 0.7–1.2 dB for piano tones [26][27];
   - roughness/fluctuation JND is about 17% in modulation-depth terms [28];
   - onset-asynchrony thresholds run from 2 ms (detection with steady tones) to 20–40 ms (order and musical contexts) [29][30].

7. **Low end:** the visceral part of 16′/32′ is partly *tactile*. Vibrotactile cues measurably raise perceived concert quality and loudness, and the effect is strongest when the vibration is congruent with the sound [31][32][33]. Speakers that cannot move air at 16–32 Hz drop this channel entirely.

8. **Wind interaction is a real, measurable effect of pipe organs.**
   - Neighbouring pipes lock frequency (Mitnahme / synchronisation), with strongly nonlinear coupling that depends on distance [34][35][36].
   - Shared wind causes pitch and level sag when many pipes speak [37].
   - Hauptwerk's wind model drives per-pipe pitch, amplitude and harmonic content [38][39] and its community regards it as a major realism factor [40].
   - Colin Pykett's "double ambience" argument is that sampled (wet) organs get two stacked room responses [5].

---

## 2. Detailed findings

### 2.1 Pipe vs electronic/digital: what has actually been measured

**Fletcher, Blackham & Christensen, JASA 1962–63 [1][2].**
- Setup:
  - The BYU Smith Auditorium pipe organ (formerly the Salt Lake Tabernacle organ) was recorded by microphones at several audience positions.
  - They measured partial structure, attack and decay, and "levelgrams" (level versus time per partial).
  - They built synthetic tones from the analysis and judged them with juries of musicians and laymen.
- Results:
  - Juries could **not** distinguish the synthetic tones from the real organ tones.
  - Juries **could** distinguish a commercial electronic organ from pipes, and clearly preferred the pipes.
  - "Warming" the electronic organ's tone with a 5-track recorder (several slightly shifted copies) made some listeners prefer it. The majority still preferred pipes; the authors called this inconclusive.
- Mechanism:
  - Warmth is associated with the level variation of the partials, which is caused by several partial frequencies lying close together and beating.
  - With all pipes perfectly in tune, a full-organ triad would have only 38 distinct frequencies. Real instruments exceed 228 partials because pipes are not exactly in tune.
- Lesson: realism required (a) the right transients and decay and (b) *the beating texture arising from slight detuning of many partials*.

**FTC/Hammond blind tests, 1936–37** (historical context). The case rested on blind pipe-versus-Hammond identification. A cited dissertation notes that a pipe organ, being additive, "was manipulated during the test so that lay listeners could not tell the instruments apart" [41]. This is consistent with Fletcher: given the right spectrum, lay listeners are fooled in single-source tests.

**Viscount "Digital or Pipe?" quiz [3].** Ten recordings, five on each instrument. The average score was 5.5/10, against 5.0 expected by chance. Uncontrolled and self-selected, so it is only indicative. The author notes that critics who say "you can tell instantly" are also listening through loudspeakers.

**Comerford & Comerford, hybrid pipe/digital choruses [42].**
- Experts (players and builders) assessed hybrid choruses in a dry acoustic.
- Given careful voicing of the digital stops, stop *family* was not a barrier to a musically satisfactory pipe/digital blend.
- This suggests tonal substance can be matched. What remains is time-variance, space and radiation.

**Ruiz et al. 2020 [43]** (not organ-specific). Music students (n=96) and professors (n=9) showed weak ability to discriminate deep-sampled instrumental recordings from acoustic ones. Many doubted such expressive performance was possible with samples. That is a reminder that **performance and expression cues often drive the "real" judgement more than timbre does**.

**Critique side.** Pykett argues that intermodulation and "signal mixing" distortion from too few or poor loudspeakers is the most audible defect of digital organs: the sound degrades as stops and notes build up [4]. Several organists on forums make the same point from experience [6]. I did not find a controlled study of this. Treat it as a strong hypothesis consistent with ordinary loudspeaker physics. **[inference]** Tweeters and woofers handling ~200 simultaneous partials do intermodulate. Pipes radiate independently from many physical points.

### 2.2 Static versus fluctuating spectrum, micro-variation, "shimmer"

- Fletcher: warmth ∝ partial level variation from beating [1][2].
- Acta Acustica 2024, targeted detuning (celeste ranks) [44]:
  - Two complex tones that differ by a few Hz produce amplitude modulation, perceived as *fluctuation strength*.
  - For a harmonically rich pair (Viol di Gamba + Viol Celeste), the **normalised spectral centroid swings from 2.12 to 3.55** within one beat cycle (static value 2.67). The *timbre* undulates, not just loudness. Beat cycle in the example is 0.5 s (about 2 Hz).
  - A flute celeste produces only loudness fluctuation because it lacks upper-partial content.
  - Slightly detuned dyads can be rated more pleasant than pure intervals. The acceptable detuning limit is related to the frequency difference limen.
  - Builders tune celestes either at constant beat rate (e.g. 2 Hz across the compass) or with pure octaves, so beats double per octave (5 doublings over 61 notes). The latter makes bass beats too slow and treble beats too fast. Hybrids also exist ("Terzschwebung").
- Fluctuation strength peaks near **4 Hz modulation** (unit vacil) and roughness near **70 Hz** (unit asper); fluctuation covers roughly below 20 Hz, roughness about 15–300 Hz. Periodic modulation gives higher values than stochastic [28][45][46]. Roughness JND is about 17%, which corresponds to about a 10% change in modulation depth [28].
- Pykett on voicing: two unison stops drawn on a pipe organ "will almost always be slightly out of tune", with about one beat every few seconds on a recently tuned organ; without this "the sound of the digital organ will be thin and unconvincing". He also checks that octaves are not locked: "There should be some very slow beats between octaves" [47][48]. Practitioner opinion, not an experiment, but it matches Fletcher.
- Speech/voice analogy (weaker evidence for organs):
  - Jitter and shimmer with a 1/f^γ character, not white noise, were rated significantly more human in synthetic voice [49].
  - Some roughness is necessary for synthetic vowels to sound natural [50].
  - Jensen's study of noise in sinusoidal models: *low-bandwidth* amplitude noise (shimmer) sounds "windy" or like random fluctuation, high-bandwidth shimmer sounds "splashing", and frequency noise (jitter) sounds rough. Correlation of the noise across partials matters [51].
  - Violin vibrato synthesis: dropping the amplitude modulation of partials changed quality markedly, while dropping frequency modulation changed little [52].
  - **[inference]** For organ pipes, *correlated per-partial amplitude fluctuation tied to the pipe's own wind variation* is likely more important than random FM.

### 2.3 Attack transients, chiff, wind noise

- **Onset transient significance (JASA 2006 abstract, listed with year 2006 on the index; the abstract refers to Berger-style experiments)** [7]:
  - Expert listeners were good at the *general* tonal character of a stop and worse at precise identification.
  - **Replacing transients with amplitude ramps reduced both general and precise identification.**
  - Conclusion: onset transients matter for stop identification.
- **Free-reed vs flue vs striking reed (Braasch & Ahrens)** [8][9]:
  - Paired comparison with 18 listeners using synthesised hybrids.
  - Rise time of free-reed and diapason partials is similar.
  - The **chiff** raises the maximum rate of change of the log-magnitude amplitude and makes the diapason attack seem **shorter**.
  - **Longer perceived attack** arises from: slower partial rise, initial delays that grow with partial number, and a spectrum that falls with frequency.
  - Free-reed pipes also glide upward in fundamental during the attack.
  - Chiff centre frequency in the Principal 8′ example is near the third harmonic [9].
- **Hiss and cough (Rioux et al.)** [10][11]:
  - An expert organ builder distinguishes "hiss" and "cough" from "chiff" as characteristic noise bursts in the flue-pipe transient.
  - Musicians and acousticians could extract the noise from the harmonic content in a separation task, despite the sounds being quite similar. Distinguishing hiss from cough was much harder and required experience.
  - Rioux's PhD thesis (Chalmers 2001) is the main source on voicing descriptors and transient speed perception [11][53].
- **Transient variability:** the onset is nonlinear and "lacks exact repeatability" (Hruška & Dlask 2020). A single PCA component, related to the inverse Strouhal number, describes transients as a function of blowing pressure and cut-up height in their experiment [12].
- **Pre-voicing physics:** the Fletcher-era note that Hammond-type electronics start with a "perfect sforzando onset" while real organ pipes do not receive air at precisely the same instant [54]. Also, pipe speech depends on how many other stops and notes are being asked for [47].
- **Touch sensitivity:** Inspired Acoustics notes that many mechanical-action organs are touch-sensitive in their pipe-speech transients, and that this is under research [55].
- **Hauptwerk docs** treat release samples as important to realism, with *multiple* releases chosen by how long the pipe has sounded, because "the character of the pipe sound changes considerably during the early parts of its speech" [38]. Missing this gives a "harp-like" effect in fast passages [39][56].

### 2.4 Sample repetition ("machine gun") and identical attacks

- Standard sampler fixes: round robin, random robin with exclusion of the last sample, small random pitch (a few cents), small random start-time shifts, neighbouring-note samples retuned [57][58][59].
- A 2020 Linux Audio Conference paper on drum sample selection gives a useful formulation. Choose a sample close in "power" to the request, not recently played, with randomisation and locality (similar powers treated similarly), and do not gain-scale samples because that "makes it sound less natural" [58].
- A Theseus (Finnish thesis) note: round robin repetition problems stem from samples not matched closely enough in volume, timbre, timing or transients, and a sample with a distinct character "sticks out" [59].
- **JAES 2014, Lee & Horner [15][16]:**
  - Eight instrument tones were resynthesised as eight 0.25 s repeated notes, with random spectral alterations of 8–48%.
  - Repeated-note sequences were *more* discriminable than a single 2 s tone, especially at low error levels.
  - Non-uniform sequences (a new random instance per note) were more discriminable than uniform ones.
  - Discrimination correlated with spectral incoherence.
- **Horner et al. JASA 2004 and the 2003 ICMC/WASPAA paper [13][14]:**
  - Random harmonic-amplitude errors: poor discrimination for 1–10%, moderate for 15–25%, very good for 30–50%. The 75% threshold is about 16%.
  - Musically experienced listeners did better at 16–32%.
  - Instruments with high spectral incoherence (trumpet 0.184, violin 0.193) were less discriminable at 16% (0.64–0.68) than ones with low incoherence (horn 0.057 had 0.77).
- Implication: **random variation must be perceptually *plausible***. The listener hears "that's not the same instrument state", not "that's different". Variation should come from the physical degrees of freedom of the pipe/wind/room, and be larger on attack and release than in the steady sustain.
- Expressive-timing perception (Reger organ study): human-like timing variation was rated more expressive than mechanical [60]. That is a performance matter, but it supports allowing the engine to *not* quantise anything (key-down timing resolution, valve-opening time).

### 2.5 Wind interaction, sag, and pipe coupling

- **Synchronisation (Abel, Bergweiler, Fischer & Bader):**
  - A pipe driven by a loudspeaker, or two neighbouring pipes, show frequency locking (Arnold tongue) [34][35][36].
  - Within the locked region the phase difference sweeps π, producing about 6 dB cancellation at anti-phase and up to 12 dB amplification at in-phase, with a deeper dip (15 dB gap) when a Helmholtz-resonator-like behaviour adds in [35].
  - Wind pressure variation of ±9 Pa on 700 Pa gave ±0.1 Hz frequency variation, which sets the resolution floor; temperature changes caused about 2 Hz drift [35].
  - Two-pipe coupling is strongly nonlinear and depends on distance (Fischer, Bader & Abel 2016) [36][61].
- **Historical-organ acoustics (Springer 2024):** if the wind supply is weak or unsteady, using several large flue pipes at once causes a slight but sometimes audible pitch shift. Pipes close together influence each other in pitch (Mitnahme) [37].
- **Hauptwerk wind model [38][39][62]:**
  - Fluid-dynamics model of wind supply; per-pipe airflow modulates pitch, amplitude and harmonic content; every pipe interacts with every other.
  - Practitioners say it needs careful tuning: too small a reservoir and strong damping gives "flat and constantly wavering", too large gives "static" sound; a "more dynamic transient" is preferred by some voicers [40].
  - One sample-set producer calls the wind model "one of the things that takes Hauptwerk to a whole different level of authenticity" and says wind sag is a "hallmark of a living, breathing, dynamic pipe organ experience" and "missing in 99% of digital/virtual instruments" [63]. (Opinion, not measurement.)
  - Others advise that wind-model quality and tremulant model resolution (time step) "noticeably" affect clarity [62].
- **Tremulant:** one producer states that Hauptwerk's built-in tremulant model sounds "a hundred percent more convincing" when convolution reverb is applied to the dry artificial tremulant [64]. Samples with recorded tremulant versus synthetic modulation are a known fork [65]. In reality the tremulant modulates *both* pitch and level via the wind, differently per register [65].

### 2.6 Space: ASW, LEV, decorrelation

- **Definitions:** ASW depends on early lateral reflections and is predicted by IACC and J_LF; LEV depends on late lateral energy (L_J, in ISO 3382 Annex A). Late lateral energy fraction and late IACC are *poor* LEV predictors on their own [19].
- **Bradley & Soulodre's key LEV finding** (reviewed in [19]): angular distribution of the late sound and its overall level correlate best with LEV. Later studies add that sound from above and behind also matters [19].
- **IACC and source width:**
  - ASW ↑ as IACC ↓ [17][66]. Waveform coherence is measured in 1/3-octave bands (about critical bands) [66][67]. At high frequency the ear tracks *envelope* coherence, not waveform [66].
  - Weber-law JND for ASW: ΔDICC/(1−DICC) ≈ 0.2–0.3 [68]. A 0.1 rise in DICC shrinks ASW by about 4°, and +1 dB BSPL widens it by about 1.6° [68]. A 0.1 decrease in DICC equals about +2.6 dB BSPL in ASW terms [68].
  - A headphone study: ASW grows about 4.8° per 0.2 drop in IACC and about 5.4° per +10 phon [69].
  - Frequency dependence: the IACC–width relation depends on band; low-frequency widths behave differently [17][70]. Cross-talk in loudspeaker playback lowers ASW scores by about 0.4 on a normalised scale and compresses what IACC predicts [70].
- **Decorrelation:** correlated point sources fuse into a narrow image; uncorrelated ones produce a wide image, and dense uncorrelated points can fuse into one large source. Sub-band decorrelation can give different widths per frequency band [20][21].
- **Organ-specific:**
  - Canfield-Dafilou & Katz (AES 155, 2023): dry organ recordings from microphones inside the buffets were auralised in a calibrated church model with virtual-source configurations from a single central source up to one virtual source per microphone track. A listening test judged realism and plausibility [22]. I could not access the numerical results (the HAL page was behind a bot check). The abstract only promises "suggestions for simulating the sound of a pipe organ in a geometric acoustic model".
  - Multi-channel auralization of solo instruments (Otondo & Rindel-style): more channels give higher realism ratings; perceived size results are unclear; more channels make source orientation easier to identify [23]. Rindel's clarinet test: 5–10 partial sources beat 1–2 for naturalness of timbre, and the source sounded "flat" with a single channel [71].
  - The MusicSphere project (DAGA 2026) describes characterising each pipe as a virtual source with its own tone and directivity, and notes multiple scattering among pipes [72].
  - Pipe organ buffet radiation patterns have been measured under different excitation strategies (Villegas Curulla et al.) [73]. Cited but I only saw the reference list.
- **Pykett on room and ambience:**
  - "Double ambience": wet samples recorded in room A are played in room B. Room ambience grossly alters harmonic amplitudes, and this changes over centimetres, so the second room distorts an already-distorted spectrum [5].
  - His demo: two microphones 13 cm apart in a small room recording one loudspeaker producing a trumpet pipe gave strongly different timbres (one with a dominant 7th harmonic, one with a dominant 3rd) [5]. This is an acoustic fact (comb filtering/modes), not a perceptual experiment.
  - The Hauptwerk guide says release-tail truncation "is never completely the same as using true dry … samples, mainly because a room acoustic also affects the attack and sustaining portions" [39][56]. A VPO-institute guide calls wet recording "a legacy technology" with causality-violating problems and favours dry recording plus IR convolution (with lots of work for the spatiality, e.g. three weeks of IR recording for one organ) [74].
  - Hauptwerk users report that stereo samples with extra reverb sound worse, while surround samples with front/rear pairs sound "very good… with a sense of space and presence that simply isn't there with stereo alone" [75].

### 2.7 Loudspeakers versus real pipes, and the visceral low end

- **Loudspeaker problems (practitioner claims):** intermodulation and Doppler between bass and treble through one driver; "pedal notes must be relayed via a separate channel via woofer speakers" [6]; one loudspeaker per few notes. The general point that independent radiators avoid cross-modulation in the radiating element is physically sound **[inference]**, but I have no study quantifying audibility at organ levels.
- **Tactile/vibrotactile data:**
  - Merchel & Altinsoy: adding seat vibrations derived from audio (low-passed at 100–200 Hz, or amplitude-modulated 40/80 Hz sinusoids following the envelope) improved *overall quality of the concert experience* (p < 0.01). One test excerpt was Bach's Toccata in D minor on a church organ [31][32][33].
  - Vibrotactile detection threshold: about 20–25 dB above the hearing threshold at some body locations (Møller & Pedersen) and about 120 dB SPL as the "threshold of feeling" for the whole body (Dodge & Jerse) [76].
  - Congruent vibration raised "musical engagement" with effect size d > 1.3 over headphones alone, while incongruent vibration hurt preference [77].
  - Vibrations can also increase perceived loudness (Merchel's "loudness illusion") [78].
  - Body-resonance sensitivities peak near 20 and 60 Hz in one full-body haptic study [79].
  - Caution: tactile *spectral* discrimination is poor (masking toward higher frequencies; instruments with strong transients are distinguishable, the organ was not) [80]. So tactile low end should be a **bass-weighted, envelope-correct, congruent** cue, not a second full-range channel.
- Infrasonic hearing: threshold above 70 dB below 20 Hz [76]. 32′ pipes (16 Hz fundamental) are mostly *felt and perceived via harmonics*; the missing-fundamental effect gives the pitch even when the fundamental is not radiated. **[textbook]**
- Low-pitch resolution: pitch discrimination degrades below about 200 Hz; thresholds approach a semitone at very low frequencies [24][81]. Slight pedal detuning is thus much less audible as pitch, but still audible as *beating* between partials of stops and as roughness.

### 2.8 JND reference table

| Quantity | Value | Source |
|---|---|---|
| Frequency, pure tone, mid range | Δf/f ≈ 0.1% at 1 kHz (1 Hz is about 1.7 cents); reported DLs span roughly 0.1–0.4% above 30 dB SPL | [25] |
| Frequency, complex tone | same or better than pure; 0.1% (complex), 0.2% (single harmonic) | [25] |
| Frequency, trained musicians | 0.13% mean vs 0.86% non-musicians | [82] |
| Frequency, extreme case | 0.35 cents at 1 kHz for extensively trained listeners | [81] |
| Frequency, in sequence context | Weber fraction 0.015 for musicians with natural complex tones inside 4-tone sequences | [24] |
| Frequency, below 200 Hz | threshold rises toward a semitone at very low frequencies | [81] |
| Frequency, general-purpose quote | 5–15 cents; 0.3–1% | [83][84] |
| Amplitude | about 1 dB; 0.68–1.22 dBC for piano tones (experienced pianists lower) | [26][27] |
| Intensity JND vs duration | independent of duration above 200 ms, +3 dB per halving below | [25] |
| Roughness | JND about 17% (about 10% change in modulation depth) | [28] |
| Roughness peak | 70 Hz modulation; asper = 1 kHz, 60 dB, 100% AM at 70 Hz | [28][45][46] |
| Fluctuation strength peak | about 4 Hz; vacil defined analogously; fluctuation < ~20 Hz | [45][46] |
| Beating regimes (Helmholtz) | < 20 Hz fluctuation; > 20 Hz roughness; > ~120 Hz separately heard | [46] |
| Asynchrony detection, steady tones | about 2 ms (Zera & Green) | [29] |
| Temporal order, pure tones / piano tones | about 15–20 ms / about 20–30 ms | [29][30] |
| Perceived-synchrony threshold, complex sounds | about 30–40 ms | [30][85] |
| Asynchrony in ensembles | natural instrument onsets differ by 30–40 ms | [85] |
| Two-event segregation (fast attacks) | ≥ 40 ms between P-centres | [86] |
| Loud-before-soft masking | a louder tone leading by about 27 ms is often heard as simultaneous; a softer leader is not | [87] |
| Nonmusician tolerance | up to 38–39 ms for soft-attack instruments | [86] |
| ASW Weber ratio | ΔDICC/(1−DICC) ≈ 0.2–0.3 | [68] |
| ASW vs IACC | about 4–4.8° per 0.1–0.2 IACC change; about 1.6° per dB BSPL | [68][69] |
| Spectral random error | poor < 10%, moderate 15–25%, good ≥ 30%; 75% threshold about 16% | [13][14] |
| Vibrotactile threshold | about 20–25 dB above hearing threshold at some sites | [76] |

---

## 3. Implications for Schwellwerk (prioritised)

Priority reflects *expected effect on perceived realism per unit of engineering cost*, drawing on the evidence above. Items marked **[inference]** are extrapolations.

### P0 — things that, if missing, make the organ sound digital regardless of sample quality

1. **Per-pipe independent time variation (beating texture, "Fletcher warmth").**
   - Every sounding pipe needs its own slowly varying frequency and amplitude state. Do not play the same sample at identical pitch and phase for two stops or two ranks.
   - Per-pipe detune offsets in the range of a few cents, stable per pipe, plus slow wander. Slow beats between unisons and octaves (one beat per few seconds [47][48]) must emerge naturally, not be locked by exact equal-temperament pitch.
   - Make sure the beating produces *timbre* variation, not just loudness variation. The centroid swing in the celeste study was 2.12 to 3.55 on c/f = 2.67 [44]. That is only possible if upper partials are present and independently phased.
   - Phase randomisation per pipe at note start, so that identical-frequency partials in different ranks do not add coherently (this is also the decorrelation requirement in 6).
   - Keep detune well above the frequency JND where the effect is meant to be heard (beating needs only a fraction of a Hz), and well below it where it is not (do not produce audible mistuning of single notes: about 5–10 cents is clearly noticeable in complex tones [24][25][83]).

2. **Transients: preserve and vary the real onset (chiff, hiss/cough, partial start delays, fundamental glide).**
   - Never synthesise attacks with amplitude ramps [7].
   - Store the onset as a time-frequency structure, not a gain envelope: partial-by-partial start delay and rise, chiff noise burst with its own spectral centre (near 3rd harmonic in the Principal example [9]), and the up-glide for reeds [8][9].
   - Vary the onset per strike with *physically linked parameters*: wind pressure at the moment of speech, number of other pipes drawing wind, key touch (valve opening speed), and a random per-strike component [12][47][55].
   - Per-strike random factor must be **non-uniform** and correlated across partials the way real onsets are; otherwise Lee & Horner show it is *more* detectable [15][16].
   - Attack must not be time-quantised coarser than about 1–2 ms of key-down handling; onset-asynchrony detection can be as fine as 2 ms with steady tones [29], and the onset timing among simultaneously played notes helps polyphonic separation (see 8).

3. **Spatial decorrelation across pipes and stops.**
   - The single most robust prediction from IACC/ASW literature: a large, wide, enveloping source needs *uncorrelated* signals reaching the two ears. Many pipes in different physical places inside a case produce this naturally [17][20][21]; a VPO that sums mono pipe samples into 2 speakers does not.
   - Give each pipe (or at least each rank × region of the case) its own position and directivity, and feed each through its own early-reflection / room-impulse path. Evidence that more virtual sources sound more realistic is positive across organ and instrument auralization studies [22][23][71].
   - Dry samples plus per-pipe, per-source IRs is the approach the VPO community itself calls more future-proof than wet recording [74].
   - Respect the LEV result: late sound should arrive from many angles including behind and above [19]. For headphone and stereo-speaker listeners this means binaural/ambisonic rendering is needed to convey LEV, not just a stereo reverb.
   - Target IACC ranges per frequency band (about 1/3 octave) rather than broadband, and keep envelope coherence low at high frequencies [66][67].

### P1 — strong effects with moderate cost

4. **Pipe/wind interaction model with per-pipe consequences.**
   - Model a shared wind system (reservoir, regulator, chest, per-pipe draw) that yields sag, transient overshoot ("more dynamic transients" [40]), and per-pipe pitch/level/harmonic changes [37][38][39].
   - Add optional **pipe-to-pipe frequency pulling** for near-unison neighbours. Measured nonlinear synchronisation exists [34][35][36], so a simple Kuramoto-style coupling between near-unison pipes on the same chest, distance-weighted, could give "locking" of unisons. **[inference]** Whether listeners notice or prefer it is unstudied; make it a switch.
   - Keep time resolution of wind/tremulant processing high enough to avoid zipper artefacts (Hauptwerk exposes this as a quality setting [62]).
   - Tremulant should act through the wind model (per-pipe pitch *and* level, differing by register) rather than as a global LFO [65].

5. **Release and room behaviour: multiple release states and causal room.**
   - Release character depends on how long the pipe has sounded; "harp-like" behaviour appears otherwise [38][56].
   - Use dry pipe recordings and apply room impulse responses causally to both attack and release. Hauptwerk's own documentation concedes that tail truncation cannot model room effects on the attack and sustain [39][56].
   - Avoid double ambience [5]: record dry/close and have the engine place the sound.

6. **Non-repetition done right.**
   - Choose from a pool of real strikes per pipe, selection by *similarity in a perceptual space* (like the "locality" requirement in [58]) and exclude the last N used.
   - Do not gain-scale samples to simulate dynamics [58]; organ pipes have no velocity anyway, so variation should come from wind state and touch, not velocity layers.
   - Add continuous, *low-order, correlated* variation of the spectrum (a few spectral-envelope degrees of freedom) rather than independent random per-harmonic gains. Independent per-harmonic errors of > 15% are detectable [13][14], and "spectral incoherence" is what predicts detection [13][15].
   - Consider synthesising the sustain from a model fitted to the real loops (the analysis → synthesis path Fletcher proved indistinguishable in 1962 [1]) so that each pipe can have unbounded non-repeating sustain without loop artefacts.

7. **Playback chain: more channels, less intermodulation.**
   - Provide a multi-channel output design: separate subwoofer/pedal path, front/rear (and height) channels, per-division outputs. The Hauptwerk user community does this with front/rear/sub [75].
   - Keep headroom: the "degrades as stops and notes build" complaint [4] is a loudspeaker-chain and mixing-headroom issue. Provide a clean-gain-staging and soft-limiting strategy that does not intermodulate (oversampled, true-peak).
   - Ship a measurement/calibration tool (speaker positions, delay, level) because the spatial result depends on the listener's setup.

### P2 — worthwhile refinements

8. **Onset-time structure of ensemble playing.** Do not align all note onsets to the same sample. Real chords have 10–40 ms spread from the player alone [85][87], and per-pipe speech delays in real organs vary further. Time-align *perceptually* (P-centre) when mixing attack-slow and attack-fast stops [86].

9. **Tactile/low end.** Offer an envelope-derived vibration output (bass-shaker or seat transducer), low-passed at about 100–200 Hz or using 40/80 Hz AM sinusoids as in [31][32][33], and make sure it is *congruent* with the audio (incongruent vibration is rated worse [77]). For loudspeaker playback, make sure the pedal reaches 16 Hz (or synthesises the fundamental with harmonics to exploit the missing-fundamental effect **[textbook]**).

10. **Celeste/mixture tuning tools.** Provide builder-style celeste tuning presets (constant beat rate, pure octaves, Terzschwebung) from [44], with beat-rate display. Mutations must be tuned *just*, not equal-tempered; wrong tierce tuning gives fast, rough beats [48].

11. **Per-stop stability models.** Different pipe families behave differently: flutes lack the upper partials to give timbral undulation [44]; free reeds glide and have delayed partials [8][9]; striking reeds start more simultaneously and fast [8].

12. **Evaluation methodology.** Build a blind A/B harness in-product: same organist, same room, same registration (as in the Marshall & Ogletree "Mission" test design, which is a direct pipe-vs-digital head-to-head, although marketing material and not peer-reviewed [88]). Use paired comparison and discrimination thresholds, not Likert "realism" only. Use *live in-room* rather than recording-through-speakers tests, since recordings flatten exactly the differences that matter (spatial and radiation) [6].

### What probably does *not* matter as much (given the evidence)

- Absolute single-pipe spectral accuracy beyond about 10% harmonic amplitude error [13][14]; Fletcher's synthesised tones were indistinguishable once beating and attack were right [1].
- Very fine pitch quantisation of pipe tuning above the JND for the pitch use case; what matters is whether the detune produces the intended beat rate.
- Per-sample loudness variation as a "humanisation" tool; amplitude JND is about 1 dB, so variation below about 0.5 dB is imperceptible per se, yet it still alters beating. **[inference]**

---

## 4. Open questions

1. **No controlled test of "VPO vs pipes, live, same room, loudspeaker vs real".** What is the actual detection rate of trained organists? Which cue do they use (spatial, transient, low-end, something else)? Suggest Schwellwerk run its own test.
2. **How audible is pipe-to-pipe frequency locking** in musical conditions? The physics is documented [34][35][36]; perception is not. Do listeners prefer locked unisons (clean, quiet) or beating ones (warm)? The Acta Acustica 2024 work suggests pleasantness persists for small detuning, tied to the frequency difference limen [44].
3. **Acceptable and expected statistics of per-strike onset variation.** Hruška & Dlask show non-repeatability and a one-parameter description [12], but no study quantifies how much per-strike variation is *perceptually necessary*. The Lee & Horner results warn that "wrong" variation is more audible than none [15][16].
4. **Perceptual weight of the loudspeaker intermodulation hypothesis.** Claims by Pykett and forum users [4][6] are plausible but unmeasured at organ listening levels; a test with a 2-way versus many-channel playback of identical dry content would settle it.
5. **How many virtual sources are enough?** The AES 2023 organ study compares source configurations [22], but I could not read the numeric results. Rindel's clarinet data suggest 5–10 [71]. Organs with hundreds of pipes at different positions might need position per rank or per chest section. Read the paper before fixing the architecture.
6. **Role of room–pipe coupling on the source side** (pipe speech influenced by the room: the Hauptwerk guide notes room acoustics affect attack and sustain [39][56]; Fletcher saw room effects in the data [1]). It is not clear how to model this without per-pipe in-situ measurements.
7. **Tactile channel for a home player:** is seat/floor vibration worth the hardware, and what is its effect specifically on organ realism (not just "quality")? Only general music studies were found [31][32][33][77].
8. **Hearing-model fidelity for rating roughness/fluctuation in organ chords:** ECMA-418-2 and Zwicker/Fastl metrics are validated on noise and synthetic AM tones [28][45][46], not dense chords of 200+ partials; use them for regression testing only.
9. **Individual differences:** experienced organists and musicians have lower pitch and amplitude JNDs [26][82] and different strategies (e.g. organists call a less reverberant organ "clear" while non-organists do not [89]). Target listener should be defined.

---

## 5. Sources

Numbers match the inline citations. Only links seen during this research are listed. Items marked (abstract only) or (paywalled/blocked) were not read in full.

[1] Fletcher, Blackham & Christensen, "Quality of Organ Tones", JASA 35(3), 1963 (BYU PDF). https://physics.byu.edu/docs/publication/1503
[2] Same, JASA abstract (1962 listing). https://doi.org/10.1121/1.1937089
[3] Viscount Organs, "Digital Organ or Pipe Organ – Can you tell the difference?" https://viscountorgans.net/digital-organ-or-pipe-organ
[4] C. Pykett, "The End of the Pipe Organ?" https://www.colinpykett.org.uk/EndOfPipeOrgan.htm
[5] C. Pykett, "Double ambience – the Achilles Heel of sampled sound synthesis". https://www.colinpykett.org.uk/double-ambience-sampled-sound.htm
[6] Music: Practice & Theory Stack Exchange, "Is there a noticeable difference in sound quality between a mechanical pipe organ and an electronic one?" https://music.stackexchange.com/questions/84177/is-there-a-noticeable-difference-in-sound-quality-between-a-mechanical-pipe-orga
[7] "Onset transient significance in listener identification of pipe organ stops", JASA (abstract only). https://doi.org/10.1121/1.4786398
[8] Braasch & Ahrens, "On the perception of free reed organ pipes", JASA 106(4), 1999 (abstract). https://doi.org/10.1121/1.427820
[9] Braasch, "On the acoustical quality of free-reed organ pipes", ISCA AQS 2003. https://www.isca-archive.org/aqs_2003/braasch03_aqs.pdf
[10] Rioux, Västfjäll, Yokota & Kleiner, "Noise quality of transient sounds: Perception of 'hiss' and 'cough' in a flue organ pipe", JASA 105, 1999 (abstract). https://doi.org/10.1121/1.425805
[11] Rioux, "Methods for an objective and subjective description of starting transients of some flue organ pipes", Acta Acustica 86, 2000. https://hal.science/hal-01107030
[12] Hruška & Dlask, "On a Robust Descriptor of the Flue Organ Pipe Transient", Archives of Acoustics 45(3), 2020. https://acoustics.ippt.pan.pl/index.php/aa/article/view/2651
[13] Horner, Beauchamp & So, "Detection of Random Alterations to Time-Varying Musical Instrument Spectra", JASA 116(3), 2004 (PDF excerpt). https://www.ieda.ust.hk/dfaculty/so/pdf/Horner-et-al-2004-JASA.pdf
[14] Horner & Beauchamp, "Discrimination of Sustained Musical Instrument Sounds Resynthesized with Randomly Altered Spectra", ICMC/WASPAA 2003 (abstract). https://researchportal.hkust.edu.hk/en/publications/discrimination-of-sustained-musical-instrument-sounds-resynthesiz-2
[15] Lee & Horner, "Discrimination of Random Spectral Alterations in Repeated Notes of Sustained Musical Instrument Tones", JAES 62(10), 2014. https://researchportal.hkust.edu.hk/en/publications/discrimination-of-random-spectral-alterations-in-repeated-notes-o
[16] Lee & Horner, "Detection of Random Spectral Alterations … in Repeated Note Contexts", ICMC/SMC 2014. http://smc.afim-asso.org/smc-icmc-2014/papers/images/VOL_2/1361.pdf
[17] "Frequency dependency of the relationship between perceived auditory source width and IACC for time-invariant stimuli", JASA 117(3), 2005 (abstract). https://pubs.aip.org/asa/jasa/article/117/3/1337/544272/Frequency-dependency-of-the-relationship-between
[19] "An investigation of listener envelopment utilizing a spherical microphone array and third-order ambisonics reproduction", JASA 145(4), 2019. https://pubs.aip.org/asa/jasa/article/145/4/2795/849688/An-investigation-of-listener-envelopment-utilizing
[20] Potard & Burnett, "Decorrelation Techniques for the Rendering of Apparent Sound Source Width in 3D Audio Displays", DAFx 2004. https://dafx.de/paper-archive/2004/P_280.PDF
[21] Potard & Burnett, "Control and Measurement of Apparent Sound Source Width…", ICAD 2004. https://www.icad.org/websiteV2.0/Conferences/ICAD2004/papers/potard_burnett.pdf
[22] Canfield-Dafilou & Katz, "Comparing Virtual Source Configurations for Pipe Organ Auralization", AES 155, 2023 (abstract only; full page blocked). https://hal.univ-lorraine.fr/IJLRDA-LAM/hal-04306196v1
[23] "Objective and subjective evaluations of the multi-channel auralization technique as applied to solo instruments", Applied Acoustics, 2011 (abstract). https://www.sciencedirect.com/science/article/pii/S0003682X1000232X
[24] "Pitch discrimination is better for synthetic timbre than natural musical instrument timbres despite familiarity", PMC9800047. https://pmc.ncbi.nlm.nih.gov/articles/PMC9800047
[25] "Auditory Perception and Cognitive Performance" (USAARL handbook chapter, intensity and frequency DLs). https://usaarl.health.mil/assets/docs/hmds/Section-19-Chapter-11-Auditory-Perception-and-Cognitive-Performance.pdf
[26] "Just noticeable differences in sound intensity of piano tones in non-musicians and experienced pianists", Psychology of Music, 2022. https://doi.org/10.1177/03057356221126203
[27] Wikipedia, "Just-noticeable difference" (amplitude ≈ 1 dB). https://en.wikipedia.org/wiki/Just-noticeable_difference
[28] Delft SQAT toolbox paper (roughness JND 17%, 70 Hz peak). https://pure.tudelft.nl/ws/portalfiles/portal/168811874/2023_INTERNOISE52_Chiba_SQAT_a_MATLAB_based_toolbox_for_quantitative_sound_quality_analysis.pdf
[29] Goebl & Parncutt, "The perception of note asynchronies in piano music". https://www.ofai.at/~werner.goebl/papers/goebl_parncutt_smpc2001.pdf
[30] "Perception of synchronization in singing ensembles", PLOS ONE 2019. https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0218162
[31] Merchel & Altinsoy, "Auditory-Tactile Experience of Music", Springer 2018. https://link.springer.com/chapter/10.1007/978-3-319-58316-7_7
[32] Merchel & Altinsoy, "Auditory-Tactile Music Perception", ICA 2013. https://www.ica2013montreal.org/Proceedings/mss/015030_1.pdf
[33] S. Merchel, "Music Driven Vibrations" research page. https://sebastianmerchel.de/audio_driven_vibrations.html
[34] Abel et al., "Synchronization of organ pipes: experimental observations and modeling", arXiv physics/0506094. https://arxiv.org/pdf/physics/0506094
[35] "Synchronization of Sound Sources", arXiv 0904.2449. https://arxiv.org/html/0904.2449v2
[36] Fischer, Bader & Abel, "Aeroacoustical coupling and synchronization of organ pipes", JASA 140(4), 2016 (PubMed abstract). https://pubmed.ncbi.nlm.nih.gov/27794343
[37] "Aspects of Sound Structure in Historic Organs of Europe", Springer 2024. https://link.springer.com/chapter/10.1007/978-3-031-57892-2_13
[38] Hauptwerk Installation and User Guide v9 (wind model, multiple release samples). http://downloadhauptwerk.com/documents/hw9/HauptwerkInstallationAndUserGuide.pdf
[39] Hauptwerk Installation and User Guide v8 (release truncation limitation). https://www.hauptwerk.com/wp-content/uploads/dlm_uploads/2023/08/HauptwerkInstallationAndUserGuide.pdf
[40] Hauptwerk forum, "wind model values". https://forum.hauptwerk.com/viewtopic.php?t=20831
[41] Dissertation excerpt on FTC/Hammond blind tests (Univ. of Michigan). https://deepblue.lib.umich.edu/bitstream/handle/2027.42/115492/TKN_dissertation.pdf?isAllowed=y&sequence=1
[42] Comerford & Comerford, "Some factors affecting the successful use of digital sounds within a hybrid pipe-digital organ" (abstract). https://citeseerx.ist.psu.edu/viewdoc/summary?doi=10.1.1.489.2071
[43] Ruiz, Cooper & Muhammed, "Can they hear a difference?…", J. Popular Music Education 4(1), 2020 (abstract). https://doi.org/10.1386/jpme_00015_1
[44] "Targeted detuning aiming for sensory pleasantness – A case study of Pipe Organs and Accordions", Acta Acustica, 2024 (abstract page; full text returned 403 on fetch, with figures taken from search excerpts). https://acta-acustica.edpsciences.org/articles/aacus/abs/2024/01/aacus240029/aacus240029.html
[45] Fastl & Zwicker, "Roughness" (Psychoacoustics, Springer). https://link.springer.com/chapter/10.1007/978-3-540-68888-4_11
[46] ECMA-418-2 (roughness/fluctuation strength). https://www.ecma-international.org/wp-content/uploads/ECMA-418-2_4th_edition_june_2025.pdf
[47] C. Pykett, "Voicing Electronic Organs". http://www.colinpykett.org.uk/voicing_electronic_organs.htm
[48] C. Pykett, "Electronic Organs". https://www.colinpykett.org.uk/electronic_organs.htm
[49] Aoki & Ifukube, "Two 1/f fluctuations in sustained phonation and their roles on naturalness of synthetic voice", 1996. https://ui.adsabs.harvard.edu/abs/1996elci....1...80A/abstract
[50] Rozsypal & Millar, "Perception of jitter and shimmer in synthetic vowels", J. Phonetics 7(4), 1979. https://www.sciencedirect.com/science/article/pii/S0095447019310691
[51] K. Jensen, "Irregularities, Noise and Random Fluctuations in Musical Sounds", JMM 2, 2004. http://www.musicandmeaning.net/issues/showArticle.php?artID=2.3
[52] "The time-frequency characteristics of violin vibrato", JASA 107(1), 2000. https://pubs.aip.org/asa/jasa/article/107/1/598/550459/The-time-frequency-characteristics-of-violin
[53] Rioux, "Sound Quality of Flue Organ Pipes" (IRCAM-hosted paper). http://articles.ircam.fr/textes/Rioux01b/index.pdf
[54] Barnes, "Contemporary American Organ", electronic instruments supplement (Hammond onset). https://www.craftsmanpipeorgans.com/library/barnes-contemporary-american-organ-1952/19-supplement-electronic-instruments
[55] Inspired Acoustics, "Virtual Pipe Organ Basics – How it is made". https://inspiredacoustics.com/en/introduction/how-it-made
[56] Hauptwerk HW6 Features Data Book (wind model, release samples). https://www.hauptwerk.com/wp-content/uploads/dlm_uploads/2020/11/MIL-091-HW6-Features-Data-Book.pdf
[57] EastWest/Quantum Leap Silk manual (repetition script: neighbour sample, start offset, few-cent detune). https://media.soundsonline.com/manuals/EW-Silk-User-Manual.pdf
[58] "On Choosing Best Samples for Virtual Drums", LAC 2020. https://lac2020.sciencesconf.org/316448/LAC_20.pdf
[59] "Replicant orchestra: creating virtual instruments with software samplers" (Theseus thesis). https://theseus.fi/handle/10024/148935
[60] "Expressive timing in German late Romantic organ music" (Per Musi). https://doi.org/10.35699/2317-6377.2020.26080
[61] "The Arnold-Tongue of Coupled Acoustic Oscillators", arXiv 1311.5797. https://arxiv.org/pdf/1311.5797
[62] Hauptwerk Advanced User Guide v9 (wind/tremulant model quality). http://downloadhauptwerk.com/documents/hw9/HauptwerAdvancedUserGuide.pdf
[63] Contrebombarde, "Fun With Wind Modelling". https://contrebombarde.com/concerthall/home/view_cat/cat/3/sort/66/order/last_modified/limit/10
[64] Sonus Paradisi, "Convolution reverb enhances older sample sets". https://www.sonusparadisi.cz/en/blog/convolution-reverb-enhances-older-sample-sets
[65] A. Bonzi, "A new method of implementing tremulant in Hauptwerk". https://www.hauptwerk.andreabonzi.it/pagine/TERZAPAGINA_004_english.html
[66] Aaronson & Hartmann, "Interaural coherence for noise bands: Waveforms and envelopes", JASA 127(3), 2010. https://pmc.ncbi.nlm.nih.gov/articles/PMC2906201
[67] "Appropriate frequency bandwidth in measuring interaural cross-correlation as a physical measure of auditory source width", Acoust. Sci. & Tech. 26(2), 2005. https://www.jstage.jst.go.jp/article/ast/26/2/26_2_179/_article/-char/en
[68] "A practical evaluation method of auditory source width in concert halls" (ASW JND, Weber ratio). https://www.jstage.jst.go.jp/article/ast1980/16/2/16_2_59/_article/-char/en
[69] 基于响度级、耳间互相关系数和中心频率的主观声场宽度预测模型 (ASW prediction model, Acta Scientiarum Naturalium Univ. Nankinensis). https://jns.nju.edu.cn/article/2019/0469-5097/0469-5097-2019-55-5-804.shtml
[70] "The relation between perceived apparent source width and interaural cross-correlation in sound reproduction spaces with low reverberation" (DTU). https://backend.orbit.dtu.dk/ws/portalfiles/portal/55752812/ASWinLowReverberation_final.pdf
[71] Rindel, "Auralization using the single channel method" (multi-channel source representation test). https://odeon.dk/pdf/RADS04-Rindel.pdf
[72] "Acoustical Heritage: Presentation of the European Project MusicSphere", DAGA 2026. https://pub.dega-akustik.de/DAGA_2026/files/upload/paper/599.pdf
[73] Notre-Dame organ project page (references to organ buffet radiation papers). https://alarecherchedenotredame.pasthasears.dalembert.upmc.fr/en/the-mass-is-over-the-story-told/the-organ-at-notre-dame
[74] VPO Institute, "Hauptwerk 4/5 basic IR reverb guide" (wet vs dry vs IR). https://vpoinstitute.org/hauptwerk/hw4-5-basic-ir-reverb-guide/200803_IR_reverb_guide_v102.pdf
[75] Hauptwerk forum, "Stereo vs Surround?" https://forum.hauptwerk.com/viewtopic.php?t=20613
[76] Crawshaw, "Towards Defining the Potential of Electroacoustic Infrasonic Music", ICMC/SMC 2014 (vibrotactile and infrasound thresholds). http://smc.afim-asso.org/smc-icmc-2014/papers/images/VOL_1/0269.pdf
[77] "Vibrotactile enhancement of musical engagement", Scientific Reports 2024. https://www.nature.com/articles/s41598-024-57961-8
[78] S. Merchel, loudness illusion page (linked from [33]). https://sebastianmerchel.de/audio_driven_vibrations.html
[79] Kruijff et al., "The Effect of Vibration and Low-Frequency Audio on Full-Body Haptic Sensations". https://ir.canterbury.ac.nz/server/api/core/bitstreams/77a7531f-b739-4227-b2a4-73056292398f/content
[80] Merchel, Altinsoy & Stamm, "Tactile Identification of Non-Percussive Music Instruments". https://tu-dresden.de/ing/elektrotechnik/ias/aha/ressourcen/dateien/professur/publikationen/Merchel2011k_-_Tactile_Identification_of_Non_Percussive_Music_Instruments.pdf?lang=de
[81] "Scientific Legacy of Professor Andrzej Rakowski in Current Studies of Pitch Discrimination in Music" (low-frequency pitch DLs, 0.35 cents record). https://vibsys.put.poznan.pl/_journal/2019-30-1/articles/vibsys_2019113.pdf
[82] "Influence of musical and psychoacoustical training on pitch discrimination", Hearing Research, 2006 (abstract). https://www.sciencedirect.com/science/article/abs/pii/S037859550600133X
[83] acousticslab.org, Module 05 Pitch (JND 5–15 cents). http://acousticslab.org/RECA220/PMFiles/Module05.htm
[84] acousticslab.org, Psychoacoustics Module 05. http://acousticslab.org/psychoacoustics/PMFiles/Module05.htm
[85] "Relationship between off-scale perception and the perception of simultaneity of two pure tones presented almost simultaneously", Acoust. Sci. & Tech. 22(3), 2001. https://www.jstage.jst.go.jp/article/ast/22/3/22_3_239/_article/-char/en
[86] "All About That Bass Drum? Asynchrony Effects on the Perceived Timing of Compound Musical Sounds", PMC13390590. https://pmc.ncbi.nlm.nih.gov/articles/PMC13390590
[87] Goebl & Parncutt, "The influence of relative intensity on the perception of onset asynchronies". https://www.ofai.at/papers/oefai-tr-2002-17.pdf
[88] Marshall & Ogletree, "The 'Mission' Project" (head-to-head pipe vs digital A/B; marketing material, not peer-reviewed). https://www.marshallandogletree.com/missionproject
[89] Scots & al., BNAM 2004 paper on spectral correlates of organ timbre adjectives (organists vs non-organists on "clear"). http://legacy.spa.aalto.fi/bnam04/webprosari/papers/o07.pdf

