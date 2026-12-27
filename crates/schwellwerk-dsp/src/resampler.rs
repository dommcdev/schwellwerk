//! High-precision band-limited polyphase Kaiser-windowed sinc resampler.
//!
//! Design targets (fixing GrandOrgue's 13-bit quantized 8-tap Lanczos):
//! - Continuous `f64` phase accumulator: < 0.0001 cent pitch error at any
//!   sample-rate ratio and click-free continuous FM (wind sag, tremulant).
//! - Precomputed Kaiser-windowed sinc banks (32 taps, 256 fractional phases
//!   with linear phase interpolation) across multiple anti-aliasing cutoffs so
//!   upward pitch transposition stays >95 dB alias-free.
//! - Shared phase accumulator across stereo/multichannel perspectives so
//!   inter-channel phase coherence is preserved exactly.

use std::f64::consts::PI;

/// Quality tier for per-voice interpolation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ResamplerQuality {
    /// 4-tap Catmull-Rom cubic Hermite (fast fallback, minimal anti-aliasing).
    FastHermite,
    /// 16-tap Kaiser-windowed sinc with multi-cutoff anti-aliasing.
    Balanced16,
    /// 32-tap Kaiser-windowed sinc (`beta = 10.5`) with multi-cutoff anti-aliasing.
    #[default]
    Reference32,
}

const PHASES: usize = 256;
const MAX_TAPS: usize = 32;

/// Modified Bessel function of the first kind, order 0 (`I_0(x)`), for Kaiser window.
fn bessel_i0(x: f64) -> f64 {
    let mut sum = 1.0;
    let mut term = 1.0;
    let half_x = 0.5 * x;
    for k in 1..=30 {
        term *= (half_x / k as f64).powi(2);
        sum += term;
        if term < 1e-16 * sum {
            break;
        }
    }
    sum
}

/// One polyphase table for a specific cutoff fraction and tap count.
#[derive(Debug, Clone)]
struct PolyphaseTable {
    taps: usize,
    /// Cutoff fraction of source Nyquist (0.0 < cutoff <= 1.0).
    cutoff: f64,
    /// `(PHASES + 1)` rows of `taps` coefficients (extra row at phase=1.0 for safe lerp).
    coeffs: Vec<f32>,
}

impl PolyphaseTable {
    fn build(taps: usize, cutoff: f64, beta: f64) -> Self {
        assert!(taps.is_multiple_of(2) && taps <= MAX_TAPS);
        let half = (taps / 2) as isize;
        let inv_i0 = 1.0 / bessel_i0(beta);
        let mut coeffs = vec![0.0_f32; (PHASES + 1) * taps];

        for p in 0..=PHASES {
            let frac = p as f64 / PHASES as f64;
            let mut sum = 0.0_f64;
            let mut row = [0.0_f64; MAX_TAPS];

            for (i, slot) in row.iter_mut().take(taps).enumerate() {
                let offset = (i as isize - half + 1) as f64 - frac;
                let norm = offset / (half as f64);
                let win = if norm.abs() >= 1.0 {
                    0.0
                } else {
                    bessel_i0(beta * (1.0 - norm * norm).sqrt()) * inv_i0
                };
                let x = offset * cutoff;
                let sinc = if x.abs() < 1e-12 {
                    cutoff
                } else {
                    cutoff * (PI * x).sin() / (PI * x)
                };
                let val = sinc * win;
                *slot = val;
                sum += val;
            }

            // Normalize DC gain of each phase row to unity to avoid amplitude ripple.
            let inv_sum = if sum.abs() > 1e-12 { 1.0 / sum } else { 1.0 };
            let base = p * taps;
            for i in 0..taps {
                coeffs[base + i] = (row[i] * inv_sum) as f32;
            }
        }

        Self {
            taps,
            cutoff,
            coeffs,
        }
    }

    /// Interpolate a stereo (interleaved `channels = 2`) frame at `pos` with
    /// linear interpolation between adjacent polyphase rows.
    #[inline]
    fn sample_stereo(&self, interleaved: &[f32], num_frames: usize, pos: f64) -> (f32, f32) {
        let base_idx = pos.floor() as isize;
        let frac = pos - base_idx as f64;
        let p_scaled = frac * PHASES as f64;
        let p0 = (p_scaled as usize).min(PHASES - 1);
        let alpha = (p_scaled - p0 as f64) as f32;

        let taps = self.taps;
        let half = (taps / 2) as isize;
        let row0 = &self.coeffs[p0 * taps..(p0 + 1) * taps];
        let row1 = &self.coeffs[(p0 + 1) * taps..(p0 + 2) * taps];

        let mut acc_l = 0.0_f32;
        let mut acc_r = 0.0_f32;
        let start = base_idx - half + 1;

        // Interior fast path: zero bounds checks + 4-way FMA accumulator unrolling
        // breaks the 4-cycle serial FP latency chain and unlocks SIMD auto-vectorization.
        if start >= 0 && (start as usize) + taps <= num_frames {
            let src = &interleaved[(start as usize) * 2..((start as usize) + taps) * 2];
            let (mut l0, mut l1, mut l2, mut l3) = (0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32);
            let (mut r0, mut r1, mut r2, mut r3) = (0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32);
            let mut i = 0usize;
            while i + 4 <= taps {
                let w0 = row0[i] + alpha * (row1[i] - row0[i]);
                let w1 = row0[i + 1] + alpha * (row1[i + 1] - row0[i + 1]);
                let w2 = row0[i + 2] + alpha * (row1[i + 2] - row0[i + 2]);
                let w3 = row0[i + 3] + alpha * (row1[i + 3] - row0[i + 3]);
                let b = i * 2;
                l0 += src[b] * w0;
                r0 += src[b + 1] * w0;
                l1 += src[b + 2] * w1;
                r1 += src[b + 3] * w1;
                l2 += src[b + 4] * w2;
                r2 += src[b + 5] * w2;
                l3 += src[b + 6] * w3;
                r3 += src[b + 7] * w3;
                i += 4;
            }
            return ((l0 + l1) + (l2 + l3), (r0 + r1) + (r2 + r3));
        }

        let max_idx = (num_frames as isize) - 1;
        for i in 0..taps {
            let idx = (start + i as isize).clamp(0, max_idx) as usize;
            let w = row0[i] + alpha * (row1[i] - row0[i]);
            acc_l += interleaved[idx * 2] * w;
            acc_r += interleaved[idx * 2 + 1] * w;
        }
        (acc_l, acc_r)
    }

    /// Interpolate a mono frame at `pos`.
    #[inline]
    fn sample_mono(&self, samples: &[f32], pos: f64) -> f32 {
        let base_idx = pos.floor() as isize;
        let frac = pos - base_idx as f64;
        let p_scaled = frac * PHASES as f64;
        let p0 = (p_scaled as usize).min(PHASES - 1);
        let alpha = (p_scaled - p0 as f64) as f32;

        let taps = self.taps;
        let half = (taps / 2) as isize;
        let row0 = &self.coeffs[p0 * taps..(p0 + 1) * taps];
        let row1 = &self.coeffs[(p0 + 1) * taps..(p0 + 2) * taps];

        let mut acc = 0.0_f32;
        let max_idx = (samples.len() as isize) - 1;

        for i in 0..taps {
            let idx = (base_idx + (i as isize - half + 1)).clamp(0, max_idx) as usize;
            let w = row0[i] + alpha * (row1[i] - row0[i]);
            acc += samples[idx] * w;
        }
        acc
    }
}

/// Precomputed multi-cutoff Kaiser-windowed sinc resampler bank.
///
/// Immutable after construction and safe to share (`Arc<SincResamplerBank>`)
/// across all audio threads with zero locks or allocations.
#[derive(Debug, Clone)]
pub struct SincResamplerBank {
    tables_32: Vec<PolyphaseTable>,
    tables_16: Vec<PolyphaseTable>,
}

impl Default for SincResamplerBank {
    fn default() -> Self {
        Self::new()
    }
}

impl SincResamplerBank {
    /// Build the default multi-cutoff filter bank.
    ///
    /// Cutoffs are ordered descending so upward pitch shifts (`ratio > 1.0`)
    /// automatically pick the highest cutoff `<= 0.92 / ratio` (ensuring the
    /// transition band finishes cleanly below output Nyquist).
    pub fn new() -> Self {
        // Cutoff fractions cover unity/pitch-down through >+19 semitones upward shift.
        let cutoffs = [0.92, 0.80, 0.68, 0.56, 0.45, 0.35, 0.26];
        let tables_32 = cutoffs
            .iter()
            .map(|&c| PolyphaseTable::build(32, c, 10.5))
            .collect();
        let tables_16 = cutoffs
            .iter()
            .map(|&c| PolyphaseTable::build(16, c, 7.5))
            .collect();
        Self {
            tables_32,
            tables_16,
        }
    }

    #[inline]
    fn select_table<'a>(tables: &'a [PolyphaseTable], ratio: f64) -> &'a PolyphaseTable {
        if ratio <= 1.02 {
            return &tables[0];
        }
        // Keep stopband safely below output Nyquist: cutoff <= 0.88 / ratio.
        let target_cutoff = 0.88 / ratio;
        for t in tables {
            if t.cutoff <= target_cutoff {
                return t;
            }
        }
        tables.last().expect("non-empty tables")
    }

    /// Interpolate a stereo interleaved buffer at fractional frame position `pos`
    /// given the instantaneous playback rate `ratio` (source frames / output frame).
    #[inline]
    pub fn sample_stereo(
        &self,
        interleaved: &[f32],
        num_frames: usize,
        pos: f64,
        ratio: f64,
        quality: ResamplerQuality,
    ) -> (f32, f32) {
        if num_frames == 0 {
            return (0.0, 0.0);
        }
        // Fast exact pass-through at unity rate on integer frame boundaries.
        if (ratio - 1.0).abs() < 1e-12 {
            let rounded = pos.round();
            if (pos - rounded).abs() < 1e-9 {
                let idx = (rounded as isize).clamp(0, (num_frames - 1) as isize) as usize;
                return (interleaved[idx * 2], interleaved[idx * 2 + 1]);
            }
        }
        match quality {
            ResamplerQuality::FastHermite => hermite_stereo(interleaved, num_frames, pos),
            ResamplerQuality::Balanced16 => {
                Self::select_table(&self.tables_16, ratio).sample_stereo(interleaved, num_frames, pos)
            }
            ResamplerQuality::Reference32 => {
                Self::select_table(&self.tables_32, ratio).sample_stereo(interleaved, num_frames, pos)
            }
        }
    }

    /// Interpolate a mono buffer at fractional frame position `pos`.
    #[inline]
    pub fn sample_mono(
        &self,
        samples: &[f32],
        pos: f64,
        ratio: f64,
        quality: ResamplerQuality,
    ) -> f32 {
        if samples.is_empty() {
            return 0.0;
        }
        if (ratio - 1.0).abs() < 1e-12 {
            let rounded = pos.round();
            if (pos - rounded).abs() < 1e-9 {
                let idx = (rounded as isize).clamp(0, (samples.len() - 1) as isize) as usize;
                return samples[idx];
            }
        }
        match quality {
            ResamplerQuality::FastHermite => hermite_mono(samples, pos),
            ResamplerQuality::Balanced16 => {
                Self::select_table(&self.tables_16, ratio).sample_mono(samples, pos)
            }
            ResamplerQuality::Reference32 => {
                Self::select_table(&self.tables_32, ratio).sample_mono(samples, pos)
            }
        }
    }
}

#[inline]
fn hermite4(y0: f32, y1: f32, y2: f32, y3: f32, t: f32) -> f32 {
    let c0 = y1;
    let c1 = 0.5 * (y2 - y0);
    let c2 = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3;
    let c3 = 0.5 * (y3 - y0) + 1.5 * (y1 - y2);
    ((c3 * t + c2) * t + c1) * t + c0
}

#[inline]
fn hermite_mono(samples: &[f32], pos: f64) -> f32 {
    let i = pos.floor() as isize;
    let t = (pos - i as f64) as f32;
    let max_i = (samples.len() - 1) as isize;
    let g = |idx: isize| samples[idx.clamp(0, max_i) as usize];
    hermite4(g(i - 1), g(i), g(i + 1), g(i + 2), t)
}

#[inline]
fn hermite_stereo(interleaved: &[f32], num_frames: usize, pos: f64) -> (f32, f32) {
    let i = pos.floor() as isize;
    let t = (pos - i as f64) as f32;
    let max_i = (num_frames - 1) as isize;
    let gl = |idx: isize| interleaved[idx.clamp(0, max_i) as usize * 2];
    let gr = |idx: isize| interleaved[idx.clamp(0, max_i) as usize * 2 + 1];
    (
        hermite4(gl(i - 1), gl(i), gl(i + 1), gl(i + 2), t),
        hermite4(gr(i - 1), gr(i), gr(i + 1), gr(i + 2), t),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Compute magnitude (in dB relative to full scale) of a single DFT bin at `freq_hz`.
    fn dft_mag_db(signal: &[f32], sample_rate: f64, freq_hz: f64) -> f64 {
        let n = signal.len();
        let mut re = 0.0_f64;
        let mut im = 0.0_f64;
        let mut win_sum = 0.0_f64;
        for (k, &x) in signal.iter().enumerate() {
            // Blackman-Harris 4-term window (>92 dB sidelobe rejection)
            let a = 2.0 * PI * k as f64 / (n - 1) as f64;
            let w = 0.35875 - 0.48829 * a.cos() + 0.14128 * (2.0 * a).cos() - 0.01168 * (3.0 * a).cos();
            let ph = 2.0 * PI * freq_hz * k as f64 / sample_rate;
            re += x as f64 * w * ph.cos();
            im -= x as f64 * w * ph.sin();
            win_sum += w;
        }
        let mag = 2.0 * (re * re + im * im).sqrt() / win_sum;
        20.0 * mag.max(1e-12).log10()
    }

    #[test]
    fn reference32_rejects_upward_transposition_aliasing_above_90db() {
        let bank = SincResamplerBank::new();
        let sr = 48_000.0;
        let src_freq = 18_500.0; // High partial in source sample
        let n_src = 8192;
        let src: Vec<f32> = (0..n_src)
            .map(|i| (2.0 * PI * src_freq * i as f64 / sr).sin() as f32)
            .collect();

        // Transpose up by +7 semitones (ratio ≈ 1.4983):
        // 18.5 kHz * 1.4983 = 27.718 kHz -> aliases to 48 - 27.718 = 20.281 kHz if unattenuated!
        let ratio = crate::cents_to_ratio(700.0);
        let n_out = 4096;
        let mut out = Vec::with_capacity(n_out);
        let mut pos = 64.0_f64;
        for _ in 0..n_out {
            out.push(bank.sample_mono(&src, pos, ratio, ResamplerQuality::Reference32));
            pos += ratio;
        }

        let alias_freq = sr - src_freq * ratio;
        let alias_db = dft_mag_db(&out, sr, alias_freq);
        assert!(
            alias_db < -90.0,
            "expected >90 dB alias rejection at {alias_freq:.1} Hz, got {alias_db:.2} dB"
        );
    }

    #[test]
    fn continuous_phase_accumulator_has_sub_millicent_pitch_accuracy() {
        let bank = SincResamplerBank::new();
        let sr = 48_000.0;
        let src_freq = 440.0;
        // Request a fine +3.14159 cents shift (well below GrandOrgue's 0.211 cent grid!)
        let target_cents = 3.14159;
        let ratio = crate::cents_to_ratio(target_cents);
        let expected_freq = src_freq * ratio;

        let n_src = 65536;
        let src: Vec<f32> = (0..n_src)
            .map(|i| (2.0 * PI * src_freq * i as f64 / sr).sin() as f32)
            .collect();

        let n_out = 48000; // 1 full second
        let mut out = Vec::with_capacity(n_out);
        let mut pos = 64.0_f64;
        for _ in 0..n_out {
            out.push(bank.sample_mono(&src, pos, ratio, ResamplerQuality::Reference32));
            pos += ratio;
        }

        // Measure zero-crossing frequency over a long span (exact for pure sine).
        let mut crossings = Vec::new();
        for i in 1..out.len() {
            if out[i - 1] <= 0.0 && out[i] > 0.0 {
                let frac = -out[i - 1] as f64 / (out[i] - out[i - 1]) as f64;
                crossings.push((i - 1) as f64 + frac);
            }
        }
        let first = crossings[10];
        let last = crossings[crossings.len() - 10];
        let periods = (crossings.len() - 20) as f64;
        let measured_freq = sr * periods / (last - first);
        let err_cents = crate::ratio_to_cents(measured_freq / expected_freq).abs();
        assert!(
            err_cents < 0.001,
            "expected <0.001 cent pitch error, got {err_cents:.6} cents"
        );
    }
}
