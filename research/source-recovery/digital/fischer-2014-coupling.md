# Fischer (2014) PhD Dissertation Audit — Pipe-to-Pipe Coupling & Synchronization

## Bibliographic & Archival Verification

- **Work:** Jost Leonhardt Fischer, *Nichtlineare Kopplungsmechanismen akustischer Oszillatoren am Beispiel der Synchronisation von Orgelpfeifen* (Dr. rer. nat. Dissertation, Mathematisch-Naturwissenschaftliche Fakultät, Universität Potsdam, submitted 23 April 2014; online publication 2014, CC BY 4.0).
- **Supervisors / Examiners:** Priv. Doz. Dr. Markus Abel (Potsdam), Prof. Dr. Michael Rosenblum (Potsdam), Prof. Dr. Rolf Bader (Hamburg).
- **Persistent identifier:** URN `urn:nbn:de:kobv:517-opus-71975`, URL `http://opus.kobv.de/ubp/volltexte/2014/7197/`.
- **Local verified archive:** `~/Downloads/Schwellwerk/sources/Fischer-2014-PhD-Synchronisation-Orgelpfeifen.pdf` (`34,661,655` bytes, 261 PDF pages; SHA-256 `b3f9979b62f6002a5f54cd703a64fb9711a9a6630758d4fe6388245d84614411`).
- **Page-number mapping:** Main text printed page `p` corresponds to PDF page `p + 26` (front matter pp. i–xvi = PDF pp. 11–26; main text pp. 1–156 = PDF pp. 27–182; Appendix A OpenFOAM listings pp. 157–235 = PDF pp. 183–261). All page citations below use printed page numbers (`p. X`, with PDF page noted where helpful).

> **Why this recovery matters:** Previously, [coupling-evidence.md](../../deep-dives/coupling-evidence.md) (lines 191, 268–269) noted that Fischer's 2014 thesis was blocked by Potsdam's Anubis anti-bot gate, so only the 2006 JASA paper and 2013 arXiv preprint (miniature stopped pipes, unison only) were audited. Recovering the full 261-page dissertation reveals **Chapter 6 (pp. 95–129)** — previously unaudited anechoic-chamber experiments using **full-scale open metal pipes from a 4′ Schuke register**, including **2:1 octave pairs (`c0/c1`, `c1/c2`, `c2/c3`) on completely separate wind channels** — as well as **Chapter 5** (2D CFD of wall/swell-box self-feedback) and **Chapter 7** (2D compressible Navier–Stokes CFD of two coupled stopped pipes).

---

## 1. Pipe Inventory: Miniature Lab Pipes vs. Full-Scale Organ Pipes

Fischer's thesis contains **two distinct classes of organ pipes**, all manufactured by **Alexander Schuke Orgelbau Potsdam GmbH**. They must not be conflated:

| Chapter / Section | Pipe class & dimensions | Wind supply & acoustic setting | Evidence type |
|---|---|---|---|
| **§2.1** (pp. 9–12, citing Abel, Ahnert & Bergweiler 2009) | Single stopped wooden labial pipe, tuned to `ν₀ = 686 Hz`, driven by adjacent loudspeaker (`16 mm` mic midpoint) | Lab wind supply; Potsdam acoustics lab | Prior experiment (summarized) |
| **§2.2** (pp. 12–18; Bergweiler 2005 recordings reanalyzed in Fischer 2012/2014) | **Two identical small stopped wooden labial pipes** (`f₁ = 720 Hz`, `λ₀ = 476 mm`; P2 stopper motorized in `0.5 Hz` steps across `700–740 Hz`). Same Schuke stopped-pipe design as Ch. 5/7: square inner bore `d_res = 9.6 mm`, resonator length `l_res = 100–106 mm`, cut-up `h_A = 5.5 mm` (Fig. 5.14a p. 77, §7.1 p. 131) | Separate pressure hoses to a common external wind generator & bellows outside anechoic box; `75 mmWs` (`≈ 735 Pa`); mic at `1 m` symmetric midpoint + mouth mics (`fs = 40 kHz`, `8 s` per step, `Δf_FFT ≈ 0.125 Hz`) | **Directly measured** (miniature stopped pair) |
| **Ch. 5** (pp. 63–93) | Single stopped wooden square pipe (`f ≈ 700 Hz`, Fig. 5.14a p. 77) mapped into 2D OpenFOAM mesh (`~300k–1.25M` cells, LES) facing walls / 3-sided swell box | Fixed inlet jet velocity `U_y = 18 m/s` (no pneumatic supply modeled) | **2D CFD simulation** (miniature stopped pipe) |
| **§6.1** (pp. 95–115) | **Two identical full-scale open cylindrical metal pipes from a 4′ register** (`c³` organ-builder notation = sounding `c''''`, tuned to `f = 2104.5 Hz`, `λ = 163.9 mm`; visible in photo Fig. 6.1a, p. 96 / PDF p. 122). Minimum mouth-center separation `d_min = (30 mm, 0 mm)` | **Completely separate individual wind channels (*Kanzellen*)**, equal-length hoses, and **separate fine pressure regulators** set to `75 mmWs` (`≈ 735 Pa`) per pipe; Potsdam anechoic chamber; 4-mic B&K 4191 array at `z = 2.36 m` (`fs = 100 kHz`, `5 s` record + `5 s` wait per point, `80 × 80 = 6400` grid points, `2.5 mm` step) | **Directly measured** (full-scale 4′ open metal unison pair, `Δf = 0`) |
| **§6.2** (pp. 116–129) | **Full-scale open metal pipes in 2:1 octave pairs ("Mixturen")** from the 4′ register (Table 6.2–6.3, pp. 116–117):<br>• `c⁰/c¹`: `261.5 / 523.0 Hz` (`d_min,x = 115.0 mm`, `10.0 mm` step)<br>• `c¹/c²`: `526.1 / 1052.0 Hz` (`d_min,x = 85.0 mm`, `5.0 mm` step; accidental `50 mm` z-offset documented p. 116)<br>• `c²/c³`: `1050.0 / 2100.4 Hz` (`d_min,x = 85.0 mm`, `2.5 mm` step) | Same separate *Kanzellen*, separate fine pressure regulators (`75 mmWs`), anechoic chamber, 4-mic B&K array, `80 × 80 = 6400` grid points per pair, `15 s` recording per point (`±0.07 Hz` freq resolution), `fs = 100 kHz` | **Directly measured** (full-scale open metal octave pairs, `Δf = 0`) |
| **Ch. 7** (pp. 131–141) | Two small stopped wooden pipes (`d_res = 9.6 mm`, `h_A = 5.5 mm`, `l_res = 106 mm` vs `100 mm`; measured autonomous `732.50` vs `751.56 Hz`, theoretical `703.73` vs `740.13 Hz`), mouths facing each other at `d = 288.4 mm` (`λ/2 < d < λ`) | 2D compressible Navier–Stokes OpenFOAM mesh (`1,251,412` points, `2,492,959` faces), constant inlet `U_y = 18 m/s` per pipe, **zero pneumatic coupling**; `50 ms` simulated (took `87,000 min ≈ 60.5 days` on 30 Xeon cores, `1.5 TB` output, p. 132) | **2D CFD simulation** (miniature stopped pair) |

**Key answer on scale:** Fischer **did** measure full-scale open metal pipes from a real 4′ register (down to `c⁰ = 261.5 Hz`, i.e., middle C, `d_min,x = 115 mm`), **not** only miniature lab pipes. However, **detuning sweeps (Arnold tongues)** were measured **only** on the `720 Hz` small wooden stopped pair (§2.2); the full-scale 4′ open metal pairs in Ch. 6 were tested **only at zero detuning** (`Δf ≈ 0 ± 0.07 Hz`) across a 2D spatial grid, in pairs (`N = 2`), in an anechoic room.

---

## 2. Measured Arnold Tongue Lock Widths vs. Distance & Detuning (§2.2)

From Bergweiler's 2005 anechoic measurements of the `720 Hz` stopped wooden pair (`75 mmWs` wind, `0.5 Hz` detuning step, `8 s` windows, `λ₀ = 476 mm`), Fischer plots the synchronization plateaus (`Δν = 0`) in **Fig. 2.8** (p. 16 / PDF p. 42) and the resulting **1:1 Arnold tongue** in **Fig. 2.9** (p. 17 / PDF p. 43). Reading the discrete locked points (`0.5 Hz` grid) directly from Figs. 2.8 and 2.9 and text p. 17:

| Pipe separation `d` (mm) | `d / λ₀` (`λ₀ = 476 mm`) | Locked points in Fig. 2.9 (`0.5 Hz` step) | Measured lock plateau width `Δf_lock` (Hz) | Equivalent width at `720 Hz` (cents) | Notes (p. 16–17) |
|---|---|---|---|---|---|
| `1` | `0.0021` | 13 | **`~6.0 Hz`** (`≈ ±3.0 Hz`) | `~14.4 ¢` (`±7.2 ¢`) | Text p. 17: *"etwa 6 Hz"*; square-root transition outside plateau |
| `10` | `0.021` | 10 | **`~4.5 Hz`** | `~10.8 ¢` | Slightly asymmetric (`≈ -2.5` to `+2.0 Hz` in Fig. 2.8b) |
| `30` | `0.063` | 7 | **`~3.0 Hz`** (`≈ ±1.5 Hz`) | `~7.2 ¢` | Clear plateau (Fig. 2.8c) |
| `50` | `0.105` | 6 | **`~2.5 Hz`** | `~6.0 ¢` | Near-field/far-field model departure begins below here (Fig. 4.6) |
| `75` | `0.158` | 6 | **`~2.5 Hz`** | `~6.0 ¢` | Flat/non-monotonic shoulder (`r ≈ 1/k = 76 mm`) |
| `100` | `0.210` | 4 | **`~1.5 Hz`** | `~3.6 ¢` | Clear plateau (Fig. 2.8f) |
| `200` | `0.420` | 3 | **`~1.0 Hz`** (`≈ ±0.5 Hz`) | `~2.4 ¢` | Clear plateau (Fig. 2.8g) |
| `300` | `0.630` | 2 | **`~0.5 Hz`** | `~1.2 ¢` | Still clearly observable (Fig. 2.8h, p. 17) |
| `400` | `0.840` | 1 (`Δf ≈ 0`) | **`< 0.5 Hz` (marginal)** | `< 1.2 ¢` | Text p. 17: *"nicht mehr deutlich beobachtbar"*; near `λ₀ = 476 mm` |

- **Evidence label:** **Directly measured** for this `720 Hz` stopped wooden pair (`±0.5 Hz` step quantization).
- **Higher-order tongues (1:2, 3:2, etc.) in the detuning sweep:** Explicitly **not observed** in §2.2 (p. 17); Fischer notes that if present, they may be narrower than the `0.5 Hz` detuning step.
- **Comparison with pipe–loudspeaker (§2.1, pp. 9–11, Figs. 2.2–2.3):** Forced synchronization by a loudspeaker at `686 Hz` produces a **linear** Arnold tongue width vs. driving amplitude `ε` (curved in Fig. 2.3a only because the y-axis is logarithmic SPL in dB), well described by a sinusoidally forced Van der Pol oscillator. By contrast, the mutual two-pipe Arnold tongue vs. distance `d` is strongly **nonlinear** (curved) because coupling amplitude itself varies nonlinearly with `r`.

---

## 3. Near-Field (`< 5 cm`) vs. Far-Field Coupling Model (Ch. 4)

Fischer derives a first-principles coarse-grained oscillator model (Ch. 4, pp. 41–61) separating **internal coupling** (jet–resonator interaction via a primary vortex and resonator shear layer, yielding a Van der Pol equation for acoustic jet-particle displacement `ξ`, Eq. 4.10, p. 52) from **external coupling** (radiated spherical sound wave impinging on the neighbor's outer jet shear layer, §4.3, pp. 52–58).

### Governing Equations (Model Result)

1. **Single pipe (Eq. 4.10, p. 52):**
   $$\ddot{\xi} - \mu(1 - \beta \xi^2)\dot{\xi} + \omega_0^2 \xi = 0$$
   with `ξ` = acoustically induced orthogonal jet displacement, `ξ̇ = v` (particle velocity), `ξ̈ = p`, `μ = Z₀`, `β = ε_jet` (Eq. 4.9).
2. **Spherical wave radiation from point source (Eqs. 4.17, 4.24–4.29, pp. 53–56):**
   - Pressure: `p(r,t) = (A/r) e^{j(ωt - kr)}` (always `~ 1/r`).
   - Particle velocity (real part, Eq. 4.26 & 4.43, pp. 54, 57):
     $$\operatorname{Re}\{v_{2,\text{ext}}(r,t)\} = \left[\frac{1}{k_1 r^2}\sin(\omega_1 t - k_1 r) + \frac{1}{r}\cos(\omega_1 t - k_1 r)\right] v_1$$
   - Specific acoustic impedance `Z_s = Z₀ kr (kr + j) / (1 + (kr)²)` (Eq. 4.27), phase angle `tan φ = 1/(kr)` (Eq. 4.29):
     - **Near field (`kr ≪ 1`):** `p ~ 1/r`, `v ~ 1/(kr²)` with `90°` phase lag (`Z ≈ j Z₀ kr`, reactive "breathing").
     - **Far field (`kr ≫ 1`):** `p ~ 1/r`, `v ~ 1/r` in phase (`Z = Z₀`).
3. **Coupled Van der Pol ODEs integrated in Ch. 4 (Eqs. 4.44–4.47, pp. 57–58):**
   $$\ddot{\xi}_1 - \mu_1(1 - \beta_1 \xi_1^2)\dot{\xi}_1 + \omega_{01}^2 \xi_1 = (C_{21} + D_{21})\dot{\xi}_2$$
   $$\ddot{\xi}_2 - \mu_2(1 - \beta_2 \xi_2^2)\dot{\xi}_2 + \omega_{02}^2 \xi_2 = (C_{12} + D_{12})\dot{\xi}_1$$
   where normalized coupling weights derive from `C̃_{ij} = 1/(k_i r²)` and `D̃_{ij} = 1/r` (note slight asymmetry when `k₁ ≠ k₂`).

### Critical Audit of the `< 5 cm` Breakdown (Fig. 4.6, p. 59–61)

- **Far/intermediate field (`d > 50 mm`):** Numerical integration (`odeint`, `0.5 Hz` steps across `±10 Hz`) matches the experimental Arnold tongue very closely and tracks the `C ~ 1/r` curve (Fig. 4.6, p. 59).
- **Near field (`d < 50 mm`):** **Severe model failure.** Because Eqs. 4.46–4.47 retain `1/(k r²)` without explicit propagation delay or finite-source cutoff, the modeled Arnold tongue explodes asymmetrically toward negative detuning (`Δf < -10 Hz` at `d = 1–10 mm`), wildly overpredicting the measured `4.5–6.0 Hz` width.
- **Note on crossover scale:** Text p. 59 states the near/far equality lies at `λ_{P1} = 0.47 m`, whereas setting `1/(k r²) = 1/r` actually yields `kr = 1 ⇒ r = λ/(2π) ≈ 75.8 mm` at `720 Hz` — right where the experimental tongue bends sharply (`50–75 mm`).
- **Omitted physics explicitly flagged by Fischer (pp. 59–61):**
  1. **No explicit propagation delay:** Eqs. 4.46–4.47 dropped the `sin/cos(ωt − kr)` phase factors and evaluated `ξ̇_j(t)` instantaneously instead of at retarded time `t − r/c₀` (Fischer notes on p. 148 that delay-coupled extensions were assigned to J. Sawicki's Diplomarbeit at TU Berlin).
  2. **Point-source / monopole breakdown:** Below `~5 cm`, pipe mouths are extended turbulent aeroacoustic sources (Fischer suggests Lighthill quadrupole tensor `T_ij`, p. 61).
  3. **Direct aerodynamic jet-to-jet wind-field coupling** and finite jet inertia at strong forcing.
  4. **Higher harmonics** and inadequacy of the quadratic jet relaxation `β ξ²` at large deflections (p. 60).

---

## 4. 2D Plane Synchronization, Phase-Regime Switching & Octave ("Mixtur") Experiments (Ch. 6)

Chapter 6 (pp. 95–129) is the major empirical addition beyond the 2006/2013 papers. All measurements use **real open metal pipes from a 4′ Schuke register**, mounted on **separate wind channels**, inside an anechoic chamber (`c₀ = 345.09 m/s`, `T = 21.9 ± 0.2 °C`, `RH = 43.9 ± 0.3 %`, p. 98), with Pipe P2 translated across an `80 × 80` (`6400`-point) `(x, y)` grid in the first quadrant of the radiation plane and recorded by 4 B&K 4191 microphones at `z = 2.36 m` (Table 6.1, p. 97).

### 4.1 Unison `c³/c³` (`f = 2104.5 Hz`, `λ = 163.9 mm`, §6.1, pp. 95–115) — Directly Measured

- **Setup:** Both pipes individually tuned to `2104.5 Hz` at `d = 1400 mm` using foam mouth-silencing (retaining airflow, p. 97). Minimal center-to-center mouth spacing `MP[1;1] = (30 mm, 0 mm)`; step `2.5 mm` (`x ∈ [30, 230] mm`, `y ∈ [0, 200] mm`); `5 s` capture + `5 s` settling per point (`~25 h` total).
- **Isotropic ring structure:** 2D frequency and SPL maps (Figs. 6.10–6.11, pp. 108–110) show **radially symmetric rings** centered on P1 — horizontal and vertical mouth separation act equivalently via Euclidean mouth-to-mouth distance `d = √(x² + y²)`.
- **Discontinuous frequency & level jumps at multiples of `λ/2`:**
  - Along the horizontal line (`y = 0`, Figs. 6.3–6.7, pp. 99–105):
    - First jump at `x_Sp,1 = 81 mm` (`≈ 0.494 λ`): **`+5.1 Hz`** on fundamental (`+10.2 Hz` on 2H; `5.1 / 2104.5 = 0.24% ≈ 4.2 ¢`, below Fischer's cited `0.35%` JND above `500 Hz`, p. 100). At mic M1, fundamental SPL jumps **`+20 dB`** (`50 → 70 dB`) over a single `2.5 mm` step (p. 103)!
    - Second jump at `x_Sp,2 = 160 mm` (`≈ 0.976 λ`): **`~3.2 Hz`** on fundamental (`~6.4 Hz` on 2H). At M1, fundamental SPL drops **`-8.3 dB`** (`65.4 → 57 dB`, p. 104).
    - Between jumps, frequency decreases smoothly and nonlinearly with increasing `d` (p. 99, 128).
  - Along the vertical line (`x = 30 mm`, Fig. 6.8, pp. 105–107): level jump `+13.5 dB` at `y_Sp,1 = 100 mm` (M1; `103 mm` at M4), drop at `y_Sp,2 = 147 mm` (M4). Pressure drift over the 25-hour run caused loss of lock for `y ≥ 180 mm` (p. 106).
- **Proof that jumps are oscillator state switches, not mere mic interference:** All 4 microphones at different angles/distances (`M1–M4`, Table 6.1) record the **exact same frequency jumps at the exact same pipe separations `x_Sp,1`, `x_Sp,2`** (p. 100), whereas far-field SPL minima shift with microphone position due to path-length interference (pp. 101–105, 112–113).
- **Physical interpretation (pp. 113–115, 126–128):** Delayed acoustic coupling shifts the phase lag across `π/2` at `d ≈ n·λ/2`, forcing transitions between **anti-phase locking** (`d < λ/2`, low fundamental SPL), **in-phase locking** (`λ/2 < d < λ`, high fundamental SPL plateau), and back to **anti-phase** (`λ < d < 3λ/2`). Higher harmonics remain phase-slaved to the fundamental and drop in level during the in-phase fundamental plateau (hypothesized energy transfer under constant blowing pressure, pp. 115, 128).

### 4.2 Octave Pairs / "Mixturen" `c⁰/c¹`, `c¹/c²`, `c²/c³` (§6.2, pp. 116–129) — Directly Measured

This section provides the **first direct laboratory proof of 2:1 octave acoustic coupling in real open metal organ flue pipes**:

| Pair | Tuned fundamentals (`±0.07 Hz`, Table 6.2–6.3) | Reference `λ_high` | `d_min,x` (mm) | Grid step × 80 | Measured horizontal jump locations (p. 119, Fig. 6.16) | Behavior at jump boundaries (pp. 119–123, 128) |
|---|---|---|---|---|---|---|
| `c⁰/c¹` | `261.5 / 523.0 Hz` (`2H/1H = 523.0 Hz`) | `660 mm` | `115.0` | `10.0 mm` (`800 mm` span) | `x_Sp,1 ≈ 0.68 λ_c1`, `x_Sp,2 ≈ 1.18 λ_c1` (`Δx = 0.50 λ_c1`) | Sharp frequency & `2H/1H` level jumps; radial rings in averaged SPL map |
| `c¹/c²` | `526.1 / 1052.0 Hz` (`2H/1H = 1052.0 Hz`) | `328 mm` | `85.0` (`+50 mm` z-error) | `5.0 mm` (`400 mm` span) | `x_Sp,1 ≈ 0.49 λ_c2`, `x_Sp,2 ≈ 1.07 λ_c2` | **Local desynchronization** (sideband splitting at jump zones despite `Δf = 0`!); strong level dips in `4H/2H`, `6H/3H`, `8H/4H` |
| `c²/c³` | `1050.0 / 2100.4 Hz` (`2H/1H = 2100.0 Hz`) | `164 mm` | `85.0` | `2.5 mm` (`200 mm` span) | `x_Sp,1 ≈ 0.58 λ_c3`, `x_Sp,2 ≈ 1.19 λ_c3` | **Local desynchronization** bands + clear radial rings in both frequency and SPL maps (Figs. 6.20c–6.22c) |

- **Key physics settled for 2:1 octaves:**
  1. The coupling wavelength is **`λ_high`** (the fundamental of the upper pipe = 2nd harmonic of the lower pipe); regime transitions occur every **`~λ_high / 2`** (pp. 119, 128).
  2. Unlike the `c³/c³` unison jump, octave pairs exhibit **finite-width desynchronization zones (sideband splitting) at `n · λ_high/2` even when identically tuned (`Δf = 0`)**, attributed to repulsive coupling around the phase-reversal boundary (pp. 119, 122, 128).
  3. **Opposite near-distance phase polarity:** In the vertical sweeps (Fig. 6.19, p. 123), the `2H/1H` level pattern with increasing distance is **`(+ − +)`** (high amplitude at minimum spacing), indicating **in-phase** coupling at close range for octave pairs (opposite to anti-phase at close range for unison `c³/c³`).
- **What Ch. 6 did NOT test:**
  - **No `N > 2` pipes:** Despite using the organ-building term *Mixtur*, every single experiment in the thesis has strictly **`N = 2` pipes** (confirmed by full-text search).
  - **No non-octave ratios:** No 3:2 (fifth/quinte), 3:1 (twelfth), 5:4 (tierce), or multi-rank mixtures were measured.
  - **No detuning sweep on the 4′ open metal pipes:** Neither the unison `c³/c³` nor any octave pair `c⁰/c¹`, `c¹/c²`, `c²/c³` had an Arnold-tongue lock width (`Δf_lock`) measured; all Ch. 6 pipes were pre-tuned to `Δf ≈ 0` (p. 114: *"Es gibt also keine Verstimmung im System"*).
  - **No hysteresis check:** Pipe P2 was always translated from small to large distance; reverse-sweep hysteresis across `n·λ/2` jumps is explicitly left as open work (p. 129).

---

## 5. Acoustic vs. Pneumatic (Shared-Wind) Coupling Separation

- **Purely acoustic coupling proven sufficient:**
  - In **Ch. 6** (pp. 95–96), each 4′ metal pipe sits on its **own separate *Kanzelle*** with equal-length hose and **separate fine pressure regulator** (`75 mmWs`), eliminating shared tone-channel pneumatic coupling. Unison locking, `λ/2` frequency/level jumps, and 2:1 octave coupling all occur via **airborne sound alone**.
  - In **Ch. 7** (pp. 131–141), 2D compressible Navier–Stokes CFD of two opposing detuned stopped pipes (`d = 288.4 mm`, `l_res = 106` vs `100 mm`) with **fixed independent inlet velocities (`18 m/s`) and zero windchest** still exhibits synchronization after `t ≈ 20 ms` to a phase offset `Δφ ≈ 26°` (Figs. 7.7–7.8, pp. 138–140), with transient period-doubling / 3rd-harmonic self-adjustment on P1 during `t = 30–35 ms`. *(Caveat: total run was only `50 ms`, `Δf_FFT = ±10.6 Hz`, so Fischer p. 140 explicitly qualifies sustained lock stability as qualitative.)*
- **Shared-windchest pneumatic coupling NOT tested:** In §2.2 (p. 13), the two hoses met at a common external bellows/blower, but pneumatic pressure fluctuations were neither measured nor varied. Nowhere in the thesis are two pipes mounted on a real shared slider-chest tone channel (*Tonkanzelle*) or tested for wind-vs-acoustic competition.

---

## 6. Bonus Finding: Wall & Swell-Box "Auto-Synchronization" (Ch. 5, 2D CFD)

Chapter 5 (pp. 63–93) simulates a single `~700 Hz` stopped wooden pipe in 2D OpenFOAM LES facing rigid walls at `140 mm` (`wall`), `λ/4 = 125 mm` (`wall_lambda`), `convex`, `concave`, `diffuse` (sawtooth), and a **3-sided swell box** (`swell_140mm`, `swell_125mm`, open behind the pipe, Fig. 5.15 p. 78).

- **Simulated resonator-interior (`probe C`) shifts (Tables 5.2–5.3 p. 73; §5.2.3–5.2.4 pp. 86–88, `±5 Hz` FFT resolution):**
  - `free`: `f₁ = 693 Hz` (`131.5 dB` / `134.5 dB` in Fig. 5.23b), `3H = 100.5 dB`, `5H = 93.5 dB`.
  - `wall` / `swell_140mm`: `f₁` rises **`+29 to +30 Hz`** (`723 Hz`), fundamental SPL drops **`-9.9 to -10.0 dB`**, while `3H` rises **`+6.0 to +6.7 dB`** and `5H` rises **`+8.7 to +9.0 dB`**.
  - `wall_lambda` / `swell_125mm` (`≈ λ/4`, round-trip `≈ λ/2`): `f₁` rises **`+49 Hz`** (`742 Hz`), fundamental SPL drops **`-8.6 to -9.0 dB`**, while `3H` rises **`+8.9 to +9.0 dB`** and `5H` rises **`+4.7 to +5.0 dB`**.
  - `convex` / `concave`: boost fundamental by `+5 to +6 dB` (`136.5–137.5 dB`) with minimal pitch shift (`0–10 Hz`).
- **Mechanism (Model Hypothesis, §5.2.6 p. 90–91):** Reflection at round-trip `~λ/2` returns an inverted acoustic particle velocity to the pipe's own jet ("auto-synchronization" approaching oscillator death), shifting pitch and redistributing energy into upper harmonics.
- **Strict evidence caveat:** These are **2D CFD simulations** (cylindrical `1/√r` spreading — much stronger reflection than 3D `1/r` spherical spreading) with rigid no-slip walls `125–140 mm` directly in front of the mouth and **no experimental validation** in Ch. 5. Treat the magnitudes (`+49 Hz`, `-10 dB`) as **2D upper-bound qualitative mechanisms**, not calibrated 3D swell-box DSP numbers.

---

## 7. What Fischer (2014) Settles — and Leaves Open — for Schwellwerk (`coupling-evidence.md`)

Comparing directly against [research/deep-dives/coupling-evidence.md](../../deep-dives/coupling-evidence.md):

### Newly Settled (Upgrade from "Unknown / Overstated")
1. **Real open metal organ pipes DO acoustically couple without shared wind (Ch. 6):** The scale-up gap is **partially closed**. Full-scale Schuke 4′ open metal pipes (`261.5 Hz` up to `2104.5 Hz`) on completely independent wind channels exhibit unambiguous, mic-independent acoustic coupling across `30–800 mm` separations.
2. **2:1 octave acoustic coupling in real flue pipes is directly measured (§6.2):** The gap flagged in `coupling-evidence.md` (lines 121, 143 — previously relying only on a free-reed khaen) is **filled for identically tuned 2:1 octave pairs** (`c⁰/c¹`, `c¹/c²`, `c²/c³`). The governing length scale is `λ_high / 2`, and near-distance coupling is in-phase `(+ − +)` rather than anti-phase.
3. **Propagation delay (`d / λ`) causes discrete phase-regime flips — not monotonic attraction (§6.1–6.2):** Coupling does **not** simply pull pipes into anti-phase cancellation at all distances. Every `λ/2` (unison) or `λ_high/2` (octave), the coupled system flips between anti-phase and in-phase locking (with `+13` to `+20 dB` fundamental level jumps and `3–5 Hz` pitch jumps at `2.1 kHz`), and **octave pairs actively desynchronize into sidebands** at the `n·λ_high/2` boundaries even at zero detuning.
4. **Pure `1/(kr²) + 1/r` instantaneous ODEs fail badly below `5 cm` (Fig. 4.6):** Confirmed directly from Fischer's own plot — any Schwellwerk DSP using `1/r²` near-field scaling without finite-mouth cutoff and explicit propagation delay `τ = r/c₀` will massively over-lock close neighbors.

### Still Open (Must NOT Be Overclaimed in Schwellwerk DSP)
1. **Full-scale lock widths (`Δf_lock`) remain unmeasured:** Because Ch. 6 tested only `Δf = 0`, we **still have zero measured Arnold tongue widths** for full-scale open metal pipes (unison OR octave), and no empirical lock threshold for celestes (`0.5–3 Hz` beat) on full-scale ranks. The only measured Arnold tongue (`6.0 Hz` at `1 mm` down to `0.5 Hz` at `300 mm`) remains the `720 Hz` small stopped wooden pair (§2.2).
2. **No `N > 2` chorus/mixture experiments:** Collective frustration, multi-rank mixtures, and non-octave ratios (`3:2`, `3:1`, `5:4`) remain completely unmeasured.
3. **No installed-organ (reverberant case + shared slider-chest) measurements:** All measurements were anechoic with independent wind; how case reflections (Ch. 5) and shared tone-channel pressure sag interact with pairwise acoustic locking in a real chest remains untested.
4. **Attack/settling timescales remain uncalibrated:** Ch. 6 waited `5 s` before recording `5–15 s` steady-state windows (and Ch. 7 CFD only ran `50 ms` on one `732/751 Hz` pair). Musical short-note locking time constants are not empirically characterized.
5. **DSP implication for Schwellwerk:** If Schwellwerk implements a phenomenological pipe-coupling module, it **must** (a) include explicit distance delay `τ = r/c₀` (so `d/λ` phase sign flips naturally every `λ/2`, matching Ch. 6 rather than Ch. 4's instantaneous ODE), (b) cap/saturate coupling below `d ≈ 50 mm` instead of letting `1/r²` blow up, (c) keep 2:1 octave coupling weaker/separately calibrated with explicit boundary destabilization rather than blindly locking mixtures, and (d) keep coupling off/gated on celeste ranks unless explicitly calibrated, since real full-scale detuning tongues are still unmeasured.
