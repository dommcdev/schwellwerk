//! Application state for the Schwellwerk Rune standalone app.
//!
//! All heavy work (ODF parsing, hybrid WAV prefix loading) runs on a dedicated
//! background thread and hands the constructed `LiveAudioSession` to the UI via
//! an `mpsc` channel. The UI communicates with the audio thread exclusively via
//! `OrganController`'s lock-free `rtrb` command queue and atomic telemetry.

use schwellwerk_core::{CouplerId, EnclosureId, ManualId, OrganDefinition, StopId};
use schwellwerk_engine::{
    EngineConfig, EngineTelemetry, LiveAudioSession, LoadPolicy, OrganEngine, SampleBank,
    list_audio_output_devices, list_midi_input_ports,
};
use schwellwerk_formats::import_organ;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::time::Instant;

pub const UI_DEVICE_ID: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveTab {
    Console,
    Setup,
}

pub struct LoadedOrganResult {
    pub path: PathBuf,
    pub organ: OrganDefinition,
    pub engine: OrganEngine,
    pub load_secs: f64,
    pub resident_mb: f64,
    pub full_equiv_mb: f64,
    pub warning_count: usize,
}

pub struct AppState {
    pub tab: ActiveTab,
    pub waker: Option<rune::Waker>,
    pub open_at_start: Option<PathBuf>,

    // Loaded organ + live real-time audio/MIDI session
    pub organ_path: Option<PathBuf>,
    pub organ: Option<OrganDefinition>,
    pub session: Option<LiveAudioSession>,
    pub load_secs: f64,
    pub resident_mb: f64,
    pub full_equiv_mb: f64,
    pub warning_count: usize,

    // Async loading status
    pub loading_label: Option<String>,
    load_rx: Option<Receiver<Result<LoadedOrganResult, String>>>,
    pub status_message: Option<String>,
    pub error_message: Option<String>,

    // Live audio/MIDI configuration
    pub audio_devices: Vec<String>,
    pub selected_audio_device: Option<String>,
    pub buffer_frames: u32,
    pub midi_ports: Vec<String>,
    pub connected_midi: Vec<String>,

    // Interactive console state mirrors (kept in sync with OrganController)
    pub active_manual: ManualId,
    pub keyboard_octave: i8,
    pub held_ui_notes: HashSet<u8>,
    pub master_gain_db: f32,
    pub wind_enabled: bool,
    pub room_enabled: bool,
    pub perspective_gains: [f32; 8],
    pub telemetry: EngineTelemetry,
    pub last_telemetry_poll: f64,

    // Detected local .organ files for one-click loading
    pub discovered_organs: Vec<PathBuf>,
}

impl AppState {
    pub fn new(open_at_start: Option<PathBuf>) -> Self {
        let mut s = Self {
            tab: ActiveTab::Console,
            waker: None,
            open_at_start,
            organ_path: None,
            organ: None,
            session: None,
            load_secs: 0.0,
            resident_mb: 0.0,
            full_equiv_mb: 0.0,
            warning_count: 0,
            loading_label: None,
            load_rx: None,
            status_message: None,
            error_message: None,
            audio_devices: Vec::new(),
            selected_audio_device: None,
            buffer_frames: 128,
            midi_ports: Vec::new(),
            connected_midi: Vec::new(),
            active_manual: 1,
            keyboard_octave: 4,
            held_ui_notes: HashSet::new(),
            master_gain_db: -3.0,
            wind_enabled: true,
            room_enabled: false,
            perspective_gains: [1.0; 8],
            telemetry: EngineTelemetry::default(),
            last_telemetry_poll: 0.0,
            discovered_organs: discover_local_organs(),
        };
        s.refresh_devices();
        s
    }

    pub fn refresh_devices(&mut self) {
        self.audio_devices = list_audio_output_devices();
        self.midi_ports = list_midi_input_ports();
        if let Some(sess) = &self.session {
            self.connected_midi = sess.connected_midi_ports();
        }
    }

    /// Begin asynchronous hybrid loading of a `.organ` file on a background thread.
    pub fn start_load_organ(&mut self, path: PathBuf) {
        if self.loading_label.is_some() {
            return;
        }
        // Stop existing session before loading new organ to free RAM immediately.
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

        let master_gain_db = self.master_gain_db;
        let wind_enabled = self.wind_enabled;
        let room_enabled = self.room_enabled;
        let waker = self.waker.clone();

        let (tx, rx) = mpsc::channel();
        self.load_rx = Some(rx);

        std::thread::Builder::new()
            .name("schwellwerk-loader".into())
            .spawn(move || {
                let res = load_organ_worker(&path, master_gain_db, wind_enabled, room_enabled);
                let _ = tx.send(res);
                if let Some(w) = waker {
                    w();
                }
            })
            .ok();
    }

    /// Poll background load completions & 30 Hz telemetry updates.
    pub fn poll(&mut self, now: f64) -> bool {
        let mut changed = false;

        if let Some(path) = self.open_at_start.take() {
            self.start_load_organ(path);
            changed = true;
        }

        if let Some(rx) = &self.load_rx {
            if let Ok(result) = rx.try_recv() {
                self.load_rx = None;
                self.loading_label = None;
                match result {
                    Ok(loaded) => {
                        match LiveAudioSession::start(
                            loaded.engine,
                            self.selected_audio_device.as_deref(),
                            Some(self.buffer_frames),
                        ) {
                            Ok(mut session) => {
                                if let Ok(ports) = session.connect_midi_port(None) {
                                    self.connected_midi = ports;
                                }
                                self.active_manual = loaded
                                    .organ
                                    .manuals
                                    .iter()
                                    .find(|m| m.id != 0)
                                    .or_else(|| loaded.organ.manuals.first())
                                    .map(|m| m.id)
                                    .unwrap_or(1);
                                self.organ_path = Some(loaded.path);
                                self.load_secs = loaded.load_secs;
                                self.resident_mb = loaded.resident_mb;
                                self.full_equiv_mb = loaded.full_equiv_mb;
                                self.warning_count = loaded.warning_count;
                                self.status_message = Some(format!(
                                    "Loaded {} in {:.2} s ({:.0} MB RAM vs {:.0} MB full PCM) on {}",
                                    loaded.organ.metadata.name,
                                    loaded.load_secs,
                                    loaded.resident_mb,
                                    loaded.full_equiv_mb,
                                    session.device_name
                                ));
                                self.organ = Some(loaded.organ);
                                self.session = Some(session);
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

    pub fn set_master_gain_db(&mut self, db: f32) {
        self.master_gain_db = db.clamp(-36.0, 6.0);
        if let Some(sess) = &self.session {
            sess.controller.set_master_gain_db(self.master_gain_db);
        }
    }

    pub fn toggle_wind(&mut self) {
        self.wind_enabled = !self.wind_enabled;
        if let Some(sess) = &self.session {
            sess.controller.set_wind_enabled(self.wind_enabled);
        }
    }

    pub fn toggle_room(&mut self) {
        self.room_enabled = !self.room_enabled;
        if let Some(sess) = &self.session {
            sess.controller.set_room_enabled(self.room_enabled);
        }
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

    pub fn connect_midi(&mut self, port: Option<&str>) {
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
        if let Some(sess) = &mut self.session {
            sess.disconnect_all_midi();
            self.connected_midi.clear();
        }
    }
}

fn load_organ_worker(
    path: &Path,
    master_gain_db: f32,
    wind_enabled: bool,
    room_enabled: bool,
) -> Result<LoadedOrganResult, String> {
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
            enable_wind_model: wind_enabled,
            enable_room_engine: room_enabled,
            master_gain_db,
            ..Default::default()
        },
    );

    // Engage one musical Principal/Flute stop by default if none are engaged in ODF so
    // the user hears sound immediately on the very first keypress!
    let any_engaged = organ.stops.iter().any(|s| s.default_engaged);
    if !any_engaged {
        if let Some(stop) = organ.stops.iter().find(|s| {
            let l = s.name.to_lowercase();
            s.manual_id == 1
                && !s.mappings.is_empty()
                && (l.contains("principal") || l.contains("prinzipal") || l.contains("fl"))
        }) {
            engine.set_stop(stop.id, true);
        }
    }

    Ok(LoadedOrganResult {
        path: path.to_path_buf(),
        organ,
        engine,
        load_secs: t0.elapsed().as_secs_f64(),
        resident_mb,
        full_equiv_mb,
        warning_count: report.warnings.len(),
    })
}

fn discover_local_organs() -> Vec<PathBuf> {
    let mut found = Vec::new();
    let Ok(home) = std::env::var("HOME") else {
        return found;
    };
    let roots = [
        PathBuf::from(&home).join("programs/GrandOrgue/Organs/Hauptwerk"),
        PathBuf::from(&home).join("Hauptwerk"),
        PathBuf::from(&home).join("OrganDefinitions"),
    ];
    for root in roots {
        collect_hw_xmls(&root, 4, &mut found);
    }
    found.sort();
    found
}

fn collect_hw_xmls(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if depth == 0 || !dir.is_dir() {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            collect_hw_xmls(&p, depth - 1, out);
        } else if let Some(ext) = p.extension().and_then(|x| x.to_str()) {
            let l = ext.to_ascii_lowercase();
            if l == "organ_hauptwerk_xml" || l == "customorgan_hauptwerk_xml" {
                out.push(p);
            }
        }
    }
}
