//! Lightweight, zero-latency, allocation-free Direct/Diffuse stereo separator for wet
//! organ sample sets.
//!
//! Grounded in Avendano & Jot (2004) / Faller (2006) inter-channel coherence (ICC)
//! estimation:
//! - Tracks smoothed L/R power and cross-power (`E_L`, `E_R`, `E_LR`) via 1-pole EMAs
//!   (~15 ms window) to estimate instantaneous inter-channel coherence `ICC ∈ [0, 1]`.
//! - Splits stereo `(L, R)` into `(direct_l, direct_r)` (coherent direct pipe speech)
//!   and `(diffuse_l, diffuse_r)` (decorrelated cathedral reverberation) with **exact
//!   perfect reconstruction**: `direct + diffuse == input` at every sample.
//! - Unlocks wet-sample physics: swell-box filtering and wind modulation can act on
//!   direct pipe speech without pumping or muffling the baked-in cathedral room tail.

use crate::flush_denormal;

/// Zero-latency, RT-safe stereo Direct/Diffuse splitter based on inter-channel coherence.
#[derive(Debug, Clone)]
pub struct DirectDiffuseSplitter {
    alpha: f32,
    e_l: f32,
    e_r: f32,
    e_lr: f32,
    /// Last smoothed coherence estimate in `[0.0, 1.0]` (for telemetry/inspection).
    last_icc: f32,
}

impl DirectDiffuseSplitter {
    /// Create a new splitter with a given sample rate and coherence averaging time constant
    /// (default `15 ms` balances fast attack tracking with smooth, artifact-free reverb estimation).
    pub fn new(sample_rate: f32, tau_ms: f32) -> Self {
        let tau_s = (tau_ms * 0.001).clamp(0.002, 0.100);
        let alpha = 1.0 - (-1.0 / (tau_s * sample_rate.max(8000.0))).exp();
        Self {
            alpha,
            e_l: 0.0,
            e_r: 0.0,
            e_lr: 0.0,
            last_icc: 1.0,
        }
    }

    #[inline]
    pub fn last_coherence(&self) -> f32 {
        self.last_icc
    }

    pub fn reset(&mut self) {
        self.e_l = 0.0;
        self.e_r = 0.0;
        self.e_lr = 0.0;
        self.last_icc = 1.0;
    }

    /// Split stereo `(in_l, in_r)` into `(dir_l, dir_r)` and `(dif_l, dif_r)`.
    ///
    /// Guarantees exact reconstruction: `dir_l[i] + dif_l[i] == in_l[i]` and
    /// `dir_r[i] + dif_r[i] == in_r[i]` for every frame. Strictly allocation-free.
    #[allow(clippy::too_many_arguments)]
    pub fn split_stereo(
        &mut self,
        in_l: &[f32],
        in_r: &[f32],
        dir_l: &mut [f32],
        dir_r: &mut [f32],
        dif_l: &mut [f32],
        dif_r: &mut [f32],
    ) {
        let n = in_l
            .len()
            .min(in_r.len())
            .min(dir_l.len())
            .min(dir_r.len())
            .min(dif_l.len())
            .min(dif_r.len());
        let a = self.alpha;

        for i in 0..n {
            let l = in_l[i];
            let r = in_r[i];

            self.e_l = flush_denormal(self.e_l + a * (l * l - self.e_l));
            self.e_r = flush_denormal(self.e_r + a * (r * r - self.e_r));
            self.e_lr = flush_denormal(self.e_lr + a * (l * r - self.e_lr));

            let denom = (self.e_l * self.e_r).sqrt() + 1e-12;
            let icc = (self.e_lr.abs() / denom).clamp(0.0, 1.0);
            self.last_icc = icc;

            // Coherent direct energy scales with ICC^1.5; Mid carries primary coherent
            // source while a modest fraction of Side preserves natural pipe-facade width.
            let w_dir = icc * icc.sqrt();
            let mid = 0.5 * (l + r);
            let side = 0.5 * (l - r);
            let side_dir = side * (0.45 * w_dir);

            let dl = w_dir * mid + side_dir;
            let dr = w_dir * mid - side_dir;

            dir_l[i] = dl;
            dir_r[i] = dr;
            // Exact complementary residual -> guaranteed bit-clean reconstruction!
            dif_l[i] = l - dl;
            dif_r[i] = r - dr;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perfect_reconstruction_and_coherent_vs_diffuse_separation() {
        let sr = 48_000.0;
        let n = 4096usize;
        let mut splitter = DirectDiffuseSplitter::new(sr, 15.0);

        // 1. Coherent direct pipe tone (panned slightly off-center L=0.8, R=0.6)
        let mut in_l = vec![0.0_f32; n];
        let mut in_r = vec![0.0_f32; n];
        for i in 0..n {
            let x = (2.0 * std::f32::consts::PI * 440.0 * i as f32 / sr).sin();
            in_l[i] = 0.8 * x;
            in_r[i] = 0.6 * x;
        }
        let (mut dl, mut dr, mut fl, mut fr) =
            (vec![0.0; n], vec![0.0; n], vec![0.0; n], vec![0.0; n]);
        splitter.split_stereo(&in_l, &in_r, &mut dl, &mut dr, &mut fl, &mut fr);

        // Exact reconstruction check at every sample:
        for i in 0..n {
            assert!((dl[i] + fl[i] - in_l[i]).abs() < 1e-6);
            assert!((dr[i] + fr[i] - in_r[i]).abs() < 1e-6);
        }
        let e_dir: f32 = dl[1024..].iter().zip(&dr[1024..]).map(|(a, b)| a * a + b * b).sum();
        let e_tot: f32 = in_l[1024..].iter().zip(&in_r[1024..]).map(|(a, b)| a * a + b * b).sum();
        assert!(
            e_dir / e_tot > 0.90,
            "coherent direct tone should route >90% to direct (got {:.1}%)",
            100.0 * e_dir / e_tot
        );

        // 2. Uncorrelated diffuse stereo noise (simulating dense late cathedral reverb)
        splitter.reset();
        let mut seed_l = 0x1234_5678_9ABC_DEF0_u64;
        let mut seed_r = 0xFEDC_BA98_7654_3210_u64;
        let next_f = |s: &mut u64| -> f32 {
            *s ^= *s << 13;
            *s ^= *s >> 7;
            *s ^= *s << 17;
            ((*s >> 40) as f32 / ((1u64 << 24) as f32)) * 2.0 - 1.0
        };
        for i in 0..n {
            in_l[i] = next_f(&mut seed_l);
            in_r[i] = next_f(&mut seed_r);
        }
        splitter.split_stereo(&in_l, &in_r, &mut dl, &mut dr, &mut fl, &mut fr);
        let e_dif: f32 = fl[1024..].iter().zip(&fr[1024..]).map(|(a, b)| a * a + b * b).sum();
        let e_tot2: f32 = in_l[1024..].iter().zip(&in_r[1024..]).map(|(a, b)| a * a + b * b).sum();
        assert!(
            e_dif / e_tot2 > 0.90,
            "uncorrelated diffuse reverb should route >90% to diffuse (got {:.1}%)",
            100.0 * e_dif / e_tot2
        );
    }
}
