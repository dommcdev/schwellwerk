# Dal Moro (2023) & CFA 2022 Companion Papers — Primary Source Audit (Buffet, Pipe Forest, and Swell Box)

## Bibliographic Identification & Provenance

Three newly acquired primary PDFs from the Sorbonne Université / CNRS Institut Jean Le Rond ∂'Alembert (LAM, UMR 7109, Paris) RAOH (*Rayonnement acoustique des orgues historiques*) project were audited in full:

1. **Dal Moro (2023) PhD Thesis:** Priscila Maria Machado Dal Moro, *Acoustic radiation of great organs: investigation of the effect of the buffet and the swell box* (*Rayonnement acoustique des grandes orgues : investigation de l'effet du buffet et de la boîte expressive*), Doctoral Thesis in Acoustics, Sorbonne Université, defended 4 October 2023 (supervisors: Benoît Fabre, Christophe d'Alessandro), NNT `2023SORUS335`, HAL `tel-04346567v1`, 142 PDF pages (88 numbered body pages + appendices/annexes). Local archive: `~/Downloads/Schwellwerk/sources/Dal-Moro-2023-PhD-Buffet-and-Swell-Box.pdf`.
2. **Dal Moro et al. (2022) CFA Companion Paper:** P. M. M. Dal Moro, G. Villegas Curulla, B. Fabre, and C. d'Alessandro, *La boîte expressive de l'orgue : étude acoustique de la densité de tuyaux et d'une façade à ouverture variable*, 16ème Congrès Français d'Acoustique (CFA 2022), Marseille, 11–15 April 2022, pp. 1–7, HAL `hal-03838112v1` (8 PDF pages). Local archive: `~/Downloads/Schwellwerk/sources/Dal-Moro-et-al-2022-CFA-Boite-Expressive.pdf`. (Reports the first anechoic results later expanded in Chapter 3 of the 2023 thesis; note slight coordinate-label swap between $y$ and $z$ in CFA 2022 vs. the 2023 thesis, noted below.)
3. **Villegas Curulla et al. (2022) CFA Companion Paper:** G. Villegas Curulla, P. M. M. Dal Moro, B. Fabre, and B. F. G. Katz, *Radiation patterns of a multiple slit system and applications to organ buffet modeling*, 16ème Congrès Français d'Acoustique (CFA 2022), Marseille, 11–15 April 2022, pp. 1–7, HAL `hal-03700814v1` (8 PDF pages). Local archive: `~/Downloads/Schwellwerk/sources/Villegas-Curulla-et-al-2022-CFA-Multiple-Slit-Buffet.pdf`. (Companion study using the same experimental buffet to examine multiple-wall reflections, facade/forest scattering densities, hybrid FDTD/FVTD simulations, and near/far-field radiation patterns.)

> **Printed-page convention:** All page numbers below refer to printed page numbers in the respective documents (in Dal Moro 2023, `PDF page = printed page + 21`).

---

## Executive Audit Summary & Scope Caveats

1. **No continuous blade-angle sweep was measured.** Unlike Braasch (2008), Dal Moro (2023) did **not** measure shutter attenuation across calibrated shutter blade angles in degrees. Instead, she tested:
   - **Anechoic simplified buffet (Ch. 3 & Ch. 5):** 3 discrete facade states — *closed*, *single vertical slit* ($4\text{ cm} \times 55\text{ cm}$, $<2\%$ of frontal panel area), and *fully opened* (front panel removed).
   - **Real swell box, Suret organ at Sainte-Élisabeth-de-Hongrie, Paris (Ch. 4):** 3 discrete static states (*closed*, *halfway*, *opened*) plus 2 manual pedal sweeps (*crescendo*, *decrescendo*) — with no recorded blade-angle sensor.
2. **A single narrow slit ($<2\%$ of facade area) dramatically collapses high-frequency enclosure attenuation.** In the anechoic buffet (Ch. 3, Fig. 3.13–3.14, pp. 44–45), closing the facade gives an insertion loss (IL, relative to open facade) rising from ~6 dB at 250 Hz to **26–40 dB** across 1–16 kHz. Opening a single 4 cm slit reduces IL to **10–17 dB** across 1–16 kHz — a **10–25 dB drop** from opening less than 2% of the front wall. Above $ka = 1$ ($f \approx 2.74\text{ kHz}$ for half-width $a = 2\text{ cm}$), slit transmission plateaus; below $ka = 1$, it follows a `+20 dB/decade` high-pass slope until wall transmission takes over below ~1 kHz.
3. **Half-open shutters are nearly indistinguishable from fully open shutters in steady-state SPL.** On the real Suret swell box at $P_{10\text{m}}$ (Ch. 4, Fig. 4.20, p. 70), the halfway-open IL fluctuates around **~1 dB** (0–2.1 dB across 200 Hz–5 kHz, near/below JND). Even fully closed vs. fully open reaches a maximum IL of only **5.5 dB** at $P_{10\text{m}}$ under *cluster tutti* excitation in the reverberant church vault ($T_{20} \approx 2.7\text{–}3.7\text{ s}$), with an "M"-shaped curve governed by shutter length (99 cm) and width (13.3 cm).
4. **Inside-vs-outside SPL coupling is asymmetric and non-negligible.** Closing the real swell box **raises** internal cavity SPL by **+4.4 to +4.6 dB** on average across 125 Hz–8 kHz, peaking at **+7.0 to +7.4 dB** in the 4 kHz octave band (Table 4.6, p. 64), while dynamic crescendo/decrescendo shifts radiated sound outside far more than inside (Ch. 4, pp. 63–72). Ignoring internal pressure build-up when closing shutters causes naive transmission-loss models to overestimate net external attenuation.
5. **Pipe forests act as dispersive, damping effective media inside the buffet.** Adding 170 foam-damped PVC cylinders ($\phi_{\text{lattice}} = 39.3\%$, whole-box $\phi = 27.5\%$) shifts cavity modal frequencies **downward by 8.0%–21.1%**, attenuates modal peaks by **up to 6 dB**, and reduces modal amplitude dynamic range by **~20 dB** (Ch. 3, Table 3.2, pp. 38–40). Opening a facade aperture shifts modes in the **opposite** direction (upward).
6. **Psychoacoustic findings are diagnostic/conceptual, not listening-test data.** Dal Moro (2023, pp. 70–72, 88) explicitly concludes that broadband/band SPL and IL fail to explain the subjective contrast of swell shutters ("brighter/closer" vs. "darker/distant") and proposes Zwicker **loudness** and **sharpness** evaluated on **musical** passages rather than *cluster tutti* — but **neither formal listening tests nor numerical loudness/sharpness calculations were performed in this thesis** (deferred to Section 6.1, p. 88).

---

## Experimental Apparatus & Measurement Limits

| Study / Setup | Geometry & Construction | Acoustic Environment & Sources | Sensors, Excitation & Limits |
|---|---|---|---|
| **Simplified Organ Buffet — 2D config** (Dal Moro 2023 Ch. 3, pp. 29–35; CFA 2022 Dal Moro et al., pp. 1–3) | Rectangular box, 2 cm plywood walls (15 mm plywood + frame beams reported in Villegas Curulla et al. 2022, p. 2 — minor thickness discrepancy between papers), internal $L_x = 134\text{ cm}$, depth $L_y = 58\text{ cm}$, height $L_z = 98\text{ cm}$ (ratio $2.3:1:1.7$; note CFA 2022 Dal Moro swapped $L_y=98, L_z=58$). Volume $V = 0.76\text{ m}^3$, surface $S = 5.32\text{ m}^2$, empty CATT-Acoustic $f_S = 1010\text{ Hz}$ ($T_{60,S} = 0.19\text{ s}$, $\alpha = 0.12$; Table 5.2, p. 81). Front window $25 \times 55\text{ cm}$ offset 4.5 cm right of center; plexiglass slit $4 \times 55\text{ cm}$ ($2a = 4\text{ cm}$, $<2\%$ of facade area). Pipe forest: up to 170 staggered PVC tubes, $\varnothing = 4\text{ cm}$, full height, stuffed with foam (non-resonating). | IJLRA anechoic chamber ($22.4^\circ\text{C}$, $c_0 = 344.8\text{ m/s}$). Rectilinear vertical array of 18 in-phase AURA NSW2-326-8A drivers ($\varnothing \approx 5\text{ cm}$, $65 \times 50 \times 933\text{ mm}$, $f_{\text{res}} \approx 200\text{ Hz}$, usable $200\text{ Hz}\text{–}15\text{ kHz}$), Carver PM-175 amp. | 1/2" omni Bedrock-Audio BAMT1 mics, RME Babyface Pro, 48 kHz. Inner modal sweep: 5 s MLS × 4, 12 positions $R_1\text{–}R_{12}$ ($0.51\text{–}0.93 L_x$, $y'=6\text{ cm}$, $z'=44\text{ cm}$). Facade attenuation: 30 s log sweep, $P_{\text{in}}$ opposite rear corner, $P_{\text{out}}$ at 2.00 m front center (also checked $L_x/6, 5L_x/6$: $\le$ JND, Fig. 3.4, p. 34). Slit directivity: B&K 9640 turntable, $r = 20\text{ cm}$ ($r/a = 10$), $\Delta\theta = 5^\circ$ (10°–170°), 5 s MLS × 4. **Limits:** poor source output $<200\text{ Hz}$; non-resonating uniform-height PVC pipes overestimate 2D scattering; wall vibrations unmodeled. |
| **Simplified Organ Buffet — Multiple-Slit & Variable Walls** (Villegas Curulla et al. 2022, pp. 1–6) | Same $1340 \times 580 \times 980\text{ mm}$ box and 170 foam-filled $\varnothing 40\text{ mm} \times 950\text{ mm}$ PVC cylinders (11 rows × 16 cols staggered; 80 mm center-to-center for facade/50%, 56.5 mm staggered for 100%). Tested: anechoic (no walls), side walls only, 3 walls (back + sides), with facade-only cylinders, 50% forest, and 100% forest. Also preliminary comparison to Notre-Dame de Paris empty buffet + facade. | Same IJLRA anechoic chamber + 2D hybrid hexagonal FDTD / Voronoi FVTD with PML (CFL = 0.95, scaled Ricker wavelet source, perfectly rigid walls/cylinders). | Line scan parallel to facade, 1400 mm span at 50 mm step, at 200 mm from facade (500 mm from source) and 2000 mm from source; 30 s sine sweep, 20 Hz–20 kHz, 48 kHz. Source clipped to 8th cylinder of back non-staggered row (off-center; $L_{\text{bw}} = 176\text{ mm}$). **Limits:** 2D full-height uniform cylinders likely overestimate scattering relative to real tapered/varied pipe heights (p. 6). |
| **Simplified Organ Buffet — 3D "Swell-Box-Like" Config** (Dal Moro 2023 Ch. 5, pp. 73–80) | Same $134 \times 58 \times 98\text{ cm}$ box, pipe count reduced from 170 to 125 ($\phi = 20.2\%$, $n_0 = 156.2\text{ m}^{-2}$). Source and inner mics $P_1, P_2$ placed at identical relative coordinates to the real Suret swell box (Table 5.1, p. 75: source near center $0.53L_x, 0.42L_y, 0.49L_z$). Closed vs. opened facade only. | Same anechoic chamber. Dr. Three 3D-032 dodecahedron omni source ($\varnothing \approx 10.5\text{ cm}$, $f_{\text{res}} = 280 \pm 56\text{ Hz}$, up to 20 kHz), 6 s log sweep. | Three BAMT1 mics ($P_1, P_2$ inside; $P_{\text{out}}$ at 2.00 m), RME Fireface UFX+. **Limits:** source near box center misses odd-order axial modes (1st, 3rd, 4th resonances absent, p. 76); weak excitation $<280\text{ Hz}$. |
| **Real Swell Box — Suret Great Organ (1853), Sainte-Élisabeth-de-Hongrie, Paris** (Dal Moro 2023 Ch. 4, pp. 49–72) | Trapezoidal swell box crowning the 9.39 m × 9.50 m organ above church entrance: max width $L_x = 286\text{ cm}$, depth $L_y = 119\text{ cm}$, height $L_z = 242\text{ cm}$ ($V = 7.77\text{ m}^3$, $S = 24.78\text{ m}^2$, estimated empty $f_S = 468\text{ Hz}$, $T_{60,S} = 0.42\text{ s}$; Table 5.2, p. 81). Windchest $196 \times 106\text{ cm}$. Facade width $196\text{ cm}$ with **24 vertical shutters** in 4 sets of 6 (upper height 98 cm, lower height 99 cm, blade width **13.3 cm**), controlled continuously by foot pedal. **708 pipes** (12 stops: 7 flues including 5-rank Cornet, 5 reeds including 16' Cor anglais, 8' Trompette/Clarinette/Hautbois/Voix humaine; 36 wood bass pipes on sides). Decorative facade pipes are silent. | Reverberant Parisian church nave (~$6300\text{ m}^3$, vault height 17 m, $f_S < 1\text{ Hz}$). Audience $T_{20}$ (Katz & d'Alessandro 2004, Table 4.1, p. 50): 2.70 s (125 Hz), 3.10 s (250 Hz), 3.68 s (500 Hz, 1 kHz), 3.03 s (2 kHz), 2.14 s (4 kHz). Vault $T_{15}$ at $P_{10\text{m}}$ (Table 4.3, p. 58): 3.09 s (250 Hz), 3.10 s (500 Hz), 3.54 s (1 kHz), 2.57 s (2 kHz, 4 kHz), 2.19 s (8 kHz); $C_{80}$ at $P_{10\text{m}}$ (Table 4.5, p. 59): −3.1 to 0 dB (min −3.9 dB at 1 kHz; −5.2 dB at $P_{3\text{m}}$). | Inner mics: two 3/4" DPA 4006A ($P_1$ 50 cm left/rear of source, near bass pipes; $P_2$ 40 cm right, near treble pipes; Fig. 4.7, p. 56). Outer mics: two 4-mic horizontal arrays (BAMT1, 20 cm spacing) suspended ~12 m above floor at $P_{3\text{m}}$ (3.33 m from swell facade, 2.00 m from great facade) and $P_{10\text{m}}$ (10.35 m from swell facade; Fig. 4.6, p. 55). Sources: (1) Dr. Three 3D-032 omni (6 s log sweep, static states only — too quiet outside when closed); (2) **cluster tutti** (all 54 keys × all 12 stops simultaneously) for 3 static + 2 dynamic states. **Limits:** slight clipping at $P_{3\text{m}}$ during cluster tutti (pp. 66–67); outside traffic noise prevented $T_{20}/T_{15}$/EDT at 125 Hz; 6.4→6.1 kHz tone suspected from wind system (fn. 6, p. 66); cluster tutti takes ~2.5 s to stabilize inside open box (p. 63); no shutter-angle encoder. |

---

## Core Theoretical Models & Equations

### 1. Empty Rectangular Cavity Modal Response (Dal Moro 2023 §2.2, pp. 10–13)
- Rigid-wall eigenfrequencies (Eq. 2.7, p. 12; CFA Dal Moro Eq. 1, p. 2):
  $$f_{n_x,n_y,n_z} = \frac{c_0}{2}\sqrt{\left(\frac{n_x}{L_x}\right)^2 + \left(\frac{n_y}{L_y}\right)^2 + \left(\frac{n_z}{L_z}\right)^2}$$
- Modal Green's function expansion (Eq. 2.5–2.6, p. 11):
  $$G(\vec{r},\vec{r}_0) = \sum_n \frac{\Phi_n(\vec{r}_0)\Phi_n(\vec{r})}{k_n^2 - k^2(1 - i\beta)}, \quad \Phi_n = \cos\left(\frac{n_x\pi x}{L_x}\right)\cos\left(\frac{n_y\pi y}{L_y}\right)\cos\left(\frac{n_z\pi z}{L_z}\right)$$
- Cumulative mode count and modal density (Eq. 2.10–2.11, p. 13):
  $$N(f) = \frac{4\pi V}{3c_0^3}f^3 + \frac{\pi S}{4c_0^2}f^2 + \frac{L}{8c_0}f, \qquad n(f) = \frac{dN}{df} = \frac{4\pi V}{c_0^3}f^2 + \frac{\pi S}{2c_0^2}f + \frac{L}{8c_0}$$
- **Normalized buffet modal frequency** proposed for cross-organ comparison (Eq. 5.3, p. 83):
  $$\nu = \frac{2 L_x}{c_0} f$$
  Axial $x$-modes of an empty box occur near integer values $\nu \approx 1, 2, 3, \dots$; adding a pipe forest shifts them **just below** integers (e.g., $\nu \approx 1.8, 2.8$ in the simplified buffet, p. 84).

### 2. Multiple Scattering by Pipe Forest — Independent Scattering Approximation (ISA) (Dal Moro 2023 §2.3, pp. 15–19; Villegas Curulla et al. 2022 §3.1, p. 2)
- Effective complex wavenumber $k_{\text{eff}} = \omega / c_{\text{eff}} + i\alpha_{\text{eff}}$ for random rigid cylinders of radius $a$ and area concentration $\phi = n_0 \pi a^2$ (Eq. 2.12 & 2.15–2.16, pp. 16–17):
  $$k_{\text{eff}}^2 \approx k_{\text{ISA}}^2 = k^2 - 4 i n_0 \sum_n T_n, \qquad T_n = -\frac{J_n'(ka)}{H_n^{(1)\prime}(ka)}$$
  $$c_{\text{eff}} = \omega \left[\Re(k_{\text{eff}}^2)\right]^{-1/2}, \qquad \alpha_{\text{eff}} = \Im\left[(k_{\text{eff}}^2)^{1/2}\right]$$
- **Key scaling behavior of ISA (Figs. 2.6–2.9, pp. 17–19):**
  - Increasing pipe concentration $\phi$ ($0.05 \to 0.40$ at $a=2\text{ cm}$) **decreases $c_{\text{eff}}$** (from ~335 m/s down to ~292 m/s at low $ka$) and **increases $\alpha_{\text{eff}}$** monotonically with $ka$ (up to $ka \approx 0.9$).
  - At fixed $\phi = 0.10$, varying cylinder radius $a$ ($0.5\text{–}4\text{ cm}$) leaves $c_{\text{eff}}$ and $|k_{\text{eff}}|a$ nearly invariant ($\sigma = 0.001\text{ rad/m}$ at $ka=1$), while $\alpha_{\text{eff}} \propto n_0 = \phi/(\pi a^2)$ drops quadratically with radius (many thin pipes damp more than fewer thick pipes at equal volume fraction).
- **Explicit failure limit of ISA (Ch. 3, pp. 40–41, 48):** ISA assumes a diluted medium ($\phi \ll 10\%$) in free field. In the dense ($\phi = 27.5\text{–}39.3\%$) finite cavity, ISA captures the downward frequency shift ($c_{\text{eff}} \approx 305.1 \pm 0.2\text{ m/s}$ vs. $c_0 = 344.8\text{ m/s}$, Table 3.3, p. 40) but **underpredicts attenuation at the 1st–2nd resonances and overpredicts attenuation at higher resonances** (Fig. 3.10, p. 40).

### 3. Single-Slit Radiation Model (Mellow & Kärkkäinen 2011; Dal Moro 2023 §2.4.1, pp. 20–23)
- Resilient (uniform-pressure, zero-mass) infinite strip of width $2a$ in an infinite baffle (Eq. 2.17–2.18, p. 21):
  $$\tilde{p}(r,\theta) = \tilde{p}_0 \sqrt{\frac{a}{2\pi r}} e^{-i(kr - \pi/4)} D(\theta), \qquad D(\theta) = -i\sqrt{\pi ka}\sum_{n=0}^{N} A_n \Gamma\!\left(n+\tfrac{1}{2}\right)\frac{2^n J_n(ka\sin\theta)}{(ka\sin\theta)^n}$$
  with truncation $N = 2ka$.
- **Directivity transition:** Below $ka = 1$, radiation is nearly omnidirectional (cylindrical line source); for $ka > 1$, off-axis attenuation at $90^\circ$ exceeds 3 dB and side lobes emerge (Fig. 2.11, p. 22). Far-field cylindrical decay ($-3\text{ dB}$ per distance doubling) holds for $r/a \ge 10$ (Figs. 2.12–2.13, pp. 22–23).

### 4. Factored Buffet Transfer Function & Quarter-Wave Gap Trap (Villegas Curulla et al. 2022 §3.1–3.2, pp. 2–4)
- Near-field transmitted transfer function factored into back-wall comb, side-wall standing modes, and forest matrix (Eq. 1–7, pp. 2–4):
  $$H_{\text{buff}}(\omega) = H_{\text{bw}}(\omega)\cdot H_{\text{sw}}(\omega)\cdot H_{\text{MX}}(\omega)$$
  - Back-wall image-source comb: $|H_{\text{bw}}| \approx \frac{1}{\sqrt{r}}|1 + e^{-j2kL_{\text{bw}}}|$, with nulls at $k_n = (2n+1)\pi/(2L_{\text{bw}})$ (first null at **478 Hz** for $L_{\text{bw}} = 176\text{ mm}$, Fig. 1a, p. 3).
  - Side-wall standing waves: periodicity $c_0/(2L_{\text{sw}}) = 128\text{ Hz}$ for $L_{\text{sw}} = 1340\text{ mm}$ (Fig. 1b, p. 3).
  - Wave-speed slowdown from scattering arrival delay $\tau$: $c = c_0(1 - \epsilon) = c_0(1 - \tau/T)$ (Eq. 7, p. 4).
  - **Quarter-wavelength gap resonances** between adjacent cylinders and a reflective plane (citing Berry et al. 2019): stronger than simple Bragg scattering, estimated around $f_{\text{gap}} \sim 1.2\text{ kHz}$ with end correction $0.35d$ for $d = 80\text{ mm}$ center-to-center spacing (p. 5).

---

## Verified Quantitative Findings (Measured vs. Modeled)

### A. Cavity Modes, Wall Compliance, Pipe-Forest Density, and Slit Perturbation

1. **Empty Closed Box — Non-Rigid Wall Frequency Shift (Dal Moro 2023 §3.3.1, Table 3.1, pp. 36–38; CFA Dal Moro Table 1, p. 4):**
   - Measured modal frequencies in the 2 cm plywood box were systematically **higher** than ideal rigid-wall predictions by **+1.6% to +7.0%** (mean +9 Hz, $\sigma = 3.4\text{ Hz}$ in CFA Table 1): e.g., $f_{1,0,0}$ predicted 129 Hz vs. measured 138 Hz (+7.0%); $f_{2,0,0}$ 257 vs. 266 Hz (+3.5%); $f_{0,1,0}$ 298 vs. 308 Hz (+3.4%); $f_{3,1,0}$ 487 vs. 497 Hz (+2.0%).
   - Interpretation: mass-like wall reactance raises cavity eigenfrequencies relative to perfectly rigid boundaries, and wall flexural modes interfere with $f_{1,0,0}$ around 138–139 Hz (CFA Dal Moro, p. 4).

2. **Pipe-Forest Scattering Inside the Buffet (Dal Moro 2023 §3.3.2, Table 3.2–3.3, Fig. 3.9–3.10, pp. 38–41; Villegas Curulla et al. 2022, Table 1 & Figs. 3–6, pp. 4–5):**
   - **Modal downward shift (170 PVC pipes, whole-box $\phi = 27.5\%$, lattice $\phi = 39.3\%$):**
     - 1st mode: $138 \to 127\text{ Hz}$ (**−8.0%**)
     - 2nd mode: $266 \to 231\text{ Hz}$ (**−13.2%**)
     - 3rd mode: $308 \to 243\text{ Hz}$ (**−21.1%**)
     - 4th mode: $333 \to 276\text{ Hz}$ (**−17.1%**)
     - 7th mode: $392 \to 343\text{ Hz}$ (**−12.5%**)
     - 10th mode: $497 \to 436\text{ Hz}$ (**−12.3%**)
   - **Modal damping:** Peak levels attenuated by **up to 6 dB**, and overall transfer-function amplitude range (peak-to-valley) compressed by **~20 dB** (p. 39).
   - **Arrival-time delay & phase slowdown (Villegas Curulla et al. 2022, Table 1, p. 4, 2D FDTD/FVTD at 20 cm from facade):**
     - Facade cylinders only: $\langle T_{\text{scatt}}\rangle = 1.2209\text{ ms}$, velocity reduction $\langle\epsilon\rangle = 0.40\%$ ($\times 10^2 = 0.4032$).
     - 100% dense forest: $\langle T_{\text{scatt}}\rangle = 1.2717\text{ ms}$, velocity reduction $\langle\epsilon\rangle = 3.36\%$ ($\times 10^2 = 3.3568$).
   - **Exterior modal shift & high-frequency cylinder-array scattering (Villegas Curulla et al. 2022, pp. 4–5):**
     - Low-frequency double-null structure shifts downward from **520 Hz → 460 Hz** (simulated) and **530 Hz → 470 Hz** (measured) when going from facade-only to 100% forest.
     - High-frequency periodic cylinder-array peaks (~**+7 dB**): at **3136 Hz** (20 cm, facade/50%, $d = 80\text{ mm}$; also prominent at 2 m for 100% forest) and **2512 Hz** (20 cm, 100% staggered forest, $d = 56.5\text{ mm}$).
     - Regular spatial undulation (~0.5 m periodicity across the 1.4 m front line) appears strongly near **8 kHz** and **15.8 kHz** (1/3-octave bands) for facade cylinders; **the back wall disrupts the coherence of these scattered side lobes**, whereas side walls alone do not (Fig. 5, p. 5). Preliminary measurements on **Notre-Dame de Paris** (empty buffet + facade) showed analogous HF scattering bands centered at **5 kHz and 10 kHz** (scaled by larger facade pipe diameters/spacings, p. 6).

3. **Opening a Facade Aperture Shifts Modes Upward — Opposite to the Pipe Forest (Dal Moro 2023 §3.3.3–3.3.4, Figs. 3.11–3.12, pp. 41–44; §5.2, Fig. 5.3, pp. 76–77):**
   - Inserting the single 4 cm slit ($<2\%$ of frontal area) creates a local low-impedance vertical nodal line: most resonances vary $<1\text{–}3\text{ dB}$, but specific modes aligned with the slit are heavily damped (**−5 to −9 dB** on the 2nd resonance; 5th resonance disappears at $R_1, R_6$; −4 to −8 dB on 8th, 12th, 13th, 15th, 16th, 19th resonances up to 1 kHz, p. 41) and shifted slightly **upward** in frequency.
   - Fully removing the front panel in the 125-pipe "swell-box-like" buffet shifts the observed resonances (2nd, 7th', 10th) **upward** and attenuates them by **~3 dB** (Fig. 5.3, pp. 76–77).
   - **Critical divergence in the real Suret swell box (Ch. 4 §4.5.1, Fig. 4.11, pp. 60–62; §5.2, pp. 76–77):** Below 500 Hz (around/below empty $f_S = 468\text{ Hz}$), opening the real shutters had **negligible impact** on internal modal response ($<3\text{ dB}$ change at $P_1, P_2$, no obvious upward shift). Dal Moro notes two causes: (1) open shutters are **not** acoustically equivalent to removing the entire facade wall (they still present a slatted grille), and (2) the Dr. Three source lacked energy below 280 Hz while modal density was already high (7.4× more modes below 500 Hz than in the small mock-up, Fig. 5.6, p. 81). Lateral wood bass pipes appeared acoustically "invisible" at low frequencies ($L_x \approx 286\text{ cm}$ wall-to-wall, p. 62, 71).

### B. Shutter / Aperture Attenuation & Insertion Loss vs. Frequency

#### 1. Anechoic Simplified Buffet (Dal Moro 2023 Figs. 3.13, 3.14, 5.4, 5.5, pp. 44–45, 78–80)
Values read directly from the 1/3-octave plots (reference for IL = opened facade at $P_{\text{out}} = 2.00\text{ m}$):

| 1/3-Octave Freq (Hz) | 2D Line Source: $\text{SPL}_{\text{out}}-\text{SPL}_{\text{in}}$ Open / Slit / Closed (Fig. 3.13, p. 44) | 2D Line Source: IL Slit vs. Open (Fig. 3.14, p. 45) | 2D Line Source: IL Closed vs. Open (Fig. 3.14, p. 45) | 3D Omni Source (125 pipes): IL Closed vs. Open (Fig. 5.5, p. 80) |
|---:|---:|---:|---:|---:|
| 160 | −26 / −33 / −38 dB | ~12.5 dB | ~18 dB | ~17.5 dB |
| 200 | −22 / −26 / −34 dB | ~4.5 dB | ~9 dB | ~15.5 dB |
| 250 | −25 / −28 / −37 dB | **−2 dB** (dip) | **~6 dB** (dip) | ~13.5 dB |
| 315 | −15 / −24 / −40 dB | ~5.5 dB | ~17 dB | ~11 dB (dip) |
| 500 | −14 / −32 / −42 dB | ~10 dB | ~19 dB | ~17.5 dB |
| 1000 | −5 / −30 / −41 dB | ~15 dB | ~26.5 dB | ~22 dB |
| 1600 | −8 / −26 / −39 dB | **~9.5 dB** (dip) | **~22 dB** (dip) | ~23.5 dB |
| 2000 | −9 / −29 / −43 dB | ~17.5 dB | ~32 dB | ~27.5 dB |
| 3150 | −11 / −24 / −44 dB | ~16 dB | ~27 dB | ~26.5 dB |
| 5000 | −5 / −21 / −42 dB | ~12 dB | ~33 dB | ~30.5 dB |
| 8000 | −5 / −19 / −44 dB | ~10.5 dB | ~36 dB | ~31 dB |
| 10000 | −10 / −19 / −47 dB | ~7.5 dB | ~35 dB | ~32 dB |
| 16000 | −1 / −19 / −43 dB | ~15.5 dB | ~40 dB | ~37 dB |

- **Physical regimes observed (pp. 44–46, 78–80):**
  - **Closed facade (2 cm plywood, anechoic):** IL increases from ~6–18 dB at 200–250 Hz to **22–32 dB** at 1–2 kHz and **35–40 dB** at 8–16 kHz, showing stiffness/modal dips (~250 Hz), mass-law slope (~250 Hz–1.25 kHz and >3 kHz), and a possible panel coincidence dip around 1.6 kHz (unproven without isolated panel TL measurement, p. 45).
  - **Single slit ($2a = 4\text{ cm}$, $<2\%$ of facade area):** Transmission rises at **+20 dB/decade** up to $ka = 1$ ($f = 2.74\text{ kHz}$), then flattens to a frequency-independent plateau above 3–4 kHz (IL stabilizes around **10–16 dB** above 1 kHz because wavelengths $\lambda < 4\text{ cm}$ pass directly through the slit). Below 1 kHz, wall transmission merges with slit transmission.
  - **Source-geometry sensitivity (Ch. 5, Fig. 5.4–5.5, pp. 78–80):** Changing from the 2D cylindrical line source ($1/\sqrt{r}$) to the 3D spherical dodecahedron ($1/r$) shifts the raw inside-to-outside ratio $\text{SPL}_{\text{out}}-\text{SPL}_{\text{in}}$ by **15 dB** (open facade plateaus at −5 dB for 2D vs. −20 dB for 3D; closed facade drops at −10 dB/decade above 1 kHz for 3D vs. flat −40 dB for 2D). However, **Insertion Loss (closed minus open at the same exterior point)** retains the **same spectral shape** and differs by only ~**3–5 dB** between 2D and 3D sources (Fig. 5.5, p. 80).

#### 2. Real Suret Swell Box at Sainte-Élisabeth-de-Hongrie (Dal Moro 2023 Ch. 4, Tables 4.6–4.7, Figs. 4.19–4.20, pp. 64–70)
Measured under **cluster tutti** (all 54 keys × all 12 stops):

- **Inside the swell box (Table 4.6, p. 64) — Opening gain relative to Closed ($\text{SPL}_{\text{state}} - \text{SPL}_{\text{closed}}$):**
  Opening the shutters **reduces** internal SPL (acoustic energy escapes instead of reflecting off the closed shutters):

  | Condition (Inside) | Mic | 125 Hz | 250 Hz | 500 Hz | 1 kHz | 2 kHz | 4 kHz | 8 kHz | Mean (dB) |
  |---|---|---:|---:|---:|---:|---:|---:|---:|---:|
  | **Halfway − Closed** | $P_1$ / $P_2$ | −1.2 / −0.4 | −2.8 / −3.4 | −4.3 / −4.4 | −3.3 / −5.2 | −4.9 / −5.0 | −6.6 / −5.8 | −3.1 / −0.5 | **−3.7 / −3.5** |
  | **Opened − Closed** | $P_1$ / $P_2$ | −1.2 / +0.2 | −3.4 / −3.6 | −4.7 / −4.5 | −3.4 / −6.2 | −5.5 / −5.4 | **−7.4 / −7.0** | −5.1 / −5.7 | **−4.4 / −4.6** |
  | **Crescendo − Closed** | $P_1$ / $P_2$ | −0.5 / +1.1 | −1.9 / −2.4 | −3.7 / −3.0 | −2.2 / −3.7 | −4.1 / −4.1 | −6.1 / −5.4 | −2.2 / −1.8 | −3.0 / −2.8 |
  | **Decrescendo − Closed** | $P_1$ / $P_2$ | −0.5 / +0.6 | −2.3 / −2.7 | −3.5 / −3.3 | −2.7 / −4.8 | −4.7 / −4.8 | −6.9 / −6.3 | −4.1 / −4.9 | −3.5 / −3.7 |

  *Shutter-dimension link (p. 65, 71):* Internal attenuation becomes prominent above 500 Hz ($\lambda_{500\text{Hz}} = 68\text{ cm} < L_{\text{shutter}} = 99\text{ cm}$) and peaks in the 4 kHz octave band ($\lambda_{4\text{kHz}} = 8.5\text{ cm} < w_{\text{shutter}} = 13.3\text{ cm}$; $\lambda = w_{\text{shutter}}$ at 2.6 kHz).

- **Outside the swell box (Table 4.7, p. 67) — Opening reinforcement relative to Closed ($\text{SPL}_{\text{state}} - \text{SPL}_{\text{closed}}$):**

  | Condition (Outside) | Mic | 125 Hz | 250 Hz | 500 Hz | 1 kHz | 2 kHz | 4 kHz | 8 kHz | Mean (dB) |
  |---|---|---:|---:|---:|---:|---:|---:|---:|---:|
  | **Halfway − Closed** | $P_{3\text{m}}$ / $P_{10\text{m}}$ | +3.7 / +2.1 | +3.9 / +3.0 | +3.3 / +3.6 | +4.1 / +4.3 | +1.4 / +1.9 | −2.0 / −1.8 | +2.2 / +3.7 | **+2.7 / +2.4** |
  | **Opened − Closed** | $P_{3\text{m}}$ / $P_{10\text{m}}$ | +4.5 / +2.8 | +4.0 / +4.7 | +4.0 / +4.0 | **+5.2 / +5.0** | +2.8 / +2.4 | **−0.5 / −0.6** | **+7.0 / +6.1** | **+3.9 / +3.5** |
  | **Crescendo − Closed** | $P_{3\text{m}}$ / $P_{10\text{m}}$ | +4.5 / +2.8 | +3.7 / +3.9 | +3.3 / +3.7 | +4.8 / +4.5 | +2.6 / +2.4 | −0.6 / −0.4 | +5.0 / +6.8 | +3.3 / +3.4 |
  | **Decrescendo − Closed** | $P_{3\text{m}}$ / $P_{10\text{m}}$ | +3.7 / +1.8 | +2.6 / +2.6 | +1.6 / +1.3 | +1.9 / +1.7 | −0.5 / −0.5 | −3.2 / −3.2 | +2.2 / +2.4 | +1.2 / +0.9 |

  *Caution on 4 kHz negative values & 8 kHz peak (pp. 66–69):* In the 2–4 kHz bands, opening the box caused a massive −5.4 to −7.4 dB *drop* inside the box while church RT is shorter (2.57 s vs. 3.54 s at 1 kHz), yielding near-zero or slightly negative steady-state external gain during *cluster tutti*! Meanwhile, the +6.1 to +7.0 dB gain in the 8 kHz band is heavily influenced by the 6.1–6.4 kHz tone suspected to originate from the wind system (p. 66, fn. 6; pp. 68–69).

- **Inside-to-outside transmission ratio ($\text{SPL}_{\text{out},10\text{m}} - \text{SPL}_{\text{in}}$, Fig. 4.19, p. 69):**
  - Falls at **−5 dB/octave** (closed/decrescendo) or **−4 dB/octave** (opened/halfway/crescendo) from 200 Hz to 1 kHz, reaching **−28 dB** (closed), **−24 dB** (decrescendo), **−22 dB** (halfway/crescendo), and **−20 dB** (opened) at 1 kHz — an **8 dB** closed-to-open transmission shift at 1 kHz. Above 1 kHz, the transmission ratio flattens (closed stays around −25 to −30 dB; opened stays around −19 to −21 dB).
- **Insertion Loss at $P_{10\text{m}}$ (reference = opened shutters, Fig. 4.20, p. 70):**
  - **Halfway:** fluctuates around **~1 dB** (range 0.0 to 2.1 dB across 200 Hz–5 kHz) → subjectively near-equivalent to fully open!
  - **Closed:** "M"-shaped curve peaking at **5.5 dB** (315 Hz and 1259 Hz), dipping to **~2.5 dB** at 631 Hz ($\lambda = 54\text{ cm} \approx L_{\text{shutter}}/2$), and dropping from 1259 Hz ($\lambda \approx 2 w_{\text{shutter}}$) down to **~0 dB at 2512 Hz** ($\lambda \approx w_{\text{shutter}}$) and **−1.2 dB at 3150 Hz** before rising back to +1 dB at 5 kHz.
  - **Why only 5.5 dB IL here vs. 10–20 dB in Braasch (2008)?** Three simultaneous factors explicitly documented in Ch. 4: (1) reverberant church vault field at 10.35 m ($C_{80} = -3.9\text{ dB}$ at 1 kHz) mixes omnidirectional/diffused leakage from the entire box with the direct path; (2) internal cavity SPL rises +4.5 to +7.4 dB when closed, pushing more energy through wall/shutter leakage; (3) the 1853 Suret French Romantic box is less airtight/massive than modern/thick swell boxes (cf. Luizard & d'Alessandro 2018 measured 7.6 dB in the audience of a Romantic organ, cited p. 45), and the *cluster tutti* excitation itself took ~2.5 s to reach steady state and had low energy above 4 kHz (Fig. 4.15, p. 65).

### C. Case & Slit Radiation Directivity (Dal Moro 2023 §3.4.2, Fig. 3.15–3.16, pp. 46–47; CFA Dal Moro Fig. 4, p. 5)

Measured at $r = 20\text{ cm}$ ($r/a = 10$) from the 4 cm slit over $\theta \in [10^\circ, 170^\circ]$ ($90^\circ$ = normal to facade):

1. **Without box (normal incidence, source 5 cm behind slit, box foam-filled):** Matches the Mellow & Kärkkäinen (2011) infinite resilient-strip model reasonably well across $ka = 0.1\text{–}5$ ($274\text{ Hz}\text{–}13.7\text{ kHz}$): omnidirectional at $ka = 0.1$ (274 Hz), narrowing progressively with frequency and developing side lobes by $ka = 3\text{–}5$ (8.2–13.7 kHz). Residual discrepancies stem from finite baffle size and panel flexibility (p. 48).
2. **Coupled to empty or pipe-filled cavity (off-center source at back-left corner):**
   - **Strong asymmetry:** Directivity shifts markedly toward the **source-to-slit geometric line-of-sight axis** ($\theta \approx 90^\circ\text{–}170^\circ$, with maximum beaming along the line connecting source through slit), while $10^\circ\text{–}90^\circ$ lacks direct-ray energy and is attenuated by **5–15 dB** at $ka \ge 2$ (Fig. 3.15, p. 47).
   - **Infinite-slit model fails once coupled to a cavity + pipe forest:** The more complex the internal field (adding the 170-pipe forest), the more the external radiation departs from symmetrical slit diffraction — the pipe forest partially diffuses/broadens the lobes compared to the empty box, but source-to-aperture geometry remains the dominant driver of horizontal beaming!
3. **Open shutters still color radiation vs. a plain buffet (Ch. 5 §5.5, p. 85; Ch. 6, p. 88):** Even when fully open, the 24 vertical shutter blades (13.3 cm deep) act as a diffraction/waveguide grille, so a swell division **never** sounds identical to an unenclosed buffet of the same dimensions.

### D. Audit of Earlier Repository Claims

| Earlier Claim in `research/` | Audit Against Primary PDFs |
|---|---|
| `10-swell-boxes.md` §(p. 84) & `enclosure-measurements.md` (p. 72) cite Villegas Curulla et al. SAAT 2022/2023 showing cavity dominance at 125–500 Hz, inner-pipe diffusion at 1 kHz, and ~10 dB frontal-vs-lateral projection at 4–8 kHz. | **Consistent & complementary**, though that SAAT paper is a distinct publication from the two CFA 2022 papers audited here. The CFA 2022 papers add the exact box/forest parameters, the downward modal shift (530 → 470 Hz), arrival-time delay ($\epsilon = 3.36\%$), +7 dB cylinder-gap peaks (2.5–3.1 kHz), and 8/15.8 kHz spatial-interference ripples disrupted by the back wall. |
| Implicit assumption in generic VPO swell models that swell attenuation is purely a monotonic high-frequency low-pass filter scaling linearly with pedal travel, with no internal box buildup. | **Refuted / narrowed by Dal Moro (2023):** (1) Halfway-open shutters are already within ~1 dB of fully open in SPL (Fig. 4.20, p. 70), and even a single $<2\%$ slit removes 10–25 dB of high-frequency IL (Fig. 3.14, p. 45); (2) closing shutters raises internal SPL by +4.5 to +7.4 dB (Table 4.6, p. 64), partially counteracting wall TL; (3) shutter height/width create non-monotonic diffraction/interference features (e.g., the "M"-shaped IL around $\lambda \approx L/2$ and $\lambda \approx w$); (4) even fully open shutters filter radiation differently from an unshuttered case. |

---

## Concrete Parameterizable DSP Takeaways for Schwellwerk (Enclosure + Case Model)

Rather than a single one-pole low-pass filter tied linearly to MIDI CC7/CC11, Schwellwerk's **Case + Swell Enclosure** stage should be architected as a lightweight, physically parameterized chain placed **upstream of the persistent room/church reverb**:

1. **Nonlinear Opening-Fraction Law (Strongly Front-Loaded Near Closed):**
   - Map pedal angle $\theta \in [0, 1]$ to effective acoustic open-area fraction $A_{\text{eff}}(\theta)$ using a steep convex curve (e.g., $A_{\text{eff}}(\theta) = \theta^\gamma$ with $\gamma \in [0.25, 0.45]$ or piecewise gap-leakage + slit-opening law).
   - Grounding: a $<2\%$ single slit already collapses HF IL by 10–25 dB (Dal Moro Fig. 3.14), and halfway-open shutters are within ~1 dB of fully open (Fig. 4.20). Most timbral and loudness drama occurs in the **first 0%–35% of shutter opening** (consistent with Braasch 2008).

2. **Two-Path Parallel Transmission Model (Wall-Leakage Path + Aperture/Slit Path) with Internal Pressure Buildup:**
   - **Internal cavity feedback / energy conservation scalar $G_{\text{in}}(\theta, f)$:** Closing shutters traps energy inside the box, raising internal pressure by **+3 to +7 dB** above $f > c_0/(2 L_{\text{shutter}})$ (peaking near $f \approx c_0/w_{\text{shutter}}$; Table 4.6). Model this as a gentle shelf boost (+0 dB open → +4 to +6 dB closed above ~500 Hz) applied *before* the wall+aperture parallel sum, OR absorb it explicitly into the net external transfer function while keeping internal cavity coloration available for dry/close perspectives!
   - **Wall-transmission path $H_{\text{wall}}(f)$:** Mass-law low-pass (`−6 dB/octave` to `−10 dB/decade` above the box modal region, reaching `−20` to `−40 dB` at high frequencies depending on wall thickness/sealing parameter `box_isolation_db`), dominating when $\theta \approx 0$ and below ~1 kHz.
   - **Aperture/slit path $H_{\text{slit}}(\theta, f)$:** High-pass (`+20 dB/decade` below $ka = 1$, i.e., $f_c(\theta) = c_0 / (2\pi a_{\text{eff}}(\theta))$) plateauing flat above $f_c(\theta)$, scaled by open area fraction. As shutters crack open, $a_{\text{eff}}(\theta)$ widens, sweeping $f_c(\theta)$ downward from multi-kHz into the low midrange — naturally reproducing why reeds (HF-rich) lose brilliance immediately upon closing while low flues barely drop!
   - **Open-shutter permanent coloration:** Keep a mild, fixed comb/shelf coloration parameter (`shutter_blade_width_m`, `shutter_height_m`) active even at $\theta = 1.0$ so an enclosed division retains its distinct "boxed" radiation character vs. an unenclosed Hauptwerk/Positif buffet (Ch. 5 §5.5, p. 85).

3. **Lightweight Case / Buffet Modal + Pipe-Forest Coloration (Per-Division):**
   - Parameterize each division's case by internal dimensions $(L_x, L_y, L_z)$ and pipe packing fraction $\phi \in [0.05, 0.35]$:
     - Compute Schroeder frequency $f_S \approx 2000\sqrt{T_{\text{box}}/V}$ (typically ~350–600 Hz for real divisions, ~470 Hz for Suret swell box) and lowest axial modes via $\nu = 2L_x f / c_0$.
     - Apply a pipe-forest effective speed reduction $c_{\text{eff}}(\phi) \approx c_0 (1 - 0.35\phi)$ (matching ~10–15% downward shift at $\phi \approx 0.25\text{–}0.35$, Table 3.2–3.3) and **heavy modal damping** (low $Q$, peak prominence capped $\le 3\text{–}6\text{ dB}$, because dense pipes compress cavity modal peaks by ~20 dB, Fig. 3.9).
     - Add a subtle back-wall early reflection ($2 L_{\text{bw}} / c_0$, ~1–3 ms) per rank depth inside the chest (Villegas Curulla et al. 2022 Eq. 2), softly diffused at HF by intervening pipe ranks.
   - **Do NOT** dynamically retune low-frequency box modes with shutter position on real-scale divisions: Dal Moro Ch. 4 (Fig. 4.11, p. 61) showed $<3\text{ dB}$ modal change below 500 Hz when opening real shutters.

4. **Directivity & Direct-to-Reverberant Ratio (Distance Cue) Coupled to Room Engine:**
   - Dal Moro's key psychoacoustic insight (pp. 70–72): closing the swell box creates a strong **perception of distance** even when steady broadband SPL drops by only 4–6 dB in a reverberant church!
   - Therefore, in Schwellwerk's spatial renderer, **do not** attenuate direct and diffuse/reverberant sends identically:
     - **Direct-path send** gets the full directional slit/shutter HF low-pass + off-axis attenuation (and source-to-shutter panning offset for pipes on left/right of the chest, per Fig. 3.15, p. 47).
     - **Diffuse/early-reflection room send** receives less HF loss when closed (representing box-wall/top/side leakage into the nave vault), naturally **lowering $C_{80}$ / Direct-to-Reverberant Ratio (DRR)** as the shutters close — producing the authentic "receding into the distance" sensation!
   - When evaluating swell DSP presets, track **Zwicker loudness (sone)** and **sharpness (acum)** on musical phrases (not just flat dB SPL on white noise or cluster chords).
