//! Causal, pressure-coupled mechanical tremulant oscillator.
//!
//! Grounded in `research/09-tremulants.md` and `research/deep-dives/tremulant-dynamics.md`:
//! - One shared mechanism clock per tremulant/windchest (all pipes on that division
//!   breathe together in mechanical phase lock, never independent per-voice LFOs).
//! - Smooth startup & shutdown rate envelopes (`start_rate`, `stop_rate`) with zero
//!   note retriggering.
//! - Subtle organic frequency & depth wander (deterministic xorshift + low-pass)
//!   approximating Hauptwerk's `FrequencyRandomisation` / `DepthRandomisation`.

use std::f64::consts::TAU;

#[derive(Debug, Clone, Copy)]
pub struct TremulantParams {
    /// Nominal beat rate in Hz (typically 3.5–6.5 Hz).
    pub freq_hz: f64,
    /// Startup ramp time constant in seconds (~0.15–0.45 s).
    pub start_time_s: f64,
    /// Shutdown decay time constant in seconds (~0.20–0.60 s).
    pub stop_time_s: f64,
    /// Peak amplitude modulation depth (fractional, e.g. `0.06` = ±6%).
    pub amp_depth: f32,
    /// Peak pitch modulation depth in cents (e.g. `6.0` cents; gated off on wet sets unless opted in).
    pub pitch_depth_cents: f64,
    /// Subtle organic rate wander fraction (e.g. `0.04` = ±4%).
    pub freq_wander: f64,
}

impl Default for TremulantParams {
    fn default() -> Self {
        Self {
            freq_hz: 4.8,
            start_time_s: 0.28,
            stop_time_s: 0.38,
            amp_depth: 0.065,
            pitch_depth_cents: 6.5,
            freq_wander: 0.035,
        }
    }
}

/// Real-time-safe state of one shared mechanical tremulant mechanism.
#[derive(Debug, Clone, Copy)]
pub struct TremulantState {
    pub params: TremulantParams,
    engaged: bool,
    /// Smooth depth envelope in `[0.0, 1.0]`.
    envelope: f64,
    phase: f64,
    /// Smoothed organic rate drift in `[-1.0, 1.0]`.
    wander: f64,
    rng_state: u64,
}

impl TremulantState {
    pub fn new(params: TremulantParams, seed: u64) -> Self {
        Self {
            params,
            engaged: false,
            envelope: 0.0,
            phase: 0.0,
            wander: 0.0,
            rng_state: seed.max(1) ^ 0x9E37_79B9_7F4A_7C15,
        }
    }

    pub fn set_engaged(&mut self, engaged: bool) {
        self.engaged = engaged;
    }

    pub fn is_engaged(&self) -> bool {
        self.engaged
    }

    pub fn is_active(&self) -> bool {
        self.engaged || self.envelope > 1e-4
    }

    /// Advance by `block_dt` seconds and return `(amp_multiplier, pitch_offset_cents)`.
    /// Strictly allocation-free.
    #[inline]
    pub fn step_block(&mut self, block_dt: f64) -> (f32, f64) {
        if !self.is_active() {
            return (1.0, 0.0);
        }

        // Exponential startup/shutdown envelope (smooth mechanical inertia).
        let target = if self.engaged { 1.0 } else { 0.0 };
        let tau = if self.engaged {
            self.params.start_time_s.max(0.02)
        } else {
            self.params.stop_time_s.max(0.02)
        };
        let alpha = 1.0 - (-block_dt / tau).exp();
        self.envelope += (target - self.envelope) * alpha;
        if !self.engaged && self.envelope < 1e-4 {
            self.envelope = 0.0;
            return (1.0, 0.0);
        }

        // Slow organic rate wander (xorshift64 -> 1st-order LP with ~1.5 s time constant).
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng_state = x;
        let white = ((x >> 11) as f64 / ((1u64 << 53) as f64)) * 2.0 - 1.0;
        let w_alpha = 1.0 - (-block_dt / 1.5).exp();
        self.wander += (white - self.wander) * w_alpha;

        let inst_freq = self.params.freq_hz * (1.0 + self.params.freq_wander * self.wander);
        self.phase = (self.phase + TAU * inst_freq * block_dt) % TAU;

        // Slightly asymmetric mechanical waveform (real pneumatic pressure wave has soft 2nd harmonic).
        let wave = self.phase.sin() + 0.14 * (2.0 * self.phase).sin();
        let depth = self.envelope;
        let amp_mul = (1.0 + (self.params.amp_depth as f64 * depth * wave) as f32).clamp(0.5, 1.5);
        let pitch_cents = self.params.pitch_depth_cents * depth * wave;
        (amp_mul, pitch_cents)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tremulant_ramps_smoothly_in_and_out_without_steps() {
        let mut t = TremulantState::new(TremulantParams::default(), 7);
        let dt = 128.0 / 48_000.0;
        assert_eq!(t.step_block(dt), (1.0, 0.0));

        t.set_engaged(true);
        let mut max_amp = 1.0_f32;
        let mut min_amp = 1.0_f32;
        for _ in 0..400 {
            let (a, _) = t.step_block(dt);
            max_amp = max_amp.max(a);
            min_amp = min_amp.min(a);
        }
        assert!(max_amp > 1.04 && min_amp < 0.96, "expected audible modulation ({min_amp}..{max_amp})");

        t.set_engaged(false);
        for _ in 0..1600 {
            t.step_block(dt);
        }
        assert!(!t.is_active(), "tremulant should decay cleanly to rest");
    }
}
