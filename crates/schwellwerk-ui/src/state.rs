//! Application state for the Schwellwerk Rune standalone app.
//!
//! Coordinates XDG config persistence, the dockable panels-as-tabs workspace,
//! background hybrid organ loading, and lock-free communication with the
//! real-time audio/MIDI session.

use crate::config::{AppConfig, XdgPaths};
use crate::workspace::{Tab, Workspace};
use rune::{TextEdit, Tx};
use rune_kit::SelectState;
use schwellwerk_core::{
    CouplerId, EnclosureId, ManualId, OrganDefinition, StopId, TremulantId,
};
use schwellwerk_dsp::resampler::ResamplerQuality;
use schwellwerk_dsp::spatial::RoomPreset;
use schwellwerk_dsp::temperament::Temperament;
use schwellwerk_engine::{
    EngineConfig, EngineTelemetry, LiveAudioSession, LoadPolicy, OrganEngine, SampleBank,
    list_audio_output_devices, list_midi_input_ports,
};
use schwellwerk_formats::{ImportReport, import_organ, wav::read_wav};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::time::Instant;

pub const UI_DEVICE_ID: u32 = 1;

pub struct LoadedOrganResult {
    pub path: PathBuf,
    pub organ: OrganDefinition,
    pub report: ImportReport,
    pub engine: OrganEngine,
    pub load_secs: f64,
    pub resident_mb: f64,
    pub full_equiv_mb: f64,
    pub custom_ir_loaded: Option<String>,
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

    // Loaded organ + live real-time audio/MIDI session
    pub organ_path: Option<PathBuf>,
    pub organ: Option<OrganDefinition>,
    pub import_report: Option<ImportReport>,
    pub session: Option<LiveAudioSession>,
    pub load_secs: f64,
    pub resident_mb: f64,
    pub full_equiv_mb: f64,
    pub active_custom_ir_label: Option<String>,

    // Async loading status
    pub loading_label: Option<String>,
    load_rx: Option<Receiver<Result<LoadedOrganResult, String>>>,
    pub status_message: Option<String>,
    pub error_message: Option<String>,

    // Detected audio/MIDI endpoints
    pub audio_devices: Vec<String>,
    pub midi_ports: Vec<String>,
    pub connected_midi: Vec<String>,

    // Interactive console state
    pub active_manual: ManualId,
    pub keyboard_octave: i8,
    pub held_ui_notes: HashSet<u8>,
    pub perspective_gains: [f32; 8],
    pub telemetry: EngineTelemetry,
    pub last_telemetry_poll: f64,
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
            organ_path: None,
            organ: None,
            import_report: None,
            session: None,
            load_secs: 0.0,
            resident_mb: 0.0,
            full_equiv_mb: 0.0,
            active_custom_ir_label: None,
            loading_label: None,
            load_rx: None,
            status_message: None,
            error_message: None,
            audio_devices: Vec::new(),
            midi_ports: Vec::new(),
            connected_midi: Vec::new(),
            active_manual: 1,
            keyboard_octave: 4,
            held_ui_notes: HashSet::new(),
            perspective_gains: [1.0; 8],
            telemetry: EngineTelemetry::default(),
            last_telemetry_poll: 0.0,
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

    pub fn refresh_devices(&mut self) {
        self.audio_devices = list_audio_output_devices();
        self.midi_ports = list_midi_input_ports();
        if let Some(sess) = &self.session {
            self.connected_midi = sess.connected_midi_ports();
        }
    }

    pub fn rescan_library(&mut self) {
        let added = self.config.scan_organs();
        self.save_config();
        self.status_message = Some(if added == 0 {
            format!("Library up to date ({} organs).", self.config.library.len())
        } else {
            format!("Found {added} new organ(s) ({} total).", self.config.library.len())
        });
    }

    pub fn add_search_dir(&mut self, dir: PathBuf) {
        if self.config.add_search_dir(dir.clone()) {
            self.save_config();
            self.status_message = Some(format!(
                "Added organ folder {} ({} organs in library).",
                crate::style::shorten_home(&dir),
                self.config.library.len()
            ));
        }
    }

    pub fn remove_search_dir(&mut self, idx: usize) {
        self.config.remove_search_dir(idx);
        self.save_config();
    }

    /// Begin asynchronous hybrid loading of a Hauptwerk XML organ on a worker thread.
    pub fn start_load_organ(&mut self, path: PathBuf) {
        if self.loading_label.is_some() {
            return;
        }
        self.session = None;
        self.held_ui_notes.clear();
        self.error_message = None;
        self.status_message = None;
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("organ")
            .to_owned();
        self.loading_label = Some(format!("Loading {name} (hybrid disk streaming)..."));

        let cfg = self.config.clone();
        let waker = self.waker.clone();

        let (tx, rx) = mpsc::channel();
        self.load_rx = Some(rx);

        std::thread::Builder::new()
            .name("schwellwerk-loader".into())
            .spawn(move || {
                let res = load_organ_worker(&path, &cfg);
                let _ = tx.send(res);
                if let Some(w) = waker {
                    w();
                }
            })
            .ok();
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
        self.held_ui_notes.clear();
        self.active_custom_ir_label = None;
        self.ws.close_organ_tabs();
        self.status_message = Some("Organ closed.".into());
    }

    /// Poll background load completions & 30 Hz live engine telemetry updates.
    pub fn poll(&mut self, now: f64) -> bool {
        let mut changed = false;

        if let Some(path) = self.open_at_start.take() {
            self.start_load_organ(path);
            changed = true;
        }

        if let Some(rx) = &self.load_rx
            && let Ok(result) = rx.try_recv()
        {
            self.load_rx = None;
            self.loading_label = None;
            match result {
                Ok(loaded) => {
                    match LiveAudioSession::start(
                        loaded.engine,
                        self.config.audio_device.as_deref(),
                        Some(self.config.buffer_frames),
                    ) {
                        Ok(mut session) => {
                            // Auto-connect saved MIDI ports, or first available if none saved.
                            if !self.config.midi_ports.is_empty() {
                                for port in &self.config.midi_ports {
                                    let _ = session.connect_midi_port(Some(port));
                                }
                            } else {
                                let _ = session.connect_midi_port(None);
                            }
                            self.connected_midi = session.connected_midi_ports();
                            self.active_manual = loaded
                                .organ
                                .manuals
                                .iter()
                                .find(|m| m.id != 0)
                                .or_else(|| loaded.organ.manuals.first())
                                .map(|m| m.id)
                                .unwrap_or(1);

                            self.config.touch_organ(
                                &loaded.path,
                                &loaded.organ.metadata.name,
                                &loaded.organ.metadata.builder,
                            );
                            self.save_config();

                            self.organ_path = Some(loaded.path);
                            self.load_secs = loaded.load_secs;
                            self.resident_mb = loaded.resident_mb;
                            self.full_equiv_mb = loaded.full_equiv_mb;
                            self.active_custom_ir_label = loaded.custom_ir_loaded;
                            self.status_message = Some(format!(
                                "Loaded {} in {:.2} s ({:.0} MB RAM vs {:.0} MB full PCM) on {}",
                                loaded.organ.metadata.name,
                                loaded.load_secs,
                                loaded.resident_mb,
                                loaded.full_equiv_mb,
                                session.device_name
                            ));
                            self.import_report = Some(loaded.report);
                            self.organ = Some(loaded.organ);
                            self.session = Some(session);
                            self.ws.open(Tab::Console);
                        }
                        Err(e) => {
                            self.error_message = Some(format!("Audio stream failed: {e}"));
                        }
                    }
                }
                Err(e) => {
                    self.error_message = Some(e);
                }
            }
            changed = true;
        }

        if let Some(sess) = &self.session
            && now - self.last_telemetry_poll >= 0.033
        {
            self.telemetry = sess.controller.telemetry();
            self.last_telemetry_poll = now;
            changed = true;
        }

        changed
    }

    // --- Console controls ---

    pub fn toggle_stop(&mut self, stop: StopId) {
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
            self.perspective_gains[layer as usize] = gain.clamp(0.0, 2.0);
            if let Some(sess) = &self.session {
                sess.controller.set_perspective_gain(layer, gain);
            }
        }
    }

    pub fn recall_combination(&mut self, combo_id: u32) {
        if let Some(sess) = &self.session {
            sess.controller.recall_combination(combo_id);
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

    // --- Settings mutations (applied live + persisted to XDG config.json) ---

    pub fn set_master_gain_db(&mut self, db: f32, persist: bool) {
        self.config.master_gain_db = db.clamp(-36.0, 6.0);
        if let Some(sess) = &self.session {
            sess.controller.set_master_gain_db(self.config.master_gain_db);
        }
        if persist {
            self.save_config();
        }
    }

    pub fn set_wind_enabled(&mut self, enabled: bool) {
        self.config.wind_enabled = enabled;
        if let Some(sess) = &self.session {
            sess.controller.set_wind_enabled(enabled);
        }
        self.save_config();
    }

    pub fn set_room_preset(&mut self, preset: u8) {
        self.config.room_preset = preset.min(2);
        self.config.custom_ir_path = None;
        self.active_custom_ir_label = None;
        if let Some(sess) = &self.session {
            sess.controller.set_room_preset(self.config.room_preset);
        }
        self.save_config();
    }

    pub fn set_custom_ir_path(&mut self, path: Option<PathBuf>) {
        self.config.custom_ir_path = path;
        self.save_config();
        if self.organ_path.is_some() {
            self.status_message = Some(
                "Custom impulse response saved — reload the organ to engage the new IR.".into(),
            );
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
        if self.organ_path.is_some() {
            self.status_message =
                Some("Audio device updated — reload organ to switch output stream.".into());
        }
    }

    pub fn set_buffer_frames(&mut self, frames: u32) {
        self.config.buffer_frames = frames;
        self.save_config();
        if self.organ_path.is_some() {
            self.status_message =
                Some("Buffer size updated — reload organ to apply to audio callback.".into());
        }
    }

    pub fn set_auto_load_last_organ(&mut self, enabled: bool) {
        self.config.auto_load_last_organ = enabled;
        self.save_config();
    }

    pub fn connect_midi(&mut self, port: Option<&str>) {
        if let Some(p) = port
            && !self.config.midi_ports.iter().any(|x| x == p)
        {
            self.config.midi_ports.push(p.to_owned());
            self.save_config();
        }
        if let Some(sess) = &mut self.session {
            match sess.connect_midi_port(port) {
                Ok(_) => {
                    self.connected_midi = sess.connected_midi_ports();
                    self.error_message = None;
                }
                Err(e) => self.error_message = Some(e.to_string()),
            }
        }
    }

    pub fn disconnect_all_midi(&mut self) {
        self.config.midi_ports.clear();
        self.save_config();
        if let Some(sess) = &mut self.session {
            sess.disconnect_all_midi();
            self.connected_midi.clear();
        }
    }
}

fn load_organ_worker(path: &Path, cfg: &AppConfig) -> Result<LoadedOrganResult, String> {
    let t0 = Instant::now();
    let (organ, report) = import_organ(path).map_err(|e| format!("Organ import error: {e}"))?;

    let mut bank = SampleBank::with_policy(LoadPolicy::HybridStream {
        attack_preload_ms: 400,
        release_preload_ms: 300,
    });
    bank.load_all_ranks(&organ)
        .map_err(|e| format!("Sample load error: {e}"))?;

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
            enable_room_engine: cfg.room_preset != 0,
            temperament: cfg.temperament_enum(),
            reference_a4_hz: cfg.reference_a4_hz,
            master_gain_db: cfg.master_gain_db,
            ..Default::default()
        },
    );

    match cfg.room_preset {
        1 => engine.set_room_preset(RoomPreset::st_jakobus_ilmenau()),
        2 => engine.set_room_preset(RoomPreset::romantic_cathedral()),
        _ => {}
    }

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

    // Engage one musical Principal/Flute stop by default if none are engaged in XML so
    // the user hears sound immediately on the first keypress.
    let any_engaged = organ.stops.iter().any(|s| s.default_engaged);
    if !any_engaged
        && let Some(stop) = organ.stops.iter().find(|s| {
            let l = s.name.to_lowercase();
            s.manual_id == 1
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
    })
}
