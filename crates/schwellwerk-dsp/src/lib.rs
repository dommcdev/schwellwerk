//! Real-time-safe DSP primitives and physics-grounded models for Schwellwerk.
//!
//! All per-sample / per-block rendering paths are strictly allocation-free
//! and lock-free.

pub mod coupling;
pub mod direct_diffuse;
pub mod enclosure;
pub mod eq;
pub mod release_align;
pub mod resampler;
pub mod spatial;
pub mod spectral_sustain;
pub mod temperament;
pub mod tremulant;
pub mod wind;

/// Convert cents offset to a linear frequency ratio (`2^(cents / 1200)`).
#[inline]
pub fn cents_to_ratio(cents: f64) -> f64 {
    2.0_f64.powf(cents / 1200.0)
}

/// Convert linear frequency ratio to cents (`1200 * log2(ratio)`).
#[inline]
pub fn ratio_to_cents(ratio: f64) -> f64 {
    1200.0 * ratio.log2()
}

/// Flush tiny subnormal values to zero to prevent x86 denormal stalls in
/// feedback filters and decaying tails.
#[inline]
pub fn flush_denormal(x: f32) -> f32 {
    if x.abs() < 1e-25 { 0.0 } else { x }
}
