use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Stable numeric identifiers inside an `OrganDefinition`.
pub type ManualId = u16;
pub type StopId = u16;
pub type RankId = u16;
pub type WindchestId = u16;
pub type EnclosureId = u16;
pub type TremulantId = u16;
pub type CouplerId = u16;
pub type DeviceId = u32;

/// Canonical identity of a single physical pipe in the organ.
///
/// Multiple manuals, stops, borrowed ranks, and couplers can all request the
/// same `PipeId`. Demand is reference-counted on `PipeId` before audio
/// generation so a pipe speaks once and charges the wind system once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct PipeId {
    pub rank: RankId,
    pub index: u16,
}

/// Physical pipe acoustic family — governs wind-pressure pitch, amplitude, and spectral
/// response (grounded in `research/deep-dives/flue-pressure.md` and `reed-response.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum PipeFamily {
    /// Labial/flue pipes (Principals, Flutes, Strings, Mixtures): pitch shifts strongly
    /// with wind pressure (~14–18 cents per 10% ΔP) and brightens/darkens with pressure.
    #[default]
    Flue,
    /// Lingual/reed pipes (Trompete, Posaune, Fagott, Oboe, Clairon, Dulzian, Vox Humana):
    /// brass tongue stiffness keeps pitch highly stable (~±2–3 cents per 10% ΔP), while
    /// amplitude and upper-harmonic brilliance respond strongly to wind pressure.
    Reed,
    /// Non-wind-modulated stops (chimes, zimbelstern, percussion, mechanical effects).
    Percussion,
}

impl PipeFamily {
    /// Infer acoustic family from an organ rank's name using international organ-building
    /// nomenclature (German, French, English, Dutch, Italian, Spanish).
    pub fn infer_from_rank_name(name: &str) -> Self {
        let lower = name.to_ascii_lowercase();
        const PERC_KEYS: &[&str] = &[
            "zimbelstern",
            "cymbelstern",
            "glockenspiel",
            "chime",
            "carillon",
            "celesta",
            "harp",
            "timpani",
            "pauke",
            "nachtigall",
            "rossignol",
            "vogelgesang",
            "tremulant",
            "blower",
            "noise",
        ];
        if PERC_KEYS.iter().any(|k| lower.contains(k)) {
            return Self::Percussion;
        }
        const REED_KEYS: &[&str] = &[
            "trompet",
            "trumpet",
            "posaun",
            "trombon",
            "fagot",
            "bassoon",
            "basson",
            "oboe",
            "hautbois",
            "clairon",
            "clarion",
            "krummhorn",
            "cromorne",
            "dulzian",
            "dulcian",
            "vox humana",
            "voix humaine",
            "schalmey",
            "schalmei",
            "chalumeau",
            "regal",
            "bombard",
            "tuba",
            "ophicleide",
            "clarinet",
            "klarinet",
            "musette",
            "rankett",
            "sordun",
            "cor anglais",
            "english horn",
            "bazuin",
            "chamade",
            "cromhorn",
            "baarpijp",
            "kortholt",
            "serpent",
            "cornopean",
            "corno",
            "orlos",
            "bajoncillo",
            "chirimia",
            "clarin",
        ];
        if REED_KEYS.iter().any(|k| lower.contains(k)) {
            return Self::Reed;
        }
        Self::Flue
    }
}

/// Live per-pipe voicing override (individual pipe gain & fine tuning, persisted per organ).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct PipeVoicingOverride {
    pub gain_db: f32,
    pub tuning_cents: f64,
}

/// Live per-rank voicing override (gain, tuning, brightness tilt, and release tail level).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RankVoicingOverride {
    pub gain_db: f32,
    pub tuning_cents: f64,
    pub brightness_db: f32,
    pub release_gain_db: f32,
}

impl Default for RankVoicingOverride {
    fn default() -> Self {
        Self {
            gain_db: 0.0,
            tuning_cents: 0.0,
            brightness_db: 0.0,
            release_gain_db: 0.0,
        }
    }
}

/// Acoustic capture classification of an organ or sample set.
///
/// Crucial for DSP safety: applying wind pitch-bending or artificial room
/// reverb to a `Wet` sample set distorts the baked-in room tail.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AcousticsKind {
    Wet,
    SemiDry,
    Dry,
    MultiPerspective,
    #[default]
    Unknown,
}

/// Hierarchical voicing parameters inherited across
/// Organ -> Windchest -> Rank -> Pipe.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VoicingParams {
    /// Linear amplitude scale in percent (100.0 = unity). Multiplicative across levels.
    pub amplitude_percent: f32,
    /// Additive gain in dB (0.0 = unity). Additive across levels.
    pub gain_db: f32,
    /// Manual/recorded pitch tuning offset in cents. Additive across levels.
    pub pitch_tuning_cents: f64,
    /// Temperament/auto pitch correction in cents. Additive across levels.
    pub pitch_correction_cents: f64,
    /// Mechanical/tracker delay in milliseconds. Additive across levels.
    pub tracker_delay_ms: f32,
    /// Harmonic number relative to 64' (= 8 for 8' unison, 16 for 4', 24 for 2 2/3').
    pub harmonic_number: u16,
    pub accepts_retuning: bool,
    pub percussive: bool,
    pub has_independent_release: bool,
}

impl Default for VoicingParams {
    fn default() -> Self {
        Self {
            amplitude_percent: 100.0,
            gain_db: 0.0,
            pitch_tuning_cents: 0.0,
            pitch_correction_cents: 0.0,
            tracker_delay_ms: 0.0,
            harmonic_number: 8,
            accepts_retuning: true,
            percussive: false,
            has_independent_release: false,
        }
    }
}

impl VoicingParams {
    /// Compose a child voicing level onto a parent level using exact
    /// GrandOrgue / pipe-organ inheritance semantics.
    pub fn compose(&self, child: &Self) -> Self {
        Self {
            amplitude_percent: (self.amplitude_percent * child.amplitude_percent) / 100.0,
            gain_db: self.gain_db + child.gain_db,
            pitch_tuning_cents: self.pitch_tuning_cents + child.pitch_tuning_cents,
            pitch_correction_cents: self.pitch_correction_cents + child.pitch_correction_cents,
            tracker_delay_ms: self.tracker_delay_ms + child.tracker_delay_ms,
            harmonic_number: child.harmonic_number,
            accepts_retuning: child.accepts_retuning,
            percussive: child.percussive || self.percussive,
            has_independent_release: child.has_independent_release || self.has_independent_release,
        }
    }

    /// Combined linear amplitude gain from `amplitude_percent` and `gain_db`.
    pub fn linear_gain(&self) -> f32 {
        let pct = (self.amplitude_percent.max(0.0)) * 0.01;
        let db = 10.0_f32.powf(self.gain_db / 20.0);
        pct * db
    }

    /// Total pitch offset in cents (tuning + correction).
    pub fn total_pitch_cents(&self) -> f64 {
        self.pitch_tuning_cents + self.pitch_correction_cents
    }
}

/// Loop region in source sample frames.
///
/// `end_inclusive` preserves WAV `smpl` chunk convention (inclusive end frame).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoopRegion {
    pub start: u64,
    pub end_inclusive: u64,
    /// `0` = infinite loop (WAV `smpl` convention).
    pub play_count: u32,
}

/// Reference to a single attack or release audio file with selection predicates.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SampleRef {
    pub path: PathBuf,
    pub loop_overrides: Vec<LoopRegion>,
    pub loop_crossfade_ms: f32,
    pub release_crossfade_ms: Option<f32>,
    pub attack_start_frame: Option<u64>,
    pub cue_point_frame: Option<u64>,
    pub release_end_frame: Option<u64>,
    /// Minimum MIDI velocity required to select this attack (0..=127).
    pub min_velocity: u8,
    /// Maximum ms since last release for hot-restrike attack selection (`None` = any).
    pub max_time_since_last_release_ms: Option<u32>,
    /// Maximum key-press duration in ms for release selection (`None` = infinite/sustained).
    pub max_key_press_time_ms: Option<u32>,
    /// Wave-tremulant filter: `None` = unaffected, `Some(false)` = trem off, `Some(true)` = trem on.
    pub is_tremulant: Option<bool>,
    /// Whether an attack file also contains an embedded release after its loop.
    pub load_release: bool,
}

impl SampleRef {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            loop_overrides: Vec::new(),
            loop_crossfade_ms: 0.0,
            release_crossfade_ms: None,
            attack_start_frame: None,
            cue_point_frame: None,
            release_end_frame: None,
            min_velocity: 0,
            max_time_since_last_release_ms: None,
            max_key_press_time_ms: None,
            is_tremulant: None,
            load_release: true,
        }
    }
}

/// Additional microphone perspective / layer on a single physical pipe
/// (Hauptwerk `Pipe_SoundEngine01_Layer` 2..8). Shares the pipe's single wind
/// load and phase accumulator while carrying its own perspective gain & samples.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PipeLayerDefinition {
    /// 0-based perspective layer index (`1..8` for extra perspectives).
    pub layer_index: u8,
    pub voicing: VoicingParams,
    pub attacks: Vec<SampleRef>,
    pub releases: Vec<SampleRef>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PipeDefinition {
    pub id: PipeId,
    pub midi_note: u8,
    pub voicing: VoicingParams,
    /// Perspective-specific voicing for Layer 0 (kept separate from `voicing` so it
    /// is never erroneously inherited by `extra_layers` 1..7).
    #[serde(default)]
    pub layer0_voicing: VoicingParams,
    /// Optional explicit ODF override of WAV `smpl` MIDI unity note.
    pub midi_key_override: Option<u8>,
    /// Optional explicit ODF override of WAV `smpl` pitch fraction (cents).
    pub midi_pitch_fraction_override: Option<f64>,
    /// Primary (Layer 0) attack samples.
    pub attacks: Vec<SampleRef>,
    /// Primary (Layer 0) release samples.
    pub releases: Vec<SampleRef>,
    /// Additional microphone perspectives (`Pipe_SoundEngine01_Layer` 2..8).
    #[serde(default)]
    pub extra_layers: Vec<PipeLayerDefinition>,
    /// If borrowed, points to the physical pipe that speaks.
    pub borrowed_from: Option<PipeId>,
    /// Silent placeholder pipe.
    pub is_dummy: bool,
    /// Optional 3-D spatial position in metres `(x_right, y_forward, z_up)` relative
    /// to console/case center (populated from Hauptwerk `VirtualOutputPos_*`).
    #[serde(default)]
    pub position_m: Option<[f32; 3]>,
    /// Physical pneumatic conductance `G = Q / sqrt(dP)` in `m^3 / (s * sqrt(Pa))`
    /// computed from Hauptwerk `WindSupply_MassFlowRateKilogramsPerSec` & reference pressure.
    #[serde(default)]
    pub conductance: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RankDefinition {
    pub id: RankId,
    pub name: String,
    pub first_midi_note: u8,
    pub windchest_id: WindchestId,
    pub voicing: VoicingParams,
    /// Physical pipe family (`Flue`, `Reed`, or `Percussion`) for wind-response physics.
    #[serde(default)]
    pub pipe_family: PipeFamily,
    pub pipes: Vec<PipeDefinition>,
}

/// Maps a key range on a stop to a contiguous range of pipes in a rank.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct StopRankMapping {
    pub rank_id: RankId,
    /// 0-based index into `RankDefinition::pipes`.
    pub first_pipe_index: u16,
    pub pipe_count: u16,
    /// 0-based key index on the stop's manual where `first_pipe_index` begins.
    pub first_key_index: u16,
}

/// Classification of a stop so hidden mechanical/utility layers stay decoupled from
/// musical registration, stop counts, and General Cancel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum StopKind {
    /// Normal musical speaking stop drawn by the organist.
    #[default]
    Musical,
    /// Hidden per-key mechanical action noise (e.g., GrandOrgue `Key action ... Attack/Release`).
    KeyAction,
}

/// Continuous utility noise layer (motor blower or ambient church room tone).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UtilityNoiseKind {
    Blower,
    Ambient,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UtilityNoiseDefinition {
    pub kind: UtilityNoiseKind,
    pub name: String,
    pub pipe_id: PipeId,
    pub default_enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StopDefinition {
    pub id: StopId,
    pub name: String,
    pub manual_id: ManualId,
    #[serde(default)]
    pub kind: StopKind,
    pub default_engaged: bool,
    pub store_in_divisional: bool,
    pub store_in_general: bool,
    pub mappings: Vec<StopRankMapping>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CouplerKind {
    Normal,
    /// Routes only the lowest held note within the coupler's key window.
    Bass,
    /// Routes only the highest held note within the coupler's key window.
    Melody,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CouplerDefinition {
    pub id: CouplerId,
    pub name: String,
    pub source_manual: ManualId,
    pub destination_manual: ManualId,
    /// Semitone shift applied to destination key index (-24..=24).
    pub destination_keyshift: i8,
    /// When true, disconnects direct stops on `source_manual` while engaged.
    pub unison_off: bool,
    pub kind: CouplerKind,
    /// Inclusive MIDI note window `(min_midi, max_midi)` on source manual.
    pub key_window_midi: (u8, u8),
    pub couple_to_subsequent_intermanual: bool,
    pub couple_to_subsequent_intramanual: bool,
    pub default_engaged: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ManualDefinition {
    pub id: ManualId,
    pub name: String,
    pub first_midi_note: u8,
    pub num_logical_keys: u16,
    pub first_accessible_key_index: u16,
    pub num_accessible_keys: u16,
    pub stops: Vec<StopId>,
    pub couplers: Vec<CouplerId>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EnclosureDefinition {
    pub id: EnclosureId,
    pub name: String,
    /// Linear amplitude floor when fully closed (0.0..=1.0).
    pub min_amplitude: f32,
    pub default_position: f32,
    /// Optional frequency-dependent shelf attenuation when fully closed (dB, negative).
    pub low_shelf_attenuation_db: Option<f32>,
    pub low_shelf_hz: Option<f32>,
    pub high_shelf_attenuation_db: Option<f32>,
    pub high_shelf_hz: Option<f32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TremulantKind {
    Synth {
        period_ms: f32,
        start_rate: f32,
        stop_rate: f32,
        amp_mod_depth_pct: f32,
    },
    Wave,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TremulantDefinition {
    pub id: TremulantId,
    pub name: String,
    pub kind: TremulantKind,
    pub default_engaged: bool,
}

/// Physical pneumatic parameters imported from Hauptwerk `WindCompartment` + bellows.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WindchestPhysics {
    pub nominal_pressure_pa: f64,
    pub blower_pressure_pa: f64,
    pub regulator_volume_m3: f64,
    pub lid_area_m2: f64,
    pub lid_mass_kg: f64,
    pub lid_damping_ns_m: f64,
    pub chest_volume_m3: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WindchestDefinition {
    pub id: WindchestId,
    pub name: String,
    pub voicing: VoicingParams,
    pub enclosures: Vec<EnclosureId>,
    pub tremulants: Vec<TremulantId>,
    #[serde(default)]
    pub physics: Option<WindchestPhysics>,
}

/// Combination piston / general cancel preset resolved from Hauptwerk
/// `Combination` + `CombinationElement` + `SwitchLinkage` tables.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CombinationDefinition {
    pub id: u32,
    pub name: String,
    pub is_general_cancel: bool,
    pub stops: Vec<(StopId, bool)>,
    pub couplers: Vec<(CouplerId, bool)>,
}

/// Static background or decorative bitmap placed on a graphical organ console panel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PanelImageLayer {
    pub path: PathBuf,
    pub x: f32,
    pub y: f32,
    /// Explicit draw width in panel coordinates (`None` = image natural pixel width).
    pub width: Option<f32>,
    /// Explicit draw height in panel coordinates (`None` = image natural pixel height).
    pub height: Option<f32>,
}

/// Organ control bound to an interactive region on a graphical console panel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PanelControlTarget {
    Stop(StopId),
    Coupler(CouplerId),
    Tremulant(TremulantId),
    Enclosure(EnclosureId),
    Combination(u32),
    GeneralCancel,
    Setter,
    Blower,
    /// Single playable key on a manual (`manual_id`, `midi_note`).
    ManualKey {
        manual_id: ManualId,
        midi_note: u8,
    },
}

/// Interactive rectangular hit region in local coordinates relative to the control's `(x, y)`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PanelHitRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// One interactive control on a graphical console panel (drawstop, piston, coupler tab,
/// tremulant, multi-stage swell shoe, or manual key).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PanelControlDefinition {
    pub label: String,
    pub target: PanelControlTarget,
    pub x: f32,
    pub y: f32,
    pub width: Option<f32>,
    pub height: Option<f32>,
    /// Optional hit rectangle relative to `(x, y)` (`None` = full drawn image bounds).
    pub hit_rect: Option<PanelHitRect>,
    /// Disengaged / off / key-up bitmap (or stage 0 for enclosures).
    pub image_off: Option<PathBuf>,
    /// Engaged / on / key-down bitmap.
    pub image_on: Option<PathBuf>,
    /// Ordered animation frames (closed -> open) for continuous controls like swell shoes.
    #[serde(default)]
    pub stage_images: Vec<PathBuf>,
    /// Optional centered text label rendered on top of blank button bitmaps (e.g. Hauptwerk pistons).
    #[serde(default)]
    pub overlay_text: Option<String>,
    /// Optional RGB text color for `overlay_text` (imported from Hauptwerk `TextStyle`).
    #[serde(default)]
    pub overlay_color: Option<[u8; 3]>,
    /// Draw & hit-test z-order (higher renders and hit-tests on top, e.g. sharp keys over naturals).
    #[serde(default)]
    pub z_order: i16,
}

/// One graphical console panel imported from a GrandOrgue `.organ` panel or Hauptwerk `DisplayPage`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConsolePanelDefinition {
    pub name: String,
    pub width: f32,
    pub height: f32,
    pub backgrounds: Vec<PanelImageLayer>,
    pub controls: Vec<PanelControlDefinition>,
}

fn default_base_pitch_hz() -> f64 {
    440.0
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OrganMetadata {
    pub name: String,
    pub builder: String,
    pub recording_details: String,
    pub acoustics: AcousticsKind,
    pub source_format: String,
    /// Recorded nominal A4 pitch of the organ in Hz (e.g. 440.0, or 436.0 for Lemmer).
    #[serde(default = "default_base_pitch_hz")]
    pub base_pitch_hz: f64,
}

impl Default for OrganMetadata {
    fn default() -> Self {
        Self {
            name: String::new(),
            builder: String::new(),
            recording_details: String::new(),
            acoustics: AcousticsKind::default(),
            source_format: String::new(),
            base_pitch_hz: 440.0,
        }
    }
}

/// Complete, format-agnostic intermediate representation of a virtual pipe organ.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct OrganDefinition {
    pub metadata: OrganMetadata,
    pub voicing: VoicingParams,
    /// Human-readable names of microphone perspectives (Layer 1..N).
    #[serde(default)]
    pub perspective_names: Vec<String>,
    pub manuals: Vec<ManualDefinition>,
    pub windchests: Vec<WindchestDefinition>,
    pub enclosures: Vec<EnclosureDefinition>,
    pub tremulants: Vec<TremulantDefinition>,
    pub ranks: Vec<RankDefinition>,
    pub stops: Vec<StopDefinition>,
    pub couplers: Vec<CouplerDefinition>,
    #[serde(default)]
    pub combinations: Vec<CombinationDefinition>,
    /// Continuous utility noise layers (blower motor, room ambience) controlled
    /// independently of musical stop registration.
    #[serde(default)]
    pub utility_noises: Vec<UtilityNoiseDefinition>,
    /// Graphical console panels (console artwork + interactive drawstops, keys, pedals).
    #[serde(default)]
    pub panels: Vec<ConsolePanelDefinition>,
}

impl OrganDefinition {
    pub fn manual(&self, id: ManualId) -> Option<&ManualDefinition> {
        self.manuals.iter().find(|m| m.id == id)
    }

    pub fn rank(&self, id: RankId) -> Option<&RankDefinition> {
        self.ranks.iter().find(|r| r.id == id)
    }

    pub fn stop(&self, id: StopId) -> Option<&StopDefinition> {
        self.stops.iter().find(|s| s.id == id)
    }

    pub fn windchest(&self, id: WindchestId) -> Option<&WindchestDefinition> {
        self.windchests.iter().find(|w| w.id == id)
    }

    pub fn pipe(&self, id: PipeId) -> Option<&PipeDefinition> {
        self.rank(id.rank)
            .and_then(|r| r.pipes.get(id.index as usize))
    }

    /// Resolve `borrowed_from` chains (bounded to prevent cycles) to the
    /// underlying physical pipe that actually produces sound.
    pub fn resolve_physical_pipe(&self, mut id: PipeId) -> Option<&PipeDefinition> {
        for _ in 0..8 {
            let p = self.pipe(id)?;
            if let Some(target) = p.borrowed_from {
                if target == id {
                    return Some(p);
                }
                id = target;
            } else {
                return Some(p);
            }
        }
        self.pipe(id)
    }

    /// Compute effective composed voicing for a pipe:
    /// Organ -> Windchest -> Rank -> Pipe.
    pub fn effective_pipe_voicing(&self, id: PipeId) -> Option<VoicingParams> {
        let rank = self.rank(id.rank)?;
        let pipe = rank.pipes.get(id.index as usize)?;
        let wc_voicing = self
            .windchest(rank.windchest_id)
            .map(|w| &w.voicing)
            .cloned()
            .unwrap_or_default();
        Some(
            self.voicing
                .compose(&wc_voicing)
                .compose(&rank.voicing)
                .compose(&pipe.voicing),
        )
    }
}
