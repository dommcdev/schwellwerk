//! Application state for the Schwellwerk Rune standalone app.
//!
//! Coordinates XDG config & per-organ registration persistence, the dockable
//! panels-as-tabs workspace, background hybrid organ loading, guided MIDI
//! assignment (single-key, two-key split range, and expression pedal calibration),
//! and lock-free real-time audio/MIDI communication.

use crate::config::{AppConfig, OrganUserMemory, USER_GENERAL_SLOTS, XdgPaths};
use crate::workspace::{Tab, Workspace};
use rune::{TextEdit, Tx};
use rune_kit::SelectState;
use schwellwerk_core::{
    CouplerId, EnclosureId, ManualId, OrganDefinition, PanelControlTarget, PipeId,
    PipeVoicingOverride, RankId, RankVoicingOverride, StopId, TremulantId,
};
use schwellwerk_dsp::eq::MasterEqParams;
use schwellwerk_dsp::resampler::ResamplerQuality;
use schwellwerk_dsp::spatial::RoomControls;
use schwellwerk_dsp::temperament::Temperament;
use schwellwerk_engine::{
    EngineConfig, EngineTelemetry, LiveAudioSession, LoadPolicy, LoadProgress, LoadStage,
    MidiControlAction, MidiControlBinding, MidiEnclosureBinding, MidiEventKind, MidiManualBinding,
    MidiTrigger, OrganEngine, SampleBank, SampleBankError, list_audio_output_devices,
    list_midi_input_ports,
};
use schwellwerk_formats::midi::{MidiSong, MidiTrackMsg, parse_midi_file};
use schwellwerk_formats::{ImportReport, import_organ, wav::read_wav};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver};
use std::time::Instant;

pub const UI_DEVICE_ID: u32 = 1;
pub const MIDI_PLAYER_DEVICE_ID: u32 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MidiLearnTarget {
    Manual(ManualId),
    Enclosure(EnclosureId),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MidiLearnMode {
    Idle,
    /// Listen for any single key press -> binds keyboard + channel across full range.
    AnyKey { start_seq: u64 },
    /// Step 1 of 2: listen for the lowest key of a split/compact keyboard range.
    RangeLow { start_seq: u64 },
    /// Step 2 of 2: lowest key captured, waiting for the highest key on the same keyboard.
    RangeHigh {
        device_name: String,
        channel: u8,
        first_note: u8,
        start_seq: u64,
    },
    /// Listen for expression pedal movement across its travel to detect CC + min/max range.
    PedalSweep {
        start_seq: u64,
        /// `(device_name, channel, cc, min_seen, max_seen, last_seen)`
        detected: Option<(String, u8, u8, u8, u8, u8)>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MidiAssignSheet {
    pub target: MidiLearnTarget,
    pub display_name: String,
    pub mode: MidiLearnMode,
    pub manual_open: bool,
    pub last_played_note: Option<u8>,
    pub feedback: Option<String>,
}

/// Format a MIDI note number (`0..=127`) as human-readable pitch (`C4`, `F#2`, etc.).
pub fn format_midi_note(note: u8) -> String {
    const NAMES: [&str; 12] = [
        "C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B",
    ];
    let name = NAMES[(note % 12) as usize];
    let octave = (note as i32 / 12) - 1;
    format!("{name}{octave}")
}

/// Friendly human summary of a manual's current keyboard assignment.
pub fn format_manual_binding(b: &MidiManualBinding) -> String {
    let dev = b
        .device_name
        .as_deref()
        .map(crate::names::midi_short)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Any keyboard".into());
    let range = if b.is_full_range() {
        "Full keyboard".to_owned()
    } else {
        format!(
            "{} – {}",
            format_midi_note(b.low_note.min(b.high_note)),
            format_midi_note(b.low_note.max(b.high_note))
        )
    };
    if b.transpose != 0 {
        format!("{dev} · {range} ({:+} st)", b.transpose)
    } else {
        format!("{dev} · {range}")
    }
}

/// Friendly human summary of an enclosure's current expression pedal assignment.
pub fn format_enclosure_binding(b: &MidiEnclosureBinding) -> String {
    let dev = b
        .device_name
        .as_deref()
        .map(crate::names::midi_short)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Any controller".into());
    let dir = if b.reversed { " · Reversed" } else { "" };
    format!("{dev} · CC {}{dir}", b.cc)
}

pub struct LoadedOrganResult {
    pub path: PathBuf,
    pub organ: OrganDefinition,
    pub report: ImportReport,
    pub engine: OrganEngine,
    pub load_secs: f64,
    pub resident_mb: f64,
    pub full_equiv_mb: f64,
    pub custom_ir_loaded: Option<String>,
    pub panel_images: HashMap<PathBuf, (u32, u32, Vec<u8>)>,
}

pub struct AppState {
    pub xdg: XdgPaths,
    pub config: AppConfig,
    pub ws: Workspace,
    pub waker: Option<rune::Waker>,
    pub open_at_start: Option<PathBuf>,

    // UI transient state
    pub menu_open: Option<&'static str>,
    pub library_filter: TextEdit,
    pub settings_section: String,
    pub settings_filter: TextEdit,
    pub settings_advanced_open: HashSet<String>,
    pub pickers: HashMap<String, SelectState>,
    pub midi_sheet: Option<MidiAssignSheet>,
    /// Active 1-press MIDI Learn for stops, couplers, tremulants, pistons, or stepper.
    pub control_learn: Option<(MidiControlAction, String, u64)>,
    /// Currently expanded rank ID in the Stops & Voicing workbench.
    pub voicing_open_rank: Option<RankId>,
    /// Currently selected pipe index inside `voicing_open_rank` for per-pipe voicing.
    pub voicing_pipe_index: u16,
    pub show_screen_keyboard: bool,
    pub audio_needs_apply: bool,

    // Loaded organ + live real-time audio/MIDI session
    pub organ_path: Option<PathBuf>,
    pub organ: Option<OrganDefinition>,
    pub import_report: Option<ImportReport>,
    pub session: Option<LiveAudioSession>,
    pub user_memory: OrganUserMemory,
    pub load_secs: f64,
    pub resident_mb: f64,
    pub full_equiv_mb: f64,
    pub active_custom_ir_label: Option<String>,

    // Async loading status (with determinate progress & cooperative cancellation)
    pub loading_organ_name: Option<String>,
    pub loading_progress: Option<Arc<LoadProgress>>,
    load_rx: Option<Receiver<Result<LoadedOrganResult, LoadError>>>,
    pub status_message: Option<String>,
    pub error_message: Option<String>,

    // Graphical console panels (decoded organ artwork + interactive drag state)
    pub panel_pixels: HashMap<PathBuf, rune::Pixels>,
    pub panel_pixels_version: u64,
    pub active_panel_index: usize,
    /// When `false` and the organ provides console artwork, render the photorealistic organ console.
    /// When `true` (or when the organ has no artwork), render the clean modern Controls view.
    pub console_mode_controls: bool,
    pub held_panel_notes: HashSet<(ManualId, u8)>,
    pub active_panel_drag_key: Option<(ManualId, u8)>,
    pub active_panel_drag_enclosure: Option<(EnclosureId, f32, f32)>,
    /// Interactive zoom (`1.0` = fit to window, up to `3.0`) and pan offset for graphical consoles.
    pub panel_zoom: f32,
    pub panel_pan: [f32; 2],
    pub active_panel_pan_drag: Option<([f32; 2], [f32; 2])>,
    /// Active drag note on the docked on-screen keyboard (for smooth glissandi).
    pub active_kbd_drag_note: Option<u8>,
    /// Currently open Library row overflow menu index (if any).
    pub library_row_menu: Option<usize>,

    // Detected audio/MIDI endpoints & live MIDI activity monitor
    pub audio_devices: Vec<String>,
    pub midi_ports: Vec<String>,
    pub connected_midi: Vec<String>,
    pub midi_counts: HashMap<String, u64>,
    pub midi_last_seen: HashMap<String, f64>,
    pub now_secs: f64,

    // Interactive console state
    pub active_manual: ManualId,
    pub keyboard_octave: i8,
    pub transpose_semitones: i8,
    pub combination_set_mode: bool,
    pub active_general_slot: Option<usize>,
    /// Active step index in `user_memory.sequencer` (when using the recital sequencer).
    pub active_sequencer_step: Option<usize>,
    /// Automatic Crescendo pedal (Walze) position (`0.0` = off/hand registration, `1.0` = tutti).
    pub crescendo_pos: f32,
    /// Hand-drawn stops captured before Crescendo rose above 0%, restored when returned to 0%.
    crescendo_base_stops: Option<Vec<(StopId, bool)>>,
    /// Live MIDI notes currently held on `active_manual` (for real-time keyboard highlighting).
    pub active_midi_notes_ui: HashSet<u8>,
    /// Loaded Standard MIDI File (`.mid`) for hands-free playback & registration auditioning.
    pub midi_song: Option<MidiSong>,
    pub midi_playing: bool,
    midi_play_start_secs: f64,
    midi_event_cursor: usize,
    /// Live 24-bit WAV recording indicator & elapsed seconds.
    pub is_recording: bool,
    pub recorded_secs: f64,
    pub held_ui_notes: HashSet<u8>,
    pub perspective_gains: [f32; 8],
    pub telemetry: EngineTelemetry,
    pub last_telemetry_poll: f64,

    // Smoothed stereo level meters (0..1) + peak hold + clip indicator
    pub meter_l: f32,
    pub meter_r: f32,
    pub peak_hold_l: f32,
    pub peak_hold_r: f32,
    pub clip_hold_l: f32,
    pub clip_hold_r: f32,
}

impl AppState {
    pub fn new(open_at_start: Option<PathBuf>) -> Self {
        let xdg = XdgPaths::resolve();
        let config = AppConfig::load(&xdg);
        let auto_open = open_at_start.or_else(|| {
            if config.auto_load_last_organ {
                config.last_organ.clone().filter(|p| p.is_file())
            } else {
                None
            }
        });

        let mut s = Self {
            xdg,
            config,
            ws: Workspace::new(Tab::Library),
            waker: None,
            open_at_start: auto_open,
            menu_open: None,
            library_filter: TextEdit::new(""),
            settings_section: "audio".into(),
            settings_filter: TextEdit::new(""),
            settings_advanced_open: HashSet::new(),
            pickers: HashMap::new(),
            midi_sheet: None,
            control_learn: None,
            voicing_open_rank: None,
            voicing_pipe_index: 0,
            show_screen_keyboard: false,
            audio_needs_apply: false,
            organ_path: None,
            organ: None,
            import_report: None,
            session: None,
            user_memory: OrganUserMemory::default(),
            load_secs: 0.0,
            resident_mb: 0.0,
            full_equiv_mb: 0.0,
            active_custom_ir_label: None,
            loading_organ_name: None,
            loading_progress: None,
            load_rx: None,
            status_message: None,
            error_message: None,
            panel_pixels: HashMap::new(),
            panel_pixels_version: 0,
            active_panel_index: 0,
            console_mode_controls: false,
            held_panel_notes: HashSet::new(),
            active_panel_drag_key: None,
            active_panel_drag_enclosure: None,
            panel_zoom: 1.0,
            panel_pan: [0.0, 0.0],
            active_panel_pan_drag: None,
            active_kbd_drag_note: None,
            library_row_menu: None,
            audio_devices: Vec::new(),
            midi_ports: Vec::new(),
            connected_midi: Vec::new(),
            midi_counts: HashMap::new(),
            midi_last_seen: HashMap::new(),
            now_secs: 0.0,
            active_manual: 1,
            keyboard_octave: 4,
            transpose_semitones: 0,
            combination_set_mode: false,
            active_general_slot: None,
            active_sequencer_step: None,
            crescendo_pos: 0.0,
            crescendo_base_stops: None,
            active_midi_notes_ui: HashSet::new(),
            midi_song: None,
            midi_playing: false,
            midi_play_start_secs: 0.0,
            midi_event_cursor: 0,
            is_recording: false,
            recorded_secs: 0.0,
            held_ui_notes: HashSet::new(),
            perspective_gains: [1.0; 8],
            telemetry: EngineTelemetry::default(),
            last_telemetry_poll: 0.0,
            meter_l: 0.0,
            meter_r: 0.0,
            peak_hold_l: 0.0,
            peak_hold_r: 0.0,
            clip_hold_l: 0.0,
            clip_hold_r: 0.0,
        };
        s.refresh_devices();
        s
    }

    pub fn save_config(&mut self) {
        if let Err(e) = self.config.save(&self.xdg) {
            self.error_message = Some(e);
        }
    }

    pub fn open_tab(&mut self, tab: Tab, tx: &mut Tx) {
        if self.ws.windows.contains(&tab) {
            tx.focus_window(tab.key());
        } else {
            self.ws.open(tab);
        }
    }

    pub fn open_settings(&mut self, section: &str, tx: &mut Tx) {
        self.settings_filter = TextEdit::new("");
        self.settings_section = section.into();
        if section == "audio" || section == "midi" {
            self.refresh_devices();
        }
        self.open_tab(Tab::Settings, tx);
    }

    pub fn open_settings_last(&mut self, tx: &mut Tx) {
        let sec = if self.settings_section.is_empty() {
            "audio".to_owned()
        } else {
            self.settings_section.clone()
        };
        self.open_settings(&sec, tx);
    }

    pub fn refresh_devices(&mut self) {
        self.audio_devices = list_audio_output_devices();
        self.midi_ports = list_midi_input_ports();
        if let Some(sess) = &self.session {
            self.connected_midi = sess.connected_midi_ports();
        }
    }

    pub fn is_midi_port_lit(&self, port: &str) -> bool {
        self.midi_last_seen
            .get(port)
            .is_some_and(|&t| (self.now_secs - t) < 0.35)
    }

    pub fn rescan_library(&mut self) {
        let added = self.config.scan_organs();
        self.save_config();
        self.status_message = Some(if added == 0 {
            format!("Library up to date ({} organs).", self.config.library.len())
        } else {
            format!("Found {added} new organ(s).")
        });
    }

    pub fn add_search_dir(&mut self, dir: PathBuf) {
        if self.config.add_search_dir(dir.clone()) {
            self.save_config();
            self.status_message = Some(format!(
                "Added folder {}.",
                crate::style::shorten_home(&dir)
            ));
        }
    }

    pub fn remove_search_dir(&mut self, idx: usize) {
        self.config.remove_search_dir(idx);
        self.save_config();
    }

    pub fn start_load_organ(&mut self, path: PathBuf) {
        if self.loading_progress.is_some() {
            return;
        }
        self.menu_open = None;
        self.library_row_menu = None;
        self.error_message = None;
        self.status_message = None;
        let name = self
            .config
            .library
            .iter()
            .find(|e| e.path == path)
            .map(|e| e.name.clone())
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| {
                path.file_stem()
                    .and_then(|n| n.to_str())
                    .unwrap_or("Organ")
                    .to_owned()
            });
        let progress = LoadProgress::new("Reading organ…");
        self.loading_organ_name = Some(name);
        self.loading_progress = Some(progress.clone());

        let cfg = self.config.clone();
        let waker = self.waker.clone();

        let (tx, rx) = mpsc::channel();
        self.load_rx = Some(rx);

        std::thread::Builder::new()
            .name("schwellwerk-loader".into())
            .spawn(move || {
                let res = load_organ_worker(&path, &cfg, &progress);
                let _ = tx.send(res);
                if let Some(w) = waker {
                    w();
                }
            })
            .ok();
    }

    pub fn cancel_load(&mut self) {
        if let Some(p) = &self.loading_progress {
            p.cancel();
        }
    }

    pub fn reload_organ(&mut self) {
        if let Some(path) = self.organ_path.clone() {
            self.start_load_organ(path);
        }
    }

    pub fn close_organ(&mut self) {
        self.session = None;
        self.organ = None;
        self.organ_path = None;
        self.import_report = None;
        self.user_memory = OrganUserMemory::default();
        self.panel_pixels.clear();
        self.panel_pixels_version += 1;
        self.active_panel_index = 0;
        self.panel_zoom = 1.0;
        self.panel_pan = [0.0, 0.0];
        self.active_panel_pan_drag = None;
        self.active_kbd_drag_note = None;
        self.console_mode_controls = false;
        self.held_panel_notes.clear();
        self.active_panel_drag_key = None;
        self.active_panel_drag_enclosure = None;
        self.held_ui_notes.clear();
        self.midi_sheet = None;
        self.combination_set_mode = false;
        self.active_general_slot = None;
        self.active_sequencer_step = None;
        self.crescendo_pos = 0.0;
        self.crescendo_base_stops = None;
        self.active_midi_notes_ui.clear();
        self.midi_playing = false;
        self.is_recording = false;
        self.recorded_secs = 0.0;
        self.audio_needs_apply = false;
        self.active_custom_ir_label = None;
        self.meter_l = 0.0;
        self.meter_r = 0.0;
        self.peak_hold_l = 0.0;
        self.peak_hold_r = 0.0;
        self.clip_hold_l = 0.0;
        self.clip_hold_r = 0.0;
        self.ws.close_organ_tabs();
        self.status_message = None;
    }

    /// Poll background load completions, progress animation, 30 Hz telemetry, meters, and MIDI Learn.
    pub fn poll(&mut self, now: f64) -> bool {
        self.now_secs = now;
        let mut changed = false;

        if let Some(path) = self.open_at_start.take() {
            self.start_load_organ(path);
            changed = true;
        }

        if let Some(rx) = &self.load_rx
            && let Ok(result) = rx.try_recv()
        {
            self.load_rx = None;
            self.loading_organ_name = None;
            self.loading_progress = None;
            match result {
                Ok(loaded) => {
                    // Release previous audio session cleanly right before starting the new one.
                    self.session = None;
                    self.held_ui_notes.clear();
                    self.held_panel_notes.clear();
                    self.active_panel_drag_key = None;
                    self.active_panel_drag_enclosure = None;
                    self.midi_sheet = None;
                    self.combination_set_mode = false;
                    self.active_general_slot = None;
                    self.active_sequencer_step = None;
                    self.crescendo_pos = 0.0;
                    self.crescendo_base_stops = None;
                    self.active_midi_notes_ui.clear();
                    self.midi_playing = false;
                    self.is_recording = false;
                    self.recorded_secs = 0.0;
                    self.audio_needs_apply = false;

                    match LiveAudioSession::start(
                        loaded.engine,
                        self.config.audio_device.as_deref(),
                        Some(self.config.buffer_frames),
                    ) {
                        Ok(mut session) => {
                            session
                                .controller
                                .set_manual_bindings(self.config.midi_manual_bindings.clone());
                            session
                                .controller
                                .set_enclosure_bindings(self.config.midi_enclosure_bindings.clone());
                            session
                                .controller
                                .set_control_bindings(self.config.midi_control_bindings.clone());
                            session
                                .controller
                                .set_transpose_semitones(self.transpose_semitones);

                            // Auto-connect saved keyboards, or all detected keyboards on first run
                            // (persisting the initial list so disconnecting a port sticks).
                            if !self.config.midi_ports.is_empty() {
                                for port in &self.config.midi_ports {
                                    let _ = session.connect_midi_port(Some(port));
                                }
                            } else {
                                let _ = session.connect_midi_port(None);
                                let initial = session.connected_midi_ports();
                                if !initial.is_empty() {
                                    self.config.midi_ports = initial;
                                }
                            }
                            self.connected_midi = session.connected_midi_ports();
                            self.show_screen_keyboard = self.connected_midi.is_empty();

                            self.active_manual = loaded
                                .organ
                                .manuals
                                .iter()
                                .find(|m| m.id != 0)
                                .or_else(|| loaded.organ.manuals.first())
                                .map(|m| m.id)
                                .unwrap_or(1);

                            self.user_memory = OrganUserMemory::load_for_organ(
                                &self.xdg,
                                &loaded.path,
                                &loaded.organ.metadata.name,
                            );
                            // Restore per-organ MIDI profile (falling back to global defaults if unset).
                            if !self.user_memory.midi_manual_bindings.is_empty() {
                                self.config.midi_manual_bindings =
                                    self.user_memory.midi_manual_bindings.clone();
                                session
                                    .controller
                                    .set_manual_bindings(self.config.midi_manual_bindings.clone());
                            }
                            if !self.user_memory.midi_enclosure_bindings.is_empty() {
                                self.config.midi_enclosure_bindings =
                                    self.user_memory.midi_enclosure_bindings.clone();
                                session.controller.set_enclosure_bindings(
                                    self.config.midi_enclosure_bindings.clone(),
                                );
                            }
                            if !self.user_memory.midi_control_bindings.is_empty() {
                                self.config.midi_control_bindings =
                                    self.user_memory.midi_control_bindings.clone();
                                session
                                    .controller
                                    .set_control_bindings(self.config.midi_control_bindings.clone());
                            }
                            // Restore saved perspective mixer levels & per-rank/per-pipe voicing.
                            self.perspective_gains = [1.0; 8];
                            for (idx, &g) in self.user_memory.perspective_gains.iter().take(8).enumerate() {
                                let clamped = g.clamp(0.0, 2.0);
                                self.perspective_gains[idx] = clamped;
                                session.controller.set_perspective_gain(idx as u8, clamped);
                            }
                            for (&rank_id, &rv) in &self.user_memory.rank_voicing {
                                session.controller.set_rank_voicing(rank_id, rv);
                            }
                            for (k, &pv) in &self.user_memory.pipe_voicing {
                                if let Some((r_s, p_s)) = k.split_once(':')
                                    && let (Ok(r), Ok(p)) = (r_s.parse::<u16>(), p_s.parse::<u16>())
                                {
                                    session
                                        .controller
                                        .set_pipe_voicing(PipeId { rank: r, index: p }, pv);
                                }
                            }

                            self.config.touch_organ(
                                &loaded.path,
                                &loaded.organ.metadata.name,
                                &loaded.organ.metadata.builder,
                            );
                            self.save_config();

                            self.panel_pixels.clear();
                            for (img_path, (w, h, rgba)) in loaded.panel_images {
                                self.panel_pixels
                                    .insert(img_path, rune::Pixels::from_rgba(w, h, rgba));
                            }
                            self.panel_pixels_version += 1;
                            self.active_panel_index = 0;
                            self.panel_zoom = 1.0;
                            self.panel_pan = [0.0, 0.0];
                            self.active_panel_pan_drag = None;
                            self.console_mode_controls = loaded.organ.panels.is_empty();

                            self.organ_path = Some(loaded.path);
                            self.load_secs = loaded.load_secs;
                            self.resident_mb = loaded.resident_mb;
                            self.full_equiv_mb = loaded.full_equiv_mb;
                            self.active_custom_ir_label = loaded.custom_ir_loaded;
                            self.status_message = None;
                            self.import_report = Some(loaded.report);
                            self.organ = Some(loaded.organ);
                            self.session = Some(session);
                            self.ws.open(Tab::Console);
                        }
                        Err(e) => {
                            self.error_message = Some(format!("Could not start audio: {e}"));
                        }
                    }
                }
                Err(LoadError::Cancelled) => {
                    // Clean cancellation: keep previous organ untouched, no error banner.
                }
                Err(LoadError::Failed(e)) => {
                    self.error_message = Some(e);
                }
            }
            changed = true;
        }

        if self.loading_progress.is_some() && now - self.last_telemetry_poll >= 0.05 {
            self.last_telemetry_poll = now;
            changed = true;
        }

        if let Some(sess) = &self.session
            && now - self.last_telemetry_poll >= 0.033
        {
            let t = sess.controller.telemetry();
            self.telemetry = t;
            self.last_telemetry_poll = now;

            let to_meter = |lin: f32| -> f32 {
                if lin <= 1e-4 {
                    0.0
                } else {
                    let db = 20.0 * lin.log10();
                    ((db + 48.0) / 48.0).clamp(0.0, 1.0)
                }
            };
            let ml = to_meter(t.peak_l);
            let mr = to_meter(t.peak_r);
            self.meter_l = ml.max(self.meter_l * 0.82);
            self.meter_r = mr.max(self.meter_r * 0.82);
            self.peak_hold_l = ml.max((self.peak_hold_l - 0.008).max(0.0));
            self.peak_hold_r = mr.max((self.peak_hold_r - 0.008).max(0.0));
            self.clip_hold_l = if t.peak_l >= 0.99 {
                1.0
            } else {
                (self.clip_hold_l - 0.03).max(0.0)
            };
            self.clip_hold_r = if t.peak_r >= 0.99 {
                1.0
            } else {
                (self.clip_hold_r - 0.03).max(0.0)
            };

            let counts = sess.controller.midi_activity_counts();
            for (port, count) in counts {
                let prev = self.midi_counts.insert(port.clone(), count);
                if prev.is_some_and(|p| p != count) || (prev.is_none() && count > 0) {
                    self.midi_last_seen.insert(port, now);
                }
            }

            let live_notes = sess.controller.active_midi_notes_for_manual(self.active_manual);
            self.active_midi_notes_ui.clear();
            self.active_midi_notes_ui.extend(live_notes);

            self.is_recording = sess.controller.is_recording();
            self.recorded_secs = if self.is_recording {
                sess.controller.recorded_seconds()
            } else {
                0.0
            };

            // Advance live Standard MIDI File (`.mid`) playback if running.
            if self.midi_playing
                && let Some(song) = &self.midi_song
            {
                let elapsed = (now - self.midi_play_start_secs).max(0.0);
                while self.midi_event_cursor < song.events.len()
                    && song.events[self.midi_event_cursor].time_secs <= elapsed
                {
                    let ev = song.events[self.midi_event_cursor];
                    self.midi_event_cursor += 1;
                    match ev.msg {
                        MidiTrackMsg::NoteOn {
                            channel,
                            note,
                            velocity,
                        } => {
                            sess.controller.handle_midi_message(
                                MIDI_PLAYER_DEVICE_ID,
                                &[0x90 | (channel & 0x0F), note & 0x7F, velocity & 0x7F],
                            );
                        }
                        MidiTrackMsg::NoteOff { channel, note } => {
                            sess.controller.handle_midi_message(
                                MIDI_PLAYER_DEVICE_ID,
                                &[0x80 | (channel & 0x0F), note & 0x7F, 0],
                            );
                        }
                        MidiTrackMsg::ControlChange { channel, cc, value } => {
                            sess.controller.handle_midi_message(
                                MIDI_PLAYER_DEVICE_ID,
                                &[0xB0 | (channel & 0x0F), cc & 0x7F, value & 0x7F],
                            );
                        }
                        MidiTrackMsg::ProgramChange { channel, program } => {
                            sess.controller.handle_midi_message(
                                MIDI_PLAYER_DEVICE_ID,
                                &[0xC0 | (channel & 0x0F), program & 0x7F],
                            );
                        }
                    }
                }
                if self.midi_event_cursor >= song.events.len() {
                    self.midi_playing = false;
                    sess.controller.device_disconnected(MIDI_PLAYER_DEVICE_ID);
                    self.status_message = Some(format!("Finished playing {}.", song.name));
                }
            }

            let pending_cresc = sess.controller.take_pending_crescendo();
            let pending_actions = sess.controller.take_pending_control_actions();
            let last_ev = sess.controller.last_midi_event();
            if let Some(cresc) = pending_cresc {
                self.set_crescendo(cresc);
            }
            if let Some(ev) = last_ev {
                self.poll_midi_sheet_event(&ev);
                self.poll_control_learn_event(&ev);
            }
            for act in pending_actions {
                match act {
                    MidiControlAction::GeneralPiston(slot) => self.press_general(slot as usize),
                    MidiControlAction::StepperNext => self.step_general(1),
                    MidiControlAction::StepperPrev => self.step_general(-1),
                    MidiControlAction::GeneralCancel => self.active_general_slot = None,
                    _ => {}
                }
            }

            changed = true;
        }

        changed
    }

    fn poll_midi_sheet_event(&mut self, ev: &schwellwerk_engine::MidiEventRecord) {
        let Some(sheet) = self.midi_sheet.as_mut() else {
            return;
        };

        if let MidiEventKind::NoteOn { note, .. } = ev.kind {
            sheet.last_played_note = Some(note);
        }

        match sheet.mode.clone() {
            MidiLearnMode::Idle => {}
            MidiLearnMode::AnyKey { start_seq } => {
                if ev.seq > start_seq
                    && let MidiLearnTarget::Manual(mid) = sheet.target
                    && let MidiEventKind::NoteOn { .. } = ev.kind
                {
                    let dev = ev.device_name.clone();
                    let ch = ev.channel;
                    let name = sheet.display_name.clone();
                    sheet.mode = MidiLearnMode::Idle;
                    sheet.feedback = Some(format!("Assigned {dev} to {name}."));
                    self.upsert_manual_binding(MidiManualBinding {
                        manual_id: mid,
                        device_name: Some(dev),
                        channel: Some(ch),
                        low_note: 0,
                        high_note: 127,
                        transpose: 0,
                    });
                }
            }
            MidiLearnMode::RangeLow { start_seq } => {
                if ev.seq > start_seq
                    && let MidiEventKind::NoteOn { note, .. } = ev.kind
                {
                    sheet.mode = MidiLearnMode::RangeHigh {
                        device_name: ev.device_name.clone(),
                        channel: ev.channel,
                        first_note: note,
                        start_seq: ev.seq,
                    };
                    sheet.feedback = Some(format!(
                        "Lowest key set to {} — now press the highest key.",
                        format_midi_note(note)
                    ));
                }
            }
            MidiLearnMode::RangeHigh {
                device_name,
                channel,
                first_note,
                start_seq,
            } => {
                if ev.seq > start_seq
                    && let MidiLearnTarget::Manual(mid) = sheet.target
                    && let MidiEventKind::NoteOn { note, .. } = ev.kind
                    && ev.device_name == device_name
                    && ev.channel == channel
                    && note != first_note
                {
                    let lo = first_note.min(note);
                    let hi = first_note.max(note);
                    let name = sheet.display_name.clone();
                    sheet.mode = MidiLearnMode::Idle;
                    sheet.feedback = Some(format!(
                        "Assigned {device_name} ({} – {}) to {name}.",
                        format_midi_note(lo),
                        format_midi_note(hi)
                    ));
                    self.upsert_manual_binding(MidiManualBinding {
                        manual_id: mid,
                        device_name: Some(device_name),
                        channel: Some(channel),
                        low_note: lo,
                        high_note: hi,
                        transpose: 0,
                    });
                }
            }
            MidiLearnMode::PedalSweep {
                start_seq,
                detected,
            } => {
                if ev.seq > start_seq
                    && let MidiLearnTarget::Enclosure(eid) = sheet.target
                    && let MidiEventKind::ControlChange { cc, value } = ev.kind
                {
                    let next = match detected {
                        Some((dev, ch, prev_cc, min_v, max_v, _))
                            if dev == ev.device_name && ch == ev.channel && prev_cc == cc =>
                        {
                            (dev, ch, cc, min_v.min(value), max_v.max(value), value)
                        }
                        _ => (
                            ev.device_name.clone(),
                            ev.channel,
                            cc,
                            value,
                            value,
                            value,
                        ),
                    };
                    let (dev, ch, cc, min_v, max_v, last_v) = next.clone();
                    sheet.mode = MidiLearnMode::PedalSweep {
                        start_seq: ev.seq,
                        detected: Some(next),
                    };
                    if max_v.saturating_sub(min_v) >= 12 {
                        let existing_rev = self
                            .config
                            .midi_enclosure_bindings
                            .iter()
                            .find(|b| b.enclosure_id == eid)
                            .is_some_and(|b| b.reversed);
                        sheet.feedback = Some(format!(
                            "Detected pedal on {dev} (range {min_v}–{max_v}, now {last_v}). Press Done when finished."
                        ));
                        // Update live in memory during sweep; persisted once when sheet closes/stops
                        // (avoids thrashing config.json at 30 Hz while rocking the pedal).
                        self.upsert_enclosure_binding_live(
                            MidiEnclosureBinding {
                                enclosure_id: eid,
                                device_name: Some(dev),
                                channel: Some(ch),
                                cc,
                                min_cc: min_v,
                                max_cc: max_v,
                                reversed: existing_rev,
                            },
                            false,
                        );
                    }
                }
            }
        }
    }

    // --- Console controls ---

    pub fn toggle_stop(&mut self, stop: StopId) {
        self.active_general_slot = None;
        if let Some(sess) = &self.session {
            let on = sess.controller.is_stop_engaged(stop);
            sess.controller.set_stop(stop, !on);
        }
    }

    pub fn is_stop_on(&self, stop: StopId) -> bool {
        self.session
            .as_ref()
            .is_some_and(|s| s.controller.is_stop_engaged(stop))
    }

    pub fn toggle_coupler(&mut self, coupler: CouplerId) {
        self.active_general_slot = None;
        if let Some(sess) = &self.session {
            let on = sess.controller.is_coupler_engaged(coupler);
            sess.controller.set_coupler(coupler, !on);
        }
    }

    pub fn is_coupler_on(&self, coupler: CouplerId) -> bool {
        self.session
            .as_ref()
            .is_some_and(|s| s.controller.is_coupler_engaged(coupler))
    }

    pub fn toggle_tremulant(&mut self, tremulant: TremulantId) {
        if let Some(sess) = &self.session {
            let on = sess.controller.is_tremulant_engaged(tremulant);
            sess.controller.set_tremulant(tremulant, !on);
        }
    }

    pub fn is_tremulant_on(&self, tremulant: TremulantId) -> bool {
        self.session
            .as_ref()
            .is_some_and(|s| s.controller.is_tremulant_engaged(tremulant))
    }

    pub fn set_enclosure(&mut self, enclosure: EnclosureId, value: f32) {
        if let Some(sess) = &self.session {
            sess.controller.set_enclosure(UI_DEVICE_ID, enclosure, value);
        }
    }

    pub fn enclosure_value(&self, enclosure: EnclosureId) -> f32 {
        self.session
            .as_ref()
            .map(|s| s.controller.enclosure_value(enclosure))
            .unwrap_or(1.0)
    }

    pub fn set_perspective_gain(&mut self, layer: u8, gain: f32) {
        if (layer as usize) < self.perspective_gains.len() {
            let clamped = gain.clamp(0.0, 2.0);
            self.perspective_gains[layer as usize] = clamped;
            if let Some(sess) = &self.session {
                sess.controller.set_perspective_gain(layer, clamped);
            }
            self.user_memory.perspective_gains = self.perspective_gains.to_vec();
            if let Some(path) = &self.organ_path {
                let _ = self.user_memory.save_for_organ(&self.xdg, path);
            }
        }
    }

    pub fn recall_combination(&mut self, combo_id: u32) {
        self.active_general_slot = None;
        if let Some(sess) = &self.session {
            sess.controller.recall_combination(combo_id);
        }
    }

    pub fn general_cancel(&mut self) {
        self.combination_set_mode = false;
        self.active_general_slot = None;
        self.active_sequencer_step = None;
        self.crescendo_pos = 0.0;
        self.crescendo_base_stops = None;
        if let Some(sess) = &self.session {
            sess.controller.general_cancel();
        }
    }

    pub fn panel_note_down(&mut self, manual_id: ManualId, midi_note: u8) {
        if self.held_panel_notes.insert((manual_id, midi_note))
            && let Some(sess) = &self.session
        {
            sess.controller
                .key_down(UI_DEVICE_ID, manual_id, midi_note, 100);
        }
    }

    pub fn panel_note_up(&mut self, manual_id: ManualId, midi_note: u8) {
        if self.held_panel_notes.remove(&(manual_id, midi_note))
            && let Some(sess) = &self.session
        {
            sess.controller.key_up(UI_DEVICE_ID, manual_id, midi_note);
        }
    }

    pub fn is_panel_key_down(&self, manual_id: ManualId, midi_note: u8) -> bool {
        if self.held_panel_notes.contains(&(manual_id, midi_note)) {
            return true;
        }
        if manual_id == self.active_manual
            && (self.held_ui_notes.contains(&midi_note)
                || self.active_midi_notes_ui.contains(&midi_note))
        {
            return true;
        }
        false
    }

    pub fn is_panel_control_on(&self, target: &PanelControlTarget) -> bool {
        match *target {
            PanelControlTarget::Stop(id) => self.is_stop_on(id),
            PanelControlTarget::Coupler(id) => self.is_coupler_on(id),
            PanelControlTarget::Tremulant(id) => self.is_tremulant_on(id),
            PanelControlTarget::Setter => self.combination_set_mode,
            PanelControlTarget::Blower => self.config.blower_ambient_enabled,
            PanelControlTarget::ManualKey {
                manual_id,
                midi_note,
            } => self.is_panel_key_down(manual_id, midi_note),
            _ => false,
        }
    }

    pub fn activate_panel_control(&mut self, target: &PanelControlTarget) {
        match *target {
            PanelControlTarget::Stop(id) => self.toggle_stop(id),
            PanelControlTarget::Coupler(id) => self.toggle_coupler(id),
            PanelControlTarget::Tremulant(id) => self.toggle_tremulant(id),
            PanelControlTarget::Combination(id) => self.recall_combination(id),
            PanelControlTarget::GeneralCancel => self.general_cancel(),
            PanelControlTarget::Setter => {
                self.combination_set_mode = !self.combination_set_mode;
            }
            PanelControlTarget::Blower => {
                let next = !self.config.blower_ambient_enabled;
                self.set_blower_ambient_enabled(next);
            }
            PanelControlTarget::Enclosure(_) | PanelControlTarget::ManualKey { .. } => {}
        }
    }

    pub fn press_general(&mut self, slot: usize) {
        if slot >= USER_GENERAL_SLOTS {
            return;
        }
        let Some(sess) = &self.session else {
            return;
        };
        if self.combination_set_mode {
            let name = format!("Preset {}", slot + 1);
            if let Some(combo) = sess
                .controller
                .capture_combination((slot + 1) as u32, name.clone())
            {
                if self.user_memory.generals.len() < USER_GENERAL_SLOTS {
                    self.user_memory.generals.resize(USER_GENERAL_SLOTS, None);
                }
                self.user_memory.generals[slot] = Some(combo);
                self.active_general_slot = Some(slot);
                self.combination_set_mode = false;
                if let Some(path) = &self.organ_path {
                    if let Err(e) = self.user_memory.save_for_organ(&self.xdg, path) {
                        self.error_message = Some(e);
                    } else {
                        self.status_message = Some(format!("Saved current stops to {name}."));
                    }
                }
            }
        } else if let Some(Some(combo)) = self.user_memory.generals.get(slot) {
            sess.controller.apply_combination(combo);
            self.active_general_slot = Some(slot);
        } else {
            self.status_message = Some(format!(
                "Preset {} is empty — click Set, then click {} to save your current stops.",
                slot + 1,
                slot + 1
            ));
        }
    }

    pub fn step_general(&mut self, delta: isize) {
        // Prefer the recital sequencer when steps exist; otherwise step through filled Generals 1–10.
        if !self.user_memory.sequencer.is_empty() {
            self.step_sequencer(delta);
            return;
        }
        let filled: Vec<usize> = self
            .user_memory
            .generals
            .iter()
            .enumerate()
            .filter_map(|(i, c)| c.as_ref().map(|_| i))
            .collect();
        if filled.is_empty() {
            return;
        }
        let next = match self.active_general_slot {
            Some(cur) => {
                let pos = filled.iter().position(|&i| i == cur).unwrap_or(0) as isize;
                let idx = (pos + delta).rem_euclid(filled.len() as isize) as usize;
                filled[idx]
            }
            None => {
                if delta >= 0 {
                    filled[0]
                } else {
                    *filled.last().unwrap()
                }
            }
        };
        self.combination_set_mode = false;
        self.press_general(next);
    }

    pub fn step_sequencer(&mut self, delta: isize) {
        let len = self.user_memory.sequencer.len();
        if len == 0 {
            return;
        }
        let next = match self.active_sequencer_step {
            Some(cur) => (cur as isize + delta).rem_euclid(len as isize) as usize,
            None => {
                if delta >= 0 {
                    0
                } else {
                    len - 1
                }
            }
        };
        if let Some(sess) = &self.session
            && let Some(combo) = self.user_memory.sequencer.get(next)
        {
            sess.controller.apply_combination(combo);
            self.active_sequencer_step = Some(next);
            self.active_general_slot = None;
        }
    }

    pub fn set_transpose_semitones(&mut self, semitones: i8) {
        self.transpose_semitones = semitones.clamp(-12, 12);
        if let Some(sess) = &self.session {
            sess.controller
                .set_transpose_semitones(self.transpose_semitones);
        }
    }

    pub fn panic_all_notes_off(&mut self) {
        self.held_ui_notes.clear();
        if let Some(sess) = &self.session {
            sess.controller.all_notes_off();
        }
    }

    pub fn ui_note_down(&mut self, midi_note: u8) {
        if self.held_ui_notes.insert(midi_note)
            && let Some(sess) = &self.session
        {
            sess.controller
                .key_down(UI_DEVICE_ID, self.active_manual, midi_note, 100);
        }
    }

    pub fn ui_note_up(&mut self, midi_note: u8) {
        if self.held_ui_notes.remove(&midi_note)
            && let Some(sess) = &self.session
        {
            sess.controller
                .key_up(UI_DEVICE_ID, self.active_manual, midi_note);
        }
    }

    // --- Guided MIDI Assignment Sheet ---

    fn current_midi_seq(&self) -> u64 {
        self.session
            .as_ref()
            .and_then(|s| s.controller.last_midi_event())
            .map_or(0, |e| e.seq)
    }

    pub fn open_midi_sheet(&mut self, target: MidiLearnTarget, display_name: String) {
        self.midi_sheet = Some(MidiAssignSheet {
            target,
            display_name,
            mode: MidiLearnMode::Idle,
            manual_open: false,
            last_played_note: None,
            feedback: None,
        });
    }

    pub fn close_midi_sheet(&mut self) {
        let had_sweep = self
            .midi_sheet
            .as_ref()
            .is_some_and(|s| matches!(s.mode, MidiLearnMode::PedalSweep { detected: Some(_), .. }));
        self.midi_sheet = None;
        if had_sweep {
            self.save_config();
        }
    }

    pub fn start_sheet_any_key(&mut self) {
        let seq = self.current_midi_seq();
        if let Some(sheet) = self.midi_sheet.as_mut() {
            sheet.mode = MidiLearnMode::AnyKey { start_seq: seq };
            sheet.feedback = Some(format!(
                "Press any key on the keyboard you want to use for {}.",
                sheet.display_name
            ));
        }
    }

    pub fn start_sheet_key_range(&mut self) {
        let seq = self.current_midi_seq();
        if let Some(sheet) = self.midi_sheet.as_mut() {
            sheet.mode = MidiLearnMode::RangeLow { start_seq: seq };
            sheet.feedback = Some(format!(
                "Step 1 of 2 — Press the lowest key you want for {}.",
                sheet.display_name
            ));
        }
    }

    pub fn start_sheet_pedal_sweep(&mut self) {
        let seq = self.current_midi_seq();
        if let Some(sheet) = self.midi_sheet.as_mut() {
            sheet.mode = MidiLearnMode::PedalSweep {
                start_seq: seq,
                detected: None,
            };
            sheet.feedback = Some(format!(
                "Move your expression pedal smoothly from closed to open for {}.",
                sheet.display_name
            ));
        }
    }

    pub fn cancel_sheet_listening(&mut self) {
        let had_sweep = self
            .midi_sheet
            .as_ref()
            .is_some_and(|s| matches!(s.mode, MidiLearnMode::PedalSweep { detected: Some(_), .. }));
        if let Some(sheet) = self.midi_sheet.as_mut() {
            sheet.mode = MidiLearnMode::Idle;
            sheet.feedback = None;
        }
        if had_sweep {
            self.save_config();
        }
    }

    pub fn upsert_manual_binding(&mut self, binding: MidiManualBinding) {
        self.config
            .midi_manual_bindings
            .retain(|b| b.manual_id != binding.manual_id);
        self.config.midi_manual_bindings.push(binding);
        if let Some(sess) = &self.session {
            sess.controller
                .set_manual_bindings(self.config.midi_manual_bindings.clone());
        }
        self.user_memory.midi_manual_bindings = self.config.midi_manual_bindings.clone();
        if let Some(path) = &self.organ_path {
            let _ = self.user_memory.save_for_organ(&self.xdg, path);
        }
        self.save_config();
    }

    pub fn upsert_enclosure_binding(&mut self, binding: MidiEnclosureBinding) {
        self.upsert_enclosure_binding_live(binding, true);
    }

    fn upsert_enclosure_binding_live(&mut self, binding: MidiEnclosureBinding, persist: bool) {
        self.config
            .midi_enclosure_bindings
            .retain(|b| b.enclosure_id != binding.enclosure_id);
        self.config.midi_enclosure_bindings.push(binding);
        if let Some(sess) = &self.session {
            sess.controller
                .set_enclosure_bindings(self.config.midi_enclosure_bindings.clone());
        }
        if persist {
            self.user_memory.midi_enclosure_bindings = self.config.midi_enclosure_bindings.clone();
            if let Some(path) = &self.organ_path {
                let _ = self.user_memory.save_for_organ(&self.xdg, path);
            }
            self.save_config();
        }
    }

    pub fn clear_manual_binding(&mut self, manual_id: ManualId) {
        self.config
            .midi_manual_bindings
            .retain(|b| b.manual_id != manual_id);
        if let Some(sess) = &self.session {
            sess.controller
                .set_manual_bindings(self.config.midi_manual_bindings.clone());
        }
        self.save_config();
    }

    pub fn clear_enclosure_binding(&mut self, enclosure_id: EnclosureId) {
        self.config
            .midi_enclosure_bindings
            .retain(|b| b.enclosure_id != enclosure_id);
        if let Some(sess) = &self.session {
            sess.controller
                .set_enclosure_bindings(self.config.midi_enclosure_bindings.clone());
        }
        self.save_config();
    }

    pub fn toggle_midi_port(&mut self, port: &str, enable: bool) {
        if enable {
            if !self.config.midi_ports.iter().any(|p| p == port) {
                self.config.midi_ports.push(port.to_owned());
            }
            if let Some(sess) = &mut self.session {
                match sess.connect_midi_port(Some(port)) {
                    Ok(_) => {
                        self.connected_midi = sess.connected_midi_ports();
                        self.error_message = None;
                    }
                    Err(e) => self.error_message = Some(format!("Could not connect {port}: {e}")),
                }
            }
        } else {
            self.config.midi_ports.retain(|p| p != port);
            if let Some(sess) = &mut self.session {
                sess.disconnect_midi_port(port);
                self.connected_midi = sess.connected_midi_ports();
            }
        }
        self.save_config();
    }

    // --- Settings mutations (applied live + persisted to XDG config.json) ---

    pub fn set_master_gain_db(&mut self, db: f32, persist: bool) {
        self.config.master_gain_db = db.clamp(-36.0, 6.0);
        if let Some(sess) = &self.session {
            sess.controller
                .set_master_gain_db(self.config.master_gain_db);
        }
        if persist {
            self.user_memory.midi_enclosure_bindings = self.config.midi_enclosure_bindings.clone();
            if let Some(path) = &self.organ_path {
                let _ = self.user_memory.save_for_organ(&self.xdg, path);
            }
            self.save_config();
        }
    }

    pub fn set_blower_ambient_enabled(&mut self, enabled: bool) {
        self.config.blower_ambient_enabled = enabled;
        if let Some(sess) = &self.session {
            sess.controller.set_blower_ambient_enabled(enabled);
        }
        self.save_config();
    }

    pub fn set_master_eq(&mut self, params: MasterEqParams, persist: bool) {
        self.config.eq_low_db = params.low_db.clamp(-12.0, 12.0);
        self.config.eq_mid_db = params.mid_db.clamp(-12.0, 12.0);
        self.config.eq_high_db = params.high_db.clamp(-12.0, 12.0);
        if let Some(sess) = &self.session {
            sess.controller.set_master_eq(self.config.master_eq());
        }
        if persist {
            self.user_memory.midi_enclosure_bindings = self.config.midi_enclosure_bindings.clone();
            if let Some(path) = &self.organ_path {
                let _ = self.user_memory.save_for_organ(&self.xdg, path);
            }
            self.save_config();
        }
    }

    /// Drive the automatic Crescendo pedal (Walze) from `0.0` (hand registration) to `1.0` (tutti).
    pub fn set_crescendo(&mut self, value: f32) {
        let v = value.clamp(0.0, 1.0);
        let (Some(organ), Some(sess)) = (&self.organ, &self.session) else {
            self.crescendo_pos = v;
            return;
        };

        if v <= 0.01 {
            if let Some(base) = self.crescendo_base_stops.take() {
                for (sid, on) in base {
                    sess.controller.set_stop(sid, on);
                }
            }
            self.crescendo_pos = 0.0;
            return;
        }

        if self.crescendo_base_stops.is_none() {
            let base: Vec<(StopId, bool)> = organ
                .stops
                .iter()
                .filter(|st| !st.mappings.is_empty())
                .map(|st| (st.id, sess.controller.is_stop_engaged(st.id)))
                .collect();
            self.crescendo_base_stops = Some(base);
        }

        let mut ordered: Vec<(u8, StopId)> = organ
            .stops
            .iter()
            .filter(|st| !st.mappings.is_empty())
            .map(|st| {
                let l = st.name.to_ascii_lowercase();
                let tier = if l.contains("celest") || l.contains("voix") || l.contains("vox") || l.contains("dulcian") {
                    1
                } else if l.contains("gedackt") || l.contains("bourdon") || l.contains("subba") || l.contains("flöt") || l.contains("flute") || l.contains("salicion") || l.contains("gamb") {
                    2
                } else if l.contains("principal") || l.contains("prinzipal") || l.contains("praestant") || l.contains("montre") || l.contains("prestant") || l.contains("8'") {
                    3
                } else if l.contains("4'") || l.contains("octav") || l.contains("oktav") {
                    4
                } else if l.contains("2'") || l.contains("quint") || l.contains("nasard") || l.contains("terz") || l.contains("cornet") {
                    5
                } else if l.contains("mixt") || l.contains("scharf") || l.contains("cymb") || l.contains("zimb") || l.contains("plein") {
                    6
                } else if l.contains("oboe") || l.contains("fagot") || l.contains("krumm") || l.contains("tromp") || l.contains("posaun") || l.contains("clairon") || l.contains("bombard") || l.contains("bazuin") {
                    7
                } else {
                    4
                };
                (tier, st.id)
            })
            .collect();
        ordered.sort_by_key(|&(tier, sid)| (tier, sid));

        let n = ordered.len();
        let target_on = ((v * n as f32).ceil() as usize).min(n);
        let base_map: HashMap<StopId, bool> = self
            .crescendo_base_stops
            .as_ref()
            .map(|b| b.iter().copied().collect())
            .unwrap_or_default();
        for (idx, &(_, sid)) in ordered.iter().enumerate() {
            let base_on = base_map.get(&sid).copied().unwrap_or(false);
            let want = base_on || idx < target_on;
            sess.controller.set_stop(sid, want);
        }
        self.crescendo_pos = v;
    }

    pub fn set_room_preset(&mut self, preset: u8) {
        self.config.room_preset = preset.min(4);
        self.config.custom_ir_path = None;
        self.active_custom_ir_label = None;
        if let Some(sess) = &self.session {
            sess.controller.set_room_preset(self.config.room_preset);
        }
        self.save_config();
    }

    pub fn set_room_controls(&mut self, controls: RoomControls, persist: bool) {
        self.config.room_wet_level = controls.wet_level.clamp(0.0, 1.5);
        self.config.room_early_level = controls.early_level.clamp(0.0, 1.5);
        self.config.room_decay_scale = controls.decay_scale.clamp(0.4, 1.8);
        self.config.room_warmth = controls.warmth.clamp(0.0, 1.0);
        self.config.room_pre_delay_ms = controls.pre_delay_ms.clamp(0.0, 80.0);
        if let Some(sess) = &self.session {
            sess.controller.set_room_controls(self.config.room_controls());
        }
        if persist {
            self.user_memory.midi_enclosure_bindings = self.config.midi_enclosure_bindings.clone();
            if let Some(path) = &self.organ_path {
                let _ = self.user_memory.save_for_organ(&self.xdg, path);
            }
            self.save_config();
        }
    }

    pub fn set_touch_sensitivity(&mut self, amount: f32, persist: bool) {
        self.config.touch_sensitivity = amount.clamp(0.0, 1.0);
        if let Some(sess) = &self.session {
            sess.controller
                .set_touch_sensitivity(self.config.touch_sensitivity);
        }
        if persist {
            self.user_memory.midi_enclosure_bindings = self.config.midi_enclosure_bindings.clone();
            if let Some(path) = &self.organ_path {
                let _ = self.user_memory.save_for_organ(&self.xdg, path);
            }
            self.save_config();
        }
    }

    pub fn set_release_tail_scale(&mut self, scale: f32, persist: bool) {
        self.config.release_tail_scale = scale.clamp(0.15, 1.0);
        if let Some(sess) = &self.session {
            sess.controller
                .set_release_tail_scale(self.config.release_tail_scale);
        }
        if persist {
            self.user_memory.midi_enclosure_bindings = self.config.midi_enclosure_bindings.clone();
            if let Some(path) = &self.organ_path {
                let _ = self.user_memory.save_for_organ(&self.xdg, path);
            }
            self.save_config();
        }
    }

    pub fn rank_voicing(&self, rank_id: RankId) -> RankVoicingOverride {
        self.user_memory
            .rank_voicing
            .get(&rank_id)
            .copied()
            .unwrap_or_default()
    }

    pub fn set_rank_voicing(&mut self, rank_id: RankId, voicing: RankVoicingOverride, persist: bool) {
        if voicing == RankVoicingOverride::default() {
            self.user_memory.rank_voicing.remove(&rank_id);
        } else {
            self.user_memory.rank_voicing.insert(rank_id, voicing);
        }
        if let Some(sess) = &self.session {
            sess.controller.set_rank_voicing(rank_id, voicing);
        }
        if persist && let Some(path) = &self.organ_path {
            let _ = self.user_memory.save_for_organ(&self.xdg, path);
        }
    }

    pub fn pipe_voicing(&self, pipe_id: PipeId) -> PipeVoicingOverride {
        let key = format!("{}:{}", pipe_id.rank, pipe_id.index);
        self.user_memory
            .pipe_voicing
            .get(&key)
            .copied()
            .unwrap_or_default()
    }

    pub fn set_pipe_voicing(
        &mut self,
        pipe_id: PipeId,
        voicing: PipeVoicingOverride,
        persist: bool,
    ) {
        let key = format!("{}:{}", pipe_id.rank, pipe_id.index);
        if voicing == PipeVoicingOverride::default() {
            self.user_memory.pipe_voicing.remove(&key);
        } else {
            self.user_memory.pipe_voicing.insert(key, voicing);
        }
        if let Some(sess) = &self.session {
            sess.controller.set_pipe_voicing(pipe_id, voicing);
        }
        if persist && let Some(path) = &self.organ_path {
            let _ = self.user_memory.save_for_organ(&self.xdg, path);
        }
    }

    pub fn set_custom_temperament_note(&mut self, pc: usize, cents: f64, persist: bool) {
        if pc < 12 {
            self.config.custom_temperament_cents[pc] = cents.clamp(-50.0, 50.0);
            if let Some(sess) = &self.session {
                sess.controller
                    .set_custom_temperament(self.config.custom_temperament_cents);
            }
            if persist {
                self.save_config();
            }
        }
    }

    pub fn start_control_midi_learn(&mut self, action: MidiControlAction, label: String) {
        let seq = self.current_midi_seq();
        self.control_learn = Some((action, label.clone(), seq));
        self.status_message = Some(format!("Press any MIDI button or piston for {label}…"));
    }

    pub fn cancel_control_midi_learn(&mut self) {
        self.control_learn = None;
    }

    pub fn clear_control_binding(&mut self, action: MidiControlAction) {
        self.config.midi_control_bindings.retain(|b| b.action != action);
        if let Some(sess) = &self.session {
            sess.controller
                .set_control_bindings(self.config.midi_control_bindings.clone());
        }
        self.save_config();
    }

    fn poll_control_learn_event(&mut self, ev: &schwellwerk_engine::MidiEventRecord) {
        let Some((action, label, start_seq)) = self.control_learn.clone() else {
            return;
        };
        if ev.seq <= start_seq {
            return;
        }
        let trigger = match ev.kind {
            MidiEventKind::NoteOn { note, .. } => MidiTrigger::NoteOn { note },
            MidiEventKind::ControlChange { cc, value } if value >= 64 => {
                MidiTrigger::ControlChange { cc }
            }
            MidiEventKind::ProgramChange { program } => MidiTrigger::ProgramChange { program },
            _ => return,
        };
        self.control_learn = None;
        self.config.midi_control_bindings.retain(|b| b.action != action);
        self.config.midi_control_bindings.push(MidiControlBinding {
            action,
            device_name: Some(ev.device_name.clone()),
            channel: Some(ev.channel),
            trigger,
        });
        if let Some(sess) = &self.session {
            sess.controller
                .set_control_bindings(self.config.midi_control_bindings.clone());
        }
        self.save_config();
        self.status_message = Some(format!("Assigned MIDI control to {label}."));
    }

    pub fn set_custom_ir_path(&mut self, path: Option<PathBuf>) {
        self.config.custom_ir_path = path.clone();
        self.save_config();
        let Some(sess) = &self.session else {
            return;
        };
        match path {
            Some(p) if p.is_file() => match schwellwerk_formats::wav::read_wav(&p) {
                Ok(ir) if ir.num_frames() > 0 => {
                    let ch = ir.channels.max(1) as usize;
                    let n = ir.num_frames();
                    let mut ir_l = Vec::with_capacity(n);
                    let mut ir_r = Vec::with_capacity(n);
                    for i in 0..n {
                        ir_l.push(ir.samples[i * ch]);
                        ir_r.push(if ch >= 2 { ir.samples[i * ch + 1] } else { ir.samples[i * ch] });
                    }
                    sess.controller.set_custom_ir(&ir_l, &ir_r);
                    let label = p
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or("Custom IR")
                        .to_owned();
                    self.active_custom_ir_label = Some(label.clone());
                    self.status_message = Some(format!("Loaded room recording: {label}"));
                    self.error_message = None;
                }
                Ok(_) => {
                    self.error_message = Some("Selected room recording WAV is empty.".into());
                }
                Err(e) => {
                    self.error_message = Some(format!("Could not load room WAV: {e}"));
                }
            },
            _ => {
                self.active_custom_ir_label = None;
                sess.controller.set_room_preset(self.config.room_preset);
            }
        }
    }

    pub fn set_temperament(&mut self, temperament: Temperament) {
        self.config.temperament = temperament.id().into();
        if let Some(sess) = &self.session {
            sess.controller.set_temperament(temperament);
        }
        self.save_config();
    }

    pub fn set_reference_a4_hz(&mut self, hz: f64, persist: bool) {
        self.config.reference_a4_hz = hz.clamp(380.0, 480.0);
        if let Some(sess) = &self.session {
            sess.controller
                .set_reference_a4_hz(self.config.reference_a4_hz);
        }
        if persist {
            self.user_memory.midi_enclosure_bindings = self.config.midi_enclosure_bindings.clone();
            if let Some(path) = &self.organ_path {
                let _ = self.user_memory.save_for_organ(&self.xdg, path);
            }
            self.save_config();
        }
    }

    pub fn set_resampler_quality(&mut self, quality: ResamplerQuality) {
        self.config.set_resampler_quality(quality);
        if let Some(sess) = &self.session {
            sess.controller.set_resampler_quality(quality);
        }
        self.save_config();
    }

    pub fn set_audio_device(&mut self, device: Option<String>) {
        self.config.audio_device = device;
        self.save_config();
        self.apply_audio_settings_live();
    }

    pub fn set_buffer_frames(&mut self, frames: u32) {
        self.config.buffer_frames = frames;
        self.save_config();
        self.apply_audio_settings_live();
    }

    /// Hot-swap the live audio output device or buffer size in <15 ms without reloading samples.
    pub fn apply_audio_settings_live(&mut self) {
        let Some(old_sess) = self.session.take() else {
            return;
        };
        match old_sess.reconfigure_audio(
            self.config.audio_device.as_deref(),
            Some(self.config.buffer_frames),
        ) {
            Ok(new_sess) => {
                self.connected_midi = new_sess.connected_midi_ports();
                self.session = Some(new_sess);
                self.audio_needs_apply = false;
                self.error_message = None;
                self.status_message = Some("Audio settings updated.".into());
            }
            Err(e) => {
                self.audio_needs_apply = true;
                self.error_message = Some(format!("Audio switch failed: {e}"));
            }
        }
    }

    pub fn set_auto_load_last_organ(&mut self, enabled: bool) {
        self.config.auto_load_last_organ = enabled;
        self.save_config();
    }

    pub fn toggle_favorite_organ(&mut self, index: usize) {
        if let Some(entry) = self.config.library.get_mut(index) {
            entry.favorite = !entry.favorite;
            self.save_config();
        }
    }

    pub fn move_library_entry(&mut self, index: usize, delta: isize) {
        let len = self.config.library.len();
        let target = (index as isize + delta).clamp(0, len.saturating_sub(1) as isize) as usize;
        if index < len && target != index {
            self.config.move_library_entry(index, target);
            self.save_config();
        }
    }

    pub fn remove_library_entry(&mut self, index: usize) {
        if index < self.config.library.len() {
            self.config.remove_library_entry(index);
            self.save_config();
        }
    }

    /// Start or stop live 24-bit stereo WAV audio recording.
    pub fn toggle_recording(&mut self) {
        let Some(sess) = &self.session else {
            return;
        };
        if sess.controller.is_recording() {
            match sess.controller.stop_recording() {
                Ok((path, secs)) => {
                    self.is_recording = false;
                    self.recorded_secs = 0.0;
                    self.status_message = Some(format!(
                        "Saved {:.1} s recording to {}",
                        secs,
                        path.display()
                    ));
                }
                Err(e) => self.error_message = Some(e),
            }
        } else {
            let rec_dir = self.xdg.data_dir.join("recordings");
            let organ_slug = self
                .organ
                .as_ref()
                .map(|o| {
                    o.metadata
                        .name
                        .chars()
                        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
                        .take(24)
                        .collect::<String>()
                })
                .unwrap_or_else(|| "organ".into());
            let ts = crate::config::now_epoch_secs();
            let path = rec_dir.join(format!("{organ_slug}-{ts}.wav"));
            match sess.controller.start_recording(path) {
                Ok(()) => {
                    self.is_recording = true;
                    self.recorded_secs = 0.0;
                    self.status_message = Some("Recording 24-bit WAV…".into());
                }
                Err(e) => self.error_message = Some(e),
            }
        }
    }

    pub fn load_and_play_midi(&mut self, path: PathBuf) {
        self.stop_midi_playback();
        match parse_midi_file(&path) {
            Ok(song) => {
                let label = song.name.clone();
                self.midi_song = Some(song);
                self.midi_event_cursor = 0;
                self.midi_play_start_secs = self.now_secs;
                self.midi_playing = true;
                self.status_message = Some(format!("Playing MIDI: {label}"));
                self.error_message = None;
            }
            Err(e) => self.error_message = Some(format!("Could not open MIDI file: {e}")),
        }
    }

    pub fn stop_midi_playback(&mut self) {
        if self.midi_playing {
            self.midi_playing = false;
            if let Some(sess) = &self.session {
                sess.controller.device_disconnected(MIDI_PLAYER_DEVICE_ID);
            }
            self.status_message = Some("MIDI playback stopped.".into());
        }
    }
}

enum LoadError {
    Cancelled,
    Failed(String),
}

fn decode_panel_images(
    organ: &OrganDefinition,
    progress: &LoadProgress,
) -> Result<HashMap<PathBuf, (u32, u32, Vec<u8>)>, LoadError> {
    let mut paths: Vec<PathBuf> = Vec::new();
    let mut seen: HashSet<PathBuf> = HashSet::new();
    for panel in &organ.panels {
        for bg in &panel.backgrounds {
            if seen.insert(bg.path.clone()) {
                paths.push(bg.path.clone());
            }
        }
        for ctrl in &panel.controls {
            for p in ctrl
                .image_off
                .iter()
                .chain(ctrl.image_on.iter())
                .chain(ctrl.stage_images.iter())
            {
                if seen.insert(p.clone()) {
                    paths.push(p.clone());
                }
            }
        }
    }
    if paths.is_empty() {
        return Ok(HashMap::new());
    }
    progress.begin_phase(
        LoadStage::PreparingConsole,
        "Preparing console…",
        paths.len(),
        0.84,
        0.96,
    );
    let workers = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4)
        .clamp(1, 8)
        .min(paths.len());
    let out = std::sync::Mutex::new(HashMap::with_capacity(paths.len()));
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..workers {
            let paths_ref = &paths;
            let out_ref = &out;
            let next_ref = &next;
            scope.spawn(move || {
                let mut local = Vec::new();
                loop {
                    if progress.is_cancelled() {
                        return;
                    }
                    let i = next_ref.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if i >= paths_ref.len() {
                        break;
                    }
                    let path = &paths_ref[i];
                    if let Ok(img) = image::open(path) {
                        let rgba = img.to_rgba8();
                        let (w, h) = rgba.dimensions();
                        local.push((path.clone(), (w, h, rgba.into_raw())));
                    }
                    progress.advance_units(1, "images", 0, None);
                }
                if !local.is_empty()
                    && let Ok(mut g) = out_ref.lock()
                {
                    for (k, v) in local {
                        g.insert(k, v);
                    }
                }
            });
        }
    });
    if progress.is_cancelled() {
        return Err(LoadError::Cancelled);
    }
    progress.finish_phase();
    Ok(out.into_inner().unwrap_or_default())
}

fn load_organ_worker(
    path: &Path,
    cfg: &AppConfig,
    progress: &LoadProgress,
) -> Result<LoadedOrganResult, LoadError> {
    let t0 = Instant::now();
    let (organ, report) =
        import_organ(path).map_err(|e| LoadError::Failed(format!("Could not open organ: {e}")))?;
    if progress.is_cancelled() {
        return Err(LoadError::Cancelled);
    }

    let mut bank = SampleBank::with_policy(LoadPolicy::HybridStream {
        attack_preload_ms: 400,
        release_preload_ms: 300,
    });
    bank.load_all_ranks_with_progress(&organ, Some(progress))
        .map_err(|e| match e {
            SampleBankError::Cancelled => LoadError::Cancelled,
            other => LoadError::Failed(format!("Could not load pipe audio: {other}")),
        })?;
    if progress.is_cancelled() {
        return Err(LoadError::Cancelled);
    }

    let panel_images = decode_panel_images(&organ, progress)?;

    if cfg.spectral_sustain_enabled {
        progress.begin_phase(LoadStage::PreparingAudio, "Preparing audio…", 1, 0.96, 0.98);
        let _ = bank.analyze_flue_spectral_sustains(&organ);
        if progress.is_cancelled() {
            return Err(LoadError::Cancelled);
        }
        progress.finish_phase();
    }

    progress.begin_phase(LoadStage::StartingAudio, "Starting audio…", 1, 0.98, 0.99);
    let resident_mb = bank.resident_bytes() as f64 / (1024.0 * 1024.0);
    let full_equiv_mb = bank.full_equivalent_bytes() as f64 / (1024.0 * 1024.0);

    let mut engine = OrganEngine::new(
        organ.clone(),
        bank,
        EngineConfig {
            sample_rate: 48_000,
            stream_slots: 256,
            sync_streaming: false,
            resampler_quality: cfg.resampler_quality_enum(),
            enable_wind_model: cfg.wind_enabled,
            allow_wet_wind_pitch_mod: cfg.allow_wet_wind_pitch_mod,
            enable_pipe_coupling: cfg.pipe_coupling_enabled,
            enable_blower_ambient: cfg.blower_ambient_enabled,
            enable_key_action_noise: cfg.key_action_noise_enabled,
            enable_wet_direct_diffuse: cfg.wet_direct_diffuse_enabled,
            enable_spectral_sustain: cfg.spectral_sustain_enabled,
            wind_strength: cfg.wind_strength,
            enable_room_engine: cfg.room_preset != 0,
            temperament: cfg.temperament_enum(),
            custom_temperament_cents: cfg.custom_temperament_cents,
            reference_a4_hz: cfg.reference_a4_hz,
            organ_base_a4_hz: organ.metadata.base_pitch_hz,
            master_gain_db: cfg.master_gain_db,
            natural_variation: cfg.natural_variation,
            touch_sensitivity: cfg.touch_sensitivity,
            temperature_delta_c: cfg.temperature_delta_c,
            release_tail_scale: cfg.release_tail_scale,
            stereo_width: cfg.stereo_width,
            ..Default::default()
        },
    );

    engine.select_room_preset(cfg.room_preset);
    engine.set_room_controls(cfg.room_controls());
    engine.set_master_eq(cfg.master_eq());

    let mut custom_ir_loaded = None;
    if let Some(ir_path) = &cfg.custom_ir_path
        && ir_path.is_file()
        && let Ok(wav) = read_wav(ir_path)
        && wav.num_frames() > 0
    {
        let ch = wav.channels.max(1) as usize;
        let frames = wav.num_frames().min(48_000 * 8);
        let mut ir_l = Vec::with_capacity(frames);
        let mut ir_r = Vec::with_capacity(frames);
        for f in 0..frames {
            let l = wav.samples[f * ch];
            let r = if ch >= 2 { wav.samples[f * ch + 1] } else { l };
            ir_l.push(l);
            ir_r.push(r);
        }
        engine.set_custom_ir(&ir_l, &ir_r);
        custom_ir_loaded = ir_path
            .file_name()
            .and_then(|s| s.to_str())
            .map(|s| s.to_owned());
    }

    let any_engaged = organ
        .stops
        .iter()
        .any(|s| s.kind == schwellwerk_core::StopKind::Musical && s.default_engaged);
    if !any_engaged
        && let Some(stop) = organ.stops.iter().find(|s| {
            let l = s.name.to_lowercase();
            s.kind == schwellwerk_core::StopKind::Musical
                && s.manual_id == 1
                && !s.mappings.is_empty()
                && (l.contains("principal") || l.contains("prinzipal") || l.contains("fl"))
        })
    {
        engine.set_stop(stop.id, true);
    }

    Ok(LoadedOrganResult {
        path: path.to_path_buf(),
        organ,
        report,
        engine,
        load_secs: t0.elapsed().as_secs_f64(),
        resident_mb,
        full_equiv_mb,
        custom_ir_loaded,
        panel_images,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn midi_note_and_binding_formatting_are_human_friendly() {
        assert_eq!(format_midi_note(36), "C2");
        assert_eq!(format_midi_note(60), "C4");
        assert_eq!(format_midi_note(69), "A4");

        let full = MidiManualBinding {
            manual_id: 1,
            device_name: Some("Keystation 61".into()),
            channel: Some(0),
            ..Default::default()
        };
        assert_eq!(format_manual_binding(&full), "Keystation 61 · Full keyboard");

        let split = MidiManualBinding {
            manual_id: 0,
            device_name: Some("Yamaha P-125".into()),
            channel: Some(0),
            low_note: 36,
            high_note: 59,
            transpose: 0,
        };
        assert_eq!(format_manual_binding(&split), "Yamaha P-125 · C2 – B3");
    }
}
