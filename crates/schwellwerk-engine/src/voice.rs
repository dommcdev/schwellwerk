//! Allocation-free, lock-free polyphonic voice state for attack/sustain and
//! hybrid resident+streamed release voices.
//!
//! Uses compact `Copy` `SampleId` and `StreamHandle` tokens so starting,
//! rendering, stealing, or finishing a voice NEVER allocates, NEVER clones/drops
//! an `Arc`, and NEVER locks a mutex on the audio thread.

use crate::sample_bank::{LoadedSample, SampleBank, SampleId};
use crate::streaming::{StreamHandle, StreamPool};
use schwellwerk_core::{PipeId, WindchestId};
use schwellwerk_dsp::release_align::adaptive_crossfade_gains;
use schwellwerk_dsp::resampler::{ResamplerQuality, SincResamplerBank};

/// Number of recent rendered stereo frames retained by every sustain voice for
/// instant multichannel cross-correlation release alignment at note-off.
pub const TAIL_HISTORY_FRAMES: usize = 64;

/// Stack window radius around `phase` when sampling across resident -> streamed
/// ring buffer boundaries (must exceed half of 32-tap sinc kernel = 16).
const STREAM_WINDOW_RADIUS: usize = 20;
const STREAM_WINDOW_LEN: usize = STREAM_WINDOW_RADIUS * 2 + 4; // 44 frames

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VoiceKind {
    Sustain,
    Release,
}

#[derive(Debug, Clone)]
pub struct Voice {
    pub active: bool,
    pub kind: VoiceKind,
    pub pipe_id: PipeId,
    /// Microphone perspective index (`0..8`). Only `layer_index == 0` charges the wind chest!
    pub layer_index: u8,
    pub windchest_id: WindchestId,
    pub sample_id: Option<SampleId>,
    pub stream: Option<StreamHandle>,
    /// Continuous absolute source frame position (`f64` eliminates 13-bit quantization).
    pub phase: f64,
    /// Base playback ratio (`source_sr / engine_sr * voicing_pitch_ratio`).
    pub base_ratio: f64,
    /// Linear voice gain from 4-level voicing inheritance.
    pub gain: f32,
    /// Elapsed output frames since voice started (used for release duration class).
    pub age_frames: u64,
    /// Active crossfade progress: if `fade_len > 0`, voice is fading in or out.
    pub fade_pos: usize,
    pub fade_len: usize,
    pub fade_in: bool,
    /// Correlation-adaptive blend (`1.0` = linear, `0.0` = equal-power).
    pub fade_linear_blend: f32,
    /// Fixed circular ring of last `TAIL_HISTORY_FRAMES` rendered stereo frames.
    tail_ring: [f32; TAIL_HISTORY_FRAMES * 2],
    tail_write_frame: usize,
    tail_valid_frames: usize,
}

impl Default for Voice {
    fn default() -> Self {
        Self {
            active: false,
            kind: VoiceKind::Sustain,
            pipe_id: PipeId { rank: 0, index: 0 },
            layer_index: 0,
            windchest_id: 1,
            sample_id: None,
            stream: None,
            phase: 0.0,
            base_ratio: 1.0,
            gain: 1.0,
            age_frames: 0,
            fade_pos: 0,
            fade_len: 0,
            fade_in: false,
            fade_linear_blend: 1.0,
            tail_ring: [0.0; TAIL_HISTORY_FRAMES * 2],
            tail_write_frame: 0,
            tail_valid_frames: 0,
        }
    }
}

impl Voice {
    #[allow(clippy::too_many_arguments)]
    pub fn start_sustain(
        &mut self,
        pipe_id: PipeId,
        layer_index: u8,
        windchest_id: WindchestId,
        sample_id: SampleId,
        stream: Option<StreamHandle>,
        base_ratio: f64,
        gain: f32,
    ) {
        self.active = true;
        self.kind = VoiceKind::Sustain;
        self.pipe_id = pipe_id;
        self.layer_index = layer_index;
        self.windchest_id = windchest_id;
        self.sample_id = Some(sample_id);
        self.stream = stream;
        self.phase = 0.0;
        self.base_ratio = base_ratio;
        self.gain = gain;
        self.age_frames = 0;
        self.fade_pos = 0;
        self.fade_len = 0;
        self.fade_in = false;
        self.fade_linear_blend = 1.0;
        self.tail_ring.fill(0.0);
        self.tail_write_frame = 0;
        self.tail_valid_frames = 0;
    }

    #[allow(clippy::too_many_arguments)]
    pub fn start_release(
        &mut self,
        pipe_id: PipeId,
        layer_index: u8,
        windchest_id: WindchestId,
        sample_id: SampleId,
        stream: Option<StreamHandle>,
        start_phase: f64,
        base_ratio: f64,
        gain: f32,
        crossfade_frames: usize,
        linear_fade_blend: f32,
    ) {
        self.active = true;
        self.kind = VoiceKind::Release;
        self.pipe_id = pipe_id;
        self.layer_index = layer_index;
        self.windchest_id = windchest_id;
        self.sample_id = Some(sample_id);
        self.stream = stream;
        self.phase = start_phase;
        self.base_ratio = base_ratio;
        self.gain = gain;
        self.age_frames = 0;
        self.fade_pos = 0;
        self.fade_len = crossfade_frames;
        self.fade_in = crossfade_frames > 0;
        self.fade_linear_blend = linear_fade_blend;
        self.tail_write_frame = 0;
        self.tail_valid_frames = 0;
    }

    /// Release any held stream slot and deactivate the voice.
    #[inline]
    pub fn stop(&mut self, pool: &StreamPool) {
        if let Some(h) = self.stream.take() {
            pool.close_stream(h);
        }
        self.active = false;
    }

    /// Trigger a smooth fade-out on a sustain voice during release handoff.
    pub fn begin_fade_out(&mut self, crossfade_frames: usize, linear_fade_blend: f32) {
        self.fade_pos = 0;
        self.fade_len = crossfade_frames.max(1);
        self.fade_in = false;
        self.fade_linear_blend = linear_fade_blend;
    }

    /// Copy the most recent rendered stereo frames (unscaled by voice gain,
    /// in chronological order) into `dst` (must be `TAIL_HISTORY_FRAMES * 2`).
    /// Returns the number of valid frames copied.
    pub fn copy_tail_history(&self, dst: &mut [f32; TAIL_HISTORY_FRAMES * 2]) -> usize {
        let valid = self.tail_valid_frames.min(TAIL_HISTORY_FRAMES);
        if valid == 0 {
            return 0;
        }
        let start_frame =
            (self.tail_write_frame + TAIL_HISTORY_FRAMES - valid) % TAIL_HISTORY_FRAMES;
        for i in 0..valid {
            let src_f = (start_frame + i) % TAIL_HISTORY_FRAMES;
            dst[i * 2] = self.tail_ring[src_f * 2];
            dst[i * 2 + 1] = self.tail_ring[src_f * 2 + 1];
        }
        valid
    }

    /// Render `frames` stereo samples additively into `(out_l, out_r)`.
    /// Strictly allocation-free and lock-free. Returns `true` if a disk stream underrun occurred.
    #[allow(clippy::too_many_arguments)]
    pub fn render_add(
        &mut self,
        samples: &SampleBank,
        streams: &StreamPool,
        resampler: &SincResamplerBank,
        quality: ResamplerQuality,
        pitch_mod_ratio: f64,
        amp_mod: f32,
        out_l: &mut [f32],
        out_r: &mut [f32],
    ) -> bool {
        if !self.active {
            return false;
        }
        let Some(sample_id) = self.sample_id else {
            self.stop(streams);
            return false;
        };
        let Some(sample) = samples.sample(sample_id) else {
            self.stop(streams);
            return false;
        };

        let n = out_l.len().min(out_r.len());
        let ratio = (self.base_ratio * pitch_mod_ratio).clamp(0.05, 8.0);
        // Diffuse release tails use Balanced16 when Reference32 is selected (still >90 dB stopband, 2x faster).
        let eff_quality = if self.kind == VoiceKind::Release && quality == ResamplerQuality::Reference32 {
            ResamplerQuality::Balanced16
        } else {
            quality
        };
        let loop_reg = if self.kind == VoiceKind::Sustain {
            sample.loops.first().copied()
        } else {
            None
        };
        let end_frame = if self.kind == VoiceKind::Release {
            sample.release_end_frame
        } else {
            sample.total_frames
        };

        let res_start = sample.resident_start_frame;
        let res_end = sample.resident_end_frame();
        let mut had_underrun = false;
        let mut window_buf = [0.0_f32; STREAM_WINDOW_LEN * 2];

        for i in 0..n {
            // Check end-of-sample or wrap active loop seamlessly.
            if let Some(lp) = loop_reg {
                let loop_end = (lp.end_inclusive + 1) as f64;
                let loop_len = loop_end - lp.start as f64;
                if loop_len > 1.0 && self.phase >= loop_end {
                    self.phase -= loop_len;
                }
            } else if self.phase >= (end_frame.saturating_sub(1)) as f64 {
                self.stop(streams);
                break;
            }

            // Fast path: phase is safely inside the resident RAM window.
            let safe_res_hi = res_end.saturating_sub(18) as f64;
            let (mut sl, mut sr) = if self.phase >= res_start as f64 && self.phase < safe_res_hi {
                let local_phase = self.phase - res_start as f64;
                eval_resident_stereo(sample, resampler, local_phase, ratio, eff_quality)
            } else if let Some(handle) = self.stream {
                // Hybrid / streamed region: assemble tiny stack window across resident + ring slot.
                let center = self.phase.floor().max(0.0) as usize;
                let win_start = center.saturating_sub(STREAM_WINDOW_RADIUS);
                if let Some(slot) = streams.slot(handle) {
                    let mut missing = false;
                    for k in 0..STREAM_WINDOW_LEN {
                        let abs_f = win_start + k;
                        let (fl, fr) = if abs_f >= res_start && abs_f < res_end {
                            read_resident_frame(sample, abs_f)
                        } else if abs_f >= end_frame {
                            (0.0, 0.0)
                        } else if let Some(pair) = slot.get_stereo_frame(abs_f) {
                            pair
                        } else if slot.is_eof() {
                            (0.0, 0.0)
                        } else {
                            missing = true;
                            (0.0, 0.0)
                        };
                        window_buf[k * 2] = fl;
                        window_buf[k * 2 + 1] = fr;
                    }
                    // Free consumed frames behind the resampler tail for the I/O worker.
                    let release_behind = center.saturating_sub(STREAM_WINDOW_RADIUS + 8);
                    if release_behind > res_end {
                        slot.advance_read_frame(release_behind);
                    }
                    if missing && !had_underrun {
                        had_underrun = true;
                        // Smooth 4 ms fade-out on disk underrun instead of a hard click.
                        if self.fade_len == 0 || self.fade_in {
                            self.begin_fade_out(192, 0.5);
                        }
                    }
                    let local_phase = self.phase - win_start as f64;
                    resampler.sample_stereo(
                        &window_buf,
                        STREAM_WINDOW_LEN,
                        local_phase,
                        ratio,
                        eff_quality,
                    )
                } else {
                    self.stop(streams);
                    break;
                }
            } else {
                // Fully resident sample near its end: clamp cleanly inside resident slice.
                let local_phase = (self.phase - res_start as f64)
                    .clamp(0.0, sample.resident_frames.saturating_sub(1) as f64);
                eval_resident_stereo(sample, resampler, local_phase, ratio, eff_quality)
            };

            // Optional smooth loop-boundary crossfade (for loops with LoopCrossfadeLength > 0).
            if let Some(lp) = loop_reg
                && sample.loop_crossfade_frames > 0
            {
                let xf = sample.loop_crossfade_frames as f64;
                let loop_end = (lp.end_inclusive + 1) as f64;
                let dist_to_end = loop_end - self.phase;
                if dist_to_end > 0.0 && dist_to_end < xf && lp.start as f64 >= xf {
                    let t = ((xf - dist_to_end) / xf) as f32;
                    let pre_loop_pos = lp.start as f64 - dist_to_end - res_start as f64;
                    let (pl, pr) =
                        eval_resident_stereo(sample, resampler, pre_loop_pos, ratio, quality);
                    sl = sl * (1.0 - t) + pl * t;
                    sr = sr * (1.0 - t) + pr * t;
                }
            }

            // Record unscaled waveform into sustain history ring for release alignment.
            if self.kind == VoiceKind::Sustain && self.fade_len == 0 {
                let w = self.tail_write_frame * 2;
                self.tail_ring[w] = sl;
                self.tail_ring[w + 1] = sr;
                self.tail_write_frame = (self.tail_write_frame + 1) % TAIL_HISTORY_FRAMES;
                if self.tail_valid_frames < TAIL_HISTORY_FRAMES {
                    self.tail_valid_frames += 1;
                }
            }

            // Apply crossfade envelope if transitioning.
            let mut env = 1.0_f32;
            if self.fade_len > 0 {
                let t = (self.fade_pos as f32 / self.fade_len as f32).min(1.0);
                let (out_g, in_g) = adaptive_crossfade_gains(t, self.fade_linear_blend);
                env = if self.fade_in { in_g } else { out_g };
                self.fade_pos += 1;
                if self.fade_pos >= self.fade_len {
                    if self.fade_in {
                        self.fade_len = 0;
                        self.fade_pos = 0;
                    } else {
                        self.stop(streams);
                        break;
                    }
                }
            }

            let g = self.gain * amp_mod * env;
            out_l[i] += sl * g;
            out_r[i] += sr * g;

            self.phase += ratio;
            self.age_frames += 1;
        }

        had_underrun
    }
}

#[inline]
fn eval_resident_stereo(
    sample: &LoadedSample,
    resampler: &SincResamplerBank,
    local_phase: f64,
    ratio: f64,
    quality: ResamplerQuality,
) -> (f32, f32) {
    if sample.channels >= 2 {
        resampler.sample_stereo(
            &sample.samples,
            sample.resident_frames,
            local_phase,
            ratio,
            quality,
        )
    } else {
        let m = resampler.sample_mono(&sample.samples, local_phase, ratio, quality);
        (m, m)
    }
}

#[inline]
fn read_resident_frame(sample: &LoadedSample, abs_frame: usize) -> (f32, f32) {
    let rel = abs_frame.saturating_sub(sample.resident_start_frame);
    if rel >= sample.resident_frames {
        return (0.0, 0.0);
    }
    if sample.channels >= 2 {
        let base = rel * sample.channels as usize;
        (sample.samples[base], sample.samples[base + 1])
    } else {
        let m = sample.samples[rel];
        (m, m)
    }
}
