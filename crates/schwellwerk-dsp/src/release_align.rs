//! Multichannel normalized cross-correlation (NCC) release seam aligner.
//!
//! Replaces GrandOrgue's 64-bin mono amplitude/derivative lookup table with
//! direct multichannel waveform correlation over a short sliding neighborhood,
//! paired with correlation-adaptive linear/equal-power crossfade weights so:
//! - phase-coherent periodic sustains join without a +3 dB boost or -inf gulp,
//! - weakly correlated diffuse/noisy tails join without a -3 dB energy dip.

use std::f32::consts::FRAC_PI_2;

#[derive(Debug, Clone, Copy)]
pub struct ReleaseAlignConfig {
    /// Window length in frames compared between end of sustain and release start.
    pub window_frames: usize,
    /// Maximum offset in frames searched into the release sample.
    pub max_search_frames: usize,
    /// Coarse scan stride (frames) for fast two-stage search.
    pub coarse_stride: usize,
    /// Weight penalizing RMS level mismatch (`|ln(rms_rel / rms_sus)|`).
    pub energy_penalty: f32,
    /// Gentle preference for earlier offsets so release attack/decay isn't skipped.
    pub offset_penalty: f32,
}

impl Default for ReleaseAlignConfig {
    fn default() -> Self {
        Self {
            window_frames: 64,       // 1.33 ms @ 48 kHz
            max_search_frames: 2400, // 50 ms @ 48 kHz (one full period down to 20 Hz)
            coarse_stride: 4,
            energy_penalty: 0.15,
            offset_penalty: 0.03,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReleaseAlignment {
    /// Optimal starting frame inside the release buffer (after cue point).
    pub offset_frames: usize,
    /// Multichannel normalized cross-correlation in `[-1.0, 1.0]` at `offset_frames`.
    pub correlation: f32,
    /// Composite score including energy and offset terms.
    pub score: f32,
    /// Blend in `[0.0, 1.0]`: `1.0` = pure complementary linear (highly correlated),
    /// `0.0` = pure equal-power cosine/sine (uncorrelated).
    pub linear_fade_blend: f32,
}

/// Evaluate correlation-adaptive crossfade gains `(sustain_gain, release_gain)`
/// for progress `t` in `[0.0, 1.0]`.
#[inline]
pub fn adaptive_crossfade_gains(t: f32, linear_fade_blend: f32) -> (f32, f32) {
    let t = t.clamp(0.0, 1.0);
    let lin_out = 1.0 - t;
    let lin_in = t;
    let ep_out = (t * FRAC_PI_2).cos();
    let ep_in = (t * FRAC_PI_2).sin();
    let b = linear_fade_blend.clamp(0.0, 1.0);
    (
        ep_out + b * (lin_out - ep_out),
        ep_in + b * (lin_in - ep_in),
    )
}

/// Compute multichannel NCC and composite score between `sustain_window`
/// (length `window_frames * channels`) and `release` starting at `offset_frames`.
#[inline]
fn eval_candidate(
    sustain_window: &[f32],
    sus_energy: f32,
    release: &[f32],
    channels: usize,
    offset_frames: usize,
    window_frames: usize,
    max_search_frames: usize,
    energy_penalty: f32,
    offset_penalty: f32,
) -> (f32, f32) {
    let n = window_frames * channels;
    let start = offset_frames * channels;
    let rel_slice = &release[start..start + n];

    let mut dot = 0.0_f32;
    let mut rel_energy = 0.0_f32;
    for i in 0..n {
        let s = sustain_window[i];
        let r = rel_slice[i];
        dot += s * r;
        rel_energy += r * r;
    }

    let denom = (sus_energy * rel_energy).sqrt();
    if denom < 1e-12 {
        return (0.0, -1.0);
    }
    let ncc = (dot / denom).clamp(-1.0, 1.0);
    let rms_ratio = (rel_energy / sus_energy).sqrt().clamp(1e-3, 1e3);
    let e_pen = energy_penalty * rms_ratio.ln().abs();
    let o_pen = if max_search_frames > 0 {
        offset_penalty * (offset_frames as f32 / max_search_frames as f32)
    } else {
        0.0
    };
    (ncc, ncc - e_pen - o_pen)
}

/// Find the optimal starting frame in `release` to crossfade from `sustain_window`.
///
/// - `sustain_window`: interleaved audio of length `>= config.window_frames * channels`
///   representing the most recent frames rendered by the sustain stream.
/// - `release`: interleaved audio of the release sample (starting from its cue point).
pub fn align_release_multichannel(
    sustain_window: &[f32],
    release: &[f32],
    channels: usize,
    config: ReleaseAlignConfig,
) -> ReleaseAlignment {
    let rel_frames = release.len() / channels.max(1);
    let sus_frames = sustain_window.len() / channels.max(1);
    let win = config.window_frames.min(sus_frames).min(rel_frames);
    if win == 0 || channels == 0 || rel_frames <= win {
        return ReleaseAlignment {
            offset_frames: 0,
            correlation: 0.0,
            score: 0.0,
            linear_fade_blend: 0.0,
        };
    }

    let n = win * channels;
    let sus = &sustain_window[sustain_window.len() - n..];
    let sus_energy: f32 = sus.iter().map(|&x| x * x).sum();
    if sus_energy < 1e-12 {
        return ReleaseAlignment {
            offset_frames: 0,
            correlation: 0.0,
            score: 0.0,
            linear_fade_blend: 0.0,
        };
    }

    let max_offset = config.max_search_frames.min(rel_frames - win);
    let stride = config.coarse_stride.max(1);

    // Stage 1: coarse scan keeping top-3 peaks so we never miss a narrow phase peak.
    let mut top = [(0usize, f32::NEG_INFINITY); 3];
    let mut offset = 0usize;
    while offset <= max_offset {
        let (_, score) = eval_candidate(
            sus,
            sus_energy,
            release,
            channels,
            offset,
            win,
            max_offset,
            config.energy_penalty,
            config.offset_penalty,
        );
        if score > top[2].1 {
            top[2] = (offset, score);
            if top[2].1 > top[1].1 {
                top.swap(1, 2);
            }
            if top[1].1 > top[0].1 {
                top.swap(0, 1);
            }
        }
        offset += stride;
    }

    // Stage 2: exact single-frame refinement around top coarse peaks.
    let mut best_offset = 0usize;
    let mut best_ncc = -1.0_f32;
    let mut best_score = f32::NEG_INFINITY;

    for &(center, sc) in &top {
        if !sc.is_finite() {
            continue;
        }
        let lo = center.saturating_sub(stride);
        let hi = (center + stride).min(max_offset);
        for cand in lo..=hi {
            let (ncc, score) = eval_candidate(
                sus,
                sus_energy,
                release,
                channels,
                cand,
                win,
                max_offset,
                config.energy_penalty,
                config.offset_penalty,
            );
            if score > best_score {
                best_score = score;
                best_ncc = ncc;
                best_offset = cand;
            }
        }
    }

    // Smoothly map correlation [0.3, 0.7] -> linear_fade_blend [0.0, 1.0].
    let linear_fade_blend = ((best_ncc - 0.3) / 0.4).clamp(0.0, 1.0);

    // `best_offset` matched the history window `sustain[t - win .. t]` against
    // `release[best_offset .. best_offset + win]`. The seamless continuation at
    // note-off time `t` therefore begins at `best_offset + win`!
    let start_offset = (best_offset + win).min(rel_frames.saturating_sub(1));

    ReleaseAlignment {
        offset_frames: start_offset,
        correlation: best_ncc,
        score: best_score,
        linear_fade_blend,
    }
}

/// GrandOrgue-style 64-bin mono amplitude + derivative-sign baseline aligner,
/// provided explicitly for reproducible head-to-head benchmarking in `schwellwerk-cli`.
pub fn align_release_go_baseline(
    sustain_last_two_frames: &[f32],
    release: &[f32],
    channels: usize,
    max_search_frames: usize,
) -> usize {
    let rel_frames = release.len() / channels.max(1);
    if rel_frames < 3 || sustain_last_two_frames.len() < 2 * channels || channels == 0 {
        return 0;
    }
    let mono = |buf: &[f32], f: usize| -> f32 {
        let mut s = 0.0_f32;
        for c in 0..channels {
            s += buf[f * channels + c];
        }
        s
    };

    let search = max_search_frames.min(rel_frames - 1);
    let mut min_v = f32::INFINITY;
    let mut max_v = f32::NEG_INFINITY;
    for f in 1..=search {
        let v = mono(release, f);
        min_v = min_v.min(v);
        max_v = max_v.max(v);
    }
    if (max_v - min_v) < 1e-9 {
        return 0;
    }

    // Build 32 amplitude bins x 2 slope-sign bins (first occurrence wins, as in GO).
    let mut table = [None::<usize>; 64];
    for f in 1..=search {
        let v = mono(release, f);
        let prev = mono(release, f - 1);
        let amp_bin = (((v - min_v) / (max_v - min_v)) * 31.0).round().clamp(0.0, 31.0) as usize;
        let slope_bin = usize::from(v >= prev);
        let idx = slope_bin * 32 + amp_bin;
        if table[idx].is_none() {
            table[idx] = Some(f);
        }
    }

    let s_prev = mono(sustain_last_two_frames, 0);
    let s_curr = mono(sustain_last_two_frames, 1);
    let amp_bin = (((s_curr - min_v) / (max_v - min_v)) * 31.0).round().clamp(0.0, 31.0) as usize;
    let slope_bin = usize::from(s_curr >= s_prev);
    let target = slope_bin * 32 + amp_bin;

    if let Some(off) = table[target] {
        return off;
    }
    // Nearest filled bin fallback.
    for delta in 1..32 {
        if amp_bin >= delta
            && let Some(off) = table[slope_bin * 32 + amp_bin - delta]
        {
            return off;
        }
        if amp_bin + delta < 32
            && let Some(off) = table[slope_bin * 32 + amp_bin + delta]
        {
            return off;
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::TAU;

    #[test]
    fn aligns_stereo_harmonic_pipe_within_one_sample_with_near_unity_ncc() {
        let sr = 48_000.0_f32;
        let f0 = 261.6256_f32; // Middle C (~183.47 frames/period)
        let make_frame = |t: f32| -> (f32, f32) {
            let l = 0.6 * (TAU * f0 * t).sin()
                + 0.3 * (TAU * 2.0 * f0 * t + 0.4).sin()
                + 0.15 * (TAU * 3.0 * f0 * t + 1.1).sin();
            let r = 0.55 * (TAU * f0 * t + 0.35).sin()
                + 0.25 * (TAU * 2.0 * f0 * t + 0.9).sin()
                + 0.12 * (TAU * 3.0 * f0 * t + 1.8).sin();
            (l, r)
        };

        // Sustain ends at an arbitrary phase offset (frame 777).
        let mut sustain = Vec::new();
        for i in 713..777 {
            let (l, r) = make_frame(i as f32 / sr);
            sustain.push(l);
            sustain.push(r);
        }

        // Release starts at frame 0 (shifted phase by ~777 mod 183.47 = ~43 frames).
        let mut release = Vec::new();
        for i in 0..4000 {
            let decay = (-0.5 * (i as f32 / sr)).exp();
            let (l, r) = make_frame(i as f32 / sr);
            release.push(l * decay);
            release.push(r * decay);
        }

        let res = align_release_multichannel(&sustain, &release, 2, ReleaseAlignConfig::default());
        assert!(
            res.correlation > 0.99,
            "expected >0.99 multichannel NCC, got {:.4} at offset {}",
            res.correlation,
            res.offset_frames
        );
        assert!(
            res.linear_fade_blend > 0.99,
            "expected complementary linear crossfade for coherent tone"
        );

        // Verify the *continuation* after note-off (frame 777..841) actually aligns
        // in-phase with `release[res.offset_frames .. res.offset_frames + 64]`!
        let mut dot = 0.0_f32;
        let mut es = 0.0_f32;
        let mut er = 0.0_f32;
        for i in 0..64 {
            let (sl, sr_v) = make_frame((777 + i) as f32 / sr);
            let rl = release[(res.offset_frames + i) * 2];
            let rr = release[(res.offset_frames + i) * 2 + 1];
            dot += sl * rl + sr_v * rr;
            es += sl * sl + sr_v * sr_v;
            er += rl * rl + rr * rr;
        }
        let cont_ncc = dot / (es * er).sqrt();
        assert!(
            cont_ncc > 0.99,
            "continuation after note-off must stay in phase (got NCC={cont_ncc:.4})"
        );
    }
}
