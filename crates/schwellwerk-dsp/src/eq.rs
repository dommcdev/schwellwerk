//! Real-time-safe 3-band stereo mastering EQ for room/headphone voicing.
//!
//! Uses Robert Bristow-Johnson (RBJ) Audio EQ Cookbook biquads (Direct Form II
//! Transposed, denormal-flushed) with strict zero-cost bypass when flat (`0 dB`).
//! - Low shelf at `85 Hz` (16'/32' pedal weight & room bass balance)
//! - Mid peaking at `900 Hz`, `Q = 0.75` (principal/chorus presence)
//! - High shelf at `4200 Hz` (chiff/mixture brilliance & headphone warmth)

use crate::flush_denormal;
use std::f64::consts::TAU;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct MasterEqParams {
    pub low_db: f32,
    pub mid_db: f32,
    pub high_db: f32,
}

impl MasterEqParams {
    #[inline]
    pub fn is_flat(self) -> bool {
        self.low_db.abs() < 0.05 && self.mid_db.abs() < 0.05 && self.high_db.abs() < 0.05
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1_l: f32,
    z2_l: f32,
    z1_r: f32,
    z2_r: f32,
}

impl Biquad {
    fn identity() -> Self {
        Self {
            b0: 1.0,
            ..Default::default()
        }
    }

    fn set_low_shelf(&mut self, sr: f64, freq_hz: f64, gain_db: f64) {
        if gain_db.abs() < 0.05 {
            self.b0 = 1.0;
            self.b1 = 0.0;
            self.b2 = 0.0;
            self.a1 = 0.0;
            self.a2 = 0.0;
            return;
        }
        let a = 10.0_f64.powf(gain_db / 40.0);
        let w0 = TAU * (freq_hz / sr).clamp(0.0002, 0.45);
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let alpha = sin_w0 * 0.5 * std::f64::consts::SQRT_2; // S = 1.0
        let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;

        let b0 = a * ((a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha);
        let b1 = 2.0 * a * ((a - 1.0) - (a + 1.0) * cos_w0);
        let b2 = a * ((a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha);
        let a0 = (a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha;
        let a1 = -2.0 * ((a - 1.0) + (a + 1.0) * cos_w0);
        let a2 = (a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha;

        self.b0 = (b0 / a0) as f32;
        self.b1 = (b1 / a0) as f32;
        self.b2 = (b2 / a0) as f32;
        self.a1 = (a1 / a0) as f32;
        self.a2 = (a2 / a0) as f32;
    }

    fn set_peaking(&mut self, sr: f64, freq_hz: f64, q: f64, gain_db: f64) {
        if gain_db.abs() < 0.05 {
            self.b0 = 1.0;
            self.b1 = 0.0;
            self.b2 = 0.0;
            self.a1 = 0.0;
            self.a2 = 0.0;
            return;
        }
        let a = 10.0_f64.powf(gain_db / 40.0);
        let w0 = TAU * (freq_hz / sr).clamp(0.0002, 0.45);
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * q);

        let b0 = 1.0 + alpha * a;
        let b1 = -2.0 * cos_w0;
        let b2 = 1.0 - alpha * a;
        let a0 = 1.0 + alpha / a;
        let a1 = -2.0 * cos_w0;
        let a2 = 1.0 - alpha / a;

        self.b0 = (b0 / a0) as f32;
        self.b1 = (b1 / a0) as f32;
        self.b2 = (b2 / a0) as f32;
        self.a1 = (a1 / a0) as f32;
        self.a2 = (a2 / a0) as f32;
    }

    fn set_high_shelf(&mut self, sr: f64, freq_hz: f64, gain_db: f64) {
        if gain_db.abs() < 0.05 {
            self.b0 = 1.0;
            self.b1 = 0.0;
            self.b2 = 0.0;
            self.a1 = 0.0;
            self.a2 = 0.0;
            return;
        }
        let a = 10.0_f64.powf(gain_db / 40.0);
        let w0 = TAU * (freq_hz / sr).clamp(0.0002, 0.45);
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let alpha = sin_w0 * 0.5 * std::f64::consts::SQRT_2;
        let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;

        let b0 = a * ((a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha);
        let b1 = -2.0 * a * ((a - 1.0) + (a + 1.0) * cos_w0);
        let b2 = a * ((a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha);
        let a0 = (a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha;
        let a1 = 2.0 * ((a - 1.0) - (a + 1.0) * cos_w0);
        let a2 = (a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha;

        self.b0 = (b0 / a0) as f32;
        self.b1 = (b1 / a0) as f32;
        self.b2 = (b2 / a0) as f32;
        self.a1 = (a1 / a0) as f32;
        self.a2 = (a2 / a0) as f32;
    }

    #[inline]
    fn process_stereo_sample(&mut self, xl: f32, xr: f32) -> (f32, f32) {
        let yl = self.b0 * xl + self.z1_l;
        self.z1_l = flush_denormal(self.b1 * xl - self.a1 * yl + self.z2_l);
        self.z2_l = flush_denormal(self.b2 * xl - self.a2 * yl);

        let yr = self.b0 * xr + self.z1_r;
        self.z1_r = flush_denormal(self.b1 * xr - self.a1 * yr + self.z2_r);
        self.z2_r = flush_denormal(self.b2 * xr - self.a2 * yr);
        (yl, yr)
    }
}

/// 3-band stereo mastering EQ (`85 Hz` low shelf, `900 Hz` mid bell, `4.2 kHz` high shelf).
#[derive(Debug, Clone)]
pub struct MasterEq {
    sample_rate: f64,
    params: MasterEqParams,
    low: Biquad,
    mid: Biquad,
    high: Biquad,
}

impl MasterEq {
    pub fn new(sample_rate: f64) -> Self {
        Self {
            sample_rate: sample_rate.max(8000.0),
            params: MasterEqParams::default(),
            low: Biquad::identity(),
            mid: Biquad::identity(),
            high: Biquad::identity(),
        }
    }

    pub fn set_sample_rate(&mut self, sample_rate: f64) {
        self.sample_rate = sample_rate.max(8000.0);
        self.set_params(self.params);
    }

    /// Recompute biquad coefficients in-place (zero allocation, RT-safe).
    pub fn set_params(&mut self, mut p: MasterEqParams) {
        p.low_db = p.low_db.clamp(-12.0, 12.0);
        p.mid_db = p.mid_db.clamp(-12.0, 12.0);
        p.high_db = p.high_db.clamp(-12.0, 12.0);
        self.params = p;
        self.low.set_low_shelf(self.sample_rate, 85.0, p.low_db as f64);
        self.mid.set_peaking(self.sample_rate, 900.0, 0.75, p.mid_db as f64);
        self.high.set_high_shelf(self.sample_rate, 4200.0, p.high_db as f64);
    }

    /// Process stereo buffers in-place. Strictly bit-identical zero-cost bypass when flat.
    #[inline]
    pub fn process_stereo(&mut self, left: &mut [f32], right: &mut [f32]) {
        if self.params.is_flat() {
            return;
        }
        let n = left.len().min(right.len());
        for i in 0..n {
            let (l, r) = self.low.process_stereo_sample(left[i], right[i]);
            let (l, r) = self.mid.process_stereo_sample(l, r);
            let (l, r) = self.high.process_stereo_sample(l, r);
            left[i] = l;
            right[i] = r;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flat_eq_is_exact_bypass_and_shelves_boost_target_bands() {
        let mut eq = MasterEq::new(48_000.0);
        let mut l = [0.25_f32, -0.5, 0.75, 0.1];
        let mut r = [-0.1_f32, 0.4, -0.2, 0.8];
        let orig_l = l;
        let orig_r = r;
        eq.process_stereo(&mut l, &mut r);
        assert_eq!(l, orig_l);
        assert_eq!(r, orig_r);

        // +6 dB low shelf at 85 Hz should boost a 40 Hz sine by ~+5.5..+6.1 dB.
        eq.set_params(MasterEqParams {
            low_db: 6.0,
            mid_db: 0.0,
            high_db: 0.0,
        });
        let n = 4800usize;
        let mut sl: Vec<f32> = (0..n)
            .map(|i| (TAU as f32 * 40.0 * i as f32 / 48_000.0).sin())
            .collect();
        let mut sr = sl.clone();
        eq.process_stereo(&mut sl, &mut sr);
        let peak_out = sl[2400..].iter().map(|x| x.abs()).fold(0.0_f32, f32::max);
        let gain_db = 20.0 * peak_out.log10();
        assert!(
            (gain_db - 5.6).abs() < 0.7,
            "expected ~+5.6 dB at 40 Hz, got {gain_db:+.2} dB"
        );
    }
}
