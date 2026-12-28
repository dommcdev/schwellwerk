//! Pipe-to-pipe mutual acoustic coupling ("Mitnahme") via delay-aware Adler/Kuramoto
//! phase oscillators.
//!
//! Grounded in `schwellwerk-research/08-pipe-interaction.md` and
//! `schwellwerk-research/deep-dives/coupling-evidence.md`:
//! - Only near-unison flue pipes on the same windchest within a tight detuning window
//!   (`<= max_detune_cents`, default 3.5 cents) and physical proximity (`<= max_distance_m`)
//!   couple acoustically.
//! - Uses the symmetric Sawicki (2025) / Adler form:
//!     `dθ_i/dt = ω_i + Σ_j κ_ij * delay_sign(α_ij) * sin(θ_j - θ_i)`
//!   which preserves zero net ensemble pitch drift (`ω_1 + ω_2` invariant for equal
//!   amplitudes), exhibits exact Adler locking inside the Arnold tongue, produces
//!   organic saddle-node frequency pulling / phase slips just outside lock, and
//!   preserves intentional celeste beats (>4 cents) untouched.
//! - Strictly allocation-free and lock-free for real-time audio callback execution.

use std::f64::consts::TAU;

/// Speed of sound in air at ~20 °C (m/s).
const SPEED_OF_SOUND_M_S: f64 = 343.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CouplingConfig {
    /// Global coupling strength multiplier (`0.0` = off, `1.0` = subtle realistic, `2.0` = strong).
    pub strength: f32,
    /// Maximum uncoupled detuning in cents over which two pipes can interact.
    /// Kept well below typical celeste detuning (8–20 cents) so celeste beats stay intact.
    pub max_detune_cents: f64,
    /// Single-sided Adler lock half-width (Hz) at `ref_distance_m` for equal-amplitude pipes.
    /// Pairwise lock plateau width is `2 * base_lock_width_hz`.
    pub base_lock_width_hz: f64,
    /// Reference inter-mouth distance (m) where `base_lock_width_hz` applies.
    pub ref_distance_m: f32,
    /// Minimum clamped distance (m) to avoid unphysical near-field `1/r` divergence (<5 cm).
    pub min_distance_m: f32,
    /// Maximum distance (m) beyond which radiated coupling is treated as zero.
    pub max_distance_m: f32,
    /// Hard safety clamp on per-pipe pitch pull in cents.
    pub max_pull_cents: f64,
}

impl Default for CouplingConfig {
    fn default() -> Self {
        Self {
            strength: 1.0,
            max_detune_cents: 3.5,
            base_lock_width_hz: 0.28,
            ref_distance_m: 0.12,
            min_distance_m: 0.05,
            max_distance_m: 1.20,
            max_pull_cents: 2.5,
        }
    }
}

/// Compact per-pipe oscillator state for one audio block (stack / pre-allocated buffer).
#[derive(Debug, Clone, Copy, Default)]
pub struct CouplingNode {
    /// Index of the primary (layer 0) voice in `OrganEngine::voices`.
    pub voice_idx: usize,
    /// Uncoupled instantaneous sounding frequency in Hz.
    pub freq_hz: f64,
    /// Persistent Adler oscillator phase in `[0, 2π)`.
    pub phase_rad: f64,
    /// Pipe mouth 3-D coordinates `(x_right, y_forward, z_up)` in metres.
    pub pos_m: [f32; 3],
    /// Relative acoustic drive amplitude (linear gain).
    pub amp: f32,
}

/// Advance all near-unison flue pipes on a single windchest by `dt_s` seconds and write
/// the resulting instantaneous pitch pull (in cents) into `out_pull_cents`.
///
/// Strictly allocation-free; `out_pull_cents.len()` must be `>= nodes.len()`.
pub fn step_coupling_block(
    nodes: &mut [CouplingNode],
    out_pull_cents: &mut [f64],
    dt_s: f64,
    cfg: &CouplingConfig,
) {
    let n = nodes.len().min(out_pull_cents.len());
    for pull in &mut out_pull_cents[..n] {
        *pull = 0.0;
    }
    if n <= 1 || cfg.strength <= 1e-4 || dt_s <= 0.0 {
        // Still advance isolated oscillator phases so phase continuity is preserved if a neighbor joins.
        for node in &mut nodes[..n] {
            node.phase_rad = (node.phase_rad + TAU * node.freq_hz * dt_s).rem_euclid(TAU);
        }
        return;
    }

    // Sub-step large offline blocks so phase increments stay well below 0.5 rad for coupling stability.
    let substeps = ((dt_s / 0.002).ceil() as usize).clamp(1, 32);
    let step_dt = dt_s / substeps as f64;
    let max_d2 = cfg.max_distance_m * cfg.max_distance_m;
    let max_ratio_delta = 2.0_f64.powf(cfg.max_detune_cents / 1200.0) - 1.0 + 1e-6;
    let taper_start = cfg.max_detune_cents * 0.7;
    let taper_span = (cfg.max_detune_cents - taper_start).max(1e-6);

    // Fixed-size stack accumulator for up to 128 simultaneous flue pipes per windchest.
    // (For >128 pipes on a single chest, remaining voices gracefully receive 0 pull.)
    const MAX_LOCAL: usize = 128;
    let m = n.min(MAX_LOCAL);
    let mut accum_pull_cents = [0.0_f64; MAX_LOCAL];
    let mut step_omega_pull = [0.0_f64; MAX_LOCAL];

    for _ in 0..substeps {
        step_omega_pull[..m].fill(0.0);

        for i in 0..m {
            let fi = nodes[i].freq_hz;
            if fi < 16.0 {
                continue;
            }
            let pi = nodes[i].pos_m;
            let ai = nodes[i].amp.max(1e-4);
            let thi = nodes[i].phase_rad;

            for j in (i + 1)..m {
                let fj = nodes[j].freq_hz;
                if fj < 16.0 {
                    continue;
                }
                // Fast linear frequency-ratio reject avoids log2 for 99% of non-unison pairs.
                if ((fj / fi) - 1.0).abs() > max_ratio_delta {
                    continue;
                }
                let detune_cents = (1200.0 * (fj / fi).log2()).abs();
                if detune_cents >= cfg.max_detune_cents {
                    continue;
                }

                let pj = nodes[j].pos_m;
                let dx = pi[0] - pj[0];
                let dy = pi[1] - pj[1];
                let dz = pi[2] - pj[2];
                let d2 = dx * dx + dy * dy + dz * dz;
                if d2 > max_d2 {
                    continue;
                }
                let d = d2.sqrt();
                let d_eff = d.max(cfg.min_distance_m);

                // Smooth cosine taper near the detuning window edge to prevent step glitches.
                let taper = if detune_cents <= taper_start {
                    1.0
                } else {
                    let u = (detune_cents - taper_start) / taper_span;
                    0.5 * (1.0 + (std::f64::consts::PI * u).cos())
                };

                // Acoustic propagation phase delay `α = 2π f d / c` (Fischer 2013 / Sawicki 2025):
                // determines in-phase vs antiphase stability zone and distance modulation.
                let f_mean = 0.5 * (fi + fj);
                let alpha = (TAU * f_mean * d_eff as f64 / SPEED_OF_SOUND_M_S).rem_euclid(TAU);
                let cos_a = alpha.cos();
                let delay_factor = if cos_a >= 0.0 {
                    cos_a.max(0.25)
                } else {
                    cos_a.min(-0.25)
                };

                let base_k = TAU
                    * cfg.base_lock_width_hz
                    * (cfg.ref_distance_m / d_eff) as f64
                    * cfg.strength as f64
                    * taper
                    * delay_factor;

                let aj = nodes[j].amp.max(1e-4);
                let rel_ij = (aj / ai).clamp(0.25, 2.5) as f64;
                let rel_ji = (ai / aj).clamp(0.25, 2.5) as f64;

                let sin_ji = (nodes[j].phase_rad - thi).sin();
                step_omega_pull[i] += base_k * rel_ij * sin_ji;
                step_omega_pull[j] -= base_k * rel_ji * sin_ji;
            }
        }

        for i in 0..m {
            let fi = nodes[i].freq_hz;
            let omega_0 = TAU * fi;
            let pull_rad_s = step_omega_pull[i];
            let ratio = (1.0 + pull_rad_s / omega_0.max(1.0)).clamp(0.95, 1.05);
            let pull_c = (1200.0 * ratio.log2()).clamp(-cfg.max_pull_cents, cfg.max_pull_cents);
            accum_pull_cents[i] += pull_c;

            // Advance phase using clamped instantaneous frequency so phase & audio stay consistent.
            let eff_omega = omega_0 * 2.0_f64.powf(pull_c / 1200.0);
            nodes[i].phase_rad = (nodes[i].phase_rad + eff_omega * step_dt).rem_euclid(TAU);
        }
    }

    let inv_sub = 1.0 / substeps as f64;
    for i in 0..m {
        out_pull_cents[i] = accum_pull_cents[i] * inv_sub;
    }
    for i in m..n {
        nodes[i].phase_rad = (nodes[i].phase_rad + TAU * nodes[i].freq_hz * dt_s).rem_euclid(TAU);
    }
}

/// Detect whether a rank name represents an intentionally detuned celeste / unda maris stop
/// that should be excluded from mutual phase locking so its characteristic beat rate is preserved.
pub fn is_celeste_rank_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    const CELESTE_KEYS: &[&str] = &[
        "celeste",
        "céleste",
        "coelestis",
        "celestis",
        "unda maris",
        "schwebung",
        "voce umana",
        "bifara",
        "piffaro",
        "fiffaro",
        "angelica",
    ];
    CELESTE_KEYS.iter().any(|k| lower.contains(k))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adler_three_way_lock_pull_and_celeste_preservation() {
        let cfg = CouplingConfig::default();
        let dt = 64.0 / 48_000.0; // 1.33 ms RT block

        // 1. Inside lock plateau: two 440 Hz pipes detuned by 0.25 Hz (~0.98 cents) at 12 cm.
        // Pairwise lock width at 12 cm is up to 2 * 0.28 = 0.56 Hz.
        let mut nodes = [
            CouplingNode {
                voice_idx: 0,
                freq_hz: 440.0,
                phase_rad: 0.2,
                pos_m: [0.0, 0.0, 0.0],
                amp: 1.0,
            },
            CouplingNode {
                voice_idx: 1,
                freq_hz: 440.25,
                phase_rad: 1.7,
                pos_m: [0.12, 0.0, 0.0],
                amp: 1.0,
            },
        ];
        let mut pulls = [0.0; 2];
        for _ in 0..3000 {
            step_coupling_block(&mut nodes, &mut pulls, dt, &cfg);
        }
        let f1_obs = nodes[0].freq_hz * 2.0_f64.powf(pulls[0] / 1200.0);
        let f2_obs = nodes[1].freq_hz * 2.0_f64.powf(pulls[1] / 1200.0);
        assert!(
            (f1_obs - f2_obs).abs() < 0.02,
            "expected Adler frequency lock inside tongue: f1={f1_obs:.4} Hz, f2={f2_obs:.4} Hz"
        );
        // Zero net pitch drift of the pair average:
        let mean_obs = 0.5 * (f1_obs + f2_obs);
        assert!(
            (mean_obs - 440.125).abs() < 0.02,
            "expected zero net pitch drift: mean={mean_obs:.4} Hz"
        );

        // 2. Just outside lock plateau: detuned by 0.70 Hz (~2.75 cents) at 12 cm ->
        // frequency pulling without full locking (mean observed separation < uncoupled 0.70 Hz).
        let mut pull_nodes = [
            CouplingNode {
                voice_idx: 0,
                freq_hz: 440.0,
                phase_rad: 0.0,
                pos_m: [0.0, 0.0, 0.0],
                amp: 1.0,
            },
            CouplingNode {
                voice_idx: 1,
                freq_hz: 440.70,
                phase_rad: 0.5,
                pos_m: [0.12, 0.0, 0.0],
                amp: 1.0,
            },
        ];
        let mut sum_df = 0.0;
        let iters = 3000;
        for _ in 0..iters {
            step_coupling_block(&mut pull_nodes, &mut pulls, dt, &cfg);
            let f1 = pull_nodes[0].freq_hz * 2.0_f64.powf(pulls[0] / 1200.0);
            let f2 = pull_nodes[1].freq_hz * 2.0_f64.powf(pulls[1] / 1200.0);
            sum_df += (f2 - f1).abs();
        }
        let mean_df = sum_df / iters as f64;
        assert!(
            mean_df > 0.05 && mean_df < 0.68,
            "expected partial frequency pulling outside lock: mean_df={mean_df:.4} Hz (uncoupled 0.70 Hz)"
        );

        // 3. Celeste detuning (~12 cents = 3.06 Hz at 440 Hz): must remain completely uncoupled!
        let mut celeste = [
            CouplingNode {
                voice_idx: 0,
                freq_hz: 440.0,
                phase_rad: 0.0,
                pos_m: [0.0, 0.0, 0.0],
                amp: 1.0,
            },
            CouplingNode {
                voice_idx: 1,
                freq_hz: 440.0 * 2.0_f64.powf(12.0 / 1200.0),
                phase_rad: 1.0,
                pos_m: [0.10, 0.0, 0.0],
                amp: 1.0,
            },
        ];
        step_coupling_block(&mut celeste, &mut pulls, dt, &cfg);
        assert_eq!(pulls[0], 0.0);
        assert_eq!(pulls[1], 0.0);

        // 4. Distant pipes (> 1.2 m): must remain uncoupled!
        let mut distant = [
            CouplingNode {
                voice_idx: 0,
                freq_hz: 440.0,
                phase_rad: 0.0,
                pos_m: [0.0, 0.0, 0.0],
                amp: 1.0,
            },
            CouplingNode {
                voice_idx: 1,
                freq_hz: 440.15,
                phase_rad: 1.0,
                pos_m: [2.0, 0.0, 0.0],
                amp: 1.0,
            },
        ];
        step_coupling_block(&mut distant, &mut pulls, dt, &cfg);
        assert_eq!(pulls[0], 0.0);
        assert_eq!(pulls[1], 0.0);
    }

    #[test]
    fn celeste_name_detection() {
        assert!(is_celeste_rank_name("Voix Céleste 8'"));
        assert!(is_celeste_rank_name("Unda maris 8'"));
        assert!(is_celeste_rank_name("Vox coelestis 8'"));
        assert!(!is_celeste_rank_name("Principal 8'"));
        assert!(!is_celeste_rank_name("Holzflöte 8'"));
    }
}
