//! Unencrypted Hauptwerk XML organ definition importer (`.Organ_Hauptwerk_xml`,
//! compact single-letter XML, and `.CustomOrgan_Hauptwerk_xml` CODM).
//!
//! Strictly refuses encrypted definitions (`.hbx`) and encrypted sample blobs
//! (`.hbw`) with an explicit diagnostic error — never attempts decryption or
//! circumvention. Surfaces licence-serial notices and dropped features in
//! `ImportReport`.

use crate::odf::ImportReport;
use quick_xml::Reader;
use quick_xml::events::Event;
use schwellwerk_core::{
    AcousticsKind, CouplerDefinition, CouplerKind, EnclosureDefinition, ManualDefinition,
    OrganDefinition, PipeDefinition, PipeId, RankDefinition, SampleRef, StopDefinition,
    StopRankMapping, TremulantDefinition, TremulantKind, VoicingParams, WindchestDefinition,
};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum HauptwerkError {
    #[error("I/O error reading '{path}': {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("encrypted or non-XML Hauptwerk file ('{0}'): Schwellwerk only imports unencrypted Hauptwerk XML definitions")]
    EncryptedOrgan(String),
    #[error("encrypted Hauptwerk sample file referenced ('{0}'): .hbw/.hbx files cannot be imported")]
    EncryptedSample(String),
    #[error("XML parse error: {0}")]
    Xml(String),
    #[error("unrecognized Hauptwerk XML root (expected <Hauptwerk FileFormat=\"Organ\"|\"CustomOrgan\">)")]
    NotHauptwerkXml,
}

/// Raw parsed row: attribute/child-tag name (always normalized to expanded form) -> value.
type Row = HashMap<String, String>;

/// Expand a compact Hauptwerk single/two-letter tag to its canonical expanded attribute name
/// for the given `<ObjectList ObjectType="...">`.
fn expand_compact_tag<'a>(object_type: &str, tag: &'a str) -> &'a str {
    match (object_type, tag) {
        ("_General", "a") => "Sys_ObjectID",
        ("_General", "b") => "Identification_UniqueOrganID",
        ("_General", "c") => "Identification_Name",
        ("_General", "e") => "OrganInfo_Location",
        ("_General", "f") => "OrganInfo_Builder",
        ("_General", "g") => "OrganInfo_BuildDate",
        ("_General", "h") => "OrganInfo_Comments",
        ("_General", "i") => "OrganInfo_InstallationPackageID",
        ("_General", "z") => "Control_FileIsCompacted_AlwaysSetThisToNIfEditingManually",
        ("_General", "b1") => "AudioOut_AmplitudeLevelAdjustDecibels",

        ("Division", "a") => "DivisionID",
        ("Division", "b") => "Name",
        ("Division", "d") => "InpGen_NumberOfInputs",
        ("Division", "e") => "InpGen_MIDINoteNumberOfFirstInput",

        ("Keyboard", "a") => "KeyboardID",
        ("Keyboard", "b") => "Name",
        ("Keyboard", "h") => "KeyGen_NumberOfKeys",
        ("Keyboard", "i") => "KeyGen_MIDINoteNumberOfFirstKey",
        ("Keyboard", "x") => "Hint_PrimaryAssociatedDivisionID",

        ("Stop", "a") => "StopID",
        ("Stop", "b") => "Name",
        ("Stop", "c") => "DivisionID",
        ("Stop", "d") => "ControllingSwitchID",
        ("Stop", "f") => "Hint_PrimaryAssociatedRankID",

        ("StopRank", "a") => "StopID",
        ("StopRank", "b") => "Name",
        ("StopRank", "d") => "RankID",
        ("StopRank", "h") => "MIDINoteNumOfFirstMappedDivisionInputNode",
        ("StopRank", "i") => "NumberOfMappedDivisionInputNodes",
        ("StopRank", "j") => "MIDINoteNumIncrementFromDivisionToRank",

        ("Rank", "a") => "RankID",
        ("Rank", "b") => "Name",

        ("Sample", "a") => "SampleID",
        ("Sample", "b") => "InstallationPackageID",
        ("Sample", "c") => "SampleFilename",
        ("Sample", "e") => "Pitch_RankBasePitch64ftHarmonicNum",
        ("Sample", "f") => "Pitch_NormalMIDINoteNumber",
        ("Sample", "g") => "Pitch_ExactSamplePitch",
        ("Sample", "h") => "LicenceSerialNumRequiredForSampleFile",

        ("Pipe_SoundEngine01", "a") => "PipeID",
        ("Pipe_SoundEngine01", "b") => "RankID",
        ("Pipe_SoundEngine01", "d") => "NormalMIDINoteNumber",
        ("Pipe_SoundEngine01", "g") => "Pitch_Tempered_BaseTuningDeviation",
        ("Pipe_SoundEngine01", "n") => "VirtualOutputPos_XPosMetres",
        ("Pipe_SoundEngine01", "p") => "VirtualOutputPos_YPosMetres",
        ("Pipe_SoundEngine01", "q") => "VirtualOutputPos_ZPosMetres",
        ("Pipe_SoundEngine01", "r") => "WindSupply_SourceWindCompartmentID",

        ("Pipe_SoundEngine01_Layer", "a") => "LayerID",
        ("Pipe_SoundEngine01_Layer", "b") => "PipeID",
        ("Pipe_SoundEngine01_Layer", "c") => "PipeLayerNumber",
        ("Pipe_SoundEngine01_Layer", "h") => "AmpLvl_LevelAdjustDecibels",
        ("Pipe_SoundEngine01_Layer", "t") => "PitchLvl_DetuningPercentSemitones",

        ("Pipe_SoundEngine01_AttackSample", "a") => "UniqueID",
        ("Pipe_SoundEngine01_AttackSample", "b") => "LayerID",
        ("Pipe_SoundEngine01_AttackSample", "c") => "SampleID",
        ("Pipe_SoundEngine01_AttackSample", "h") => "AttackSelCriteria_HighestVelocity",
        ("Pipe_SoundEngine01_AttackSample", "i") => "AttackSelCriteria_MinTimeSincePrevPipeCloseMs",
        ("Pipe_SoundEngine01_AttackSample", "j") => "AttackSelCriteria_HighestCtsCtrlValue",
        ("Pipe_SoundEngine01_AttackSample", "k") => "LoopCrossfadeLengthInSrcSampleMs",

        ("Pipe_SoundEngine01_ReleaseSample", "a") => "UniqueID",
        ("Pipe_SoundEngine01_ReleaseSample", "b") => "LayerID",
        ("Pipe_SoundEngine01_ReleaseSample", "c") => "SampleID",
        ("Pipe_SoundEngine01_ReleaseSample", "n") => "ReleaseCrossfadeLengthMs",
        ("Pipe_SoundEngine01_ReleaseSample", "q") => "ReleaseSelCriteria_LatestKeyReleaseTimeMs",
        ("Pipe_SoundEngine01_ReleaseSample", "r") => "ReleaseSelCriteria_HighestCtsCtrlValue",

        ("Enclosure", "a") => "EnclosureID",
        ("Enclosure", "b") => "Name",
        ("Enclosure", "c") => "ShutterPositionContinuousControlID",

        ("EnclosurePipe", "a") => "EnclosureID",
        ("EnclosurePipe", "b") => "PipeID",
        ("EnclosurePipe", "c") => "FiltParamWhenClsd_OverallAttnDb",
        ("EnclosurePipe", "d") => "FiltParamWhenClsd_MaxFreqHz",
        ("EnclosurePipe", "e") => "FiltParamWhenClsd_MinFreqHz",
        ("EnclosurePipe", "f") => "FiltParamWhenClsd_ExtraAttnAtMinDb",

        ("WindCompartment", "a") => "WindCompartmentID",
        ("WindCompartment", "b") => "Name",

        ("Tremulant", "a") => "TremulantID",
        ("Tremulant", "b") => "Name",
        ("Tremulant", "d") => "FrequencyWhenEngagedHz",
        ("Tremulant", "f") => "StartRatePercent",
        ("Tremulant", "g") => "StopRatePercent",

        ("Switch", "a") => "SwitchID",
        ("Switch", "b") => "Name",
        ("Switch", "e") => "DefaultToEngaged",

        ("KeyAction", "a") => "SourceKeyboardID",
        ("KeyAction", "b") => "DestIsKeyboardNotDivision",
        ("KeyAction", "c") => "DestKeyboardID",
        ("KeyAction", "d") => "DestDivisionID",
        ("KeyAction", "e") => "Name",
        ("KeyAction", "f") => "ConditionSwitchID",
        ("KeyAction", "l") => "MIDINoteNumOfFirstSourceKey",
        ("KeyAction", "m") => "NumberOfKeys",
        ("KeyAction", "n") => "MIDINoteNumberIncrement",

        _ => tag,
    }
}

/// Resolve a Hauptwerk sample filename relative to `base_dir` and
/// `OrganInstallationPackages/NNNNNN/` (supporting Windows `\` and case-tolerant lookup).
fn resolve_hw_sample_path(base_dir: &Path, pkg_id: Option<&str>, raw_rel: &str) -> PathBuf {
    let cleaned = raw_rel.replace('\\', "/");
    let rel = cleaned.trim_start_matches("./");

    // 1. Direct relative to XML directory
    let direct = base_dir.join(rel);
    if direct.exists() {
        return direct;
    }

    // 2. Relative to parent (`../OrganInstallationPackages/NNNNNN/...`)
    if let Some(parent) = base_dir.parent() {
        let up = parent.join(rel);
        if up.exists() {
            return up;
        }
        if let Some(pkg) = pkg_id {
            let padded = format!("{:0>6}", pkg.trim());
            let pkg_path = parent
                .join("OrganInstallationPackages")
                .join(&padded)
                .join(rel);
            if pkg_path.exists() {
                return pkg_path;
            }
            let same_dir_pkg = base_dir
                .join("OrganInstallationPackages")
                .join(&padded)
                .join(rel);
            if same_dir_pkg.exists() {
                return same_dir_pkg;
            }
        }
    }

    // 3. Case-insensitive path walk fallback from base_dir
    let mut cur = base_dir.to_path_buf();
    for comp in Path::new(rel).components() {
        let name = comp.as_os_str().to_string_lossy();
        let next = cur.join(comp);
        if next.exists() {
            cur = next;
        } else if let Ok(entries) = std::fs::read_dir(&cur) {
            if let Some(found) = entries.flatten().find(|e| {
                e.file_name()
                    .to_string_lossy()
                    .eq_ignore_ascii_case(&name)
            }) {
                cur = found.path();
            } else {
                cur = next;
            }
        } else {
            cur = next;
        }
    }
    cur
}

fn parse_f64(row: &Row, key: &str, default: f64) -> f64 {
    row.get(key)
        .and_then(|s| s.trim().parse::<f64>().ok())
        .unwrap_or(default)
}

fn parse_u32(row: &Row, key: &str) -> Option<u32> {
    row.get(key).and_then(|s| s.trim().parse::<u32>().ok())
}

fn parse_i32(row: &Row, key: &str, default: i32) -> i32 {
    row.get(key)
        .and_then(|s| s.trim().parse::<i32>().ok())
        .unwrap_or(default)
}

fn parse_bool_yn(row: &Row, key: &str) -> bool {
    row.get(key).is_some_and(|v| {
        let t = v.trim();
        t.eq_ignore_ascii_case("Y") || t.eq_ignore_ascii_case("true") || t == "1"
    })
}

/// Import an unencrypted Hauptwerk XML organ definition (expanded, compact, or CODM)
/// into Schwellwerk's typed `OrganDefinition` IR with a complete `ImportReport`.
pub fn import_hauptwerk_xml(
    path: impl AsRef<Path>,
) -> Result<(OrganDefinition, ImportReport), HauptwerkError> {
    let path = path.as_ref();
    let bytes = std::fs::read(path).map_err(|source| HauptwerkError::Io {
        path: path.display().to_string(),
        source,
    })?;
    let base_dir = path.parent().unwrap_or_else(|| Path::new("."));
    import_hauptwerk_xml_bytes(&bytes, base_dir, &path.display().to_string())
}

pub fn import_hauptwerk_xml_bytes(
    bytes: &[u8],
    base_dir: &Path,
    display_path: &str,
) -> Result<(OrganDefinition, ImportReport), HauptwerkError> {
    // Reject .hbx / non-XML encrypted binaries immediately without attempting decryption.
    let trimmed = bytes
        .strip_prefix(&[0xEF, 0xBB, 0xBF])
        .unwrap_or(bytes);
    let head = String::from_utf8_lossy(&trimmed[..trimmed.len().min(256)]);
    let head_trim = head.trim_start();
    if !(head_trim.starts_with("<?xml") || head_trim.starts_with("<Hauptwerk")) {
        return Err(HauptwerkError::EncryptedOrgan(display_path.to_owned()));
    }

    let xml_str = match std::str::from_utf8(trimmed) {
        Ok(s) => std::borrow::Cow::Borrowed(s),
        Err(_) => std::borrow::Cow::Owned(trimmed.iter().map(|&b| b as char).collect()),
    };

    let mut reader = Reader::from_str(&xml_str);
    reader.config_mut().trim_text(true);

    let mut is_hauptwerk = false;
    let mut file_format = String::new();
    let mut file_version = String::new();

    // Parsed ObjectList tables: ObjectType -> Vec<Row>
    let mut tables: HashMap<String, Vec<Row>> = HashMap::new();
    let mut current_table: Option<String> = None;
    let mut current_row: Option<Row> = None;
    let mut current_field: Option<String> = None;
    let mut depth: usize = 0;

    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                depth += 1;
                let tag = String::from_utf8_lossy(e.name().as_ref()).into_owned();
                if depth == 1 && tag == "Hauptwerk" {
                    is_hauptwerk = true;
                    for attr in e.attributes().flatten() {
                        let k = String::from_utf8_lossy(attr.key.as_ref()).into_owned();
                        let v = attr.unescape_value().unwrap_or_default().into_owned();
                        if k == "FileFormat" {
                            file_format = v;
                        } else if k == "FileFormatVersion" {
                            file_version = v;
                        }
                    }
                } else if depth == 2 && tag == "ObjectList" {
                    let mut obj_type = String::new();
                    for attr in e.attributes().flatten() {
                        if attr.key.as_ref() == b"ObjectType" {
                            obj_type = attr.unescape_value().unwrap_or_default().into_owned();
                        }
                    }
                    if !obj_type.is_empty() {
                        current_table = Some(obj_type);
                    }
                } else if depth == 3 && current_table.is_some() {
                    current_row = Some(Row::new());
                } else if depth == 4 && current_row.is_some() {
                    current_field = Some(tag);
                }
            }
            Ok(Event::Text(t)) => {
                if depth == 4
                    && let (Some(tbl), Some(row), Some(field)) =
                        (&current_table, &mut current_row, &current_field)
                {
                    let val = t.unescape().unwrap_or_default().into_owned();
                    let canonical = expand_compact_tag(tbl, field).to_owned();
                    row.insert(canonical, val);
                }
            }
            Ok(Event::End(_)) => {
                if depth == 4 {
                    current_field = None;
                } else if depth == 3 {
                    if let (Some(tbl), Some(row)) = (&current_table, current_row.take()) {
                        tables.entry(tbl.clone()).or_default().push(row);
                    }
                } else if depth == 2 {
                    current_table = None;
                }
                depth = depth.saturating_sub(1);
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(HauptwerkError::Xml(e.to_string())),
            _ => {}
        }
    }

    if !is_hauptwerk {
        return Err(HauptwerkError::NotHauptwerkXml);
    }

    let mut report = ImportReport::default();
    report.total_sections = tables.values().map(|v| v.len()).sum();

    let is_codm = file_format.eq_ignore_ascii_case("CustomOrgan");
    if is_codm {
        return build_codm_organ(&tables, base_dir, &file_version, report);
    }

    build_full_or_compact_organ(&tables, base_dir, &file_version, report)
}

fn build_full_or_compact_organ(
    tables: &HashMap<String, Vec<Row>>,
    base_dir: &Path,
    file_version: &str,
    mut report: ImportReport,
) -> Result<(OrganDefinition, ImportReport), HauptwerkError> {
    let mut organ = OrganDefinition::default();
    organ.metadata.source_format = format!("Hauptwerk XML ({file_version})");
    organ.metadata.acoustics = AcousticsKind::Wet;

    // 1. _General
    if let Some(gen_row) = tables.get("_General").and_then(|v| v.first()) {
        organ.metadata.name = gen_row
            .get("Identification_Name")
            .cloned()
            .unwrap_or_else(|| "Untitled Hauptwerk Organ".into());
        organ.metadata.builder = gen_row
            .get("OrganInfo_Builder")
            .cloned()
            .unwrap_or_default();
        organ.metadata.recording_details = gen_row
            .get("OrganInfo_Comments")
            .cloned()
            .unwrap_or_default();
        organ.voicing.gain_db = parse_f64(gen_row, "AudioOut_AmplitudeLevelAdjustDecibels", 0.0) as f32;
    }

    // 2. Switches (default engaged state lookup)
    let mut switch_default_on: HashMap<u32, bool> = HashMap::new();
    for row in tables.get("Switch").into_iter().flatten() {
        if let Some(id) = parse_u32(row, "SwitchID") {
            switch_default_on.insert(id, parse_bool_yn(row, "DefaultToEngaged"));
        }
    }

    // 3. Samples (check for .hbw encryption & licence serial warnings)
    struct HwSample {
        path: PathBuf,
    }
    let mut sample_map: HashMap<u32, HwSample> = HashMap::new();
    let mut licensed_count = 0usize;
    for row in tables.get("Sample").into_iter().flatten() {
        let Some(sid) = parse_u32(row, "SampleID") else {
            continue;
        };
        let Some(fname) = row.get("SampleFilename") else {
            continue;
        };
        let lower = fname.to_ascii_lowercase();
        if lower.ends_with(".hbw") || lower.ends_with(".hbx") {
            return Err(HauptwerkError::EncryptedSample(fname.clone()));
        }
        if parse_u32(row, "LicenceSerialNumRequiredForSampleFile").unwrap_or(0) != 0 {
            licensed_count += 1;
        }
        let pkg = row.get("InstallationPackageID").map(|s| s.as_str());
        let resolved = resolve_hw_sample_path(base_dir, pkg, fname);
        sample_map.insert(sid, HwSample { path: resolved });
    }
    if licensed_count > 0 {
        report.warnings.push(format!(
            "{licensed_count} sample rows declare LicenceSerialNumRequiredForSampleFile != 0"
        ));
    }

    // 4. Enclosures & EnclosurePipe aggregate closed attenuation
    let mut enc_pipe_stats: HashMap<u32, (f32, f32, usize)> = HashMap::new();
    let mut pipe_to_enclosures: HashMap<u32, Vec<u16>> = HashMap::new();
    for row in tables.get("EnclosurePipe").into_iter().flatten() {
        if let (Some(eid), Some(pid)) = (parse_u32(row, "EnclosureID"), parse_u32(row, "PipeID")) {
            let attn = parse_f64(row, "FiltParamWhenClsd_OverallAttnDb", -14.0) as f32;
            let extra = parse_f64(row, "FiltParamWhenClsd_ExtraAttnAtMinDb", -10.0) as f32;
            let e = enc_pipe_stats.entry(eid).or_insert((0.0, 0.0, 0));
            e.0 += attn;
            e.1 += extra;
            e.2 += 1;
            pipe_to_enclosures.entry(pid).or_default().push(eid as u16);
        }
    }
    for row in tables.get("Enclosure").into_iter().flatten() {
        if let Some(eid) = parse_u32(row, "EnclosureID") {
            let name = row
                .get("Name")
                .cloned()
                .unwrap_or_else(|| format!("Enclosure {eid}"));
            let (avg_attn, avg_extra) = enc_pipe_stats
                .get(&eid)
                .filter(|s| s.2 > 0)
                .map(|s| (s.0 / s.2 as f32, s.1 / s.2 as f32))
                .unwrap_or((-14.0, -10.0));
            let min_amp = 10.0_f32.powf((avg_attn.min(-1.0)) / 20.0).clamp(0.05, 0.95);
            organ.enclosures.push(EnclosureDefinition {
                id: eid as u16,
                name,
                min_amplitude: min_amp,
                default_position: 1.0,
                low_shelf_attenuation_db: None,
                low_shelf_hz: None,
                high_shelf_attenuation_db: Some(avg_extra.min(-4.0)),
                high_shelf_hz: Some(850.0),
            });
            report.enclosures_imported += 1;
        }
    }

    // 5. Tremulants
    for row in tables.get("Tremulant").into_iter().flatten() {
        if let Some(tid) = parse_u32(row, "TremulantID") {
            let name = row
                .get("Name")
                .cloned()
                .unwrap_or_else(|| format!("Tremulant {tid}"));
            let freq_hz = parse_f64(row, "FrequencyWhenEngagedHz", 4.5).max(0.5) as f32;
            organ.tremulants.push(TremulantDefinition {
                id: tid as u16,
                name,
                kind: TremulantKind::Synth {
                    period_ms: 1000.0 / freq_hz,
                    start_rate: parse_f64(row, "StartRatePercent", 50.0) as f32,
                    stop_rate: parse_f64(row, "StopRatePercent", 50.0) as f32,
                    amp_mod_depth_pct: 6.0,
                },
                default_engaged: false,
            });
            report.tremulants_imported += 1;
        }
    }

    // 6. Wind compartments -> WindchestDefinition
    let mut windchest_map: HashMap<u16, usize> = HashMap::new();
    for row in tables.get("WindCompartment").into_iter().flatten() {
        if let Some(wid) = parse_u32(row, "WindCompartmentID") {
            let id = wid as u16;
            windchest_map.insert(id, organ.windchests.len());
            organ.windchests.push(WindchestDefinition {
                id,
                name: row
                    .get("Name")
                    .cloned()
                    .unwrap_or_else(|| format!("WindCompartment {id}")),
                voicing: VoicingParams::default(),
                enclosures: Vec::new(),
                tremulants: Vec::new(),
            });
            report.windchests_imported += 1;
        }
    }
    if organ.windchests.is_empty() {
        windchest_map.insert(1, 0);
        organ.windchests.push(WindchestDefinition {
            id: 1,
            name: "Main Windchest".into(),
            voicing: VoicingParams::default(),
            enclosures: Vec::new(),
            tremulants: Vec::new(),
        });
        report.windchests_imported = 1;
    }

    // 7. Divisions & Keyboards -> Manuals
    let mut div_to_manual: HashMap<u32, u16> = HashMap::new();
    let mut kbd_to_manual: HashMap<u32, u16> = HashMap::new();
    let keyboards = tables.get("Keyboard").cloned().unwrap_or_default();
    let divisions = tables.get("Division").cloned().unwrap_or_default();

    if !keyboards.is_empty() {
        for (idx, row) in keyboards.iter().enumerate() {
            let kid = parse_u32(row, "KeyboardID").unwrap_or((idx + 1) as u32);
            let name = row
                .get("Name")
                .cloned()
                .unwrap_or_else(|| format!("Manual {kid}"));
            let is_pedal = name.to_ascii_lowercase().contains("pedal") || name.to_ascii_lowercase().starts_with("ped");
            let manual_id = if is_pedal { 0u16 } else { (idx + 1) as u16 };
            let first_midi = parse_u32(row, "KeyGen_MIDINoteNumberOfFirstKey").unwrap_or(36) as u8;
            let num_keys = parse_u32(row, "KeyGen_NumberOfKeys").unwrap_or(if is_pedal { 32 } else { 61 }) as u16;
            kbd_to_manual.insert(kid, manual_id);
            if let Some(div_id) = parse_u32(row, "Hint_PrimaryAssociatedDivisionID") {
                div_to_manual.insert(div_id, manual_id);
            }
            organ.manuals.push(ManualDefinition {
                id: manual_id,
                name,
                first_midi_note: first_midi,
                num_logical_keys: num_keys,
                first_accessible_key_index: 0,
                num_accessible_keys: num_keys,
                stops: Vec::new(),
                couplers: Vec::new(),
            });
            report.manuals_imported += 1;
        }
    }
    // Ensure any unmapped Division also gets a Manual entry.
    for row in &divisions {
        if let Some(did) = parse_u32(row, "DivisionID")
            && !div_to_manual.contains_key(&did)
        {
            let name = row
                .get("Name")
                .cloned()
                .unwrap_or_else(|| format!("Division {did}"));
            let is_pedal = name.to_ascii_lowercase().contains("pedal");
            let manual_id = if is_pedal && organ.manual(0).is_none() {
                0u16
            } else {
                organ.manuals.iter().map(|m| m.id).max().unwrap_or(0) + 1
            };
            let first_midi = parse_u32(row, "InpGen_MIDINoteNumberOfFirstInput").unwrap_or(36) as u8;
            let num_keys = parse_u32(row, "InpGen_NumberOfInputs").unwrap_or(61) as u16;
            div_to_manual.insert(did, manual_id);
            organ.manuals.push(ManualDefinition {
                id: manual_id,
                name,
                first_midi_note: first_midi,
                num_logical_keys: num_keys,
                first_accessible_key_index: 0,
                num_accessible_keys: num_keys,
                stops: Vec::new(),
                couplers: Vec::new(),
            });
            report.manuals_imported += 1;
        }
    }

    // 8. Pipe layers, attacks, releases indexed by LayerID / PipeID
    struct LayerRow {
        pipe_id: u32,
        layer_num: u32,
        gain_db: f32,
        detune_cents: f64,
    }
    let mut layer_map: HashMap<u32, LayerRow> = HashMap::new();
    for row in tables.get("Pipe_SoundEngine01_Layer").into_iter().flatten() {
        if let (Some(lid), Some(pid)) = (parse_u32(row, "LayerID"), parse_u32(row, "PipeID")) {
            layer_map.insert(
                lid,
                LayerRow {
                    pipe_id: pid,
                    layer_num: parse_u32(row, "PipeLayerNumber").unwrap_or(1),
                    gain_db: parse_f64(row, "AmpLvl_LevelAdjustDecibels", 0.0) as f32,
                    // Hauptwerk stores detuning in percent of a semitone (= cents!).
                    detune_cents: parse_f64(row, "PitchLvl_DetuningPercentSemitones", 0.0),
                },
            );
        }
    }

    let mut pipe_attacks: HashMap<u32, Vec<SampleRef>> = HashMap::new();
    for row in tables
        .get("Pipe_SoundEngine01_AttackSample")
        .into_iter()
        .flatten()
    {
        let (Some(lid), Some(sid)) = (parse_u32(row, "LayerID"), parse_u32(row, "SampleID")) else {
            continue;
        };
        let Some(layer) = layer_map.get(&lid) else {
            continue;
        };
        // Skip CC-switched alternate layers (e.g., HighestCtsCtrlValue < 127) on primary layer 1.
        if layer.layer_num > 1 {
            continue;
        }
        if parse_u32(row, "AttackSelCriteria_HighestCtsCtrlValue").is_some_and(|v| v < 127) {
            continue;
        }
        let Some(hw_s) = sample_map.get(&sid) else {
            continue;
        };
        let mut sref = SampleRef::new(hw_s.path.clone());
        sref.loop_crossfade_ms = parse_f64(row, "LoopCrossfadeLengthInSrcSampleMs", 0.0) as f32;
        sref.max_time_since_last_release_ms =
            parse_u32(row, "AttackSelCriteria_MinTimeSincePrevPipeCloseMs");
        pipe_attacks.entry(layer.pipe_id).or_default().push(sref);
        report.total_attack_samples += 1;
    }

    let mut pipe_releases: HashMap<u32, Vec<SampleRef>> = HashMap::new();
    for row in tables
        .get("Pipe_SoundEngine01_ReleaseSample")
        .into_iter()
        .flatten()
    {
        let (Some(lid), Some(sid)) = (parse_u32(row, "LayerID"), parse_u32(row, "SampleID")) else {
            continue;
        };
        let Some(layer) = layer_map.get(&lid) else {
            continue;
        };
        if layer.layer_num > 1 {
            continue;
        }
        let Some(hw_s) = sample_map.get(&sid) else {
            continue;
        };
        let mut sref = SampleRef::new(hw_s.path.clone());
        let rel_xf = parse_f64(row, "ReleaseCrossfadeLengthMs", 0.0) as f32;
        if rel_xf > 0.0 {
            sref.release_crossfade_ms = Some(rel_xf);
        }
        let max_hold = parse_i32(row, "ReleaseSelCriteria_LatestKeyReleaseTimeMs", -1);
        if max_hold > 0 && max_hold < 99_999 {
            sref.max_key_press_time_ms = Some(max_hold as u32);
        }
        pipe_releases.entry(layer.pipe_id).or_default().push(sref);
        report.total_release_samples += 1;
    }

    // 9. Ranks & Pipes (preserving 3D VirtualOutputPos_X/Y/ZMetres!)
    let mut pipes_by_rank: HashMap<u32, Vec<&Row>> = HashMap::new();
    for row in tables.get("Pipe_SoundEngine01").into_iter().flatten() {
        if let Some(rid) = parse_u32(row, "RankID") {
            pipes_by_rank.entry(rid).or_default().push(row);
        }
    }

    let mut rank_first_midi: HashMap<u16, u8> = HashMap::new();
    let mut rank_pipe_count: HashMap<u16, u16> = HashMap::new();
    for row in tables.get("Rank").into_iter().flatten() {
        let Some(rid) = parse_u32(row, "RankID") else {
            continue;
        };
        let rank_id = rid as u16;
        let name = row
            .get("Name")
            .cloned()
            .unwrap_or_else(|| format!("Rank {rank_id}"));

        let mut pipe_rows = pipes_by_rank.remove(&rid).unwrap_or_default();
        pipe_rows.sort_by_key(|r| parse_u32(r, "NormalMIDINoteNumber").unwrap_or(60));

        let first_midi = pipe_rows
            .first()
            .and_then(|r| parse_u32(r, "NormalMIDINoteNumber"))
            .unwrap_or(36) as u8;
        let mut rank_wc_id: u16 = organ.windchests.first().map(|w| w.id).unwrap_or(1);

        let mut pipes = Vec::with_capacity(pipe_rows.len());
        for (p_idx, prow) in pipe_rows.iter().enumerate() {
            let pid = parse_u32(prow, "PipeID").unwrap_or(p_idx as u32);
            let midi_note = parse_u32(prow, "NormalMIDINoteNumber")
                .unwrap_or(first_midi as u32 + p_idx as u32) as u8;
            if let Some(wc) = parse_u32(prow, "WindSupply_SourceWindCompartmentID")
                && windchest_map.contains_key(&(wc as u16))
            {
                rank_wc_id = wc as u16;
            }
            if let Some(encs) = pipe_to_enclosures.get(&pid)
                && let Some(&wc_idx) = windchest_map.get(&rank_wc_id)
            {
                for &e_id in encs {
                    if !organ.windchests[wc_idx].enclosures.contains(&e_id) {
                        organ.windchests[wc_idx].enclosures.push(e_id);
                    }
                }
            }

            let mut voicing = VoicingParams::default();
            voicing.pitch_tuning_cents =
                parse_f64(prow, "Pitch_Tempered_BaseTuningDeviation", 0.0);
            if let Some(l) = layer_map.values().find(|l| l.pipe_id == pid && l.layer_num == 1) {
                voicing.gain_db += l.gain_db;
                voicing.pitch_tuning_cents += l.detune_cents;
            }

            let position_m = match (
                prow.get("VirtualOutputPos_XPosMetres")
                    .and_then(|s| s.parse::<f32>().ok()),
                prow.get("VirtualOutputPos_YPosMetres")
                    .and_then(|s| s.parse::<f32>().ok()),
                prow.get("VirtualOutputPos_ZPosMetres")
                    .and_then(|s| s.parse::<f32>().ok()),
            ) {
                (Some(x), Some(y), Some(z)) => Some([x, y, z]),
                _ => None,
            };

            let attacks = pipe_attacks.remove(&pid).unwrap_or_default();
            let releases = pipe_releases.remove(&pid).unwrap_or_default();
            let is_dummy = attacks.is_empty();
            if is_dummy {
                report.dummy_pipes += 1;
            }

            pipes.push(PipeDefinition {
                id: PipeId {
                    rank: rank_id,
                    index: p_idx as u16,
                },
                midi_note,
                voicing,
                midi_key_override: None,
                midi_pitch_fraction_override: None,
                attacks,
                releases,
                borrowed_from: None,
                is_dummy,
                position_m,
            });
            report.total_pipes += 1;
        }

        rank_first_midi.insert(rank_id, first_midi);
        rank_pipe_count.insert(rank_id, pipes.len() as u16);

        organ.ranks.push(RankDefinition {
            id: rank_id,
            name,
            first_midi_note: first_midi,
            windchest_id: rank_wc_id,
            voicing: VoicingParams::default(),
            pipes,
        });
        report.ranks_imported += 1;
    }

    // 10. Stops & StopRank mappings
    let mut stop_ranks_by_stop: HashMap<u32, Vec<&Row>> = HashMap::new();
    for row in tables.get("StopRank").into_iter().flatten() {
        if let Some(sid) = parse_u32(row, "StopID") {
            stop_ranks_by_stop.entry(sid).or_default().push(row);
        }
    }

    for row in tables.get("Stop").into_iter().flatten() {
        let Some(sid) = parse_u32(row, "StopID") else {
            continue;
        };
        let stop_id = sid as u16;
        let name = row
            .get("Name")
            .cloned()
            .unwrap_or_else(|| format!("Stop {stop_id}"));
        let div_id = parse_u32(row, "DivisionID").unwrap_or(1);
        let manual_id = div_to_manual.get(&div_id).copied().unwrap_or(1);
        let default_engaged = parse_u32(row, "ControllingSwitchID")
            .and_then(|sw| switch_default_on.get(&sw).copied())
            .unwrap_or(false);

        let manual_first_midi = organ
            .manual(manual_id)
            .map(|m| m.first_midi_note)
            .unwrap_or(36);

        let mut mappings = Vec::new();
        for sr in stop_ranks_by_stop.get(&sid).into_iter().flatten() {
            let Some(rid) = parse_u32(sr, "RankID") else {
                continue;
            };
            let rank_id = rid as u16;
            let r_first = rank_first_midi.get(&rank_id).copied().unwrap_or(36);
            let r_len = rank_pipe_count.get(&rank_id).copied().unwrap_or(0);
            let first_div_note =
                parse_u32(sr, "MIDINoteNumOfFirstMappedDivisionInputNode").unwrap_or(manual_first_midi as u32)
                    as i32;
            let incr = parse_i32(sr, "MIDINoteNumIncrementFromDivisionToRank", 0);
            let count = parse_u32(sr, "NumberOfMappedDivisionInputNodes")
                .unwrap_or(r_len as u32)
                .min(r_len as u32) as u16;

            let first_key_index = (first_div_note - manual_first_midi as i32).max(0) as u16;
            let first_pipe_index = ((first_div_note + incr) - r_first as i32).max(0) as u16;
            mappings.push(StopRankMapping {
                rank_id,
                first_pipe_index,
                pipe_count: count,
                first_key_index,
            });
        }

        // Fallback if StopRank was omitted but Hint_PrimaryAssociatedRankID is set.
        if mappings.is_empty()
            && let Some(rid) = parse_u32(row, "Hint_PrimaryAssociatedRankID")
        {
            let rank_id = rid as u16;
            let r_len = rank_pipe_count.get(&rank_id).copied().unwrap_or(0);
            if r_len > 0 {
                mappings.push(StopRankMapping {
                    rank_id,
                    first_pipe_index: 0,
                    pipe_count: r_len,
                    first_key_index: 0,
                });
            }
        }

        organ.stops.push(StopDefinition {
            id: stop_id,
            name,
            manual_id,
            default_engaged,
            store_in_divisional: true,
            store_in_general: true,
            mappings,
        });
        if let Some(m) = organ.manuals.iter_mut().find(|m| m.id == manual_id) {
            m.stops.push(stop_id);
        }
        report.stops_imported += 1;
    }

    // 11. KeyAction couplers (inter-manual / octave couplers guarded by a ConditionSwitchID)
    let mut next_coupler_id = 1u16;
    for row in tables.get("KeyAction").into_iter().flatten() {
        let Some(cond_sw) = parse_u32(row, "ConditionSwitchID") else {
            continue;
        };
        if cond_sw == 0 {
            continue;
        }
        let src_kbd = parse_u32(row, "SourceKeyboardID").unwrap_or(1);
        let src_m = kbd_to_manual.get(&src_kbd).copied().unwrap_or(1);
        let dest_is_kbd = parse_bool_yn(row, "DestIsKeyboardNotDivision");
        let dst_m = if dest_is_kbd {
            parse_u32(row, "DestKeyboardID")
                .and_then(|k| kbd_to_manual.get(&k).copied())
                .unwrap_or(src_m)
        } else {
            parse_u32(row, "DestDivisionID")
                .and_then(|d| div_to_manual.get(&d).copied())
                .unwrap_or(src_m)
        };
        let shift = parse_i32(row, "MIDINoteNumberIncrement", 0).clamp(-24, 24) as i8;
        let first_note = parse_u32(row, "MIDINoteNumOfFirstSourceKey").unwrap_or(0) as u8;
        let num_keys = parse_u32(row, "NumberOfKeys").unwrap_or(127) as u8;
        let cid = next_coupler_id;
        next_coupler_id += 1;
        let name = row
            .get("Name")
            .cloned()
            .unwrap_or_else(|| format!("Coupler {src_m} -> {dst_m}"));

        organ.couplers.push(CouplerDefinition {
            id: cid,
            name,
            source_manual: src_m,
            destination_manual: dst_m,
            destination_keyshift: shift,
            unison_off: false,
            kind: CouplerKind::Normal,
            key_window_midi: (first_note, first_note.saturating_add(num_keys)),
            couple_to_subsequent_intermanual: true,
            couple_to_subsequent_intramanual: false,
            default_engaged: switch_default_on.get(&cond_sw).copied().unwrap_or(false),
        });
        if let Some(m) = organ.manuals.iter_mut().find(|m| m.id == src_m) {
            m.couplers.push(cid);
        }
        report.couplers_imported += 1;
    }

    Ok((organ, report))
}

/// Compile a Hauptwerk CODM (`.CustomOrgan_Hauptwerk_xml`, `FileFormat="CustomOrgan"`)
/// definition into `OrganDefinition`.
fn build_codm_organ(
    tables: &HashMap<String, Vec<Row>>,
    base_dir: &Path,
    file_version: &str,
    mut report: ImportReport,
) -> Result<(OrganDefinition, ImportReport), HauptwerkError> {
    let mut organ = OrganDefinition::default();
    organ.metadata.source_format = format!("Hauptwerk CODM ({file_version})");
    organ.metadata.acoustics = AcousticsKind::Wet;

    if let Some(g) = tables.get("_General").and_then(|v| v.first()) {
        organ.metadata.name = g
            .get("Identification_Name")
            .or_else(|| g.get("Name"))
            .cloned()
            .unwrap_or_else(|| "Custom Hauptwerk Organ (CODM)".into());
        organ.metadata.builder = g.get("OrganInfo_Builder").cloned().unwrap_or_default();
    }

    organ.windchests.push(WindchestDefinition {
        id: 1,
        name: "Main Windchest".into(),
        voicing: VoicingParams::default(),
        enclosures: Vec::new(),
        tremulants: Vec::new(),
    });
    report.windchests_imported = 1;

    // CODM Divisions/Keyboards
    for (idx, row) in tables
        .get("Division")
        .or_else(|| tables.get("Keyboard"))
        .into_iter()
        .flatten()
        .enumerate()
    {
        let id = parse_u32(row, "DivisionID")
            .or_else(|| parse_u32(row, "KeyboardID"))
            .unwrap_or((idx + 1) as u32) as u16;
        let name = row
            .get("Name")
            .cloned()
            .unwrap_or_else(|| format!("Manual {id}"));
        let first_midi = parse_u32(row, "FirstMIDINoteNumber")
            .or_else(|| parse_u32(row, "KeyGen_MIDINoteNumberOfFirstKey"))
            .unwrap_or(36) as u8;
        let num_keys = parse_u32(row, "NumberOfKeys")
            .or_else(|| parse_u32(row, "KeyGen_NumberOfKeys"))
            .unwrap_or(61) as u16;
        organ.manuals.push(ManualDefinition {
            id,
            name,
            first_midi_note: first_midi,
            num_logical_keys: num_keys,
            first_accessible_key_index: 0,
            num_accessible_keys: num_keys,
            stops: Vec::new(),
            couplers: Vec::new(),
        });
        report.manuals_imported += 1;
    }
    if organ.manuals.is_empty() {
        organ.manuals.push(ManualDefinition {
            id: 1,
            name: "Manual I".into(),
            first_midi_note: 36,
            num_logical_keys: 61,
            first_accessible_key_index: 0,
            num_accessible_keys: 61,
            stops: Vec::new(),
            couplers: Vec::new(),
        });
        report.manuals_imported = 1;
    }

    // CODM Ranks generate virtual pipes across [FirstMIDINoteNumber .. +NumberOfPipes)
    // from a sample folder + naming pattern (e.g. 036-C.wav ... 096-C.wav).
    let note_names = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ];
    for (idx, row) in tables.get("Rank").into_iter().flatten().enumerate() {
        let rank_id = parse_u32(row, "RankID").unwrap_or((idx + 1) as u32) as u16;
        let name = row
            .get("Name")
            .cloned()
            .unwrap_or_else(|| format!("Rank {rank_id}"));
        let first_midi = parse_u32(row, "FirstMIDINoteNumber").unwrap_or(36) as u8;
        let pipe_count = parse_u32(row, "NumberOfPipes").unwrap_or(61) as u16;
        let folder = row
            .get("SampleFolder")
            .or_else(|| row.get("PipeSampleFolder"))
            .cloned()
            .unwrap_or_default();
        let pkg = row.get("InstallationPackageID").map(|s| s.as_str());
        let gain_36 = parse_f64(row, "PipeMIDINoteNum036_AmpLevelAdjustDb", 0.0) as f32;
        let gain_96 = parse_f64(row, "PipeMIDINoteNum096_AmpLevelAdjustDb", gain_36 as f64) as f32;

        let mut pipes = Vec::with_capacity(pipe_count as usize);
        for i in 0..pipe_count {
            let midi = first_midi.saturating_add(i as u8);
            let frac = ((midi as f32 - 36.0) / 60.0).clamp(0.0, 1.0);
            let interp_gain = gain_36 + (gain_96 - gain_36) * frac;
            let nname = note_names[(midi % 12) as usize];
            let rel_file = if folder.is_empty() {
                format!("{midi:03}-{nname}.wav")
            } else {
                format!("{}/{midi:03}-{nname}.wav", folder.trim_end_matches(['/', '\\']))
            };
            let resolved = resolve_hw_sample_path(base_dir, pkg, &rel_file);
            let mut voicing = VoicingParams::default();
            voicing.gain_db = interp_gain;
            pipes.push(PipeDefinition {
                id: PipeId {
                    rank: rank_id,
                    index: i,
                },
                midi_note: midi,
                voicing,
                midi_key_override: None,
                midi_pitch_fraction_override: None,
                attacks: vec![SampleRef::new(resolved)],
                releases: Vec::new(),
                borrowed_from: None,
                is_dummy: false,
                position_m: None,
            });
            report.total_pipes += 1;
            report.total_attack_samples += 1;
        }

        let manual_id = parse_u32(row, "DivisionID")
            .map(|d| d as u16)
            .unwrap_or_else(|| organ.manuals[0].id);
        organ.ranks.push(RankDefinition {
            id: rank_id,
            name: name.clone(),
            first_midi_note: first_midi,
            windchest_id: 1,
            voicing: VoicingParams::default(),
            pipes,
        });
        report.ranks_imported += 1;

        let stop_id = rank_id;
        organ.stops.push(StopDefinition {
            id: stop_id,
            name,
            manual_id,
            default_engaged: false,
            store_in_divisional: true,
            store_in_general: true,
            mappings: vec![StopRankMapping {
                rank_id,
                first_pipe_index: 0,
                pipe_count,
                first_key_index: 0,
            }],
        });
        if let Some(m) = organ.manuals.iter_mut().find(|m| m.id == manual_id) {
            m.stops.push(stop_id);
        }
        report.stops_imported += 1;
    }

    Ok((organ, report))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imports_compact_hauptwerk_xml_with_3d_positions_and_releases() {
        let xml = br#"<?xml version="1.0" encoding="UTF-8"?>
<Hauptwerk FileFormat="Organ" FileFormatVersion="4.20014">
  <ObjectList ObjectType="_General">
    <o><c>Test Compact Organ</c><f>Arp Schnitger</f><b1>-3.0</b1></o>
  </ObjectList>
  <ObjectList ObjectType="Division">
    <o><a>1</a><b>Hauptwerk</b><d>61</d><e>36</e></o>
  </ObjectList>
  <ObjectList ObjectType="Keyboard">
    <o><a>1</a><b>Manual I</b><h>61</h><i>36</i><x>1</x></o>
  </ObjectList>
  <ObjectList ObjectType="WindCompartment">
    <o><a>1</a><b>Main Chest</b></o>
  </ObjectList>
  <ObjectList ObjectType="Enclosure">
    <o><a>1</a><b>Swell</b></o>
  </ObjectList>
  <ObjectList ObjectType="EnclosurePipe">
    <o><a>1</a><b>100</b><c>-16.0</c><f>-12.0</f></o>
  </ObjectList>
  <ObjectList ObjectType="Rank">
    <o><a>1</a><b>Principal 8</b></o>
  </ObjectList>
  <ObjectList ObjectType="Sample">
    <o><a>10</a><b>001234</b><c>Pipe\060-C.wav</c><f>60</f></o>
    <o><a>11</a><b>001234</b><c>Pipe\rel00150\060-C.wav</c><f>60</f></o>
  </ObjectList>
  <ObjectList ObjectType="Pipe_SoundEngine01">
    <o><a>100</a><b>1</b><d>60</d><g>1.5</g><n>-1.25</n><p>4.0</p><q>3.2</q><r>1</r></o>
  </ObjectList>
  <ObjectList ObjectType="Pipe_SoundEngine01_Layer">
    <o><a>1000</a><b>100</b><c>1</c><h>-1.5</h><t>2.0</t></o>
  </ObjectList>
  <ObjectList ObjectType="Pipe_SoundEngine01_AttackSample">
    <o><a>1</a><b>1000</b><c>10</c><k>12.0</k></o>
  </ObjectList>
  <ObjectList ObjectType="Pipe_SoundEngine01_ReleaseSample">
    <o><a>2</a><b>1000</b><c>11</c><n>18.0</n><q>150</q></o>
  </ObjectList>
  <ObjectList ObjectType="Stop">
    <o><a>1</a><b>Principal 8'</b><c>1</c></o>
  </ObjectList>
  <ObjectList ObjectType="StopRank">
    <o><a>1</a><d>1</d><h>60</h><i>1</i><j>0</j></o>
  </ObjectList>
</Hauptwerk>"#;

        let (organ, report) = import_hauptwerk_xml_bytes(xml, Path::new("/tmp"), "test.xml").unwrap();
        assert_eq!(organ.metadata.name, "Test Compact Organ");
        assert_eq!(organ.metadata.builder, "Arp Schnitger");
        assert_eq!(report.ranks_imported, 1);
        assert_eq!(report.stops_imported, 1);
        assert_eq!(report.enclosures_imported, 1);
        let pipe = &organ.ranks[0].pipes[0];
        assert_eq!(pipe.midi_note, 60);
        assert_eq!(pipe.position_m, Some([-1.25, 4.0, 3.2]));
        assert!((pipe.voicing.gain_db - (-1.5)).abs() < 1e-4);
        assert!((pipe.voicing.pitch_tuning_cents - 3.5).abs() < 1e-4);
        assert_eq!(pipe.attacks.len(), 1);
        assert_eq!(pipe.releases.len(), 1);
        assert_eq!(pipe.releases[0].max_key_press_time_ms, Some(150));
        assert_eq!(pipe.releases[0].release_crossfade_ms, Some(18.0));
        assert!(organ.windchests[0].enclosures.contains(&1));
    }

    #[test]
    fn imports_codm_custom_organ_and_interpolates_voicing() {
        let codm = br#"<?xml version="1.0" encoding="UTF-8"?>
<Hauptwerk FileFormat="CustomOrgan" FileFormatVersion="8.0">
  <ObjectList ObjectType="_General">
    <General><Identification_Name>My CODM Organ</Identification_Name></General>
  </ObjectList>
  <ObjectList ObjectType="Rank">
    <Rank>
      <RankID>1</RankID>
      <Name>Gedackt 8</Name>
      <FirstMIDINoteNumber>36</FirstMIDINoteNumber>
      <NumberOfPipes>13</NumberOfPipes>
      <SampleFolder>Gedackt8</SampleFolder>
      <PipeMIDINoteNum036_AmpLevelAdjustDb>-6.0</PipeMIDINoteNum036_AmpLevelAdjustDb>
      <PipeMIDINoteNum096_AmpLevelAdjustDb>0.0</PipeMIDINoteNum096_AmpLevelAdjustDb>
    </Rank>
  </ObjectList>
</Hauptwerk>"#;
        let (organ, report) = import_hauptwerk_xml_bytes(codm, Path::new("/tmp"), "codm.xml").unwrap();
        assert_eq!(organ.metadata.name, "My CODM Organ");
        assert_eq!(report.total_pipes, 13);
        assert!((organ.ranks[0].pipes[0].voicing.gain_db - (-6.0)).abs() < 1e-4);
        assert!(organ.ranks[0].pipes[12].voicing.gain_db > -5.0);
    }

    #[test]
    fn rejects_encrypted_hbx_and_hbw_inputs() {
        let fake_hbx = b"\x00\xFF\x12\x34ENCRYPTED_BINARY_BLOB";
        assert!(matches!(
            import_hauptwerk_xml_bytes(fake_hbx, Path::new("/tmp"), "organ.hbx"),
            Err(HauptwerkError::EncryptedOrgan(_))
        ));

        let xml_with_hbw = br#"<?xml version="1.0"?>
<Hauptwerk FileFormat="Organ" FileFormatVersion="5.0">
  <ObjectList ObjectType="Sample">
    <Sample><SampleID>1</SampleID><SampleFilename>060-C.hbw</SampleFilename></Sample>
  </ObjectList>
</Hauptwerk>"#;
        assert!(matches!(
            import_hauptwerk_xml_bytes(xml_with_hbw, Path::new("/tmp"), "enc.xml"),
            Err(HauptwerkError::EncryptedSample(_))
        ));
    }
}
