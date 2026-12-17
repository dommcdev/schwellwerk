//! Swell-box enclosure dynamics and physically grounded two-path acoustic model.
//!
//! Grounded directly in Braasch (2008, JASA) and Dal Moro (2023, Sorbonne PhD,
//! `research/source-recovery/digital/dal-moro-swell-buffet.md`):
//!
//! 1. **Mechanical shutter travel slew:** bounded velocity (~350 ms min full travel),
//!    preventing discontinuous clicks or MIDI-disconnect jumps.
//! 2. **Front-loaded convex opening law:** `A_eff(theta) = theta^gamma` (`gamma ≈ 0.35`).
//!    Matches Dal Moro Fig. 3.14 (a single <2% slit collapses HF insertion loss by 10–25 dB)
//!    and Fig. 4.20 (halfway-open shutters are within ~1–2 dB of fully open in SPL).
//! 3. **Internal cavity pressure build-up `G_in(theta, f)`:** Closing the shutters traps
//!    energy inside the swell box (+4.5 dB mean / +7 dB at 4 kHz in Dal Moro Table 4.6),
//!    counteracting naive wall transmission loss at mid/high frequencies.
//! 4. **Parallel two-path transmission:**
//!    - **Wall-leakage path `H_wall(f)`:** mass-law low-pass dominating at low frequencies
//!      and when fully closed.
//!    - **Slit/aperture diffraction path `H_slit(theta, f)`:** +20 dB/decade high-pass below
//!      `ka = 1` (`f_c(theta) = c0 / (2*pi*a_eff(theta))`), plateauing flat above `f_c`.
//!    At `theta = 1.0` (fully open), defaults to exact transparent bypass for wet sample sets.
//! 5. **Direct vs. diffuse send split:** `process_stereo_split` applies stronger directional
//!    HF attenuation to the direct path than to the diffuse room send, naturally lowering
//!    DRR / `C_80` as shutters close (Dal Moro 2023 pp. 70–72 distance perception cue).

use crate::flush_denormal;
use std::f32::consts::TAU;

/// Speed of sound in air at ~20 °C (m/s).
const SOUND_SPEED_M_S: f32 = 343.0;

#[derive(Debug, Clone, Copy, Default)]
struct BiquadState {
    z1: f32,
    z2: f32,
}

#[derive(Debug, Clone, Copy)]
struct BiquadCoeffs {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
}

impl Default for BiquadCoeffs {
    fn default() -> Self {
        Self {
            b0: 1.0,
            b1: 0.0,
            b2: 0.0,
            a1: 0.0,
            a2: 0.0,
        }
    }
}

impl BiquadCoeffs {
    /// Robert Bristow-Johnson Audio EQ Cookbook high-shelf biquad.
    fn high_shelf(sample_rate: f32, freq_hz: f32, gain_db: f32, q: f32) -> Self {
        if gain_db.abs() < 0.01 {
            return Self::default();
        }
        let a = 10.0_f32.powf(gain_db / 40.0);
        let w0 = (TAU * freq_hz / sample_rate).clamp(0.001, 3.0);
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let alpha = sin_w0 / (2.0 * q.max(0.1));
        let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;

        let b0 = a * ((a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha);
        let b1 = -2.0 * a * ((a - 1.0) + (a + 1.0) * cos_w0);
        let b2 = a * ((a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha);
        let a0 = (a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha;
        let a1 = 2.0 * ((a - 1.0) - (a + 1.0) * cos_w0);
        let a2 = (a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha;

        let inv_a0 = 1.0 / a0;
        Self {
            b0: b0 * inv_a0,
            b1: b1 * inv_a0,
            b2: b2 * inv_a0,
            a1: a1 * inv_a0,
            a2: a2 * inv_a0,
        }
    }

    /// 1st-order high-pass bilinear filter (+20 dB/decade below `fc`, 0 dB above),
    /// matching single-slit `ka = 1` radiation transition (Dal Moro 2023 Fig. 3.14).
    fn one_pole_highpass(sample_rate: f32, freq_hz: f32) -> Self {
        let fc = freq_hz.clamp(15.0, sample_rate * 0.45);
        let k = (std::f32::consts::PI * fc / sample_rate).tan();
        let inv = 1.0 / (1.0 + k);
        Self {
            b0: inv,
            b1: -inv,
            b2: 0.0,
            a1: (k - 1.0) * inv,
            a2: 0.0,
        }
    }

    /// 1st-order low-pass bilinear filter (phase-orthogonal to `one_pole_highpass`,
    /// eliminating cross-path phase cancellation when wall and slit paths sum in parallel).
    fn one_pole_lowpass(sample_rate: f32, freq_hz: f32) -> Self {
        let fc = freq_hz.clamp(40.0, sample_rate * 0.45);
        let k = (std::f32::consts::PI * fc / sample_rate).tan();
        let inv = 1.0 / (1.0 + k);
        Self {
            b0: k * inv,
            b1: k * inv,
            b2: 0.0,
            a1: (k - 1.0) * inv,
            a2: 0.0,
        }
    }

    #[inline]
    fn process(&self, state: &mut BiquadState, x: f32) -> f32 {
        let y = self.b0 * x + state.z1;
        state.z1 = flush_denormal(self.b1 * x - self.a1 * y + state.z2);
        state.z2 = flush_denormal(self.b2 * x - self.a2 * y);
        y
    }
}

/// Physical parameters for the Dal Moro (2023) / Braasch (2008) two-path swell box.
#[derive(Debug, Clone, Copy)]
pub struct SwellBoxParams {
    /// Broadband linear transmission floor of closed walls at LF (`0.05..=0.80`).
    /// For Friesach/GO ODFs this maps from `AmpMinimumLevel / 100`.
    pub min_wall_gain: f32,
    /// Additional high-frequency wall isolation when fully closed (dB <= 0, e.g. -22 dB).
    pub wall_hf_isolation_db: f32,
    /// Wall mass-law corner frequency (Hz, typically 250–600 Hz).
    pub wall_corner_hz: f32,
    /// Convex opening-law exponent `gamma` (`A_eff = theta^gamma`, Dal Moro range 0.25–0.45).
    pub opening_gamma: f32,
    /// Internal cavity pressure build-up when fully closed (dB >= 0; Dal Moro Table 4.6: +4.5 dB).
    pub internal_buildup_db: f32,
    /// Internal buildup transition frequency `c0 / (2 * L_shutter)` (Hz, ~350–550 Hz).
    pub internal_buildup_hz: f32,
    /// Minimum half-width of cracked shutter slit (m, e.g. 0.015 m -> ka=1 at ~3.6 kHz).
    pub min_slit_half_width_m: f32,
    /// Maximum effective open aperture half-width (m, e.g. 0.45 m -> ka=1 at ~120 Hz).
    pub max_open_half_width_m: f32,
    /// Maximum shutter travel speed (full stroke per second; default `1 / 0.35`).
    pub max_slew_per_sec: f32,
}

impl Default for SwellBoxParams {
    fn default() -> Self {
        Self {
            min_wall_gain: 0.22,
            wall_hf_isolation_db: -20.0,
            wall_corner_hz: 420.0,
            opening_gamma: 0.35,
            internal_buildup_db: 4.5,
            internal_buildup_hz: 500.0,
            min_slit_half_width_m: 0.018,
            max_open_half_width_m: 0.45,
            max_slew_per_sec: 1.0 / 0.35,
        }
    }
}

/// Stereo two-path swell-box processor (Dal Moro 2023 / Braasch 2008).
#[derive(Debug, Clone)]
pub struct SwellBoxProcessor {
    sample_rate: f32,
    pub params: SwellBoxParams,
    target_pos: f32,
    current_pos: f32,
    // Pre-split internal cavity buildup shelf
    cavity_coeffs: BiquadCoeffs,
    cavity_l: BiquadState,
    cavity_r: BiquadState,
    // Wall-leakage mass-law path (shelf + LP)
    wall_shelf_coeffs: BiquadCoeffs,
    wall_lp_coeffs: BiquadCoeffs,
    wall_shelf_l: BiquadState,
    wall_shelf_r: BiquadState,
    wall_lp_l: BiquadState,
    wall_lp_r: BiquadState,
    // Aperture / slit diffraction path (+20 dB/dec HP below ka = 1)
    slit_hp_coeffs: BiquadCoeffs,
    slit_l: BiquadState,
    slit_r: BiquadState,
    // Cached path mix weights
    wall_weight: f32,
    slit_weight: f32,
    open_bypass_weight: f32,
}

impl SwellBoxProcessor {
    /// Construct from ODF/legacy parameters while applying the full two-path physical model.
    pub fn new(
        sample_rate: f32,
        min_gain: f32,
        closed_high_shelf_db: f32,
        high_shelf_hz: f32,
        initial_pos: f32,
    ) -> Self {
        let params = SwellBoxParams {
            min_wall_gain: min_gain.clamp(0.02, 0.95),
            wall_hf_isolation_db: closed_high_shelf_db.clamp(-40.0, -2.0),
            wall_corner_hz: (high_shelf_hz * 0.5).clamp(200.0, 1200.0),
            ..SwellBoxParams::default()
        };
        Self::with_params(sample_rate, params, initial_pos)
    }

    pub fn with_params(sample_rate: f32, params: SwellBoxParams, initial_pos: f32) -> Self {
        let pos = initial_pos.clamp(0.0, 1.0);
        let wall_shelf_coeffs = BiquadCoeffs::high_shelf(
            sample_rate,
            params.wall_corner_hz,
            params.wall_hf_isolation_db,
            0.60,
        );
        let wall_lp_coeffs = BiquadCoeffs::one_pole_lowpass(
            sample_rate,
            (params.wall_corner_hz * 3.0).clamp(900.0, 4500.0),
        );
        let mut s = Self {
            sample_rate,
            params,
            target_pos: pos,
            current_pos: pos,
            cavity_coeffs: BiquadCoeffs::default(),
            cavity_l: BiquadState::default(),
            cavity_r: BiquadState::default(),
            wall_shelf_coeffs,
            wall_lp_coeffs,
            wall_shelf_l: BiquadState::default(),
            wall_shelf_r: BiquadState::default(),
            wall_lp_l: BiquadState::default(),
            wall_lp_r: BiquadState::default(),
            slit_hp_coeffs: BiquadCoeffs::default(),
            slit_l: BiquadState::default(),
            slit_r: BiquadState::default(),
            wall_weight: 0.0,
            slit_weight: 0.0,
            open_bypass_weight: 1.0,
        };
        s.update_filters();
        s
    }

    pub fn set_target(&mut self, pos: f32) {
        self.target_pos = pos.clamp(0.0, 1.0);
    }

    pub fn current_position(&self) -> f32 {
        self.current_pos
    }

    /// Effective acoustic open-area fraction `A_eff(theta) = theta^gamma`.
    #[inline]
    pub fn effective_open_fraction(&self, theta: f32) -> f32 {
        let t = theta.clamp(0.0, 1.0);
        if t <= 0.0 {
            0.0
        } else {
            t.powf(self.params.opening_gamma.clamp(0.15, 1.0))
        }
    }

    /// Current slit `ka = 1` transition frequency in Hz.
    #[inline]
    pub fn slit_cutoff_hz(&self, theta: f32) -> f32 {
        let a_eff = self.params.min_slit_half_width_m
            + (self.params.max_open_half_width_m - self.params.min_slit_half_width_m)
                * theta.clamp(0.0, 1.0).powf(0.85);
        (SOUND_SPEED_M_S / (TAU * a_eff.max(0.004))).clamp(40.0, 6000.0)
    }

    fn update_filters(&mut self) {
        let theta = self.current_pos;
        let open_frac = self.effective_open_fraction(theta);
        let closed_frac = 1.0 - open_frac;

        // 1. Internal cavity pressure buildup (+0 dB open -> +internal_buildup_db closed).
        //    Applied upstream of the wall/slit split so closing shutters naturally
        //    raises internal mid/HF SPL (Dal Moro Table 4.6).
        let buildup_db = self.params.internal_buildup_db * closed_frac.powf(1.2);
        self.cavity_coeffs = BiquadCoeffs::high_shelf(
            self.sample_rate,
            self.params.internal_buildup_hz,
            buildup_db,
            0.65,
        );

        // 2. Slit/aperture diffraction high-pass (ka = 1 sweeps down as shutters open).
        let slit_fc = self.slit_cutoff_hz(theta);
        self.slit_hp_coeffs = BiquadCoeffs::one_pole_highpass(self.sample_rate, slit_fc);

        // 3. Parallel energy-conserving path weights:
        //    - At theta = 0: pure wall path (`min_wall_gain * H_wall`), slit = 0.
        //    - At small theta (cracked slit): slit opens rapidly (`open_frac`), collapsing HF IL.
        //    - As theta -> 1: smoothly hands over to exact unity bypass (`open_bypass_weight -> 1`).
        let full_open_blend = ((theta - 0.80) / 0.20).clamp(0.0, 1.0);
        let active_box = 1.0 - full_open_blend;

        self.open_bypass_weight = full_open_blend;
        // Physical wall area scales linearly as (1 - theta), not (1 - A_eff):
        // cracking a tiny slit never reduces low-frequency transmission through the wooden walls.
        self.wall_weight = active_box * (1.0 - theta) * self.params.min_wall_gain;
        // Scale slit path so open_frac=1 reaches unity at HF and smoothly hands to bypass.
        self.slit_weight = active_box * open_frac;
    }

    /// Process a stereo buffer in-place (standard single-bus / wet-sample mode).
    /// Bit-clean transparent bypass when fully open (`pos >= 0.9999`).
    pub fn process_stereo(&mut self, left: &mut [f32], right: &mut [f32]) {
        let n = left.len().min(right.len());
        if n == 0 {
            return;
        }
        let prev_pos = self.current_pos;
        let max_step = self.params.max_slew_per_sec * (n as f32 / self.sample_rate);
        let delta = (self.target_pos - self.current_pos).clamp(-max_step, max_step);
        self.current_pos = (self.current_pos + delta).clamp(0.0, 1.0);

        // Exact transparent bypass when fully open.
        if self.current_pos >= 0.9999 && prev_pos >= 0.9999 {
            return;
        }

        let prev_wall = self.wall_weight;
        let prev_slit = self.slit_weight;
        let prev_bypass = self.open_bypass_weight;

        if (self.current_pos - prev_pos).abs() > 1e-6 {
            self.update_filters();
        }

        let inv_n = 1.0 / n as f32;
        for i in 0..n {
            let frac = i as f32 * inv_n;
            let w_wall = prev_wall + (self.wall_weight - prev_wall) * frac;
            let w_slit = prev_slit + (self.slit_weight - prev_slit) * frac;
            let w_byp = prev_bypass + (self.open_bypass_weight - prev_bypass) * frac;

            let xl = left[i];
            let xr = right[i];

            // Internal cavity pressure buildup.
            let cav_l = self.cavity_coeffs.process(&mut self.cavity_l, xl);
            let cav_r = self.cavity_coeffs.process(&mut self.cavity_r, xr);

            // Wall transmission path (mass-law shelf + Butterworth LP).
            let wl = self.wall_lp_coeffs.process(
                &mut self.wall_lp_l,
                self.wall_shelf_coeffs.process(&mut self.wall_shelf_l, cav_l),
            );
            let wr = self.wall_lp_coeffs.process(
                &mut self.wall_lp_r,
                self.wall_shelf_coeffs.process(&mut self.wall_shelf_r, cav_r),
            );

            // Aperture/slit diffraction path (+20 dB/dec below ka=1).
            let sl = self.slit_hp_coeffs.process(&mut self.slit_l, cav_l);
            let sr = self.slit_hp_coeffs.process(&mut self.slit_r, cav_r);

            left[i] = w_byp * xl + w_wall * wl + w_slit * sl;
            right[i] = w_byp * xr + w_wall * wr + w_slit * sr;
        }
    }

    /// Process a dry division bus into separate **direct** and **diffuse/room** sends.
    ///
    /// As shutters close, the direct path loses directional high frequencies much faster
    /// than the omnidirectional case/wall leakage entering the reverberant nave, naturally
    /// decreasing DRR / `C_80` to create the authentic sense of distance (Dal Moro 2023 pp. 70–72).
    #[allow(clippy::too_many_arguments)]
    pub fn process_stereo_split(
        &mut self,
        in_l: &[f32],
        in_r: &[f32],
        direct_l: &mut [f32],
        direct_r: &mut [f32],
        diffuse_l: &mut [f32],
        diffuse_r: &mut [f32],
    ) {
        let n = in_l
            .len()
            .min(in_r.len())
            .min(direct_l.len())
            .min(direct_r.len())
            .min(diffuse_l.len())
            .min(diffuse_r.len());
        if n == 0 {
            return;
        }
        let prev_pos = self.current_pos;
        let max_step = self.params.max_slew_per_sec * (n as f32 / self.sample_rate);
        let delta = (self.target_pos - self.current_pos).clamp(-max_step, max_step);
        self.current_pos = (self.current_pos + delta).clamp(0.0, 1.0);

        if self.current_pos >= 0.9999 && prev_pos >= 0.9999 {
            direct_l[..n].copy_from_slice(&in_l[..n]);
            direct_r[..n].copy_from_slice(&in_r[..n]);
            diffuse_l[..n].copy_from_slice(&in_l[..n]);
            diffuse_r[..n].copy_from_slice(&in_r[..n]);
            return;
        }

        let prev_wall = self.wall_weight;
        let prev_slit = self.slit_weight;
        let prev_bypass = self.open_bypass_weight;
        if (self.current_pos - prev_pos).abs() > 1e-6 {
            self.update_filters();
        }

        let inv_n = 1.0 / n as f32;
        for i in 0..n {
            let frac = i as f32 * inv_n;
            let w_wall = prev_wall + (self.wall_weight - prev_wall) * frac;
            let w_slit = prev_slit + (self.slit_weight - prev_slit) * frac;
            let w_byp = prev_bypass + (self.open_bypass_weight - prev_bypass) * frac;

            let xl = in_l[i];
            let xr = in_r[i];

            let cav_l = self.cavity_coeffs.process(&mut self.cavity_l, xl);
            let cav_r = self.cavity_coeffs.process(&mut self.cavity_r, xr);

            let wl = self.wall_lp_coeffs.process(
                &mut self.wall_lp_l,
                self.wall_shelf_coeffs.process(&mut self.wall_shelf_l, cav_l),
            );
            let wr = self.wall_lp_coeffs.process(
                &mut self.wall_lp_r,
                self.wall_shelf_coeffs.process(&mut self.wall_shelf_r, cav_r),
            );

            let sl = self.slit_hp_coeffs.process(&mut self.slit_l, cav_l);
            let sr = self.slit_hp_coeffs.process(&mut self.slit_r, cav_r);

            // Direct sound beams primarily through the open aperture (+ weak wall direct leakage).
            direct_l[i] = w_byp * xl + 0.55 * w_wall * wl + w_slit * sl;
            direct_r[i] = w_byp * xr + 0.55 * w_wall * wr + w_slit * sr;

            // Diffuse nave send collects full wall/top/side leakage + aperture energy -> lower DRR when closed.
            diffuse_l[i] = w_byp * xl + 1.35 * w_wall * wl + w_slit * sl;
            diffuse_r[i] = w_byp * xr + 1.35 * w_wall * wr + w_slit * sr;
        }
    }
}

/// Measure steady-state insertion loss (dB relative to open box) of a `SwellBoxParams`
/// configuration at a given shutter opening `theta` and sine frequency `freq_hz`.
pub fn measure_insertion_loss_db(params: SwellBoxParams, theta: f32, freq_hz: f32) -> f32 {
    let sr = 48_000.0;
    let mut sw = SwellBoxProcessor::with_params(sr, params, theta);
    let n = 8192usize;
    let mut l: Vec<f32> = (0..n).map(|i| (TAU * freq_hz * i as f32 / sr).sin()).collect();
    let mut r = l.clone();
    sw.process_stereo(&mut l, &mut r);
    let rms = (l[2048..].iter().map(|v| v * v).sum::<f32>() / (n - 2048) as f32).sqrt();
    let ref_rms = std::f32::consts::FRAC_1_SQRT_2;
    -20.0 * (rms / ref_rms).max(1e-7).log10()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_swell_box_is_exact_transparent_bypass() {
        let mut sw = SwellBoxProcessor::with_params(48_000.0, SwellBoxParams::default(), 1.0);
        let orig: Vec<f32> = (0..256).map(|i| (i as f32 * 0.13).sin()).collect();
        let mut l = orig.clone();
        let mut r = orig.clone();
        sw.process_stereo(&mut l, &mut r);
        assert_eq!(l, orig);
        assert_eq!(r, orig);
    }

    #[test]
    fn closed_swell_box_attenuates_highs_more_than_lows() {
        let p = SwellBoxParams::default();
        let il_lo = measure_insertion_loss_db(p, 0.0, 125.0);
        let il_hi = measure_insertion_loss_db(p, 0.0, 4000.0);
        assert!(
            il_hi > il_lo + 14.0,
            "expected >14 dB stronger HF IL than LF when closed (LF={il_lo:.1} dB, HF={il_hi:.1} dB)"
        );
    }

    #[test]
    fn dal_moro_slit_collapse_and_halfway_open_behavior() {
        let p = SwellBoxParams::default();
        let il_closed_4k = measure_insertion_loss_db(p, 0.0, 4000.0);
        let il_slit_4k = measure_insertion_loss_db(p, 0.04, 4000.0);
        let il_half_1k = measure_insertion_loss_db(p, 0.50, 1000.0);

        // Dal Moro Fig. 3.14: cracking a narrow slit collapses HF IL by 10–25 dB.
        assert!(
            il_closed_4k - il_slit_4k >= 12.0,
            "narrow slit must collapse 4 kHz IL by >=12 dB (closed={il_closed_4k:.1} dB, slit={il_slit_4k:.1} dB)"
        );
        // Dal Moro Fig. 4.20: halfway-open shutters are within ~3 dB of fully open.
        assert!(
            il_half_1k < 3.5,
            "halfway-open IL at 1 kHz should be modest (<3.5 dB), got {il_half_1k:.1} dB"
        );
    }

    #[test]
    fn closing_swell_box_lowers_direct_to_diffuse_ratio() {
        let sr = 48_000.0;
        let n = 4096usize;
        let inp: Vec<f32> = (0..n).map(|i| (TAU * 500.0 * i as f32 / sr).sin()).collect();

        let drr_db = |theta: f32| {
            let mut sw = SwellBoxProcessor::with_params(sr, SwellBoxParams::default(), theta);
            let (mut dl, mut dr, mut fl, mut fr) = (vec![0.0; n], vec![0.0; n], vec![0.0; n], vec![0.0; n]);
            sw.process_stereo_split(&inp, &inp, &mut dl, &mut dr, &mut fl, &mut fr);
            let e_dir: f32 = dl[1024..].iter().map(|x| x * x).sum();
            let e_dif: f32 = fl[1024..].iter().map(|x| x * x).sum();
            10.0 * (e_dir / e_dif.max(1e-12)).log10()
        };

        let drr_open = drr_db(1.0);
        let drr_closed = drr_db(0.0);
        assert!(
            drr_closed < drr_open - 4.0,
            "closing box should drop DRR by >4 dB for distance perception (open={drr_open:.2} dB, closed={drr_closed:.2} dB)"
        );
    }
}
