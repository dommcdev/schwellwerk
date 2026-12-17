# 10 — Swell boxes (enclosures, Schwellwerk, Récit expressif)

Research note for Schwellwerk. Scope: how real swell boxes work (construction, acoustics, dynamics, shutter mechanics), how GrandOrgue and Hauptwerk model them, and what that implies for our engine. Numbers are quoted with their source and conditions. Where sources disagree or I could not find a figure, I say so.

## Summary

- **A swell box is not a volume knob.** Closing the shutters attenuates high frequencies much more than low ones. Pykett's generic data put the spread at roughly 35 dB between 30 Hz and 8 kHz with the box fully closed, and the bass fundamentals of low pipes are barely touched [4]. Most builders and modellers agree that the "treble-cut" character is the part worth reproducing [4][6][12].
- **Measured dynamic range is modest: about 10–20 dB** for real swell boxes near 2 kHz, against up to ~50 dB for a crescendo wheel [8][9]. Some boxes are much weaker than that. Lars's Bureå funeral chapel measured only about 10 dB of reduction across most of the band [12].
- **Real closed-box response is box-specific and not a single filter.** Lars's three recordings (home organ, Bureå church, Bureå funeral chapel) differ in shape and in the spikes they show [12]. Hauptwerk fits a shelf-like two-parameter filter per rank and tunes it by ear against reference recordings [14]. Pykett fits a first-order RC low-pass with a corner near 145–160 Hz [4][6].
- **GrandOrgue models only a linear gain.** Its enclosure is a single amplitude multiplier per windchest, floored by `AmpMinimumLevel`. It has no frequency dependence, no shutter inertia, and no change in room sound [1][2][3]. Lars's own GO patches (shelf and low-pass) were still experimental as of his last test page [12][13].
- **Shutters have a real speed limit.** Electric and pneumatic operators move in stages or with a motor, so the sound cannot change instantly however fast the pedal moves [6][7][29]. Available sources give no measured full-travel time for a typical box; that is an open question (see below).
- **Implication:** the most valuable thing Schwellwerk can add over GrandOrgue and Hauptwerk is a *per-box, pedal-dependent, frequency-dependent* response with a physically plausible time response and a closed-state floor that is an audible sound, not silence.

---

## 1. Construction

### 1.1 Shutter orientation

- Vertical shutters are the more common choice. Tickel says they are mechanically simpler, and that vertical shutters can give a directional effect on tone that helps or hurts depending on the room [26].
- Horizontal shutters tend to spread reflected sound more evenly left and right, giving more sonic breadth. They suffer from gravity, and without careful regulation they can be noisy [26].
- Fraunhofer IBP compared a traditional shutter with an "innovative" removable one (developed with Mühleisen). At 2.5 kHz the traditional shutters radiated asymmetrically and the innovative ones symmetrically. The innovative shutters gave about 5 dB more relative amplification at 0°, and their dynamics could be applied in smaller steps, especially at the start of opening [22]. These are laboratory results for those two designs, not a general ranking.
- Shutters are usually on the front face, but can be on the sides or the top. Pre-war Casavant boxes used side and top shutters. Some boxes have both front and side sets, with a "transept shutters" control that disengages one set [26].
- Audsley judged the roof: he said it is generally flat and horizontal, and that if inclined, the incline should rise toward the shuttered front to reflect sound outward [28].

### 1.2 Thickness and material

- Wood is the traditional and, per Pykett, the preferred material. He argues that wood panels vibrate and re-radiate low-frequency energy even when the box is closed, which gives the "thunder" and avoids near-silence [4][6]. Brick and block boxes give "mere volume control" [4][6].
- Thickness: Ruffatti uses 2-inch (≈5 cm) mahogany panels and shades, tested at Fraunhofer IBP [21]. The lab-built box used for the Paris measurements was made of 2 cm slatted-wood panels and measured about 134 × 98 × 58 cm internal [24]. Schwellwerk should expect real boxes between roughly 2 and 5 cm.
- In the HAL study of a simplified buffet (2 cm slatted panels), the closed-facade transmission sits near **−40 dB**, which the authors read as the walls being fairly transparent [24]. The same study finds that facade transmission depends mainly on mass, and that a slot in the facade acts as a high-pass filter [24].

### 1.3 Shutter seal and closed level

- Tickel's target for the closed state is an orchestra playing pianissimo: quiet, but still audible and full in tone. The box does not need to mute the division to silence [26].
- Seals: shutter edges are beveled or rabbeted and fitted with felt or foam, so that humidity changes do not stop the shutters closing or leave gaps that leak tone [26][21].
- Ruffatti notes a specific acoustic trap: with the shutters open, the gaps between blades absorb sound. When closed, the flat blades become reflective and the internal sound pressure rises significantly, which pushes more sound out through the walls. Their fix is an internal device that reduces this reflection [21]. This is a manufacturer's claim and I did not find an independent measurement.

### 1.4 Box as a resonator

- Pykett describes the box air as a Helmholtz resonator whose tuning changes as the shutter apertures change, because the combined shutter gaps act as a vent. This is his qualitative account; I found no measured resonance-versus-shutter data [4].
- Wooden panels can ring sympathetically, mostly at low frequencies, and this colours the sound unpredictably [4].

---

## 2. Acoustics of the enclosed pipes

### 2.1 Frequency response: the core fact

Pykett's generic curves (averaged from his recordings, normalised to fully open) show:

- The box imposes a **low-pass-like treble cut** that deepens as the shutters close. At fully closed, the response is almost flat below ~100 Hz and falls linearly on a log-log plot above that [4].
- He fitted a filter network to his averaged data. The **−3 dB corner** comes out at about **160 Hz**, a rough working figure that he says will not hold for any particular box [4].
- The lowest frequency in his data (≈ 30 Hz, the fundamental of a 16′ stop) is barely attenuated when closed. The top (≈ 8 kHz) can be **about 35 dB** down, a factor of about 56 [4].
- Pykett stresses that the low attenuation applies to the *fundamentals* of low pipes. Their harmonics still fall in the controlled region, so the subjective loss of volume is largely produced by the tone-control action on harmonics [4].

Lars measured three real boxes (closed vs open, spectrum difference) [12]:

| Box | Approx. reduction by band | Notes |
|---|---|---|
| Home organ | ~15 dB at 400–500 Hz; ~10 dB at 2–7.5 kHz; back up to ~15 dB at 11–17 kHz | Small reduction below 400 Hz; many spikes |
| Bureå church main organ | ~15 dB at 400 Hz; ~10 dB at 2.5–6 kHz; ~15 dB at 8 kHz rising to ~20 dB | Bass falls off faster; "more predictable" |
| Bureå funeral chapel | ~10 dB peak below 400 Hz; ~10 dB at 800 Hz–1.6 kHz and at 7 kHz; little reduction above 17 kHz | Much less reduction overall |

Lars's own conclusion: a filter that lets bass fall less than mid and treble is a better model than pure amplitude, and "no simple filter will be able to exactly reproduce the diversity" [12].

### 2.2 Dynamic range in dB

- Braasch et al. measured swell boxes and wind swells on several organs. The maximum dynamic range of the swell box, near 2 kHz, is **10–20 dB** [8]. The 2004 abstract gives the door swell as "approximately 10 dB" in the same range [9].
- The crescendo wheel reached **up to 50 dB** at around 2 kHz [8][9].
- The DAGA 2004 paper measured the spectral difference between lowest and highest settings for swell box, wind swell, and crescendo wheel. The text says the wind swell and swell box are of the same order below about 2 kHz, and the crescendo wheel and harmonium have much larger ranges [10]. The figure values were not legible in the text I could read, so I did not take numbers from it.
- Meyer & Wayne (Baldwin, 1961) measured shutter attenuation with pipe tones and found that for fully closed versus fully open, "the average response shows a uniform negative slope" [11]. The abstract gives no dB figures, so I cannot tell how their slope compares with the later data.

**Takeaway:** A real Schwellwerk-scale box has a range of roughly 10–20 dB in the mid-band, and the range is frequency-dependent. A single dB number is misleading.

### 2.3 Reverberation and the diffuse field inside

- Inspired Acoustics (PAB organ) computed the Schroeder frequency of the two swell boxes at **264 Hz** (Positive) and **253 Hz** (Récit) for a rectangular box. About **74.5%** of Positive and **70.9%** of Récit pipes are above that transition, so most of their fundamentals sit in the diffuse regime [20].
- They conclude that the enclosed field is nearly diffuse, and that "the complex behavior of the swellbox enclosure can be modeled with the simplest approach of using one single FIR filter per swellbox" [20]. This is a claim from one measured organ, not a general result.
- Lars's home-organ box shows less reduction below 400 Hz, and Pykett's model implies bass that survives closure. Both are consistent with a diffuse-field interior whose low modes leak out [4][12].
- Ruffatti's point about internal SPL rising on close is a reverberation effect: the closed box is more reflective, so the inside gets louder, and more of that leaks through [21].

### 2.4 Directivity

- SAAT 2022 (Villegas Curulla and colleagues) measured the horizontal directivity of a real positive buffet at Sainte-Élisabeth-de-Hongrie and a PVC-tube proxy. At 125, 250, and 500 Hz the directivity was driven mainly by the cavity, and pipes had little effect. At 1 kHz the inner pipes diffused the sound. At 4 kHz and 8 kHz the positive's frontal projection was **about 10 dB higher** than its lateral projection [25]. The authors say this is horizontal-plane data only, and they do not give the time window for the 10 dB figure [25].
- The Paris thesis found that a single slit in the facade gives a high-pass response, rising about +20 dB/decade up to ~2.7 kHz (where ka ≈ 1, a the slit width) and flat above 3–4 kHz [24].
- The TEL thesis also found that the **dynamic** crescendo and decrescendo affect the radiated sound outside the box more than inside, and that SPL-based metrics are poor predictors of perceived effect [23].

### 2.5 Measurement from other sources

- Pykett's measurement method: play a loud C chord using the full compass (including sub- and super-octave couplers) at each shutter position, with the microphone fixed, then spectrum-analyse each recording against the fully open reference [4].
- DAGA 2004 used a cross-correlation transfer-function method, with a loudspeaker in the box and a dummy head outside, measured at several door settings [10].

---

## 3. Shutter mechanics and timing

### 3.1 Mechanisms and their speed

| Mechanism | How it moves | Speed / resolution | Source |
|---|---|---|---|
| Mechanical trace from the pedal | Direct linkage; speed limited by the player's foot and the shutter inertia | Continuous | [5][6] |
| Hope-Jones multi-contact pedal + individual shutter actions | One on/off pneumatic per shutter | Each shutter fully open or closed; no continuous motion | [5] |
| Whiffle-tree (Skinner, Willis) | Ganged N pneumatic motors, each moving 1/N of the travel; Skinner's 16-stage engine | Stepped; *The Diapason* (as cited by Craftsman) reported it moving shades about twice as fast as the older mechanical action | [5][27] |
| Willis ISG | Speed set by pedal displacement from a neutral position | 5 closing speeds, 6 opening speeds (discrete) | [7] |
| Peterson RC-150 (electric) | Gear motor with position-sensing pot, microprocessor control | 8 or 16 stages; slow/medium/fast selected on the LCD | [29][32] |
| Organ Supply Industries 3450 (electric) | Motor operator | Up to 16 stages over 175° | [29] |
| Heuss/Laukhuff S.1 (electric) | Motor with rotary-encoder stroke set; acceleration/brake and force pots | Max travel 200 mm, force 15 kg; linear or logarithmic mapping of shoe position | [30] |

Pykett points out that an electro-pneumatic action sets a *minimum response time* regardless of how fast the pedal is moved [6]. He also notes that a modern electric pedal with 16 contacts still reproduces the Hope-Jones scheme, and that "the desirable goal of smooth, continuously variable shutter motion … remains more elusive" than a mechanical linkage [5].

### 3.2 Specific speed data

- **Willis ISG:** the Mander forum thread describes the slowest speed as a "glacial one-minute full travel" [31]. Pykett's own article says the patent overstates the speed range and gives only 5 or 6 discrete speeds [5][7].
- **Whiffle-tree:** Pykett says the trace moves in N discrete jumps of size Dmax/N as the pedal goes from one end to the other, and that the force on the trace is constant [5]. Mander forum users say whiffle-trees are expensive, noisy, need high wind pressure, and can slam at full speed [31].
- **Pedal angle:** the Peterson specification gives a pedal angle range of about 41° to 63° from vertical. The organmonkey planning page says this 22° must be made linear to be usable [33]. This is a sourced range for one manufacturer.
- **Hope-Jones servo:** a bang-bang design with hysteresis. Small pedal moves do nothing until a threshold is exceeded, and the shutters can hunt around the target [5].

### 3.3 Nonlinear loudness curve

- Tickel explains the perceptual reason for a nonlinear shutter curve: loudness is logarithmic. A small opening is enough to change a soft sound noticeably, and as the sound gets louder the shutters must open much more to keep the same rate of growth. Builders therefore shape the shutter-to-pedal curve [26].
- Pykett's key measurement: the **sensitivity is greatest near fully closed**. The curves show a large jump in SPL when the shutters go from k = 0 to k = 0.1, the jump is largest at the highest frequencies, and successive jumps shrink as the box opens [4]. He reports that many organists like this, and that it is "not necessarily a disadvantage" [4].
- GrandOrgue's linear-in-MIDI gain (see section 4.1) produces the same direction of sensitivity in dB, purely by accident.

### 3.4 Electronic models

- Pykett's electronic model: a pedal-driven linear pot, or a 16-contact pedal with a resistor chain feeding 0.65–11 V, drives an OTA amplifier. An RC network at the input sets the corner, and a 125 ms time constant (4.7 µF) imitates shutter inertia [6]. He chose the 11 kΩ / 100 nF corner, which gives about 145 Hz [6]. Those component values check out: 1/(2π·11 kΩ·100 nF) ≈ 145 Hz.
- Pykett's digital recipe: a first-order FIR-style RC filter on the signal path, plus a first-order smoothing filter on the pedal input. If the sound engine only accepts MIDI CC7 you lose the tone-control part; he suggests SoundFont tricks that remap CC7 to filter cutoff instead of attenuation [6].

---

## 4. How VPOs model it today

### 4.1 GrandOrgue

Read directly from the source in `~/dev/external/grandorgue`:

- **Model:** `GOEnclosure::GetAttenuation()` returns a linear gain. For MIDI value `m` (0–127) and ODF/CMB `AmpMinimumLevel` `A` (0–100), the gain is `g(m) = (m·(100 − A) + 127·A) / 12700`. At `m = 0` the gain is `A/100`, and at `m = 127` it is 1.0 [1].
- **Composition:** `GOWindchest::UpdateVolume()` multiplies the gains of every enclosure attached to the windchest [2].
- **Audio path:** `GOSoundWindchestTask::Run()` multiplies the engine gain by the windchest volume, once per processing task (per block) [3]. I did not trace whether a per-sample ramp exists further down the chain.
- **What is missing:** no filter, no frequency dependence, no shutter time constant, no change to reverberation or directivity.

**Dynamic range implied by `A`:** range in dB at all frequencies equals −20·log10(A/100). For example:

| `AmpMinimumLevel` | Floor (dB) | Pedal-mid gain at m = 64 (dB) |
|---|---|---|
| 0 | −∞ (in practice, 1/127 at m = 1 → −42 dB) | −5.9 |
| 10 | −20 | −5.1 |
| 25 | −12 | −4.0 |

(Mid-gain computed from the formula above.) So GrandOrgue's knob lets you set the dB range, but it applies the same reduction to every frequency, which is exactly the "mere volume control" Pykett objects to [4].

- Lars says the GrandOrgue swell model was amplitude-only through at least svn trunk revision 2337, with the floor set by `AmpMinLevel`. His shelf-filter and low-pass patches are circulated as test patches on the GrandOrgue developers' list, and his comparison page presents them as experimental [12][13].

### 4.2 Hauptwerk

Hauptwerk models each rank's swell box per pipe, in real time, by modulating amplitude and applying a simple filter [14][15]:

- **Parameters** (per rank, per note 36 and note 96, linearly interpolated between): `Encl_FiltParamWhenClsd` / `WhenOpen` for `MaxFreqHz`, `MinFreqHz`, and `OverallAttnDb`, plus `ExtraAttnAtMinDb`. The filter is shelf-shaped: `MaxFreqHz < MinFreqHz` gives a low-pass; the reverse gives a high-pass [14]. Martin Dyde (Hauptwerk designer) says the enclosure filters "are essentially shelf filters" [16].
- **Suggested starting point** for a generic low-pass: max freq closed 200 Hz, open 100 Hz; min freq closed 1 kHz, open 8 kHz [14].
- **Calibration:** for St Anne's, Moseley, Hauptwerk's team recorded several pipes per octave, open and closed, subtracted the spectra, fitted the filter, then tuned by ear for each rank [14].
- **"When open" parameters:** they are not optional. They keep the filter from jumping as the box reaches fully open, and the filter is still applied (very lightly) at fully open [16][17].
- **Shutter inertia:** Hauptwerk optionally models a standard shutter inertia and wind-supply model [14]. It also models the slight pressure rise inside a closed box [15].
- **Quality setting:** the swell-box model runs at a chosen time resolution (Lower / Medium / Higher), and the default is Medium [18].
- **Per-rank depth controls:** `swell boxes mod: amplitude (pct)` and `harmonics (pct)`, defaulting to 100% [18].
- **Lavender Audio's St Mary-le-Bow sets** use Hauptwerk's enclosure model "based on samples taken across the compass of each stop" [19].

### 4.3 Other

- **Pykett's electronic model** (section 3.4) is the most physically motivated published model I found: a first-order RC treble cut, a pedal-dependent corner and gain, and a time constant [6].
- **Lars's test patches** (GO) include a shelf version and a low-pass version, both marked experimental [12][13].
- **Ruffatti** builds physical boxes with better seals and an internal device to damp the closed-box pressure rise. No measurement data beyond marketing text [21].

---

## 5. Implications for Schwellwerk

These are my recommendations. Where a number is a default I chose, I say so.

1. **Frequency-dependent closed response, not a single gain.** Model each box as a time-varying, pedal-dependent *treble-cut* filter with a closed-state floor. Pykett's first-order RC shape (corner ~150 Hz when closed) is the simplest defensible starting point [4][6]. Hauptwerk's two-corner shelf-style filter with a separate attenuation at the minimum frequency is an equivalent parameterisation [14]. **Recommend:** a two-parameter shelf/low-pass per rank (corner frequency and maximum attenuation), each interpolated by pedal position. The corner should move from ~150–200 Hz closed to ~2–8 kHz open, following Hauptwerk's suggested range [14].

2. **Keep the bass.** Fundamentals below ~100 Hz should barely change when the box closes, while harmonics of the same pipe should fall away. That is the effect Pykett describes [4]. A per-pipe filter that is flat below the corner gives this automatically. Note that Hauptwerk's model works per pipe and so can do this; GrandOrgue's can't [1][14].

3. **Closed-state floor from data.** Real closed-box mid-band reduction is about 10–20 dB [8], and Lars's measured boxes sit inside that range except for the funeral chapel, which is weaker [12]. Pykett's generic data imply up to ~35 dB at the very top when fully closed [4]. **Recommend:** a default closed floor of about **15 dB mid-band, with a treble-heavier tilt that gets to roughly 25–30 dB at 8 kHz** as a starting point. Make the floor user-adjustable per box, because Lars shows that real boxes differ a lot [12]. The floor should be *audible*, not silence [26].

4. **Sensitivity near closed.** Make the pedal-to-dB curve steepest at closed [4][26]. In dB terms, the mapping `pedal → shutter angle → open area → gain` naturally does this if the open area is roughly linear in angle and the angle is roughly linear in pedal. Check the result against Pykett's k-curves [4]. Offer a user exponent or curve control, since Heuss's engine offers linear or logarithmic mapping [30].

5. **Time response that reflects the mechanism.** The sound should not follow the pedal instantly. Two options, which can be chosen per box:
   - **Continuous motor model:** a second-order response or slew limit with an adjustable full-travel time, plus Pykett's electro-pneumatic minimum response time [6].
   - **Staged model (optional authenticity mode):** N discrete stages (8 or 16), as in whiffle-tree and Peterson boxes [29][5], with the stage transitions smoothed.
   - **Full-travel time:** I could not find a sourced figure for a typical real box. Willis's ISG slowest speed is ~1 minute [31]; Pykett's electronic model uses 125 ms [6]. Start the default at about **1–2 s full travel** and tune by ear. This is my estimate, not a sourced number.

6. **Reproduce the open-state correctly.** Hauptwerk's experience is that the filter must not jump when the box reaches fully open, so its "when open" parameters are needed even though the attenuation there is zero [16]. Make the filter converge smoothly to flat at k = 1. The same applies to the gain floor.

7. **Sampling plan for sample-based stops.** Real boxes change fastest near closed [4]. Sample each stop at roughly k = 0, 0.05, 0.1, 0.2, 0.4, 0.7, and 1.0, with the densest spacing near closed, then interpolate. Lars and Hauptwerk both sampled at several pipes per octave for calibration [12][14]. Sampling the whole stop at multiple shutter positions is an expensive but realistic option.

8. **Reverberation and interior.** Consider one FIR or short IR per box, indexed by shutter position and cross-faded, as Inspired Acoustics suggests [20]. This covers the diffuse interior and the Helmholtz-like box resonance that Pykett describes [4]. It also gives a place to model the closed-box pressure rise Ruffatti reports [21], which I would treat as optional.

9. **Directivity: low priority.** The published data show frontal projection differences of about 10 dB at high frequencies [25], and shutter orientation changes radiation [22][26]. For a standard stereo or multichannel output this can be an optional per-box, per-speaker gain tilt, with the high-frequency directivity introduced through the closed-state filter as a first step. Use the Fraunhofer finding that symmetric shutter layouts radiate more evenly [22] as a design note for any future box-geometry model.

10. **Control input.** A single 127-step CC7 for the swell is too coarse, and rotary pots wear out [5][6]. Use a 14-bit MSB/LSB pair (CC11) or an encoder, and smooth the input with a small time constant (Pykett's 125 ms works well) [6]. Expose the pedal's end stops and the linear-vs-log mapping in the UI.

11. **Keep the GrandOrgue behaviour as a mode.** Users who expect a plain volume swell will want the linear-gain behaviour, which GrandOrgue already provides [1]. It is a cheap option to offer alongside the richer model.

12. **Do not model the wood colouration as a single resonance.** Pykett's point is that the box panels resonate unpredictably and that this is part of the sound [4]. A per-box, panel-dependent resonator is possible later, but a first version should leave it out and rely on the measured response.

---

## 6. Open questions

1. **Full-travel times** of real shutter operators, for a typical 16-stage electric or pneumatic box. Nothing I read gave a measured time for a standard box, only the ISG extreme [31] and Heuss force/travel specifications [30]. This is the biggest gap for the time-response design.
2. **Per-rank closed-response data** from a documented, open recording set, not from ear-tuned patches. Lars's data is the closest public source [12]; it is not calibrated to a reference.
3. **Frequency at which closed-box attenuation starts** (the corner). Pykett's ~160 Hz is an average [4]; Lars's bass-attenuation patterns differ between boxes [12]. We need several boxes measured with one method.
4. **Shutter-angle-to-open-area function.** I could not find a published curve for a louvered shutter's effective open area versus angle. This sets how sensitivity is distributed across the pedal, and it is the main unknown in item 4 of section 5.
5. **Does the closed-state floor depend on pipe scale?** Braasch's 10–20 dB is measured near 2 kHz [8]. The sources do not say whether the floor varies with pipe size or with the number of pipes inside.
6. **Interaction between stops in one box.** Real boxes are shared by many stops. The sources discuss the sound of the whole division [4][23] but give no data on how stop-to-stop interaction changes the box response.
7. **Whether a per-sample ramp exists in GrandOrgue's audio path** after `GOSoundWindchestTask::Run()` [3]. I did not trace this. It matters for the baseline's zipper behaviour.
8. **Subjective evaluation.** The TEL thesis concludes that SPL-based metrics are poor predictors of perceived swell effect [23]. We need a listening protocol, and possibly a loudness model other than SPL, to tune the defaults.
9. **Braasch's door-swell number.** The 2004 abstract says about 10 dB [9]; the 2008 paper says 10–20 dB for the swell box [8]. I could not check the full text to see whether these are the same measurement.

---

## Sources

1. GrandOrgue source, `GOEnclosure.h` and `GOEnclosure.cpp` (`GetAttenuation()`, lines 86–90). Local file: `/home/dominic/dev/external/grandorgue/src/grandorgue/model/GOEnclosure.cpp`
2. GrandOrgue source, `GOWindchest.cpp` (`UpdateVolume()`, lines 83–88). Local file: `/home/dominic/dev/external/grandorgue/src/grandorgue/model/GOWindchest.cpp`
3. GrandOrgue source, `GOSoundWindchestTask.cpp` (`Run()`, lines 37–53). Local file: `/home/dominic/dev/external/grandorgue/src/grandorgue/sound/tasks/GOSoundWindchestTask.cpp`
4. Colin Pykett, "Swell boxes and swell pedals – Part 1: Their effect on organ pipe sounds" (2023). http://www.colinpykett.org.uk/swell-boxes-and-swell-pedals-part1.htm
5. Colin Pykett, "Swell boxes and swell pedals – Part 2: Mechanisms" (2023). https://www.colinpykett.org.uk/swell-boxes-and-swell-pedals-part2.htm
6. Colin Pykett, "Swell Control in Electronic Organs" (rev. 2009). https://www.colinpykett.org.uk/swellpedal.htm
7. Colin Pykett, "Willis's 'Infinite Speed and Gradation' Swell Control System" (2011). https://colinpykett.org.uk/speedandgradation.htm
8. Jonas Braasch et al., "Acoustical measurements of expression devices in pipe organs," JASA (2008). https://doi.org/10.1121/1.2828062 ; PubMed: https://pubmed.ncbi.nlm.nih.gov/18345856
9. Jonas Braasch & Thomas D. Rossing, "A comparison of different expression devices in pipe organs," JASA 116(4), Suppl. (2004), meeting abstract. https://pubs.aip.org/asa/jasa/article/116/4_Supplement/2514/536712/A-comparison-of-different-expression-devices-in
10. "Expression Devices in Pipe Organs," DAGA 2004, Strasbourg. http://pub.dega-akustik.de/DAGA_1999-2008/data/articles/001750.pdf
11. Albert Meyer & William C. Wayne, "Attenuation of Pipe-Organ Tone by Swell Shutters," JASA 33(11) Suppl. (1961). https://pubs.aip.org/asa/jasa/article/33/11_Supplement/1652/740797/Attenuation-of-Pipe-Organ-Tone-by-Swell-Shutters
12. Lars, "Swellbox modeling," Lars virtual pipe organ site. https://familjenpalo.se/vpo/swellbox-modeling
13. Lars, "Swell box model comparison," Lars virtual pipe organ site. https://familjenpalo.se/vpo/swell-box-model-comparison/
14. Milan Digital Audio, "Hauptwerk Custom Organ Design Module User Guide," v8 (2023). https://www.hauptwerk.com/wp-content/uploads/dlm_uploads/2023/08/HauptwerkCustomOrganDesignModuleUserGuide.pdf
15. Milan Digital Audio, "Hauptwerk Version 6.0 Features Data Sheet" (2020). https://www.hauptwerk.com/wp-content/uploads/dlm_uploads/2020/11/MIL-091-HW6-Features-Data-Book.pdf
16. Hauptwerk forum, "Enclosure Parameters" (2017, thread 15901, posts by Martin Dyde). https://forum.hauptwerk.com/viewtopic.php?t=15901
17. Hauptwerk forum, "enclosure parameters" (2023, thread 20783). https://forum.hauptwerk.com/viewtopic.php?t=20783
18. Milan Digital Audio, "Hauptwerk Installation and User Guide" (audio engine tab, swell box model quality). https://www.hauptwerk.com/wp-content/uploads/dlm_uploads/2023/08/HauptwerkInstallationAndUserGuide.pdf
19. Lavender Audio, "St. Mary-le-Bow Sample Sets" (2024). https://www.lavenderaudio.co.uk/organs/smb/smb-samplesets.html
20. Inspired Acoustics, "Acoustics of the PAB organ." https://inspiredacoustics.com/en/inspirations/blog/acoustics-pab-organ/view
21. Ruffatti, "The Hyperdynamic Expression Box." https://ruffatti.com/en/research/the-hyperdynamic-expression-box/
22. Judit Angster, Péter Rucz & András Miklós, "25 Years Applied Pipe Organ Research at Fraunhofer IBP in Stuttgart," ISMA 2019. https://pub.dega-akustik.de/ISMA2019/data/articles/000016.pdf
23. "Acoustic radiation of great organs: investigation of the effect of the buffet and the swell box," doctoral thesis (HAL TEL). https://theses.hal.science/tel-04346567
24. "La boîte expressive de l'orgue : étude acoustique de la densité de tuyaux et d'une façade à ouverture variable," HAL (2022). https://hal.science/hal-03838112v1/document
25. Villegas Curulla et al., "Directivity of a small pipe organ buffet," SAAT (2023). https://doi.org/10.58874/saat.2022.205
26. James Tickel, "Swell Box Design and Construction," Journal of American Organbuilding, AIO, Feb. 2019. https://www.leekpipeorgans.com/wp-content/uploads/2019/05/Swell-Box-Design-and-Construction.pdf
27. Ernest M. Skinner, "The Swell-Box," in *The Modern Organ* (1917), via Craftsman Pipe Organs. https://www.craftsmanpipeorgans.com/library/skinner-modern-organ-1917/03-the-swell-box/
28. Craftsman Pipe Organs, "How an Organ Case Shapes Its Sound." https://www.craftsmanpipeorgans.com/organ-cases-and-facades/how-the-case-shapes-the-sound
29. Craftsman Pipe Organs, "How Pipe-Organ Swell Shades and Expression Systems Work." https://www.craftsmanpipeorgans.com/how-a-pipe-organ-works/expression/
30. Otto Heuss Organ Parts, "Swell engine VII (former Laukhuff)." https://www.ottoheuss.de/en/Swell-engine-VII/3010500
31. Mander Organ Builders Forum, "Swell Shutters – Nuts and bolts" (2006). https://mander-organs-forum.invisionzone.com/topic/799-swell-shutters/
32. The Organ Forum, "Peterson vs. OSI swell shade control units" (2016). https://organforum.com/forums/forum/pipe-organs/classic-church-pipe-organs/40225-peterson-vs-osi-swell-shade-control-units
33. Organmonkey, "Expression" (organ planning notes, citing Peterson). https://organmonkey.com/projects/organ/planning/expression

Further reading seen but not cited in the text above:

- Mander Organ Builders Forum, "Swell pedals – Nuts and bolts" (2015). https://mander-organs-forum.invisionzone.com/topic/3949-swell-pedals/
- "Fundamental Acoustics of Electronic Organ Tone Radiation," JASA (1955), abstract only. https://doi.org/10.1121/1.1917913
- "Organ acoustics and the concert hall," JASA 104(3), Suppl. (1998), abstract only. https://pubs.aip.org/asa/jasa/article/104/3_Supplement/1825/551410/Organ-acoustics-and-the-concert-hall
