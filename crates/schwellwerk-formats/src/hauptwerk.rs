//! Unencrypted Hauptwerk XML organ definition importer (`.Organ_Hauptwerk_xml`,
//! compact single-letter XML, composite `_Include` files, and CODM
//! `.CustomOrgan_Hauptwerk_xml`).
//!
//! Imports full Hauptwerk instrument semantics into `OrganDefinition`:
//! - Playable Divisions/Keyboards (deduplicating internal `CustPg*` helper keyboards),
//! - Multi-perspective pipe layers (`Pipe_SoundEngine01_Layer` 1..8) with perspective names,
//! - 3-D pipe coordinates (`VirtualOutputPos_X/Y/ZMetres`),
//! - Physical `WindCompartment` + bellows + `WindCompartmentLinkage` + per-pipe mass flow conductance,
//! - `Switch` + `SwitchLinkage` + `Combination` / `CombinationElement` pistons (incl. General Cancel),
//! - Duration-aware releases, loop/release crossfades, enclosures, tremulants, and `KeyAction` couplers.
//!
//! Strictly refuses encrypted definitions (`.hbx`) and encrypted sample blobs (`.hbw`).

use quick_xml::Reader;
use quick_xml::events::Event;
use schwellwerk_core::{
    AcousticsKind, CombinationDefinition, ConsolePanelDefinition, CouplerDefinition, CouplerKind,
    EnclosureDefinition, ManualDefinition, OrganDefinition, PanelControlDefinition,
    PanelControlTarget, PanelImageLayer, PipeDefinition, PipeFamily, PipeId, PipeLayerDefinition,
    RankDefinition, SampleRef, StopDefinition, StopRankMapping, TremulantDefinition, TremulantKind,
    VoicingParams, WindchestDefinition, WindchestPhysics,
};
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use thiserror::Error;

/// Conversion: 1 inch of water column = 249.0889 Pa.
const PA_PER_INCH_H2O: f64 = 249.0889;
/// Dry air density at 20 °C (kg/m^3).
const AIR_DENSITY_KG_M3: f64 = 1.204;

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

/// Structured diagnostics surfaced after importing an organ definition (zero silent drops).
#[derive(Debug, Clone, Default)]
pub struct ImportReport {
    pub total_objects: usize,
    pub included_files: usize,
    pub manuals_imported: usize,
    pub windchests_imported: usize,
    pub enclosures_imported: usize,
    pub tremulants_imported: usize,
    pub ranks_imported: usize,
    pub stops_imported: usize,
    pub couplers_imported: usize,
    pub combinations_imported: usize,
    pub perspectives_imported: usize,
    pub total_pipes: usize,
    pub total_attack_samples: usize,
    pub total_release_samples: usize,
    pub dummy_pipes: usize,
    pub pipes_with_3d_pos: usize,
    pub pipes_with_wind_flow: usize,
    pub warnings: Vec<String>,
}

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
        ("Keyboard", "e") => "AccessibleForInput",
        ("Keyboard", "h") => "KeyGen_NumberOfKeys",
        ("Keyboard", "i") => "KeyGen_MIDINoteNumberOfFirstKey",
        ("Keyboard", "j") => "KeyImageSetID",
        ("Keyboard", "k") => "DisplayPageID",
        ("Keyboard", "l") => "DispPos_LeftPixels",
        ("Keyboard", "m") => "DispPos_TopPixels",
        ("Keyboard", "x") => "Hint_PrimaryAssociatedDivisionID",

        ("DisplayPage", "a") => "DisplayPageID",
        ("DisplayPage", "b") => "Name",

        ("ImageSet", "a") => "ImageSetID",
        ("ImageSet", "b") => "Name",
        ("ImageSet", "c") => "InstallationPackageID",

        ("ImageSetElement", "a") => "ImageSetID",
        ("ImageSetElement", "b") => "ImageNumber",
        ("ImageSetElement", "c") => "Name",
        ("ImageSetElement", "d") => "ImageFilename",

        ("ImageSetInstance", "a") => "ImageSetInstanceID",
        ("ImageSetInstance", "b") => "Name",
        ("ImageSetInstance", "c") => "ImageSetID",
        ("ImageSetInstance", "e") => "DisplayPageID",
        ("ImageSetInstance", "f") => "DisplayLayer",
        ("ImageSetInstance", "g") => "DispPos_LeftPixels",
        ("ImageSetInstance", "h") => "DispPos_TopPixels",
        ("ImageSetInstance", "i") => "DispPos_WidthPixels",
        ("ImageSetInstance", "j") => "DispPos_HeightPixels",

        ("KeyImageSet", "a") => "KeyImageSetID",
        ("KeyImageSet", "c") => "CF_ImageSetID",
        ("KeyImageSet", "d") => "D_ImageSetID",
        ("KeyImageSet", "e") => "EB_ImageSetID",
        ("KeyImageSet", "f") => "G_ImageSetID",
        ("KeyImageSet", "g") => "A_ImageSetID",
        ("KeyImageSet", "h") => "TopNatural_ImageSetID",
        ("KeyImageSet", "i") => "Sharp_ImageSetID",
        ("KeyImageSet", "q") => "PitchNoSharpPixels",
        ("KeyImageSet", "r") => "PitchCFToSharpPixels",
        ("KeyImageSet", "s") => "PitchDAToSharpPixels",
        ("KeyImageSet", "t") => "PitchGToSharpPixels",
        ("KeyImageSet", "u") => "PitchSharpToDGPixels",
        ("KeyImageSet", "v") => "PitchSharpToEBPixels",
        ("KeyImageSet", "w") => "PitchSharpToAPixels",

        ("TextStyle", "a") => "TextStyleID",
        ("TextStyle", "j") => "ColorRed",
        ("TextStyle", "k") => "ColorGreen",
        ("TextStyle", "l") => "ColorBlue",

        ("TextInstance", "a") => "TextInstanceID",
        ("TextInstance", "c") => "TextStyleID",
        ("TextInstance", "d") => "Text",
        ("TextInstance", "e") => "DisplayPageID",
        ("TextInstance", "k") => "ImageSetInstanceID",

        ("ContinuousControl", "a") => "ContinuousControlID",
        ("ContinuousControl", "b") => "Name",
        ("ContinuousControl", "j") => "ImageSetInstanceID",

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
        ("Rank", "c") => "SoundEngine01_Layer1Desc",
        ("Rank", "d") => "SoundEngine01_Layer2Desc",
        ("Rank", "e") => "SoundEngine01_Layer3Desc",
        ("Rank", "f") => "SoundEngine01_Layer4Desc",
        ("Rank", "h") => "SoundEngine01_Layer5Desc",
        ("Rank", "i") => "SoundEngine01_Layer6Desc",
        ("Rank", "j") => "SoundEngine01_Layer7Desc",
        ("Rank", "k") => "SoundEngine01_Layer8Desc",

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
        ("Pipe_SoundEngine01", "t") => {
            "WindSupply_MassFlowRateKilogramsPerSecAtReferencePressureDiff"
        }
        ("Pipe_SoundEngine01", "u") => "WindSupply_ReferencePressureDifferenceInches",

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
        ("WindCompartment", "c") => "InfiniteVolume",
        ("WindCompartment", "d") => "StandardVolumeMetresCubed",
        ("WindCompartment", "e") => "DefaultAirPressureInches",
        ("WindCompartment", "g") => "Bellows_HasBellows",
        ("WindCompartment", "h") => "Bellows_FrameBaseWidthMetres",
        ("WindCompartment", "i") => "Bellows_FrameBaseLengthMetres",
        ("WindCompartment", "n") => "Bellows_MassOfMovingBoardActedOnByGravityKg",
        ("WindCompartment", "r") => "Bellows_PositiveDampingCoefficient",

        ("WindCompartmentLinkage", "a") => "SourceWindCompartmentID",
        ("WindCompartmentLinkage", "b") => "DestWindCompartmentID",
        ("WindCompartmentLinkage", "c") => "Name",

        ("Tremulant", "a") => "TremulantID",
        ("Tremulant", "b") => "Name",
        ("Tremulant", "c") => "ControllingSwitchID",
        ("Tremulant", "d") => "FrequencyWhenEngagedHz",
        ("Tremulant", "f") => "StartRatePercent",
        ("Tremulant", "g") => "StopRatePercent",

        ("Switch", "a") => "SwitchID",
        ("Switch", "b") => "Name",
        ("Switch", "e") => "DefaultToEngaged",
        ("Switch", "k") => "ImageSetInstanceID",
        ("Switch", "l") => "DisplayImageNumWhenEngaged",
        ("Switch", "m") => "DisplayImageNumWhenDisengaged",

        ("SwitchLinkage", "a") => "SourceSwitchID",
        ("SwitchLinkage", "b") => "DestSwitchID",
        ("SwitchLinkage", "c") => "ConditionSwitchID",

        ("Combination", "a") => "CombinationID",
        ("Combination", "b") => "Name",
        ("Combination", "c") => "ActivatingSwitchID",
        ("Combination", "g") => "CombinationTypeCode",

        ("CombinationElement", "a") => "CombinationElementID",
        ("CombinationElement", "b") => "CombinationID",
        ("CombinationElement", "c") => "ControlledSwitchID",
        ("CombinationElement", "d") => "CapturedSwitchID",
        ("CombinationElement", "e") => "InitialStoredStateIsEngaged",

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

/// Resolve a Hauptwerk sample or `_Include` filename relative to `base_dir` and
/// `OrganInstallationPackages/NNNNNN/` (Windows `\` normalized, case-tolerant on Linux).
fn resolve_hw_path(base_dir: &Path, pkg_id: Option<&str>, raw_rel: &str) -> PathBuf {
    let cleaned = raw_rel.replace('\\', "/");
    let rel = cleaned.trim_start_matches("./");

    let direct = base_dir.join(rel);
    if direct.exists() {
        return direct;
    }

    if let Some(parent) = base_dir.parent() {
        let up = parent.join(rel);
        if up.exists() {
            return up;
        }
        if let Some(pkg) = pkg_id {
            let padded = format!("{:0>6}", pkg.trim());
            for root in [parent, base_dir] {
                let candidate = root.join("OrganInstallationPackages").join(&padded).join(rel);
                if candidate.exists() {
                    return candidate;
                }
                if let Some(ci) = resolve_case_insensitive(&root.join("OrganInstallationPackages").join(&padded), rel) {
                    return ci;
                }
            }
        }
    }

    resolve_case_insensitive(base_dir, rel).unwrap_or(direct)
}

fn resolve_case_insensitive(root: &Path, rel: &str) -> Option<PathBuf> {
    if !root.exists() {
        return None;
    }
    let mut cur = root.to_path_buf();
    for comp in Path::new(rel).components() {
        let name = comp.as_os_str().to_string_lossy();
        let next = cur.join(comp);
        if next.exists() {
            cur = next;
        } else if let Ok(entries) = std::fs::read_dir(&cur) {
            if let Some(found) = entries
                .flatten()
                .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(&name))
            {
                cur = found.path();
            } else {
                return None;
            }
        } else {
            return None;
        }
    }
    Some(cur)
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

fn parse_bool_yn(row: &Row, key: &str, default: bool) -> bool {
    row.get(key).map_or(default, |v| {
        let t = v.trim();
        t.eq_ignore_ascii_case("Y") || t.eq_ignore_ascii_case("true") || t == "1"
    })
}

/// Import an unencrypted Hauptwerk XML organ definition (expanded, compact, composite
/// `_Include`, or CODM) into Schwellwerk's typed `OrganDefinition` IR.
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

fn parse_xml_into_tables(
    bytes: &[u8],
    base_dir: &Path,
    display_path: &str,
    tables: &mut HashMap<String, Vec<Row>>,
    file_format: &mut String,
    file_version: &mut String,
    included_files: &mut usize,
    depth_guard: usize,
) -> Result<(), HauptwerkError> {
    if depth_guard > 8 {
        return Ok(());
    }
    let trimmed = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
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
    let mut current_table: Option<String> = None;
    let mut current_row: Option<Row> = None;
    let mut current_field: Option<String> = None;
    let mut depth: usize = 0;
    let mut pending_includes: Vec<String> = Vec::new();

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
                        if k == "FileFormat" && file_format.is_empty() {
                            *file_format = v;
                        } else if k == "FileFormatVersion" && file_version.is_empty() {
                            *file_version = v;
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
            Ok(Event::Empty(e)) => {
                let tag = String::from_utf8_lossy(e.name().as_ref()).into_owned();
                if tag == "_Include" || tag == "Include" {
                    for attr in e.attributes().flatten() {
                        let k = String::from_utf8_lossy(attr.key.as_ref());
                        if k.contains("Filename") || k.eq_ignore_ascii_case("File") || k == "Path" {
                            if let Ok(v) = attr.unescape_value()
                                && !v.trim().is_empty()
                            {
                                pending_includes.push(v.into_owned());
                            }
                        }
                    }
                }
            }
            Ok(Event::Text(t)) => {
                if depth == 4
                    && let (Some(tbl), Some(row), Some(field)) =
                        (&current_table, &mut current_row, &current_field)
                {
                    let val = t.unescape().unwrap_or_default().into_owned();
                    let canonical = expand_compact_tag(tbl, field).to_owned();
                    if tbl == "_Include"
                        && (canonical.contains("Filename") || canonical == "a" || canonical == "b")
                        && !val.trim().is_empty()
                    {
                        pending_includes.push(val.clone());
                    }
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

    if !is_hauptwerk && depth_guard == 0 {
        return Err(HauptwerkError::NotHauptwerkXml);
    }

    // Recursively merge any referenced `_Include` XML fragments.
    for inc in pending_includes {
        let inc_path = resolve_hw_path(base_dir, None, &inc);
        if let Ok(inc_bytes) = std::fs::read(&inc_path) {
            *included_files += 1;
            let inc_dir = inc_path.parent().unwrap_or(base_dir);
            let _ = parse_xml_into_tables(
                &inc_bytes,
                inc_dir,
                &inc_path.display().to_string(),
                tables,
                file_format,
                file_version,
                included_files,
                depth_guard + 1,
            );
        }
    }

    Ok(())
}

pub fn import_hauptwerk_xml_bytes(
    bytes: &[u8],
    base_dir: &Path,
    display_path: &str,
) -> Result<(OrganDefinition, ImportReport), HauptwerkError> {
    let mut tables: HashMap<String, Vec<Row>> = HashMap::new();
    let mut file_format = String::new();
    let mut file_version = String::new();
    let mut included_files = 0usize;

    parse_xml_into_tables(
        bytes,
        base_dir,
        display_path,
        &mut tables,
        &mut file_format,
        &mut file_version,
        &mut included_files,
        0,
    )?;

    let report = ImportReport {
        total_objects: tables.values().map(|v| v.len()).sum(),
        included_files,
        ..Default::default()
    };

    if file_format.eq_ignore_ascii_case("CustomOrgan") {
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
        let base_hz = parse_f64(gen_row, "AudioEngine_BasePitchHz", 440.0);
        if (350.0..=500.0).contains(&base_hz) {
            organ.metadata.base_pitch_hz = base_hz;
        }
    }

    // 2. Switches & SwitchLinkage graph (used to resolve combinations and default states)
    let mut switch_default_on: HashMap<u32, bool> = HashMap::new();
    for row in tables.get("Switch").into_iter().flatten() {
        if let Some(id) = parse_u32(row, "SwitchID") {
            switch_default_on.insert(id, parse_bool_yn(row, "DefaultToEngaged", false));
        }
    }
    let mut switch_adj: HashMap<u32, Vec<u32>> = HashMap::new();
    for row in tables.get("SwitchLinkage").into_iter().flatten() {
        if let (Some(src), Some(dst)) = (
            parse_u32(row, "SourceSwitchID"),
            parse_u32(row, "DestSwitchID"),
        ) {
            switch_adj.entry(src).or_default().push(dst);
            switch_adj.entry(dst).or_default().push(src);
        }
    }

    // 3. Samples (refuse .hbw/.hbx, warn on LicenceSerialNumRequiredForSampleFile)
    let mut sample_map: HashMap<u32, PathBuf> = HashMap::new();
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
        sample_map.insert(sid, resolve_hw_path(base_dir, pkg, fname));
    }
    if licensed_count > 0 {
        report.warnings.push(format!(
            "{licensed_count} sample rows declare LicenceSerialNumRequiredForSampleFile != 0"
        ));
    }

    // 4. Enclosures & EnclosurePipe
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

    // 5. Tremulants (and remember optional WindCompartmentID linkage)
    let mut trem_windchests: Vec<(u16, Option<u16>)> = Vec::new();
    for row in tables.get("Tremulant").into_iter().flatten() {
        if let Some(tid) = parse_u32(row, "TremulantID") {
            let name = row
                .get("Name")
                .cloned()
                .unwrap_or_else(|| format!("Tremulant {tid}"));
            let freq_hz = parse_f64(row, "FrequencyWhenEngagedHz", 4.5).max(0.5) as f32;
            let wc_link = parse_u32(row, "WindCompartmentID").map(|w| w as u16);
            trem_windchests.push((tid as u16, wc_link));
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

    // 6. WindCompartment + WindCompartmentLinkage -> Physical WindchestDefinition
    struct HwComp {
        name: String,
        infinite: bool,
        volume_m3: f64,
        pressure_pa: Option<f64>,
        has_bellows: bool,
        lid_area_m2: f64,
        lid_mass_kg: f64,
        lid_damping: f64,
    }
    let mut comps: HashMap<u32, HwComp> = HashMap::new();
    let mut blower_pressure_pa = 1200.0_f64;
    let mut static_supply_pa = 850.0_f64;
    for row in tables.get("WindCompartment").into_iter().flatten() {
        let Some(wid) = parse_u32(row, "WindCompartmentID") else {
            continue;
        };
        let name = row
            .get("Name")
            .cloned()
            .unwrap_or_else(|| format!("WindCompartment {wid}"));
        let infinite = parse_bool_yn(row, "InfiniteVolume", false);
        let volume_m3 = parse_f64(row, "StandardVolumeMetresCubed", 0.05).max(0.005);
        let p_in = row
            .get("DefaultAirPressureInches")
            .and_then(|s| s.trim().parse::<f64>().ok())
            .filter(|&v| v > 0.0);
        let pressure_pa = p_in.map(|v| v * PA_PER_INCH_H2O);
        let lname = name.to_ascii_lowercase();
        if let Some(pa) = pressure_pa {
            if lname.contains("blower") {
                blower_pressure_pa = pa;
            } else if lname.contains("static") || pa > 200.0 {
                static_supply_pa = pa;
            }
        }
        let has_bellows = parse_bool_yn(row, "Bellows_HasBellows", false);
        let w = parse_f64(row, "Bellows_FrameBaseWidthMetres", 0.9).max(0.2);
        let l = parse_f64(row, "Bellows_FrameBaseLengthMetres", 0.9).max(0.2);
        let mass = parse_f64(row, "Bellows_MassOfMovingBoardActedOnByGravityKg", 70.0).max(5.0);
        let damp = parse_f64(row, "Bellows_PositiveDampingCoefficient", 40.0).max(5.0);
        comps.insert(
            wid,
            HwComp {
                name,
                infinite,
                volume_m3,
                pressure_pa,
                has_bellows,
                lid_area_m2: w * l,
                lid_mass_kg: mass,
                lid_damping: damp,
            },
        );
    }

    // Build reverse linkage (`dest -> upstream source`) to connect each chest to its reservoir!
    let mut upstream_comp: HashMap<u32, Vec<u32>> = HashMap::new();
    for row in tables.get("WindCompartmentLinkage").into_iter().flatten() {
        if let (Some(src), Some(dst)) = (
            parse_u32(row, "SourceWindCompartmentID"),
            parse_u32(row, "DestWindCompartmentID"),
        ) {
            upstream_comp.entry(dst).or_default().push(src);
        }
    }

    let mut windchest_map: HashMap<u16, usize> = HashMap::new();
    let mut comp_ids: Vec<u32> = comps.keys().copied().collect();
    comp_ids.sort();
    for wid in comp_ids {
        let c = &comps[&wid];
        let id = wid as u16;
        // Find an upstream reservoir bellows feeding this windchest (if any).
        let reservoir = upstream_comp
            .get(&wid)
            .into_iter()
            .flatten()
            .find_map(|up| comps.get(up).filter(|u| u.has_bellows));

        let physics = if !c.infinite {
            let (nom_pa, reg_vol, lid_a, lid_m, lid_d) = if let Some(res) = reservoir {
                let p_eq = (res.lid_mass_kg * 9.80665 / res.lid_area_m2.max(0.1)).clamp(300.0, 2500.0);
                (
                    p_eq,
                    res.volume_m3,
                    res.lid_area_m2,
                    res.lid_mass_kg,
                    res.lid_damping.max(40.0),
                )
            } else {
                (
                    c.pressure_pa.unwrap_or(static_supply_pa).clamp(300.0, 2500.0),
                    0.15,
                    0.80,
                    70.0,
                    120.0,
                )
            };
            Some(WindchestPhysics {
                nominal_pressure_pa: nom_pa,
                blower_pressure_pa: blower_pressure_pa.max(nom_pa * 1.25),
                regulator_volume_m3: reg_vol,
                lid_area_m2: lid_a,
                lid_mass_kg: lid_m,
                lid_damping_ns_m: lid_d,
                chest_volume_m3: c.volume_m3,
            })
        } else {
            None
        };

        windchest_map.insert(id, organ.windchests.len());
        organ.windchests.push(WindchestDefinition {
            id,
            name: c.name.clone(),
            voicing: VoicingParams::default(),
            enclosures: Vec::new(),
            tremulants: Vec::new(),
            physics,
        });
        report.windchests_imported += 1;
    }
    if organ.windchests.is_empty() {
        windchest_map.insert(1, 0);
        organ.windchests.push(WindchestDefinition {
            id: 1,
            name: "Main Windchest".into(),
            voicing: VoicingParams::default(),
            enclosures: Vec::new(),
            tremulants: Vec::new(),
            physics: None,
        });
        report.windchests_imported = 1;
    }

    // Attach tremulants to their target windchest (or all windchests if unlinked/general).
    for (tid, wc_link) in trem_windchests {
        if let Some(wc_id) = wc_link
            && let Some(&wc_idx) = windchest_map.get(&wc_id)
        {
            if !organ.windchests[wc_idx].tremulants.contains(&tid) {
                organ.windchests[wc_idx].tremulants.push(tid);
            }
        } else {
            for wc in &mut organ.windchests {
                if !wc.tremulants.contains(&tid) {
                    wc.tremulants.push(tid);
                }
            }
        }
    }

    // 7. Divisions & Primary Playable Keyboards (cleanly deduplicating CustPg* helper keyboards!)
    let mut div_to_manual: HashMap<u32, u16> = HashMap::new();
    let mut kbd_to_manual: HashMap<u32, u16> = HashMap::new();
    let divisions = tables.get("Division").cloned().unwrap_or_default();
    let keyboards = tables.get("Keyboard").cloned().unwrap_or_default();

    let is_helper_keyboard = |row: &Row| -> bool {
        let accessible = parse_bool_yn(row, "AccessibleForInput", true);
        let name = row.get("Name").map(|s| s.as_str()).unwrap_or("");
        !accessible
            || name.starts_with("CustPg")
            || name.contains("InputKbd")
            || name.contains("OutputKbd")
    };

    // First create one canonical Manual per real Division (or primary Keyboard).
    let mut next_manual_id = 1u16;
    for row in &divisions {
        let Some(did) = parse_u32(row, "DivisionID") else {
            continue;
        };
        let name = row
            .get("Name")
            .cloned()
            .unwrap_or_else(|| format!("Division {did}"));
        let lname = name.to_ascii_lowercase();
        let is_pedal = lname.contains("pedal") || lname.starts_with("ped");
        let manual_id = if is_pedal && organ.manual(0).is_none() {
            0u16
        } else {
            let id = next_manual_id;
            next_manual_id += 1;
            id
        };
        let first_midi = parse_u32(row, "InpGen_MIDINoteNumberOfFirstInput").unwrap_or(36) as u8;
        let num_keys = parse_u32(row, "InpGen_NumberOfInputs")
            .unwrap_or(if is_pedal { 32 } else { 61 }) as u16;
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

    // Bind keyboards to their division's manual (only creating new manuals for real playable
    // keyboards that had no Division row).
    for row in &keyboards {
        let Some(kid) = parse_u32(row, "KeyboardID") else {
            continue;
        };
        if let Some(div_id) = parse_u32(row, "Hint_PrimaryAssociatedDivisionID")
            && let Some(&m_id) = div_to_manual.get(&div_id)
        {
            kbd_to_manual.insert(kid, m_id);
            // Update compass from primary keyboard if not helper.
            if !is_helper_keyboard(row)
                && let Some(m) = organ.manuals.iter_mut().find(|m| m.id == m_id)
            {
                if let Some(n) = parse_u32(row, "KeyGen_NumberOfKeys") {
                    m.num_logical_keys = n as u16;
                    m.num_accessible_keys = n as u16;
                }
                if let Some(f) = parse_u32(row, "KeyGen_MIDINoteNumberOfFirstKey") {
                    m.first_midi_note = f as u8;
                }
            }
            continue;
        }
        if is_helper_keyboard(row) {
            continue;
        }
        let name = row
            .get("Name")
            .cloned()
            .unwrap_or_else(|| format!("Manual {kid}"));
        let is_pedal = name.to_ascii_lowercase().contains("pedal");
        let manual_id = if is_pedal && organ.manual(0).is_none() {
            0u16
        } else {
            let id = next_manual_id;
            next_manual_id += 1;
            id
        };
        let first_midi = parse_u32(row, "KeyGen_MIDINoteNumberOfFirstKey").unwrap_or(36) as u8;
        let num_keys = parse_u32(row, "KeyGen_NumberOfKeys").unwrap_or(61) as u16;
        kbd_to_manual.insert(kid, manual_id);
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

    // 8. Pipe layers (ALL perspectives 1..=8), attacks, and releases
    struct LayerRow {
        pipe_id: u32,
        layer_idx: u8, // 0..8
        gain_db: f32,
        detune_cents: f64,
    }
    let mut layer_map: HashMap<u32, LayerRow> = HashMap::new();
    let mut max_layer_idx = 0u8;
    for row in tables.get("Pipe_SoundEngine01_Layer").into_iter().flatten() {
        if let (Some(lid), Some(pid)) = (parse_u32(row, "LayerID"), parse_u32(row, "PipeID")) {
            let layer_num = parse_u32(row, "PipeLayerNumber").unwrap_or(1).clamp(1, 8);
            let layer_idx = (layer_num - 1) as u8;
            max_layer_idx = max_layer_idx.max(layer_idx);
            layer_map.insert(
                lid,
                LayerRow {
                    pipe_id: pid,
                    layer_idx,
                    gain_db: parse_f64(row, "AmpLvl_LevelAdjustDecibels", 0.0) as f32,
                    detune_cents: parse_f64(row, "PitchLvl_DetuningPercentSemitones", 0.0),
                },
            );
        }
    }

    // Extract human-readable perspective names from Rank::SoundEngine01_Layer{1..8}Desc.
    let mut perspective_names: Vec<String> = (0..=max_layer_idx)
        .map(|i| format!("Perspective {}", i + 1))
        .collect();
    for row in tables.get("Rank").into_iter().flatten() {
        for i in 0..=max_layer_idx as usize {
            let key = format!("SoundEngine01_Layer{}Desc", i + 1);
            if let Some(desc) = row.get(&key)
                && !desc.trim().is_empty()
                && perspective_names[i].starts_with("Perspective ")
            {
                perspective_names[i] = desc.trim().to_owned();
            }
        }
    }
    organ.perspective_names = perspective_names;
    report.perspectives_imported = organ.perspective_names.len();

    // Keyed by `(pipe_id, layer_idx)`
    let mut layer_attacks: HashMap<(u32, u8), Vec<SampleRef>> = HashMap::new();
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
        if parse_u32(row, "AttackSelCriteria_HighestCtsCtrlValue").is_some_and(|v| v < 127) {
            continue;
        }
        let Some(path) = sample_map.get(&sid) else {
            continue;
        };
        let mut sref = SampleRef::new(path.clone());
        sref.loop_crossfade_ms = parse_f64(row, "LoopCrossfadeLengthInSrcSampleMs", 0.0) as f32;
        sref.max_time_since_last_release_ms =
            parse_u32(row, "AttackSelCriteria_MinTimeSincePrevPipeCloseMs");
        layer_attacks
            .entry((layer.pipe_id, layer.layer_idx))
            .or_default()
            .push(sref);
        report.total_attack_samples += 1;
    }

    let mut layer_releases: HashMap<(u32, u8), Vec<SampleRef>> = HashMap::new();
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
        let Some(path) = sample_map.get(&sid) else {
            continue;
        };
        let mut sref = SampleRef::new(path.clone());
        let rel_xf = parse_f64(row, "ReleaseCrossfadeLengthMs", 0.0) as f32;
        if rel_xf > 0.0 {
            sref.release_crossfade_ms = Some(rel_xf);
        }
        let max_hold = parse_i32(row, "ReleaseSelCriteria_LatestKeyReleaseTimeMs", -1);
        if max_hold > 0 && max_hold < 99_999 {
            sref.max_key_press_time_ms = Some(max_hold as u32);
        }
        layer_releases
            .entry((layer.pipe_id, layer.layer_idx))
            .or_default()
            .push(sref);
        report.total_release_samples += 1;
    }

    // Pre-index `(pipe_id, layer_idx) -> LayerRow` for O(1) voicing lookup!
    let mut layer_by_pipe: HashMap<(u32, u8), (f32, f64)> = HashMap::new();
    for l in layer_map.values() {
        layer_by_pipe.insert((l.pipe_id, l.layer_idx), (l.gain_db, l.detune_cents));
    }

    // 9. Ranks & Pipes (preserving 3-D positions, physical air conductance, and all 8 layers)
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
            let mut layer0_voicing = VoicingParams::default();
            if let Some(&(lg, ld)) = layer_by_pipe.get(&(pid, 0)) {
                layer0_voicing.gain_db = lg;
                layer0_voicing.pitch_tuning_cents = ld;
            }

            // 3D position (Z optional -> default 2.0 m if X/Y present, as in Lemmer!).
            let x_opt = prow
                .get("VirtualOutputPos_XPosMetres")
                .and_then(|s| s.parse::<f32>().ok());
            let y_opt = prow
                .get("VirtualOutputPos_YPosMetres")
                .and_then(|s| s.parse::<f32>().ok());
            let z_opt = prow
                .get("VirtualOutputPos_ZPosMetres")
                .and_then(|s| s.parse::<f32>().ok());
            let position_m = match (x_opt, y_opt) {
                (Some(x), Some(y)) => {
                    report.pipes_with_3d_pos += 1;
                    Some([x, y, z_opt.unwrap_or(2.0)])
                }
                _ => None,
            };

            // Physical pneumatic conductance G = (mdot / rho) / sqrt(dP_ref)
            let conductance = match (
                prow.get("WindSupply_MassFlowRateKilogramsPerSecAtReferencePressureDiff")
                    .and_then(|s| s.parse::<f64>().ok())
                    .filter(|&m| m > 0.0),
                prow.get("WindSupply_ReferencePressureDifferenceInches")
                    .and_then(|s| s.parse::<f64>().ok())
                    .filter(|&p| p > 0.0),
            ) {
                (Some(mdot), Some(dp_in)) => {
                    report.pipes_with_wind_flow += 1;
                    let q_m3_s = mdot / AIR_DENSITY_KG_M3;
                    let dp_pa = dp_in * PA_PER_INCH_H2O;
                    Some(q_m3_s / dp_pa.sqrt())
                }
                _ => None,
            };

            let attacks = layer_attacks.remove(&(pid, 0)).unwrap_or_default();
            let releases = layer_releases.remove(&(pid, 0)).unwrap_or_default();

            let mut extra_layers = Vec::new();
            for li in 1..=max_layer_idx {
                let la = layer_attacks.remove(&(pid, li)).unwrap_or_default();
                let lr = layer_releases.remove(&(pid, li)).unwrap_or_default();
                if !la.is_empty() || !lr.is_empty() {
                    let mut lv = VoicingParams::default();
                    if let Some(&(lg, ld)) = layer_by_pipe.get(&(pid, li)) {
                        lv.gain_db = lg;
                        lv.pitch_tuning_cents = ld;
                    }
                    extra_layers.push(PipeLayerDefinition {
                        layer_index: li,
                        voicing: lv,
                        attacks: la,
                        releases: lr,
                    });
                }
            }

            let is_dummy = attacks.is_empty() && extra_layers.is_empty();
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
                layer0_voicing,
                midi_key_override: None,
                midi_pitch_fraction_override: None,
                attacks,
                releases,
                extra_layers,
                borrowed_from: None,
                is_dummy,
                position_m,
                conductance,
            });
            report.total_pipes += 1;
        }

        rank_first_midi.insert(rank_id, first_midi);
        rank_pipe_count.insert(rank_id, pipes.len() as u16);

        let pipe_family = PipeFamily::infer_from_rank_name(&name);
        organ.ranks.push(RankDefinition {
            id: rank_id,
            name,
            first_midi_note: first_midi,
            windchest_id: rank_wc_id,
            voicing: VoicingParams::default(),
            pipe_family,
            pipes,
        });
        report.ranks_imported += 1;
    }

    // 10. Stops & StopRank mappings (preserving controlling switch IDs for combinations!)
    let mut stop_ranks_by_stop: HashMap<u32, Vec<&Row>> = HashMap::new();
    for row in tables.get("StopRank").into_iter().flatten() {
        if let Some(sid) = parse_u32(row, "StopID") {
            stop_ranks_by_stop.entry(sid).or_default().push(row);
        }
    }

    let mut switch_to_stop: HashMap<u32, u16> = HashMap::new();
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
        let ctrl_sw = parse_u32(row, "ControllingSwitchID");
        if let Some(sw) = ctrl_sw {
            switch_to_stop.insert(sw, stop_id);
        }
        // Also map `sid` directly (CODM often uses StopID == logical CombinationElement switch ID).
        switch_to_stop.entry(sid).or_insert(stop_id);

        let default_engaged = ctrl_sw
            .and_then(|sw| switch_default_on.get(&sw).copied())
            .unwrap_or(false);

        let manual_first_midi = organ
            .manual(manual_id)
            .map(|m| m.first_midi_note)
            .unwrap_or(36) as i32;
        let manual_keys = organ
            .manual(manual_id)
            .map(|m| m.num_logical_keys)
            .unwrap_or(61) as i32;

        let mut mappings = Vec::new();
        for sr in stop_ranks_by_stop.get(&sid).into_iter().flatten() {
            let Some(rid) = parse_u32(sr, "RankID") else {
                continue;
            };
            let rank_id = rid as u16;
            let r_first = rank_first_midi.get(&rank_id).copied().unwrap_or(36) as i32;
            let r_len = rank_pipe_count.get(&rank_id).copied().unwrap_or(0) as i32;
            if r_len == 0 {
                continue;
            }
            let first_div_note =
                parse_u32(sr, "MIDINoteNumOfFirstMappedDivisionInputNode")
                    .map(|n| n as i32)
                    .unwrap_or(manual_first_midi);
            let incr = parse_i32(sr, "MIDINoteNumIncrementFromDivisionToRank", 0);
            let req_count = parse_u32(sr, "NumberOfMappedDivisionInputNodes")
                .map(|n| n as i32)
                .unwrap_or(manual_keys);

            // Compute exact valid overlap where BOTH division key and shifted rank pipe exist!
            let div_lo = first_div_note.max(manual_first_midi).max(r_first - incr);
            let div_hi = (first_div_note + req_count)
                .min(manual_first_midi + manual_keys)
                .min(r_first + r_len - incr);
            if div_hi > div_lo {
                mappings.push(StopRankMapping {
                    rank_id,
                    first_pipe_index: (div_lo + incr - r_first) as u16,
                    pipe_count: (div_hi - div_lo) as u16,
                    first_key_index: (div_lo - manual_first_midi) as u16,
                });
            }
        }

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
            kind: schwellwerk_core::StopKind::Musical,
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

    // 11. KeyAction couplers (skip internal mirror/helper actions without a ConditionSwitchID)
    let mut next_coupler_id = 1u16;
    let mut switch_to_coupler: HashMap<u32, u16> = HashMap::new();
    for row in tables.get("KeyAction").into_iter().flatten() {
        let Some(cond_sw) = parse_u32(row, "ConditionSwitchID") else {
            continue;
        };
        if cond_sw == 0 {
            continue;
        }
        let src_kbd = parse_u32(row, "SourceKeyboardID").unwrap_or(1);
        let Some(&src_m) = kbd_to_manual.get(&src_kbd) else {
            continue;
        };
        let dest_is_kbd = parse_bool_yn(row, "DestIsKeyboardNotDivision", false);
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

        switch_to_coupler.insert(cond_sw, cid);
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

    // 12. Combinations & CombinationElements (resolved via SwitchLinkage BFS!)
    let resolve_switch_stop = |start_sw: u32| -> Option<u16> {
        if let Some(&s) = switch_to_stop.get(&start_sw) {
            return Some(s);
        }
        let mut visited = HashSet::new();
        let mut q = VecDeque::new();
        visited.insert(start_sw);
        q.push_back((start_sw, 0u8));
        while let Some((cur, dist)) = q.pop_front() {
            if dist >= 4 {
                continue;
            }
            for &nxt in switch_adj.get(&cur).into_iter().flatten() {
                if let Some(&s) = switch_to_stop.get(&nxt) {
                    return Some(s);
                }
                if visited.insert(nxt) {
                    q.push_back((nxt, dist + 1));
                }
            }
        }
        None
    };

    let mut elements_by_combo: HashMap<u32, Vec<&Row>> = HashMap::new();
    for row in tables.get("CombinationElement").into_iter().flatten() {
        if let Some(cid) = parse_u32(row, "CombinationID") {
            elements_by_combo.entry(cid).or_default().push(row);
        }
    }

    for row in tables.get("Combination").into_iter().flatten() {
        let Some(cid) = parse_u32(row, "CombinationID") else {
            continue;
        };
        let name = row
            .get("Name")
            .cloned()
            .unwrap_or_else(|| format!("Combination {cid}"));
        // Skip internal registration sequencer template row (CombinationTypeCode == 1).
        let ctype = parse_u32(row, "CombinationTypeCode").unwrap_or(2);
        if ctype == 1 {
            continue;
        }
        let is_gc = ctype == 6 || name.to_ascii_lowercase().contains("cancel");

        let mut stops = Vec::new();
        let mut couplers = Vec::new();
        for elem in elements_by_combo.get(&cid).into_iter().flatten() {
            let Some(sw) = parse_u32(elem, "ControlledSwitchID") else {
                continue;
            };
            let engaged = parse_bool_yn(elem, "InitialStoredStateIsEngaged", false);
            if let Some(sid) = resolve_switch_stop(sw) {
                stops.push((sid, engaged));
            } else if let Some(&cpid) = switch_to_coupler.get(&sw) {
                couplers.push((cpid, engaged));
            }
        }

        if is_gc || !stops.is_empty() || !couplers.is_empty() {
            organ.combinations.push(CombinationDefinition {
                id: cid,
                name,
                is_general_cancel: is_gc,
                stops,
                couplers,
            });
            report.combinations_imported += 1;
        }
    }

    // 13. Graphical DisplayPages (console artwork, interactive stops, pistons, pedals, keyboards)
    organ.panels = build_hauptwerk_panels(
        tables,
        base_dir,
        &organ,
        &div_to_manual,
        &switch_to_stop,
        &switch_to_coupler,
        &switch_adj,
    );

    Ok((organ, report))
}

fn build_hauptwerk_panels(
    tables: &HashMap<String, Vec<Row>>,
    base_dir: &Path,
    organ: &OrganDefinition,
    div_to_manual: &HashMap<u32, u16>,
    switch_to_stop: &HashMap<u32, u16>,
    switch_to_coupler: &HashMap<u32, u16>,
    switch_adj: &HashMap<u32, Vec<u32>>,
) -> Vec<ConsolePanelDefinition> {
    let Some(display_pages) = tables.get("DisplayPage") else {
        return Vec::new();
    };
    if display_pages.is_empty() {
        return Vec::new();
    }

    // ImageSetID -> InstallationPackageID
    let mut imgset_pkg: HashMap<u32, String> = HashMap::new();
    for row in tables.get("ImageSet").into_iter().flatten() {
        if let Some(id) = parse_u32(row, "ImageSetID") {
            let pkg = row
                .get("InstallationPackageID")
                .cloned()
                .unwrap_or_default();
            imgset_pkg.insert(id, pkg);
        }
    }

    // ImageSetID -> sorted Vec<(image_number_1based, resolved_path)>
    let mut imgset_elements: HashMap<u32, Vec<(u32, PathBuf)>> = HashMap::new();
    for row in tables.get("ImageSetElement").into_iter().flatten() {
        let Some(set_id) = parse_u32(row, "ImageSetID") else {
            continue;
        };
        let Some(raw_fn) = row.get("ImageFilename") else {
            continue;
        };
        if raw_fn.trim().is_empty() {
            continue;
        }
        let img_num = parse_u32(row, "ImageNumber").unwrap_or(1);
        let pkg = imgset_pkg
            .get(&set_id)
            .map(|s| s.as_str())
            .filter(|s| !s.is_empty());
        let resolved = resolve_hw_path(base_dir, pkg, raw_fn);
        imgset_elements
            .entry(set_id)
            .or_default()
            .push((img_num, resolved));
    }
    for elems in imgset_elements.values_mut() {
        elems.sort_by_key(|(n, _)| *n);
    }

    let get_img = |set_id: u32, img_num: u32| -> Option<PathBuf> {
        let elems = imgset_elements.get(&set_id)?;
        elems
            .iter()
            .find(|(n, _)| *n == img_num)
            .or_else(|| elems.get(img_num.saturating_sub(1) as usize))
            .map(|(_, p)| p.clone())
    };

    // ImageSetInstanceID -> Row
    let mut instances: HashMap<u32, &Row> = HashMap::new();
    for row in tables.get("ImageSetInstance").into_iter().flatten() {
        if let Some(id) = parse_u32(row, "ImageSetInstanceID") {
            instances.insert(id, row);
        }
    }

    // Switch -> Tremulant / Combination / GC / Setter maps
    let mut switch_to_trem: HashMap<u32, u16> = HashMap::new();
    for row in tables.get("Tremulant").into_iter().flatten() {
        if let (Some(tid), Some(sw)) = (
            parse_u32(row, "TremulantID"),
            parse_u32(row, "ControllingSwitchID"),
        ) {
            switch_to_trem.insert(sw, tid as u16);
        }
    }
    let mut switch_to_combo: HashMap<u32, (u32, bool)> = HashMap::new();
    for row in tables.get("Combination").into_iter().flatten() {
        if let (Some(cid), Some(sw)) = (
            parse_u32(row, "CombinationID"),
            parse_u32(row, "ActivatingSwitchID"),
        ) {
            let ctype = parse_u32(row, "CombinationTypeCode").unwrap_or(2);
            let is_gc = ctype == 6
                || row
                    .get("Name")
                    .map(|n| n.to_ascii_lowercase().contains("cancel"))
                    .unwrap_or(false);
            switch_to_combo.insert(sw, (cid, is_gc));
        }
    }

    // Resolve any UI SwitchID through SwitchLinkage BFS (up to depth 4) to a canonical organ target.
    let resolve_switch_target = |start_sw: u32, sw_name: &str| -> Option<PanelControlTarget> {
        let check = |sw: u32| -> Option<PanelControlTarget> {
            if let Some(&sid) = switch_to_stop.get(&sw) {
                return Some(PanelControlTarget::Stop(sid));
            }
            if let Some(&cid) = switch_to_coupler.get(&sw) {
                return Some(PanelControlTarget::Coupler(cid));
            }
            if let Some(&tid) = switch_to_trem.get(&sw) {
                return Some(PanelControlTarget::Tremulant(tid));
            }
            if let Some(&(comb_id, is_gc)) = switch_to_combo.get(&sw) {
                return Some(if is_gc {
                    PanelControlTarget::GeneralCancel
                } else {
                    PanelControlTarget::Combination(comb_id)
                });
            }
            None
        };
        if let Some(t) = check(start_sw) {
            return Some(t);
        }
        let mut visited = HashSet::new();
        let mut q = VecDeque::new();
        visited.insert(start_sw);
        q.push_back((start_sw, 0u8));
        while let Some((cur, dist)) = q.pop_front() {
            if dist >= 4 {
                continue;
            }
            for &nxt in switch_adj.get(&cur).into_iter().flatten() {
                if let Some(t) = check(nxt) {
                    return Some(t);
                }
                if visited.insert(nxt) {
                    q.push_back((nxt, dist + 1));
                }
            }
        }
        let lower = sw_name.to_ascii_lowercase();
        if lower.contains("setter") || lower.contains("capture") {
            return Some(PanelControlTarget::Setter);
        }
        if lower.contains("_gc") || lower.contains("general cancel") {
            return Some(PanelControlTarget::GeneralCancel);
        }
        None
    };

    // Build Enclosure -> ImageSetInstance bindings from ContinuousControl rows named `*EnclIn_<id>`
    // or matching Enclosure.ShutterPositionContinuousControlID.
    let mut encl_instances: Vec<(u32, u16, String)> = Vec::new();
    let mut seen_encl_page: HashSet<(u32, u16)> = HashSet::new();
    for row in tables.get("ContinuousControl").into_iter().flatten() {
        let Some(inst_id) = parse_u32(row, "ImageSetInstanceID") else {
            continue;
        };
        let name = row.get("Name").map(|s| s.as_str()).unwrap_or("");
        if name.contains("EnclOut_") {
            continue;
        }
        let mut matched_eid = None;
        for enc in &organ.enclosures {
            if name.contains(&format!("EnclIn_{}", enc.id))
                || name.contains(&format!("Encl_{}", enc.id))
            {
                matched_eid = Some((enc.id, enc.name.clone()));
                break;
            }
        }
        if let Some((eid, ename)) = matched_eid
            && let Some(inst) = instances.get(&inst_id)
            && let Some(page_id) = parse_u32(inst, "DisplayPageID")
            && seen_encl_page.insert((page_id, eid))
        {
            encl_instances.push((inst_id, eid, ename));
        }
    }

    // KeyImageSet table
    let mut key_image_sets: HashMap<u32, &Row> = HashMap::new();
    for row in tables.get("KeyImageSet").into_iter().flatten() {
        if let Some(id) = parse_u32(row, "KeyImageSetID") {
            key_image_sets.insert(id, row);
        }
    }

    // TextStyle RGB colors + TextInstance overlays attached to ImageSetInstances
    let mut style_colors: HashMap<u32, [u8; 3]> = HashMap::new();
    for row in tables.get("TextStyle").into_iter().flatten() {
        if let Some(sid) = parse_u32(row, "TextStyleID") {
            let r = parse_u32(row, "ColorRed").unwrap_or(20).min(255) as u8;
            let g = parse_u32(row, "ColorGreen").unwrap_or(20).min(255) as u8;
            let b = parse_u32(row, "ColorBlue").unwrap_or(20).min(255) as u8;
            style_colors.insert(sid, [r, g, b]);
        }
    }
    let mut text_by_instance: HashMap<u32, (String, Option<[u8; 3]>)> = HashMap::new();
    for row in tables.get("TextInstance").into_iter().flatten() {
        if let (Some(inst_id), Some(txt)) = (
            parse_u32(row, "ImageSetInstanceID"),
            row.get("Text"),
        ) {
            let trimmed = txt.trim();
            if !trimmed.is_empty() {
                let col = parse_u32(row, "TextStyleID").and_then(|s| style_colors.get(&s).copied());
                text_by_instance.insert(inst_id, (trimmed.to_owned(), col));
            }
        }
    }

    let mut panels = Vec::new();
    for dp in display_pages {
        let Some(page_id) = parse_u32(dp, "DisplayPageID") else {
            continue;
        };
        let page_name = dp
            .get("Name")
            .cloned()
            .unwrap_or_else(|| format!("Page {page_id}"));

        let mut width = 0.0_f32;
        let mut height = 0.0_f32;
        let mut backgrounds = Vec::new();

        // Collect background ImageSetInstances on this page (DisplayLayer == 1 or name contains Bkgnd)
        for inst in instances.values() {
            if parse_u32(inst, "DisplayPageID") != Some(page_id) {
                continue;
            }
            let layer = parse_u32(inst, "DisplayLayer").unwrap_or(10);
            let name = inst.get("Name").map(|s| s.as_str()).unwrap_or("");
            if layer <= 2 || name.to_ascii_lowercase().contains("bkgnd") {
                if let Some(set_id) = parse_u32(inst, "ImageSetID")
                    && let Some(path) = get_img(set_id, 1)
                {
                    let x = parse_f64(inst, "DispPos_LeftPixels", 0.0) as f32;
                    let y = parse_f64(inst, "DispPos_TopPixels", 0.0) as f32;
                    let w = parse_u32(inst, "DispPos_WidthPixels").map(|v| v as f32);
                    let h = parse_u32(inst, "DispPos_HeightPixels").map(|v| v as f32);
                    if let Some(vw) = w {
                        width = width.max(x + vw);
                    }
                    if let Some(vh) = h {
                        height = height.max(y + vh);
                    }
                    backgrounds.push(PanelImageLayer {
                        path,
                        x,
                        y,
                        width: w,
                        height: h,
                    });
                }
            }
        }

        let mut controls = Vec::new();

        // Interactive Switches (Stops, Couplers, Tremulants, Pistons, GC, Setter)
        for sw in tables.get("Switch").into_iter().flatten() {
            let Some(sw_id) = parse_u32(sw, "SwitchID") else {
                continue;
            };
            let Some(inst_id) = parse_u32(sw, "ImageSetInstanceID") else {
                continue;
            };
            let Some(inst) = instances.get(&inst_id) else {
                continue;
            };
            if parse_u32(inst, "DisplayPageID") != Some(page_id) {
                continue;
            }
            let Some(set_id) = parse_u32(inst, "ImageSetID") else {
                continue;
            };
            let sw_name = sw.get("Name").map(|s| s.as_str()).unwrap_or("");
            let Some(target) = resolve_switch_target(sw_id, sw_name) else {
                continue;
            };
            let on_num = parse_u32(sw, "DisplayImageNumWhenEngaged").unwrap_or(2);
            let off_num = parse_u32(sw, "DisplayImageNumWhenDisengaged").unwrap_or(1);
            let img_on = get_img(set_id, on_num);
            let img_off = get_img(set_id, off_num);
            if img_on.is_none() && img_off.is_none() {
                continue;
            }
            let x = parse_f64(inst, "DispPos_LeftPixels", 0.0) as f32;
            let y = parse_f64(inst, "DispPos_TopPixels", 0.0) as f32;
            let w = parse_u32(inst, "DispPos_WidthPixels").map(|v| v as f32);
            let h = parse_u32(inst, "DispPos_HeightPixels").map(|v| v as f32);
            let label = match &target {
                PanelControlTarget::Stop(sid) => organ
                    .stop(*sid)
                    .map(|s| s.name.clone())
                    .unwrap_or_else(|| sw_name.to_owned()),
                PanelControlTarget::Coupler(cid) => organ
                    .couplers
                    .iter()
                    .find(|c| c.id == *cid)
                    .map(|c| c.name.clone())
                    .unwrap_or_else(|| sw_name.to_owned()),
                PanelControlTarget::Tremulant(tid) => organ
                    .tremulants
                    .iter()
                    .find(|t| t.id == *tid)
                    .map(|t| t.name.clone())
                    .unwrap_or_else(|| sw_name.to_owned()),
                PanelControlTarget::Combination(cid) => organ
                    .combinations
                    .iter()
                    .find(|c| c.id == *cid)
                    .map(|c| c.name.clone())
                    .unwrap_or_else(|| sw_name.to_owned()),
                PanelControlTarget::GeneralCancel => "General Cancel".into(),
                PanelControlTarget::Setter => "Save combination".into(),
                _ => sw_name.to_owned(),
            };
            let overlay = text_by_instance.get(&inst_id);
            controls.push(PanelControlDefinition {
                label,
                target,
                x,
                y,
                width: w,
                height: h,
                hit_rect: None,
                image_off: img_off,
                image_on: img_on,
                stage_images: Vec::new(),
                overlay_text: overlay.map(|(t, _)| t.clone()),
                overlay_color: overlay.and_then(|(_, c)| *c),
                z_order: 10,
            });
        }

        // Enclosures on this DisplayPage
        for &(inst_id, eid, ref ename) in &encl_instances {
            let Some(inst) = instances.get(&inst_id) else {
                continue;
            };
            if parse_u32(inst, "DisplayPageID") != Some(page_id) {
                continue;
            }
            let Some(set_id) = parse_u32(inst, "ImageSetID") else {
                continue;
            };
            let Some(elems) = imgset_elements.get(&set_id) else {
                continue;
            };
            let stages: Vec<PathBuf> = elems.iter().map(|(_, p)| p.clone()).collect();
            if stages.is_empty() {
                continue;
            }
            let x = parse_f64(inst, "DispPos_LeftPixels", 0.0) as f32;
            let y = parse_f64(inst, "DispPos_TopPixels", 0.0) as f32;
            controls.push(PanelControlDefinition {
                label: ename.clone(),
                target: PanelControlTarget::Enclosure(eid),
                x,
                y,
                width: parse_u32(inst, "DispPos_WidthPixels").map(|v| v as f32),
                height: parse_u32(inst, "DispPos_HeightPixels").map(|v| v as f32),
                hit_rect: None,
                image_off: stages.first().cloned(),
                image_on: stages.last().cloned(),
                stage_images: stages,
                overlay_text: None,
                overlay_color: None,
                z_order: 10,
            });
        }

        // Keyboards on this DisplayPage (deduplicated per manual_id, preferring InputKbd)
        let mut placed_manuals: HashSet<u16> = HashSet::new();
        for kbd in tables.get("Keyboard").into_iter().flatten() {
            if parse_u32(kbd, "DisplayPageID") != Some(page_id) {
                continue;
            }
            let kname = kbd.get("Name").map(|s| s.as_str()).unwrap_or("");
            if kname.contains("OutputKbd") {
                continue;
            }
            let Some(kis_id) = parse_u32(kbd, "KeyImageSetID") else {
                continue;
            };
            let Some(kis) = key_image_sets.get(&kis_id) else {
                continue;
            };
            let div_id = parse_u32(kbd, "Hint_PrimaryAssociatedDivisionID").unwrap_or(1);
            let manual_id = div_to_manual.get(&div_id).copied().unwrap_or(div_id as u16);
            if !placed_manuals.insert(manual_id) {
                continue;
            }
            let num_keys = parse_u32(kbd, "KeyGen_NumberOfKeys").unwrap_or(0);
            let first_midi = parse_u32(kbd, "KeyGen_MIDINoteNumberOfFirstKey").unwrap_or(36) as u8;
            let start_x = parse_f64(kbd, "DispPos_LeftPixels", 0.0) as f32;
            let start_y = parse_f64(kbd, "DispPos_TopPixels", 0.0) as f32;
            let p_no_sharp = parse_f64(kis, "PitchNoSharpPixels", 16.0).max(4.0) as f32;
            let p_cf_sharp = parse_f64(kis, "PitchCFToSharpPixels", 10.0) as f32;
            let p_da_sharp = parse_f64(kis, "PitchDAToSharpPixels", p_cf_sharp as f64) as f32;
            let p_g_sharp = parse_f64(kis, "PitchGToSharpPixels", p_cf_sharp as f64) as f32;
            let p_sharp_dg = parse_f64(kis, "PitchSharpToDGPixels", 7.0) as f32;
            let p_sharp_eb = parse_f64(kis, "PitchSharpToEBPixels", p_sharp_dg as f64) as f32;
            let p_sharp_a = parse_f64(kis, "PitchSharpToAPixels", p_sharp_dg as f64) as f32;

            let mut cur_x = start_x;
            for k in 0..num_keys {
                let midi = (first_midi as u32 + k).min(127) as u8;
                let pc = midi % 12;
                let is_last = k + 1 == num_keys;
                let (is_sharp, set_key, advance_after) = match pc {
                    0 | 5 => (
                        false,
                        if is_last { "TopNatural_ImageSetID" } else { "CF_ImageSetID" },
                        p_cf_sharp,
                    ),
                    1 | 6 => (true, "Sharp_ImageSetID", p_sharp_dg),
                    2 => (
                        false,
                        if is_last { "TopNatural_ImageSetID" } else { "D_ImageSetID" },
                        p_da_sharp,
                    ),
                    3 | 10 => (true, "Sharp_ImageSetID", p_sharp_eb),
                    4 | 11 => (
                        false,
                        if is_last { "TopNatural_ImageSetID" } else { "EB_ImageSetID" },
                        p_no_sharp,
                    ),
                    7 => (
                        false,
                        if is_last { "TopNatural_ImageSetID" } else { "G_ImageSetID" },
                        p_g_sharp,
                    ),
                    8 => (true, "Sharp_ImageSetID", p_sharp_a),
                    _ => (
                        false,
                        if is_last { "TopNatural_ImageSetID" } else { "A_ImageSetID" },
                        p_da_sharp,
                    ),
                };
                let set_id = parse_u32(kis, set_key)
                    .or_else(|| parse_u32(kis, "CF_ImageSetID"))
                    .unwrap_or(0);
                let img_off = get_img(set_id, 1);
                let img_on = get_img(set_id, 2).or_else(|| img_off.clone());
                let x = cur_x;
                cur_x += advance_after;
                if img_off.is_some() || img_on.is_some() {
                    controls.push(PanelControlDefinition {
                        label: format!("Key {midi}"),
                        target: PanelControlTarget::ManualKey {
                            manual_id,
                            midi_note: midi,
                        },
                        x,
                        y: start_y,
                        width: None,
                        height: None,
                        hit_rect: None,
                        image_off: img_off,
                        image_on: img_on,
                        stage_images: Vec::new(),
                        overlay_text: None,
                        overlay_color: None,
                        z_order: if is_sharp { 2 } else { 1 },
                    });
                }
            }
        }

        if width <= 0.0 {
            width = 1280.0;
        }
        if height <= 0.0 {
            height = 720.0;
        }
        if !backgrounds.is_empty() || !controls.is_empty() {
            controls.sort_by_key(|c| c.z_order);
            panels.push(ConsolePanelDefinition {
                name: page_name,
                width,
                height,
                backgrounds,
                controls,
            });
        }
    }

    panels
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
    organ.perspective_names = vec!["Main".into()];
    report.perspectives_imported = 1;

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
        physics: None,
    });
    report.windchests_imported = 1;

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
                format!(
                    "{}/{midi:03}-{nname}.wav",
                    folder.trim_end_matches(['/', '\\'])
                )
            };
            let resolved = resolve_hw_path(base_dir, pkg, &rel_file);
            let mut voicing = VoicingParams::default();
            voicing.gain_db = interp_gain;
            pipes.push(PipeDefinition {
                id: PipeId {
                    rank: rank_id,
                    index: i,
                },
                midi_note: midi,
                voicing,
                layer0_voicing: VoicingParams::default(),
                midi_key_override: None,
                midi_pitch_fraction_override: None,
                attacks: vec![SampleRef::new(resolved)],
                releases: Vec::new(),
                extra_layers: Vec::new(),
                borrowed_from: None,
                is_dummy: false,
                position_m: None,
                conductance: None,
            });
            report.total_pipes += 1;
            report.total_attack_samples += 1;
        }

        let manual_id = parse_u32(row, "DivisionID")
            .map(|d| d as u16)
            .unwrap_or_else(|| organ.manuals[0].id);
        let pipe_family = PipeFamily::infer_from_rank_name(&name);
        organ.ranks.push(RankDefinition {
            id: rank_id,
            name: name.clone(),
            first_midi_note: first_midi,
            windchest_id: 1,
            voicing: VoicingParams::default(),
            pipe_family,
            pipes,
        });
        report.ranks_imported += 1;

        let stop_id = rank_id;
        organ.stops.push(StopDefinition {
            id: stop_id,
            name,
            manual_id,
            kind: schwellwerk_core::StopKind::Musical,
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
    fn imports_multi_perspective_wind_physics_and_combinations() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<Hauptwerk FileFormat="Organ" FileFormatVersion="4.20014">
  <ObjectList ObjectType="_General">
    <o><c>Multi-Perspective Test</c><f>Cavaillé-Coll</f><b1>-3.0</b1></o>
  </ObjectList>
  <ObjectList ObjectType="Division">
    <o><a>1</a><b>Grand Orgue</b><d>61</d><e>36</e></o>
  </ObjectList>
  <ObjectList ObjectType="Keyboard">
    <o><a>1</a><b>Grand Orgue</b><h>61</h><i>36</i><x>1</x></o>
    <o><a>65</a><e>N</e><b>CustPg1_InputKbd_DivCode1</b><h>61</h><i>36</i><x>1</x></o>
  </ObjectList>
  <ObjectList ObjectType="WindCompartment">
    <o><a>2</a><c>Y</c><b>Blower</b><e>8</e></o>
    <o><a>5</a><g>Y</g><b>GO Reservoir</b><d>0.55</d><h>1.5</h><i>1.5</i><n>320.0</n><r>25.0</r></o>
    <o><a>6</a><b>GO Chest</b><d>0.75</d></o>
  </ObjectList>
  <ObjectList ObjectType="WindCompartmentLinkage">
    <o><a>5</a><b>6</b><c>Reservoir to Chest</c></o>
  </ObjectList>
  <ObjectList ObjectType="Rank">
    <o><a>1</a><b>Montre 8</b><c>Front / Direct</c><d>Rear / Diffuse</d></o>
  </ObjectList>
  <ObjectList ObjectType="Sample">
    <o><a>10</a><b>001234</b><c>front/060-C.wav</c></o>
    <o><a>11</a><b>001234</b><c>front/rel/060-C.wav</c></o>
    <o><a>20</a><b>001234</b><c>rear/060-C.wav</c></o>
    <o><a>21</a><b>001234</b><c>rear/rel/060-C.wav</c></o>
  </ObjectList>
  <ObjectList ObjectType="Pipe_SoundEngine01">
    <o><a>100</a><b>1</b><d>60</d><g>1.5</g><n>-1.25</n><p>4.0</p><q>3.2</q><r>6</r><t>0.0033</t><u>6.0</u></o>
  </ObjectList>
  <ObjectList ObjectType="Pipe_SoundEngine01_Layer">
    <o><a>1000</a><b>100</b><c>1</c><h>-1.5</h><t>2.0</t></o>
    <o><a>1001</a><b>100</b><c>2</c><h>-4.0</h><t>0.0</t></o>
  </ObjectList>
  <ObjectList ObjectType="Pipe_SoundEngine01_AttackSample">
    <o><a>1</a><b>1000</b><c>10</c><k>12.0</k></o>
    <o><a>2</a><b>1001</b><c>20</c><k>12.0</k></o>
  </ObjectList>
  <ObjectList ObjectType="Pipe_SoundEngine01_ReleaseSample">
    <o><a>3</a><b>1000</b><c>11</c><n>18.0</n><q>150</q></o>
    <o><a>4</a><b>1001</b><c>21</c><n>22.0</n><q>150</q></o>
  </ObjectList>
  <ObjectList ObjectType="SwitchLinkage">
    <o><a>2001</a><b>10088</b></o>
  </ObjectList>
  <ObjectList ObjectType="Stop">
    <o><a>1</a><b>Montre 8'</b><c>1</c><d>10088</d></o>
  </ObjectList>
  <ObjectList ObjectType="StopRank">
    <o><a>1</a><d>1</d><h>60</h><i>1</i><j>0</j></o>
  </ObjectList>
  <ObjectList ObjectType="Combination">
    <o><a>10</a><g>6</g><b>General cancel</b></o>
    <o><a>20</a><g>2</g><b>General 01</b></o>
  </ObjectList>
  <ObjectList ObjectType="CombinationElement">
    <o><a>1</a><b>20</b><c>2001</c><e>Y</e></o>
  </ObjectList>
</Hauptwerk>"#;

        let (organ, report) =
            import_hauptwerk_xml_bytes(xml.as_bytes(), Path::new("/tmp"), "test.xml").unwrap();
        assert_eq!(organ.manuals.len(), 1, "helper CustPg* keyboard must be filtered out");
        assert_eq!(organ.perspective_names, vec!["Front / Direct", "Rear / Diffuse"]);
        let pipe = &organ.ranks[0].pipes[0];
        assert_eq!(pipe.attacks.len(), 1);
        assert_eq!(pipe.extra_layers.len(), 1);
        assert_eq!(pipe.extra_layers[0].layer_index, 1);
        assert_eq!(pipe.extra_layers[0].attacks.len(), 1);
        assert!(pipe.conductance.unwrap() > 5e-5 && pipe.conductance.unwrap() < 1e-4);

        let wc6 = organ.windchest(6).unwrap();
        let phys = wc6.physics.expect("chest 6 should inherit upstream reservoir physics");
        assert!((phys.chest_volume_m3 - 0.75).abs() < 1e-6);
        assert!((phys.regulator_volume_m3 - 0.55).abs() < 1e-6);
        assert!(phys.lid_mass_kg > 300.0);

        assert_eq!(report.combinations_imported, 2);
        let gen1 = organ.combinations.iter().find(|c| c.id == 20).unwrap();
        assert_eq!(gen1.stops, vec![(1, true)], "SwitchLinkage must resolve 2001 -> 10088 -> Stop 1");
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
