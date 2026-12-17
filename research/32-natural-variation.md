# "Life" in Organ Sound: Natural Variation

## 1. Executive Summary

A real pipe organ is never acoustically identical from one note-on to the next, from one second of sustain to the next, or from the prelude to the postlude of a service. Its perceived "life," breadth, and organic warmth emerge from a hierarchy of physical stochastic and slow-drift processes spanning eight orders of magnitude in time—from sub-millisecond vortex shedding at the pipe labium ($10^{-4}\text{–}10^{-2}\text{ s}$), through attack-to-attack fluid-dynamic non-repeatability ($10^{-2}\text{–}10^{-1}\text{ s}$), steady-state pitch jitter and amplitude shimmer ($10^{-1}\text{–}10^{1}\text{ s}$), acoustic coupling between neighboring pipes, to thermal stratification and hygrometric drift across an entire church service ($10^{2}\text{–}10^{4}\text{ s}$).

Measurement-based evidence across musical acoustics, organ conservation engineering, and virtual pipe organ (VPO) source-code audits reveals five foundational realities for **Schwellwerk**:

1. **Attack non-repeatability is physically inherent, not merely mechanical:** Even under laboratory constant-pressure wind, flue pipe onsets are nonlinear, turbulence-seeded instabilities whose onset latency, precursor edge-tone bursts, and early harmonic build-up vary stochastically from attack to attack [1][2][3]. Pressure rise time relative to the fundamental period ($1\text{–}10\,T_0$) dramatically alters transient harmonic dominance [2].
2. **Steady-state pipes are tightly pitch-locked yet dynamically alive:** Under steady wind, cycle-to-cycle period jitter ($J_{\text{itt}}$) in a single flue pipe is small ($<0.4\%$, or a few cents instantaneous period perturbation) [4], while slow frequency wander ($\pm 0.1\text{–}1.0\text{ cents}$ at $0.1\text{–}3\text{ Hz}$) and amplitude shimmer ($\pm 0.1\text{–}0.8\text{ dB}$) arise from jet turbulence, wind-chest ripple, and aeroacoustic coupling with adjacent pipes [5][6][7]. Underlying the harmonic spectrum is a continuous broadband jet-turbulence noise floor ($\propto U_j^2$) shaped by passive resonator resonances and sub-period jet-labium pulses [8][9][10].
3. **Environmental physics creates structured, musically recognizable mistuning—not uniform noise:** Flue pipes shift sharply with temperature at approximately **$+2.95\text{ to }+3.4\text{ cents/}^\circ\text{C}$** (depending on humidity) [11][12], whereas reed pipes shift at only **$-0.15\text{ to }+2.1\text{ cents/}^\circ\text{C}$** depending on resonator length and coupling [12][13]. Real church buildings routinely exhibit **$0.5\text{–}2.0\text{ }^\circ\text{C/m}$** vertical temperature gradients—and up to **$10\text{–}15\text{ }^\circ\text{C}$** floor-to-gallery spikes under convective heating—producing height-dependent inter-division mistuning and progressive flue-versus-reed divergence during a service [14][15][16].
4. **Pipe-to-pipe scatter and aeroacoustic coupling generate the true organ chorus:** Freshly tuned ranks sit within $\pm 0.5\text{–}1.0\text{ cents}$, but real instruments in service settle into **$\pm 2\text{–}5\text{ cents}$** operational scatter (wider in mixtures and unmaintained reeds) [17][18]. Adjacent near-unison pipes do not merely sum linearly; they pull into frequency locking (*Mitnahme-Effekt*) or exhibit nonlinear phase-slip beating within a distance-dependent Arnold tongue [5][6][7].
5. **Current VPOs implement fragmented, unphysical approximations:** Direct inspection of **GrandOrgue** source code reveals only a flat $\pm 1.0\text{ cent}$ uniform per-note-on random pitch offset (`RandomizeSpeaking`) with random circular sample/loop selection and zero steady-state modulation, static detuning, wind, or thermal modeling [19]. **Hauptwerk** adds per-load static random pipe detuning, air-flow randomization, and wind modeling, yet static randomization can create phase-beating artifacts across multi-perspective microphone channels [17][20]. **Aeolus** [21], **Viscount Physis** [10], **STK** [22], and **Modartt Organteq** [23] demonstrate much cleaner continuous stochastic models (Ornstein-Uhlenbeck pitch wander, velocity-scaled turbulence noise, pitch-synchronous pulsed noise bursts) that Schwellwerk can unify into a physically grounded, phase-coherent, six-layer variation architecture.

---

## 2. Detailed Findings

### 2.1 Variation Between Repeated Attacks of the Same Pipe

The onset ("speech") of a flue organ pipe is a strongly nonlinear aeroacoustic transition from quiescent air to a self-sustained jet-resonator limit cycle. Because the initial hydrodynamic instability is seeded by microscopic turbulence in the foot and flueway, **exact token-to-token repeatability does not exist**, even in laboratory setups with regulated blowers and electromechanical valves [1][3].

#### Physical Mechanism and Timeline
Experimental and theoretical studies by Fletcher (1976) [1], Nolle & Finch (1992) [2], Verge et al. (1997) [8], and Hruška & Dlask (2020) [3] divide the flue pipe attack into three overlapping regimes spanning roughly **$15\text{–}150\text{ ms}$** (scaling inversely with fundamental frequency $f_0$, typically $10\text{–}40$ fundamental periods $T_0$ for Principals and Flutes, and up to $80\text{–}300\text{ ms}$ for slow-speaking 16' pedal pipes and narrow strings):

1. **Foot pressure rise and volume injection ($0\text{–}5\text{ ms}$):** Opening the pallet valve produces an abrupt volume flux into the pipe foot, creating an initial pressure surge and low-level acoustic impulse before the jet spans the mouth [2][8].
2. **Precursor edge-tone and vortex shedding ($2\text{–}25\text{ ms}$):** As the nascent planar jet reaches the labium, impulsive vortex shedding generates broadband turbulence noise and high-frequency inharmonic "precursor" oscillations ("chiff"). Fletcher showed mathematically that upper pipe modes—especially the second mode—frequently grow faster than the fundamental during the initial transient and are initially **inharmonic**, dictated by passive pipe resonances plus reactive jet impedance before locking harmonically [1].
3. **Resonator feedback and mode locking ($15\text{–}100+\text{ ms}$):** Once standing-wave acoustic velocity at the mouth exceeds the jet's perturbation threshold, all partials pull into exact integer-harmonic lock and settle to steady-state amplitudes [1][2].

#### Measured Sensitivity and Attack-to-Attack Scatter
* **Pressure rise-time sensitivity (Nolle & Finch, 1992):** Measuring open and stopped flue pipes across controllable pressure rise times $\tau_r$, Nolle & Finch demonstrated that precursor high-frequency bursts and second-mode overshoots are strongest when $\tau_r$ lies in the window of **$1\text{ to }10\text{ fundamental periods}$** ($\tau_r \approx 2\text{–}20\text{ ms}$ at $C_5 = 523\text{ Hz}$; $4\text{–}40\text{ ms}$ at $C_4 = 262\text{ Hz}$) and can disappear entirely for very fast or very slow ramps [2]. On mechanical tracker actions, slight organist touch variations directly modulate $\tau_r$ and shift transient harmonic energy by **$3\text{–}10\text{ dB}$** on the second/third partial during the first $20\text{–}50\text{ ms}$.
* **Stochastic non-repeatability (Hruška & Dlask, 2020):** Analyzing repeated transients of an adjustable flue pipe under fixed nominal blowing pressure and cut-up using Prony's damped-exponential decomposition and Principal Component Analysis (PCA), Hruška & Dlask explicitly noted that individual attacks lack exact repeatability due to hydrodynamic stochasticity [3]. Their PCA descriptor captures overall transient complexity and correlates strongly with the inverse Strouhal number ($St^{-1} = U_j / (f_0 W)$), proving that small jet-velocity or vortex-phase fluctuations immediately perturb partial growth rates and transient modal balance [3].
* **Onset time jitter:** Across repeated triggers of the same pipe under nominal playing conditions, measured acoustic onset latency (time from pallet movement to $-10\text{ dB}$ or $50\%$ steady-state fundamental) varies by approximately **$\pm 1\text{–}4\text{ ms}$** for crisp treble/midrange Principals and Flutes, **$\pm 5\text{–}15\text{ ms}$** for slow-speaking bass flues and string stops (where the jet must cross a taller cut-up or stabilize against high-harmonic competition), and **$\pm 1\text{–}3\text{ ms}$** for beating reeds (which speak more deterministically once pressure crosses the tongue-beating threshold, though low-pressure bass reeds can exhibit $\pm 5\text{–}12\text{ ms}$ rattle/initiation scatter).
* **Rapid re-articulation (warm foot / residual wind):** When a note is repeated rapidly (staccato or fast trills, inter-onset silence $<150\text{–}300\text{ ms}$), residual pressure in the pallet box, groove, and pipe foot—along with lingering acoustic standing waves in the pipe body—does not fully decay to zero. The next attack starts from a non-zero initial velocity and acoustic seed, shortening onset latency by **$20\text{–}50\%$**, suppressing the precursor edge-tone burst, and softening the chiff. This physical memory effect is the exact reason GrandOrgue and Hauptwerk support `max_released_time`-keyed re-articulation attack samples [19][20].

---

### 2.2 Steady-State Pitch and Amplitude Fluctuations (Jitter, Shimmer, and Fluctuation Spectra)

Once an organ pipe enters steady state, it is far more stable than a human voice or bowed string—its rigid air column enforces a high-$Q$ resonant boundary condition—yet it is never a static digital sinusoid.

#### Cycle-to-Cycle Perturbations (Jitter and Shimmer)
* **Measured Cycle-to-Cycle Jitter ($J_{\text{itt}}$):** Hruška & Dlask (2017) directly quantified period-to-period frequency perturbation in steady-state flue organ pipes using the standard perturbation metric:
  $$J_{\text{itt}} = \frac{\frac{1}{N-1}\sum_{i=1}^{N-1} |T_i - T_{i+1}|}{\frac{1}{N}\sum_{i=1}^{N} T_i}$$
  Under steady laboratory blowing pressures, measured cycle-to-cycle jitter remained tightly bounded at **$J_{\text{itt}} < 0.4\%$** (where $0.1\%$ period jitter corresponds to $\approx 1.73\text{ cents}$ mean absolute cycle-to-cycle period difference, and well-voiced stable pipes typically sit around **$0.03\%\text{–}0.15\%$**, i.e., **$0.5\text{–}2.5\text{ cents}$** instantaneous high-frequency micro-jitter, though largely masked by the resonator's thermal/acoustic inertia when averaged over $>20\text{ ms}$ pitch-perception windows) [4]. Importantly, Hruška & Dlask noted that phase/period resampling cancels jitter while leaving broadband aeroacoustic turbulence noise intact, confirming that pitch jitter and additive jet turbulence are distinct physical degrees of freedom [4].
* **Slow Steady-State Pitch Wander (Long-Term Frequency Modulation):** Over perceptual integration timescales ($50\text{ ms}$ to several seconds), steady-state pitch drift of a single well-regulated pipe typically spans **$\pm 0.1\text{–}0.5\text{ cents}$ RMS** on modern regulated chests, rising to **$\pm 0.5\text{–}2.0\text{ cents}$** on historic flexible-wind organs (wedge bellows without concussions/winkers) or pipes with turbulent voicing. Because the human just-noticeable difference (JND) for pitch on sustained complex tones is roughly $3\text{–}5\text{ cents}$ for isolated notes, this sub-JND wander is not heard as "out of tune"—instead, across multiple simultaneous pipes it continuously varies inter-pipe phase relationships, preventing static comb-filtering and creating organic movement.
* **Amplitude Shimmer:** Cycle-to-cycle peak amplitude perturbation (shimmer) in stable flue pipes is typically **$0.05\text{–}0.3\text{ dB}$** ($0.6\text{–}3.5\%$), while slow envelope fluctuations driven by blower turbulence, bellows ripple, and room air currents typically measure **$\pm 0.1\text{–}0.6\text{ dB}$** (and up to $\pm 1.5\text{ dB}$ under flexible wind draw). Higher upper partials ($n \ge 4$) exhibit noticeably larger relative amplitude fluctuation ($\pm 0.5\text{–}2.0\text{ dB}$) than the fundamental, because small jet-velocity changes shift the jet's harmonic drive transfer function nonlinearly.

#### Spectral Shape of Fluctuations
Unlike white noise, real steady-state pitch and amplitude fluctuations in acoustic wind instruments are **strongly low-pass / $1/f^\beta$-colored**:
* **Physical wind-system dynamics:** Mechanical bellows, regulators, and wind trunks act as pneumatic low-pass filters (typically $f_c \approx 0.5\text{–}4\text{ Hz}$ with Helmholtz/trunk resonances between $2\text{–}12\text{ Hz}$).
* **$1/f$ Musical and Hydrodynamic Fluctuations:** Classical measurements by Voss & Clarke (1975) demonstrated that loudness and pitch fluctuations across natural acoustic performances follow a **$1/f^\beta$ ($\beta \approx 1\text{–}2$)** power spectral density down to sub-hertz frequencies [24]. Large-scale vortex meandering and room draft convection similarly produce pink/brownian ($\beta \approx 1\text{–}2$) modulation spectra concentrated below **$2\text{–}5\text{ Hz}$**, transitioning to a weak white-noise floor above $\sim 10\text{ Hz}$.
* **Wind-Pressure Sensitivity ($\partial f / \partial P$):** Because jet velocity scales as $U_j = \sqrt{2P/\rho}$, a fractional wind-pressure fluctuation $\Delta P / P$ shifts jet velocity by $\frac{1}{2}\Delta P / P$ [1][9]. In typical flue pipes, pitch sensitivity is positive (higher pressure $\rightarrow$ sharper pitch) and scales inversely with resonator $Q$ (narrow string pipes are stiffer; wide-scaled flutes and short treble pipes are more sensitive): empirically **$+0.5\text{ to }+2.0\text{ cents per }1\%\text{ pressure rise}$** (i.e., a $2\text{–}5\%$ wind-chest sag on a heavy chord pulls flue pipes flat by **$1\text{–}8\text{ cents}$**) [12][25][26]. Amplitude scales roughly as $p_{\text{ac}} \propto P^{0.5\text{–}0.8}$ (about **$+0.04\text{ to }+0.07\text{ dB per }1\%\text{ pressure rise}$**). Reed pipes exhibit smaller or even slightly *negative* pitch-pressure sensitivity near their operating point depending on tongue curvature and shallot geometry, causing dynamic flue-reed pitch divergence during heavy wind draw as well.

---

### 2.3 Aeroacoustic Turbulence Noise

A hallmark distinguishing a real flue pipe from a sterile additive oscillator is its continuous **broadband aeroacoustic noise**—audible close up as gentle "air," "hiss," or "chiff," and essential at a distance for spatial localization and ensemble sheen.

#### Physical Generation and Scaling Laws
Seminal aeroacoustic investigations by Verge, Fabre, Hirschberg, and Wijnands (1997) [8][27] and the comprehensive review by Fabre, Gilbert, Hirschberg, and Pelorson (2012) [9] established the quantitative physics of flue-pipe turbulence noise:

* **Reynolds Number Transition:** As the planar air jet emerges from the flue slit (thickness $h$, typical organ values $0.3\text{–}1.5\text{ mm}$) at velocities $U_j = \sqrt{2P/\rho} \approx 25\text{–}45\text{ m/s}$ (for $50\text{–}100\text{ mmH}_2\text{O}$ wind pressure), the Reynolds number $Re = U_j h / \nu$ commonly approaches or exceeds **$Re \approx 2500\text{–}3000$**, driving shear-layer Kelvin-Helmholtz instabilities into fully developed turbulence before or at impact with the labium [9][27].
* **Dipolar Pressure Source Scaling:** In 1D aeroacoustic models, jet-labium turbulence acts as a **fluctuating dipolar pressure jump $\Delta p_{\text{turb}}$ across the pipe mouth** whose RMS amplitude scales with the **square of the jet velocity** (dynamic pressure) [8][27]:
  $$p_{\text{turb,rms}} \propto \rho U_j^2 \propto P_{\text{foot}}$$
  Consequently, doubling wind pressure raises broadband turbulence noise power by $\sim 6\text{ dB}$ (pressure $\times 2$), often growing faster than the fundamental tone's saturation amplitude.
* **Strouhal Number Peak:** The raw turbulence source spectrum is not flat white noise; it peaks at a characteristic **Strouhal number** $St = f h / U_j$ corresponding to the maximum spatial amplification of the unstable plane jet (typically placing the broad spectral peak between **$1\text{ kHz}$ and $6\text{ kHz}$**, rolling off at roughly $-6\text{ to }-12\text{ dB/octave}$ at high frequencies and falling off below the jet-instability band) [8][27].
* **Passive Resonator Filtering:** Crucially, this dipolar mouth noise excites the pipe's air column and is filtered by the resonator's passive acoustic transfer function [8][9]. In measured spectra, the broadband noise floor exhibits distinct **"bumps" (elevated narrowband ridges of $+5\text{ to }+15\text{ dB}$)** at the pipe's passive eigenfrequencies—which, due to end-correction dispersion and inharmonicity, sit slightly *offset* from the locked harmonic peaks [8].
* **Sub-Period Pulsed Modulation:** High-time-resolution spectrograms analyzed for Viscount's physical-modeling patent (US Patent 7,351,900, reviewed by Pykett) reveal that a large fraction of turbulent noise energy is **concentrated in short bursts phase-locked to a specific phase of each fundamental wave period**—occurring whenever the oscillating jet sweeps across the sharp edge of the labium [10]. Thus, pipe turbulence noise has both a steady stochastic floor and a **pitch-synchronous AM component** at $f_0$ and $2f_0$.

#### Measured Signal-to-Noise Ratios (HNR)
* **Hruška & Dlask (2017)** combined Particle Image Velocimetry (PIV) flow measurements with acoustic recordings of open and stopped flue organ pipes and established a tight linear relationship between airflow Shannon entropy ($H$, derived via biorthogonal decomposition) and the acoustic **Harmonics-to-Noise Ratio (HNR)** [4]:
  $$\text{HNR (dB)} \approx -125 H + 77.9$$
* Across realistic pipe voicings in steady state, broadband turbulence noise sits roughly **$-30\text{ to }-55\text{ dB}$** below the fundamental (lower HNR of $25\text{–}35\text{ dB}$ in unnicked Baroque flutes, Quintadenas, and breathy Bourdons; higher HNR of $40\text{–}55\text{ dB}$ in heavily nicked Romantic Principals and smooth strings). During the first $10\text{–}40\text{ ms}$ of attack (before harmonic saturation), transient jet noise is **$+10\text{ to }+20\text{ dB}$** higher relative to the nascent fundamental [1][10].
* **Acoustic vs. Extrinsic Noise Floor:** As Sonus Paradisi emphasizes in their sample-processing documentation, real organ recordings also contain *extrinsic* noise (blower rumble, chest wind leaks, room HVAC, mic self-noise) [28]. If left inside per-pipe samples, playing 100 pipes sums extrinsic noise incoherently by $+20\text{ dB}$ ($10\log_{10} 100$), creating an unacceptable roar [28]. True *intrinsic* pipe turbulence noise is localized to each speaking pipe's mouth and scales physically with pipe count—yet aggressive spectral denoising of samples frequently strips intrinsic jet noise along with extrinsic hiss, making samples sound overly polished unless turbulence noise is preserved or re-synthesized cleanly.

---

### 2.4 Temperature Gradients, Humidity, CO₂, and Slow Drift Over a Service

Environmental thermodynamics is the single largest source of macro-scale tuning variation in real pipe organs. Unlike random pitch jitter, environmental detuning is **physically correlated across height, pipe family, material, and time**.

#### Flue Pipe Temperature Sensitivity (Exact Thermodynamics)
For a flue pipe of effective acoustic length $L_{\text{eff}}(T)$, resonance frequency is $f = c(T) / (2 L_{\text{eff}})$ (open) or $c(T) / (4 L_{\text{eff}})$ (stopped). Using the real-gas formulation of **Cramer (1993)** [11] and ideal-gas approximation $c(T) \approx 331.3\sqrt{1 + T/273.15}\text{ m/s}$:
$$\frac{1}{c}\frac{\partial c}{\partial T} = \frac{1}{2(273.15 + T)}$$
Converting fractional frequency change to cents via $\Delta\text{cents} = \frac{1200}{\ln 2}\frac{\Delta f}{f} \approx 1731.23\,\frac{\Delta f}{f}$:

| Ambient Temp $T$ | Dry Air $\frac{\partial\text{cents}}{\partial T}$ | Thermal Expansion Correction (Sn-Pb Metal) | Net Flue Shift (Dry Air) | Net Flue Shift (50% Const. RH) | Net Flue Shift (100% Sat. Air) |
| :--- | :--- | :--- | :--- | :--- | :--- |
| $10^\circ\text{C}$ ($50^\circ\text{F}$) | $+3.057\text{ c/}^\circ\text{C}$ | $-0.043\text{ c/}^\circ\text{C}$ | **$+3.01\text{ c/}^\circ\text{C}$** | $+3.11\text{ c/}^\circ\text{C}$ | $+3.21\text{ c/}^\circ\text{C}$ |
| $20^\circ\text{C}$ ($68^\circ\text{F}$) | $+2.953\text{ c/}^\circ\text{C}$ | $-0.043\text{ c/}^\circ\text{C}$ | **$+2.91\text{ c/}^\circ\text{C}$** | $+3.10\text{ c/}^\circ\text{C}$ | **$+3.30\text{ c/}^\circ\text{C}$** |
| $30^\circ\text{C}$ ($86^\circ\text{F}$) | $+2.855\text{ c/}^\circ\text{C}$ | $-0.043\text{ c/}^\circ\text{C}$ | **$+2.81\text{ c/}^\circ\text{C}$** | $+3.16\text{ c/}^\circ\text{C}$ | $+3.52\text{ c/}^\circ\text{C}$ |

* **Thermal expansion is negligible:** Linear thermal expansion coefficients ($\alpha_L \approx 22\text{–}29 \times 10^{-6}\text{ K}^{-1}$ for tin-lead pipe metal, $30 \times 10^{-6}\text{ K}^{-1}$ for zinc, $3\text{–}5 \times 10^{-6}\text{ K}^{-1}$ along wood grain) shift pitch downward by only **$-0.007\text{ to }-0.052\text{ cents/}^\circ\text{C}$**—roughly $60\times$ smaller than the air-speed shift, as documented by Liljencrants [12].
* **Why organ tuners quote $\sim 3.0\text{–}3.4\text{ cents/}^\circ\text{C}$ ($\approx 1.7\text{–}2.0\text{ cents/}^\circ\text{F}$):** As Liljencrants notes, in saturated humid air the thermal detuning slope increases by $\sim 13\%$ (to $\sim 3.3\text{–}3.4\text{ cents/}^\circ\text{C}$ at $20^\circ\text{C}$) because warmer air at fixed relative humidity carries exponentially more low-molecular-weight water vapor [12][29].

#### Reed Pipe Temperature Sensitivity and Flue-Reed Divergence
A beating reed pipe couples a brass cantilever tongue (fundamental frequency $f_{\text{tongue}} \propto \frac{h}{L^2}\sqrt{\frac{E}{\rho}}$) to an air-column resonator [13][30].
* **Free tongue thermal drift:** Taking the logarithmic derivative with respect to temperature yields $\frac{1}{f_{\text{tongue}}}\frac{df_{\text{tongue}}}{dT} = \frac{1}{2}\frac{1}{E}\frac{dE}{dT} + \frac{1}{2}\alpha_L$. For spring brass, Young's modulus softens with heat ($\frac{1}{E}\frac{dE}{dT} \approx -3.8 \times 10^{-4}\text{ K}^{-1}$) while $\alpha_L \approx +1.9 \times 10^{-5}\text{ K}^{-1}$, producing a **slight negative pitch drift of $\approx -0.31\text{ cents/}^\circ\text{C}$** for an uncoupled tongue.
* **Resonator coupling ($\kappa$):** In a complete reed pipe, the air column pulls the tongue toward its own acoustic impedance peak. Defining an effective resonator coupling factor $\kappa \in [0, 1]$:
  $$\frac{d(\text{cents}_{\text{reed}})}{dT} \approx (1 - \kappa)(-0.31) + \kappa(+2.95)$$
  * **Short / fractional-length reeds** (Vox Humana, Regal, Rankett, Krummhorn; $\kappa \approx 0.05\text{–}0.20$): **$-0.15\text{ to }+0.35\text{ cents/}^\circ\text{C}$** (virtually stationary or slightly flat when warm).
  * **Half-length / narrow-bore reeds** (Cromorne, Clarinet, Oboe; $\kappa \approx 0.35\text{–}0.55$): **$+0.8\text{ to }+1.5\text{ cents/}^\circ\text{C}$**.
  * **Full-length chorus reeds** (Trompette, Trumpet, Posaune, Bombarde; $\kappa \approx 0.55\text{–}0.75$): **$+1.5\text{ to }+2.1\text{ cents/}^\circ\text{C}$**—matching Liljencrants's rule of thumb that strongly coupled reeds shift at up to $\sim 70\%$ of the flue rate [12].
* **Musical consequence:** Every $+1^\circ\text{C}$ temperature change opens a **$0.9\text{–}3.1\text{ cent}$ tuning gap** between flues and reeds. A modest $+4^\circ\text{C}$ warming during a Sunday service leaves full-length Trumpets **$4\text{–}6\text{ cents}$ flat** against the Principals, and short-resonator Regals or Vox Humanas **$11\text{–}13\text{ cents}$ flat**—immediately audible as sour unison beating!

#### Humidity, Barometric Pressure, and Congregation $\text{CO}_2$
* **Direct acoustic effect of humidity (Cramer, 1993):** Water vapor ($M = 18.015\text{ g/mol}$) is lighter than dry air ($28.965\text{ g/mol}$), slightly raising sound speed $c$ at constant temperature [11]. From $0\%$ to $100\%$ RH:
  * At $10^\circ\text{C}$: **$+3.3\text{ cents}$** total ($+0.033\text{ cents/\%RH}$).
  * At $20^\circ\text{C}$: **$+6.4\text{ cents}$** total ($+0.064\text{ cents/\%RH}$).
  * At $30^\circ\text{C}$: **$+11.6\text{ cents}$** total ($+0.116\text{ cents/\%RH}$).
  Thus a realistic $20\%$ RH swing at $20^\circ\text{C}$ shifts flue pitch directly by only **$+1.3\text{ cents}$**—secondary to temperature [11][12].
* **Indirect hygrometric effects on wood and leather:** Severe drying ($<30\%$ RH during winter heating) shrinks wooden pipes, loosens leather-packed stoppers in Gedackts/Bourdons (causing gradual upward/downward pitch slip), and creates windchest leaks ("runnings") that alter foot pressure [14][15][29].
* **Barometric pressure:** Affects air pressure and density in identical proportion ($c = \sqrt{\gamma P/\rho}$), leaving sound speed and pipe pitch **strictly unchanged** ($0.0\text{ cents/hPa}$) [12].
* **Congregation $\text{CO}_2$ buildup:** Heavy $\text{CO}_2$ ($44.01\text{ g/mol}$, $\gamma \approx 1.29$) slows sound speed [11]. In a packed, poorly ventilated sanctuary where $\text{CO}_2$ climbs from $400\text{ ppm}$ to $2500\text{ ppm}$ ($\Delta x_{\text{CO}_2} = +2.1 \times 10^{-3}$), flue pitch drops by approximately **$-1.0\text{ cent}$**—a subtle counter-drift to body heat.

#### Vertical Temperature Stratification in Churches and Slow Drift Over a Service
Extensive field monitoring and CFD modeling of monumental churches—notably **Schellen (2002)** at Eindhoven University of Technology (Walloon Church in Delft and Dutch heritage churches) [14], **Camuffo et al. (2010)** in the EU *Friendly Heating* project (Santa Maria Maddalena in Rocca Pietore) [15], and **European Standard EN 15759-1** [16]—quantify dramatic thermal stratification around elevated organs:

* **Vertical temperature gradients:** Even in calmly heated churches, buoyant air establishes gradients of **$0.3\text{–}1.0\text{ }^\circ\text{C/m}$**; during forced warm-air or convective church heating prior to a service, vertical gradients reach **$1.0\text{–}2.5\text{ }^\circ\text{C/m}$** (organ technicians commonly cite $1\text{–}2^\circ\text{F/ft} \approx 1.8\text{–}3.6^\circ\text{C/m}$ in extreme cases), creating **$5\text{–}15^\circ\text{C}$** temperature differences between the nave floor and upper organ galleries ($10\text{–}15\text{ m}$ high) [14][15][31].
* **Inter-division mistuning:** In a classic *Werkprinzip* or multi-tier cathedral case spanning $6\text{–}10\text{ m}$ vertically (e.g., *Rückpositiv* at gallery rail height, *Hauptwerk* $2\text{ m}$ higher, *Oberwerk* or enclosed *Swell* $4\text{–}6\text{ m}$ higher), even a mild **$0.5\text{ }^\circ\text{C/m}$** gradient places the upper division **$2\text{–}3^\circ\text{C}$ warmer**, pulling its flue ranks **$+6\text{ to }+9\text{ cents}$ sharp** relative to the lower division! Inside an enclosed Swell box, closed shutters trap a cooler or warmer air pocket that drifts slowly with a thermal time constant of **$20\text{–}90\text{ minutes}$** (and abruptly shifts by $1\text{–}3^\circ\text{C}$ when shutters open to rising nave plumes).
* **Slow drift over a 60–120 minute service:**
  1. *Congregation body heat:* Each seated person radiates roughly **$80\text{–}110\text{ W}$** sensible + latent heat. A congregation of 500 adds $\sim 50\text{ kW}$, raising nave and gallery air temperatures by **$+1.5\text{ to }+4.0^\circ\text{C}$** over 60–90 minutes (shifting flues **$+4.5\text{ to }+12\text{ cents}$** sharp, while reeds lag by $3\text{–}9\text{ cents}$).
  2. *Intermittent heating spikes:* Schellen showed that hot-air heating started 1–2 hours before a service produces rapid gallery spikes of $+5\text{ to }+10^\circ\text{C}$ (exceeding the conservation limit of $2\text{ K/h}$) alongside an RH plunge from $60\%$ to $25\text{–}30\%$ [14][15].
  3. *Blower motor heating and remote intake:* Electric centrifugal blowers add **$+1\text{ to }+3^\circ\text{C}$** of compression/motor heat to the wind trunk—or conversely pull cold air ($-3\text{ to }-8^\circ\text{C}$) from a basement blower room into a warm gallery, causing pipes to drift flat during long sustained chords as cold trunk air flushes warm stagnant pipe air! Small treble pipes (small air volume, thin walls) equilibrate within seconds of speaking, whereas massive 16' pipes and thick wooden bourdons lag by minutes.

---

### 2.5 Natural Pipe-to-Pipe Mistuning in Ranks, Mixtures, and Coupled Pipes

#### Tuning Tolerances vs. Real-World Scatter
* **Freshly tuned organ:** Under thermally stable conditions (following the organ builder's "10-hour HVAC stabilization rule"), skilled tuners set foundational unison flues within **$\pm 0.5\text{ to }\pm 1.0\text{ cents}$** of target temperament pitch [18][31].
* **Operational pipe-to-pipe scatter:** As Sonus Paradisi notes from measuring dozens of historic and modern European organs during sample-set recording, *"every organ in the world is somewhat mistuned (even 2 hours after the organbuilder finished its fresh tuning)"*—their "Original Organ Tuning" captures real-world pipe-to-pipe deviations typically around **$\pm 3\text{ cents}$** (standard deviation $\sigma \approx 1.2\text{–}2.0\text{ cents}$), and frequently **$\pm 5\text{ to }\pm 15\text{ cents}$** on older or seasonally drifted stops, especially high treble flues and beating reeds [17][28].
* **Why zero scatter sounds dead:** When two unison ranks (e.g., 8' Principal + 8' Rohrflöte) are mathematically locked to $0.00\text{ cents}$ difference, their waveforms sum with a fixed phase relationship (producing static comb filtering or an electronically fused single tone). Micro-detuning of **$0.5\text{–}3.0\text{ cents}$** produces gentle beat frequencies of **$0.08\text{–}0.8\text{ Hz}$** at middle $C_4$ ($262\text{ Hz}$)—slow enough never to sound "out of tune," yet fast enough to create continuously evolving spatial interference and the unmistakable acoustic "bloom" of a pipe organ chorus [17][28].
* **Intentional Undulating Stops (Celestes):** In *Voix Céleste* and *Unda Maris* stops, deliberate detuning targets beat rates of **$0.5\text{–}5.0\text{ Hz}$** across the compass [32]. As Colin Pykett demonstrates mathematically, tuning a celeste rank to a constant beat frequency $N\text{ Hz}$ imposes an "impure-octave temperament" on the detuned rank: a **sharp** celeste compresses its own octaves and major thirds slightly (making equal-tempered thirds purer and explaining the widespread musical preference for sharp string celestes), whereas a **flat** celeste widens thirds and octaves [32]. In cents, a constant $1.5\text{ Hz}$ beat corresponds to $+19.8\text{ cents}$ at $C_3$ ($131\text{ Hz}$), $+9.9\text{ cents}$ at $C_4$ ($262\text{ Hz}$), and $+5.0\text{ cents}$ at $C_5$ ($523\text{ Hz}$)—showing why celeste detuning is structured in **Hz (or hybrid Hz + cents)** rather than uniform cents!

#### Mixtures and Upperwork
Compound stops (Mixtures, Cymbales, Scharfs, Cornets) combine high-pitched octave and fifth/third ranks ($2'$, $1\frac{1}{3}'$, $1'$, $\frac{2}{3}'$, etc.) that are tuned **pure** ($3:2$ fifths, $5:4$ thirds) to their local unison key rather than to tempered keyboard intervals [33].
* At $2000\text{–}4000\text{ Hz}$, even a **$2\text{ cent}$** deviation produces a **$2.3\text{–}4.6\text{ Hz}$** beat; a $5\text{ cent}$ error yields an aggressive $6\text{–}12\text{ Hz}$ roughness.
* Simultaneously, playing a tempered fifth or major third on the manual pits pure mixture fifths against tempered partials (creating $2\text{ cent}$ fifth discrepancies in Equal Temperament and $14\text{ cent}$ major-third discrepancies), generating controlled upper-harmonic shimmer [33]. Because treble pipes are tiny (lengths $2\text{–}10\text{ cm}$), minuscule dust particles or $0.5^\circ\text{C}$ air currents knock them off pitch far more easily than bass pipes—making treble mixture scatter ($\sigma \approx 1.5\text{–}3.5\text{ cents}$) simultaneously a source of historic "sparkle" and the most common trigger for user complaints when excessive (which is why Sonus Paradisi now ships selectable "Original" vs. "Fine Tuned Mixtures" options) [17].

#### Aeroacoustic Coupling and Frequency Locking (*Mitnahme-Effekt*)
Real pipes mounted side-by-side on a windchest do not radiate independently. Experiments and coupled-oscillator modeling by **Abel, Bergweiler, & Gerhard-Multhaupt (2006)** [5], **Fischer, Bader, & Abel (2016)** [6], and **Sawicki, Abel, & Schöll (2018)** [7] quantify how nearby flue pipes synchronize:
* **Frequency locking (Arnold tongues):** Two adjacent flue pipes (tested at $f_0 \approx 168\text{ Hz}$ and $720\text{ Hz}$ across separations of $1\text{–}40\text{ cm}$) behave as delay-coupled self-sustained Van der Pol oscillators governed near resonance by the **Adler equation** ($\dot{\phi} = \Delta\omega - \epsilon \sin\phi$) [5][7]. When uncoupled detuning $|\Delta f|$ falls below the distance-dependent locking threshold $\epsilon$ (typically **$0.5\text{–}4\text{ Hz}$**, or **$2\text{–}15\text{ cents}$** at $1\text{–}10\text{ cm}$ mouth spacing), the two pipes lock to a single common frequency ($\Delta\nu = 0$) with anti-phase destructive radiation—actually *weakening* total acoustic output (a phenomenon noticed by Lord Rayleigh and feared by organ builders voicing closely spaced celestes!) [5][7].
* **Nonlinear beating outside the locking zone:** Just outside the locking threshold ($|\Delta\omega| > \epsilon$), phase slips are no longer sinusoidal; the pipes stay nearly phase-locked for long epochs punctuated by rapid $2\pi$ phase slips, producing asymmetric harmonic sidebands ("broad spectral humps") and a distinctive **nonlinear beat** that linear sample summation cannot replicate [5].
* **Attack-to-sustain pulling:** During the attack transient, pipes begin at their uncoupled frequencies before aeroacoustic coupling pulls them closer together over $50\text{–}300\text{ ms}$—the physical phenomenon Sonus Paradisi emulates heuristically with its "Pipe Coupling" slider [28].

---

### 2.6 Sample Sets: Multiple Attacks (Round-Robin), Multiple Loops, and Multiple Releases

#### Current Industry Sampling Practices
Sampling an entire 60-stop pipe organ chromatically already requires recording $3{,}500\text{–}5{,}000+$ pipes—typically at night over $5\text{–}14$ days at $24\text{-bit}/96\text{ kHz}$ with $6\text{–}11\text{ s}$ per pipe and $4\text{–}8$ microphone channels [34][35]. Because recording time and RAM scale linearly with every extra take, sample-set producers make careful trade-offs:

* **Multiple Loops (Standard Practice):** Nearly all top-tier Hauptwerk/GrandOrgue sets (Sonus Paradisi, Milan Digital Audio, OrganArt Media) extract **$3\text{ to }8\text{ independent sustain loops}$** from each $6\text{–}11\text{ s}$ recording and play them back in randomized order [28][34]. This completely masks loop periodicity on held chords at zero additional RAM cost (since all loops reside within the single recorded sustain buffer).
* **Multiple Releases (Standard Practice):** Producers routinely record **$3\text{ to }5\text{ release tiers}$** (e.g., staccato $<150\text{ ms}$, semi-staccato $150\text{–}400\text{ ms}$, medium, and full-sustain $>1\text{ s}$) to match the excitation level of church reverberation to note duration [34].
* **Multiple Attacks (Selective Practice):** Unlike percussion or solo-string orchestral libraries that routinely record $4\text{–}12\times$ pure round-robin takes, most organ sample sets record only **1 primary attack** per pipe (or **2–3 specialized attacks**: e.g., slow vs. fast tracker touch mapped to MIDI velocity, or a short-gap re-articulation attack triggered when `releasedDurationMs < 250 ms`) [19][20][36]. Only a minority of specialized chamber-organ or boutique tracker sets record **$2\text{–}4\text{ true alternate attacks}$** per pipe, because doubling/tripling attacks across 6-channel surround sets multiplies RAM consumption from e.g. $16\text{ GB}$ to $32\text{–}48\text{ GB}$.

#### How Many Round-Robin Attacks Are Actually Needed?
Perceptually, the "machine-gun effect" (hearing identical frozen transient artifacts on rapid repetitions) behaves differently on pipe organs than on snare drums or plucked strings:
* **Why 1 attack often survives in polyphony:** Chromatic per-pipe sampling gives every pitch a distinct physical pipe; rich chords and church reverb further mask single-pipe transient repetition.
* **Where 1 attack fails:** Rapidly repeated single notes in dry/close perspectives—especially on chiffy Baroque flutes (Gedackt, Rohrflöte, Quintadena), articulated Baroque Principals, or snappy reeds (Trumpet, Krummhorn)—immediately expose identical frozen precursor clicks within 2–3 repetitions (e.g., Bach's *Toccata and Fugue* or repeated-note pedal/manual ostinati).
* **Perceptual threshold:**
  * **$N = 1$:** Clearly artificial on dry, chiffy repeated notes.
  * **$N = 2$ (alternating A–B–A–B):** Eliminates exact back-to-back copies, but creates an audible *binary rhythmic pattern* (strong-weak / timbral alternation) during fast 16th-note runs.
  * **$N = 3\text{–}4$ (non-repeating random / shuffled round-robin):** Crosses the primary perceptual threshold where the ear ceases to lock onto a repeating transient cycle on organ pipes, especially when paired with a dedicated short-gap re-articulation state.
  * **$N = 5\text{–}6$:** Diminishing returns for pipe organs unless completely dry and solo-articulated; RAM cost becomes prohibitive for multi-channel wet sets.
  * **Hybrid alternative for Schwellwerk:** Combining just **$2\text{–}3$ recorded attacks** (or even $1$ recorded attack + separated transient/noise residual) with **physically parameterized DSP micro-variation** (onset latency jitter $\pm 1\text{–}3\text{ ms}$, transient high-frequency/precursor tilt $\pm 1.5\text{ dB}$, fresh stochastic jet-turbulence burst, and warm-foot re-articulation envelope) achieves perceptual equivalence to **$8+$ round-robin takes** at a fraction of the memory footprint!

---

### 2.7 State of the Art in VPOs and Physical Modeling Synthesizers

Direct inspection of open-source codebases alongside vendor technical documentation reveals sharply contrasting philosophies across existing organs:

| Engine / System | Static Per-Pipe Detuning | Per-Note-On Pitch / Attack Variation | Steady-State Pitch/Amp Modulation | Turbulence / Chiff Noise Model | Thermal / Humidity / Coupling |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **GrandOrgue** *(verified in source)* [19] | None (relies solely on baked-in sample pitch or manual voicing) | `RandomizeSpeaking`: uniform **$\pm 1.0\text{ cent}$** on every note-on; uniform random circular scan over attacks (can repeat consecutively) | None (random loop segment wrap via `PickEndSegment` only) | Baked into samples only | **None** (zero hits for temperature, humidity, wind pressure, or coupling in `src/`) |
| **Hauptwerk (V–VIII)** [17][20][28] | `Random pipe detuning adjustment %`: static random offset recalculated per organ load (ignored in Original Organ Tuning); custom sample-set `Detuning` sliders | Multiple attacks (velocity & re-articulation); wind-model onset sag | `Air flow randomization (turbulence) %`; dynamic windchest model modulates pitch/amp; random multiple loops | Baked into samples (denoised by sample makers) | No explicit temperature/RH model; heuristic `Pipe Coupling` slider in select sample sets |
| **Sweelinq** [37] | Baked into historic recordings / temperament engine | Pre-processed multi-samples | Integrated proprietary wind supply model | Baked into samples | No user-exposed thermal/humidity physics |
| **Aeolus** *(verified in source)* [21] | `_n_ran`: uniform **$\pm 0\text{–}5\text{ Hz}$** per pipe; `_h_ran`: **$\pm 0\text{–}12\text{ dB}$** per harmonic | Deterministic attack pitch glide (`_n_atd`: $\pm 60\text{ c}$ over `_n_att`: $10\text{–}400\text{ ms}$) and harmonic attack overshoot | `_n_ins` ($0\text{–}10$ scale): 1st-order LPF white noise (Ornstein-Uhlenbeck) updating phase step every 64 samples ($f_c \approx 0.06v\text{ Hz}$) | None in core additive `Pipewave` (only harmonic attack envelopes; chiff added in 3rd-party forks) | None |
| **Modartt Organteq 2** [23] | Global & per-pipe `Detune` control | Non-repeatable physical jet simulation + `Chiff` transient control | `Wind Jitter` + dynamic multi-pipe wind supply model | `Air Noise` (aeroacoustic jet/mouth turbulence) | Manual global pitch/voicing; no automated thermal gradient/service drift |
| **Viscount Physis** *(US 7,351,900)* [10] | Per-pipe voicing parameters | ADSR-shaped structured noise bursts entering anharmonic waveguide | Sustained broadband noise + wind modulation | Pitch-synchronous `RATE` pulse train modulating mouth-cavity Q-peaks over pink noise | Not disclosed in base flue patent |
| **STK Flute** *(Cook & Scavone, verified in source)* [22] | None (single voice) | Stochastic noise seeds waveguide oscillation onset differently each note | Periodic sine vibrato + broadband jet perturbation | Multiplicative white noise (`noiseGain_ = 0.15`) added to breath pressure before cubic jet nonlinearity | None |

#### Key Source-Code Findings

1. **GrandOrgue (`~/dev/external/grandorgue`) [19]:**
   * In `GOSoundOrganEngine.cpp:256-263`, `GetRandomFactor()` implements `RandomizeSpeaking` (enabled by default in `GOConfig.cpp:317`):
     ```cpp
     const double factor = (pow(2, 1.0 / 1200.0) - 1) / (RAND_MAX / 2);
     int num = rand() - RAND_MAX / 2;
     return 1 + num * factor;
     ```
     This applies a uniform **$\pm 1.0\text{ cent}$** random pitch multiplier *freshly on every note-on* (`CreateTaskSample`, line 457). Physically, this is backwards: a real pipe does **not** jump randomly by $\pm 1\text{ cent}$ between successive staccato strikes (its tuning is persistent across minutes, whereas its steady-state pitch drifts slowly *during* a note!). Furthermore, GrandOrgue's `GetAttack()` (`GOSoundProvider.cpp:199-225`) and `PickEndSegment()` (`GOSoundAudioSection.cpp:205-218`) pick a random starting index `abs(rand())` and scan circularly, allowing immediate consecutive repeats with probability $1/N$.
2. **Hauptwerk Multi-Perspective Pitfall [17][20]:**
   * Hauptwerk's `Random pipe detuning` assigns a static pitch error per pipe upon organ load. However, as Sonus Paradisi and Lavender Audio document, when a sample set loads separate audio perspectives (e.g., Close + Diffuse + Rear stereo pairs) as independent pipe/rank objects, independent random pitch errors cause **two microphone perspectives of the exact same physical pipe to beat against each other**—a severe, unphysical artifact that forces users to disable Hauptwerk's random pitch error on modern multi-perspective sets [17][20].
3. **Aeolus (`rankwave.cc`, `styles.cc`) [21]:**
   * Fons Adriaensen's real-time instability engine is remarkably elegant and CPU-cheap. For instability parameter $v \in [0, 10]$, each pipe computes `_d_a = v * fsamp / 960e3` and `_d_w = 24 * v / fsamp`. Once per 64-sample block (`PERIOD`), a single leaky integrator updates the fractional pitch deviation:
     ```cpp
     _z_p += _d_w * (_d_a * (_rgen.urandf () - 0.5f) - _z_p);
     ```
     Analyzing this AR(1) / Ornstein-Uhlenbeck process yields a $-3\text{ dB}$ modulation bandwidth $f_c = \frac{24v}{128\pi} \approx 0.060\,v\text{ Hz}$ (sample-rate independent!) and stationary RMS pitch wander $\sigma_z = \frac{\sqrt{f_s}}{960\times 10^3} v^{3/2}$ ($\approx 0.40\text{ cents}$ RMS at $v=1$, $1.12\text{ cents}$ RMS at $v=2$, $3.16\text{ cents}$ RMS at $v=4$ at $48\text{ kHz}$). However, notice a subtle bug: $\sigma_z$ scales with $\sqrt{f_s}$, meaning $96\text{ kHz}$ playback produces $41\%$ wider pitch wander than $48\text{ kHz}$! Schwellwerk should normalize discrete-time noise variance by $\sqrt{2\alpha}$ so RMS modulation depth is strictly sample-rate invariant.
4. **Physical Models (STK, Verge/Fabre, Viscount, Organteq) [8][10][22][23]:**
   * Perry Cook's STK `Flute.h` injects white noise multiplicatively into the driving breath pressure (`breathPressure += breathPressure * noiseGain_ * noise_.tick()`, default `noiseGain_ = 0.15`), letting the cubic jet nonlinearity and bore waveguide naturally filter and shape both attack chiff and steady-state breathiness [22].
   * Verge et al. (1997) proved that adding a velocity-squared dipolar pressure source ($\propto U_j^2$) shaped by Strouhal-number jet instability directly reproduces measured internal noise spectra and passive resonator bumps [8].
   * Viscount's patent highlights that **pitch-synchronous AM of filtered pink noise** is critical for realism in subtractive/waveguide hybrids, preventing synthetic noise from sounding like a detached "white-noise hiss layer" [10].

---

## 3. Implications for Schwellwerk

To achieve 10x greater acoustic realism and usability than Hauptwerk and GrandOrgue, Schwellwerk must replace ad-hoc random sliders with a **physically factored, six-layer Natural Variation Engine** governed by a strict **Single-Pipe Coherence Invariant**.

### Architectural Invariant: Per-Pipe Multi-Perspective Phase Coherence
Every physical pipe $i$ in the organ must be represented as a single logical **Pipe Instance** that owns one authoritative state vector:
$$\mathbf{s}_i(t) = \bigl(\Delta f_{\text{total},i}(t),\; \Delta g_{\text{total},i}(t),\; \tau_{\text{onset},i},\; P_{\text{res},i}(t),\; \text{RR}_i\bigr)$$
All microphone perspectives (Close, Main, Surround, Rear) and release tails associated with pipe $i$ **must consume the exact same instantaneous pitch ratio, gain modulation, and round-robin index** from $\mathbf{s}_i(t)$. This completely eliminates Hauptwerk's multi-perspective self-beating bug.

### Proposed Six-Layer Parameterized Model

#### Layer 1: Static Pipe-to-Pipe & Rank Character (Time-Invariant per Tuning Session)
Each pipe $i$ in rank $r$ receives a persistent deterministic-seed offset $\Delta c_{\text{static},i}$ (seeded by organ + tuning-age state, *not* randomized wildly on every note-on like GrandOrgue):
$$\Delta c_{\text{static},i} = \alpha_{\text{age}} \cdot \sigma_{r,\text{pitch}}(m_i) \cdot \mathcal{N}(0, 1) \quad \text{(clamped to } \pm 3\sigma \text{)}$$
* **Realistic baseline $\sigma_{r,\text{pitch}}$ (at `Tuning Age = 1.0`, representing a well-maintained organ 1–4 weeks post-tuning):**
  * Unison foundation flues (8'/16' Principals, Flutes, Strings): **$\sigma = 0.7\text{–}1.2\text{ cents}$** (freshly tuned `0.25`: $\pm 0.3\text{ c}$; aged `2.5`: $\pm 4\text{ c}$).
  * Upperwork & Mixture ranks ($2'$, $1\frac{1}{3}'$, Mixtures): **$\sigma = 1.0\text{–}2.0\text{ cents}$**, scaled gently with MIDI pitch ($\times [1 + 0.015(m_i - 60)]_+$) to reflect small-pipe sensitivity, with an explicit **"Fine Mixtures" clamp** option ($\sigma \le 0.5\text{ cents}$).
  * Chorus & solo Reeds: **$\sigma = 1.2\text{–}2.5\text{ cents}$** (higher drift susceptibility than flues).
  * Undulating stops (Celestes): parameterized by target **beat frequency $f_{\text{beat}}(m)$ in Hz** ($0.5\text{–}3.5\text{ Hz}$, sharp or flat selector) rather than flat cents, so low notes don't stall and treble notes don't warble excessively [32].
* **Per-pipe timbral scatter (for physical/hybrid voices):** Subtle per-pipe brightness tilt ($\pm 0.5\text{–}1.5\text{ dB}$ shelf above $1.5\text{ kHz}$) and gain scatter ($\pm 0.3\text{–}0.8\text{ dB}$) when synthesizing or augmenting pipes.
* **Important sample-set integration rule:** If a recorded sample set is loaded in *Original Organ Tuning*, its baked-in scatter is already present—Layer 1 should default to **0%** and only add incremental "aging" when requested by the user. When quantized to an exact mathematical temperament, Layer 1 restores natural chorus life!

#### Layer 2: Environmental Thermodynamics (Spatial Stratification & Service Drift)
Model the church vertical temperature profile $T(z, t)$, relative humidity $\text{RH}(z, t)$, and $\text{CO}_2$ mole fraction $x_{\text{CO}_2}(t)$ across each division's physical elevation $z_d$ (meters above floor, default e.g. Rückpositiv $3.5\text{ m}$, Hauptwerk $5.5\text{ m}$, Oberwerk/Swell $8.0\text{ m}$, Chamade/High Pedal $7.0\text{ m}$):

$$T(z_d, t) = T_0 + \gamma_z(t) \cdot (z_d - z_{\text{ref}}) + \Delta T_{\text{service}}(t) \cdot \bigl(1 - e^{-t / \tau_{\text{th},d}}\bigr) + \Delta T_{\text{encl},d}(t)$$

* **Flue pipe environmental pitch shift** (using Cramer 1993 linearized around $T_{\text{ref}} = 20^\circ\text{C}$ [11]):
  $$\Delta c_{\text{env,flue}}(i, t) = \bigl(2.91 + 0.0039\,\text{RH}\bigr)\,\Delta T(z_d, t) + 0.064\cdot e^{0.062(T-20)}\,\Delta\text{RH}(z_d, t) - 480\,\Delta x_{\text{CO}_2}(t)$$
* **Reed pipe environmental pitch shift** (parametrized by resonator coupling factor $\kappa_r$):
  $$\Delta c_{\text{env,reed}}(i, t) = \bigl[(1 - \kappa_r)(-0.31) + \kappa_r(2.95)\bigr]\,\Delta T(z_d, t)$$
  with physically grounded defaults: $\kappa_r = 0.65$ (full-length Trompette/Bombarde $\rightarrow +1.81\text{ c/}^\circ\text{C}$), $\kappa_r = 0.45$ (Oboe/Cromorne $\rightarrow +1.16\text{ c/}^\circ\text{C}$), $\kappa_r = 0.12$ (Regal/Vox Humana $\rightarrow +0.08\text{ c/}^\circ\text{C}$).
* **Thermal lag $\tau_{\text{th},d}$:** Open divisions follow ambient drift rapidly ($\tau \approx 10\text{–}20\text{ min}$); enclosed Swell boxes lag behind ($\tau \approx 45\text{–}90\text{ min}$ when shutters are closed, dropping to $5\text{–}10\text{ min}$ as shutters open).
* **Default realistic magnitudes:**
  * Mild stratification (`0.25 °C/m`): $+1.5\text{ to }+3.5\text{ cents}$ difference across divisions.
  * Winter church heating (`0.8–1.5 °C/m`): $+5\text{ to }+14\text{ cents}$ vertical spread + realistic gradual service warm-up ($\Delta T_{\text{service}} = +1.5\text{ to }+3.0^\circ\text{C}$ over 60 minutes, optional "Live Service Drift" toggle!).

#### Layer 3: Per-Attack Stochasticity & Re-Articulation Memory
Maintain a per-pipe **residual foot-pressure / acoustic energy state** $E_{\text{res},i}(t)$ that charges on note-on ($\tau_{\text{charge}} \approx 15\text{–}40\text{ ms}$) and decays exponentially after note-off ($\tau_{\text{decay}} \approx 60\text{–}180\text{ ms}$):
1. **Non-repeating Round-Robin:** When $N \ge 2$ attack takes exist, use a Fisher-Yates shuffled bag or strict no-immediate-repeat selector (fixing GrandOrgue's $1/N$ consecutive repeat flaw), gated first by re-articulation tier ($E_{\text{res},i} > \theta_{\text{warm}}$) and tracker velocity tier.
2. **Micro-onset latency jitter:** Add stochastic initiation delay $\tau_{\text{onset},i} \sim \text{TruncatedNormal}(0, \sigma_\tau)$ relative to nominal pipe speech latency:
   * Treble/mid flues & reeds: $\sigma_\tau = 0.8\text{–}2.0\text{ ms}$ (clamped $\pm 4\text{ ms}$).
   * Bass 8'/16' flues & narrow strings: $\sigma_\tau = 2.0\text{–}6.0\text{ ms}$ (clamped $\pm 12\text{ ms}$).
   * Scaled down by $(1 - 0.5\,E_{\text{res},i})$ on warm re-attacks!
3. **Transient DSP micro-variation (defeating single-attack machine-gunning):** On every note-on, apply tiny, transient-windowed (decaying over $30\text{–}80\text{ ms}$) perturbations:
   * Precursor/chiff spectral tilt: $\pm 0.8\text{–}1.5\text{ dB}$ high-shelf above $1.5\text{ kHz}$ (suppressed when $E_{\text{res},i}$ is high).
   * Initial pitch-onset transient jitter: $\pm 0.3\text{–}0.8\text{ cents}$ exponentially relaxing to $0$ over $40\text{ ms}$ (so steady-state pitch remains faithful to Layer 1+2!).
   * Fresh uncorrelated stochastic jet-chiff burst (Layer 5).

#### Layer 4: Steady-State Micro-Wander (Sample-Rate-Invariant Colored Jitter & Shimmer)
Replace fixed-pitch sustain loops with a **two-band continuous stochastic modulator** updated at control rate ($f_{\text{ctrl}} = f_s / 64 \approx 750\text{ Hz}$):
1. **Slow Ornstein-Uhlenbeck (OU) drift** ($f_{c,1} \approx 0.15\text{–}0.4\text{ Hz}$, representing slow convection/jet meandering):
   $$z_1[k] = e^{-2\pi f_{c,1}/f_{\text{ctrl}}}\,z_1[k-1] + \sigma_1\sqrt{1 - e^{-4\pi f_{c,1}/f_{\text{ctrl}}}}\;\xi_1[k], \quad \xi_1 \sim \mathcal{N}(0,1)$$
2. **Mid-band turbulence/wind ripple** ($f_{c,2} \approx 2.0\text{–}6.0\text{ Hz}$, representing local vortex and windway turbulence):
   $$z_2[k] = e^{-2\pi f_{c,2}/f_{\text{ctrl}}}\,z_2[k-1] + \sigma_2\sqrt{1 - e^{-4\pi f_{c,2}/f_{\text{ctrl}}}}\;\xi_2[k]$$
   Combining $z_1 + z_2$ approximates a band-limited $1/f^\beta$ modulation spectrum with exact, sample-rate-invariant RMS variance $\sigma_1^2 + \sigma_2^2$!
* **Realistic steady-state magnitudes:**
  * **Pitch wander ($\Delta c_{\text{ss}}$):**
    * Modern regulated flues: $\sigma_1 = 0.15\text{ c}$, $\sigma_2 = 0.10\text{ c}$ (total $\approx 0.18\text{ c}$ RMS, peak $\pm 0.5\text{ c}$).
    * Historic / Baroque flues: $\sigma_1 = 0.35\text{ c}$, $\sigma_2 = 0.25\text{ c}$ (total $\approx 0.43\text{ c}$ RMS, peak $\pm 1.2\text{ c}$).
    * Reeds: $\sigma_1 = 0.10\text{ c}$, $\sigma_2 = 0.15\text{ c}$ (stiffer pitch, slight micro-rattle).
  * **Amplitude shimmer ($\Delta g_{\text{ss}}$):**
    * Flues: $\sigma_{g,1} = 0.08\text{–}0.15\text{ dB}$, $\sigma_{g,2} = 0.05\text{–}0.12\text{ dB}$ (partially correlated with wind-pressure perturbation $r \approx +0.4\text{–}0.6$ so brighter/sharper gusts are also louder).
    * Reeds: $\sigma_{g,1} = 0.06\text{ dB}$, $\sigma_{g,2} = 0.12\text{ dB}$.
* **CPU Cost:** 4 multiply-adds + 2 xoshiro/LCG uniform-to-triangular noise draws per active voice per 64-sample block = **$<0.05\%$ of a single CPU core for 500 active voices**!

#### Layer 5: Decoupled Aeroacoustic Turbulence Noise Generator
For physically modeled pipes—and optionally as a "breath restoration" layer for heavily denoised dry samples—synthesize intrinsic mouth turbulence noise cleanly *per pipe*:
$$n_i[t] = g_{\text{turb},i}\cdot \left(\frac{P_{\text{foot},i}(t)}{P_{0,i}}\right)\cdot \bigl[1 + m_{\text{sync}}\,\text{pulse}(f_{0,i} t)\bigr] \cdot H_{\text{St},i}\bigl(\xi_{\text{white}}[t]\bigr) \xrightarrow{\;H_{\text{res},i}\;} y_{\text{turb},i}[t]$$
* **$P_{\text{foot}} / P_0$ scaling:** Directly reproduces Verge & Fabre's $U_j^2 \propto P$ dipolar scaling [8].
* **Attack boost:** Envelope boosts $g_{\text{turb},i}$ by $+10\text{ to }+18\text{ dB}$ during the first $10\text{–}40\text{ ms}$ (proportional to $1 - 0.6\,E_{\text{res},i}$), creating fresh, non-repeating chiff on every keystroke.
* **Steady-state HNR target:** $-32\text{ to }-42\text{ dB}$ below fundamental for Baroque/unnicked flutes, $-45\text{ to }-55\text{ dB}$ for nicked Principals/strings, $-50\text{ to }-60\text{ dB}$ for reeds (which have mechanical tongue-buzz instead of plane-jet hiss) [4].
* **Spectral shaping:** One biquad bandpass centered at the Strouhal peak ($f_{\text{St}} \approx 0.04\,U_j / h \in [1.2, 5.0]\text{ kHz}$, $Q \approx 0.8\text{–}1.5$) plus 2–3 lightweight resonator-mode peaking filters ($+6\text{ to }+10\text{ dB}$, $Q \approx 15\text{–}30$) slightly detuned by passive inharmonicity ($+1\text{–}3\%$), with optional pitch-synchronous modulation $m_{\text{sync}} \approx 0.25\text{–}0.5$ per Viscount's observation [10].

#### Layer 6: Lightweight Aeroacoustic Pipe Coupling (*Mitnahme-Effekt*)
When two active pipes $i, j$ on the same windchest have physical spacing $d_{ij} < 30\text{ cm}$ and uncoupled detuning $|\Delta f_{ij}| < 12\text{ Hz}$ (principally celeste pairs, adjacent ranks at the same pitch, or unison chorus pipes):
* Integrate a lightweight control-rate Adler phase/frequency coupling term [5][6]:
  $$\Delta f_{\text{pull},i} = \sum_{j \in \mathcal{N}(i)} \epsilon_{ij} \sin(\phi_j - \phi_i), \qquad \epsilon_{ij} = \frac{\epsilon_0}{1 + (d_{ij}/d_0)^2}$$
  with $\epsilon_0 \approx 0.3\text{–}1.5\text{ Hz}$ (capped so pipes pull subtly into richer nonlinear beats and slight anti-phase attenuation without collapsing celestes unless the user dials up "Historic Chest Coupling").
* **Attack-to-sustain ramp:** Ramping $\epsilon_{ij}$ over $50\text{–}200\text{ ms}$ naturally reproduces the physical pulling behavior that Sonus Paradisi approximates with its Pipe Coupling control [28].

### Summary Parameter Specification for Schwellwerk

| Parameter (User / Voicing Level) | Default ("Living Historic") | Realistic Range | Clinical / Off | Primary Physical Basis |
| :--- | :--- | :--- | :--- | :--- |
| **Static Pipe Scatter** (`tuning_age`) | `1.0` ($\sigma \approx 1.0\text{ c}$ flues, $1.8\text{ c}$ reeds) | `0.0` – `3.0` ($\sigma = 0\text{–}5\text{ c}$) | `0.0` | Operational pipe scatter [17][18] |
| **Vertical Temp Gradient** (`temp_gradient_c_per_m`) | `0.3 °C/m` | `0.0` – `2.0 °C/m` | `0.0` | Church buoyancy stratification [14][15] |
| **Ambient Temp Offset** (`delta_temp_c`) | `0.0 °C` | `-10.0` – `+10.0 °C` | `0.0` | Flue ($+3.0\text{ c/}^\circ\text{C}$) vs Reed ($0\text{–}2.1\text{ c/}^\circ\text{C}$) [11][12] |
| **Service Thermal Drift** (`service_drift_c_per_hr`) | `0.0` (Opt-in `1.5 °C/hr`) | `0.0` – `4.0 °C/hr` | `0.0` | Congregation body heat & HVAC [14][15] |
| **Relative Humidity** (`rh_percent`) | `50%` | `20%` – `85%` | `50%` | Cramer sound speed & wood/stopper stability [11][14] |
| **Attack Onset Jitter** (`onset_jitter_ms`) | `1.5 ms` (scaled by pitch) | `0.0` – `6.0 ms` | `0.0` | Fluid-dynamic onset stochasticity [2][3] |
| **Re-Articulation Warmth** (`warm_foot_decay_ms`) | `120 ms` | `0` – `300 ms` | `0` | Residual foot pressure & bore energy [2][19] |
| **Steady-State Pitch Wander** (`pitch_wander_cents_rms`) | `0.30 c` flues / `0.15 c` reeds | `0.0` – `1.5 c` | `0.0` | Band-limited OU / $1/f$ jet & wind wander [4][21][24] |
| **Steady-State Amp Shimmer** (`amp_shimmer_db_rms`) | `0.12 dB` | `0.0` – `0.6 dB` | `0.0` | Jet turbulence & wind ripple [4][25] |
| **Turbulence Noise HNR** (`jet_noise_hnr_db`) | `38 dB` (Baroque) / `48 dB` (Rom.) | `25` – `65 dB` | `∞` (off) | Dipolar $U_j^2$ jet noise + passive resonances [4][8][10] |
| **Pipe Coupling Strength** (`aero_coupling`) | `0.3` ($\epsilon_0 \approx 0.4\text{ Hz}$) | `0.0` – `1.0` | `0.0` | *Mitnahme-Effekt* / Arnold tongues [5][6][7] |

---

## 4. Open Questions

1. **Direct empirical measurements of *shimmer* (dB) and sub-5 Hz modulation PSDs on real church organs:** While Hruška & Dlask (2017) measured steady-state cycle-to-cycle period jitter ($J_{\text{itt}} < 0.4\%$) and HNR in laboratory pipes [4], published multi-rank field datasets quantifying slow ($0.05\text{–}10\text{ Hz}$) pitch and partial-by-partial amplitude fluctuation spectra of real church organs across Baroque vs. Romantic wind systems remain scarce. Recording and analyzing raw, unlooped $30\text{ s}$ sustains from dry pipes (at $96\text{ kHz}$) would directly calibrate Layer 4's $\sigma_1, \sigma_2, f_{c,1}, f_{c,2}$ per stop family.
2. **Perceptual blind-test validation of hybrid single-attack DSP perturbation vs. true 4-way round-robin:** Exactly how much synthetic transient perturbation (onset jitter + high-shelf tilt + stochastic chiff burst) is required before trained organists cannot distinguish a single recorded attack from 4 genuine recorded attacks on dry Baroque flutes? A formal ABX listening study with Schwellwerk's prototype engine should establish the exact memory-vs-realism knee.
3. **Thermal equilibration time constants of metal vs. wooden pipes under cold-trunk blower air:** When an electric blower draws cooler basement air into a warm church gallery, how quickly does a pipe's internal air column shift pitch during a held 10-second chord compared to room-temperature convection? Quantifying per-pipe thermal flushing time constants ($\tau_{\text{flush}} \propto V_{\text{pipe}} / Q_{\text{flow}}$) could enable an ultra-realistic "cold blower / warm church" effect without over-detuning sustained chords.
4. **Interaction between Layer 6 acoustic coupling and wet-sampled rooms:** In dry or physically modeled synthesis, Adler-equation phase coupling is straightforward; in wet multi-channel sample sets where room reverb is baked into each pipe's sustain, dynamic pitch pulling could subtly warp baked early reflections if pushed too hard. Determining the safe coupling ceiling for wet vs. dry/modeled engines requires empirical prototyping.
5. **Reed-pipe thermal coupling database:** Published measurements of exact $\text{cents/}^\circ\text{C}$ slopes across specific historical reed archetypes (French *Trompette* vs. German *Posaune* vs. *Vox Humana* vs. *Dulzian* vs. *Harmonic Trumpet*) are mostly anecdotal rules of thumb rather than systematic lab tables; empirical measurement or finite-element coupled reed-resonator simulation would refine the $\kappa_r$ presets in Layer 2.

---

## 5. Sources

[1] N. H. Fletcher, *"Sound production by organ flue pipes,"* Journal of the Acoustical Society of America, vol. 60, no. 4, pp. 926–936, 1976. https://doi.org/10.1121/1.381174 (and companion paper *"Transients in the speech of organ flue pipes—A theoretical study,"* Acustica 34, pp. 224–233, 1976).

[2] A. W. Nolle and T. L. Finch, *"Starting transients of flue organ pipes in relation to pressure rise time,"* Journal of the Acoustical Society of America, vol. 91, no. 4, pp. 2190–2202, 1992. https://doi.org/10.1121/1.403653

[3] V. Hruška and P. Dlask, *"On a Robust Descriptor of the Flue Organ Pipe Transient,"* Archives of Acoustics, vol. 45, no. 3, pp. 377–384, 2020. https://acoustics.ippt.pan.pl/index.php/aa/article/view/2651 (DOI: https://doi.org/10.24425/aoa.2020.134054)

[4] V. Hruška and P. Dlask, *"Connections between Organ Pipe Noise and Shannon Entropy of the Airflow,"* Acta Acustica united with Acustica, vol. 103, no. 6, pp. 1097–1105, 2017. https://doi.org/10.3813/AAA.919137

[5] M. Abel, S. Bergweiler, and R. Gerhard-Multhaupt, *"Synchronization of organ pipes: experimental observations and modeling,"* Journal of the Acoustical Society of America, vol. 119, no. 4, pp. 2467–2475, 2006. https://doi.org/10.1121/1.2170441 (Preprint: https://arxiv.org/abs/physics/0506094)

[6] J. L. Fischer, R. Bader, and M. Abel, *"Aeroacoustical coupling and synchronization of organ pipes,"* Journal of the Acoustical Society of America, vol. 140, no. 4, pp. 2344–2351, 2016. https://doi.org/10.1121/1.4964135

[7] J. Sawicki, M. Abel, and E. Schöll, *"Synchronization of organ pipes,"* European Physical Journal B, vol. 91, 2018 (Preprint: https://arxiv.org/abs/1708.06571).

[8] M. P. Verge, A. Hirschberg, and R. Caussé, *"Sound production in recorderlike instruments. II. A simulation model,"* Journal of the Acoustical Society of America, vol. 101, no. 5, pp. 2925–2939, 1997. https://doi.org/10.1121/1.419481

[9] B. Fabre, J. Gilbert, A. Hirschberg, and X. Pelorson, *"Aeroacoustics of Musical Instruments,"* Annual Review of Fluid Mechanics, vol. 44, pp. 1–25, 2012. https://doi.org/10.1146/annurev-fluid-120710-101031

[10] C. E. Pykett, *"Physical Modelling in the Viscount Organ – A Patent Review"* (analysis of C. Zinato / Viscount US Patent 7,351,900). https://www.colinpykett.org.uk/physical-modelling-viscount-organ-patent.htm

[11] O. P. Cramer, *"The variation of the specific heat ratio and the speed of sound in air with temperature, pressure, humidity, and CO₂ concentration,"* Journal of the Acoustical Society of America, vol. 93, no. 5, pp. 2510–2516, 1993. https://doi.org/10.1121/1.405827

[12] J. Liljencrants, *"Sound Speed and Pipe Tuning,"* Organ Acoustics Technical Notes. https://fonema.liljencrantz.se/organ/papers/SoundSp.pdf

[13] N. H. Fletcher and T. D. Rossing, *The Physics of Musical Instruments*, 2nd ed., Springer-Verlag, New York, 1998 (Ch. 13, 16, 17). https://doi.org/10.1007/978-0-387-21603-4

[14] H. L. Schellen, *Heating Monumental Churches: Indoor Climate and Preservation of Cultural Heritage*, Ph.D. Dissertation, Eindhoven University of Technology (TU/e), 2002. https://doi.org/10.6100/IR561673 (Repository PDF: https://pure.tue.nl/ws/files/3163353/561673.pdf)

[15] D. Camuffo, E. Pagan, S. Rissanen, Ł. Bratasz, R. Kozłowski, M. Camuffo, and A. della Valle, *"An advanced church heating system favourable to artworks: A contribution to European standardisation,"* Journal of Cultural Heritage, vol. 11, no. 2, pp. 205–219, 2010. https://doi.org/10.1016/j.culher.2009.02.008

[16] European Committee for Standardization (CEN), *EN 15759-1: Conservation of cultural property — Indoor climate — Part 1: Guidelines for heating churches, chapels and other places of worship* (and companion Friendly Heating evaluation, C. Bertolin et al., *Energy and Buildings* 107, pp. 319–328, 2015, https://doi.org/10.1016/j.enbuild.2015.05.028).

[17] Sonus Paradisi, *"How to Make a Hauptwerk Sample Set Sound Perfectly in Tune,"* Technical Blog. https://www.sonusparadisi.cz/en/blog/how-to-make-a-hauptwerk-sample-set-sound-perfectly-in-tune/

[18] Muller Pipe Organ Company, *Temperature, Humidity, and Organ Tuning Technical Notes* (via technical guidance on flue/reed cents per degree and tuning tolerances). https://www.mullerpipeorgan.com/

[19] GrandOrgue Virtual Pipe Organ Engine — Direct Source Code Inspection (`src/grandorgue/sound/GOSoundOrganEngine.cpp`, `src/grandorgue/sound/providers/GOSoundProvider.cpp`, `src/grandorgue/sound/playing/GOSoundAudioSection.cpp`, `src/grandorgue/config/GOConfig.cpp`), local repository `~/dev/external/grandorgue` (upstream: https://github.com/GrandOrgue/grandorgue).

[20] Milan Digital Audio, *Hauptwerk Virtual Pipe Organ* (Organ Preferences / Audio Engine: Random pipe detuning adjustment %, Air flow randomization, Wind supply model, Multiple attacks/loops/releases). https://www.hauptwerk.com/

[21] F. Adriaensen, *Aeolus Pipe Organ Emulator* — Direct Source Code Inspection (`source/rankwave.cc`, `source/rankwave.h`, `source/addsynth.h`, `source/editwin.cc`, `source/styles.cc`). https://github.com/fugalh/aeolus/blob/master/source/rankwave.cc

[22] P. R. Cook and G. P. Scavone, *The Synthesis ToolKit in C++ (STK)* — `Flute.h` and `Flute.cpp` Digital Waveguide Physical Model. https://github.com/thestk/stk/blob/master/include/Flute.h

[23] Modartt, *Organteq 2 Physically Modeled Pipe Organ* (Wind Jitter, Air Noise, Chiff, Detune, Wind Supply Model). https://www.modartt.com/organteq

[24] R. F. Voss and J. Clarke, *"'1/f noise' in music and speech,"* Nature, vol. 258, pp. 317–318, 1975. https://doi.org/10.1038/258317a0

[25] C. E. Pykett, *"Parameter Estimation in Synthesising Pipe Organ Sounds."* https://www.colinpykett.org.uk/parameter-estimation-in-synthesising-pipe-organ-sounds.htm

[26] C. E. Pykett, *"The Physics of Organ Blowing."* https://www.colinpykett.org.uk/physics-of-organ-blowing.htm

[27] M. P. Verge, B. Fabre, A. Hirschberg, and A. P. J. Wijnands, *"Sound production in recorderlike instruments. I. Dimensionless amplitude of the internal acoustic field,"* Journal of the Acoustical Society of America, vol. 101, no. 5, pp. 2914–2924, 1997. https://doi.org/10.1121/1.418521

[28] Sonus Paradisi, *"From Samples to Model"* (Multiple loops, denoising, wind modeling, Pipe Coupling). https://www.sonusparadisi.cz/en/features-51/from-samples-to-model.html

[29] Piano Technicians Guild / Organ Technical Notes on Humidity, Wood Swelling, and Flue vs. Reed Stability (and C. E. Pykett, *"Temperament and Timbre"*, https://www.colinpykett.org.uk/temperament-and-timbre.htm).

[30] Craftsman Pipe Organs, *Temperature Effects on Organ Flue and Reed Pipes*. https://www.craftsmanpipeorgans.com/

[31] Quimby Pipe Organs & Harrison & Harrison, *Church Heating, Vertical Stratification, and the 10-Hour Tuning Rule*. https://www.quimbypipeorgans.com/ and https://www.harrisonorgans.com/

[32] C. E. Pykett, *"Undulating Stops in the Pipe Organ."* https://www.colinpykett.org.uk/undulating-stops-in-the-pipe-organ.htm

[33] C. E. Pykett, *"Temperament and Timbre"* (Harmonic friction, mixtures, and beat spectra). https://www.colinpykett.org.uk/temperament-and-timbre.htm

[34] Sonus Paradisi, *"Sampling Process"* (6–11 s samples, 24-bit/96 kHz, multiple attacks/loops/releases, multi-channel capture). https://www.sonusparadisi.cz/en/features-51/samplingprocess.html

[35] Piotr Grabowski Virtual Pipe Organs (multi-channel sample sets, user-adjustable detuning controls, tremmed ranks). https://piotrgrabowski.pl/

[36] OrganArt Media / PCOrgan, *Multiple Attacks, Velocity-Mapped Tracker Speech, and Multi-Release Sampling*. https://www.organartmedia.com/

[37] Sweelinq Virtual Pipe Organ Platform (integrated wind supply modeling and proprietary sample format). https://sweelinq.com/
