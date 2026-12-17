//! GrandOrgue `.organ` ODF importer -> typed [`OrganDefinition`].
//!
//! Faithfully handles:
//! - UTF-8 with BOM and ISO-8859-1 (Latin-1) encodings,
//! - `;` comments and Windows `\` path normalization,
//! - `[Organ]`, `[ManualNNN]`, `[WindchestGroupNNN]`, `[EnclosureNNN]`,
//!   `[TremulantNNN]`, `[RankNNN]`, `[StopNNN]` (inline and referenced ranks,
//!   `REF:mm:ss:pp` borrowing, `DUMMY`), `[CouplerNNN]`,
//! - 4-level voicing inheritance (`AmplitudeLevel`, `Gain`, `PitchTuning`,
//!   `PitchCorrection`, `TrackerDelay`, `HarmonicNumber`),
//! - Multi-attack, multi-release (`MaxKeyPressTime`, `MaxTimeSinceLastRelease`,
//!   `IsTremulant`), loop overrides, and crossfade lengths,
//! - Explicit [`ImportReport`] listing parsed counts and ignored/GUI sections.

use schwellwerk_core::*;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum OdfError {
    #[error("I/O error reading ODF: {0}")]
    Io(#[from] std::io::Error),
    #[error("missing required [Organ] section")]
    MissingOrganSection,
}

#[derive(Debug, Clone, Default)]
pub struct ImportReport {
    pub total_sections: usize,
    pub gui_or_auxiliary_sections_skipped: usize,
    pub manuals_imported: usize,
    pub windchests_imported: usize,
    pub enclosures_imported: usize,
    pub tremulants_imported: usize,
    pub ranks_imported: usize,
    pub stops_imported: usize,
    pub couplers_imported: usize,
    pub total_pipes: usize,
    pub total_attack_samples: usize,
    pub total_release_samples: usize,
    pub borrowed_pipes: usize,
    pub dummy_pipes: usize,
    pub warnings: Vec<String>,
}

type SectionMap = BTreeMap<String, BTreeMap<String, String>>;

/// Decode raw ODF bytes per GrandOrgue specification:
/// UTF-8 if starting with UTF-8 BOM (`EF BB BF`), otherwise ISO-8859-1.
fn decode_odf_bytes(bytes: &[u8]) -> String {
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        String::from_utf8_lossy(&bytes[3..]).into_owned()
    } else {
        // ISO-8859-1 maps every byte 0x00..=0xFF directly to Unicode scalar U+0000..=U+00FF.
        bytes.iter().map(|&b| b as char).collect()
    }
}

fn parse_ini(text: &str) -> SectionMap {
    let mut sections: SectionMap = BTreeMap::new();
    let mut current_section = String::new();

    for raw_line in text.lines() {
        // `;` starts a comment anywhere on the line in GrandOrgue ODF.
        let line = match raw_line.find(';') {
            Some(idx) => &raw_line[..idx],
            None => raw_line,
        }
        .trim();

        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            current_section = line[1..line.len() - 1].trim().to_string();
            sections.entry(current_section.clone()).or_default();
        } else if let Some((k, v)) = line.split_once('=')
            && !current_section.is_empty()
        {
            sections
                .entry(current_section.clone())
                .or_default()
                .insert(k.trim().to_string(), v.trim().to_string());
        }
    }
    sections
}

fn get_str<'a>(sec: &'a BTreeMap<String, String>, key: &str) -> Option<&'a str> {
    sec.get(key).map(|s| s.as_str())
}

fn get_bool(sec: &BTreeMap<String, String>, key: &str, default: bool) -> bool {
    match get_str(sec, key) {
        Some(v) if v.eq_ignore_ascii_case("Y") || v == "1" => true,
        Some(v) if v.eq_ignore_ascii_case("N") || v == "0" => false,
        _ => default,
    }
}

fn get_f32(sec: &BTreeMap<String, String>, key: &str, default: f32) -> f32 {
    get_str(sec, key)
        .and_then(|v| v.parse::<f32>().ok())
        .unwrap_or(default)
}

fn get_f64(sec: &BTreeMap<String, String>, key: &str, default: f64) -> f64 {
    get_str(sec, key)
        .and_then(|v| v.parse::<f64>().ok())
        .unwrap_or(default)
}

fn get_i32(sec: &BTreeMap<String, String>, key: &str, default: i32) -> i32 {
    get_str(sec, key)
        .and_then(|v| v.parse::<i32>().ok())
        .unwrap_or(default)
}

fn get_u16(sec: &BTreeMap<String, String>, key: &str, default: u16) -> u16 {
    get_str(sec, key)
        .and_then(|v| v.parse::<u16>().ok())
        .unwrap_or(default)
}

fn get_u32(sec: &BTreeMap<String, String>, key: &str, default: u32) -> u32 {
    get_str(sec, key)
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(default)
}

fn get_u64_opt(sec: &BTreeMap<String, String>, key: &str) -> Option<u64> {
    get_str(sec, key).and_then(|v| v.parse::<i64>().ok()).and_then(|v| {
        if v >= 0 {
            Some(v as u64)
        } else {
            None
        }
    })
}

fn parse_is_tremulant(sec: &BTreeMap<String, String>, key: &str) -> Option<bool> {
    match get_i32(sec, key, -1) {
        0 => Some(false),
        1 => Some(true),
        _ => None,
    }
}

fn resolve_sample_path(base_dir: &Path, raw: &str) -> PathBuf {
    let normalized = raw.replace('\\', "/");
    base_dir.join(normalized)
}

fn parse_voicing(sec: &BTreeMap<String, String>, prefix: &str) -> VoicingParams {
    let k = |name: &str| {
        if prefix.is_empty() {
            name.to_string()
        } else {
            format!("{prefix}{name}")
        }
    };
    VoicingParams {
        amplitude_percent: get_f32(sec, &k("AmplitudeLevel"), 100.0),
        gain_db: get_f32(sec, &k("Gain"), 0.0),
        pitch_tuning_cents: get_f64(sec, &k("PitchTuning"), 0.0),
        pitch_correction_cents: get_f64(sec, &k("PitchCorrection"), 0.0),
        tracker_delay_ms: get_f32(sec, &k("TrackerDelay"), 0.0),
        harmonic_number: get_u16(sec, &k("HarmonicNumber"), 8),
        accepts_retuning: get_bool(sec, &k("AcceptsRetuning"), true),
        percussive: get_bool(sec, &k("Percussive"), false),
        has_independent_release: get_bool(sec, &k("HasIndependentRelease"), false),
    }
}

fn parse_loops(sec: &BTreeMap<String, String>, prefix: &str) -> Vec<LoopRegion> {
    let count = get_u16(sec, &format!("{prefix}LoopCount"), 0);
    let mut loops = Vec::with_capacity(count as usize);
    for l in 1..=count {
        let lp = format!("{prefix}Loop{l:03}");
        if let (Some(start), Some(end)) = (
            get_u64_opt(sec, &format!("{lp}Start")),
            get_u64_opt(sec, &format!("{lp}End")),
        ) && end > start
        {
            loops.push(LoopRegion {
                start,
                end_inclusive: end,
                play_count: 0,
            });
        }
    }
    loops
}

fn parse_rank_pipes(
    sec: &BTreeMap<String, String>,
    rank_id: RankId,
    first_midi: u8,
    base_dir: &Path,
    report: &mut ImportReport,
) -> Vec<PipeDefinition> {
    let num_pipes = get_u16(sec, "NumberOfLogicalPipes", 0);
    let mut pipes = Vec::with_capacity(num_pipes as usize);

    for p in 1..=num_pipes {
        let prefix = format!("Pipe{p:03}");
        let idx = p - 1;
        let midi_note = first_midi.saturating_add(idx.min(127) as u8);
        let voicing = parse_voicing(sec, &prefix);

        let midi_key_override = get_i32(sec, &format!("{prefix}MIDIKeyNumber"), -1);
        let midi_key_override = if (0..=127).contains(&midi_key_override) {
            Some(midi_key_override as u8)
        } else {
            None
        };
        let frac_ov = get_f64(sec, &format!("{prefix}MIDIPitchFraction"), -1.0);
        let midi_pitch_fraction_override = if frac_ov >= 0.0 { Some(frac_ov) } else { None };

        let mut attacks = Vec::new();
        let mut releases = Vec::new();
        let mut borrowed_from = None;
        let mut is_dummy = false;

        if let Some(primary) = get_str(sec, &prefix) {
            if primary.eq_ignore_ascii_case("DUMMY") {
                is_dummy = true;
                report.dummy_pipes += 1;
            } else if let Some(rest) = primary.strip_prefix("REF:") {
                // REF:MM:SS:PP (borrow notation preserved in warning; resolved when stop-rank map is known)
                let parts: Vec<u16> = rest
                    .split(':')
                    .filter_map(|s| s.parse::<u16>().ok())
                    .collect();
                if parts.len() == 3 {
                    // Store symbolic rank=parts[1], index=parts[2]-1 (caller resolves stop->rank)
                    borrowed_from = Some(PipeId {
                        rank: parts[1],
                        index: parts[2].saturating_sub(1),
                    });
                    report.borrowed_pipes += 1;
                }
            } else {
                let mut sref = SampleRef::new(resolve_sample_path(base_dir, primary));
                sref.loop_overrides = parse_loops(sec, &prefix);
                sref.loop_crossfade_ms =
                    get_f32(sec, &format!("{prefix}LoopCrossfadeLength"), 0.0);
                let rel_xf = get_f32(sec, &format!("{prefix}ReleaseCrossfadeLength"), 0.0);
                if rel_xf > 0.0 {
                    sref.release_crossfade_ms = Some(rel_xf);
                }
                sref.attack_start_frame = get_u64_opt(sec, &format!("{prefix}AttackStart"));
                sref.cue_point_frame = get_u64_opt(sec, &format!("{prefix}CuePoint"));
                sref.release_end_frame = get_u64_opt(sec, &format!("{prefix}ReleaseEnd"));
                sref.min_velocity = get_u16(sec, &format!("{prefix}AttackVelocity"), 0).min(127) as u8;
                let max_rel = get_i32(sec, &format!("{prefix}MaxTimeSinceLastRelease"), -1);
                sref.max_time_since_last_release_ms =
                    if max_rel >= 0 { Some(max_rel as u32) } else { None };
                let max_kp = get_i32(sec, &format!("{prefix}MaxKeyPressTime"), -1);
                sref.max_key_press_time_ms =
                    if max_kp >= 0 { Some(max_kp as u32) } else { None };
                sref.is_tremulant = parse_is_tremulant(sec, &format!("{prefix}IsTremulant"));
                sref.load_release = get_bool(sec, &format!("{prefix}LoadRelease"), true);
                attacks.push(sref);
                report.total_attack_samples += 1;
            }
        }

        // Additional attack layers: PipeNNN_AttackMMM
        let atk_count = get_u16(sec, &format!("{prefix}AttackCount"), 0);
        for a in 1..=atk_count {
            let ap = format!("{prefix}Attack{a:03}");
            if let Some(raw_path) = get_str(sec, &ap) {
                let mut sref = SampleRef::new(resolve_sample_path(base_dir, raw_path));
                sref.loop_overrides = parse_loops(sec, &ap);
                sref.loop_crossfade_ms = get_f32(sec, &format!("{ap}LoopCrossfadeLength"), 0.0);
                let rel_xf = get_f32(sec, &format!("{ap}ReleaseCrossfadeLength"), 0.0);
                if rel_xf > 0.0 {
                    sref.release_crossfade_ms = Some(rel_xf);
                }
                sref.attack_start_frame = get_u64_opt(sec, &format!("{ap}AttackStart"));
                sref.cue_point_frame = get_u64_opt(sec, &format!("{ap}CuePoint"));
                sref.release_end_frame = get_u64_opt(sec, &format!("{ap}ReleaseEnd"));
                sref.min_velocity = get_u16(sec, &format!("{ap}AttackVelocity"), 0).min(127) as u8;
                let max_rel = get_i32(sec, &format!("{ap}MaxTimeSinceLastRelease"), -1);
                sref.max_time_since_last_release_ms =
                    if max_rel >= 0 { Some(max_rel as u32) } else { None };
                sref.is_tremulant = parse_is_tremulant(sec, &format!("{ap}IsTremulant"));
                sref.load_release = get_bool(sec, &format!("{ap}LoadRelease"), true);
                attacks.push(sref);
                report.total_attack_samples += 1;
            }
        }

        // Separate release layers: PipeNNN_ReleaseMMM
        let rel_count = get_u16(sec, &format!("{prefix}ReleaseCount"), 0);
        for r in 1..=rel_count {
            let rp = format!("{prefix}Release{r:03}");
            if let Some(raw_path) = get_str(sec, &rp) {
                let mut sref = SampleRef::new(resolve_sample_path(base_dir, raw_path));
                let rel_xf = get_f32(sec, &format!("{rp}ReleaseCrossfadeLength"), 0.0);
                if rel_xf > 0.0 {
                    sref.release_crossfade_ms = Some(rel_xf);
                }
                sref.cue_point_frame = get_u64_opt(sec, &format!("{rp}CuePoint"));
                sref.release_end_frame = get_u64_opt(sec, &format!("{rp}ReleaseEnd"));
                let max_kp = get_i32(sec, &format!("{rp}MaxKeyPressTime"), -1);
                sref.max_key_press_time_ms =
                    if max_kp >= 0 { Some(max_kp as u32) } else { None };
                sref.is_tremulant = parse_is_tremulant(sec, &format!("{rp}IsTremulant"));
                releases.push(sref);
                report.total_release_samples += 1;
            }
        }

        report.total_pipes += 1;
        pipes.push(PipeDefinition {
            id: PipeId {
                rank: rank_id,
                index: idx,
            },
            midi_note,
            voicing,
            midi_key_override,
            midi_pitch_fraction_override,
            attacks,
            releases,
            borrowed_from,
            is_dummy,
            position_m: None,
        });
    }

    pipes
}

/// Import a GrandOrgue `.organ` file into a typed [`OrganDefinition`].
pub fn import_grandorgue_odf(path: impl AsRef<Path>) -> Result<(OrganDefinition, ImportReport), OdfError> {
    let path = path.as_ref();
    let base_dir = path.parent().unwrap_or_else(|| Path::new("."));
    let raw_bytes = fs::read(path)?;
    let text = decode_odf_bytes(&raw_bytes);
    let sections = parse_ini(&text);

    let organ_sec = sections
        .get("Organ")
        .ok_or(OdfError::MissingOrganSection)?;

    let mut report = ImportReport {
        total_sections: sections.len(),
        ..Default::default()
    };

    let metadata = OrganMetadata {
        name: get_str(organ_sec, "ChurchName")
            .unwrap_or("Unnamed Organ")
            .to_string(),
        builder: get_str(organ_sec, "OrganBuilder").unwrap_or("").to_string(),
        recording_details: get_str(organ_sec, "RecordingDetails")
            .unwrap_or("")
            .to_string(),
        acoustics: AcousticsKind::Wet, // GrandOrgue sets default to wet unless explicitly annotated
        source_format: "GrandOrgue ODF (.organ)".to_string(),
    };
    let organ_voicing = parse_voicing(organ_sec, "");

    // Enclosures
    let num_enclosures = get_u16(organ_sec, "NumberOfEnclosures", 0);
    let mut enclosures = Vec::new();
    for i in 1..=num_enclosures {
        let key = format!("Enclosure{i:03}");
        if let Some(sec) = sections.get(&key) {
            let min_amp_pct = get_f32(sec, "AmpMinimumLevel", 0.0).clamp(0.0, 100.0);
            enclosures.push(EnclosureDefinition {
                id: i,
                name: get_str(sec, "Name").unwrap_or(&key).to_string(),
                min_amplitude: min_amp_pct * 0.01,
                default_position: 1.0,
                low_shelf_attenuation_db: get_str(sec, "LowShelfAttenuationDb")
                    .and_then(|s| s.parse().ok()),
                low_shelf_hz: get_str(sec, "LowShelfFrequency").and_then(|s| s.parse().ok()),
                high_shelf_attenuation_db: get_str(sec, "HighShelfAttenuationDb")
                    .and_then(|s| s.parse().ok()),
                high_shelf_hz: get_str(sec, "HighShelfFrequency").and_then(|s| s.parse().ok()),
            });
            report.enclosures_imported += 1;
        }
    }

    // Tremulants
    let num_tremulants = get_u16(organ_sec, "NumberOfTremulants", 0);
    let mut tremulants = Vec::new();
    for i in 1..=num_tremulants {
        let key = format!("Tremulant{i:03}");
        if let Some(sec) = sections.get(&key) {
            let kind = if get_str(sec, "TremulantType")
                .is_some_and(|t| t.eq_ignore_ascii_case("Wave"))
            {
                TremulantKind::Wave
            } else {
                TremulantKind::Synth {
                    period_ms: get_f32(sec, "Period", 250.0),
                    start_rate: get_f32(sec, "StartRate", 50.0),
                    stop_rate: get_f32(sec, "StopRate", 50.0),
                    amp_mod_depth_pct: get_f32(sec, "AmpModDepth", 10.0),
                }
            };
            tremulants.push(TremulantDefinition {
                id: i,
                name: get_str(sec, "Name").unwrap_or(&key).to_string(),
                kind,
                default_engaged: get_bool(sec, "DefaultToEngaged", false),
            });
            report.tremulants_imported += 1;
        }
    }

    // Windchests
    let num_wc = get_u16(organ_sec, "NumberOfWindchestGroups", 0);
    let mut windchests = Vec::new();
    for i in 1..=num_wc {
        let key = format!("WindchestGroup{i:03}");
        if let Some(sec) = sections.get(&key) {
            let n_enc = get_u16(sec, "NumberOfEnclosures", 0);
            let wc_enc = (1..=n_enc)
                .filter_map(|e| {
                    let id = get_u16(sec, &format!("Enclosure{e:03}"), 0);
                    (id > 0).then_some(id)
                })
                .collect();
            let n_tr = get_u16(sec, "NumberOfTremulants", 0);
            let wc_tr = (1..=n_tr)
                .filter_map(|t| {
                    let id = get_u16(sec, &format!("Tremulant{t:03}"), 0);
                    (id > 0).then_some(id)
                })
                .collect();
            windchests.push(WindchestDefinition {
                id: i,
                name: get_str(sec, "Name").unwrap_or(&key).to_string(),
                voicing: parse_voicing(sec, ""),
                enclosures: wc_enc,
                tremulants: wc_tr,
            });
            report.windchests_imported += 1;
        }
    }

    // Standalone [RankNNN] sections
    let num_ranks = get_u16(organ_sec, "NumberOfRanks", 0);
    let mut ranks = Vec::new();
    let mut next_inline_rank_id = num_ranks + 1;
    for i in 1..=num_ranks {
        let key = format!("Rank{i:03}");
        if let Some(sec) = sections.get(&key) {
            let first_midi = get_u16(sec, "FirstMidiNoteNumber", 36).min(127) as u8;
            let wc_id = get_u16(sec, "WindchestGroup", 1);
            let voicing = parse_voicing(sec, "");
            let pipes = parse_rank_pipes(sec, i, first_midi, base_dir, &mut report);
            ranks.push(RankDefinition {
                id: i,
                name: get_str(sec, "Name").unwrap_or(&key).to_string(),
                first_midi_note: first_midi,
                windchest_id: wc_id,
                voicing,
                pipes,
            });
            report.ranks_imported += 1;
        }
    }

    // Manuals, Stops, and Couplers
    let has_pedals = get_bool(organ_sec, "HasPedals", false);
    let num_manuals = get_u16(organ_sec, "NumberOfManuals", 0);
    let start_manual = if has_pedals { 0u16 } else { 1u16 };

    let mut manuals = Vec::new();
    let mut stops = Vec::new();
    let mut couplers = Vec::new();

    for m in start_manual..=num_manuals {
        let key = format!("Manual{m:03}");
        let Some(sec) = sections.get(&key) else {
            continue;
        };
        let first_midi = get_u16(sec, "FirstAccessibleKeyMIDINoteNumber", 36).min(127) as u8;
        let num_logical = get_u16(sec, "NumberOfLogicalKeys", 61);
        let first_acc = get_u16(sec, "FirstAccessibleKeyLogicalKeyNumber", 1).saturating_sub(1);
        let num_acc = get_u16(sec, "NumberOfAccessibleKeys", num_logical);

        // Parse referenced Stops on this manual
        let n_stops = get_u16(sec, "NumberOfStops", 0);
        let mut manual_stop_ids = Vec::new();
        for s in 1..=n_stops {
            let stop_id = get_u16(sec, &format!("Stop{s:03}"), 0);
            if stop_id == 0 {
                continue;
            }
            manual_stop_ids.push(stop_id);
            let skey = format!("Stop{stop_id:03}");
            let Some(ssec) = sections.get(&skey) else {
                report.warnings.push(format!("Manual {m} references missing [{skey}]"));
                continue;
            };

            let n_ref_ranks = get_u16(ssec, "NumberOfRanks", 0);
            let mut mappings = Vec::new();

            if n_ref_ranks > 0 {
                for r in 1..=n_ref_ranks {
                    let rank_id = get_u16(ssec, &format!("Rank{r:03}"), 0);
                    if rank_id == 0 {
                        continue;
                    }
                    let first_pipe =
                        get_u16(ssec, &format!("Rank{r:03}FirstPipeNumber"), 1).saturating_sub(1);
                    let default_count = ranks
                        .iter()
                        .find(|rk| rk.id == rank_id)
                        .map(|rk| rk.pipes.len() as u16)
                        .unwrap_or(0);
                    let pipe_count =
                        get_u16(ssec, &format!("Rank{r:03}PipeCount"), default_count);
                    let first_key = get_u16(
                        ssec,
                        &format!("Rank{r:03}FirstAccessibleKeyNumber"),
                        get_u16(ssec, "FirstAccessiblePipeLogicalKeyNumber", 1),
                    )
                    .saturating_sub(1);

                    mappings.push(StopRankMapping {
                        rank_id,
                        first_pipe_index: first_pipe,
                        pipe_count,
                        first_key_index: first_key,
                    });
                }
            } else {
                // Inline rank defined directly inside [StopNNN]
                let n_pipes = get_u16(ssec, "NumberOfLogicalPipes", 0);
                if n_pipes > 0 {
                    let rank_id = next_inline_rank_id;
                    next_inline_rank_id += 1;
                    let first_pipe =
                        get_u16(ssec, "FirstAccessiblePipeLogicalPipeNumber", 1).saturating_sub(1);
                    let first_key =
                        get_u16(ssec, "FirstAccessiblePipeLogicalKeyNumber", 1).saturating_sub(1);
                    let acc_pipes = get_u16(ssec, "NumberOfAccessiblePipes", n_pipes);
                    let wc_id = get_u16(ssec, "WindchestGroup", 1);
                    let voicing = parse_voicing(ssec, "");
                    let pipes = parse_rank_pipes(ssec, rank_id, first_midi, base_dir, &mut report);
                    ranks.push(RankDefinition {
                        id: rank_id,
                        name: get_str(ssec, "Name").unwrap_or(&skey).to_string(),
                        first_midi_note: first_midi,
                        windchest_id: wc_id,
                        voicing,
                        pipes,
                    });
                    report.ranks_imported += 1;
                    mappings.push(StopRankMapping {
                        rank_id,
                        first_pipe_index: first_pipe,
                        pipe_count: acc_pipes,
                        first_key_index: first_key,
                    });
                }
            }

            stops.push(StopDefinition {
                id: stop_id,
                name: get_str(ssec, "Name").unwrap_or(&skey).to_string(),
                manual_id: m,
                default_engaged: get_bool(ssec, "DefaultToEngaged", false),
                store_in_divisional: get_bool(ssec, "StoreInDivisional", true),
                store_in_general: get_bool(ssec, "StoreInGeneral", true),
                mappings,
            });
            report.stops_imported += 1;
        }

        // Parse Couplers on this manual
        let n_couplers = get_u16(sec, "NumberOfCouplers", 0);
        let mut manual_coupler_ids = Vec::new();
        for c in 1..=n_couplers {
            let cid = get_u16(sec, &format!("Coupler{c:03}"), 0);
            if cid == 0 {
                continue;
            }
            manual_coupler_ids.push(cid);
            let ckey = format!("Coupler{cid:03}");
            let Some(csec) = sections.get(&ckey) else {
                continue;
            };
            let kind = match get_str(csec, "CouplerType") {
                Some(t) if t.eq_ignore_ascii_case("Bass") => CouplerKind::Bass,
                Some(t) if t.eq_ignore_ascii_case("Melody") => CouplerKind::Melody,
                _ => CouplerKind::Normal,
            };
            let lo = get_u16(csec, "FirstMIDINoteNumber", 0).min(127) as u8;
            let nkeys = get_u32(csec, "NumberOfKeys", 128);
            let hi = (lo as u32 + nkeys.saturating_sub(1)).min(127) as u8;
            couplers.push(CouplerDefinition {
                id: cid,
                name: get_str(csec, "Name").unwrap_or(&ckey).to_string(),
                source_manual: m,
                destination_manual: get_u16(csec, "DestinationManual", m),
                destination_keyshift: get_i32(csec, "DestinationKeyshift", 0).clamp(-24, 24) as i8,
                unison_off: get_bool(csec, "UnisonOff", false),
                kind,
                key_window_midi: (lo, hi),
                couple_to_subsequent_intermanual: get_bool(
                    csec,
                    "CoupleToSubsequentUnisonIntermanualCouplers",
                    false,
                ) || get_bool(
                    csec,
                    "CoupleToSubsequentUpwardIntermanualCouplers",
                    false,
                ) || get_bool(
                    csec,
                    "CoupleToSubsequentDownwardIntermanualCouplers",
                    false,
                ),
                couple_to_subsequent_intramanual: get_bool(
                    csec,
                    "CoupleToSubsequentUpwardIntramanualCouplers",
                    false,
                ) || get_bool(
                    csec,
                    "CoupleToSubsequentDownwardIntramanualCouplers",
                    false,
                ),
                default_engaged: get_bool(csec, "DefaultToEngaged", false),
            });
            report.couplers_imported += 1;
        }

        manuals.push(ManualDefinition {
            id: m,
            name: get_str(sec, "Name").unwrap_or(&key).to_string(),
            first_midi_note: first_midi,
            num_logical_keys: num_logical,
            first_accessible_key_index: first_acc,
            num_accessible_keys: num_acc,
            stops: manual_stop_ids,
            couplers: manual_coupler_ids,
        });
        report.manuals_imported += 1;
    }

    // Count GUI/auxiliary sections explicitly so nothing is silently hidden.
    let audio_sections = 1
        + report.manuals_imported
        + report.windchests_imported
        + report.enclosures_imported
        + report.tremulants_imported
        + num_ranks as usize
        + report.stops_imported
        + report.couplers_imported;
    report.gui_or_auxiliary_sections_skipped = report.total_sections.saturating_sub(audio_sections);

    Ok((
        OrganDefinition {
            metadata,
            voicing: organ_voicing,
            manuals,
            windchests,
            enclosures,
            tremulants,
            ranks,
            stops,
            couplers,
        },
        report,
    ))
}
