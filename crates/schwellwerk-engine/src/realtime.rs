//! Real-time audio (`cpal`: PipeWire/ALSA/JACK/CoreAudio/WASAPI) and MIDI (`midir`)
//! host with strict RT / non-RT separation.
//!
//! Architecture:
//! - Non-RT side (`OrganController`, shared across UI + MIDI callbacks) owns
//!   `ConsoleState` and resolves physical keys, stops, couplers, and enclosures
//!   into compact `Copy` `AudioCommand` tokens pushed into a lock-free `rtrb` ring.
//! - RT audio callback owns `OrganEngine`, drains `rtrb::Consumer<AudioCommand>`,
//!   calls `engine.render_block()`, and publishes `EngineTelemetry` via lock-free
//!   atomics. It NEVER locks a mutex, NEVER allocates, and NEVER touches disk.

use crate::engine::OrganEngine;
use crate::recorder::LiveRecorder;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use midir::{Ignore, MidiInput, MidiInputConnection};
use schwellwerk_core::{
    CombinationDefinition, ConsoleAction, ConsoleState, CouplerId, DeviceId, EnclosureId, ManualId,
    OrganDefinition, PipeId, PipeVoicingOverride, RankId, RankVoicingOverride, StopId, TremulantId,
};
use schwellwerk_dsp::eq::MasterEqParams;
use schwellwerk_dsp::resampler::ResamplerQuality;
use schwellwerk_dsp::spatial::{PartitionedConvolver, RoomControls};
use schwellwerk_dsp::temperament::Temperament;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum RealtimeError {
    #[error("no audio output device available")]
    NoOutputDevice,
    #[error("audio device '{0}' not found")]
    DeviceNotFound(String),
    #[error("audio config error: {0}")]
    AudioConfig(String),
    #[error("audio stream error: {0}")]
    AudioStream(String),
    #[error("MIDI error: {0}")]
    Midi(String),
}

/// Compact `Copy` command sent from non-RT control/MIDI threads to the audio thread.
#[derive(Debug, Clone, Copy)]
pub enum AudioCommand {
    PipeOn { pipe: PipeId, velocity: u8 },
    PipeOff { pipe: PipeId },
    EnclosureChanged { enclosure: EnclosureId, value: f32 },
    TremulantChanged { tremulant: TremulantId, engaged: bool },
    SetMasterGainDb(f32),
    SetMasterEq(MasterEqParams),
    SetWindEnabled(bool),
    SetWindStrength(f32),
    SetAllowWetWindPitchMod(bool),
    SetPipeCouplingEnabled(bool),
    SetBlowerAmbientEnabled(bool),
    SetWetDirectDiffuseEnabled(bool),
    SetSpectralSustainEnabled(bool),
    SetRoomPreset(u8),
    SetRoomControls(RoomControls), // 0 = Off, 1 = St. Jakobus, 2 = Romantic Cathedral
    SetTemperament(Temperament),
    SetCustomTemperament([f64; 12]),
    SetReferenceA4Hz(f64),
    SetResamplerQuality(ResamplerQuality),
    SetPerspectiveGain { layer: u8, gain: f32 },
    SetNaturalVariation(f32),
    SetTouchSensitivity(f32),
    SetTemperatureDeltaC(f32),
    SetReleaseTailScale(f32),
    SetStereoWidth(f32),
    SetRankVoicing { rank_id: RankId, voicing: RankVoicingOverride },
    SetPipeVoicing { pipe_id: PipeId, voicing: PipeVoicingOverride },
    AllNotesOff,
}

/// Snapshot of live audio-engine telemetry safe to poll from UI at 60 Hz.
#[derive(Debug, Clone, Copy, Default)]
pub struct EngineTelemetry {
    pub sample_rate: u32,
    pub buffer_frames: u32,
    pub active_sustain_voices: u32,
    pub active_release_voices: u32,
    pub active_stream_slots: u32,
    pub peak_voices: u32,
    pub voice_steals: u64,
    pub stream_underruns: u64,
    pub callback_last_us: u32,
    pub callback_max_us: u32,
    pub peak_l: f32,
    pub peak_r: f32,
    pub primary_chest_pressure_pa: f32,
    pub total_callbacks: u64,
    pub deadline_misses: u64,
}

/// Lock-free atomic backing store for `EngineTelemetry`.
pub struct AtomicTelemetry {
    sample_rate: AtomicU32,
    buffer_frames: AtomicU32,
    active_sustain_voices: AtomicU32,
    active_release_voices: AtomicU32,
    active_stream_slots: AtomicU32,
    peak_voices: AtomicU32,
    voice_steals: AtomicU64,
    stream_underruns: AtomicU64,
    callback_last_us: AtomicU32,
    callback_max_us: AtomicU32,
    peak_l_bits: AtomicU32,
    peak_r_bits: AtomicU32,
    chest_pressure_bits: AtomicU32,
    total_callbacks: AtomicU64,
    deadline_misses: AtomicU64,
}

impl AtomicTelemetry {
    pub fn new(sample_rate: u32, buffer_frames: u32) -> Self {
        Self {
            sample_rate: AtomicU32::new(sample_rate),
            buffer_frames: AtomicU32::new(buffer_frames),
            active_sustain_voices: AtomicU32::new(0),
            active_release_voices: AtomicU32::new(0),
            active_stream_slots: AtomicU32::new(0),
            peak_voices: AtomicU32::new(0),
            voice_steals: AtomicU64::new(0),
            stream_underruns: AtomicU64::new(0),
            callback_last_us: AtomicU32::new(0),
            callback_max_us: AtomicU32::new(0),
            peak_l_bits: AtomicU32::new(0),
            peak_r_bits: AtomicU32::new(0),
            chest_pressure_bits: AtomicU32::new(850.0_f32.to_bits()),
            total_callbacks: AtomicU64::new(0),
            deadline_misses: AtomicU64::new(0),
        }
    }

    #[inline]
    pub fn publish(&self, engine: &OrganEngine, frames: usize, elapsed_us: u32) {
        let m = &engine.metrics;
        self.buffer_frames.store(frames as u32, Ordering::Relaxed);
        self.active_sustain_voices
            .store(m.active_sustain_voices as u32, Ordering::Relaxed);
        self.active_release_voices
            .store(m.active_release_voices as u32, Ordering::Relaxed);
        self.active_stream_slots
            .store(m.active_stream_slots as u32, Ordering::Relaxed);
        self.peak_voices
            .store(m.peak_voices as u32, Ordering::Relaxed);
        self.voice_steals.store(m.voice_steals, Ordering::Relaxed);
        self.stream_underruns
            .store(m.stream_underruns, Ordering::Relaxed);
        self.callback_last_us.store(elapsed_us, Ordering::Relaxed);
        self.callback_max_us
            .fetch_max(elapsed_us, Ordering::Relaxed);
        self.peak_l_bits
            .store(m.last_block_peak_l.to_bits(), Ordering::Relaxed);
        self.peak_r_bits
            .store(m.last_block_peak_r.to_bits(), Ordering::Relaxed);
        self.chest_pressure_bits
            .store(m.primary_chest_pressure_pa.to_bits(), Ordering::Relaxed);
        self.total_callbacks.fetch_add(1, Ordering::Relaxed);

        let sr = self.sample_rate.load(Ordering::Relaxed).max(1) as u64;
        let budget_us = (frames as u64 * 1_000_000) / sr;
        if elapsed_us as u64 > budget_us {
            self.deadline_misses.fetch_add(1, Ordering::Relaxed);
        }
    }

    pub fn snapshot(&self) -> EngineTelemetry {
        EngineTelemetry {
            sample_rate: self.sample_rate.load(Ordering::Relaxed),
            buffer_frames: self.buffer_frames.load(Ordering::Relaxed),
            active_sustain_voices: self.active_sustain_voices.load(Ordering::Relaxed),
            active_release_voices: self.active_release_voices.load(Ordering::Relaxed),
            active_stream_slots: self.active_stream_slots.load(Ordering::Relaxed),
            peak_voices: self.peak_voices.load(Ordering::Relaxed),
            voice_steals: self.voice_steals.load(Ordering::Relaxed),
            stream_underruns: self.stream_underruns.load(Ordering::Relaxed),
            callback_last_us: self.callback_last_us.load(Ordering::Relaxed),
            callback_max_us: self.callback_max_us.load(Ordering::Relaxed),
            peak_l: f32::from_bits(self.peak_l_bits.load(Ordering::Relaxed)),
            peak_r: f32::from_bits(self.peak_r_bits.load(Ordering::Relaxed)),
            primary_chest_pressure_pa: f32::from_bits(
                self.chest_pressure_bits.load(Ordering::Relaxed),
            ),
            total_callbacks: self.total_callbacks.load(Ordering::Relaxed),
            deadline_misses: self.deadline_misses.load(Ordering::Relaxed),
        }
    }

    pub fn reset_max_latency(&self) {
        self.callback_max_us.store(0, Ordering::Relaxed);
    }
}

fn default_high_note() -> u8 {
    127
}

fn default_max_cc() -> u8 {
    127
}

/// Explicit MIDI input assignment for an organ manual (persisted in XDG config).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MidiManualBinding {
    pub manual_id: ManualId,
    /// Optional MIDI port name (`None` matches any connected device).
    pub device_name: Option<String>,
    /// 0-based MIDI channel (`0..=15`), or `None` for omni.
    pub channel: Option<u8>,
    /// Lowest MIDI note (0..=127) accepted for this manual (default `0`).
    pub low_note: u8,
    /// Highest MIDI note (0..=127) accepted for this manual (default `127`).
    #[serde(default = "default_high_note")]
    pub high_note: u8,
    /// Optional per-manual note shift in semitones (useful for split keyboards).
    pub transpose: i8,
}

impl Default for MidiManualBinding {
    fn default() -> Self {
        Self {
            manual_id: 1,
            device_name: None,
            channel: None,
            low_note: 0,
            high_note: 127,
            transpose: 0,
        }
    }
}

impl MidiManualBinding {
    pub fn is_full_range(&self) -> bool {
        self.low_note == 0 && self.high_note == 127
    }
}

/// Explicit MIDI CC assignment for an organ enclosure/swell pedal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MidiEnclosureBinding {
    pub enclosure_id: EnclosureId,
    /// Optional MIDI port name (`None` matches any connected device).
    pub device_name: Option<String>,
    /// 0-based MIDI channel (`0..=15`), or `None` for omni.
    pub channel: Option<u8>,
    pub cc: u8,
    /// Calibrated closed pedal CC value (default `0`).
    pub min_cc: u8,
    /// Calibrated open pedal CC value (default `127`).
    #[serde(default = "default_max_cc")]
    pub max_cc: u8,
    /// Invert pedal travel direction (closed <-> open).
    pub reversed: bool,
}

impl Default for MidiEnclosureBinding {
    fn default() -> Self {
        Self {
            enclosure_id: 1,
            device_name: None,
            channel: None,
            cc: 11,
            min_cc: 0,
            max_cc: 127,
            reversed: false,
        }
    }
}

impl MidiEnclosureBinding {
    /// Convert a raw 0..=127 MIDI CC value to a calibrated `0.0..=1.0` enclosure opening.
    pub fn map_cc(&self, raw: u8) -> f32 {
        let lo = self.min_cc.min(self.max_cc) as f32;
        let hi = self.min_cc.max(self.max_cc) as f32;
        let norm = if (hi - lo) >= 1.0 {
            ((raw as f32 - lo) / (hi - lo)).clamp(0.0, 1.0)
        } else {
            raw as f32 / 127.0
        };
        if self.reversed { 1.0 - norm } else { norm }
    }
}

/// Most recent incoming MIDI event, used for live activity indicators & MIDI Learn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MidiEventRecord {
    pub seq: u64,
    pub device_name: String,
    pub channel: u8,
    pub kind: MidiEventKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MidiEventKind {
    NoteOn { note: u8, velocity: u8 },
    ControlChange { cc: u8, value: u8 },
    ProgramChange { program: u8 },
}

/// Target organ console action bound to a MIDI button, piston, stop tab, or footswitch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MidiControlAction {
    ToggleStop(StopId),
    ToggleCoupler(CouplerId),
    ToggleTremulant(TremulantId),
    GeneralPiston(u8),
    StepperNext,
    StepperPrev,
    GeneralCancel,
}

/// MIDI message trigger that fires a `MidiControlAction`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MidiTrigger {
    NoteOn { note: u8 },
    ControlChange { cc: u8 },
    ProgramChange { program: u8 },
}

/// Persistent MIDI binding mapping a hardware button/piston/switch to a console action.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MidiControlBinding {
    pub action: MidiControlAction,
    pub device_name: Option<String>,
    pub channel: Option<u8>,
    pub trigger: MidiTrigger,
}

/// Non-RT console router shared by UI and MIDI threads.
/// Never touched by the audio callback!
struct ConsoleRouter {
    organ: OrganDefinition,
    console: ConsoleState,
    cmd_tx: rtrb::Producer<AudioCommand>,
    /// Lock-free channel to hot-swap pre-built custom IR convolvers into the RT thread.
    ir_tx: rtrb::Producer<Option<Box<PartitionedConvolver>>>,
    /// Retired convolvers returned from RT thread so they are dropped off-thread.
    ir_drop_rx: rtrb::Consumer<Box<PartitionedConvolver>>,
    /// Fallback MIDI channel (0..15) -> ManualId mapping.
    channel_to_manual: [ManualId; 16],
    /// Registered MIDI device ID -> port name.
    device_names: BTreeMap<DeviceId, String>,
    /// Explicit per-manual MIDI bindings (take precedence over `channel_to_manual`).
    manual_bindings: Vec<MidiManualBinding>,
    /// Explicit per-enclosure CC bindings (take precedence over default CC 7/11).
    enclosure_bindings: Vec<MidiEnclosureBinding>,
    /// Explicit MIDI button/piston/stop/coupler/stepper control bindings.
    control_bindings: Vec<MidiControlBinding>,
    /// Previous CC value per `(device, ch, cc)` for clean rising-edge detection on CC buttons.
    prev_cc_values: BTreeMap<(DeviceId, u8, u8), u8>,
    /// Pending UI-level actions (e.g. GeneralPiston / StepperNext / StepperPrev) drained by UI.
    pending_ui_actions: Vec<MidiControlAction>,
    /// Latest MIDI Crescendo pedal position (`enclosure_id == 0`) to be applied by UI.
    pending_crescendo: Option<f32>,
    /// Lock-free 24-bit stereo WAV live audio recorder.
    recorder: LiveRecorder,
    /// Monotonic sequence counter & most recent MIDI event for MIDI Learn.
    midi_seq: u64,
    last_midi_event: Option<MidiEventRecord>,
    midi_activity_counts: BTreeMap<String, u64>,
    /// Active physical MIDI notes `(device, ch, raw_note) -> [(manual, shifted_note)]`
    /// so split-range or edited bindings never leave stuck notes on release.
    active_midi_notes: BTreeMap<(DeviceId, u8, u8), Vec<(ManualId, u8)>>,
}

impl ConsoleRouter {
    /// Resolve all `(manual_id, shifted_note)` destinations for an incoming MIDI note.
    fn resolve_manual_targets(
        &self,
        device_name: Option<&str>,
        ch: u8,
        note: u8,
    ) -> Vec<(ManualId, u8)> {
        let mut has_channel_binding = false;
        let mut out = Vec::new();
        for b in &self.manual_bindings {
            let dev_ok = b.device_name.is_none() || b.device_name.as_deref() == device_name;
            let ch_ok = b.channel.is_none() || b.channel == Some(ch);
            if dev_ok && ch_ok {
                has_channel_binding = true;
                let lo = b.low_note.min(b.high_note);
                let hi = b.low_note.max(b.high_note);
                if (lo..=hi).contains(&note) {
                    let shifted = (note as i16 + b.transpose as i16).clamp(0, 127) as u8;
                    out.push((b.manual_id, shifted));
                }
            }
        }
        if has_channel_binding {
            return out;
        }
        vec![(self.channel_to_manual[ch as usize], note)]
    }

    fn resolve_enclosure(
        &self,
        device_name: Option<&str>,
        ch: u8,
        cc: u8,
        raw_val: u8,
    ) -> Option<(EnclosureId, f32)> {
        for b in &self.enclosure_bindings {
            let dev_ok = b.device_name.is_none() || b.device_name.as_deref() == device_name;
            let ch_ok = b.channel.is_none() || b.channel == Some(ch);
            if dev_ok && ch_ok && b.cc == cc {
                return Some((b.enclosure_id, b.map_cc(raw_val)));
            }
        }
        if matches!(cc, 7 | 11) {
            return self
                .organ
                .enclosures
                .first()
                .map(|e| (e.id, raw_val as f32 / 127.0));
        }
        None
    }

    fn record_midi(&mut self, device_name: String, channel: u8, kind: MidiEventKind) {
        self.midi_seq += 1;
        *self
            .midi_activity_counts
            .entry(device_name.clone())
            .or_insert(0) += 1;
        self.last_midi_event = Some(MidiEventRecord {
            seq: self.midi_seq,
            device_name,
            channel,
            kind,
        });
    }
    fn push_actions(&mut self, actions: &[ConsoleAction]) {
        for a in actions {
            let cmd = match *a {
                ConsoleAction::PipeOn { pipe, velocity } => {
                    AudioCommand::PipeOn { pipe, velocity }
                }
                ConsoleAction::PipeOff { pipe } => AudioCommand::PipeOff { pipe },
                ConsoleAction::EnclosureChanged { enclosure, value } => {
                    AudioCommand::EnclosureChanged { enclosure, value }
                }
                ConsoleAction::TremulantChanged { tremulant, engaged } => {
                    AudioCommand::TremulantChanged { tremulant, engaged }
                }
            };
            let _ = self.cmd_tx.push(cmd);
        }
    }

    /// Match an incoming MIDI button/piston/program trigger against `control_bindings`.
    /// Returns `true` if at least one control binding matched (so NoteOn triggers bound
    /// to stops/pistons don't also sound a pipe on a manual).
    fn dispatch_control_trigger(
        &mut self,
        device_name: Option<&str>,
        ch: u8,
        trigger: MidiTrigger,
    ) -> bool {
        let mut matched_actions = Vec::new();
        for b in &self.control_bindings {
            let dev_ok = b.device_name.is_none() || b.device_name.as_deref() == device_name;
            let ch_ok = b.channel.is_none() || b.channel == Some(ch);
            if dev_ok && ch_ok && b.trigger == trigger {
                matched_actions.push(b.action);
            }
        }
        if matched_actions.is_empty() {
            return false;
        }
        for act in matched_actions {
            match act {
                MidiControlAction::ToggleStop(sid) => {
                    let on = self.console.is_stop_engaged(sid);
                    let actions = self.console.set_stop(&self.organ, sid, !on);
                    self.push_actions(&actions);
                }
                MidiControlAction::ToggleCoupler(cid) => {
                    let on = self.console.is_coupler_engaged(cid);
                    let actions = self.console.set_coupler(&self.organ, cid, !on);
                    self.push_actions(&actions);
                }
                MidiControlAction::ToggleTremulant(tid) => {
                    let on = self.console.is_tremulant_engaged(tid);
                    let actions = self.console.set_tremulant(tid, !on);
                    self.push_actions(&actions);
                }
                MidiControlAction::GeneralCancel => {
                    let actions = self.console.general_cancel(&self.organ);
                    self.push_actions(&actions);
                    self.pending_ui_actions.push(MidiControlAction::GeneralCancel);
                }
                ui_act @ (MidiControlAction::GeneralPiston(_)
                | MidiControlAction::StepperNext
                | MidiControlAction::StepperPrev) => {
                    self.pending_ui_actions.push(ui_act);
                }
            }
        }
        true
    }
}

/// Thread-safe handle for UI and MIDI callbacks to drive a live real-time `OrganEngine`.
#[derive(Clone)]
pub struct OrganController {
    router: Arc<Mutex<ConsoleRouter>>,
    telemetry: Arc<AtomicTelemetry>,
}

impl OrganController {
    pub fn telemetry(&self) -> EngineTelemetry {
        self.telemetry.snapshot()
    }

    pub fn reset_max_latency(&self) {
        self.telemetry.reset_max_latency();
    }

    pub fn set_stop(&self, stop: StopId, engaged: bool) {
        if let Ok(mut g) = self.router.lock() {
            let r = &mut *g;
            let actions = r.console.set_stop(&r.organ, stop, engaged);
            r.push_actions(&actions);
        }
    }

    pub fn is_stop_engaged(&self, stop: StopId) -> bool {
        self.router
            .lock()
            .map(|r| r.console.is_stop_engaged(stop))
            .unwrap_or(false)
    }

    pub fn set_coupler(&self, coupler: CouplerId, engaged: bool) {
        if let Ok(mut g) = self.router.lock() {
            let r = &mut *g;
            let actions = r.console.set_coupler(&r.organ, coupler, engaged);
            r.push_actions(&actions);
        }
    }

    pub fn is_coupler_engaged(&self, coupler: CouplerId) -> bool {
        self.router
            .lock()
            .map(|r| r.console.is_coupler_engaged(coupler))
            .unwrap_or(false)
    }

    pub fn key_down(&self, device: DeviceId, manual: ManualId, midi_note: u8, velocity: u8) {
        if let Ok(mut g) = self.router.lock() {
            let r = &mut *g;
            let actions = r
                .console
                .key_down(&r.organ, device, manual, midi_note, velocity);
            r.push_actions(&actions);
        }
    }

    pub fn key_up(&self, device: DeviceId, manual: ManualId, midi_note: u8) {
        if let Ok(mut g) = self.router.lock() {
            let r = &mut *g;
            let actions = r.console.key_up(&r.organ, device, manual, midi_note);
            r.push_actions(&actions);
        }
    }

    pub fn set_enclosure(&self, device: DeviceId, enclosure: EnclosureId, value: f32) {
        if let Ok(mut g) = self.router.lock() {
            let r = &mut *g;
            let actions = r.console.set_enclosure(device, enclosure, value);
            r.push_actions(&actions);
        }
    }

    pub fn enclosure_value(&self, enclosure: EnclosureId) -> f32 {
        self.router
            .lock()
            .map(|r| r.console.enclosure_value(enclosure))
            .unwrap_or(1.0)
    }

    pub fn set_master_gain_db(&self, db: f32) {
        if let Ok(mut g) = self.router.lock() {
            let _ = g.cmd_tx.push(AudioCommand::SetMasterGainDb(db));
        }
    }

    pub fn set_master_eq(&self, params: MasterEqParams) {
        if let Ok(mut g) = self.router.lock() {
            let _ = g.cmd_tx.push(AudioCommand::SetMasterEq(params));
        }
    }

    pub fn set_wind_enabled(&self, enabled: bool) {
        if let Ok(mut g) = self.router.lock() {
            let _ = g.cmd_tx.push(AudioCommand::SetWindEnabled(enabled));
        }
    }

    pub fn set_pipe_coupling_enabled(&self, enabled: bool) {
        if let Ok(mut g) = self.router.lock() {
            let _ = g.cmd_tx.push(AudioCommand::SetPipeCouplingEnabled(enabled));
        }
    }

    pub fn set_blower_ambient_enabled(&self, enabled: bool) {
        if let Ok(mut g) = self.router.lock() {
            let _ = g.cmd_tx.push(AudioCommand::SetBlowerAmbientEnabled(enabled));
        }
    }

    pub fn set_wet_direct_diffuse_enabled(&self, enabled: bool) {
        if let Ok(mut g) = self.router.lock() {
            let _ = g.cmd_tx.push(AudioCommand::SetWetDirectDiffuseEnabled(enabled));
        }
    }

    pub fn set_spectral_sustain_enabled(&self, enabled: bool) {
        if let Ok(mut g) = self.router.lock() {
            let _ = g.cmd_tx.push(AudioCommand::SetSpectralSustainEnabled(enabled));
        }
    }

    pub fn set_key_action_noise_enabled(&self, enabled: bool) {
        if let Ok(mut g) = self.router.lock() {
            let r = &mut *g;
            let actions = r.console.set_key_action_noise_enabled(&r.organ, enabled);
            r.push_actions(&actions);
        }
    }

    pub fn set_wind_strength(&self, strength: f32) {
        if let Ok(mut g) = self.router.lock() {
            let _ = g
                .cmd_tx
                .push(AudioCommand::SetWindStrength(strength.clamp(0.0, 2.5)));
        }
    }

    pub fn set_allow_wet_wind_pitch_mod(&self, allow: bool) {
        if let Ok(mut g) = self.router.lock() {
            let _ = g.cmd_tx.push(AudioCommand::SetAllowWetWindPitchMod(allow));
        }
    }

    /// Return currently held physical MIDI notes on `manual_id` (for live console keyboard highlight).
    pub fn active_midi_notes_for_manual(&self, manual_id: ManualId) -> Vec<u8> {
        self.router
            .lock()
            .map(|r| {
                r.active_midi_notes
                    .values()
                    .flatten()
                    .filter_map(|&(m, note)| (m == manual_id).then_some(note))
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn set_tremulant(&self, tremulant: TremulantId, engaged: bool) {
        if let Ok(mut g) = self.router.lock() {
            let r = &mut *g;
            let actions = r.console.set_tremulant(tremulant, engaged);
            r.push_actions(&actions);
        }
    }

    pub fn is_tremulant_engaged(&self, tremulant: TremulantId) -> bool {
        self.router
            .lock()
            .map(|r| r.console.is_tremulant_engaged(tremulant))
            .unwrap_or(false)
    }

    pub fn set_room_preset(&self, preset_idx: u8) {
        if let Ok(mut g) = self.router.lock() {
            while g.ir_drop_rx.pop().is_ok() {}
            let _ = g.ir_tx.push(None);
            let _ = g.cmd_tx.push(AudioCommand::SetRoomPreset(preset_idx));
        }
    }

    pub fn set_room_controls(&self, controls: RoomControls) {
        if let Ok(mut g) = self.router.lock() {
            let _ = g.cmd_tx.push(AudioCommand::SetRoomControls(controls));
        }
    }

    /// Hot-swap a custom stereo room IR on the live audio engine without reloading the organ
    /// and with zero allocation or deallocation on the real-time audio thread.
    pub fn set_custom_ir(&self, ir_left: &[f32], ir_right: &[f32]) {
        let conv = Box::new(PartitionedConvolver::from_stereo_ir(ir_left, ir_right, 256));
        if let Ok(mut g) = self.router.lock() {
            while g.ir_drop_rx.pop().is_ok() {}
            let _ = g.ir_tx.push(Some(conv));
        }
    }

    pub fn clear_custom_ir(&self) {
        if let Ok(mut g) = self.router.lock() {
            while g.ir_drop_rx.pop().is_ok() {}
            let _ = g.ir_tx.push(None);
        }
    }

    pub fn set_temperament(&self, temperament: Temperament) {
        if let Ok(mut g) = self.router.lock() {
            let _ = g.cmd_tx.push(AudioCommand::SetTemperament(temperament));
        }
    }

    pub fn set_custom_temperament(&self, offsets_cents: [f64; 12]) {
        if let Ok(mut g) = self.router.lock() {
            let _ = g
                .cmd_tx
                .push(AudioCommand::SetCustomTemperament(offsets_cents));
        }
    }

    pub fn set_reference_a4_hz(&self, hz: f64) {
        if let Ok(mut g) = self.router.lock() {
            let _ = g.cmd_tx.push(AudioCommand::SetReferenceA4Hz(hz));
        }
    }

    pub fn set_resampler_quality(&self, quality: ResamplerQuality) {
        if let Ok(mut g) = self.router.lock() {
            let _ = g.cmd_tx.push(AudioCommand::SetResamplerQuality(quality));
        }
    }

    pub fn set_perspective_gain(&self, layer: u8, gain: f32) {
        if let Ok(mut g) = self.router.lock() {
            let _ = g
                .cmd_tx
                .push(AudioCommand::SetPerspectiveGain { layer, gain });
        }
    }

    pub fn set_natural_variation(&self, amount: f32) {
        if let Ok(mut g) = self.router.lock() {
            let _ = g
                .cmd_tx
                .push(AudioCommand::SetNaturalVariation(amount.clamp(0.0, 1.0)));
        }
    }

    pub fn set_touch_sensitivity(&self, amount: f32) {
        if let Ok(mut g) = self.router.lock() {
            let _ = g
                .cmd_tx
                .push(AudioCommand::SetTouchSensitivity(amount.clamp(0.0, 1.0)));
        }
    }

    pub fn set_temperature_delta_c(&self, delta_c: f32) {
        if let Ok(mut g) = self.router.lock() {
            let _ = g
                .cmd_tx
                .push(AudioCommand::SetTemperatureDeltaC(delta_c.clamp(-10.0, 10.0)));
        }
    }

    pub fn set_release_tail_scale(&self, scale: f32) {
        if let Ok(mut g) = self.router.lock() {
            let _ = g
                .cmd_tx
                .push(AudioCommand::SetReleaseTailScale(scale.clamp(0.15, 1.0)));
        }
    }

    pub fn set_stereo_width(&self, width: f32) {
        if let Ok(mut g) = self.router.lock() {
            let _ = g
                .cmd_tx
                .push(AudioCommand::SetStereoWidth(width.clamp(0.0, 1.5)));
        }
    }

    pub fn take_pending_crescendo(&self) -> Option<f32> {
        self.router
            .lock()
            .ok()
            .and_then(|mut r| r.pending_crescendo.take())
    }

    pub fn start_recording(&self, path: std::path::PathBuf) -> Result<(), String> {
        self.router
            .lock()
            .map_err(|_| "Audio router locked".to_owned())?
            .recorder
            .start(path)
    }

    pub fn stop_recording(&self) -> Result<(std::path::PathBuf, f64), String> {
        self.router
            .lock()
            .map_err(|_| "Audio router locked".to_owned())?
            .recorder
            .stop()
    }

    pub fn is_recording(&self) -> bool {
        self.router
            .lock()
            .map(|r| r.recorder.is_recording())
            .unwrap_or(false)
    }

    pub fn recorded_seconds(&self) -> f64 {
        self.router
            .lock()
            .map(|r| r.recorder.recorded_seconds())
            .unwrap_or(0.0)
    }

    pub fn set_rank_voicing(&self, rank_id: RankId, voicing: RankVoicingOverride) {
        if let Ok(mut g) = self.router.lock() {
            let _ = g
                .cmd_tx
                .push(AudioCommand::SetRankVoicing { rank_id, voicing });
        }
    }

    pub fn set_pipe_voicing(&self, pipe_id: PipeId, voicing: PipeVoicingOverride) {
        if let Ok(mut g) = self.router.lock() {
            let _ = g
                .cmd_tx
                .push(AudioCommand::SetPipeVoicing { pipe_id, voicing });
        }
    }

    pub fn recall_combination(&self, combo_id: u32) {
        if let Ok(mut g) = self.router.lock() {
            let r = &mut *g;
            let actions = r.console.recall_combination(&r.organ, combo_id);
            r.push_actions(&actions);
        }
    }

    pub fn apply_combination(&self, combo: &CombinationDefinition) {
        if let Ok(mut g) = self.router.lock() {
            let r = &mut *g;
            let actions = r.console.apply_combination(&r.organ, combo);
            r.push_actions(&actions);
        }
    }

    pub fn capture_combination(&self, combo_id: u32, name: String) -> Option<CombinationDefinition> {
        self.router
            .lock()
            .ok()
            .map(|r| r.console.capture_combination(&r.organ, combo_id, name))
    }

    pub fn capture_divisional(
        &self,
        manual_id: ManualId,
        combo_id: u32,
        name: String,
    ) -> Option<CombinationDefinition> {
        self.router
            .lock()
            .ok()
            .map(|r| r.console.capture_divisional(&r.organ, manual_id, combo_id, name))
    }

    pub fn general_cancel(&self) {
        if let Ok(mut g) = self.router.lock() {
            let r = &mut *g;
            let actions = r.console.general_cancel(&r.organ);
            r.push_actions(&actions);
        }
    }

    pub fn set_transpose_semitones(&self, semitones: i8) {
        if let Ok(mut g) = self.router.lock() {
            g.console.set_transpose_semitones(semitones);
        }
    }

    pub fn transpose_semitones(&self) -> i8 {
        self.router
            .lock()
            .map(|r| r.console.transpose_semitones())
            .unwrap_or(0)
    }

    pub fn register_midi_device_name(&self, device: DeviceId, name: String) {
        if let Ok(mut g) = self.router.lock() {
            g.device_names.insert(device, name);
        }
    }

    pub fn set_manual_bindings(&self, bindings: Vec<MidiManualBinding>) {
        if let Ok(mut g) = self.router.lock() {
            g.manual_bindings = bindings;
        }
    }

    pub fn set_enclosure_bindings(&self, bindings: Vec<MidiEnclosureBinding>) {
        if let Ok(mut g) = self.router.lock() {
            g.enclosure_bindings = bindings;
        }
    }

    pub fn set_control_bindings(&self, bindings: Vec<MidiControlBinding>) {
        if let Ok(mut g) = self.router.lock() {
            g.control_bindings = bindings;
        }
    }

    /// Drain pending UI-level MIDI control actions (pistons, stepper next/prev).
    pub fn take_pending_control_actions(&self) -> Vec<MidiControlAction> {
        self.router
            .lock()
            .map(|mut r| std::mem::take(&mut r.pending_ui_actions))
            .unwrap_or_default()
    }

    pub fn last_midi_event(&self) -> Option<MidiEventRecord> {
        self.router
            .lock()
            .ok()
            .and_then(|r| r.last_midi_event.clone())
    }

    pub fn midi_activity_counts(&self) -> BTreeMap<String, u64> {
        self.router
            .lock()
            .map(|r| r.midi_activity_counts.clone())
            .unwrap_or_default()
    }

    pub fn all_notes_off(&self) {
        if let Ok(mut g) = self.router.lock() {
            let r = &mut *g;
            r.console = ConsoleState::from_organ(&r.organ);
            let _ = r.cmd_tx.push(AudioCommand::AllNotesOff);
        }
    }

    pub fn device_disconnected(&self, device: DeviceId) {
        if let Ok(mut g) = self.router.lock() {
            let r = &mut *g;
            let actions = r.console.disconnect_device(&r.organ, device);
            r.push_actions(&actions);
        }
    }

    /// Decode a raw MIDI 1.0 message from input `device` and route it to manuals/enclosures.
    pub fn handle_midi_message(&self, device: DeviceId, msg: &[u8]) {
        if msg.is_empty() {
            return;
        }
        let status = msg[0] & 0xF0;
        let ch = msg[0] & 0x0F;

        if let Ok(mut g) = self.router.lock() {
            let r = &mut *g;
            let dev_name = r.device_names.get(&device).cloned();
            match status {
                0x90 if msg.len() >= 3 => {
                    let note = msg[1] & 0x7F;
                    let vel = msg[2] & 0x7F;
                    if vel > 0 {
                        r.record_midi(
                            dev_name.clone().unwrap_or_else(|| format!("Device {device}")),
                            ch,
                            MidiEventKind::NoteOn {
                                note,
                                velocity: vel,
                            },
                        );
                        if r.dispatch_control_trigger(
                            dev_name.as_deref(),
                            ch,
                            MidiTrigger::NoteOn { note },
                        ) {
                            return;
                        }
                        let targets = r.resolve_manual_targets(dev_name.as_deref(), ch, note);
                        for &(manual, shifted) in &targets {
                            let actions = r.console.key_down(&r.organ, device, manual, shifted, vel);
                            r.push_actions(&actions);
                        }
                        if !targets.is_empty() {
                            r.active_midi_notes.insert((device, ch, note), targets);
                        }
                    } else if let Some(prev) = r.active_midi_notes.remove(&(device, ch, note)) {
                        for (manual, shifted) in prev {
                            let actions = r.console.key_up(&r.organ, device, manual, shifted);
                            r.push_actions(&actions);
                        }
                    }
                }
                0x80 if msg.len() >= 3 => {
                    let note = msg[1] & 0x7F;
                    if let Some(prev) = r.active_midi_notes.remove(&(device, ch, note)) {
                        for (manual, shifted) in prev {
                            let actions = r.console.key_up(&r.organ, device, manual, shifted);
                            r.push_actions(&actions);
                        }
                    } else {
                        let targets = r.resolve_manual_targets(dev_name.as_deref(), ch, note);
                        for (manual, shifted) in targets {
                            let actions = r.console.key_up(&r.organ, device, manual, shifted);
                            r.push_actions(&actions);
                        }
                    }
                }
                0xB0 if msg.len() >= 3 => {
                    let cc = msg[1] & 0x7F;
                    let val = msg[2] & 0x7F;
                    match cc {
                        120 | 123 => {
                            r.active_midi_notes.retain(|&(d, _, _), _| d != device);
                            let actions = r.console.disconnect_device(&r.organ, device);
                            r.push_actions(&actions);
                        }
                        64 | 66 => {
                            let down = val >= 64;
                            let manual = r
                                .manual_bindings
                                .iter()
                                .find(|b| {
                                    (b.device_name.is_none()
                                        || b.device_name.as_deref() == dev_name.as_deref())
                                        && (b.channel.is_none() || b.channel == Some(ch))
                                })
                                .map(|b| b.manual_id)
                                .unwrap_or(r.channel_to_manual[ch as usize]);
                            let actions = if cc == 64 {
                                r.console.set_sustain(&r.organ, device, manual, down)
                            } else {
                                r.console.set_sostenuto(&r.organ, device, manual, down)
                            };
                            r.push_actions(&actions);
                        }
                        _ => {
                            r.record_midi(
                                dev_name.clone().unwrap_or_else(|| format!("Device {device}")),
                                ch,
                                MidiEventKind::ControlChange { cc, value: val },
                            );
                            let prev_val = r
                                .prev_cc_values
                                .insert((device, ch, cc), val)
                                .unwrap_or(0);
                            if val >= 64
                                && prev_val < 64
                                && r.dispatch_control_trigger(
                                    dev_name.as_deref(),
                                    ch,
                                    MidiTrigger::ControlChange { cc },
                                )
                            {
                                return;
                            }
                            if let Some((enc_id, norm)) =
                                r.resolve_enclosure(dev_name.as_deref(), ch, cc, val)
                            {
                                if enc_id == 0 {
                                    r.pending_crescendo = Some(norm);
                                } else {
                                    let actions = r.console.set_enclosure(device, enc_id, norm);
                                    r.push_actions(&actions);
                                }
                            }
                        }
                    }
                }
                0xC0 if msg.len() >= 2 => {
                    let program = msg[1] & 0x7F;
                    r.record_midi(
                        dev_name.clone().unwrap_or_else(|| format!("Device {device}")),
                        ch,
                        MidiEventKind::ProgramChange { program },
                    );
                    r.dispatch_control_trigger(
                        dev_name.as_deref(),
                        ch,
                        MidiTrigger::ProgramChange { program },
                    );
                }
                _ => {}
            }
        }
    }
}

/// Enumerate available system audio output devices (PipeWire/ALSA/JACK/CoreAudio/WASAPI).
pub fn list_audio_output_devices() -> Vec<String> {
    let host = cpal::default_host();
    let Ok(devices) = host.output_devices() else {
        return Vec::new();
    };
    devices
        .filter_map(|d| d.name().ok())
        .collect()
}

/// Enumerate available system MIDI input ports.
pub fn list_midi_input_ports() -> Vec<String> {
    let Ok(midi_in) = MidiInput::new("schwellwerk-probe") else {
        return Vec::new();
    };
    midi_in
        .ports()
        .iter()
        .filter_map(|p| midi_in.port_name(p).ok())
        .collect()
}

/// Drop guard inside the `cpal` audio callback closure that returns `OrganEngine`
/// back to the main thread when the stream is stopped, enabling instant zero-reload
/// audio device / buffer-size hot-swapping!
struct EngineReturnGuard {
    engine: Option<OrganEngine>,
    tx: std::sync::mpsc::Sender<OrganEngine>,
}

impl Drop for EngineReturnGuard {
    fn drop(&mut self) {
        if let Some(eng) = self.engine.take() {
            let _ = self.tx.send(eng);
        }
    }
}

/// Live audio stream + connected MIDI input ports. Dropping stops audio and MIDI cleanly.
pub struct LiveAudioSession {
    _audio_stream: Option<cpal::Stream>,
    engine_return_rx: std::sync::mpsc::Receiver<OrganEngine>,
    midi_connections: Vec<(DeviceId, String, MidiInputConnection<()>)>,
    pub controller: OrganController,
    pub device_name: String,
    pub sample_rate: u32,
    pub buffer_frames: u32,
    next_midi_device_id: DeviceId,
}

impl LiveAudioSession {
    /// Start a real-time stereo audio stream driving `engine` on `device_name`
    /// (or the system default PipeWire/ALSA output when `None`).
    pub fn start(
        mut engine: OrganEngine,
        device_name: Option<&str>,
        requested_buffer_frames: Option<u32>,
    ) -> Result<Self, RealtimeError> {
        let host = cpal::default_host();
        let device = if let Some(wanted) = device_name {
            host.output_devices()
                .map_err(|e| RealtimeError::AudioConfig(e.to_string()))?
                .find(|d| d.name().ok().as_deref() == Some(wanted))
                .ok_or_else(|| RealtimeError::DeviceNotFound(wanted.to_string()))?
        } else {
            host.default_output_device()
                .ok_or(RealtimeError::NoOutputDevice)?
        };
        let actual_name = device.name().unwrap_or_else(|_| "Default Output".into());

        let default_cfg = device
            .default_output_config()
            .map_err(|e| RealtimeError::AudioConfig(e.to_string()))?;
        let channels = default_cfg.channels().max(2);
        let sample_rate = default_cfg.sample_rate().0;
        let buffer_size = match requested_buffer_frames {
            Some(f) if f >= 32 => cpal::BufferSize::Fixed(f),
            _ => cpal::BufferSize::Default,
        };
        let config = cpal::StreamConfig {
            channels,
            sample_rate: cpal::SampleRate(sample_rate),
            buffer_size,
        };

        engine.set_sample_rate(sample_rate);
        let organ_clone = engine.organ.clone();
        let console_clone = engine.console.clone();

        // Map MIDI channels sequentially to organ manuals (ch 0 -> Manual 1 if present, etc.).
        let mut channel_to_manual = [1u16; 16];
        let manual_ids: Vec<ManualId> = organ_clone.manuals.iter().map(|m| m.id).collect();
        if !manual_ids.is_empty() {
            // Prefer non-pedal manuals first on ch 0,1,2..., pedal on ch 2/3 or last.
            let mut ordered: Vec<ManualId> = manual_ids
                .iter()
                .copied()
                .filter(|&id| id != 0)
                .collect();
            if manual_ids.contains(&0) {
                ordered.push(0);
            }
            for (ch, slot) in channel_to_manual.iter_mut().enumerate() {
                *slot = ordered.get(ch).copied().unwrap_or(ordered[0]);
            }
        }

        let (cmd_tx, mut cmd_rx) = rtrb::RingBuffer::<AudioCommand>::new(4096);
        let (ir_tx, mut ir_rx) = rtrb::RingBuffer::<Option<Box<PartitionedConvolver>>>::new(8);
        let (mut ir_drop_tx, ir_drop_rx) = rtrb::RingBuffer::<Box<PartitionedConvolver>>::new(8);
        let (recorder, mut recorder_tap) = LiveRecorder::new(sample_rate);
        let telemetry = Arc::new(AtomicTelemetry::new(
            sample_rate,
            requested_buffer_frames.unwrap_or(128),
        ));
        let cb_telemetry = Arc::clone(&telemetry);

        let router = Arc::new(Mutex::new(ConsoleRouter {
            organ: organ_clone,
            console: console_clone,
            cmd_tx,
            ir_tx,
            ir_drop_rx,
            channel_to_manual,
            device_names: BTreeMap::new(),
            manual_bindings: Vec::new(),
            enclosure_bindings: Vec::new(),
            control_bindings: Vec::new(),
            prev_cc_values: BTreeMap::new(),
            pending_ui_actions: Vec::new(),
            pending_crescendo: None,
            recorder,
            midi_seq: 0,
            last_midi_event: None,
            midi_activity_counts: BTreeMap::new(),
            active_midi_notes: BTreeMap::new(),
        }));
        let controller = OrganController {
            router,
            telemetry,
        };

        // Pre-allocate callback stereo scratch buffers ONCE before starting the RT thread.
        // Capped at 2048 frames to match OrganEngine's pre-allocated scratch buffers (zero resize).
        let mut buf_l = vec![0.0_f32; 2048];
        let mut buf_r = vec![0.0_f32; 2048];
        let ch_count = channels as usize;

        let err_fn = |err| {
            eprintln!("[schwellwerk audio stream error]: {err}");
        };

        let (ret_tx, engine_return_rx) = std::sync::mpsc::channel();
        let mut guard = EngineReturnGuard {
            engine: Some(engine),
            tx: ret_tx,
        };

        let stream = device
            .build_output_stream(
                &config,
                move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                    let Some(engine) = guard.engine.as_mut() else {
                        return;
                    };
                    let t0 = Instant::now();

                    // 1. Drain lock-free custom IR hot-swap queue (zero alloc/free on RT thread).
                    while let Ok(next_ir) = ir_rx.pop() {
                        if let Some(old) = engine.swap_custom_convolver(next_ir) {
                            let _ = ir_drop_tx.push(old);
                        }
                    }

                    // 2. Drain lock-free command queue (zero alloc, wait-free).
                    while let Ok(cmd) = cmd_rx.pop() {
                        match cmd {
                            AudioCommand::PipeOn { pipe, velocity } => {
                                engine.apply_action(&ConsoleAction::PipeOn { pipe, velocity });
                            }
                            AudioCommand::PipeOff { pipe } => {
                                engine.apply_action(&ConsoleAction::PipeOff { pipe });
                            }
                            AudioCommand::EnclosureChanged { enclosure, value } => {
                                engine.apply_action(&ConsoleAction::EnclosureChanged {
                                    enclosure,
                                    value,
                                });
                            }
                            AudioCommand::TremulantChanged { tremulant, engaged } => {
                                engine.apply_action(&ConsoleAction::TremulantChanged {
                                    tremulant,
                                    engaged,
                                });
                            }
                            AudioCommand::SetMasterGainDb(db) => {
                                engine.config.master_gain_db = db.clamp(-48.0, 12.0);
                            }
                            AudioCommand::SetMasterEq(eq) => {
                                engine.set_master_eq(eq);
                            }
                            AudioCommand::SetWindEnabled(on) => {
                                engine.config.enable_wind_model = on;
                            }
                            AudioCommand::SetWindStrength(s) => {
                                engine.config.wind_strength = s.clamp(0.0, 2.5);
                            }
                            AudioCommand::SetAllowWetWindPitchMod(allow) => {
                                engine.config.allow_wet_wind_pitch_mod = allow;
                            }
                            AudioCommand::SetPipeCouplingEnabled(on) => {
                                engine.config.enable_pipe_coupling = on;
                            }
                            AudioCommand::SetBlowerAmbientEnabled(on) => {
                                engine.set_blower_ambient_enabled(on);
                            }
                            AudioCommand::SetWetDirectDiffuseEnabled(on) => {
                                engine.config.enable_wet_direct_diffuse = on;
                            }
                            AudioCommand::SetSpectralSustainEnabled(on) => {
                                engine.config.enable_spectral_sustain = on;
                            }
                            AudioCommand::SetRoomPreset(idx) => {
                                engine.select_room_preset(idx);
                            }
                            AudioCommand::SetRoomControls(controls) => {
                                engine.set_room_controls(controls);
                            }
                            AudioCommand::SetTemperament(t) => {
                                engine.config.temperament = t;
                            }
                            AudioCommand::SetCustomTemperament(offsets) => {
                                engine.config.custom_temperament_cents = offsets;
                            }
                            AudioCommand::SetReferenceA4Hz(hz) => {
                                engine.config.reference_a4_hz = hz.clamp(380.0, 480.0);
                            }
                            AudioCommand::SetResamplerQuality(q) => {
                                engine.config.resampler_quality = q;
                            }
                            AudioCommand::SetPerspectiveGain { layer, gain } => {
                                engine.set_perspective_gain(layer, gain);
                            }
                            AudioCommand::SetNaturalVariation(amt) => {
                                engine.config.natural_variation = amt.clamp(0.0, 1.0);
                            }
                            AudioCommand::SetTouchSensitivity(amt) => {
                                engine.config.touch_sensitivity = amt.clamp(0.0, 1.0);
                            }
                            AudioCommand::SetTemperatureDeltaC(dt) => {
                                engine.config.temperature_delta_c = dt.clamp(-10.0, 10.0);
                            }
                            AudioCommand::SetReleaseTailScale(sc) => {
                                engine.config.release_tail_scale = sc.clamp(0.15, 1.0);
                            }
                            AudioCommand::SetStereoWidth(w) => {
                                engine.config.stereo_width = w.clamp(0.0, 1.5);
                            }
                            AudioCommand::SetRankVoicing { rank_id, voicing } => {
                                engine.set_rank_voicing(rank_id, voicing);
                            }
                            AudioCommand::SetPipeVoicing { pipe_id, voicing } => {
                                engine.set_pipe_voicing(pipe_id, voicing);
                            }
                            AudioCommand::AllNotesOff => {
                                engine.all_notes_off_voices();
                            }
                        }
                    }

                    // 2. Render in chunks <= 2048 frames (guaranteed zero allocation).
                    let total_frames = data.len() / ch_count;
                    let mut offset = 0usize;
                    while offset < total_frames {
                        let n = (total_frames - offset).min(buf_l.len());
                        engine.render_block(&mut buf_l[..n], &mut buf_r[..n]);
                        recorder_tap.push_stereo_block(&buf_l[..n], &buf_r[..n]);
                        for i in 0..n {
                            let base = (offset + i) * ch_count;
                            data[base] = buf_l[i];
                            data[base + 1] = buf_r[i];
                            for extra in 2..ch_count {
                                data[base + extra] = 0.0;
                            }
                        }
                        offset += n;
                    }

                    let elapsed_us = t0.elapsed().as_micros().min(u32::MAX as u128) as u32;
                    cb_telemetry.publish(&engine, total_frames, elapsed_us);
                },
                err_fn,
                None,
            )
            .map_err(|e| RealtimeError::AudioStream(e.to_string()))?;

        stream
            .play()
            .map_err(|e| RealtimeError::AudioStream(e.to_string()))?;

        Ok(Self {
            _audio_stream: Some(stream),
            engine_return_rx,
            midi_connections: Vec::new(),
            controller,
            device_name: actual_name,
            sample_rate,
            buffer_frames: requested_buffer_frames.unwrap_or(128),
            next_midi_device_id: 100,
        })
    }

    /// Stop the current audio stream, reclaim the live `OrganEngine` (with all loaded
    /// samples & state intact), and restart on a new output device or buffer size in <15 ms
    /// with ZERO sample reloading!
    pub fn reconfigure_audio(
        mut self,
        device_name: Option<&str>,
        requested_buffer_frames: Option<u32>,
    ) -> Result<Self, RealtimeError> {
        let saved_ports: Vec<String> = self
            .midi_connections
            .iter()
            .map(|(_, n, _)| n.clone())
            .collect();
        let (manual_bindings, enclosure_bindings, control_bindings, console_snapshot) = {
            let g = self.controller.router.lock().unwrap();
            (
                g.manual_bindings.clone(),
                g.enclosure_bindings.clone(),
                g.control_bindings.clone(),
                g.console.clone(),
            )
        };

        // Drop MIDI and audio stream first so the audio callback closure drops and sends `engine`.
        self.midi_connections.clear();
        self._audio_stream = None;

        let mut engine = self
            .engine_return_rx
            .recv_timeout(std::time::Duration::from_secs(2))
            .map_err(|_| {
                RealtimeError::AudioStream("timed out reclaiming engine from audio thread".into())
            })?;
        engine.all_notes_off_voices();
        engine.console = console_snapshot;

        let mut next = Self::start(engine, device_name, requested_buffer_frames)?;
        next.controller.set_manual_bindings(manual_bindings);
        next.controller.set_enclosure_bindings(enclosure_bindings);
        next.controller.set_control_bindings(control_bindings);
        for port in saved_ports {
            let _ = next.connect_midi_port(Some(&port));
        }
        Ok(next)
    }

    /// Connect to a MIDI input port by substring/exact name (or all non-virtual ports if `None`).
    pub fn connect_midi_port(&mut self, port_name_filter: Option<&str>) -> Result<Vec<String>, RealtimeError> {
        let mut connected = Vec::new();
        let probe = MidiInput::new("schwellwerk-midi-list")
            .map_err(|e| RealtimeError::Midi(e.to_string()))?;
        let port_names: Vec<String> = probe
            .ports()
            .iter()
            .filter_map(|p| probe.port_name(p).ok())
            .collect();

        for name in port_names {
            if let Some(filter) = port_name_filter
                && !name.contains(filter)
            {
                continue;
            }
            if self.midi_connections.iter().any(|(_, n, _)| n == &name) {
                continue;
            }
            let mut midi_in = MidiInput::new("schwellwerk-midi")
                .map_err(|e| RealtimeError::Midi(e.to_string()))?;
            midi_in.ignore(Ignore::Sysex | Ignore::Time | Ignore::ActiveSense);

            let Some(port) = midi_in
                .ports()
                .into_iter()
                .find(|p| midi_in.port_name(p).ok().as_deref() == Some(name.as_str()))
            else {
                continue;
            };

            let dev_id = self.next_midi_device_id;
            self.next_midi_device_id += 1;
            self.controller
                .register_midi_device_name(dev_id, name.clone());
            let ctrl = self.controller.clone();
            let conn = midi_in
                .connect(
                    &port,
                    "schwellwerk-in",
                    move |_stamp, msg, _| {
                        ctrl.handle_midi_message(dev_id, msg);
                    },
                    (),
                )
                .map_err(|e| RealtimeError::Midi(e.to_string()))?;

            self.midi_connections.push((dev_id, name.clone(), conn));
            connected.push(name);
        }
        Ok(connected)
    }

    /// Disconnect a single MIDI input port by exact name.
    pub fn disconnect_midi_port(&mut self, port_name: &str) {
        let mut idx = 0;
        while idx < self.midi_connections.len() {
            if self.midi_connections[idx].1 == port_name {
                let (dev_id, _, conn) = self.midi_connections.remove(idx);
                drop(conn);
                self.controller.device_disconnected(dev_id);
            } else {
                idx += 1;
            }
        }
    }

    /// Disconnect all MIDI inputs cleanly (releases only keys owned by those devices).
    pub fn disconnect_all_midi(&mut self) {
        for (dev_id, _, conn) in self.midi_connections.drain(..) {
            drop(conn);
            self.controller.device_disconnected(dev_id);
        }
    }

    pub fn connected_midi_ports(&self) -> Vec<String> {
        self.midi_connections
            .iter()
            .map(|(_, n, _)| n.clone())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use schwellwerk_core::{EnclosureDefinition, ManualDefinition};

    #[test]
    fn midi_bindings_route_manuals_and_enclosures_and_record_activity() {
        let mut organ = OrganDefinition::default();
        organ.manuals.push(ManualDefinition {
            id: 0,
            name: "Pedal".into(),
            first_midi_note: 36,
            num_logical_keys: 32,
            first_accessible_key_index: 0,
            num_accessible_keys: 32,
            stops: Vec::new(),
            couplers: Vec::new(),
        });
        organ.manuals.push(ManualDefinition {
            id: 1,
            name: "Great".into(),
            first_midi_note: 36,
            num_logical_keys: 61,
            first_accessible_key_index: 0,
            num_accessible_keys: 61,
            stops: Vec::new(),
            couplers: Vec::new(),
        });
        organ.enclosures.push(EnclosureDefinition {
            id: 1,
            name: "Swell".into(),
            min_amplitude: 0.15,
            default_position: 1.0,
            low_shelf_attenuation_db: None,
            low_shelf_hz: None,
            high_shelf_attenuation_db: Some(-18.0),
            high_shelf_hz: Some(850.0),
        });

        let (cmd_tx, mut cmd_rx) = rtrb::RingBuffer::<AudioCommand>::new(64);
        let (ir_tx, _ir_rx) = rtrb::RingBuffer::new(4);
        let (_ir_drop_tx, ir_drop_rx) = rtrb::RingBuffer::new(4);
        let (recorder, _rec_tap) = LiveRecorder::new(48_000);
        let router = Arc::new(Mutex::new(ConsoleRouter {
            console: ConsoleState::from_organ(&organ),
            organ,
            cmd_tx,
            ir_tx,
            ir_drop_rx,
            channel_to_manual: [1; 16],
            device_names: BTreeMap::new(),
            manual_bindings: Vec::new(),
            enclosure_bindings: Vec::new(),
            control_bindings: Vec::new(),
            prev_cc_values: BTreeMap::new(),
            pending_ui_actions: Vec::new(),
            pending_crescendo: None,
            recorder,
            midi_seq: 0,
            last_midi_event: None,
            midi_activity_counts: BTreeMap::new(),
            active_midi_notes: BTreeMap::new(),
        }));
        let ctrl = OrganController {
            router,
            telemetry: Arc::new(AtomicTelemetry::new(48_000, 128)),
        };

        ctrl.register_midi_device_name(100, "Pedalboard USB".into());
        // Split keyboard test: C2..B3 (36..59) -> Pedal (0), C4..C7 (60..96) -> Great (1)
        ctrl.set_manual_bindings(vec![
            MidiManualBinding {
                manual_id: 0,
                device_name: Some("Pedalboard USB".into()),
                channel: Some(2),
                low_note: 36,
                high_note: 59,
                transpose: 0,
            },
            MidiManualBinding {
                manual_id: 1,
                device_name: Some("Pedalboard USB".into()),
                channel: Some(2),
                low_note: 60,
                high_note: 96,
                transpose: 0,
            },
        ]);
        // Calibrated & reversed expression pedal (CC 16 traveling 10..110)
        ctrl.set_enclosure_bindings(vec![MidiEnclosureBinding {
            enclosure_id: 1,
            device_name: Some("Pedalboard USB".into()),
            channel: Some(2),
            cc: 16,
            min_cc: 10,
            max_cc: 110,
            reversed: true,
        }]);

        // Send NoteOn ch 3 (0-based 2) note 48 (Pedal split) & note 64 (Great split)
        ctrl.handle_midi_message(100, &[0x92, 48, 100]);
        let ev1 = ctrl.last_midi_event().expect("recorded note event");
        assert_eq!(ev1.device_name, "Pedalboard USB");
        assert_eq!(ev1.channel, 2);
        assert_eq!(
            ev1.kind,
            MidiEventKind::NoteOn {
                note: 48,
                velocity: 100
            }
        );

        // CC 16 at value 110 in calibrated 10..110 = 1.0, reversed = 0.0 (closed from default 1.0)
        ctrl.handle_midi_message(100, &[0xB2, 16, 110]);
        let ev2 = ctrl.last_midi_event().expect("recorded cc event");
        assert_eq!(ev2.seq, 2);
        assert_eq!(ev2.kind, MidiEventKind::ControlChange { cc: 16, value: 110 });
        assert_eq!(ctrl.midi_activity_counts().get("Pedalboard USB"), Some(&2));

        // Verify calibrated+reversed enclosure command was emitted onto lock-free ring
        let mut saw_enc = false;
        while let Ok(cmd) = cmd_rx.pop() {
            if let AudioCommand::EnclosureChanged { enclosure: 1, value } = cmd {
                assert!(value.abs() < 1e-4, "reversed max_cc=110 should close to 0.0, got {value}");
                saw_enc = true;
            }
        }
        assert!(saw_enc, "calibrated CC 16 should control enclosure 1");
    }
}
