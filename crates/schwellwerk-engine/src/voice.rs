//! Allocation-free, lock-free polyphonic voice state for attack/sustain and
//! hybrid resident+streamed release voices.
//!
//! Uses compact `Copy` `SampleId` and `StreamHandle` tokens so starting,
//! rendering, stealing, or finishing a voice NEVER allocates, NEVER clones/drops
//! an `Arc`, and NEVER locks a mutex on the audio thread.

use crate::sample_bank::{LoadedSample, SampleBank, SampleId};
use crate::streaming::{StreamHandle, StreamPool};
use schwellwerk_core::{PipeFamily, PipeId, WindchestId};
use schwellwerk_dsp::flush_denormal;
use schwellwerk_dsp::release_align::adaptive_crossfade_gains;
use schwellwerk_dsp::resampler::{ResamplerQuality, SincResamplerBank};
use schwellwerk_dsp::spectral_sustain::SpectralSustainOsc;
use schwellwerk_dsp::wind::PipeOnsetTransient;

/// Number of recent rendered stereo frames retained by every sustain voice for
/// instant multichannel cross-correlation release alignment at note-off.
pub const TAIL_HISTORY_FRAMES: usize = 64;

/// Stack window radius around `phase` when sampling across resident -> streamed
/// ring buffer boundaries (must exceed half of 32-tap sinc kernel = 16).
const STREAM_WINDOW_RADIUS: usize = 20;
/// Block-level staging buffer for streaming voices (512 stereo frames = 4 KB on stack).
/// Allows staging an entire chunk once with a single atomic Acquire load instead of
/// 88 atomic loads per sample.
const STREAM_STAGE_FRAMES: usize = 512;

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
    /// Cached physical pipe conductance `G` (m³ / (s·√Pa)) so the RT render loop never
    /// performs a linear rank/pipe lookup on `OrganDefinition`.
    pub pipe_conductance: f64,
    /// Physical pipe family (`Flue`, `Reed`, `Percussion`) for distinct wind pitch/timbre physics.
    pub pipe_family: PipeFamily,
    /// Cached dense index into `OrganEngine::rank_voicing` for O(1) live voicing lookup.
    pub rank_idx: usize,
    /// Pipe's nominal MIDI note (for live temperament retuning & slider-chest groove coupling).
    pub pipe_midi: u8,
    /// Whether this pipe accepts live temperament & A4 retuning.
    pub accepts_retuning: bool,
    /// Recorded sample pitch deviation from 12-TET in cents (from WAV `smpl` chunk),
    /// subtracted when retuning into a historical temperament so temperaments never stack.
    pub recorded_detune_cents: f64,
    /// Selected loop index into `sample.loops` (varied per attack & cycled on crossfaded loops).
    pub loop_index: usize,
    /// Mechanical tracker/action onset delay countdown in output frames (shared across layers).
    pub delay_frames: u32,
    /// Per-pipe Koenig (2026) groove-to-foot pneumatic onset transient ODE state.
    pub onset_transient: PipeOnsetTransient,
    /// Optional hybrid harmonic sustain oscillator for well-behaved flue pipes.
    pub spectral_osc: SpectralSustainOsc,
    /// Physical flue-pipe extinction droop on pallet closure (`extinction-restart.md`).
    pub extinction_droop_cents: f32,
    pub extinction_tau_s: f32,
    pub extinction_elapsed_s: f32,
    /// When true (wet-organ release tail), this voice already captured the swell-box state at
    /// note-off and bypasses the moving live enclosure so closing shutters never muffles room decay.
    pub bypass_live_enclosure: bool,
    pub release_swell_bright_db: f32,
    /// Slow thermal/turbulence pitch wander phase & rate (rad/s), phase-locked across perspectives.
    pub wander_phase: f64,
    pub wander_rate_rad_s: f64,
    /// Persistent Adler/Kuramoto mutual acoustic coupling phase (rad) and per-block pull (cents).
    pub coupling_phase_rad: f64,
    pub coupling_pull_cents: f64,
    /// Cached 3-D pipe mouth position (m) and harmonic number (8 = 8') for acoustic coupling.
    pub pipe_pos_m: [f32; 3],
    pub harmonic_number: u16,
    /// Per-voice subtle 1-pole high-shelf filter state for wind pressure & rank brightness tilt.
    tilt_lp_l: f32,
    tilt_lp_r: f32,
    /// Smoothly tracked per-voice amplitude modulation for click-free per-sample ramping.
    prev_amp_mod: f32,
    /// Optional release-tail shortening envelope (`1.0` -> `0.0` when user tightens wet releases).
    rel_env: f32,
    pub sample_id: Option<SampleId>,
    pub stream: Option<StreamHandle>,
    /// Continuous absolute source frame position (`f64` eliminates 13-bit quantization).
    pub phase: f64,
    /// Base playback ratio (`source_sr / engine_sr * voicing_pitch_ratio`).
    pub base_ratio: f64,
    /// Linear voice gain from 4-level voicing inheritance.
    pub gain: f32,
    /// Subtle 3-D facade stereo balance `(pan_l, pan_r)` derived from `PipeDefinition::position_m`
    /// when room spatialization is active (`(1.0, 1.0)` when bypassed / wet-native).
    pub pan_l: f32,
    pub pan_r: f32,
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
            pipe_conductance: 2.1e-5,
            pipe_family: PipeFamily::Flue,
            rank_idx: 0,
            pipe_midi: 60,
            accepts_retuning: true,
            recorded_detune_cents: 0.0,
            loop_index: 0,
            delay_frames: 0,
            onset_transient: PipeOnsetTransient::default(),
            spectral_osc: SpectralSustainOsc::default(),
            extinction_droop_cents: 0.0,
            extinction_tau_s: 0.0,
            extinction_elapsed_s: 0.0,
            bypass_live_enclosure: false,
            release_swell_bright_db: 0.0,
            wander_phase: 0.0,
            wander_rate_rad_s: 3.0,
            coupling_phase_rad: 0.0,
            coupling_pull_cents: 0.0,
            pipe_pos_m: [0.0; 3],
            harmonic_number: 8,
            tilt_lp_l: 0.0,
            tilt_lp_r: 0.0,
            prev_amp_mod: 1.0,
            rel_env: 1.0,
            sample_id: None,
            stream: None,
            phase: 0.0,
            base_ratio: 1.0,
            gain: 1.0,
            pan_l: 1.0,
            pan_r: 1.0,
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
        pipe_conductance: f64,
        pipe_family: PipeFamily,
        rank_idx: usize,
        pipe_midi: u8,
        accepts_retuning: bool,
        recorded_detune_cents: f64,
        loop_index: usize,
        delay_frames: u32,
        onset_transient: PipeOnsetTransient,
        warm_fade_in_frames: usize,
        wander_phase: f64,
        wander_rate_rad_s: f64,
        pipe_pos_m: [f32; 3],
        harmonic_number: u16,
        sample_id: SampleId,
        stream: Option<StreamHandle>,
        start_phase: f64,
        base_ratio: f64,
        gain: f32,
        pan_l: f32,
        pan_r: f32,
    ) {
        self.active = true;
        self.kind = VoiceKind::Sustain;
        self.pipe_id = pipe_id;
        self.layer_index = layer_index;
        self.windchest_id = windchest_id;
        self.pipe_conductance = pipe_conductance;
        self.pipe_family = pipe_family;
        self.rank_idx = rank_idx;
        self.pipe_midi = pipe_midi;
        self.accepts_retuning = accepts_retuning;
        self.recorded_detune_cents = recorded_detune_cents;
        self.loop_index = loop_index;
        self.delay_frames = delay_frames;
        self.onset_transient = onset_transient;
        self.spectral_osc.reset(
            ((pipe_id.rank as u64) << 16) ^ (pipe_id.index as u64) ^ ((layer_index as u64) << 40),
        );
        self.extinction_droop_cents = 0.0;
        self.extinction_tau_s = 0.0;
        self.extinction_elapsed_s = 0.0;
        self.bypass_live_enclosure = false;
        self.release_swell_bright_db = 0.0;
        self.wander_phase = wander_phase;
        self.wander_rate_rad_s = wander_rate_rad_s;
        self.coupling_phase_rad = wander_phase;
        self.coupling_pull_cents = 0.0;
        self.pipe_pos_m = pipe_pos_m;
        self.harmonic_number = harmonic_number.max(1);
        self.tilt_lp_l = 0.0;
        self.tilt_lp_r = 0.0;
        self.prev_amp_mod = 1.0;
        self.rel_env = 1.0;
        self.sample_id = Some(sample_id);
        self.stream = stream;
        self.phase = start_phase;
        self.base_ratio = base_ratio;
        self.gain = gain;
        self.pan_l = pan_l;
        self.pan_r = pan_r;
        self.age_frames = 0;
        self.fade_pos = 0;
        self.fade_len = warm_fade_in_frames;
        self.fade_in = warm_fade_in_frames > 0;
        self.fade_linear_blend = 0.0;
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
        pipe_family: PipeFamily,
        rank_idx: usize,
        pipe_midi: u8,
        accepts_retuning: bool,
        recorded_detune_cents: f64,
        sample_id: SampleId,
        stream: Option<StreamHandle>,
        start_phase: f64,
        base_ratio: f64,
        gain: f32,
        pan_l: f32,
        pan_r: f32,
        crossfade_frames: usize,
        linear_fade_blend: f32,
        extinction_droop_cents: f32,
        extinction_tau_s: f32,
    ) {
        self.active = true;
        self.kind = VoiceKind::Release;
        self.pipe_id = pipe_id;
        self.layer_index = layer_index;
        self.windchest_id = windchest_id;
        self.pipe_family = pipe_family;
        self.rank_idx = rank_idx;
        self.pipe_midi = pipe_midi;
        self.accepts_retuning = accepts_retuning;
        self.recorded_detune_cents = recorded_detune_cents;
        self.loop_index = 0;
        self.delay_frames = 0;
        self.onset_transient.active = false;
        self.extinction_droop_cents = extinction_droop_cents;
        self.extinction_tau_s = extinction_tau_s;
        self.extinction_elapsed_s = 0.0;
        self.tilt_lp_l = 0.0;
        self.tilt_lp_r = 0.0;
        self.prev_amp_mod = 1.0;
        self.rel_env = 1.0;
        self.sample_id = Some(sample_id);
        self.stream = stream;
        self.phase = start_phase;
        self.base_ratio = base_ratio;
        self.gain = gain;
        self.pan_l = pan_l;
        self.pan_r = pan_r;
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
        amp_mod_target: f32,
        brightness_db: f32,
        release_decay_mul: f32,
        apply_spatial_pan: bool,
        use_spectral_sustain: bool,
        pressure_rel_dp: f32,
        engine_sample_rate: f64,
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
        let mut loop_reg = if self.kind == VoiceKind::Sustain && !sample.loops.is_empty() {
            sample
                .loops
                .get(self.loop_index % sample.loops.len())
                .copied()
        } else {
            None
        };
        let end_frame = if self.kind == VoiceKind::Release {
            sample.release_end_frame
        } else {
            sample.total_frames
        };

        let amp_start = self.prev_amp_mod;
        self.prev_amp_mod = amp_mod_target;
        let amp_step = if n > 0 {
            (amp_mod_target - amp_start) / n as f32
        } else {
            0.0
        };
        let mut amp_cur = amp_start;

        // Lightweight 1-pole high-shelf (~1.8 kHz @ 48 kHz) for wind pressure & rank brightness tilt.
        // Strictly bypassed (zero extra FLOPs) when `brightness_db` is within ±0.15 dB!
        let use_tilt = brightness_db.abs() > 0.15;
        let tilt_hf_gain = if use_tilt {
            10.0_f32.powf(brightness_db.clamp(-12.0, 12.0) / 20.0) - 1.0
        } else {
            0.0
        };
        const TILT_ALPHA: f32 = 0.21; // ~1.8 kHz crossover at 48 kHz

        let res_start = sample.resident_start_frame;
        let res_end = sample.resident_end_frame();
        let safe_res_hi = res_end.saturating_sub(18) as f64;
        let mut had_underrun = false;

        let spectral_model = if use_spectral_sustain && self.kind == VoiceKind::Sustain {
            sample.spectral_sustain.as_ref()
        } else {
            None
        };
        let spectral_inst_f0 = spectral_model
            .map(|m| m.f0_hz * ratio * (engine_sample_rate / sample.sample_rate.max(1) as f64))
            .unwrap_or(0.0);
        let spectral_xfade_step = 1.0_f32 / (0.040 * engine_sample_rate as f32).max(64.0);

        // Staging cache for streamed chunks (filled once per chunk instead of once per sample!).
        let mut stage_buf = [0.0_f32; STREAM_STAGE_FRAMES * 2];
        let mut stage_start: usize = 0;
        let mut stage_len: usize = 0;
        let mut max_center_read: usize = 0;

        for i in 0..n {
            // Tracker-action onset micro-delay countdown (phase-locked across pipe perspectives).
            if self.delay_frames > 0 {
                self.delay_frames -= 1;
                amp_cur += amp_step;
                continue;
            }

            // Check end-of-sample or wrap active loop seamlessly.
            if let Some(lp) = loop_reg {
                let loop_end = (lp.end_inclusive + 1) as f64;
                let loop_len = loop_end - lp.start as f64;
                if loop_len > 1.0 && self.phase >= loop_end {
                    self.phase -= loop_len;
                    // On multi-loop samples with loop crossfading, progress to the next loop
                    // so long held notes never repeat one fixed period mechanically.
                    if sample.loops.len() > 1 && sample.loop_crossfade_frames > 0 {
                        let next_idx = (self.loop_index + 1) % sample.loops.len();
                        let next_lp = sample.loops[next_idx];
                        if self.phase >= next_lp.start as f64
                            && self.phase < (next_lp.end_inclusive + 1) as f64
                        {
                            self.loop_index = next_idx;
                            loop_reg = Some(next_lp);
                        }
                    }
                }
            } else if self.phase >= (end_frame.saturating_sub(1)) as f64 {
                self.stop(streams);
                break;
            }

            // Hybrid spectral sustain fast-path: once past `anchor_frame` + 40 ms crossfade,
            // synthesize steady flue sustain directly from the zero-aliasing harmonic model!
            let in_spectral = spectral_model.is_some_and(|m| self.phase >= m.anchor_frame as f64);
            let (mut sl, mut sr) = if let (true, Some(spec)) = (in_spectral, spectral_model) {
                if self.spectral_osc.blend == 0.0 {
                    let overshoot = (self.phase - spec.anchor_frame as f64).max(0.0);
                    self.spectral_osc.phase_rad = (overshoot
                        * std::f64::consts::TAU
                        * spec.f0_hz
                        / sample.sample_rate.max(1) as f64)
                        .rem_euclid(std::f64::consts::TAU);
                }
                let (hl, hr) = self.spectral_osc.step_sample(
                    spec,
                    spectral_inst_f0,
                    engine_sample_rate,
                    pressure_rel_dp,
                );
                let b = (self.spectral_osc.blend + spectral_xfade_step).min(1.0);
                self.spectral_osc.blend = b;
                if b >= 0.9999 {
                    (hl, hr)
                } else {
                    let local_phase = (self.phase - res_start as f64)
                        .clamp(0.0, sample.resident_frames.saturating_sub(1) as f64);
                    let (wl, wr) =
                        eval_resident_stereo(sample, resampler, local_phase, ratio, eff_quality);
                    (wl * (1.0 - b) + hl * b, wr * (1.0 - b) + hr * b)
                }
            } else if self.phase >= res_start as f64 && self.phase < safe_res_hi {
                let local_phase = self.phase - res_start as f64;
                eval_resident_stereo(sample, resampler, local_phase, ratio, eff_quality)
            } else if let Some(handle) = self.stream {
                // Hybrid / streamed region: stage a whole contiguous chunk once per block/chunk.
                let center = self.phase.floor().max(0.0) as usize;
                let need_lo = center.saturating_sub(STREAM_WINDOW_RADIUS);
                let need_hi = center + STREAM_WINDOW_RADIUS + 2;
                if stage_len == 0 || need_lo < stage_start || need_hi > stage_start + stage_len {
                    let Some(slot) = streams.slot(handle) else {
                        self.stop(streams);
                        break;
                    };
                    let remaining_out = n - i;
                    let est_span = ((remaining_out as f64) * ratio).ceil() as usize
                        + STREAM_WINDOW_RADIUS * 2
                        + 4;
                    let fill_len = est_span.min(STREAM_STAGE_FRAMES);
                    let s0 = need_lo;
                    let (r_bound, w_bound, is_eof) = slot.window_bounds();
                    let mut missing = false;

                    // Fill [s0 .. s0 + fill_len) from (1) resident prefix, (2) ring bulk copy, (3) zero/EOF.
                    let mut k = 0usize;
                    while k < fill_len {
                        let abs_f = s0 + k;
                        if abs_f >= res_start && abs_f < res_end {
                            let avail = (res_end - abs_f).min(fill_len - k);
                            for j in 0..avail {
                                let (fl, fr) = read_resident_frame(sample, abs_f + j);
                                stage_buf[(k + j) * 2] = fl;
                                stage_buf[(k + j) * 2 + 1] = fr;
                            }
                            k += avail;
                        } else if abs_f >= end_frame {
                            let avail = fill_len - k;
                            stage_buf[k * 2..(k + avail) * 2].fill(0.0);
                            k += avail;
                        } else if abs_f >= r_bound && abs_f < w_bound {
                            let avail = (w_bound - abs_f).min(end_frame - abs_f).min(fill_len - k);
                            slot.copy_published_stereo_unchecked(
                                abs_f,
                                avail,
                                &mut stage_buf[k * 2..(k + avail) * 2],
                            );
                            k += avail;
                        } else if is_eof {
                            let avail = fill_len - k;
                            stage_buf[k * 2..(k + avail) * 2].fill(0.0);
                            k += avail;
                        } else {
                            missing = true;
                            stage_buf[k * 2] = 0.0;
                            stage_buf[k * 2 + 1] = 0.0;
                            k += 1;
                        }
                    }

                    stage_start = s0;
                    stage_len = fill_len;

                    if missing && !had_underrun {
                        had_underrun = true;
                        // Smooth 4 ms fade-out on disk underrun instead of a hard click.
                        if self.fade_len == 0 || self.fade_in {
                            self.begin_fade_out(192, 0.5);
                        }
                    }
                }
                if center > max_center_read {
                    max_center_read = center;
                }
                let local_phase = self.phase - stage_start as f64;
                resampler.sample_stereo(&stage_buf, stage_len, local_phase, ratio, eff_quality)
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

            // Optional release-tail shortening (allows drying out wet sample sets cleanly
            // before applying a different room preset or custom IR, and frees voices early!).
            if self.kind == VoiceKind::Release && release_decay_mul < 0.999_999 {
                self.rel_env = flush_denormal(self.rel_env * release_decay_mul);
                env *= self.rel_env;
                if self.rel_env < 1e-4 {
                    self.stop(streams);
                    break;
                }
            }

            if use_tilt {
                self.tilt_lp_l = flush_denormal(self.tilt_lp_l + TILT_ALPHA * (sl - self.tilt_lp_l));
                self.tilt_lp_r = flush_denormal(self.tilt_lp_r + TILT_ALPHA * (sr - self.tilt_lp_r));
                sl += tilt_hf_gain * (sl - self.tilt_lp_l);
                sr += tilt_hf_gain * (sr - self.tilt_lp_r);
            }

            let g = self.gain * amp_cur * env;
            if apply_spatial_pan {
                out_l[i] += sl * g * self.pan_l;
                out_r[i] += sr * g * self.pan_r;
            } else {
                out_l[i] += sl * g;
                out_r[i] += sr * g;
            }

            amp_cur += amp_step;
            self.phase += ratio;
            self.age_frames += 1;
        }

        // Advance the streaming ring read cursor ONCE per block instead of once per sample.
        if max_center_read > 0
            && let Some(handle) = self.stream
            && let Some(slot) = streams.slot(handle)
        {
            let release_behind = max_center_read.saturating_sub(STREAM_WINDOW_RADIUS + 8);
            if release_behind > res_end {
                slot.advance_read_frame(release_behind);
            }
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
