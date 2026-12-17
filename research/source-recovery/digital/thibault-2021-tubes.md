# Thibault (2021) Inria / OpenWIND Audit — Passive Time-Domain Viscothermal Tube Modeling

## Bibliographic & Archival Verification

- **Work:** Alexis Thibault, *Wind Instrument Sound Synthesis through Physical Modeling*, Master's Thesis (M2 Mathématiques de la Modélisation, École Normale Supérieure Paris / Sorbonne Université; internship at Équipe Magique3D, INRIA Bordeaux–Sud-Ouest, April–August 2019; supervisor Juliette Chabassier).
- **Persistent identifier:** HAL `hal-03230082v2`, `https://inria.hal.science/hal-03230082v2` (submitted 21 May 2021).
- **Local verified archive:** `~/Downloads/Schwellwerk/sources/Thibault-2021-Inria-Wind-Instrument-Physical-Modeling.pdf` (`1,868,184` bytes, 62 PDF pages; SHA-256 `4ca95a259fbb89b9605f1d376e1b2f94a888be75efbe3052033fad1b15e9d9f0`).
- **Page-number mapping:** Printed page `p` corresponds to PDF page `p + 2` (HAL cover = PDF p. 1; title page = PDF p. 2; printed pp. 1–60 = PDF pp. 3–62). Citations below give printed page numbers (`p. X`).
- **Scope note:** This is a **mathematical modeling and numerical-analysis report** (part of the Python **OpenWIND** toolbox). All quantitative results are **analytical proofs and numerical convergence/energy benchmarks** — Thibault explicitly notes (p. 55) that **no experimental validation against real instruments** is included in this document.

---

## 1. Passive Time-Domain Viscothermal Tube Formulation (§1.1–1.2, pp. 6–27)

Thibault models 1D plane-wave acoustic propagation in an axisymmetric variable-cross-section duct `S(x) = π R(x)²` with spatially varying `ρ(x), c(x)` (allowing temperature gradients, p. 7) in mixed variational form for pressure `p ∈ H¹(Ω)` and volume flow `v ∈ L²(Ω)` coupled via boundary outward flows `λ^{(±)} = v(Ω^{(±)}) · n^{(±)}`.

### 1.1 Universal Nondimensionalized Viscothermal Foster Approximation (§1.2.1–1.2.3, pp. 14–21)

Starting from the exact frequency-domain Zwikker–Kosten / Kirchhoff Bessel-function immittances (Eqs. 1.36–1.41, p. 15):
$$Z = Z_l + Z_v = \frac{\rho}{S}j\omega + \frac{\rho}{S}\frac{j\omega F_v}{1 - F_v}, \qquad Y = Y_l + Y_\theta = \frac{S}{\rho c^2}j\omega + \frac{S}{\rho c^2}(\gamma - 1)j\omega F_\theta$$
with `F_{v,θ}(ω) = φ(R√(-jω/(c ℓ_{v,θ})))` and `φ(α) = 2 J₁(α)/(α J₀(α))`, Thibault's key contribution over Bilbao & Harrison (2016) [8] is introducing local characteristic times `τ_v(x) = R(x)²/(c ℓ_v)` and `τ_θ(x) = R(x)²/(c ℓ_θ)` (Eq. 1.42) so both viscous and thermal losses reduce to **one universal dimensionless function** (Eqs. 1.43–1.46, pp. 15–16):
$$G(\zeta) = \frac{j\zeta\,\varphi(\sqrt{-j\zeta})}{1 - \varphi(\sqrt{-j\zeta})}, \qquad Z_v = \frac{\rho}{S\tau_v}G(\tau_v \omega), \qquad Y_\theta = \frac{S}{\rho c^2}\left(\frac{1}{\gamma - 1} + \frac{1}{\tilde{Y}_\theta}\right)^{-1}$$
where `G(ζ) → 8` as `ζ → 0` and `G(ζ) ~ √(2ζ)` as `ζ → ∞` (p. 16).

`G(ζ)` is approximated **once and for all** (independent of pipe radius `R(x)`!) by a **passive Foster network** of `N` first-order RL/RC high-pass branches plus DC term `a₀ = 8` (Eqs. 1.47–1.51, pp. 16–18; Fig. 1.5, p. 18):
$$G^N(\zeta) = a_0 + \sum_{i=1}^{N} \frac{a_i j\zeta}{b_i j\zeta + 1}, \qquad a_i > 0,\; b_i > 0 \text{ (guarantees passivity)}.$$

- **Universal optimized constants (Table 1.1, p. 20):** Fitted across `M = 100` log-spaced points in `ζ ∈ [2, 9 × 10⁷]` covering radii `0.5 mm – 100 mm` and frequencies `20 Hz – 20 kHz` (covers virtually every organ pipe from tiny mixture treble to 8′/16′ Principal, though 16′–32′ bass pipes with `R > 100 mm` push slightly past `ζ = 9 × 10⁷` at `20 kHz` — trivial to extend).
- **Fractional approximation error `|G^N - G| / |G|` across 8 decades `ζ ∈ [1, 10⁸]` (Fig. 1.4, p. 17):**
  - `N = 2`: `~30–50%` peak error (too coarse across 8 decades).
  - `N = 4`: `~10–20%` peak error across all 8 decades.
  - `N = 8`: **`~2%`** across `[1, 10⁸]`.
  - `N = 16`: **`~0.2–0.3%`** across `[1, 10⁸]`.
  - *(Engineering note for organ pipes: a single organ pipe of fixed bore radius `R` only spans ~3 decades of `ζ` over `20 Hz – 20 kHz`, not 8 decades. Re-optimizing `(a_i, b_i)` for a 3-decade band lets `N = 3–4` achieve `< 1%` error, cutting state memory and FLOPs in half compared to the 8-decade universal table.)*

### 1.2 Local Time-Domain ODEs & Spatial/Temporal Discretization (§1.2.3–1.2.5, pp. 19–24)

Eliminating non-energy-storing variables gives purely **local** (spatially uncoupled) auxiliary ODEs coupled to the 1D wave PDE (Eqs. 1.62–1.63, p. 20):
- Velocity states: `v` plus `N` viscous auxiliary flows `v_{i,L}` (`L_i ∂_t v_{i,L} + R_i(v_{i,L} - v) = 0`), with `R₀ = (πμ/S²)a₀`, `L_i = (ρ/S)a_i`, `R_i = (πμ/S²)(a_i/b_i)` (Eqs. 1.58–1.59, p. 19).
- Pressure states: `p` plus `N + 1` thermal auxiliary pressures `p₀, p_{i,C}` (`C₀ ∂_t p₀ + G₀(p₀ - p) + ∑ G_i(p_{i,C} + p₀ - p) = 0`, `C_i ∂_t p_{i,C} + G_i(p_{i,C} + p₀ - p) = 0`), with `C₀ = S(γ-1)/(ρc²)`, `G₀ = πκ(γ-1)/(ρ²c²C_P) a₀`, `C_i = C₀ a_i`, `G_i = G₀ (a_i/(a₀ b_i))` (Eqs. 1.60–1.61).

**Space discretization (§1.1.3 & §1.2.4, pp. 10–11, 21–24):**
- 1D **Spectral Finite Elements** (Lagrange polynomials of arbitrary order `p_ord` on **Gauss–Lobatto** nodes):
  - `P, P₀, P_i ∈ V_h` (`H¹`-conforming, shared element boundary DOFs, dimension `n_{H1}`).
  - `V, V_i ∈ W_h` (`L²`-discontinuous, duplicated element boundary DOFs, dimension `n_{L2}`).
- **Gauss–Lobatto quadrature performs exact mass lumping without consistency loss** (p. 10, 23): **`M^{L2}`, `M^{H1}`, `R₀`, `R_i`, `L_i`, `C₀`, `C_i`, `G₀`, `G_i` are ALL strictly DIAGONAL matrices**, while the discrete gradient `B` is **block-diagonal per element** (`B_{kl} = 0` across different elements, p. 23).

**Time discretization (§1.1.4 & §1.2.5, pp. 11–13, 24):**
- Staggered leap-frog (`P, P₀, P_i` at `n`; `V, V_i` at `n + 1/2`) using discrete difference `δ` and midpoint average `μ` (Eq. 1.20, p. 11; Eq. 1.76, p. 24).
- Although Eq. (1.76) is written implicitly in `(V, V_i)` and `(P, P₀, P_i)`, **every circuit matrix is diagonal**, so a node-wise **Schur complement makes the update 100% explicit per spatial node** with no global linear solve (p. 24).

### 1.3 Modular Boundary Conditions & Couplers (Ch. 2, pp. 28–41)

All sub-elements communicate **strictly through scalar boundary flows `λ^{n+1/2}` and endpoint pressures `E^* μP^{n+1/2}`** using the explicit no-flow relation `E^* μP^{n+1/2} = p^{n+1/2}_{no flow} - (Δt / (2 m_end)) λ^{n+1/2}` (Eq. 2.2, p. 30):

1. **Radiation impedance (§2.1.3–2.1.4, pp. 30–33):** Padé rational approximation `Z_R = Z^+ jω / (α + jωβ)` (Eq. 2.6), discretized via 1 scalar state `ζ` (Eq. 2.15). Explicit Schur update takes **4 multiplications + 2 additions** (p. 33). Crucially, `α` does not enter stored energy and `β ≥ 0` enters only dissipation, so **`α(t), β(t)` can vary continuously in time (e.g., opening/closing tone holes or shade/tuning flaps) with zero risk to stability** (§2.1.4, p. 33).
2. **Three-way pipe junction (§2.2, pp. 33–36):** Refined Kirchhoff flow conservation + symmetric `2 × 2` acoustic-mass matrix `M_J = [[m₁₁, m₁₂], [m₁₂, m₂₂]]` (Eqs. 2.19–2.21). Explicit `2 × 2` Schur solve per step (p. 36).
3. **Single-DOF reed model (§2.3, pp. 36–41):** Linear reed oscillator (`ÿ + g ẏ + ω₀²(y - y₀) = -S_r Δp / m_r`, setting mechanical contact nonlinearity **`ω₁ = 0`**, p. 41) coupled to Bernoulli orifice flow `w(y)^+ √(2|Δp|/ρ) sign(Δp)`. Reduces via Schur complement to a **single scalar quadratic equation in `√|Δp|` solved in closed form** (Eq. 2.43, p. 41 — zero Newton iterations).

---

## 2. Numerical Stability & Energy Conservation Guarantees

Every component satisfies an exact discrete energy balance `δE + Q = W_boundary` with `Q ≥ 0` (passivity), so arbitrary networks of pipes, junctions, radiators, and reeds are provably `L²`-stable provided the discrete energy quadratic form is positive definite:

| Component | Stored energy `E^n` | Dissipation `Q^{n+1/2} ≥ 0` | Exact stability condition | Citation |
|---|---|---|---|---|
| **Lossless pipe** | `½‖P^n‖²_{M^{H1}_Δt} + ½‖μV^n‖²_{M^{L2}}` | `0` | **`Δt < 2 / √ρ((M^{H1})⁻¹ B^* (M^{L2})⁻¹ B)`** | Eqs. 1.30–1.32, p. 13 |
| **Viscothermal pipe** | `E^n_{P+V} + e^n_Δ + E^n_{therm} + μE^n_{visc}` (all auxiliary terms `≥ 0` for `a_i, b_i > 0`) | `Q_{therm} + μQ_{visc} ≥ 0` | **EXACTLY THE SAME CFL CONDITION as lossless pipe!** Viscothermal stiffness does **not** shrink `Δt`. | Eqs. 1.86–1.90, pp. 26–27 |
| **Radiation (Padé)** | `½ Z^+ (ζ^n)²` | `(β/Z^+)(E^* μP)² ≥ 0` | **Unconditionally stable** for any `α(t) ∈ ℝ`, `β(t) ≥ 0` (even time-varying!) | Eqs. 2.17–2.18, §2.1.4, pp. 32–33 |
| **3-way junction** | `½ γ^* M_J γ` | `0` (conservative) | `M_J ≻ 0` (`m₁₁, m₂₂ > 0` and `m₁₂² < m₁₁ m₂₂`); note standard frequency-domain negative series masses fail this! (p. 34, 55) | Eqs. 2.22–2.23, p. 34 |
| **Linear reed (`ω₁ = 0`)** | `½ m_r ω₀² (ȳ - y₀)² + ½ m_r(1 - Δt²ω₀²/4)(z^n)²` | `m_r g z̄² + w(y)^+ √(2/ρ) |Δp|^{3/2} ≥ 0` | **`Δt < 2 / ω₀`** (explicit; `θ`-scheme could make it unconditional, p. 40) | Eqs. 2.37–2.39, pp. 39–40 |

### Verified Numerical Benchmarks (Ch. 3, pp. 42–54)

- **Convergence order (§3.2, Figs. 3.2–3.6, pp. 43–49):** Global `O(Δt²)` (`2nd-order`) convergence in `L²` and pointwise mouth pressure for lossless cylinder, radiating cylinder, 1-hole junction, viscothermal pipe, and full 25-pipe / 12-hole / 13-radiator baroque bassoon (at the CFL limit `α = 1`, bassoon impulse-response pointwise error is already **`1.3 × 10⁻⁵`**, p. 44). *Exception:* the coupled reed scheme converges at **order `< 2`** (Fig. 3.5, p. 44, 48), attributed to non-smoothness at `y = 0` (`y^+` clamp).
- **Numerical energy error (§3.3, Figs. 3.7–3.10, pp. 44–45, 50–53):**
  - 1-hole lossless cylinder: relative energy variation quantized by IEEE-754 floating-point rounding at **`±4 × 10⁻¹⁰`** (Fig. 3.7b–c, p. 50).
  - 1-hole viscothermal cylinder: relative energy variation **`±4 × 10⁻¹⁰`** with a slight oscillatory bias (Fig. 3.8b–c, p. 51); notably, **viscothermal dissipation accounts for `> 5×` more energy loss than acoustic radiation** in the `R = 8 mm` cylinder (Fig. 3.8 caption, p. 51).

---

## 3. Computational Complexity per Sample & Real-Time Feasibility in Rust

### Exact Per-Step Arithmetic & State Count (Derived from §1.2.4–1.2.5, pp. 23–24)

For a single pipe discretized into `N_e` spectral elements of polynomial order `p_ord` with `N` Foster viscothermal branches:
- **DOFs:** `n_{L2} = N_e (p_ord + 1)`, `n_{H1} = N_e p_ord + 1`.
- **Total scalar state variables (p. 24):** `(N + 1) n_{L2} + (N + 2) n_{H1}` (e.g., for `N = 4`, `5 n_{L2} + 6 n_{H1}` floats).
- **Per-substep operations (explicit via diagonal Schur complement):**
  1. Spatial gradient matvecs `B P` and `B^* V`: `2 N_e (p_ord + 1)²` FMAs (block-diagonal per element).
  2. Local viscous Foster updates (`V, V₁..V_N` at each `L²` node): `~4 N + 4` FLOPs per `L²` node.
  3. Local thermal Foster updates (`P, P₀, P₁..P_N` at each `H¹` node): `~6 N + 10` FLOPs per `H¹` node.
  4. Radiation end (p. 33): `4` muls + `2` adds. 3-way junction (p. 36): `~10` FLOPs. Reed (`ω₁ = 0`, p. 41): `1 sqrt` + `~15` FLOPs.
  - **Total per pipe per time step:** `O(N_e (p_ord + 1)² + N (n_{L2} + n_{H1}))` — strictly **linear in pipe length and Foster order `N`**, with **zero matrix factorization per step** and trivial per-pipe parallelism (§3.1, p. 42).

### The Real-Time Bottleneck: CFL Time-Step Oversampling

- **OpenWIND Python benchmark (§3.4, p. 45; Fig. 3.6, p. 49):** A full baroque bassoon (`25` lossy pipes, `12` junctions, `13` radiators, `h ≤ 5 mm`, `p_ord = 4`) ran in **~6 minutes for 1 second of sound** on a laptop (`~360×` slower than real time in Python).
- **Why `Δt` is tight:** On Gauss–Lobatto grids, node spacing clusters near element boundaries as `Δx_min ~ h / p_ord²`, so `Δt_max ~ C h / (c p_ord²)`. For the bassoon (`h = 5 mm`, `p_ord = 4`), `Δx_min ≈ 0.3 mm ⇒ f_sim ~ 0.5–1 MHz` (`10×–20×` oversampling over `48 kHz`), dominated by the shortest tone-hole segment (p. 14 remark).
- **Organ-pipe estimate in compiled SIMD Rust (`f32x8` / `f64x4`):**
  - Organ pipes lack tiny `3 mm` woodwind tone holes (only open/stopped bore + optional chimney/conical taper), so low-order elements (`p_ord = 1` or `2`) with `Δx ≈ 3.5–4 mm` resolve `20 kHz` cleanly at `f_sim = 96 kHz` (`2×` audio rate, `Δt ≈ 10.4 µs`, `c Δt ≈ 3.6 mm`).
  - **Short treble pipe** (e.g., 2′ `c'''`, `L = 160 mm`, `~45` DOFs, `N = 4` band-optimized Foster branches, `96 kHz`): `~45 × 40 ≈ 1,800` FLOPs/substep = `~3,600` FLOPs per `48 kHz` sample = **`~0.17 GFLOP/s` per pipe** (dozens of simultaneous pipes easily fit on one core with SIMD).
  - **Long 8′ pipe** (`L = 2.4 m`, `~600` DOFs, `N = 4`, `96 kHz`): `~24,000` FLOPs/substep = `~48,000` FLOPs per `48 kHz` sample = **`~2.3 GFLOP/s` per pipe** (`~2–6` pipes per core in SIMD, or ~20–40 pipes across 8 cores — **10×–50× too expensive for 500–2000 simultaneous tutti organ pipes**, though quite viable for **offline synthesis / sample-impulse precomputation** or **selective solo/hybrid reed voices**).
  - *(Note: `f32` vs `f64` precision needs checking for long pipes with tiny `b_i ~ 10⁻⁸` in Table 1.1; `f64` or band-limited `N = 3–4` avoids denormals/cancellation.)*

---

## 4. Assessment for Future Hybrid / Physical Organ-Pipe Synthesis in Rust

### What Transfers Directly as High-Value Building Blocks
1. **Universal passive viscothermal Foster formulation (Eqs. 1.50–1.63, Table 1.1):** Clean, modular, provably passive time-domain bore losses for arbitrary cylindrical, conical (*Spitzflöte*, *Gemshorn*, *Trompette* resonators), or stepped (*Rohrflöte* chimney!) organ pipe geometries — with **no CFL penalty** over lossless FDTD/FEM.
2. **Modular `λ^{n+1/2}` port architecture (§3.1, Eq. 2.2):** Every pipe, junction, radiation port, and exciter is decoupled via scalar `(p_no_flow, m_end, λ)` ports. Maps idiomatically to Rust traits (`AcousticElement`) and lock-free multi-core/SIMD pipe parallelism.
3. **Time-varying unconditionally passive Padé radiation (§2.1.3–2.1.4):** Only `4` muls + `2` adds per open end, stably supporting dynamic tuning sleeves, shading, or variable chimney/stopper damping.
4. **Offline reference generator & hybrid-model calibrator:** Even where real-time tutti polyphony (500+ pipes) favors waveguides, modal banks, or hybrid sample-plus-DSP engines, a Rust port of Thibault's 1D spectral-FE viscothermal tube is **orders of magnitude faster than 2D/3D CFD** (milliseconds–seconds per pipe instead of Fischer's 60 days!) and provides an exact, energy-conserving bore-impedance and impulse-response oracle.

### Critical Gaps Missing from Thibault (2021) for Organ Pipes
1. **No flue / labium jet-drive model:** Thibault explicitly defers hydrodynamic jet excitation (*"Adapting hydrodynamic jet models, especially the 'jet-drive' model [12] to be able to simulate flute-like instruments. This model poses some problems in the time domain"*, p. 55). Thus Thibault **cannot** directly synthesize organ flue pipes (*Principals, Flutes, Gedackts, Strings*) without adding a separate stable time-domain jet-drive + vortex-shedding mouth model.
2. **No beating-reed shallot contact (`ω₁ = 0`):** Organ lingual pipes (*Trompette, Posaune, Oboe, Vox Humana*) rely on **beating reeds** (*aufschlagende Zungen*) curling against a curved shallot. Thibault's explicit closed-form solver (Eq. 2.43, p. 41) requires `ω₁ = 0` (non-beating linear stiffness); adding mechanical contact nonlinearity forces an **implicit iterative nonlinear solver** at every time step (p. 41 remark), and even the linear reed showed sub-second-order convergence (Fig. 3.5, p. 44).
3. **1D plane-wave limit & no flare/mouth multi-mode physics:** Plane-wave assumptions degrade in wide-flared brass/organ reed bells (e.g., *Trompette en chamade*, *Tuba*) and near flue mouths (p. 55).
4. **No wind-boot cavity, windchest pressure coupling, or pipe-to-pipe radiation coupling:** Only single-pipe bell pressure is read out (§3.4, p. 45).
5. **No real-instrument acoustic validation:** All Chapter 3 tests are numerical convergence / energy self-checks; tuning accuracy, overblowing thresholds, and timbral realism against measured organ pipes remain unverified here.
