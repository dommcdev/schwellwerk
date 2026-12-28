//! Hybrid spectral/harmonic sustain analyzer and real-time additive synthesizer
//! for well-behaved flue organ pipes.
//!
//! Grounded in `schwellwerk-research/14-hybrid-spectral-modeling.md` and
//! `schwellwerk-research/deep-dives/flue-pressure.md`:
//! - Analyzes the steady-state loop of a recorded flue pipe offline into a compact
//!   stereo complex harmonic model (up to `MAX_HARMONICS = 32`, ~540 bytes per pipe),
//!   referenced strictly to `loop_start` so attack-to-sustain handoff is phase-locked.
//! - Measures harmonicity (`E_harm / E_total`) and automatically rejects inharmonic
//!   mixtures, noisy/percussive stops, or reeds so only well-behaved flues use
//!   modeled sustain.
//! - Uses a coupled trigonometric recurrence (`1 sin/cos` per sample for all 32
//!   harmonics), automatic Nyquist truncation (zero aliasing), subtle stereo
//!   mouth-breath residual noise, and physically grounded per-partial wind-pressure
//!   spectral tilt (`flue-pressure.md`).
//! - Strictly allocation-free and lock-free during real-time playback.

use std::f64::consts::TAU;

/// Maximum number of stereo harmonics per flue pipe (32 × 16 B = 512 B).
pub const MAX_HARMONICS: usize = 32;

/// Minimum fraction of loop energy explained by the harmonic model required to
/// qualify a flue pipe for hybrid spectral sustain (rejects mixtures & noisy stops).
pub const MIN_HARMONICITY: f32 = 0.70;

#[derive(Debug, Clone, Copy, Default)]
pub struct StereoHarmonic {
    /// Cosine (`re`) and negative-sine (`im`) Fourier amplitudes for Left channel
    /// such that `x_L(θ) = Σ (re_l * cos(kθ) - im_l * sin(kθ))`.
    pub re_l: f32,
    pub im_l: f32,
    pub re_r: f32,
    pub im_r: f32,
}

/// Compact offline-analyzed harmonic sustain representation of a single flue pipe.
#[derive(Debug, Clone)]
pub struct SpectralSustainModel {
    /// Refined fundamental frequency of the recorded loop in Hz.
    pub f0_hz: f64,
    /// Number of active harmonics (`1..=MAX_HARMONICS`).
    pub num_harmonics: usize,
    /// Complex stereo harmonic coefficients referenced to `phase = 0` at `loop_start`.
    pub harmonics: [StereoHarmonic; MAX_HARMONICS],
    /// Fraction of loop energy captured by the harmonic model (`0.0..=1.0`).
    pub harmonicity: f32,
    /// Residual RMS level for subtle stereo mouth-breath air texture.
    pub breath_rms: f32,
    /// Source loop start frame where `phase = 0.0` is phase-locked.
    pub anchor_frame: usize,
}

/// Evaluate total stereo harmonic energy over `[0..n_frames]` at candidate fundamental `f0_hz`
/// using an exact integer number of fundamental cycles (eliminating DFT leakage).
fn eval_candidate_f0(
    samples: &[f32],
    channels: usize,
    sample_rate: f64,
    f0_hz: f64,
    max_harm: usize,
) -> (f64, usize) {
    let total_frames = samples.len() / channels.max(1);
    let period = sample_rate / f0_hz;
    let max_cycles = ((total_frames as f64) / period).floor() as usize;
    if max_cycles == 0 {
        return (0.0, 0);
    }
    // Cap analysis window to ~200 ms (~9600 frames @ 48 kHz) for fast load-time analysis.
    let cap_cycles = (((0.20 * sample_rate) / period).floor() as usize).max(2);
    let cycles = max_cycles.min(cap_cycles);
    let win_frames = ((cycles as f64) * period).round() as usize;
    let n = win_frames.min(total_frames);
    if n < 32 {
        return (0.0, 0);
    }

    // Score using first 6 harmonics (strongest pitch discriminators, fast to evaluate).
    let probe_h = max_harm.min(6);
    let mut energy = 0.0_f64;
    let inv_n = 1.0 / n as f64;
    let w0 = TAU * f0_hz / sample_rate;

    for k in 1..=probe_h {
        let wk = w0 * k as f64;
        if wk >= std::f64::consts::PI * 0.92 {
            break;
        }
        // Goertzel / trig recurrence for exact O(N) projection at frequency wk.
        let cos_w = wk.cos();
        let sin_w = wk.sin();
        let (mut c, mut s) = (1.0_f64, 0.0_f64);
        let (mut re_l, mut im_l, mut re_r, mut im_r) = (0.0_f64, 0.0_f64, 0.0_f64, 0.0_f64);
        for i in 0..n {
            let xl = samples[i * channels] as f64;
            let xr = if channels >= 2 {
                samples[i * channels + 1] as f64
            } else {
                xl
            };
            re_l += xl * c;
            im_l -= xl * s;
            re_r += xr * c;
            im_r -= xr * s;
            let nc = c * cos_w - s * sin_w;
            let ns = s * cos_w + c * sin_w;
            c = nc;
            s = ns;
        }
        let scale = 2.0 * inv_n;
        re_l *= scale;
        im_l *= scale;
        re_r *= scale;
        im_r *= scale;
        energy += re_l * re_l + im_l * im_l + re_r * re_r + im_r * im_r;
    }
    (energy, n)
}

/// Analyze a recorded flue pipe's steady-state loop (`samples` starting at `anchor_frame`)
/// and construct a `SpectralSustainModel` if its harmonicity meets `MIN_HARMONICITY`.
///
/// `approx_f0_hz` is the nominal pitch from MIDI note + harmonic number + ODF/WAV pitch metadata.
pub fn analyze_flue_loop(
    samples: &[f32],
    channels: usize,
    sample_rate: u32,
    approx_f0_hz: f64,
    anchor_frame: usize,
) -> Option<SpectralSustainModel> {
    let ch = channels.max(1);
    let total_frames = samples.len() / ch;
    let sr = sample_rate as f64;
    if total_frames < 128 || approx_f0_hz < 20.0 || approx_f0_hz > sr * 0.22 {
        return None;
    }

    let max_h = ((sr * 0.44) / approx_f0_hz).floor() as usize;
    let num_harmonics = max_h.clamp(1, MAX_HARMONICS);

    // 1. Coarse grid search ±60 cents in 10-cent steps around nominal pitch.
    let mut best_f0 = approx_f0_hz;
    let mut best_e = -1.0_f64;
    for step in -6..=6 {
        let cand = approx_f0_hz * 2.0_f64.powf((step as f64 * 10.0) / 1200.0);
        let (e, _) = eval_candidate_f0(samples, ch, sr, cand, num_harmonics);
        if e > best_e {
            best_e = e;
            best_f0 = cand;
        }
    }

    // 2. Golden-section refinement within ±12 cents to < 0.05 cent accuracy.
    let mut lo = best_f0 * 2.0_f64.powf(-12.0 / 1200.0);
    let mut hi = best_f0 * 2.0_f64.powf(12.0 / 1200.0);
    const INV_PHI: f64 = 0.618_033_988_749_894_9;
    let mut c1 = hi - (hi - lo) * INV_PHI;
    let mut c2 = lo + (hi - lo) * INV_PHI;
    let mut f1 = eval_candidate_f0(samples, ch, sr, c1, num_harmonics).0;
    let mut f2 = eval_candidate_f0(samples, ch, sr, c2, num_harmonics).0;
    for _ in 0..14 {
        if f1 > f2 {
            hi = c2;
            c2 = c1;
            f2 = f1;
            c1 = hi - (hi - lo) * INV_PHI;
            f1 = eval_candidate_f0(samples, ch, sr, c1, num_harmonics).0;
        } else {
            lo = c1;
            c1 = c2;
            f1 = f2;
            c2 = lo + (hi - lo) * INV_PHI;
            f2 = eval_candidate_f0(samples, ch, sr, c2, num_harmonics).0;
        }
    }
    let f0_hz = 0.5 * (lo + hi);

    // 3. Extract all harmonics over an exact integer number of cycles starting at index 0.
    let period = sr / f0_hz;
    let max_cycles = ((total_frames as f64) / period).floor() as usize;
    if max_cycles == 0 {
        return None;
    }
    let cap_cycles = (((0.25 * sr) / period).floor() as usize).max(2);
    let cycles = max_cycles.min(cap_cycles);
    let n = (((cycles as f64) * period).round() as usize).min(total_frames);
    if n < 32 {
        return None;
    }

    // Total signal energy over the exact window (excluding DC).
    let (mut mean_l, mut mean_r) = (0.0_f64, 0.0_f64);
    for i in 0..n {
        let xl = samples[i * ch] as f64;
        let xr = if ch >= 2 { samples[i * ch + 1] as f64 } else { xl };
        mean_l += xl;
        mean_r += xr;
    }
    mean_l /= n as f64;
    mean_r /= n as f64;

    let mut total_var = 0.0_f64;
    for i in 0..n {
        let xl = samples[i * ch] as f64 - mean_l;
        let xr = (if ch >= 2 { samples[i * ch + 1] as f64 } else { samples[i * ch] as f64 }) - mean_r;
        total_var += xl * xl + xr * xr;
    }
    total_var /= n as f64; // sum of L and R variances
    if total_var < 1e-10 {
        return None;
    }

    let mut harmonics = [StereoHarmonic::default(); MAX_HARMONICS];
    let mut harm_var = 0.0_f64;
    let w0 = TAU * f0_hz / sr;
    let scale = 2.0 / n as f64;
    let mut actual_harmonics = 0usize;

    for k in 1..=num_harmonics {
        let wk = w0 * k as f64;
        if wk >= std::f64::consts::PI * 0.92 {
            break;
        }
        let cos_w = wk.cos();
        let sin_w = wk.sin();
        let (mut c, mut s) = (1.0_f64, 0.0_f64);
        let (mut re_l, mut im_l, mut re_r, mut im_r) = (0.0_f64, 0.0_f64, 0.0_f64, 0.0_f64);
        for i in 0..n {
            let xl = samples[i * ch] as f64 - mean_l;
            let xr =
                (if ch >= 2 { samples[i * ch + 1] as f64 } else { samples[i * ch] as f64 }) - mean_r;
            re_l += xl * c;
            im_l -= xl * s;
            re_r += xr * c;
            im_r -= xr * s;
            let nc = c * cos_w - s * sin_w;
            let ns = s * cos_w + c * sin_w;
            c = nc;
            s = ns;
        }
        re_l *= scale;
        im_l *= scale;
        re_r *= scale;
        im_r *= scale;

        harmonics[k - 1] = StereoHarmonic {
            re_l: re_l as f32,
            im_l: im_l as f32,
            re_r: re_r as f32,
            im_r: im_r as f32,
        };
        // Variance of A*cos(wt) + B*sin(wt) is 0.5 * (A^2 + B^2).
        harm_var += 0.5 * (re_l * re_l + im_l * im_l + re_r * re_r + im_r * im_r);
        actual_harmonics = k;
    }

    let harmonicity = (harm_var / total_var).clamp(0.0, 1.0) as f32;
    if harmonicity < MIN_HARMONICITY || actual_harmonics == 0 {
        return None;
    }

    let residual_var = (total_var - harm_var).max(0.0) * 0.5;
    let breath_rms = (residual_var.sqrt() as f32).min(0.08);

    Some(SpectralSustainModel {
        f0_hz,
        num_harmonics: actual_harmonics,
        harmonics,
        harmonicity,
        breath_rms,
        anchor_frame,
    })
}

/// Real-time allocation-free per-voice harmonic sustain oscillator state.
#[derive(Debug, Clone)]
pub struct SpectralSustainOsc {
    /// Continuous fundamental phase in `[0, 2π)` (`f64` for sub-millicent precision).
    pub phase_rad: f64,
    /// Crossfade progress (`0.0` = recorded attack sample, `1.0` = 100% spectral sustain).
    pub blend: f32,
    /// Deterministic xorshift64 PRNG for subtle uncorrelated stereo mouth-breath air floor.
    noise_state: u64,
    /// 1-pole high-pass / gentle air shaping state for mouth breath.
    breath_lp_l: f32,
    breath_lp_r: f32,
}

impl Default for SpectralSustainOsc {
    fn default() -> Self {
        Self {
            phase_rad: 0.0,
            blend: 0.0,
            noise_state: 0x243F_6A88_85A3_08D3,
            breath_lp_l: 0.0,
            breath_lp_r: 0.0,
        }
    }
}

impl SpectralSustainOsc {
    #[inline]
    pub fn reset(&mut self, seed: u64) {
        self.phase_rad = 0.0;
        self.blend = 0.0;
        self.noise_state = seed | 1;
        self.breath_lp_l = 0.0;
        self.breath_lp_r = 0.0;
    }

    #[inline]
    fn next_white(&mut self) -> f32 {
        let mut x = self.noise_state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.noise_state = x;
        ((x >> 40) as f32 / ((1u64 << 24) as f32)) * 2.0 - 1.0
    }

    /// Synthesize one stereo sample from `model` at instantaneous fundamental `inst_f0_hz`,
    /// applying physical per-harmonic wind-pressure tilt (`pressure_rel_dp` in `-0.2..+0.2`).
    ///
    /// Uses coupled trig recurrence: only ONE `(cos, sin)` call per sample for all harmonics!
    #[inline]
    pub fn step_sample(
        &mut self,
        model: &SpectralSustainModel,
        inst_f0_hz: f64,
        sample_rate: f64,
        pressure_rel_dp: f32,
    ) -> (f32, f32) {
        let th = self.phase_rad;
        let (s1, c1) = th.sin_cos();
        let c1 = c1 as f32;
        let s1 = s1 as f32;

        // Automatic zero-aliasing Nyquist cutoff.
        let max_k = ((sample_rate * 0.45) / inst_f0_hz.max(10.0)).floor() as usize;
        let k_limit = model.num_harmonics.min(max_k).min(MAX_HARMONICS);

        // Physical flue wind-pressure brightness slope (`flue-pressure.md`):
        // higher partials gain/lose more energy with driving pressure than the fundamental.
        let p_slope = (pressure_rel_dp * 0.14).clamp(-0.08, 0.08);

        let mut ck = c1;
        let mut sk = s1;
        let mut sum_l = 0.0_f32;
        let mut sum_r = 0.0_f32;

        for k in 0..k_limit {
            let h = &model.harmonics[k];
            let p_weight = (1.0 + p_slope * k as f32).clamp(0.35, 1.8);
            sum_l += (h.re_l * ck - h.im_l * sk) * p_weight;
            sum_r += (h.re_r * ck - h.im_r * sk) * p_weight;

            let next_c = ck * c1 - sk * s1;
            let next_s = sk * c1 + ck * s1;
            ck = next_c;
            sk = next_s;
        }

        // Subtle high-passed stereo mouth-breath texture scaled to analyzed residual RMS.
        if model.breath_rms > 1e-5 {
            let nl = self.next_white();
            let nr = self.next_white();
            self.breath_lp_l += 0.15 * (nl - self.breath_lp_l);
            self.breath_lp_r += 0.15 * (nr - self.breath_lp_r);
            let hp_l = nl - self.breath_lp_l;
            let hp_r = nr - self.breath_lp_r;
            // Keep breath floor subtle (30% of full loop residual, since much of wet residual is room).
            let b_gain = model.breath_rms * 0.30;
            sum_l += hp_l * b_gain;
            sum_r += hp_r * b_gain;
        }

        self.phase_rad = (th + TAU * inst_f0_hz / sample_rate).rem_euclid(TAU);
        (sum_l, sum_r)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn analyzes_and_reconstructs_stereo_flue_loop_with_high_snr_and_exact_phase() {
        let sr = 48_000u32;
        let true_f0 = 261.95_f64; // slightly sharp C4 (+2.15 cents)
        let n_frames = 16_384usize;
        let mut buf = vec![0.0_f32; n_frames * 2];

        // Synthetic realistic stereo flue with 10 harmonics + slight inter-channel phase shift
        for i in 0..n_frames {
            let th = TAU * true_f0 * i as f64 / sr as f64;
            let mut l = 0.0_f64;
            let mut r = 0.0_f64;
            for k in 1..=10 {
                let amp = 0.5 / (k as f64).powf(1.3);
                l += amp * (k as f64 * th + 0.3 * k as f64).cos();
                r += amp * 0.92 * (k as f64 * th + 0.3 * k as f64 + 0.18).cos();
            }
            buf[i * 2] = l as f32;
            buf[i * 2 + 1] = r as f32;
        }

        // Supply approximate pitch off by 15 cents (260.0 Hz) -> analyzer must refine accurately!
        let model = analyze_flue_loop(&buf, 2, sr, 260.0, 0).expect("should qualify as clean flue");
        let pitch_err_cents = (1200.0 * (model.f0_hz / true_f0).log2()).abs();
        assert!(
            pitch_err_cents < 0.08,
            "expected < 0.08 cent pitch accuracy, got {pitch_err_cents:.4} c (f0={:.4})",
            model.f0_hz
        );
        assert!(
            model.harmonicity > 0.98,
            "expected > 0.98 harmonicity, got {:.4}",
            model.harmonicity
        );

        // Reconstruct from phase = 0.0 and verify > 45 dB SNR (exact phase lock at t=0!).
        let mut osc = SpectralSustainOsc::default();
        osc.reset(1);
        let mut sig_e = 0.0_f64;
        let mut err_e = 0.0_f64;
        for i in 0..4096 {
            let (sl, sr_v) = osc.step_sample(&model, model.f0_hz, sr as f64, 0.0);
            let rl = buf[i * 2];
            let rr = buf[i * 2 + 1];
            sig_e += (rl * rl + rr * rr) as f64;
            err_e += ((sl - rl).powi(2) + (sr_v - rr).powi(2)) as f64;
        }
        let snr_db = 10.0 * (sig_e / err_e.max(1e-18)).log10();
        assert!(
            snr_db > 45.0,
            "expected > 45 dB phase-locked reconstruction SNR, got {snr_db:.2} dB"
        );
    }

    #[test]
    fn rejects_noisy_or_percussive_non_harmonic_loops() {
        let sr = 48_000u32;
        let n_frames = 8192usize;
        let mut buf = vec![0.0_f32; n_frames * 2];
        let mut s = 0x1234_5678_9ABC_DEF1_u64;
        for x in &mut buf {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            *x = ((s >> 40) as f32 / ((1u64 << 24) as f32)) * 2.0 - 1.0;
        }
        assert!(
            analyze_flue_loop(&buf, 2, sr, 440.0, 0).is_none(),
            "white noise must be rejected by harmonicity gate"
        );
    }

    #[test]
    fn pressure_tilt_darkens_high_harmonics_more_than_fundamental() {
        let mut harmonics = [StereoHarmonic::default(); MAX_HARMONICS];
        harmonics[0] = StereoHarmonic { re_l: 1.0, im_l: 0.0, re_r: 1.0, im_r: 0.0 };
        harmonics[7] = StereoHarmonic { re_l: 0.5, im_l: 0.0, re_r: 0.5, im_r: 0.0 };
        let model = SpectralSustainModel {
            f0_hz: 440.0,
            num_harmonics: 8,
            harmonics,
            harmonicity: 1.0,
            breath_rms: 0.0,
            anchor_frame: 0,
        };
        let mut osc_nom = SpectralSustainOsc::default();
        let mut osc_sag = SpectralSustainOsc::default();
        let mut e_nom = 0.0_f64;
        let mut e_sag = 0.0_f64;
        for _ in 0..2048 {
            let (l0, _) = osc_nom.step_sample(&model, 440.0, 48_000.0, 0.0);
            let (l1, _) = osc_sag.step_sample(&model, 440.0, 48_000.0, -0.15);
            e_nom += (l0 * l0) as f64;
            e_sag += (l1 * l1) as f64;
        }
        assert!(e_sag < e_nom, "negative pressure sag must darken upper harmonic energy");
    }
}
