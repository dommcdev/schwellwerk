//! Top-level polyphonic organ rendering engine.
//!
//! Combines:
//! - Physical pipe identity (`ConsoleState`),
//! - Hybrid attack-resident + lock-free async disk streaming (`SampleBank` + `StreamPool`),
//! - 32-tap adaptive Kaiser-sinc resampling (`SincResamplerBank`),
//! - Multichannel NCC release alignment (`align_release_multichannel`),
//! - Coupled pneumatic wind network with recording-condition delta (`WindDeltaTracker`),
//! - Dal Moro (2023) / Braasch (2008) two-path swell box (`SwellBoxProcessor`).

use crate::sample_bank::{SampleBank, SampleId};
use crate::streaming::StreamPool;
use crate::voice::{TAIL_HISTORY_FRAMES, Voice, VoiceKind};
use schwellwerk_core::{
    AcousticsKind, ConsoleAction, ConsoleState, CouplerId, DeviceId, EnclosureId, ManualId,
    OrganDefinition, PipeFamily, PipeId, PipeVoicingOverride, RankId, RankVoicingOverride, StopId,
    TremulantId, TremulantKind, WindchestId,
};
use schwellwerk_dsp::cents_to_ratio;
use schwellwerk_dsp::coupling::{
    CouplingConfig, CouplingNode, is_celeste_rank_name, step_coupling_block,
};
use schwellwerk_dsp::direct_diffuse::DirectDiffuseSplitter;
use schwellwerk_dsp::enclosure::SwellBoxProcessor;
use schwellwerk_dsp::eq::{MasterEq, MasterEqParams};
use schwellwerk_dsp::release_align::{ReleaseAlignConfig, align_release_multichannel};
use schwellwerk_dsp::resampler::{ResamplerQuality, SincResamplerBank};
use schwellwerk_dsp::spatial::{PartitionedConvolver, RoomControls, RoomPreset, SpatialRoomEngine};
use schwellwerk_dsp::temperament::Temperament;
use schwellwerk_dsp::tremulant::{TremulantParams, TremulantState};
use schwellwerk_dsp::wind::{
    NOMINAL_PALLET_TAU_S, PipeOnsetTransient, WindBranchParams, WindDeltaTracker,
    extinction_droop_params, pipe_wind_response, slider_groove_rel_delta,
};
use std::collections::BTreeMap;
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct EngineConfig {
    pub sample_rate: u32,
    pub max_voices: usize,
    /// Number of pre-allocated concurrent disk-streaming slots (for long releases).
    pub stream_slots: usize,
    /// When true, uses a deterministic synchronous streamer (for offline renders & tests);
    /// when false, spawns the real-time background disk I/O worker thread.
    pub sync_streaming: bool,
    pub resampler_quality: ResamplerQuality,
    /// Default release crossfade length (ms) if ODF omits one.
    pub default_release_crossfade_ms: f32,
    /// Enable coupled pneumatic wind network modeling.
    /// Note: pitch modulation is still gated off for `AcousticsKind::Wet` unless
    /// `allow_wet_wind_pitch_mod` is explicitly set.
    pub enable_wind_model: bool,
    pub allow_wet_wind_pitch_mod: bool,
    /// Enable Adler-style pipe-to-pipe mutual acoustic coupling between near-unison flue pipes
    /// on the same windchest (excludes celeste ranks; gated off on wet sets unless allowed).
    pub enable_pipe_coupling: bool,
    /// Enable continuous blower motor & room ambience utility layers when provided by the ODF.
    pub enable_blower_ambient: bool,
    /// Enable mechanical key-action attack/release noise layers when provided by the ODF.
    pub enable_key_action_noise: bool,
    /// Enable lightweight Direct/Diffuse separation and release-tail swell isolation on wet
    /// sample sets so moving swell shutters never muffle already-emitted cathedral reverb.
    pub enable_wet_direct_diffuse: bool,
    /// Enable hybrid spectral/harmonic sustain synthesis for well-behaved flue pipes
    /// (preserves recorded attacks & releases while unlocking pitch-pure wind sag & coupling on wet sets).
    pub enable_spectral_sustain: bool,
    /// Scales wind sag response (`0.0` = rock-solid electric, `1.0` = natural, `2.0` = historic flexible).
    pub wind_strength: f32,
    /// Enable persistent spatial room engine (early reflections + FDN late field).
    pub enable_room_engine: bool,
    /// Active historical or modern temperament.
    pub temperament: Temperament,
    /// User-defined 12-note temperament offsets in cents (`C..B`), active when `temperament == Custom`.
    pub custom_temperament_cents: [f64; 12],
    /// Target tuning pitch A4 in Hz (e.g., 440.0, 415.0 Baroque, 436.0 Lemmer).
    pub reference_a4_hz: f64,
    /// Recorded base pitch A4 of the loaded organ in Hz.
    pub organ_base_a4_hz: f64,
    /// Master output trim in dB (0.0 = unity).
    pub master_gain_db: f32,
    /// Organic natural micro-variation intensity (`0.0` = bit-strict sampler, `0.35` = subtle
    /// realistic tracker onset spread, micro-pitch & micro-amplitude life, `1.0` = historic).
    pub natural_variation: f32,
    /// Optional mechanical tracker touch sensitivity (`0.0` = classic organ on/off,
    /// `0.0..=1.0` = softer key velocity gently softens the initial 10–45 ms pallet-opening chiff
    /// without altering steady-state sustain loudness).
    pub touch_sensitivity: f32,
    /// Ambient church temperature deviation in °C (`0.0` = recorded reference temperature).
    /// Physics: flue pipes shift `+3.0 cents / °C` (speed of sound `c ∝ sqrt(T)`), while
    /// lingual reeds stay nearly fixed (`+0.3 cents / °C`), modeling authentic seasonal drift!
    pub temperature_delta_c: f32,
    /// Recorded release tail length scale (`0.15..=1.0`; `1.0` = unaltered full recording,
    /// `< 1.0` smoothly shortens wet release tails to prevent double reverb in custom rooms).
    pub release_tail_scale: f32,
    /// Mid/Side stereo image width (`0.0` = mono, `1.0` = natural recording, `1.5` = wide gallery).
    pub stereo_width: f32,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            sample_rate: 48_000,
            max_voices: 2048,
            stream_slots: 256,
            sync_streaming: false,
            resampler_quality: ResamplerQuality::Reference32,
            default_release_crossfade_ms: 15.0,
            enable_wind_model: true,
            allow_wet_wind_pitch_mod: false,
            enable_pipe_coupling: true,
            enable_blower_ambient: true,
            enable_key_action_noise: true,
            enable_wet_direct_diffuse: true,
            enable_spectral_sustain: false,
            wind_strength: 1.0,
            enable_room_engine: false,
            temperament: Temperament::Original,
            custom_temperament_cents: [0.0; 12],
            reference_a4_hz: 440.0,
            organ_base_a4_hz: 440.0,
            master_gain_db: 0.0,
            natural_variation: 0.35,
            touch_sensitivity: 0.0,
            temperature_delta_c: 0.0,
            release_tail_scale: 1.0,
            stereo_width: 1.0,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct EngineMetrics {
    pub active_sustain_voices: usize,
    pub active_release_voices: usize,
    pub active_stream_slots: usize,
    pub peak_voices: usize,
    pub voice_steals: u64,
    pub stream_opens: u64,
    pub stream_underruns: u64,
    pub total_releases_aligned: u64,
    pub sum_release_ncc: f64,
    pub min_release_ncc: f32,
    pub peak_output_abs: f32,
    pub last_block_peak_l: f32,
    pub last_block_peak_r: f32,
    pub primary_chest_pressure_pa: f32,
}

impl EngineMetrics {
    pub fn mean_release_ncc(&self) -> f32 {
        if self.total_releases_aligned == 0 {
            0.0
        } else {
            (self.sum_release_ncc / self.total_releases_aligned as f64) as f32
        }
    }
}

/// Complete real-time-safe organ engine (also usable deterministically offline).
pub struct OrganEngine {
    pub organ: OrganDefinition,
    pub console: ConsoleState,
    pub samples: SampleBank,
    pub config: EngineConfig,
    pub metrics: EngineMetrics,
    streams: StreamPool,
    resampler: Arc<SincResamplerBank>,
    voices: Vec<Voice>,
    /// Compact list of active indices into `voices` (pre-allocated to `max_voices`, zero alloc).
    active_voices: Vec<usize>,
    wind_branches: BTreeMap<WindchestId, WindDeltaTracker>,
    /// Live per-rank voicing overrides (dense Vec indexed by `rank_id_to_idx`, zero alloc on RT).
    rank_voicing: Vec<RankVoicingOverride>,
    /// Precomputed celeste flag per rank (excluded from mutual acoustic locking to preserve beats).
    rank_is_celeste: Vec<bool>,
    rank_id_to_idx: std::collections::HashMap<RankId, usize>,
    /// Pre-allocated per-block scratch buffers for Adler pipe-to-pipe acoustic coupling (zero RT alloc).
    coupling_nodes: Vec<CouplingNode>,
    coupling_pulls: Vec<f64>,
    coupling_config: CouplingConfig,
    /// Live per-pipe voicing overrides (pre-populated for every pipe in `OrganEngine::new` -> zero RT alloc).
    pipe_voicing: std::collections::HashMap<PipeId, PipeVoicingOverride>,
    /// Per-windchest architectural depth scaling `(dir_scale, dif_scale)` for 3-D division placement.
    wc_depth_scales: Vec<(f32, f32)>,
    /// Per-windchest zero-latency Direct/Diffuse coherence splitters for wet-sample physics.
    wc_splitters: Vec<DirectDiffuseSplitter>,
    enclosures: BTreeMap<EnclosureId, SwellBoxProcessor>,
    tremulants: BTreeMap<TremulantId, TremulantState>,
    /// Pre-allocated per-pipe last release timestamp (output frames) for hot-restrike attack selection.
    last_release_frame: std::collections::HashMap<PipeId, u64>,
    total_rendered_frames: u64,
    /// Deterministic xorshift64 PRNG for multi-loop selection (zero alloc, RT-safe).
    rng_state: u64,
    /// Pre-allocated room engines so switching presets on the RT thread is strictly zero-alloc.
    /// 0 = St. Jakobus Ilmenau, 1 = Romantic Cathedral, 2 = Intimate Chapel, 3 = Symphonic Hall.
    room_presets: [SpatialRoomEngine; 4],
    active_room_preset: usize,
    room_controls: RoomControls,
    custom_convolver: Option<Box<PartitionedConvolver>>,
    master_eq: MasterEq,
    /// Half-width (metres) of the organ's 3-D pipe facade X-span for subtle spatial panning.
    facade_half_width_m: f32,
    /// Per-perspective mixer gains (`0.0..=2.0`, indexed by `layer_index 0..8`).
    pub perspective_gains: [f32; 8],
    /// Reusable per-windchest scratch buffers (zero allocation in `render_block`).
    scratch_l: Vec<f32>,
    scratch_r: Vec<f32>,
    rel_scratch_l: Vec<f32>,
    rel_scratch_r: Vec<f32>,
    dir_l: Vec<f32>,
    dir_r: Vec<f32>,
    dif_l: Vec<f32>,
    dif_r: Vec<f32>,
    room_dir_l: Vec<f32>,
    room_dir_r: Vec<f32>,
    room_dif_l: Vec<f32>,
    room_dif_r: Vec<f32>,
}

impl OrganEngine {
    pub fn new(organ: OrganDefinition, samples: SampleBank, config: EngineConfig) -> Self {
        let console = ConsoleState::from_organ(&organ);
        let mut voices = Vec::with_capacity(config.max_voices);
        voices.resize_with(config.max_voices, Voice::default);
        let active_voices = Vec::with_capacity(config.max_voices);

        let shared_samples: Arc<[Arc<crate::sample_bank::LoadedSample>]> =
            samples.all_samples().to_vec().into();
        let streams = if config.sync_streaming {
            StreamPool::new_sync(config.stream_slots, shared_samples)
        } else {
            StreamPool::new_async(config.stream_slots, shared_samples)
        };

        let mut wind_branches = BTreeMap::new();
        for wc in &organ.windchests {
            let params = if let Some(phys) = wc.physics {
                WindBranchParams {
                    nominal_pressure_pa: phys.nominal_pressure_pa,
                    blower_pressure_pa: phys.blower_pressure_pa,
                    regulator_volume_m3: phys.regulator_volume_m3,
                    lid_area_m2: phys.lid_area_m2,
                    lid_mass_kg: phys.lid_mass_kg,
                    lid_damping_ns_m: phys.lid_damping_ns_m,
                    chest_volume_m3: phys.chest_volume_m3,
                    ..WindBranchParams::default()
                }
            } else {
                WindBranchParams::default()
            };
            wind_branches.insert(wc.id, WindDeltaTracker::new(params));
        }
        if wind_branches.is_empty() {
            wind_branches.insert(1, WindDeltaTracker::new(WindBranchParams::default()));
        }

        let mut enclosures = BTreeMap::new();
        for enc in &organ.enclosures {
            let hf_db = enc.high_shelf_attenuation_db.unwrap_or(-20.0);
            let hf_hz = enc.high_shelf_hz.unwrap_or(840.0);
            enclosures.insert(
                enc.id,
                SwellBoxProcessor::new(
                    config.sample_rate as f32,
                    enc.min_amplitude.max(0.05),
                    hf_db,
                    hf_hz,
                    enc.default_position,
                ),
            );
        }

        let mut tremulants = BTreeMap::new();
        for (idx, tr) in organ.tremulants.iter().enumerate() {
            let params = match tr.kind {
                TremulantKind::Synth {
                    period_ms,
                    start_rate,
                    stop_rate,
                    amp_mod_depth_pct,
                } => TremulantParams {
                    freq_hz: (1000.0 / period_ms.max(40.0)) as f64,
                    start_time_s: (15.0 / start_rate.max(5.0)) as f64,
                    stop_time_s: (15.0 / stop_rate.max(5.0)) as f64,
                    amp_depth: (amp_mod_depth_pct * 0.01).clamp(0.01, 0.25),
                    ..TremulantParams::default()
                },
                TremulantKind::Wave => TremulantParams::default(),
            };
            let mut st = TremulantState::new(params, (idx as u64) + 1);
            st.set_engaged(tr.default_engaged);
            tremulants.insert(tr.id, st);
        }

        let room_presets = [
            SpatialRoomEngine::new(config.sample_rate as f32, RoomPreset::st_jakobus_ilmenau()),
            SpatialRoomEngine::new(config.sample_rate as f32, RoomPreset::romantic_cathedral()),
            SpatialRoomEngine::new(config.sample_rate as f32, RoomPreset::intimate_chapel()),
            SpatialRoomEngine::new(config.sample_rate as f32, RoomPreset::symphonic_hall()),
        ];

        let rank_voicing = vec![RankVoicingOverride::default(); organ.ranks.len().max(1)];
        let rank_is_celeste: Vec<bool> = organ
            .ranks
            .iter()
            .map(|r| is_celeste_rank_name(&r.name))
            .collect();
        let mut rank_id_to_idx = std::collections::HashMap::with_capacity(organ.ranks.len());
        for (idx, r) in organ.ranks.iter().enumerate() {
            rank_id_to_idx.insert(r.id, idx);
        }
        let mut last_release_frame = std::collections::HashMap::new();
        let mut pipe_voicing = std::collections::HashMap::new();
        let mut max_abs_x = 0.0_f32;
        for r in &organ.ranks {
            for p in &r.pipes {
                last_release_frame.insert(p.id, 0u64);
                pipe_voicing.insert(p.id, PipeVoicingOverride::default());
                if let Some([x, _, _]) = p.position_m {
                    max_abs_x = max_abs_x.max(x.abs());
                }
            }
        }
        let facade_half_width_m = if max_abs_x > 0.25 { max_abs_x } else { 4.0 };
        // Architectural front-to-back division depth in the church when room acoustics are active:
        // Positiv/Rückpositiv/Solo = closer/more direct; Swell/rear enclosed = deeper/more diffuse.
        let wc_depth_scales: Vec<(f32, f32)> = organ
            .windchests
            .iter()
            .map(|wc| {
                let l = wc.name.to_ascii_lowercase();
                if l.contains("positiv") || l.contains("rück") || l.contains("ruck") || l.contains("solo") || l.contains("brust") {
                    (1.12, 0.88)
                } else if !wc.enclosures.is_empty() || l.contains("swell") || l.contains("schwell") || l.contains("récit") || l.contains("recit") || l.contains("echo") {
                    (0.86, 1.12)
                } else if l.contains("pedal") {
                    (0.96, 1.04)
                } else {
                    (1.0, 1.0)
                }
            })
            .collect();

        let wc_splitters: Vec<DirectDiffuseSplitter> = (0..organ.windchests.len().max(1))
            .map(|_| DirectDiffuseSplitter::new(config.sample_rate as f32, 15.0))
            .collect();

        let master_eq = MasterEq::new(config.sample_rate as f64);

        let mut engine = Self {
            organ,
            console,
            samples,
            config,
            metrics: EngineMetrics {
                min_release_ncc: 1.0,
                primary_chest_pressure_pa: 850.0,
                ..Default::default()
            },
            streams,
            resampler: Arc::new(SincResamplerBank::new()),
            voices,
            active_voices,
            wind_branches,
            rank_voicing,
            rank_is_celeste,
            rank_id_to_idx,
            coupling_nodes: Vec::with_capacity(128),
            coupling_pulls: vec![0.0; 128],
            coupling_config: CouplingConfig::default(),
            pipe_voicing,
            wc_depth_scales,
            wc_splitters,
            enclosures,
            tremulants,
            last_release_frame,
            total_rendered_frames: 0,
            rng_state: 0x517C_C1B7_2722_0A95,
            room_presets,
            active_room_preset: 0,
            room_controls: RoomControls::default(),
            custom_convolver: None,
            master_eq,
            facade_half_width_m,
            perspective_gains: [1.0; 8],
            scratch_l: vec![0.0; 2048],
            scratch_r: vec![0.0; 2048],
            rel_scratch_l: vec![0.0; 2048],
            rel_scratch_r: vec![0.0; 2048],
            dir_l: vec![0.0; 2048],
            dir_r: vec![0.0; 2048],
            dif_l: vec![0.0; 2048],
            dif_r: vec![0.0; 2048],
            room_dir_l: vec![0.0; 2048],
            room_dir_r: vec![0.0; 2048],
            room_dif_l: vec![0.0; 2048],
            room_dif_r: vec![0.0; 2048],
        };
        if !engine.config.enable_key_action_noise {
            engine.set_key_action_noise_enabled(false);
        }
        if engine.config.enable_blower_ambient {
            engine.set_blower_ambient_enabled(true);
        }
        engine
    }

    /// Enable or disable continuous blower & room ambience utility layers (RT-safe, zero alloc).
    pub fn set_blower_ambient_enabled(&mut self, enabled: bool) {
        self.config.enable_blower_ambient = enabled;
        let mut pipe_ids = [PipeId { rank: 0, index: 0 }; 16];
        let mut count = 0usize;
        for u in &self.organ.utility_noises {
            if count < 16 && (!enabled || u.default_enabled) {
                pipe_ids[count] = u.pipe_id;
                count += 1;
            }
        }
        for &pid in &pipe_ids[..count] {
            let already_on = self
                .voices
                .iter()
                .any(|v| v.active && v.kind == VoiceKind::Sustain && v.pipe_id == pid && v.fade_len == 0);
            if enabled && !already_on {
                self.trigger_pipe_on(pid, 100);
            } else if !enabled && already_on {
                self.trigger_pipe_off(pid);
            }
        }
    }

    /// Enable or disable mechanical key-action attack/release utility stops.
    pub fn set_key_action_noise_enabled(&mut self, enabled: bool) {
        self.config.enable_key_action_noise = enabled;
        let actions = self
            .console
            .set_key_action_noise_enabled(&self.organ, enabled);
        self.apply_actions(&actions);
    }

    pub fn set_stop(&mut self, stop: StopId, engaged: bool) {
        let actions = self.console.set_stop(&self.organ, stop, engaged);
        self.apply_actions(&actions);
    }

    pub fn set_coupler(&mut self, coupler: CouplerId, engaged: bool) {
        let actions = self.console.set_coupler(&self.organ, coupler, engaged);
        self.apply_actions(&actions);
    }

    pub fn recall_combination(&mut self, combo_id: u32) {
        let actions = self.console.recall_combination(&self.organ, combo_id);
        self.apply_actions(&actions);
    }

    pub fn set_perspective_gain(&mut self, layer: u8, gain: f32) {
        if (layer as usize) < self.perspective_gains.len() {
            self.perspective_gains[layer as usize] = gain.clamp(0.0, 2.0);
        }
    }

    /// Update live per-rank voicing (gain, tuning, brightness tilt, release level). Zero alloc.
    #[inline]
    pub fn set_rank_voicing(&mut self, rank_id: RankId, mut voicing: RankVoicingOverride) {
        voicing.gain_db = voicing.gain_db.clamp(-18.0, 12.0);
        voicing.tuning_cents = voicing.tuning_cents.clamp(-50.0, 50.0);
        voicing.brightness_db = voicing.brightness_db.clamp(-12.0, 12.0);
        voicing.release_gain_db = voicing.release_gain_db.clamp(-12.0, 6.0);
        if let Some(&idx) = self.rank_id_to_idx.get(&rank_id)
            && let Some(slot) = self.rank_voicing.get_mut(idx)
        {
            *slot = voicing;
        }
    }

    /// Update live individual-pipe voicing (gain & fine tuning). Zero alloc on RT thread.
    #[inline]
    pub fn set_pipe_voicing(&mut self, pipe_id: PipeId, mut voicing: PipeVoicingOverride) {
        voicing.gain_db = voicing.gain_db.clamp(-18.0, 12.0);
        voicing.tuning_cents = voicing.tuning_cents.clamp(-50.0, 50.0);
        if let Some(slot) = self.pipe_voicing.get_mut(&pipe_id) {
            *slot = voicing;
        }
    }

    pub fn set_tremulant(&mut self, tremulant: TremulantId, engaged: bool) {
        let actions = self.console.set_tremulant(tremulant, engaged);
        self.apply_actions(&actions);
    }

    /// Reconfigure sample-rate-dependent DSP state (enclosures & room engines).
    /// Must be called off the real-time audio thread (e.g. before starting a `cpal` stream).
    pub fn set_sample_rate(&mut self, sample_rate: u32) {
        if self.config.sample_rate == sample_rate {
            return;
        }
        self.config.sample_rate = sample_rate;
        for enc in &self.organ.enclosures {
            let cur_pos = self
                .enclosures
                .get(&enc.id)
                .map(|e| e.current_position())
                .unwrap_or(enc.default_position);
            let hf_db = enc.high_shelf_attenuation_db.unwrap_or(-20.0);
            let hf_hz = enc.high_shelf_hz.unwrap_or(840.0);
            self.enclosures.insert(
                enc.id,
                SwellBoxProcessor::new(
                    sample_rate as f32,
                    enc.min_amplitude.max(0.05),
                    hf_db,
                    hf_hz,
                    cur_pos,
                ),
            );
        }
        self.room_presets = [
            SpatialRoomEngine::new(sample_rate as f32, RoomPreset::st_jakobus_ilmenau()),
            SpatialRoomEngine::new(sample_rate as f32, RoomPreset::romantic_cathedral()),
            SpatialRoomEngine::new(sample_rate as f32, RoomPreset::intimate_chapel()),
            SpatialRoomEngine::new(sample_rate as f32, RoomPreset::symphonic_hall()),
        ];
        for r in &mut self.room_presets {
            r.set_controls(self.room_controls);
        }
        self.master_eq.set_sample_rate(sample_rate as f64);
    }

    #[inline]
    pub fn set_master_eq(&mut self, params: MasterEqParams) {
        self.master_eq.set_params(params);
    }

    pub fn set_room_preset(&mut self, preset: RoomPreset) {
        self.room_presets[self.active_room_preset] =
            SpatialRoomEngine::new(self.config.sample_rate as f32, preset);
        self.custom_convolver = None;
    }

    /// Allocation-free RT-safe room preset selection:
    /// `0` = Off (organ's own recording), `1` = St. Jakobus Ilmenau (Warm Parish Church),
    /// `2` = Romantic Cathedral, `3` = Intimate Chapel, `4` = Symphonic Concert Hall.
    #[inline]
    pub fn select_room_preset(&mut self, idx: u8) {
        match idx {
            0 => self.config.enable_room_engine = false,
            1 => {
                self.active_room_preset = 0;
                self.config.enable_room_engine = true;
            }
            2 => {
                self.active_room_preset = 1;
                self.config.enable_room_engine = true;
            }
            3 => {
                self.active_room_preset = 2;
                self.config.enable_room_engine = true;
            }
            _ => {
                self.active_room_preset = 3;
                self.config.enable_room_engine = true;
            }
        }
    }

    /// Update live reverb shaping controls across all pre-allocated room presets (zero alloc).
    #[inline]
    pub fn set_room_controls(&mut self, controls: RoomControls) {
        self.room_controls = controls;
        for r in &mut self.room_presets {
            r.set_controls(controls);
        }
    }

    /// Load a custom stereo WAV room impulse response into the partitioned FFT convolver.
    pub fn set_custom_ir(&mut self, ir_left: &[f32], ir_right: &[f32]) {
        self.custom_convolver = Some(Box::new(PartitionedConvolver::from_stereo_ir(
            ir_left, ir_right, 256,
        )));
    }

    /// Swap a pre-built custom IR convolver on the RT thread (zero allocation; returns the
    /// old convolver so the caller can drop it off the RT thread).
    #[inline]
    pub fn swap_custom_convolver(
        &mut self,
        next: Option<Box<PartitionedConvolver>>,
    ) -> Option<Box<PartitionedConvolver>> {
        self.config.enable_room_engine = next.is_some();
        std::mem::replace(&mut self.custom_convolver, next)
    }

    pub fn key_down(&mut self, device: DeviceId, manual: ManualId, midi_note: u8, velocity: u8) {
        let actions = self
            .console
            .key_down(&self.organ, device, manual, midi_note, velocity);
        self.apply_actions(&actions);
    }

    pub fn key_up(&mut self, device: DeviceId, manual: ManualId, midi_note: u8) {
        let actions = self.console.key_up(&self.organ, device, manual, midi_note);
        self.apply_actions(&actions);
    }

    pub fn set_enclosure(&mut self, device: DeviceId, enclosure: EnclosureId, value: f32) {
        let actions = self.console.set_enclosure(device, enclosure, value);
        self.apply_actions(&actions);
    }

    pub fn device_disconnected(&mut self, device: DeviceId) {
        let actions = self.console.disconnect_device(&self.organ, device);
        self.apply_actions(&actions);
    }

    /// Allocation-free RT-safe panic: smoothly fades out all active musical voices without
    /// touching `self.console` (used by the live audio thread where `ConsoleRouter` owns console state).
    pub fn all_notes_off_voices(&mut self) {
        let fade = ((0.020 * self.config.sample_rate as f32) as usize).max(64);
        for v in &mut self.voices {
            if v.active && (v.fade_len == 0 || v.fade_in) {
                let is_utility = self.config.enable_blower_ambient
                    && self
                        .organ
                        .utility_noises
                        .iter()
                        .any(|u| u.pipe_id == v.pipe_id);
                if !is_utility {
                    v.begin_fade_out(fade, 0.5);
                }
            }
        }
    }

    pub fn all_notes_off(&mut self) {
        self.all_notes_off_voices();
        self.console = ConsoleState::from_organ(&self.organ);
    }

    pub fn enclosure_position(&self, enclosure: EnclosureId) -> f32 {
        self.enclosures
            .get(&enclosure)
            .map(|e| e.current_position())
            .unwrap_or(1.0)
    }

    /// Apply a single resolved `ConsoleAction`. Strictly allocation-free on the RT thread.
    pub fn apply_action(&mut self, action: &ConsoleAction) {
        match *action {
            ConsoleAction::PipeOn { pipe, velocity } => self.trigger_pipe_on(pipe, velocity),
            ConsoleAction::PipeOff { pipe } => self.trigger_pipe_off(pipe),
            ConsoleAction::EnclosureChanged { enclosure, value } => {
                if let Some(proc) = self.enclosures.get_mut(&enclosure) {
                    proc.set_target(value);
                }
            }
            ConsoleAction::TremulantChanged { tremulant, engaged } => {
                if let Some(tr) = self.tremulants.get_mut(&tremulant) {
                    tr.set_engaged(engaged);
                }
            }
        }
    }

    pub fn apply_actions(&mut self, actions: &[ConsoleAction]) {
        for action in actions {
            self.apply_action(action);
        }
    }

    fn allocate_voice_slot(&mut self) -> usize {
        if let Some(idx) = self.voices.iter().position(|v| !v.active) {
            if !self.active_voices.contains(&idx) {
                self.active_voices.push(idx);
            }
            return idx;
        }
        // Energy-aware stealing: prefer already-fading voices, then oldest release voice,
        // never a held sustain note if avoidable.
        self.metrics.voice_steals += 1;
        let victim = self
            .voices
            .iter()
            .enumerate()
            .filter(|(_, v)| v.fade_len > 0 && !v.fade_in)
            .max_by_key(|(_, v)| v.fade_pos)
            .or_else(|| {
                self.voices
                    .iter()
                    .enumerate()
                    .filter(|(_, v)| v.kind == VoiceKind::Release)
                    .max_by_key(|(_, v)| v.age_frames)
            })
            .or_else(|| {
                self.voices
                    .iter()
                    .enumerate()
                    .max_by_key(|(_, v)| v.age_frames)
            })
            .map(|(i, _)| i)
            .unwrap_or(0);
        self.voices[victim].stop(&self.streams);
        if !self.active_voices.contains(&victim) {
            self.active_voices.push(victim);
        }
        victim
    }

    #[inline]
    fn next_rng(&mut self) -> u64 {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng_state = x;
        x
    }

    #[inline]
    fn is_wave_tremulant_active(&self, windchest_id: WindchestId) -> bool {
        let Some(wc) = self.organ.windchest(windchest_id) else {
            return false;
        };
        for &tid in &wc.tremulants {
            if let Some(tdef) = self.organ.tremulants.iter().find(|t| t.id == tid)
                && matches!(tdef.kind, TremulantKind::Wave)
                && self.tremulants.get(&tid).is_some_and(|st| st.is_engaged())
            {
                return true;
            }
        }
        false
    }

    fn trigger_pipe_on(&mut self, pipe_id: PipeId, velocity: u8) {
        let Some(voicing) = self.organ.effective_pipe_voicing(pipe_id) else {
            return;
        };
        let (windchest_id, pipe_family) = self
            .organ
            .rank(pipe_id.rank)
            .map(|r| (r.windchest_id, r.pipe_family))
            .unwrap_or((1, PipeFamily::Flue));
        let rank_idx = self.rank_id_to_idx.get(&pipe_id.rank).copied().unwrap_or(0);
        let (pipe_midi, pipe_conductance, pipe_pitch_frac_override, pipe_pos_m) =
            match self.organ.pipe(pipe_id) {
                Some(p) => (
                    p.midi_note,
                    p.conductance.unwrap_or(2.1e-5),
                    p.midi_pitch_fraction_override,
                    p.position_m,
                ),
                None => (60, 2.1e-5, None, None),
            };
        let pipe_pos_x = pipe_pos_m.map(|pos| pos[0]);
        // Physical 3-D mouth coordinates for acoustic coupling: use imported 3-D layout when
        // available, else a realistic slider-chest spacing (~4.5 cm per semitone, ~14 cm per rank).
        let eff_pos_m = pipe_pos_m.unwrap_or([
            (pipe_midi as f32 - 60.0) * 0.045,
            (rank_idx as f32) * 0.14,
            0.0,
        ]);
        let harmonic_number = voicing.harmonic_number.max(1);
        // Subtle equal-power facade pan from 3-D pipe X coordinate (max ±35% width, preserves stereo).
        let (pan_l, pan_r) = if let Some(x) = pipe_pos_x {
            let norm = (x / self.facade_half_width_m).clamp(-1.0, 1.0) * 0.35;
            let angle = (norm + 1.0) * std::f32::consts::FRAC_PI_4;
            (angle.cos() * std::f32::consts::SQRT_2, angle.sin() * std::f32::consts::SQRT_2)
        } else {
            (1.0, 1.0)
        };
        let accepts_retuning = voicing.accepts_retuning;
        let wave_trem_on = self.is_wave_tremulant_active(windchest_id);
        let ms_since_release = self
            .last_release_frame
            .get(&pipe_id)
            .copied()
            .filter(|&last| last > 0 && self.total_rendered_frames >= last)
            .map(|last| {
                ((self.total_rendered_frames - last) * 1000 / self.config.sample_rate as u64) as u32
            });

        // Deterministic per-attack natural variation shared across ALL perspectives of this pipe
        // (keeps multi-mic imaging 100% phase-locked while giving chords organic tracker bloom!).
        let loop_seed = self.next_rng() as usize;
        let wander_phase =
            ((self.next_rng() >> 11) as f64 / ((1u64 << 53) as f64)) * std::f64::consts::TAU;
        let wander_rate_rad_s = (0.35
            + 0.40 * ((self.next_rng() >> 11) as f64 / ((1u64 << 53) as f64)))
            * std::f64::consts::TAU;
        let touch = self.config.touch_sensitivity.clamp(0.0, 1.0);
        // Live pallet opening time `tau_omega_live_s` for Koenig (2026) GrooveFootState:
        // nominal ~15 ms at standard touch, smoothly lengthened up to ~55 ms on gentle key presses.
        let tau_omega_live_s = if touch > 1e-3 && pipe_family == PipeFamily::Flue && velocity < 110 {
            let softness = ((110 - velocity) as f64 / 110.0) * touch as f64;
            NOMINAL_PALLET_TAU_S + softness * 0.040
        } else {
            NOMINAL_PALLET_TAU_S
        };
        let var_amt = self.config.natural_variation.clamp(0.0, 1.0);
        let allow_pitch_var = self.organ.metadata.acoustics != AcousticsKind::Wet
            || self.config.allow_wet_wind_pitch_mod;
        let (var_pitch_cents, var_gain_mul, delay_frames) = if var_amt > 1e-4 {
            let r1 = ((self.next_rng() >> 11) as f64 / ((1u64 << 53) as f64)) * 2.0 - 1.0;
            let r2 = ((self.next_rng() >> 11) as f64 / ((1u64 << 53) as f64)) * 2.0 - 1.0;
            let r3 = (self.next_rng() >> 11) as f64 / ((1u64 << 53) as f64);
            // Deterministic per-physical-pipe hand-tuning offset (±0.5 c * var) so multi-stop
            // choruses (8' + 4' + 2' + Mixture) shimmer naturally instead of phase-cancelling.
            let pipe_hash = ((pipe_id.rank as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
                ^ (pipe_id.index as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9))
                .wrapping_mul(0x94D0_49BB_1331_11EB);
            let static_hand_tune = (((pipe_hash >> 11) as f64 / ((1u64 << 53) as f64)) * 2.0 - 1.0)
                * 0.50
                * var_amt as f64;
            let p_cents = if allow_pitch_var {
                r1 * 0.35 * var_amt as f64 + static_hand_tune
            } else {
                0.0
            };
            let g_db = (r2 * 0.25 * var_amt as f64) as f32;
            let jitter_ms = (r3 * 2.2 * var_amt as f64) as f32;
            let total_delay_ms = (voicing.tracker_delay_ms.max(0.0) + jitter_ms).min(40.0);
            let d_frames =
                ((total_delay_ms * 0.001) * self.config.sample_rate as f32).round() as u32;
            (p_cents, 10.0_f32.powf(g_db / 20.0), d_frames)
        } else {
            let d_frames = ((voicing.tracker_delay_ms.max(0.0) * 0.001)
                * self.config.sample_rate as f32)
                .round() as u32;
            (0.0, 1.0, d_frames)
        };

        // Collect per-layer start parameters into a fixed stack array (max 8 Hauptwerk perspectives)
        // -> ZERO heap allocation!
        // (layer_idx, attack_id, base_ratio, gain, needs_stream, res_end, total_frames, start_phase, rec_detune, loop_idx, warm_fade_frames, warmth)
        let mut to_start: [(u8, SampleId, f64, f32, bool, usize, usize, f64, f64, usize, usize, f32); 8] =
            [(0, SampleId(0), 1.0, 1.0, false, 0, 0, 0.0, 0.0, 0, 0, 0.0); 8];
        let mut count = 0usize;

        if let Some(loaded) = self.samples.get(pipe_id) {
            for layer in &loaded.layers {
                if count >= 8 {
                    break;
                }
                let Some(attack_id) = select_attack(
                    &self.samples,
                    &layer.attacks,
                    velocity,
                    wave_trem_on,
                    ms_since_release,
                ) else {
                    continue;
                };
                let Some(attack) = self.samples.sample(attack_id) else {
                    continue;
                };
                let sr_ratio = attack.sample_rate as f64 / self.config.sample_rate as f64;
                // Store base ratio WITHOUT temperament/A4 so live tuning updates held notes!
                let pitch_ratio =
                    cents_to_ratio(voicing.total_pitch_cents() + layer.pitch_cents + var_pitch_cents);
                let base_ratio = sr_ratio * pitch_ratio;
                let gain = voicing.linear_gain() * layer.linear_gain * var_gain_mul;
                let needs_stream = attack.needs_streaming(attack.total_frames);
                let rec_detune = pipe_pitch_frac_override
                    .or(attack.midi_pitch_fraction_cents)
                    .unwrap_or(0.0);
                let loop_idx = if attack.loops.is_empty() {
                    0
                } else {
                    loop_seed % attack.loops.len()
                };

                // Warm-pipe rapid restart (`extinction-restart.md`):
                // If this pipe was released < 150 ms ago and the ODF did NOT provide a dedicated
                // hot-restrike sample, residual groove/pipe energy softens & skips part of the cold chiff.
                let has_authored_hot = attack.max_time_since_last_release_ms.is_some();
                let warmth = if !has_authored_hot && pipe_family == PipeFamily::Flue {
                    ms_since_release
                        .filter(|&ms| ms < 150)
                        .map(|ms| (1.0 - ms as f32 / 150.0).clamp(0.0, 1.0))
                        .unwrap_or(0.0)
                } else {
                    0.0
                };
                let mut start_phase = attack.attack_start_frame as f64;
                let mut warm_fade_frames = 0usize;
                if warmth > 0.05 {
                    if let Some(lp) = attack.loops.get(loop_idx) {
                        let pre_loop = (lp.start as usize).saturating_sub(attack.attack_start_frame);
                        if pre_loop > 1024 {
                            let max_skip = ((0.022 * attack.sample_rate as f64) as usize)
                                .min((pre_loop as f64 * 0.35) as usize)
                                .min(pre_loop.saturating_sub(512));
                            let skip = (max_skip as f32 * warmth).round() as usize;
                            if skip > 32 {
                                start_phase += skip as f64;
                                warm_fade_frames =
                                    ((0.006 * self.config.sample_rate as f32).round() as usize)
                                        .max(32);
                            }
                        }
                    }
                }

                to_start[count] = (
                    layer.layer_index,
                    attack_id,
                    base_ratio,
                    gain,
                    needs_stream,
                    attack.resident_end_frame(),
                    attack.total_frames,
                    start_phase,
                    rec_detune,
                    loop_idx,
                    warm_fade_frames,
                    warmth,
                );
                count += 1;
            }
        }

        for &(
            layer_idx,
            attack_id,
            base_ratio,
            gain,
            needs_stream,
            res_end,
            total_frames,
            start_phase,
            rec_detune,
            loop_idx,
            warm_fade_frames,
            warmth,
        ) in &to_start[..count]
        {
            let stream = if needs_stream {
                let h = self.streams.open_stream(attack_id, res_end, total_frames);
                if h.is_some() {
                    self.metrics.stream_opens += 1;
                }
                h
            } else {
                None
            };
            let onset_transient = PipeOnsetTransient::new(
                pipe_midi,
                pipe_family == PipeFamily::Reed,
                pipe_family == PipeFamily::Percussion,
                tau_omega_live_s,
                warmth,
            );
            let slot = self.allocate_voice_slot();
            self.voices[slot].start_sustain(
                pipe_id,
                layer_idx,
                windchest_id,
                pipe_conductance,
                pipe_family,
                rank_idx,
                pipe_midi,
                accepts_retuning,
                rec_detune,
                loop_idx,
                delay_frames,
                onset_transient,
                warm_fade_frames,
                wander_phase,
                wander_rate_rad_s,
                eff_pos_m,
                harmonic_number,
                attack_id,
                stream,
                start_phase,
                base_ratio,
                gain,
                pan_l,
                pan_r,
            );
        }
    }

    fn trigger_pipe_off(&mut self, pipe_id: PipeId) {
        // Release ALL active sustain perspective layers for this physical pipe (max 8, stack-only).
        let mut sus_slots = [0usize; 8];
        let mut n_sus = 0usize;
        for (idx, v) in self.voices.iter().enumerate() {
            if v.active && v.kind == VoiceKind::Sustain && v.pipe_id == pipe_id && v.fade_len == 0 {
                if n_sus < 8 {
                    sus_slots[n_sus] = idx;
                    n_sus += 1;
                }
            }
        }
        if n_sus == 0 {
            return;
        }
        if let Some(entry) = self.last_release_frame.get_mut(&pipe_id) {
            *entry = self.total_rendered_frames.max(1);
        }

        for &sus_idx in &sus_slots[..n_sus] {
            let held_ms =
                (self.voices[sus_idx].age_frames * 1000 / self.config.sample_rate as u64) as u32;
            let base_ratio = self.voices[sus_idx].base_ratio;
            let gain = self.voices[sus_idx].gain;
            let pan_l = self.voices[sus_idx].pan_l;
            let pan_r = self.voices[sus_idx].pan_r;
            let windchest_id = self.voices[sus_idx].windchest_id;
            let pipe_family = self.voices[sus_idx].pipe_family;
            let rank_idx = self.voices[sus_idx].rank_idx;
            let layer_idx = self.voices[sus_idx].layer_index;
            let pipe_midi = self.voices[sus_idx].pipe_midi;
            let accepts_retuning = self.voices[sus_idx].accepts_retuning;
            let recorded_detune_cents = self.voices[sus_idx].recorded_detune_cents;
            let wave_trem_on = self.is_wave_tremulant_active(windchest_id);

            let mut tail_buf = [0.0_f32; TAIL_HISTORY_FRAMES * 2];
            let valid_tail = self.voices[sus_idx].copy_tail_history(&mut tail_buf);

            let release_id_opt = self.samples.get(pipe_id).and_then(|lp| {
                lp.layers
                    .iter()
                    .find(|l| l.layer_index == layer_idx)
                    .and_then(|l| select_release(&self.samples, &l.releases, held_ms, wave_trem_on))
            });

            let Some(release_id) = release_id_opt else {
                // Embedded release support: if the attack sample has an embedded release tail
                // past its loop end and `load_release` is true, exit the loop cleanly instead of cutting!
                let has_embedded_release = self.voices[sus_idx]
                    .sample_id
                    .and_then(|sid| self.samples.sample(sid))
                    .is_some_and(|s| {
                        s.load_release
                            && s.loops
                                .get(self.voices[sus_idx].loop_index % s.loops.len().max(1))
                                .is_some_and(|lp| {
                                    s.release_end_frame > (lp.end_inclusive as usize + 64)
                                })
                    });
                if has_embedded_release {
                    self.voices[sus_idx].kind = VoiceKind::Release;
                } else {
                    let fade_frames = ((0.030 * self.config.sample_rate as f32) as usize).max(64);
                    self.voices[sus_idx].begin_fade_out(fade_frames, 0.5);
                }
                continue;
            };
            let Some(release) = self.samples.sample(release_id) else {
                continue;
            };

            let cue = release.cue_point_frame;
            let ch = release.channels.max(1) as usize;
            let rel_slice = release.resident_slice_from(cue);

            let tail_energy: f32 = tail_buf[..valid_tail * 2].iter().map(|s| s * s).sum();
            let alignment = if valid_tail >= 16 && ch >= 2 && tail_energy > 1e-8 {
                let a = align_release_multichannel(
                    &tail_buf[..valid_tail * 2],
                    rel_slice,
                    2,
                    ReleaseAlignConfig::default(),
                );
                self.metrics.total_releases_aligned += 1;
                self.metrics.sum_release_ncc += a.correlation as f64;
                self.metrics.min_release_ncc = self.metrics.min_release_ncc.min(a.correlation);
                a
            } else {
                schwellwerk_dsp::release_align::ReleaseAlignment {
                    offset_frames: 0,
                    correlation: 0.0,
                    score: 0.0,
                    linear_fade_blend: 0.0,
                }
            };

            let xfade_ms = release
                .release_crossfade_ms
                .unwrap_or(self.config.default_release_crossfade_ms)
                .clamp(3.0, 200.0);
            let xfade_frames =
                ((xfade_ms * 0.001) * self.config.sample_rate as f32).round() as usize;
            let xfade_frames = xfade_frames.max(32);

            let stream = if release.needs_streaming(release.release_end_frame) {
                let h = self.streams.open_stream(
                    release_id,
                    release.resident_end_frame(),
                    release.release_end_frame,
                );
                if h.is_some() {
                    self.metrics.stream_opens += 1;
                }
                h
            } else {
                None
            };

            // Short-note staccato energy scaling: when an organ lacks a dedicated short
            // release sample and the key was held < 220 ms, scale the long room tail so a
            // crisp staccato touch doesn't unleash a full 5-second cathedral boom.
            let staccato_scale = if held_ms < 220
                && release.max_key_press_time_ms.is_none_or(|m| m > 400)
            {
                0.35 + 0.65 * (1.0 - (-(held_ms as f32) / 140.0).exp())
            } else {
                1.0
            };
            let rel_rank_gain = self
                .rank_voicing
                .get(rank_idx)
                .map(|rv| 10.0_f32.powf(rv.release_gain_db / 20.0))
                .unwrap_or(1.0);

            self.voices[sus_idx].begin_fade_out(xfade_frames, alignment.linear_fade_blend);

            let (droop_cents, droop_tau_s) = extinction_droop_params(
                pipe_midi,
                pipe_family == PipeFamily::Reed,
                pipe_family == PipeFamily::Percussion,
            );
            // Wet-organ release-tail swell isolation: capture the windchest's current enclosure
            // state at note-off so the cathedral reverb tail decays naturally in the nave even
            // if the organist sweeps the swell pedal immediately after releasing the key!
            let is_wet_enclosed = self.config.enable_wet_direct_diffuse
                && self.organ.metadata.acoustics == AcousticsKind::Wet
                && self
                    .organ
                    .windchest(windchest_id)
                    .is_some_and(|w| !w.enclosures.is_empty());
            let (rel_swell_gain, rel_swell_bright_db) = if is_wet_enclosed {
                let mut g = 1.0_f32;
                let mut b_db = 0.0_f32;
                if let Some(wc) = self.organ.windchest(windchest_id) {
                    for &enc_id in &wc.enclosures {
                        if let Some(enc) = self.enclosures.get(&enc_id) {
                            let theta = enc.current_position();
                            if theta < 0.999 {
                                let open_eff = enc.effective_open_fraction(theta);
                                let closed_eff = 1.0 - open_eff;
                                let min_g = enc.params.min_wall_gain;
                                g *= min_g + (1.0 - min_g) * open_eff;
                                b_db += (enc.params.wall_hf_isolation_db * 0.45 * closed_eff)
                                    .clamp(-12.0, 0.0);
                            }
                        }
                    }
                }
                (g, b_db)
            } else {
                (1.0, 0.0)
            };

            let rel_slot = self.allocate_voice_slot();
            let start_phase = (cue + alignment.offset_frames) as f64;
            self.voices[rel_slot].start_release(
                pipe_id,
                layer_idx,
                windchest_id,
                pipe_family,
                rank_idx,
                pipe_midi,
                accepts_retuning,
                recorded_detune_cents,
                release_id,
                stream,
                start_phase,
                base_ratio,
                gain * staccato_scale * rel_rank_gain * rel_swell_gain,
                pan_l,
                pan_r,
                xfade_frames,
                alignment.linear_fade_blend,
                droop_cents,
                droop_tau_s,
            );
            self.voices[rel_slot].bypass_live_enclosure = is_wet_enclosed;
            self.voices[rel_slot].release_swell_bright_db = rel_swell_bright_db;
        }
    }

    /// Render `left.len()` frames into `(left, right)` (overwriting buffers).
    /// Strictly allocation-free and lock-free for block sizes `<= 2048`.
    pub fn render_block(&mut self, left: &mut [f32], right: &mut [f32]) {
        let n = left.len().min(right.len());
        if n == 0 {
            return;
        }
        // In deterministic offline/sync mode, top up disk streams before rendering.
        self.streams.pump_sync();

        left[..n].fill(0.0);
        right[..n].fill(0.0);

        if self.scratch_l.len() < n {
            self.scratch_l.resize(n, 0.0);
            self.scratch_r.resize(n, 0.0);
            self.rel_scratch_l.resize(n, 0.0);
            self.rel_scratch_r.resize(n, 0.0);
            self.dir_l.resize(n, 0.0);
            self.dir_r.resize(n, 0.0);
            self.dif_l.resize(n, 0.0);
            self.dif_r.resize(n, 0.0);
            self.room_dir_l.resize(n, 0.0);
            self.room_dir_r.resize(n, 0.0);
            self.room_dif_l.resize(n, 0.0);
            self.room_dif_r.resize(n, 0.0);
        }

        let use_room = self.config.enable_room_engine;
        if use_room {
            self.room_dir_l[..n].fill(0.0);
            self.room_dir_r[..n].fill(0.0);
            self.room_dif_l[..n].fill(0.0);
            self.room_dif_r[..n].fill(0.0);
        }

        let dt = 1.0 / self.config.sample_rate as f64;
        let allow_pitch_mod = self.config.enable_wind_model
            && (self.organ.metadata.acoustics != AcousticsKind::Wet
                || self.config.allow_wet_wind_pitch_mod);

        // Advance shared mechanical tremulant clocks once per block into a fixed stack table
        // (synchronized per mechanism, scoped per windchest, zero allocation).
        let block_dt = n as f64 * dt;
        let mut trem_results: [(TremulantId, f32, f64); 32] = [(0, 1.0, 0.0); 32];
        let mut trem_count = 0usize;
        for (&tid, tr) in self.tremulants.iter_mut() {
            if tr.is_active() && trem_count < 32 {
                let (a, c) = tr.step_block(block_dt);
                trem_results[trem_count] = (tid, a, c);
                trem_count += 1;
            }
        }

        let mut sustain_count = 0usize;
        let mut release_count = 0usize;
        let mut primary_p_pa = 850.0_f32;

        for wc_idx in 0..self.organ.windchests.len().max(1) {
            let wc_id = self
                .organ
                .windchests
                .get(wc_idx)
                .map(|w| w.id)
                .unwrap_or(1);

            // Sum real physical pneumatic conductance ONLY for primary layer (`layer_index == 0`)
            // sustain voices so multi-perspective pipes charge the windchest ONCE and release
            // tails never consume wind! Also accumulate per-key slider-chest groove conductance.
            let mut active_sustain_wc = 0usize;
            let mut g_pipes = 0.0_f64;
            let mut groove_g = [0.0_f64; 128];
            for &idx in &self.active_voices {
                let v = &self.voices[idx];
                if v.active
                    && v.windchest_id == wc_id
                    && v.kind == VoiceKind::Sustain
                    && v.layer_index == 0
                {
                    active_sustain_wc += 1;
                    g_pipes += v.pipe_conductance;
                    groove_g[(v.pipe_midi as usize) & 127] += v.pipe_conductance;
                }
            }

            let mut chest_rel_dp = 0.0_f64;
            if self.config.enable_wind_model
                && let Some(tracker) = self.wind_branches.get_mut(&wc_id)
            {
                let mean_single_g = if active_sustain_wc > 0 {
                    g_pipes / active_sustain_wc as f64
                } else {
                    2.1e-5
                };
                for _ in 0..n {
                    tracker.step(dt, g_pipes, mean_single_g);
                }
                if wc_idx == 0 {
                    primary_p_pa = tracker.ensemble.chest_pressure_pa as f32;
                }
                chest_rel_dp = tracker.relative_coupled_deviation();
            }

            // Apply ONLY mechanical tremulants attached to this windchest (or all if unlinked).
            let wc_trems = self
                .organ
                .windchests
                .get(wc_idx)
                .map(|w| w.tremulants.as_slice())
                .unwrap_or(&[]);
            let mut wc_trem_amp = 1.0_f32;
            let mut wc_trem_cents = 0.0_f64;
            for &(tid, ta, tc) in &trem_results[..trem_count] {
                if wc_trems.is_empty() || wc_trems.contains(&tid) {
                    wc_trem_amp *= ta;
                    wc_trem_cents += tc;
                }
            }
            let trem_pitch_mod = if allow_pitch_mod && wc_trem_cents.abs() > 1e-4 {
                cents_to_ratio(wc_trem_cents)
            } else {
                1.0
            };

            self.scratch_l[..n].fill(0.0);
            self.scratch_r[..n].fill(0.0);
            let wc_has_enclosure = self
                .organ
                .windchests
                .get(wc_idx)
                .is_some_and(|w| !w.enclosures.is_empty());
            let isolate_wet_rel = self.config.enable_wet_direct_diffuse
                && self.organ.metadata.acoustics == AcousticsKind::Wet
                && wc_has_enclosure
                && !use_room;
            if isolate_wet_rel {
                self.rel_scratch_l[..n].fill(0.0);
                self.rel_scratch_r[..n].fill(0.0);
            }

            // Pipe-to-pipe mutual acoustic coupling ("Mitnahme") for near-unison flue pipes on
            // this windchest (excludes celeste ranks; enabled on dry sets, wet-pitch mode, or
            // wet flue pipes using harmonic spectral sustain!).
            if self.config.enable_pipe_coupling
                && (allow_pitch_mod || self.config.enable_spectral_sustain)
            {
                self.coupling_nodes.clear();
                let a4 = self.config.reference_a4_hz;
                for &idx in &self.active_voices {
                    let v = &mut self.voices[idx];
                    v.coupling_pull_cents = 0.0;
                    let voice_has_spectral = self.config.enable_spectral_sustain
                        && v.sample_id
                            .and_then(|sid| self.samples.sample(sid))
                            .is_some_and(|s| s.spectral_sustain.is_some());
                    if !v.active
                        || v.windchest_id != wc_id
                        || v.kind != VoiceKind::Sustain
                        || v.layer_index != 0
                        || v.pipe_family != PipeFamily::Flue
                        || self.rank_is_celeste.get(v.rank_idx).copied().unwrap_or(false)
                        || (!allow_pitch_mod && !voice_has_spectral)
                    {
                        continue;
                    }
                    if self.coupling_nodes.len() >= 128 {
                        break;
                    }
                    let pitch_hz = a4
                        * 2.0_f64.powf((v.pipe_midi as f64 - 69.0) / 12.0)
                        * (v.harmonic_number as f64 / 8.0)
                        * cents_to_ratio(v.recorded_detune_cents);
                    self.coupling_nodes.push(CouplingNode {
                        voice_idx: idx,
                        freq_hz: pitch_hz,
                        phase_rad: v.coupling_phase_rad,
                        pos_m: v.pipe_pos_m,
                        amp: v.gain,
                    });
                }
                let nc = self.coupling_nodes.len();
                if nc > 0 {
                    step_coupling_block(
                        &mut self.coupling_nodes[..nc],
                        &mut self.coupling_pulls[..nc],
                        block_dt,
                        &self.coupling_config,
                    );
                    for i in 0..nc {
                        let vi = self.coupling_nodes[i].voice_idx;
                        let pull = self.coupling_pulls[i];
                        let phase = self.coupling_nodes[i].phase_rad;
                        self.voices[vi].coupling_phase_rad = phase;
                        self.voices[vi].coupling_pull_cents = pull;
                        if pull.abs() > 1e-6 {
                            let pid = self.voices[vi].pipe_id;
                            // Propagate identical pull to all microphone perspectives of this pipe.
                            for &other_idx in &self.active_voices {
                                let ov = &mut self.voices[other_idx];
                                if ov.active
                                    && ov.kind == VoiceKind::Sustain
                                    && ov.layer_index > 0
                                    && ov.pipe_id == pid
                                {
                                    ov.coupling_pull_cents = pull;
                                }
                            }
                        }
                    }
                }
            }

            for &idx in &self.active_voices {
                let v = &mut self.voices[idx];
                if !v.active || v.windchest_id != wc_id {
                    continue;
                }
                let persp_g = self
                    .perspective_gains
                    .get(v.layer_index as usize)
                    .copied()
                    .unwrap_or(1.0);
                if persp_g <= 1e-4 {
                    continue;
                }

                let voice_has_spectral = self.config.enable_spectral_sustain
                    && v.kind == VoiceKind::Sustain
                    && v.sample_id
                        .and_then(|sid| self.samples.sample(sid))
                        .is_some_and(|s| s.spectral_sustain.is_some());
                let voice_allow_pitch = allow_pitch_mod || voice_has_spectral;

                // Physically-grounded per-pipe wind response: separate Flue vs Reed vs Percussion,
                // slider-chest shared-groove restriction, and Koenig (2026) GrooveFootState onset!
                let (wind_pitch_cents, wind_amp, wind_bright_db, voice_rel_dp) =
                    if self.config.enable_wind_model && v.kind == VoiceKind::Sustain {
                        let total_g_key = groove_g[(v.pipe_midi as usize) & 127];
                        let groove_dp = slider_groove_rel_delta(total_g_key, v.pipe_conductance);
                        let total_rel_dp = (chest_rel_dp + groove_dp)
                            * self.config.wind_strength.clamp(0.0, 2.5) as f64;
                        let (p_c, a_m, b_db) = pipe_wind_response(
                            v.pipe_family == PipeFamily::Reed,
                            v.pipe_family == PipeFamily::Percussion,
                            total_rel_dp,
                        );
                        let (onset_a, onset_b) = if v.onset_transient.active {
                            v.onset_transient.step_block(block_dt, total_rel_dp)
                        } else {
                            (1.0, 0.0)
                        };
                        (p_c, a_m * onset_a, b_db + onset_b, total_rel_dp as f32)
                    } else {
                        (0.0, 1.0, 0.0, 0.0)
                    };

                // Flue-pipe extinction droop on pallet closure (`extinction-restart.md`):
                // gated by `allow_pitch_mod` so wet recordings never detune their room reverb!
                let (ext_droop_cents, ext_bright_db) = if v.kind == VoiceKind::Release
                    && allow_pitch_mod
                    && v.extinction_tau_s > 0.0
                    && v.extinction_droop_cents < -0.1
                {
                    v.extinction_elapsed_s += block_dt as f32;
                    let frac = (1.0 - (-v.extinction_elapsed_s / v.extinction_tau_s).exp())
                        .clamp(0.0, 1.0);
                    (v.extinction_droop_cents as f64 * frac as f64, -1.5 * frac)
                } else {
                    (0.0, 0.0)
                };

                // Live per-rank & per-pipe voicing override (gain, tuning, brightness tilt).
                let rv = self
                    .rank_voicing
                    .get(v.rank_idx)
                    .copied()
                    .unwrap_or_default();
                let pv = self
                    .pipe_voicing
                    .get(&v.pipe_id)
                    .copied()
                    .unwrap_or_default();
                let combined_gain_db = rv.gain_db + pv.gain_db;
                let rv_gain = if combined_gain_db.abs() > 1e-4 {
                    10.0_f32.powf(combined_gain_db / 20.0)
                } else {
                    1.0
                };

                // Live temperament, A4, wind pitch, slow thermal wander, ambient temperature drift, and rank/pipe tuning.
                let mut total_cents = rv.tuning_cents + pv.tuning_cents;
                if self.config.temperature_delta_c.abs() > 0.01 && v.accepts_retuning {
                    let dt_c = self.config.temperature_delta_c.clamp(-10.0, 10.0) as f64;
                    total_cents += match v.pipe_family {
                        PipeFamily::Flue => dt_c * 3.0,
                        PipeFamily::Reed => dt_c * 0.3,
                        PipeFamily::Percussion => 0.0,
                    };
                }
                if voice_allow_pitch {
                    total_cents += wind_pitch_cents + ext_droop_cents + v.coupling_pull_cents;
                    if v.kind == VoiceKind::Sustain && self.config.natural_variation > 1e-4 {
                        v.wander_phase =
                            (v.wander_phase + v.wander_rate_rad_s * block_dt) % std::f64::consts::TAU;
                        total_cents +=
                            v.wander_phase.sin() * 0.22 * self.config.natural_variation as f64;
                    }
                }
                if v.accepts_retuning {
                    let mut c = self.config.temperament.retune_cents_with_custom(
                        v.pipe_midi,
                        self.config.reference_a4_hz,
                        self.config.organ_base_a4_hz,
                        &self.config.custom_temperament_cents,
                    );
                    if self.config.temperament != Temperament::Original {
                        c -= v.recorded_detune_cents;
                    }
                    total_cents += c;
                }
                let voice_pitch_mod = if total_cents.abs() > 1e-6 {
                    trem_pitch_mod * cents_to_ratio(total_cents)
                } else {
                    trem_pitch_mod
                };

                let total_amp = wind_amp * wc_trem_amp * persp_g * rv_gain;
                let total_brightness_db =
                    wind_bright_db + ext_bright_db + rv.brightness_db + v.release_swell_bright_db;

                let apply_spatial_pan =
                    use_room || self.organ.metadata.acoustics != AcousticsKind::Wet;
                let rel_scale = self.config.release_tail_scale.clamp(0.15, 1.0);
                let rel_decay_mul = if rel_scale >= 0.99 {
                    1.0_f32
                } else {
                    let tau_s = 0.06 + 1.80 * rel_scale * rel_scale;
                    (-1.0 / (tau_s * self.config.sample_rate as f32)).exp()
                };
                let (dst_l, dst_r) = if isolate_wet_rel && v.bypass_live_enclosure {
                    (&mut self.rel_scratch_l[..n], &mut self.rel_scratch_r[..n])
                } else {
                    (&mut self.scratch_l[..n], &mut self.scratch_r[..n])
                };
                let underrun = v.render_add(
                    &self.samples,
                    &self.streams,
                    &self.resampler,
                    self.config.resampler_quality,
                    voice_pitch_mod,
                    total_amp,
                    total_brightness_db,
                    rel_decay_mul,
                    apply_spatial_pan,
                    self.config.enable_spectral_sustain,
                    voice_rel_dp,
                    self.config.sample_rate as f64,
                    dst_l,
                    dst_r,
                );
                if underrun {
                    self.metrics.stream_underruns += 1;
                }
                if v.active {
                    match v.kind {
                        VoiceKind::Sustain => sustain_count += 1,
                        VoiceKind::Release => release_count += 1,
                    }
                }
            }

            // Apply Dal Moro two-path enclosures assigned to this windchest.
            if use_room {
                self.dir_l[..n].copy_from_slice(&self.scratch_l[..n]);
                self.dir_r[..n].copy_from_slice(&self.scratch_r[..n]);
                self.dif_l[..n].copy_from_slice(&self.scratch_l[..n]);
                self.dif_r[..n].copy_from_slice(&self.scratch_r[..n]);
                if let Some(wc) = self.organ.windchest(wc_id) {
                    let n_enc = wc.enclosures.len();
                    for (idx, &enc_id) in wc.enclosures.iter().enumerate() {
                        if let Some(enc) = self.enclosures.get_mut(&enc_id) {
                            if idx + 1 < n_enc {
                                // Cascade upstream nested enclosures in-place before the final split.
                                enc.process_stereo(&mut self.scratch_l[..n], &mut self.scratch_r[..n]);
                            } else {
                                // Split direct vs diffuse sends so closing shutters lowers DRR / C80!
                                enc.process_stereo_split(
                                    &self.scratch_l[..n],
                                    &self.scratch_r[..n],
                                    &mut self.dir_l[..n],
                                    &mut self.dir_r[..n],
                                    &mut self.dif_l[..n],
                                    &mut self.dif_r[..n],
                                );
                            }
                        }
                    }
                }
                let (d_sc, f_sc) = self.wc_depth_scales.get(wc_idx).copied().unwrap_or((1.0, 1.0));
                for i in 0..n {
                    self.room_dir_l[i] += self.dir_l[i] * d_sc;
                    self.room_dir_r[i] += self.dir_r[i] * d_sc;
                    self.room_dif_l[i] += self.dif_l[i] * f_sc;
                    self.room_dif_r[i] += self.dif_r[i] * f_sc;
                }
            } else {
                if let Some(wc) = self.organ.windchest(wc_id) {
                    if isolate_wet_rel
                        && let Some(splitter) = self.wc_splitters.get_mut(wc_idx)
                    {
                        // Direct/Diffuse wet-sample swell processing:
                        // Filter direct pipe speech fully through the Dal Moro swell box, while
                        // preserving a natural diffuse cathedral ambience floor around the closed box!
                        let any_partially_closed = wc.enclosures.iter().any(|eid| {
                            self.enclosures
                                .get(eid)
                                .is_some_and(|e| e.current_position() < 0.999)
                        });
                        if any_partially_closed {
                            splitter.split_stereo(
                                &self.scratch_l[..n],
                                &self.scratch_r[..n],
                                &mut self.dir_l[..n],
                                &mut self.dir_r[..n],
                                &mut self.dif_l[..n],
                                &mut self.dif_r[..n],
                            );
                            // Keep a subtle diffuse ambience sheen (~25% un-muffled room glow) while
                            // routing the full sustain through the Dal Moro swell box so closed reeds
                            // retain deep HF attenuation without sounding claustrophobic or dry.
                            let mut dif_sheen = 0.0_f32;
                            for &enc_id in &wc.enclosures {
                                if let Some(enc) = self.enclosures.get_mut(&enc_id) {
                                    let theta = enc.current_position();
                                    let open_eff = enc.effective_open_fraction(theta);
                                    let min_g = enc.params.min_wall_gain;
                                    enc.process_stereo(&mut self.scratch_l[..n], &mut self.scratch_r[..n]);
                                    dif_sheen = dif_sheen.max(
                                        0.22 * (1.0 - open_eff) * (min_g + (1.0 - min_g) * open_eff),
                                    );
                                }
                            }
                            for i in 0..n {
                                left[i] += self.scratch_l[i] + self.dif_l[i] * dif_sheen + self.rel_scratch_l[i];
                                right[i] += self.scratch_r[i] + self.dif_r[i] * dif_sheen + self.rel_scratch_r[i];
                            }
                        } else {
                            // Fully open: advance enclosure slews & bit-transparent sum!
                            for &enc_id in &wc.enclosures {
                                if let Some(enc) = self.enclosures.get_mut(&enc_id) {
                                    enc.process_stereo(&mut self.scratch_l[..n], &mut self.scratch_r[..n]);
                                }
                            }
                            for i in 0..n {
                                left[i] += self.scratch_l[i] + self.rel_scratch_l[i];
                                right[i] += self.scratch_r[i] + self.rel_scratch_r[i];
                            }
                        }
                    } else {
                        for &enc_id in &wc.enclosures {
                            if let Some(enc) = self.enclosures.get_mut(&enc_id) {
                                enc.process_stereo(&mut self.scratch_l[..n], &mut self.scratch_r[..n]);
                            }
                        }
                        for i in 0..n {
                            left[i] += self.scratch_l[i];
                            right[i] += self.scratch_r[i];
                        }
                    }
                } else {
                    for i in 0..n {
                        left[i] += self.scratch_l[i];
                        right[i] += self.scratch_r[i];
                    }
                }
            }
        }

        if use_room {
            if let Some(conv) = self.custom_convolver.as_mut() {
                left[..n].copy_from_slice(&self.room_dif_l[..n]);
                right[..n].copy_from_slice(&self.room_dif_r[..n]);
                conv.process_stereo(&mut left[..n], &mut right[..n]);
                let wet = 0.55 * self.room_controls.wet_level.clamp(0.0, 1.5);
                for i in 0..n {
                    left[i] = 0.55 * self.room_dir_l[i] + wet * left[i];
                    right[i] = 0.55 * self.room_dir_r[i] + wet * right[i];
                }
            } else {
                self.room_presets[self.active_room_preset].process_direct_diffuse(
                    &self.room_dir_l[..n],
                    &self.room_dir_r[..n],
                    &self.room_dif_l[..n],
                    &self.room_dif_r[..n],
                    &mut left[..n],
                    &mut right[..n],
                );
            }
        }

        // Mid/Side stereo image width (exact bypass at 1.0).
        let width = self.config.stereo_width.clamp(0.0, 1.5);
        if (width - 1.0).abs() > 0.005 {
            for i in 0..n {
                let m = 0.5 * (left[i] + right[i]);
                let s = 0.5 * (left[i] - right[i]) * width;
                left[i] = m + s;
                right[i] = m - s;
            }
        }

        self.master_eq.process_stereo(&mut left[..n], &mut right[..n]);

        let master = 10.0_f32.powf(self.config.master_gain_db / 20.0);
        let mut peak = self.metrics.peak_output_abs;
        let mut blk_l = 0.0_f32;
        let mut blk_r = 0.0_f32;
        for i in 0..n {
            let l = soft_limit_master(left[i] * master);
            let r = soft_limit_master(right[i] * master);
            left[i] = l;
            right[i] = r;
            let al = l.abs();
            let ar = r.abs();
            blk_l = blk_l.max(al);
            blk_r = blk_r.max(ar);
            peak = peak.max(al).max(ar);
        }

        // Compact finished voices out of `active_voices` in-place (zero allocation).
        let voices_ref = &self.voices;
        self.active_voices.retain(|&idx| voices_ref[idx].active);
        self.total_rendered_frames += n as u64;

        self.metrics.active_sustain_voices = sustain_count;
        self.metrics.active_release_voices = release_count;
        self.metrics.active_stream_slots = self.streams.active_slots();
        self.metrics.peak_voices = self.metrics.peak_voices.max(sustain_count + release_count);
        self.metrics.peak_output_abs = peak;
        self.metrics.last_block_peak_l = blk_l;
        self.metrics.last_block_peak_r = blk_r;
        self.metrics.primary_chest_pressure_pa = primary_p_pa;
    }
}

fn select_attack(
    bank: &SampleBank,
    attacks: &[SampleId],
    velocity: u8,
    wave_trem_on: bool,
    ms_since_release: Option<u32>,
) -> Option<SampleId> {
    let mut best: Option<(u8, u32, SampleId)> = None;
    for &id in attacks {
        let Some(a) = bank.sample(id) else {
            continue;
        };
        if let Some(req_trem) = a.is_tremulant
            && req_trem != wave_trem_on
        {
            continue;
        }
        if a.min_velocity > velocity {
            continue;
        }
        // Hot-restrike criteria: if sample requires a rapid restrike window, honor it.
        let restrike_specificity = match (a.max_time_since_last_release_ms, ms_since_release) {
            (Some(limit), Some(elapsed)) if elapsed <= limit => u32::MAX - limit,
            (Some(_), _) => continue,
            (None, _) => 0,
        };
        let is_better = match best {
            None => true,
            Some((prev_v, prev_r, _)) => {
                restrike_specificity > prev_r
                    || (restrike_specificity == prev_r && a.min_velocity > prev_v)
            }
        };
        if is_better {
            best = Some((a.min_velocity, restrike_specificity, id));
        }
    }
    best.map(|(_, _, id)| id)
        .or_else(|| attacks.first().copied())
}

/// Duration-aware release selection (matches GrandOrgue / Hauptwerk semantics):
/// pick the release matching tremulant state with the tightest
/// `max_key_press_time_ms >= held_ms`, falling back to infinite (`None`).
fn select_release(
    bank: &SampleBank,
    releases: &[SampleId],
    held_ms: u32,
    wave_trem_on: bool,
) -> Option<SampleId> {
    let mut best_bounded: Option<(u32, SampleId)> = None;
    let mut fallback_infinite: Option<SampleId> = None;

    for &id in releases {
        let Some(r) = bank.sample(id) else {
            continue;
        };
        if let Some(req_trem) = r.is_tremulant
            && req_trem != wave_trem_on
        {
            continue;
        }
        match r.max_key_press_time_ms {
            Some(limit) if limit >= held_ms => {
                if best_bounded.is_none_or(|(prev, _)| limit < prev) {
                    best_bounded = Some((limit, id));
                }
            }
            None => {
                if fallback_infinite.is_none() {
                    fallback_infinite = Some(id);
                }
            }
            _ => {}
        }
    }

    best_bounded
        .map(|(_, id)| id)
        .or(fallback_infinite)
        .or_else(|| releases.first().copied())
}

/// Transparent soft-knee master headroom protector:
/// - Bit-identical linear pass-through for `|x| <= 0.891` (`-1.0 dBFS`),
/// - Smooth `tanh` saturation above `-1.0 dBFS` asymptoting cleanly to `0.995`
///   so full-organ tutti chords never hard-clip in the OS audio mixer.
#[inline]
pub fn soft_limit_master(x: f32) -> f32 {
    const KNEE: f32 = 0.891_250_9; // -1.0 dBFS
    const HEADROOM: f32 = 0.103_749_1; // asymptotes to 0.995
    let ax = x.abs();
    if ax <= KNEE {
        x
    } else {
        let excess = (ax - KNEE) / HEADROOM;
        x.signum() * (KNEE + HEADROOM * excess.tanh())
    }
}
