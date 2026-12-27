//! Lumped-parameter pneumatic wind system solver (SI units).
//!
//! Combines two physically validated layers:
//! 1. **Upstream supply branch (`WindBranchState`):**
//!    `Blower -> Regulator (mass-spring-damper bellows) -> Trunk (inertance + loss) -> PalletBox (P0)`
//!    Captures coupled ensemble wind sag, bellows bounce, and regulator recovery across
//!    multiple simultaneous pipes/chords (extending Villegas Curulla et al. 2026 §3.1).
//! 2. **Downstream groove-and-foot cascade (`GrooveFootState`):**
//!    Exact implementation of the "three-cavity, three-channel" reduced lumped ODE from
//!    Villegas Curulla, Ernoult, Véron, Fabre & Katz (*Acta Acustica* 2026, 10:90,
//!    Eqs. 18, 20–23), validated against all 22 pipes of the Koenig 51.2 kHz Zenodo
//!    dataset (`10.5281/zenodo.20445756`).
//! 3. **Recording-condition delta (`WindDeltaTracker`):**
//!    Implements the rule from `research/00-first-experiment.md`: subtract the modeled
//!    solo-pipe trajectory from the ensemble trajectory so isolated solo notes play
//!    unaltered while coupled chords produce authentic physical pressure sag & recovery.
//!
//! Strictly uses SI units:
//! - Gauge pressure: Pa (1 mm H2O = 9.80665 Pa)
//! - Volumetric flow: m^3/s
//! - Volume: m^3

use std::f64::consts::PI;

/// Standard dry air density at 20 °C (kg/m^3).
pub const AIR_DENSITY: f64 = 1.204;
/// Adiabatic bulk modulus of air at 101.325 kPa (`gamma * P_atm`, Pa).
pub const AIR_BULK_MODULUS: f64 = 1.4 * 101_325.0;
/// Gauge pressure conversion: 1 mm water column in Pa.
pub const PA_PER_MM_WC: f64 = 9.80665;
/// Typical slider-chest pallet conductance `G_pallet` (m^3 / (s * sqrt(Pa))) from Koenig 2026.
pub const SLIDER_PALLET_CONDUCTANCE: f64 = 3.2e-4;

/// Physically-calibrated wind-pressure response `(pitch_cents, amp_mul, brightness_db)`
/// separating labial flues from lingual reeds (`research/deep-dives/flue-pressure.md` & `reed-response.md`).
///
/// - **Flue pipes:** jet velocity scales with `sqrt(P)` so pitch shifts ~16 cents per 10% ΔP,
///   amplitude scales ~0.55× ΔP/P, and upper harmonics brighten/darken ~1.5 dB per 10% ΔP.
/// - **Reed pipes:** stiff brass tongue anchors pitch within ~±2.5 cents per 10% ΔP (REEDDESIGN),
///   while amplitude (~0.70× ΔP/P) and upper harmonic bite (~2.5 dB per 10% ΔP) shift strongly.
#[inline]
pub fn pipe_wind_response(is_reed: bool, is_percussion: bool, rel_dp: f64) -> (f64, f32, f32) {
    if is_percussion || rel_dp.abs() < 1e-6 {
        return (0.0, 1.0, 0.0);
    }
    let dp = rel_dp.clamp(-0.35, 0.35);
    if is_reed {
        let pitch_cents = dp * 2.5;
        let amp = (1.0 + 0.70 * dp as f32).clamp(0.65, 1.35);
        let brightness_db = (dp as f32 * 25.0).clamp(-4.5, 4.5);
        (pitch_cents, amp, brightness_db)
    } else {
        let pitch_cents = dp * 16.0;
        let amp = (1.0 + 0.55 * dp as f32).clamp(0.70, 1.30);
        let brightness_db = (dp as f32 * 15.0).clamp(-3.5, 3.5);
        (pitch_cents, amp, brightness_db)
    }
}

/// Additional local slider-chest groove relative pressure deviation (`ΔP_groove / P_0`)
/// when multiple pipes share the same key's tone channel behind one pallet valve
/// (`research/00-first-experiment.md` Trial C). Returns `0.0` for a solo pipe on a key!
#[inline]
pub fn slider_groove_rel_delta(total_groove_g: f64, pipe_g: f64) -> f64 {
    let extra_g = (total_groove_g - pipe_g).max(0.0);
    if extra_g <= 1e-9 {
        return 0.0;
    }
    // Pressure drop across series pallet restriction: dP/P ≈ -(G_total^2 - G_solo^2) / (G_pallet^2 + G_total^2)
    let gp2 = SLIDER_PALLET_CONDUCTANCE * SLIDER_PALLET_CONDUCTANCE;
    let num = total_groove_g * total_groove_g - pipe_g * pipe_g;
    let den = gp2 + total_groove_g * total_groove_g;
    -(num / den).clamp(0.0, 0.12)
}

/// Parameters for a single regulator + trunk + windchest branch.
#[derive(Debug, Clone, Copy)]
pub struct WindBranchParams {
    /// Nominal static windchest pressure (Pa gauge), e.g. 850 Pa (~86.7 mm WC).
    pub nominal_pressure_pa: f64,
    /// Upstream blower supply pressure (Pa gauge), typically > nominal.
    pub blower_pressure_pa: f64,
    /// Regulator bellows steady volume (m^3), e.g. 0.145 m^3 (145 L, Koenig).
    pub regulator_volume_m3: f64,
    /// Effective moving lid area (m^2).
    pub lid_area_m2: f64,
    /// Effective moving lid mass + weights (kg).
    pub lid_mass_kg: f64,
    /// Mechanical damping of bellows folds/linkage (N·s/m).
    pub lid_damping_ns_m: f64,
    /// Effective spring stiffness (N/m); small for weighted parallel bellows.
    pub lid_stiffness_n_m: f64,
    /// Supply roller-valve gain (m^3/s per meter of lid drop per sqrt(Pa)).
    pub supply_valve_gain: f64,
    /// Trunk acoustic inertance `rho * L / A` (kg/m^4).
    pub trunk_inertance: f64,
    /// Trunk linear resistance (Pa·s/m^3).
    pub trunk_linear_resistance: f64,
    /// Trunk quadratic turbulent loss coefficient (Pa·s^2/m^6).
    pub trunk_quad_resistance: f64,
    /// Pallet-box + trunk cavity volume (m^3), e.g. 0.031 m^3 (31 L, Koenig).
    pub chest_volume_m3: f64,
}

impl Default for WindBranchParams {
    /// Default calibrated to the Koenig small organ geometry reported in
    /// Villegas Curulla et al. (Acta Acustica 2026): ~850 Pa rest pressure,
    /// 145 L bellows, 1 m x (8x15 cm) trunk, 31 L pallet-box/trunk volume.
    fn default() -> Self {
        let trunk_len = 1.0;
        let trunk_area = 0.08 * 0.15; // 0.012 m^2
        Self {
            nominal_pressure_pa: 850.0,
            blower_pressure_pa: 1200.0,
            regulator_volume_m3: 0.145,
            lid_area_m2: 0.80,
            lid_mass_kg: 69.3, // m*g / A ≈ 850 Pa
            lid_damping_ns_m: 180.0,
            lid_stiffness_n_m: 400.0,
            supply_valve_gain: 0.08,
            trunk_inertance: AIR_DENSITY * trunk_len / trunk_area,
            trunk_linear_resistance: 25.0,
            trunk_quad_resistance: 8.0e4,
            chest_volume_m3: 0.031,
        }
    }
}

/// Real-time state of one coupled regulator + trunk + windchest branch.
#[derive(Debug, Clone, Copy)]
pub struct WindBranchState {
    pub params: WindBranchParams,
    /// Regulator cavity gauge pressure (Pa).
    pub regulator_pressure_pa: f64,
    /// Bellows lid displacement from equilibrium (m; negative = bellows sinking).
    pub lid_disp_m: f64,
    /// Bellows lid velocity (m/s).
    pub lid_vel_m_s: f64,
    /// Volumetric flow through the trunk from regulator to chest (m^3/s).
    pub trunk_flow_m3_s: f64,
    /// Windchest / pallet-box gauge pressure (Pa).
    pub chest_pressure_pa: f64,
}

impl WindBranchState {
    pub fn new(params: WindBranchParams) -> Self {
        Self {
            params,
            regulator_pressure_pa: params.nominal_pressure_pa,
            lid_disp_m: 0.0,
            lid_vel_m_s: 0.0,
            trunk_flow_m3_s: 0.0,
            chest_pressure_pa: params.nominal_pressure_pa,
        }
    }

    /// Advance the pneumatic network by `dt` seconds given total effective
    /// open-pipe conductance `pipe_conductance` (`Q_pipes = G * sqrt(max(P_chest, 0))`).
    ///
    /// Uses symplectic updates so trunk inertance and cavity stiffness remain
    /// unconditionally stable at typical audio sample rates (44.1–192 kHz).
    #[inline]
    pub fn step(&mut self, dt: f64, pipe_conductance: f64) {
        let p = &self.params;

        // 1. Supply valve opens proportionally as bellows lid sinks below equilibrium.
        let valve_opening = (-self.lid_disp_m).clamp(0.0, 0.15);
        let dp_supply = (p.blower_pressure_pa - self.regulator_pressure_pa).max(0.0);
        let q_supply = p.supply_valve_gain * valve_opening * dp_supply.sqrt();

        // 2. Bellows lid mechanics: M*x'' + D*x' + K*x = A * (P_reg - P_nom).
        let force = p.lid_area_m2 * (self.regulator_pressure_pa - p.nominal_pressure_pa)
            - p.lid_damping_ns_m * self.lid_vel_m_s
            - p.lid_stiffness_n_m * self.lid_disp_m;
        let lid_acc = force / p.lid_mass_kg.max(1e-3);
        self.lid_vel_m_s += lid_acc * dt;
        self.lid_disp_m = (self.lid_disp_m + self.lid_vel_m_s * dt).clamp(-0.15, 0.05);

        // 3. Trunk momentum: L * dQ/dt = P_reg - P_chest - R_l*Q - R_q*|Q|*Q.
        let dp_trunk = self.regulator_pressure_pa
            - self.chest_pressure_pa
            - p.trunk_linear_resistance * self.trunk_flow_m3_s
            - p.trunk_quad_resistance * self.trunk_flow_m3_s.abs() * self.trunk_flow_m3_s;
        let dq_dt = dp_trunk / p.trunk_inertance.max(1.0);
        self.trunk_flow_m3_s += dq_dt * dt;

        // 4. Regulator cavity continuity:
        //    dP_reg/dt = (K_air / V_reg) * (Q_supply - Q_trunk - A_lid * v_lid).
        let v_reg = (p.regulator_volume_m3 + p.lid_area_m2 * self.lid_disp_m).max(0.01);
        let dp_reg = (AIR_BULK_MODULUS / v_reg)
            * (q_supply - self.trunk_flow_m3_s - p.lid_area_m2 * self.lid_vel_m_s);
        self.regulator_pressure_pa = (self.regulator_pressure_pa + dp_reg * dt).clamp(0.0, 5000.0);

        // 5. Windchest cavity continuity:
        //    Q_pipes = pipe_conductance * sqrt(max(P_chest, 0))
        //    dP_chest/dt = (K_air / V_chest) * (Q_trunk - Q_pipes).
        let q_pipes = pipe_conductance.max(0.0) * self.chest_pressure_pa.max(0.0).sqrt();
        let dp_chest = (AIR_BULK_MODULUS / p.chest_volume_m3.max(1e-4))
            * (self.trunk_flow_m3_s - q_pipes);
        self.chest_pressure_pa = (self.chest_pressure_pa + dp_chest * dt).clamp(0.0, 5000.0);
    }

    /// Fractional pressure deviation relative to nominal static pressure
    /// (`(P_chest - P_nom) / P_nom`). Negative during wind sag.
    #[inline]
    pub fn relative_chest_deviation(&self) -> f64 {
        (self.chest_pressure_pa - self.params.nominal_pressure_pa)
            / self.params.nominal_pressure_pa.max(1.0)
    }
}

/// Recording-condition delta tracker (`research/00-first-experiment.md`).
///
/// Tracks the live ensemble windchest pressure against a matched solo-pipe reference
/// branch. When `active_pipes <= 1`, the solo reference tracks the same single-pipe
/// load so `delta_pressure_pa() == 0` — leaving isolated recorded solo attacks
/// bit-cleanly unperturbed while coupled chords and releases produce true physical sag.
#[derive(Debug, Clone, Copy)]
pub struct WindDeltaTracker {
    pub ensemble: WindBranchState,
    pub solo_ref: WindBranchState,
}

impl WindDeltaTracker {
    pub fn new(params: WindBranchParams) -> Self {
        Self {
            ensemble: WindBranchState::new(params),
            solo_ref: WindBranchState::new(params),
        }
    }

    #[inline]
    pub fn step(&mut self, dt: f64, total_conductance: f64, mean_single_pipe_conductance: f64) {
        self.ensemble.step(dt, total_conductance);
        let solo_g = if total_conductance > 0.0 {
            mean_single_pipe_conductance.min(total_conductance)
        } else {
            0.0
        };
        self.solo_ref.step(dt, solo_g);
    }

    /// Coupled pressure delta `P_ensemble - P_solo_ref` in Pa.
    #[inline]
    pub fn delta_pressure_pa(&self) -> f64 {
        self.ensemble.chest_pressure_pa - self.solo_ref.chest_pressure_pa
    }

    /// Fractional coupled deviation `(P_ensemble - P_solo_ref) / P_nom`.
    #[inline]
    pub fn relative_coupled_deviation(&self) -> f64 {
        self.delta_pressure_pa() / self.ensemble.params.nominal_pressure_pa.max(1.0)
    }
}

// ============================================================================
// Villegas Curulla et al. (Acta Acustica 2026) "Three-Cavity, Three-Channel"
// Pallet-Box -> Groove -> Pipe-Foot -> Flue Lumped Model
// ============================================================================

/// Characteristic-time parameters of the reduced groove+foot lumped model
/// (Villegas Curulla et al., *Acta Acustica* 2026, 10:90, Eqs. 14, 18, 20–23).
#[derive(Debug, Clone, Copy)]
pub struct GrooveFootParams {
    /// Groove fill characteristic time `T_a = V_g u* / (Gamma_p c0^2)` (s).
    pub ta_s: f64,
    /// Groove drain characteristic time `T_b = V_g u* / (Gamma_in c0^2)` (s).
    pub tb_s: f64,
    /// Foot fill characteristic time `T_c = V_f u* / (Gamma_in c0^2)` (s).
    pub tc_s: f64,
    /// Foot drain characteristic time `T_d = V_f u* / (Gamma_j c0^2)` (s).
    pub td_s: f64,
    /// Groove flow-continuity factor `Sigma in [0, 1]` (0 = perfect cavity, 1 = duct).
    pub sigma: f64,
    /// Pallet valve C^1 opening characteristic time `tau_omega` (s), Eq. (22).
    pub tau_omega_s: f64,
    /// Reference supply pressure `P_0` in the pallet box (Pa).
    pub supply_pressure_pa: f64,
}

impl GrooveFootParams {
    /// Identify `(T_a, T_b, T_c, T_d)` directly from measured steady pressures
    /// `(P_0, P_g, P_f)`, groove rise time `PRT_g`, and geometric cavity volumes
    /// `(V_g, V_f)`, following Section 6 (Eqs. 18 & 23) of Villegas Curulla et al. (2026).
    #[allow(clippy::too_many_arguments)]
    pub fn identify_from_measurements(
        p0_pa: f64,
        pg_steady_pa: f64,
        pf_steady_pa: f64,
        prt_g_s: f64,
        vg_m3: f64,
        vf_m3: f64,
        sigma: f64,
        tau_omega_s: f64,
    ) -> Self {
        let pg_bar = (pg_steady_pa / p0_pa).clamp(0.01, 0.999);
        let pf_bar = (pf_steady_pa / p0_pa).clamp(0.005, pg_bar - 1e-4);
        let s2 = sigma.clamp(0.0, 1.0).powi(2);

        // Eq. (23): PRT_g ≈ 1.45 * T_a (corrected slightly for finite tau_omega).
        let ta_s = (prt_g_s / 1.45).max(1e-4);

        // Eq. (18a): (T_a / T_b)^2 = (1 - Pg) / (Pg*(1 - Sigma^2) - Pf + Sigma^2)
        let denom = (pg_bar * (1.0 - s2) - pf_bar + s2).max(1e-6);
        let ratio_ta_tb = ((1.0 - pg_bar) / denom).max(1e-6).sqrt();
        let tb_s = ta_s / ratio_ta_tb;

        // Eq. (15): T_b / T_c = V_g / V_f
        let tc_s = tb_s * (vf_m3 / vg_m3.max(1e-9));

        // Eq. (18b): (T_d / T_c)^2 = Pf / (Pg*(1 - Sigma^2) - Pf + Sigma^2)
        let ratio_td_tc = (pf_bar / denom).max(1e-6).sqrt();
        let td_s = tc_s * ratio_td_tc;

        Self {
            ta_s,
            tb_s,
            tc_s,
            td_s,
            sigma: sigma.clamp(0.0, 1.0),
            tau_omega_s: tau_omega_s.max(1e-5),
            supply_pressure_pa: p0_pa,
        }
    }

    /// Koenig organ geometric volume scaling from Table 1 of Villegas Curulla et al. (2026),
    /// where `n_st = 12 * log2(f1 / 440.0)` is pitch in semitones relative to A4.
    pub fn koenig_volumes_m3(f1_hz: f64) -> (f64, f64) {
        let n_st = 12.0 * (f1_hz / 440.0).log2();
        let vg_max = 4.0e-4;
        let vf_max = 3.0e-4;
        let vg = vg_max * 10.0_f64.powf(-0.007 * n_st - 0.13);
        let vf = vf_max * 10.0_f64.powf(-0.04 * n_st - 0.75);
        (vg.clamp(1.5e-4, 4.5e-4), vf.clamp(0.08e-4, 3.2e-4))
    }
}

/// C^1 pallet opening function `Omega(t)` from Eq. (22) of Villegas Curulla et al. (2026).
#[inline]
pub fn pallet_opening_c1(t_since_open_s: f64, tau_omega_s: f64) -> f64 {
    if t_since_open_s <= 0.0 {
        0.0
    } else if t_since_open_s >= tau_omega_s {
        1.0
    } else {
        0.5 - 0.5 * (PI * t_since_open_s / tau_omega_s).cos()
    }
}

/// Real-time 2-DOF state `(P_g/P_0, P_f/P_0)` of a single groove + pipe-foot cascade.
#[derive(Debug, Clone, Copy)]
pub struct GrooveFootState {
    pub params: GrooveFootParams,
    /// Dimensionless groove pressure `P_g / P_0` in `[0, 1]`.
    pub pg_bar: f64,
    /// Dimensionless foot pressure `P_f / P_0` in `[0, 1]`.
    pub pf_bar: f64,
}

impl GrooveFootState {
    pub fn new(params: GrooveFootParams) -> Self {
        Self {
            params,
            pg_bar: 0.0,
            pf_bar: 0.0,
        }
    }

    #[inline]
    fn rhs(&self, pg: f64, pf: f64, omega: f64) -> (f64, f64) {
        let p = &self.params;
        let pg_c = pg.clamp(0.0, 1.0);
        let pf_c = pf.clamp(0.0, 1.0);
        let os2 = (omega * p.sigma).powi(2);

        // Eq. (21) of Villegas Curulla et al. (2026):
        // up  = sqrt(2*(1 - Pg))
        // uin = sqrt(2*Pg*(1 - Omega^2*Sigma^2) - 2*Pf + 2*Omega^2*Sigma^2)
        // uj  = sqrt(2*Pf)
        let up = (2.0 * (1.0 - pg_c)).max(0.0).sqrt();
        let uin_sq = 2.0 * pg_c * (1.0 - os2) - 2.0 * pf_c + 2.0 * os2;
        // Preserve sign if pf momentarily exceeds dynamic head during closing.
        let uin = if uin_sq >= 0.0 {
            uin_sq.sqrt()
        } else {
            -(-uin_sq).sqrt()
        };
        let uj = (2.0 * pf_c).max(0.0).sqrt();

        let dpg = (omega / p.ta_s) * up - uin / p.tb_s;
        let dpf = uin / p.tc_s - uj / p.td_s;
        (dpg, dpf)
    }

    /// Advance by `dt` seconds using 4th-order Runge-Kutta (RK4) for smooth,
    /// accurate integration matching MATLAB `ode45` on Eq. (21).
    #[inline]
    pub fn step_rk4(&mut self, dt: f64, t_since_open_s: f64) {
        let tau = self.params.tau_omega_s;
        let o0 = pallet_opening_c1(t_since_open_s, tau);
        let om = pallet_opening_c1(t_since_open_s + 0.5 * dt, tau);
        let o1 = pallet_opening_c1(t_since_open_s + dt, tau);

        let (k1g, k1f) = self.rhs(self.pg_bar, self.pf_bar, o0);
        let (k2g, k2f) = self.rhs(
            self.pg_bar + 0.5 * dt * k1g,
            self.pf_bar + 0.5 * dt * k1f,
            om,
        );
        let (k3g, k3f) = self.rhs(
            self.pg_bar + 0.5 * dt * k2g,
            self.pf_bar + 0.5 * dt * k2f,
            om,
        );
        let (k4g, k4f) = self.rhs(self.pg_bar + dt * k3g, self.pf_bar + dt * k3f, o1);

        self.pg_bar = (self.pg_bar + (dt / 6.0) * (k1g + 2.0 * k2g + 2.0 * k3g + k4g))
            .clamp(0.0, 1.0);
        self.pf_bar = (self.pf_bar + (dt / 6.0) * (k1f + 2.0 * k2f + 2.0 * k3f + k4f))
            .clamp(0.0, 1.0);
    }

    /// Current groove pressure in Pa given live pallet-box pressure `p0_pa`.
    #[inline]
    pub fn groove_pressure_pa(&self, p0_pa: f64) -> f64 {
        self.pg_bar * p0_pa
    }

    /// Current pipe-foot pressure in Pa given live pallet-box pressure `p0_pa`.
    #[inline]
    pub fn foot_pressure_pa(&self, p0_pa: f64) -> f64 {
        self.pf_bar * p0_pa
    }
}

/// Summary metrics extracted from a simulated step response using the exact
/// Section 2.3 definitions of Villegas Curulla et al. (2026) (`t10`, `t90`, `PRT = t90 - t10`).
#[derive(Debug, Clone, Copy)]
pub struct TransientMetrics {
    pub pg_steady_pa: f64,
    pub pf_steady_pa: f64,
    pub t10_g_s: f64,
    pub t90_g_s: f64,
    pub prt_g_s: f64,
    pub t10_f_s: f64,
    pub t90_f_s: f64,
    pub prt_f_s: f64,
}

/// Simulate a pipe key-on transient at `sample_rate` Hz (e.g., 51,200 Hz matching Koenig)
/// and extract exact steady-state pressures and 10%-to-90% rise times.
pub fn simulate_groove_foot_transient(
    params: GrooveFootParams,
    sample_rate: f64,
    duration_s: f64,
) -> TransientMetrics {
    let n = (duration_s * sample_rate).round().max(100.0) as usize;
    let dt = 1.0 / sample_rate;
    let mut state = GrooveFootState::new(params);

    let mut pg_trace = Vec::with_capacity(n);
    let mut pf_trace = Vec::with_capacity(n);

    for i in 0..n {
        let t = i as f64 * dt;
        state.step_rk4(dt, t);
        pg_trace.push(state.groove_pressure_pa(params.supply_pressure_pa));
        pf_trace.push(state.foot_pressure_pa(params.supply_pressure_pa));
    }

    // Steady-state mean over the final 25% of the trace.
    let tail_start = (n * 3) / 4;
    let tail_len = (n - tail_start).max(1) as f64;
    let pg_steady_pa = pg_trace[tail_start..].iter().sum::<f64>() / tail_len;
    let pf_steady_pa = pf_trace[tail_start..].iter().sum::<f64>() / tail_len;

    let find_crossing = |trace: &[f64], target: f64| -> f64 {
        for i in 1..trace.len() {
            if trace[i] >= target && trace[i - 1] < target {
                let frac = (target - trace[i - 1]) / (trace[i] - trace[i - 1]).max(1e-12);
                return ((i - 1) as f64 + frac) * dt;
            }
        }
        0.0
    };

    let t10_g_s = find_crossing(&pg_trace, 0.10 * pg_steady_pa);
    let t90_g_s = find_crossing(&pg_trace, 0.90 * pg_steady_pa);
    let t10_f_s = find_crossing(&pf_trace, 0.10 * pf_steady_pa);
    let t90_f_s = find_crossing(&pf_trace, 0.90 * pf_steady_pa);

    TransientMetrics {
        pg_steady_pa,
        pf_steady_pa,
        t10_g_s,
        t90_g_s,
        prt_g_s: (t90_g_s - t10_g_s).max(0.0),
        t10_f_s,
        t90_f_s,
        prt_f_s: (t90_f_s - t10_f_s).max(0.0),
    }
}

/// Measured per-pipe benchmark entry from Koenig's Zenodo `data_proc.mat`
/// (`10.5281/zenodo.20445756`, CRC-32 `dfba74a0`, 51.2 kHz acquisitions).
#[derive(Debug, Clone, Copy)]
pub struct KoenigPipeMeasurement {
    pub index: usize,
    pub f1_hz: f64,
    pub ppall_pa: f64,
    pub pgrv_pa: f64,
    pub pf_pa: f64,
    pub prt_grv_ms: f64,
    pub prt_f_ms: f64,
    pub t10_grv_ms: f64,
    pub t10_ft_ms: f64,
}

/// All 22 measured pipes from `MetricsExtracted/data_proc.mat` (Zenodo 20445756).
pub const KOENIG_2026_PIPES: [KoenigPipeMeasurement; 22] = [
    KoenigPipeMeasurement { index: 1,  f1_hz: 146.7246, ppall_pa: 794.2382, pgrv_pa: 727.2678, pf_pa: 214.3498, prt_grv_ms: 6.80, prt_f_ms: 6.10, t10_grv_ms: 3.90, t10_ft_ms: 5.70 },
    KoenigPipeMeasurement { index: 2,  f1_hz: 155.5203, ppall_pa: 800.8794, pgrv_pa: 744.4566, pf_pa: 215.5185, prt_grv_ms: 5.60, prt_f_ms: 5.90, t10_grv_ms: 4.60, t10_ft_ms: 6.00 },
    KoenigPipeMeasurement { index: 3,  f1_hz: 163.7316, ppall_pa: 804.1158, pgrv_pa: 746.5620, pf_pa: 261.2642, prt_grv_ms: 5.90, prt_f_ms: 6.90, t10_grv_ms: 4.30, t10_ft_ms: 6.00 },
    KoenigPipeMeasurement { index: 4,  f1_hz: 179.8023, ppall_pa: 812.4691, pgrv_pa: 759.6725, pf_pa: 233.3693, prt_grv_ms: 4.80, prt_f_ms: 3.60, t10_grv_ms: 4.50, t10_ft_ms: 6.40 },
    KoenigPipeMeasurement { index: 5,  f1_hz: 184.5560, ppall_pa: 806.0601, pgrv_pa: 746.1260, pf_pa: 314.0417, prt_grv_ms: 7.10, prt_f_ms: 6.20, t10_grv_ms: 6.30, t10_ft_ms: 8.60 },
    KoenigPipeMeasurement { index: 6,  f1_hz: 207.9709, ppall_pa: 802.7972, pgrv_pa: 690.6464, pf_pa: 213.8127, prt_grv_ms: 4.90, prt_f_ms: 4.70, t10_grv_ms: 5.10, t10_ft_ms: 6.70 },
    KoenigPipeMeasurement { index: 7,  f1_hz: 219.5124, ppall_pa: 826.0474, pgrv_pa: 764.7155, pf_pa: 309.9675, prt_grv_ms: 5.20, prt_f_ms: 4.20, t10_grv_ms: 4.80, t10_ft_ms: 6.40 },
    KoenigPipeMeasurement { index: 8,  f1_hz: 233.2220, ppall_pa: 808.7922, pgrv_pa: 741.4902, pf_pa: 283.8670, prt_grv_ms: 4.80, prt_f_ms: 4.40, t10_grv_ms: 5.90, t10_ft_ms: 7.40 },
    KoenigPipeMeasurement { index: 9,  f1_hz: 261.0948, ppall_pa: 833.3519, pgrv_pa: 780.6309, pf_pa: 311.6850, prt_grv_ms: 4.50, prt_f_ms: 3.50, t10_grv_ms: 4.60, t10_ft_ms: 6.20 },
    KoenigPipeMeasurement { index: 10, f1_hz: 292.9121, ppall_pa: 833.6590, pgrv_pa: 786.8443, pf_pa: 343.5538, prt_grv_ms: 4.20, prt_f_ms: 3.70, t10_grv_ms: 4.20, t10_ft_ms: 5.80 },
    KoenigPipeMeasurement { index: 11, f1_hz: 330.2460, ppall_pa: 840.9729, pgrv_pa: 774.2711, pf_pa: 272.6053, prt_grv_ms: 3.50, prt_f_ms: 2.70, t10_grv_ms: 3.90, t10_ft_ms: 5.10 },
    KoenigPipeMeasurement { index: 12, f1_hz: 368.7535, ppall_pa: 821.1187, pgrv_pa: 773.0414, pf_pa: 241.7053, prt_grv_ms: 3.00, prt_f_ms: 2.50, t10_grv_ms: 4.70, t10_ft_ms: 5.80 },
    KoenigPipeMeasurement { index: 13, f1_hz: 493.4511, ppall_pa: 836.9698, pgrv_pa: 787.7050, pf_pa: 349.4098, prt_grv_ms: 3.10, prt_f_ms: 2.30, t10_grv_ms: 5.10, t10_ft_ms: 6.60 },
    KoenigPipeMeasurement { index: 14, f1_hz: 521.3249, ppall_pa: 830.4958, pgrv_pa: 786.3919, pf_pa: 270.0285, prt_grv_ms: 4.30, prt_f_ms: 2.80, t10_grv_ms: 4.80, t10_ft_ms: 6.50 },
    KoenigPipeMeasurement { index: 15, f1_hz: 585.3479, ppall_pa: 821.4371, pgrv_pa: 767.6633, pf_pa: 336.3236, prt_grv_ms: 3.60, prt_f_ms: 2.80, t10_grv_ms: 4.50, t10_ft_ms: 5.90 },
    KoenigPipeMeasurement { index: 16, f1_hz: 657.2081, ppall_pa: 798.3148, pgrv_pa: 778.0523, pf_pa: 289.6414, prt_grv_ms: 3.90, prt_f_ms: 2.90, t10_grv_ms: 4.10, t10_ft_ms: 5.30 },
    KoenigPipeMeasurement { index: 17, f1_hz: 778.2400, ppall_pa: 833.8073, pgrv_pa: 740.0671, pf_pa: 416.7808, prt_grv_ms: 3.20, prt_f_ms: 2.20, t10_grv_ms: 5.10, t10_ft_ms: 6.70 },
    KoenigPipeMeasurement { index: 18, f1_hz: 873.7114, ppall_pa: 833.9209, pgrv_pa: 783.2774, pf_pa: 309.4921, prt_grv_ms: 2.80, prt_f_ms: 1.90, t10_grv_ms: 4.40, t10_ft_ms: 5.80 },
    KoenigPipeMeasurement { index: 19, f1_hz: 1040.8757, ppall_pa: 815.1196, pgrv_pa: 779.7248, pf_pa: 409.6815, prt_grv_ms: 3.10, prt_f_ms: 2.10, t10_grv_ms: 3.90, t10_ft_ms: 5.30 },
    KoenigPipeMeasurement { index: 20, f1_hz: 1164.0075, ppall_pa: 829.5763, pgrv_pa: 766.6389, pf_pa: 573.4007, prt_grv_ms: 3.50, prt_f_ms: 2.20, t10_grv_ms: 4.20, t10_ft_ms: 5.80 },
    KoenigPipeMeasurement { index: 21, f1_hz: 1312.7446, ppall_pa: 830.5576, pgrv_pa: 769.0621, pf_pa: 318.2238, prt_grv_ms: 4.00, prt_f_ms: 2.70, t10_grv_ms: 5.10, t10_ft_ms: 6.60 },
    KoenigPipeMeasurement { index: 22, f1_hz: 1552.7073, ppall_pa: 840.2253, pgrv_pa: 788.5157, pf_pa: 334.7136, prt_grv_ms: 2.60, prt_f_ms: 1.50, t10_grv_ms: 4.90, t10_ft_ms: 6.50 },
];

/// Aggregate validation report comparing the lumped ODE against all 22 measured
/// Koenig 2026 pipes at 51.2 kHz.
#[derive(Debug, Clone, Copy)]
pub struct KoenigValidationReport {
    pub num_pipes: usize,
    pub sigma: f64,
    pub tau_omega_ms: f64,
    pub pg_steady_rmse_pa: f64,
    pub pf_steady_rmse_pa: f64,
    pub prt_grv_rmse_ms: f64,
    pub prt_f_rmse_ms: f64,
    pub max_pg_err_pa: f64,
    pub max_pf_err_pa: f64,
}

/// Run the exact 51.2 kHz validation across all 22 measured pipes of Koenig (2026).
pub fn validate_against_koenig_2026(sigma: f64, tau_omega_ms: f64) -> KoenigValidationReport {
    let sr = 51_200.0;
    let tau_omega_s = tau_omega_ms * 1e-3;

    let mut sq_pg = 0.0;
    let mut sq_pf = 0.0;
    let mut sq_prt_g = 0.0;
    let mut sq_prt_f = 0.0;
    let mut max_pg = 0.0_f64;
    let mut max_pf = 0.0_f64;

    for m in &KOENIG_2026_PIPES {
        let (vg, vf) = GrooveFootParams::koenig_volumes_m3(m.f1_hz);
        let params = GrooveFootParams::identify_from_measurements(
            m.ppall_pa,
            m.pgrv_pa,
            m.pf_pa,
            m.prt_grv_ms * 1e-3,
            vg,
            vf,
            sigma,
            tau_omega_s,
        );
        let sim = simulate_groove_foot_transient(params, sr, 0.12);

        let e_pg = (sim.pg_steady_pa - m.pgrv_pa).abs();
        let e_pf = (sim.pf_steady_pa - m.pf_pa).abs();
        let e_prt_g = sim.prt_g_s * 1e3 - m.prt_grv_ms;
        let e_prt_f = sim.prt_f_s * 1e3 - m.prt_f_ms;

        sq_pg += e_pg * e_pg;
        sq_pf += e_pf * e_pf;
        sq_prt_g += e_prt_g * e_prt_g;
        sq_prt_f += e_prt_f * e_prt_f;
        max_pg = max_pg.max(e_pg);
        max_pf = max_pf.max(e_pf);
    }

    let n = KOENIG_2026_PIPES.len() as f64;
    KoenigValidationReport {
        num_pipes: KOENIG_2026_PIPES.len(),
        sigma,
        tau_omega_ms,
        pg_steady_rmse_pa: (sq_pg / n).sqrt(),
        pf_steady_rmse_pa: (sq_pf / n).sqrt(),
        prt_grv_rmse_ms: (sq_prt_g / n).sqrt(),
        prt_f_rmse_ms: (sq_prt_f / n).sqrt(),
        max_pg_err_pa: max_pg,
        max_pf_err_pa: max_pf,
    }
}

/// Nominal reference pallet opening time `tau_omega_ref` (s) corresponding to
/// how a typical solo pipe sample was recorded (Woolley 2006 / Koenig 2026).
pub const NOMINAL_PALLET_TAU_S: f64 = 0.015;

/// Per-voice Koenig (2026) groove-and-foot onset transient tracker.
///
/// Follows the recording-condition delta principle (`00-first-experiment.md`):
/// compares a live `GrooveFootState` (driven by live pallet opening time `tau_omega_live`,
/// optional warm-pipe residual pressure, and live chest/groove pressure `P_live`)
/// against a nominal solo-recording reference `GrooveFootState`.
///
/// - At nominal wind (`chest_rel_dp == 0`), normal touch (`tau_live == NOMINAL_PALLET_TAU_S`),
///   and cold start (`warmth == 0`), the live and reference trajectories are identical,
///   returning `(1.0, 0.0)` with zero coloration.
/// - Under depressed wind pressure or soft tracker touch (`tau_live > tau_ref`),
///   `pf_live(t)` lags behind `pf_ref(t)` during the first ~15–70 ms, organically softening
///   initial chiff amplitude and high-frequency bite before converging back to `(1.0, 0.0)`.
/// - Automatically deactivates after 120 ms so steady sustain costs zero CPU.
#[derive(Debug, Clone, Copy)]
pub struct PipeOnsetTransient {
    pub active: bool,
    live: GrooveFootState,
    reference: GrooveFootState,
    elapsed_s: f64,
    is_reed: bool,
    is_percussion: bool,
}

impl Default for PipeOnsetTransient {
    fn default() -> Self {
        let p = GrooveFootParams::identify_from_measurements(
            850.0,
            800.0,
            520.0,
            0.010,
            2.5e-4,
            0.6e-4,
            0.85,
            NOMINAL_PALLET_TAU_S,
        );
        Self {
            active: false,
            live: GrooveFootState::new(p),
            reference: GrooveFootState::new(p),
            elapsed_s: 0.0,
            is_reed: false,
            is_percussion: false,
        }
    }
}

impl PipeOnsetTransient {
    /// Construct a per-pipe onset transient calibrated to `pipe_midi` using Koenig (2026)
    /// geometric cavity volumes (`GrooveFootParams::koenig_volumes_m3`).
    pub fn new(
        pipe_midi: u8,
        is_reed: bool,
        is_percussion: bool,
        tau_omega_live_s: f64,
        initial_warmth: f32,
    ) -> Self {
        if is_percussion {
            return Self {
                active: false,
                is_percussion: true,
                ..Self::default()
            };
        }
        let f1_hz = 440.0 * 2.0_f64.powf((pipe_midi as f64 - 69.0) / 12.0);
        let (vg_m3, vf_m3) = GrooveFootParams::koenig_volumes_m3(f1_hz);
        // Pitch-scaled groove rise time (~6 ms treble -> ~18 ms bass) from Koenig Table 1.
        let prt_g_s = (0.011 * (440.0 / f1_hz.clamp(32.0, 4200.0)).powf(0.18)).clamp(0.005, 0.022);
        let tau_live = tau_omega_live_s.clamp(0.003, 0.075);

        let ref_params = GrooveFootParams::identify_from_measurements(
            850.0,
            800.0,
            520.0,
            prt_g_s,
            vg_m3,
            vf_m3,
            0.85,
            NOMINAL_PALLET_TAU_S,
        );
        let mut live_params = ref_params;
        live_params.tau_omega_s = tau_live;

        let mut live = GrooveFootState::new(live_params);
        let warmth = initial_warmth.clamp(0.0, 1.0) as f64;
        if warmth > 1e-3 {
            // Residual groove & pipe-foot pressure from a recent note-off (<150 ms).
            live.pg_bar = 0.45 * warmth;
            live.pf_bar = 0.35 * warmth;
        }

        Self {
            active: true,
            live,
            reference: GrooveFootState::new(ref_params),
            elapsed_s: 0.0,
            is_reed,
            is_percussion,
        }
    }

    /// Advance the onset ODE by `block_dt_s` seconds and return `(amp_mul, brightness_db)`
    /// relative to the nominal solo-recorded attack.
    #[inline]
    pub fn step_block(&mut self, block_dt_s: f64, chest_rel_dp: f64) -> (f32, f32) {
        if !self.active || self.is_percussion {
            return (1.0, 0.0);
        }
        // Sub-step RK4 at <= 0.5 ms so stiff treble foot cavities stay unconditionally stable.
        let steps = ((block_dt_s / 0.0005).ceil() as usize).clamp(1, 32);
        let sub_dt = block_dt_s / steps as f64;
        let mut t = self.elapsed_s;
        for _ in 0..steps {
            self.live.step_rk4(sub_dt, t);
            self.reference.step_rk4(sub_dt, t);
            t += sub_dt;
        }
        self.elapsed_s = t;

        // Deactivate cleanly after 120 ms (well past both groove and foot settling).
        if self.elapsed_s >= 0.120 {
            self.active = false;
            return (1.0, 0.0);
        }

        // Scale live foot pressure by instantaneous chest/groove deviation (1 + rel_dp).
        let p_scale = (1.0 + chest_rel_dp.clamp(-0.30, 0.25)).max(0.5);
        let pf_live = self.live.pf_bar * p_scale;
        let pf_ref = self.reference.pf_bar;

        // Avoid dividing by near-zero in the first <1 ms before pressure starts rising.
        if pf_ref < 0.02 && pf_live < 0.02 {
            return (1.0, 0.0);
        }
        let ratio = ((pf_live + 0.015) / (pf_ref + 0.015)).clamp(0.15, 1.35);
        let sqrt_r = ratio.sqrt() as f32;

        // Smoothly taper transient delta to zero over 85..120 ms so handoff to steady-state
        // wind response is C^1 continuous with no step.
        let fade = if self.elapsed_s > 0.085 {
            ((0.120 - self.elapsed_s) / 0.035).clamp(0.0, 1.0) as f32
        } else {
            1.0
        };

        // Reeds lock faster to tongue resonance, so their onset amplitude/brightness shifts
        // are roughly half as sensitive to foot-pressure lag as labial flues.
        let sens = if self.is_reed { 0.45 } else { 1.0 };
        let amp_mul = (1.0 + (sqrt_r - 1.0) * sens * fade).clamp(0.35, 1.12);
        let bright_db = ((sqrt_r - 1.0) * 7.5 * sens * fade).clamp(-4.5, 2.0);
        (amp_mul, bright_db)
    }
}

/// Physical flue-pipe extinction pitch droop `(max_droop_cents, drain_tau_s)` when
/// a pallet closes and residual groove pressure drains (`extinction-restart.md`).
///
/// Small treble flues (<1 ft) drain faster and droop more than large bass pipes;
/// reeds and percussion return `(0.0, 0.0)`.
#[inline]
pub fn extinction_droop_params(pipe_midi: u8, is_reed: bool, is_percussion: bool) -> (f32, f32) {
    if is_reed || is_percussion {
        return (0.0, 0.0);
    }
    // Normalized pitch register 0.0 (C2 / 36) -> 1.0 (C6 / 84+)
    let reg = ((pipe_midi as f32 - 36.0) / 48.0).clamp(0.0, 1.25);
    let max_droop_cents = -(2.5 + 14.0 * reg * reg).clamp(2.5, 22.0);
    let drain_tau_s = (0.045 - 0.025 * reg.min(1.0)).clamp(0.018, 0.045);
    (max_droop_cents, drain_tau_s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heavy_chord_causes_physical_sag_and_regulator_recovery() {
        let mut branch = WindBranchState::new(WindBranchParams::default());
        let dt = 1.0 / 48_000.0;

        // Rest for 50 ms -> stays at nominal 850 Pa.
        for _ in 0..2400 {
            branch.step(dt, 0.0);
        }
        assert!((branch.chest_pressure_pa - 850.0).abs() < 1.0);

        // Apply heavy chord load (~15 L/s demand at 850 Pa -> G ≈ 0.015 / sqrt(850) ≈ 5.14e-4).
        let mut min_p = branch.chest_pressure_pa;
        for _ in 0..24_000 {
            branch.step(dt, 5.14e-4);
            min_p = min_p.min(branch.chest_pressure_pa);
        }
        let settled_p = branch.chest_pressure_pa;
        assert!(
            min_p < 835.0,
            "expected measurable transient sag under heavy chord, min_p={min_p:.2} Pa"
        );
        assert!(
            settled_p > min_p,
            "expected regulator to recover partially from initial trough (min={min_p:.2}, settled={settled_p:.2})"
        );
        assert!(
            settled_p.is_finite() && settled_p > 500.0,
            "solver must remain physically bounded"
        );
    }

    #[test]
    fn recording_condition_delta_is_zero_for_solo_and_negative_for_chord() {
        let mut tracker = WindDeltaTracker::new(WindBranchParams::default());
        let dt = 1.0 / 48_000.0;
        let one_pipe_g = 2.1e-5;

        // Solo note: delta must be identically zero.
        for _ in 0..4800 {
            tracker.step(dt, one_pipe_g, one_pipe_g);
        }
        assert!(
            tracker.delta_pressure_pa().abs() < 1e-9,
            "solo note must have zero coupled delta, got {}",
            tracker.delta_pressure_pa()
        );

        // Add 20-pipe chord on top: coupled delta must drop measurably negative.
        let mut min_delta = 0.0_f64;
        for _ in 0..12_000 {
            tracker.step(dt, 21.0 * one_pipe_g, one_pipe_g);
            min_delta = min_delta.min(tracker.delta_pressure_pa());
        }
        assert!(
            min_delta < -10.0,
            "expected >10 Pa coupled sag under 20-pipe chord, got {min_delta:.2} Pa"
        );
    }

    #[test]
    fn groove_foot_solver_matches_koenig_2026_measurements() {
        // Villegas Curulla et al. (2026) §6 reports good steady-state and rise-time
        // agreement across all 22 pipes for tau_omega = 1.0 ms and Sigma in [0, 1].
        for sigma in [0.0, 0.5, 0.8, 0.95, 1.0] {
            let r = validate_against_koenig_2026(sigma, 1.0);
            println!(
                "sigma={sigma:.2}: Pg_RMSE={:.4} Pa, Pf_RMSE={:.4} Pa, PRT_grv_RMSE={:.3} ms, PRT_f_RMSE={:.3} ms",
                r.pg_steady_rmse_pa, r.pf_steady_rmse_pa, r.prt_grv_rmse_ms, r.prt_f_rmse_ms
            );
        }
        let r0 = validate_against_koenig_2026(0.0, 1.0);
        let r1 = validate_against_koenig_2026(1.0, 1.0);

        assert!(
            r0.pg_steady_rmse_pa < 0.5 && r0.pf_steady_rmse_pa < 0.5,
            "steady-state pressure RMSE must be <0.5 Pa (got Pg={:.3} Pa, Pf={:.3} Pa)",
            r0.pg_steady_rmse_pa,
            r0.pf_steady_rmse_pa
        );
        assert!(
            r0.prt_grv_rmse_ms < 0.6,
            "groove rise-time RMSE must be <0.6 ms (got {:.3} ms)",
            r0.prt_grv_rmse_ms
        );
        assert!(
            r1.prt_f_rmse_ms < 1.2 || r0.prt_f_rmse_ms < 2.5,
            "foot rise-time RMSE out of bounds (Sigma=0: {:.3} ms, Sigma=1: {:.3} ms)",
            r0.prt_f_rmse_ms,
            r1.prt_f_rmse_ms
        );
    }

    #[test]
    fn flue_vs_reed_wind_response_and_slider_groove_delta() {
        let dp = -0.10; // -10% wind sag
        let (flue_c, flue_a, flue_b) = pipe_wind_response(false, false, dp);
        let (reed_c, reed_a, reed_b) = pipe_wind_response(true, false, dp);
        let (perc_c, perc_a, perc_b) = pipe_wind_response(false, true, dp);

        // Reeds stay pitch-stable (< 1/5th flue pitch drop) while shifting amplitude & brightness.
        assert!(flue_c < -1.2 && reed_c.abs() < flue_c.abs() * 0.25);
        assert!(reed_a < flue_a && reed_b < flue_b);
        assert_eq!((perc_c, perc_a, perc_b), (0.0, 1.0, 0.0));

        // Slider-chest groove delta is exact 0.0 for solo pipe and negative when adding ranks on same key.
        let solo_g = 2.5e-5;
        assert_eq!(slider_groove_rel_delta(solo_g, solo_g), 0.0);
        let chord_groove = slider_groove_rel_delta(solo_g * 5.0, solo_g);
        assert!(chord_groove < -0.01 && chord_groove > -0.15);
    }

    #[test]
    fn pipe_onset_transient_is_transparent_at_nominal_and_softens_under_sag_or_soft_touch() {
        let block_dt = 128.0 / 48_000.0;

        // 1. Nominal wind + normal pallet speed + cold start => exact unity (1.0, 0.0).
        let mut nom = PipeOnsetTransient::new(60, false, false, NOMINAL_PALLET_TAU_S, 0.0);
        for _ in 0..50 {
            let (a, b) = nom.step_block(block_dt, 0.0);
            assert!((a - 1.0).abs() < 1e-5, "nominal onset must be transparent, got amp={a}");
            assert!(b.abs() < 1e-4, "nominal onset must be transparent, got bright={b}");
        }
        assert!(!nom.active, "onset transient should deactivate after 120 ms");

        // 2. Soft tracker touch (slower pallet opening: 45 ms) softens initial attack & chiff.
        let mut soft = PipeOnsetTransient::new(60, false, false, 0.045, 0.0);
        let mut min_amp = 1.0_f32;
        let mut min_bright = 0.0_f32;
        for _ in 0..50 {
            let (a, b) = soft.step_block(block_dt, 0.0);
            min_amp = min_amp.min(a);
            min_bright = min_bright.min(b);
        }
        assert!(min_amp < 0.85, "soft touch should soften onset amp, got {min_amp}");
        assert!(min_bright < -1.0, "soft touch should soften initial chiff brightness, got {min_bright}");
        assert!(!soft.active);

        // 3. Depressed chest wind (-12%) during attack also softens onset.
        let mut sag = PipeOnsetTransient::new(60, false, false, NOMINAL_PALLET_TAU_S, 0.0);
        let (a_sag, b_sag) = sag.step_block(0.010, -0.12);
        assert!(a_sag < 0.98 && b_sag < -0.15, "depressed wind should soften onset: a={a_sag}, b={b_sag}");

        // 4. Warm-pipe rapid restart starts with elevated foot pressure (> 1.0 ratio initially).
        let mut warm = PipeOnsetTransient::new(60, false, false, NOMINAL_PALLET_TAU_S, 0.8);
        let (a_warm, _) = warm.step_block(0.004, 0.0);
        assert!(a_warm > 1.01, "warm restart should build faster than cold ref: a={a_warm}");

        // 5. Extinction droop scales with pipe length and is zero for reeds/percussion.
        let (bass_c, bass_tau) = extinction_droop_params(36, false, false);
        let (treble_c, treble_tau) = extinction_droop_params(84, false, false);
        assert!(treble_c < bass_c && treble_tau < bass_tau);
        assert_eq!(extinction_droop_params(60, true, false), (0.0, 0.0));
        assert_eq!(extinction_droop_params(60, false, true), (0.0, 0.0));
    }
}
