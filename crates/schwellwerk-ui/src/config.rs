//! XDG Base Directory configuration, organ library persistence, and organ folder discovery.
//!
//! Follows the XDG Base Directory Specification:
//! - Config: `$XDG_CONFIG_HOME/schwellwerk/config.json` (default `~/.config/schwellwerk/config.json`)
//! - Data:   `$XDG_DATA_HOME/schwellwerk/organs/` and `ir/` (default `~/.local/share/schwellwerk/...`)
//! - Cache:  `$XDG_CACHE_HOME/schwellwerk/` (default `~/.cache/schwellwerk/`)

use schwellwerk_core::{CombinationDefinition, PipeVoicingOverride, RankVoicingOverride};
use schwellwerk_dsp::eq::MasterEqParams;
use schwellwerk_dsp::resampler::ResamplerQuality;
use schwellwerk_dsp::spatial::RoomControls;
use schwellwerk_dsp::temperament::Temperament;
use schwellwerk_engine::{MidiControlBinding, MidiEnclosureBinding, MidiManualBinding};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const APP_DIR: &str = "schwellwerk";

/// Resolved XDG directories for Schwellwerk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XdgPaths {
    pub config_dir: PathBuf,
    pub data_dir: PathBuf,
    pub cache_dir: PathBuf,
}

impl XdgPaths {
    /// Resolve XDG directories from the current process environment.
    pub fn resolve() -> Self {
        let home = std::env::var_os("HOME").map(PathBuf::from);
        let xdg_config = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from);
        let xdg_data = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from);
        let xdg_cache = std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from);
        Self::from_env(home, xdg_config, xdg_data, xdg_cache)
    }

    /// Deterministic XDG resolution (unit-testable without mutating process env).
    pub fn from_env(
        home: Option<PathBuf>,
        xdg_config: Option<PathBuf>,
        xdg_data: Option<PathBuf>,
        xdg_cache: Option<PathBuf>,
    ) -> Self {
        let home = home.unwrap_or_else(|| PathBuf::from("."));
        let resolve_one = |xdg: Option<PathBuf>, fallback_rel: &str| -> PathBuf {
            match xdg {
                Some(p) if !p.as_os_str().is_empty() && p.is_absolute() => p.join(APP_DIR),
                _ => home.join(fallback_rel).join(APP_DIR),
            }
        };
        Self {
            config_dir: resolve_one(xdg_config, ".config"),
            data_dir: resolve_one(xdg_data, ".local/share"),
            cache_dir: resolve_one(xdg_cache, ".cache"),
        }
    }

    pub fn config_file(&self) -> PathBuf {
        self.config_dir.join("config.json")
    }

    pub fn organs_dir(&self) -> PathBuf {
        self.data_dir.join("organs")
    }

    pub fn ir_dir(&self) -> PathBuf {
        self.data_dir.join("ir")
    }

    pub fn registrations_dir(&self) -> PathBuf {
        self.data_dir.join("registrations")
    }

    pub fn ensure_dirs(&self) -> Result<(), String> {
        for dir in [
            &self.config_dir,
            &self.data_dir,
            &self.organs_dir(),
            &self.ir_dir(),
            &self.registrations_dir(),
            &self.cache_dir,
        ] {
            std::fs::create_dir_all(dir)
                .map_err(|e| format!("failed to create {}: {e}", dir.display()))?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct OrganLibraryEntry {
    pub name: String,
    pub builder: String,
    pub path: PathBuf,
    pub last_used_epoch: i64,
    pub favorite: bool,
}

impl Default for OrganLibraryEntry {
    fn default() -> Self {
        Self {
            name: String::new(),
            builder: String::new(),
            path: PathBuf::new(),
            last_used_epoch: 0,
            favorite: false,
        }
    }
}

impl OrganLibraryEntry {
    pub fn exists(&self) -> bool {
        self.path.is_file()
    }

    pub fn display_name(&self) -> String {
        if !self.name.trim().is_empty() {
            return self.name.clone();
        }
        self.path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Untitled organ")
            .to_owned()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub audio_device: Option<String>,
    pub buffer_frames: u32,
    pub master_gain_db: f32,
    pub resampler_quality: String,
    pub midi_ports: Vec<String>,
    pub midi_manual_bindings: Vec<MidiManualBinding>,
    pub midi_enclosure_bindings: Vec<MidiEnclosureBinding>,
    pub midi_control_bindings: Vec<MidiControlBinding>,
    pub wind_enabled: bool,
    pub wind_strength: f32,
    pub allow_wet_wind_pitch_mod: bool,
    pub pipe_coupling_enabled: bool,
    pub blower_ambient_enabled: bool,
    pub key_action_noise_enabled: bool,
    pub wet_direct_diffuse_enabled: bool,
    pub spectral_sustain_enabled: bool,
    pub natural_variation: f32,
    pub touch_sensitivity: f32,
    pub temperature_delta_c: f32,
    pub release_tail_scale: f32,
    pub stereo_width: f32,
    pub eq_low_db: f32,
    pub eq_mid_db: f32,
    pub eq_high_db: f32,
    /// `0` = Off, `1` = St. Jakobus Church, `2` = Romantic Cathedral,
    /// `3` = Intimate Chapel, `4` = Symphonic Concert Hall
    pub room_preset: u8,
    pub room_wet_level: f32,
    pub room_early_level: f32,
    pub room_decay_scale: f32,
    pub room_warmth: f32,
    pub room_pre_delay_ms: f32,
    pub custom_ir_path: Option<PathBuf>,
    pub temperament: String,
    pub custom_temperament_cents: [f64; 12],
    pub reference_a4_hz: f64,
    pub auto_load_last_organ: bool,
    pub organ_search_dirs: Vec<PathBuf>,
    pub library: Vec<OrganLibraryEntry>,
    pub last_organ: Option<PathBuf>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            audio_device: None,
            buffer_frames: 128,
            master_gain_db: -3.0,
            resampler_quality: "reference32".into(),
            midi_ports: Vec::new(),
            midi_manual_bindings: Vec::new(),
            midi_enclosure_bindings: Vec::new(),
            midi_control_bindings: Vec::new(),
            wind_enabled: true,
            wind_strength: 1.0,
            allow_wet_wind_pitch_mod: false,
            pipe_coupling_enabled: true,
            blower_ambient_enabled: true,
            key_action_noise_enabled: true,
            wet_direct_diffuse_enabled: true,
            spectral_sustain_enabled: false,
            natural_variation: 0.35,
            touch_sensitivity: 0.0,
            temperature_delta_c: 0.0,
            release_tail_scale: 1.0,
            stereo_width: 1.0,
            eq_low_db: 0.0,
            eq_mid_db: 0.0,
            eq_high_db: 0.0,
            room_preset: 0,
            room_wet_level: 1.0,
            room_early_level: 1.0,
            room_decay_scale: 1.0,
            room_warmth: 0.5,
            room_pre_delay_ms: 0.0,
            custom_ir_path: None,
            temperament: "original".into(),
            custom_temperament_cents: [0.0; 12],
            reference_a4_hz: 440.0,
            auto_load_last_organ: false,
            organ_search_dirs: Vec::new(),
            library: Vec::new(),
            last_organ: None,
        }
    }
}

impl AppConfig {
    pub fn room_controls(&self) -> RoomControls {
        RoomControls {
            wet_level: self.room_wet_level,
            early_level: self.room_early_level,
            decay_scale: self.room_decay_scale,
            warmth: self.room_warmth,
            pre_delay_ms: self.room_pre_delay_ms,
        }
    }

    pub fn master_eq(&self) -> MasterEqParams {
        MasterEqParams {
            low_db: self.eq_low_db,
            mid_db: self.eq_mid_db,
            high_db: self.eq_high_db,
        }
    }

    /// Load configuration from `$XDG_CONFIG_HOME/schwellwerk/config.json`, seed default XDG
    /// organ directories, and scan for Hauptwerk XML sample sets.
    pub fn load(paths: &XdgPaths) -> Self {
        Self::load_with_options(paths, true)
    }

    pub fn load_with_options(paths: &XdgPaths, include_home_defaults: bool) -> Self {
        let mut cfg = std::fs::read_to_string(paths.config_file())
            .ok()
            .and_then(|s| serde_json::from_str::<AppConfig>(&s).ok())
            .unwrap_or_default();

        if cfg.organ_search_dirs.is_empty() {
            cfg.organ_search_dirs = if include_home_defaults {
                default_search_dirs(paths)
            } else {
                vec![paths.organs_dir()]
            };
        } else if !cfg.organ_search_dirs.contains(&paths.organs_dir()) {
            cfg.organ_search_dirs.insert(0, paths.organs_dir());
        }

        cfg.scan_organs();
        cfg
    }

    /// Persist configuration atomically to `$XDG_CONFIG_HOME/schwellwerk/config.json`.
    pub fn save(&self, paths: &XdgPaths) -> Result<(), String> {
        paths.ensure_dirs()?;
        let target = paths.config_file();
        let tmp = target.with_extension("json.tmp");
        let payload = serde_json::to_string_pretty(self)
            .map_err(|e| format!("failed to serialize config: {e}"))?;
        std::fs::write(&tmp, payload)
            .map_err(|e| format!("failed to write {}: {e}", tmp.display()))?;
        std::fs::rename(&tmp, &target)
            .map_err(|e| format!("failed to save {}: {e}", target.display()))?;
        Ok(())
    }

    pub fn temperament_enum(&self) -> Temperament {
        Temperament::from_id(&self.temperament)
    }

    pub fn resampler_quality_enum(&self) -> ResamplerQuality {
        match self.resampler_quality.as_str() {
            "balanced16" => ResamplerQuality::Balanced16,
            "fast_hermite" => ResamplerQuality::FastHermite,
            _ => ResamplerQuality::Reference32,
        }
    }

    pub fn set_resampler_quality(&mut self, quality: ResamplerQuality) {
        self.resampler_quality = match quality {
            ResamplerQuality::Reference32 => "reference32".into(),
            ResamplerQuality::Balanced16 => "balanced16".into(),
            ResamplerQuality::FastHermite => "fast_hermite".into(),
        };
    }

    /// Scan all configured `organ_search_dirs` for unencrypted Hauptwerk XML definitions
    /// and add any newly discovered organs to `library` without duplicating existing paths.
    pub fn scan_organs(&mut self) -> usize {
        let mut seen: HashSet<PathBuf> = self.library.iter().map(|e| e.path.clone()).collect();
        let mut found = Vec::new();
        for dir in &self.organ_search_dirs {
            collect_hw_xmls(dir, 5, &mut found);
        }
        found.sort();

        let mut added = 0usize;
        for path in found {
            if seen.insert(path.clone()) {
                let name = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("Organ")
                    .to_owned();
                self.library.push(OrganLibraryEntry {
                    name,
                    builder: String::new(),
                    path,
                    last_used_epoch: 0,
                    favorite: false,
                });
                added += 1;
            }
        }
        added
    }

    /// Record that an organ was loaded, updating its metadata and last-used timestamp.
    pub fn touch_organ(&mut self, path: &Path, name: &str, builder: &str) {
        let now = now_epoch_secs();
        self.last_organ = Some(path.to_path_buf());
        if let Some(entry) = self.library.iter_mut().find(|e| e.path == path) {
            if !name.trim().is_empty() {
                entry.name = name.to_owned();
            }
            if !builder.trim().is_empty() {
                entry.builder = builder.to_owned();
            }
            entry.last_used_epoch = now;
        } else {
            self.library.insert(
                0,
                OrganLibraryEntry {
                    name: name.to_owned(),
                    builder: builder.to_owned(),
                    path: path.to_path_buf(),
                    last_used_epoch: now,
                    favorite: false,
                },
            );
        }
    }

    pub fn add_search_dir(&mut self, dir: PathBuf) -> bool {
        if self.organ_search_dirs.contains(&dir) {
            return false;
        }
        self.organ_search_dirs.push(dir);
        self.scan_organs();
        true
    }

    pub fn remove_search_dir(&mut self, idx: usize) {
        if idx < self.organ_search_dirs.len() {
            self.organ_search_dirs.remove(idx);
        }
    }

    pub fn remove_library_entry(&mut self, idx: usize) {
        if idx < self.library.len() {
            self.library.remove(idx);
        }
    }

    pub fn move_library_entry(&mut self, from: usize, to: usize) {
        if from < self.library.len() && to < self.library.len() && from != to {
            let item = self.library.remove(from);
            self.library.insert(to, item);
        }
    }
}

fn default_search_dirs(paths: &XdgPaths) -> Vec<PathBuf> {
    let mut dirs = vec![paths.organs_dir()];
    if let Ok(home) = std::env::var("HOME") {
        let home = PathBuf::from(home);
        for candidate in [
            home.join("programs/GrandOrgue/Organs/Hauptwerk"),
            home.join("Hauptwerk"),
            home.join("OrganDefinitions"),
        ] {
            if candidate.is_dir() && !dirs.contains(&candidate) {
                dirs.push(candidate);
            }
        }
    }
    dirs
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
            let lower = ext.to_ascii_lowercase();
            if lower == "organ_hauptwerk_xml"
                || lower == "customorgan_hauptwerk_xml"
                || lower == "organ"
                || lower == "orgue"
            {
                out.push(p);
            }
        }
    }
}

pub fn now_epoch_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

/// Number of user-capturable General piston slots persisted per organ.
pub const USER_GENERAL_SLOTS: usize = 10;

/// Number of user-capturable Divisional piston slots per manual.
pub const USER_DIVISIONAL_SLOTS: usize = 5;

/// Per-organ user combination memory persisted in `$XDG_DATA_HOME/schwellwerk/registrations/`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OrganUserMemory {
    pub organ_name: String,
    pub generals: Vec<Option<CombinationDefinition>>,
    /// Per-manual divisional pistons (`ManualId -> Vec<Option<CombinationDefinition>>`).
    #[serde(default)]
    pub divisionals: HashMap<u16, Vec<Option<CombinationDefinition>>>,
    /// Unlimited recital sequencer steps (persisted per organ, stepped by Prev/Next & MIDI footswitch).
    #[serde(default)]
    pub sequencer: Vec<CombinationDefinition>,
    /// Persisted per-organ microphone perspective gains (`layer_index 0..8`).
    #[serde(default)]
    pub perspective_gains: Vec<f32>,
    /// Persisted per-rank live voicing overrides (`RankId -> RankVoicingOverride`).
    #[serde(default)]
    pub rank_voicing: HashMap<u16, RankVoicingOverride>,
    /// Persisted individual-pipe voicing overrides (`"rank:index" -> PipeVoicingOverride`).
    #[serde(default)]
    pub pipe_voicing: HashMap<String, PipeVoicingOverride>,
    /// Per-organ MIDI manual bindings (overrides global defaults when non-empty).
    #[serde(default)]
    pub midi_manual_bindings: Vec<MidiManualBinding>,
    /// Per-organ MIDI enclosure/crescendo bindings (overrides global defaults when non-empty).
    #[serde(default)]
    pub midi_enclosure_bindings: Vec<MidiEnclosureBinding>,
    /// Per-organ MIDI stop/coupler/piston bindings (overrides global defaults when non-empty).
    #[serde(default)]
    pub midi_control_bindings: Vec<MidiControlBinding>,
}

impl Default for OrganUserMemory {
    fn default() -> Self {
        Self {
            organ_name: String::new(),
            generals: vec![None; USER_GENERAL_SLOTS],
            divisionals: HashMap::new(),
            sequencer: Vec::new(),
            perspective_gains: Vec::new(),
            rank_voicing: HashMap::new(),
            pipe_voicing: HashMap::new(),
            midi_manual_bindings: Vec::new(),
            midi_enclosure_bindings: Vec::new(),
            midi_control_bindings: Vec::new(),
        }
    }
}

impl OrganUserMemory {
    pub fn file_path(paths: &XdgPaths, organ_path: &Path) -> PathBuf {
        let stem = organ_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("organ");
        let slug: String = stem
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() {
                    c.to_ascii_lowercase()
                } else {
                    '-'
                }
            })
            .take(32)
            .collect();
        let hash = fnv1a_64(organ_path.to_string_lossy().as_bytes());
        paths
            .registrations_dir()
            .join(format!("{slug}-{hash:016x}.json"))
    }

    pub fn load_for_organ(paths: &XdgPaths, organ_path: &Path, organ_name: &str) -> Self {
        let path = Self::file_path(paths, organ_path);
        let mut mem = std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<OrganUserMemory>(&s).ok())
            .unwrap_or_default();
        if mem.organ_name.is_empty() {
            mem.organ_name = organ_name.to_owned();
        }
        if mem.generals.len() < USER_GENERAL_SLOTS {
            mem.generals.resize(USER_GENERAL_SLOTS, None);
        }
        mem
    }

    pub fn save_for_organ(&self, paths: &XdgPaths, organ_path: &Path) -> Result<(), String> {
        paths.ensure_dirs()?;
        let target = Self::file_path(paths, organ_path);
        let tmp = target.with_extension("json.tmp");
        let payload = serde_json::to_string_pretty(self)
            .map_err(|e| format!("failed to serialize registrations: {e}"))?;
        std::fs::write(&tmp, payload)
            .map_err(|e| format!("failed to write {}: {e}", tmp.display()))?;
        std::fs::rename(&tmp, &target)
            .map_err(|e| format!("failed to save {}: {e}", target.display()))?;
        Ok(())
    }
}

fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xdg_paths_respect_env_and_fallbacks() {
        let custom = XdgPaths::from_env(
            Some(PathBuf::from("/home/organist")),
            Some(PathBuf::from("/etc/xdg-custom")),
            Some(PathBuf::from("/srv/data")),
            Some(PathBuf::from("/tmp/cache")),
        );
        assert_eq!(custom.config_file(), PathBuf::from("/etc/xdg-custom/schwellwerk/config.json"));
        assert_eq!(custom.organs_dir(), PathBuf::from("/srv/data/schwellwerk/organs"));
        assert_eq!(custom.cache_dir, PathBuf::from("/tmp/cache/schwellwerk"));

        // Relative or missing XDG vars must fall back to $HOME defaults per XDG spec.
        let fallback = XdgPaths::from_env(
            Some(PathBuf::from("/home/organist")),
            Some(PathBuf::from("relative/path")),
            None,
            Some(PathBuf::new()),
        );
        assert_eq!(
            fallback.config_file(),
            PathBuf::from("/home/organist/.config/schwellwerk/config.json")
        );
        assert_eq!(
            fallback.organs_dir(),
            PathBuf::from("/home/organist/.local/share/schwellwerk/organs")
        );
        assert_eq!(
            fallback.cache_dir,
            PathBuf::from("/home/organist/.cache/schwellwerk")
        );
    }

    #[test]
    fn config_roundtrip_and_organ_discovery() {
        let tmp_root = std::env::temp_dir().join(format!(
            "schwellwerk_cfg_test_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&tmp_root);
        let paths = XdgPaths::from_env(
            Some(tmp_root.clone()),
            Some(tmp_root.join("cfg")),
            Some(tmp_root.join("data")),
            Some(tmp_root.join("cache")),
        );
        paths.ensure_dirs().expect("ensure dirs");

        let organ_file = paths
            .organs_dir()
            .join("Lemmer/Lemmer.Organ_Hauptwerk_xml");
        std::fs::create_dir_all(organ_file.parent().unwrap()).unwrap();
        std::fs::write(&organ_file, "<Hauptwerk/>").unwrap();

        let mut cfg = AppConfig::load_with_options(&paths, false);
        assert_eq!(cfg.library.len(), 1);
        assert_eq!(cfg.library[0].path, organ_file);

        cfg.temperament = "kirnberger3".into();
        cfg.reference_a4_hz = 415.0;
        cfg.room_preset = 1;
        cfg.touch_organ(&organ_file, "Lemmer Organ", "Van Dam");
        cfg.save(&paths).expect("save config");

        let reloaded = AppConfig::load_with_options(&paths, false);
        assert_eq!(reloaded.temperament_enum(), Temperament::KirnbergerIII);
        assert_eq!(reloaded.reference_a4_hz, 415.0);
        assert_eq!(reloaded.room_preset, 1);
        assert_eq!(reloaded.library[0].name, "Lemmer Organ");
        assert_eq!(reloaded.library[0].builder, "Van Dam");
        assert_eq!(reloaded.last_organ.as_deref(), Some(organ_file.as_path()));

        // Per-organ registration memory roundtrip
        let mut mem = OrganUserMemory::load_for_organ(&paths, &organ_file, "Lemmer Organ");
        mem.generals[0] = Some(CombinationDefinition {
            id: 1,
            name: "G1".into(),
            is_general_cancel: false,
            stops: vec![(1, true), (2, false)],
            couplers: vec![(1, true)],
        });
        mem.save_for_organ(&paths, &organ_file)
            .expect("save user memory");
        let reloaded_mem = OrganUserMemory::load_for_organ(&paths, &organ_file, "Lemmer Organ");
        assert_eq!(reloaded_mem.generals[0], mem.generals[0]);

        let _ = std::fs::remove_dir_all(&tmp_root);
    }
}
