//! GrandOrgue `.organ` (INI ODF) importer.
//!
//! Parses standard GrandOrgue Organ Definition Files (`*.organ`) into Schwellwerk's
//! canonical `OrganDefinition`, supporting:
//! - `[Organ]`, `[WindchestGroup###]`, `[Enclosure###]`, `[Tremulant###]` (Synth & Wave),
//! - `[Manual000..###]` (Pedal + Manuals), `[Coupler###]` (Normal, Bass, Melody, UnisonOff),
//! - `[Rank###]` and `[Stop###]` (both `NumberOfRanks`-referenced and inline-pipe stops),
//! - Multi-attack, velocity/hot-restrike, duration-aware multi-release, tremulant-tagged
//!   samples, `DUMMY` placeholders, `REF:` pipe borrowing, and 4-level voicing inheritance,
//! - Automatic `PipeFamily` classification (`Flue` / `Reed` / `Percussion`) for wind physics.

use crate::hauptwerk::{HauptwerkError, ImportReport};
use schwellwerk_core::{
    AcousticsKind, CombinationDefinition, ConsolePanelDefinition, CouplerDefinition, CouplerKind,
    EnclosureDefinition, ManualDefinition, OrganDefinition, PanelControlDefinition,
    PanelControlTarget, PanelHitRect, PanelImageLayer, PipeDefinition, PipeFamily, PipeId,
    RankDefinition, SampleRef, StopDefinition, StopKind, StopRankMapping, TremulantDefinition,
    TremulantKind, UtilityNoiseDefinition, UtilityNoiseKind, VoicingParams, WindchestDefinition,
};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

type Section = HashMap<String, String>;

fn parse_ini(text: &str) -> HashMap<String, Section> {
    let mut sections: HashMap<String, Section> = HashMap::new();
    let mut current_name = String::new();
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);

    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') && line.len() > 2 {
            current_name = line[1..line.len() - 1].trim().to_ascii_lowercase();
            sections.entry(current_name.clone()).or_default();
        } else if let Some((k, v)) = line.split_once('=') {
            let key = k.trim().to_ascii_lowercase();
            let val = v.trim().to_owned();
            sections
                .entry(current_name.clone())
                .or_default()
                .insert(key, val);
        }
    }
    sections
}

fn get_str<'a>(sec: &'a Section, key: &str) -> Option<&'a str> {
    sec.get(&key.to_ascii_lowercase()).map(|s| s.as_str())
}

fn get_i32(sec: &Section, key: &str, default: i32) -> i32 {
    get_str(sec, key)
        .and_then(|s| s.parse::<i32>().ok())
        .unwrap_or(default)
}

fn get_u32(sec: &Section, key: &str, default: u32) -> u32 {
    get_str(sec, key)
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(default)
}

fn get_f64(sec: &Section, key: &str, default: f64) -> f64 {
    get_str(sec, key)
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(default)
}

fn get_bool(sec: &Section, key: &str, default: bool) -> bool {
    match get_str(sec, key) {
        Some(v) => matches!(v.to_ascii_lowercase().as_str(), "y" | "yes" | "1" | "true"),
        None => default,
    }
}

fn parse_is_tremulant(v: i32) -> Option<bool> {
    match v {
        0 => Some(false),
        1 => Some(true),
        _ => None, // -1 = unaffected
    }
}

fn resolve_go_path(base_dir: &Path, raw: &str) -> PathBuf {
    let normalized = raw.trim().replace('\\', "/");
    let p = Path::new(&normalized);
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        base_dir.join(p)
    }
}

fn parse_voicing(sec: &Section, prefix: &str) -> VoicingParams {
    let k = |name: &str| {
        if prefix.is_empty() {
            name.to_owned()
        } else {
            format!("{prefix}{name}")
        }
    };
    VoicingParams {
        amplitude_percent: get_f64(sec, &k("AmplitudeLevel"), 100.0) as f32,
        gain_db: get_f64(sec, &k("Gain"), 0.0) as f32,
        pitch_tuning_cents: get_f64(sec, &k("PitchTuning"), 0.0),
        pitch_correction_cents: get_f64(sec, &k("PitchCorrection"), 0.0),
        tracker_delay_ms: get_f64(sec, &k("TrackerDelay"), 0.0) as f32,
        harmonic_number: get_u32(sec, &k("HarmonicNumber"), 8) as u16,
        accepts_retuning: get_bool(sec, &k("AcceptsRetuning"), true),
        percussive: get_bool(sec, &k("Percussive"), false),
        has_independent_release: false,
    }
}

/// Parse a GrandOrgue `REF:MMM:SSS:PPP` borrowing reference into `(manual_id, stop_num, pipe_1based)`.
fn parse_go_ref(raw: &str) -> Option<(u16, u16, u16)> {
    let rest = raw.trim().strip_prefix("REF:").or_else(|| raw.trim().strip_prefix("ref:"))?;
    let mut parts = rest.split(':');
    let m = parts.next()?.trim().parse::<u16>().ok()?;
    let s = parts.next()?.trim().parse::<u16>().ok()?;
    let p = parts.next()?.trim().parse::<u16>().ok()?;
    if p == 0 {
        return None;
    }
    Some((m, s, p))
}

fn parse_pipes_from_section(
    sec: &Section,
    base_dir: &Path,
    rank_id: u16,
    first_midi: u8,
    num_pipes: u16,
    pending_refs: &mut Vec<(PipeId, u16, u16, u16)>,
    report: &mut ImportReport,
) -> Vec<PipeDefinition> {
    let mut pipes = Vec::with_capacity(num_pipes as usize);

    for p_idx in 0..num_pipes {
        let num = p_idx + 1;
        let pkey = format!("pipe{num:03}");
        let raw_path = get_str(sec, &pkey).unwrap_or("");
        let midi_note = (first_midi as u16 + p_idx).min(127) as u8;
        let voicing = parse_voicing(sec, &pkey);

        let ref_target = parse_go_ref(raw_path);
        let is_dummy = raw_path.is_empty() || raw_path.eq_ignore_ascii_case("DUMMY");
        if let Some((rm, rs, rp)) = ref_target {
            pending_refs.push((PipeId { rank: rank_id, index: p_idx }, rm, rs, rp));
        }

        let mut attacks = Vec::new();
        let mut releases = Vec::new();

        if !is_dummy && ref_target.is_none() {
            let mut primary = SampleRef::new(resolve_go_path(base_dir, raw_path));
            primary.load_release = get_bool(sec, &format!("{pkey}LoadRelease"), true);
            primary.is_tremulant = parse_is_tremulant(get_i32(sec, &format!("{pkey}IsTremulant"), -1));
            primary.min_velocity = get_u32(sec, &format!("{pkey}AttackVelocity"), 0).min(127) as u8;
            let max_since = get_i32(sec, &format!("{pkey}MaxTimeSinceLastRelease"), -1);
            if max_since > 0 {
                primary.max_time_since_last_release_ms = Some(max_since as u32);
            }
            primary.loop_crossfade_ms =
                get_f64(sec, &format!("{pkey}LoopCrossfadeLength"), 0.0) as f32;
            let rel_xf = get_f64(sec, &format!("{pkey}ReleaseCrossfadeLength"), 0.0) as f32;
            if rel_xf > 0.0 {
                primary.release_crossfade_ms = Some(rel_xf);
            }
            attacks.push(primary);
            report.total_attack_samples += 1;

            let atk_count = get_u32(sec, &format!("{pkey}AttackCount"), 0);
            for a in 1..=atk_count {
                let akey = format!("{pkey}Attack{a:03}");
                if let Some(apath) = get_str(sec, &akey)
                    && !apath.is_empty()
                    && !apath.eq_ignore_ascii_case("DUMMY")
                {
                    let mut sref = SampleRef::new(resolve_go_path(base_dir, apath));
                    sref.load_release = get_bool(sec, &format!("{akey}LoadRelease"), true);
                    sref.is_tremulant =
                        parse_is_tremulant(get_i32(sec, &format!("{akey}IsTremulant"), -1));
                    sref.min_velocity =
                        get_u32(sec, &format!("{akey}AttackVelocity"), 0).min(127) as u8;
                    let ms = get_i32(sec, &format!("{akey}MaxTimeSinceLastRelease"), -1);
                    if ms > 0 {
                        sref.max_time_since_last_release_ms = Some(ms as u32);
                    }
                    sref.loop_crossfade_ms =
                        get_f64(sec, &format!("{akey}LoopCrossfadeLength"), 0.0) as f32;
                    attacks.push(sref);
                    report.total_attack_samples += 1;
                }
            }

            let rel_count = get_u32(sec, &format!("{pkey}ReleaseCount"), 0);
            for r in 1..=rel_count {
                let rkey = format!("{pkey}Release{r:03}");
                if let Some(rpath) = get_str(sec, &rkey)
                    && !rpath.is_empty()
                    && !rpath.eq_ignore_ascii_case("DUMMY")
                {
                    let mut sref = SampleRef::new(resolve_go_path(base_dir, rpath));
                    let max_hold = get_i32(sec, &format!("{rkey}MaxKeyPressTime"), -1);
                    if max_hold > 0 {
                        sref.max_key_press_time_ms = Some(max_hold as u32);
                    }
                    sref.is_tremulant =
                        parse_is_tremulant(get_i32(sec, &format!("{rkey}IsTremulant"), -1));
                    let r_xf = get_f64(sec, &format!("{rkey}ReleaseCrossfadeLength"), 0.0) as f32;
                    if r_xf > 0.0 {
                        sref.release_crossfade_ms = Some(r_xf);
                    }
                    releases.push(sref);
                    report.total_release_samples += 1;
                }
            }
        } else {
            report.dummy_pipes += 1;
        }

        pipes.push(PipeDefinition {
            id: PipeId {
                rank: rank_id,
                index: p_idx,
            },
            midi_note,
            voicing,
            layer0_voicing: VoicingParams::default(),
            midi_key_override: None,
            midi_pitch_fraction_override: None,
            attacks,
            releases,
            extra_layers: Vec::new(),
            borrowed_from: None,
            is_dummy,
            position_m: None,
            conductance: None,
        });
        report.total_pipes += 1;
    }

    pipes
}

/// Import a GrandOrgue `.organ` INI definition into `OrganDefinition`.
pub fn import_grandorgue_organ(
    path: impl AsRef<Path>,
) -> Result<(OrganDefinition, ImportReport), HauptwerkError> {
    let path = path.as_ref();
    let base_dir = path.parent().unwrap_or_else(|| Path::new("."));
    let raw_bytes = std::fs::read(path).map_err(|source| HauptwerkError::Io {
        path: path.display().to_string(),
        source,
    })?;
    // GrandOrgue ODFs are UTF-8 or Windows-1252/ISO-8859-1; lossy UTF-8 handles accented names cleanly.
    let text = String::from_utf8_lossy(&raw_bytes);
    let sections = parse_ini(&text);

    let organ_sec = sections
        .get("organ")
        .ok_or_else(|| HauptwerkError::Xml("Missing [Organ] section in .organ file".into()))?;

    let mut report = ImportReport {
        total_objects: sections.len(),
        ..Default::default()
    };

    let mut organ = OrganDefinition::default();
    organ.metadata.source_format = "GrandOrgue ODF (.organ)".into();
    organ.metadata.acoustics = AcousticsKind::Wet;
    organ.metadata.name = get_str(organ_sec, "ChurchName")
        .or_else(|| get_str(organ_sec, "MainTitle"))
        .unwrap_or("Untitled GrandOrgue Organ")
        .to_owned();
    organ.metadata.builder = get_str(organ_sec, "OrganBuilder")
        .unwrap_or("")
        .to_owned();
    organ.metadata.recording_details = get_str(organ_sec, "RecordingDetails")
        .unwrap_or("")
        .to_owned();
    organ.voicing = parse_voicing(organ_sec, "");

    // 1. Enclosures
    let num_enc = get_u32(organ_sec, "NumberOfEnclosures", 0);
    for i in 1..=num_enc {
        if let Some(sec) = sections.get(&format!("enclosure{i:03}")) {
            let min_pct = get_f64(sec, "AmpMinimumLevel", 15.0).clamp(1.0, 100.0) as f32;
            organ.enclosures.push(EnclosureDefinition {
                id: i as u16,
                name: get_str(sec, "Name")
                    .unwrap_or(&format!("Enclosure {i}"))
                    .to_owned(),
                min_amplitude: min_pct * 0.01,
                default_position: 1.0,
                low_shelf_attenuation_db: None,
                low_shelf_hz: None,
                high_shelf_attenuation_db: Some(-20.0),
                high_shelf_hz: Some(840.0),
            });
            report.enclosures_imported += 1;
        }
    }

    // 2. Tremulants
    let num_trem = get_u32(organ_sec, "NumberOfTremulants", 0);
    for i in 1..=num_trem {
        if let Some(sec) = sections.get(&format!("tremulant{i:03}")) {
            let ttype = get_str(sec, "TremulantType").unwrap_or("Synth");
            let kind = if ttype.eq_ignore_ascii_case("Wave") {
                TremulantKind::Wave
            } else {
                TremulantKind::Synth {
                    period_ms: get_f64(sec, "Period", 210.0).max(40.0) as f32,
                    start_rate: get_f64(sec, "StartRate", 50.0) as f32,
                    stop_rate: get_f64(sec, "StopRate", 50.0) as f32,
                    amp_mod_depth_pct: get_f64(sec, "AmpModDepth", 6.0) as f32,
                }
            };
            organ.tremulants.push(TremulantDefinition {
                id: i as u16,
                name: get_str(sec, "Name")
                    .unwrap_or(&format!("Tremulant {i}"))
                    .to_owned(),
                kind,
                default_engaged: get_bool(sec, "DefaultToEngaged", false),
            });
            report.tremulants_imported += 1;
        }
    }

    // 3. WindchestGroups
    let num_wc = get_u32(organ_sec, "NumberOfWindchestGroups", 0);
    for i in 1..=num_wc {
        if let Some(sec) = sections.get(&format!("windchestgroup{i:03}")) {
            let mut encs = Vec::new();
            let ne = get_u32(sec, "NumberOfEnclosures", 0);
            for e in 1..=ne {
                let eid = get_u32(sec, &format!("Enclosure{e:03}"), 0);
                if eid > 0 {
                    encs.push(eid as u16);
                }
            }
            let mut trems = Vec::new();
            let nt = get_u32(sec, "NumberOfTremulants", 0);
            for t in 1..=nt {
                let tid = get_u32(sec, &format!("Tremulant{t:03}"), 0);
                if tid > 0 {
                    trems.push(tid as u16);
                }
            }
            organ.windchests.push(WindchestDefinition {
                id: i as u16,
                name: get_str(sec, "Name")
                    .unwrap_or(&format!("Windchest {i}"))
                    .to_owned(),
                voicing: parse_voicing(sec, ""),
                enclosures: encs,
                tremulants: trems,
                physics: None,
            });
            report.windchests_imported += 1;
        }
    }
    if organ.windchests.is_empty() {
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

    // 4. Standalone [Rank###] sections
    let mut pending_refs: Vec<(PipeId, u16, u16, u16)> = Vec::new();
    let num_ranks = get_u32(organ_sec, "NumberOfRanks", 0);
    let mut next_rank_id = (num_ranks + 1) as u16;
    for i in 1..=num_ranks {
        if let Some(sec) = sections.get(&format!("rank{i:03}")) {
            let rank_id = i as u16;
            let name = get_str(sec, "Name")
                .unwrap_or(&format!("Rank {i}"))
                .to_owned();
            let num_pipes = get_u32(sec, "NumberOfLogicalPipes", 0) as u16;
            let first_midi = get_u32(sec, "FirstMidiNoteNumber", 36).min(127) as u8;
            let wc_id = get_u32(sec, "WindchestGroup", 1).max(1) as u16;
            let voicing = parse_voicing(sec, "");
            let pipe_family = if voicing.percussive {
                PipeFamily::Percussion
            } else {
                PipeFamily::infer_from_rank_name(&name)
            };
            let pipes = parse_pipes_from_section(
                sec,
                base_dir,
                rank_id,
                first_midi,
                num_pipes,
                &mut pending_refs,
                &mut report,
            );
            organ.ranks.push(RankDefinition {
                id: rank_id,
                name,
                first_midi_note: first_midi,
                windchest_id: wc_id,
                voicing,
                pipe_family,
                pipes,
            });
            report.ranks_imported += 1;
        }
    }

    // 5. Manuals, Stops, and Couplers
    let has_pedals = get_bool(organ_sec, "HasPedals", true);
    let num_manuals = get_u32(organ_sec, "NumberOfManuals", 0);
    let start_m = if has_pedals { 0 } else { 1 };
    let mut seen_stops = std::collections::HashSet::new();
    let mut seen_couplers = std::collections::HashSet::new();

    for m_num in start_m..=num_manuals {
        let Some(msec) = sections.get(&format!("manual{m_num:03}")) else {
            continue;
        };
        let manual_id = m_num as u16;
        let m_name = get_str(msec, "Name")
            .unwrap_or(if manual_id == 0 { "Pedal" } else { "Manual" })
            .to_owned();
        let num_logical = get_u32(msec, "NumberOfLogicalKeys", 61) as u16;
        let first_midi = get_u32(msec, "FirstAccessibleKeyMIDINoteNumber", 36).min(127) as u8;
        let first_acc = get_u32(msec, "FirstAccessibleKeyLogicalKeyNumber", 1).saturating_sub(1) as u16;
        let num_acc = get_u32(msec, "NumberOfAccessibleKeys", num_logical as u32) as u16;

        let mut manual_stops = Vec::new();
        let n_stops = get_u32(msec, "NumberOfStops", 0);
        for s_idx in 1..=n_stops {
            let sid = get_u32(msec, &format!("Stop{s_idx:03}"), 0) as u16;
            if sid == 0 || !seen_stops.insert(sid) {
                continue;
            }
            let Some(ssec) = sections.get(&format!("stop{sid:03}")) else {
                continue;
            };
            let displayed = get_bool(ssec, "Displayed", true);
            let stop_name = get_str(ssec, "Name")
                .unwrap_or(&format!("Stop {sid}"))
                .to_owned();
            // Handle hidden 1-pipe utility stops: import continuous Blower & Ambient layers
            // cleanly into `organ.utility_noises`, while skipping mechanical stop-draw clacks.
            let n_logical_pipes = get_u32(ssec, "NumberOfLogicalPipes", 0);
            let s_ranks = get_u32(ssec, "NumberOfRanks", 0);
            let lower_name = stop_name.to_ascii_lowercase();
            if !displayed && s_ranks == 0 && n_logical_pipes <= 1 {
                let raw_pipe = get_str(ssec, "Pipe001").unwrap_or("");
                let lower_pipe = raw_pipe.to_ascii_lowercase();
                let utility_kind = if lower_name.contains("blower") || lower_pipe.contains("blower") {
                    Some(UtilityNoiseKind::Blower)
                } else if lower_name.contains("ambient") || lower_pipe.contains("ambient") {
                    Some(UtilityNoiseKind::Ambient)
                } else {
                    None
                };
                if let Some(ukind) = utility_kind
                    && n_logical_pipes == 1
                    && !raw_pipe.is_empty()
                    && !raw_pipe.eq_ignore_ascii_case("DUMMY")
                {
                    let rid = next_rank_id;
                    next_rank_id += 1;
                    let wc_id = get_u32(ssec, "WindchestGroup", 1).max(1) as u16;
                    let mut voicing = parse_voicing(ssec, "");
                    voicing.accepts_retuning = false;
                    let pipes = parse_pipes_from_section(
                        ssec,
                        base_dir,
                        rid,
                        60,
                        1,
                        &mut pending_refs,
                        &mut report,
                    );
                    let pipe_id = PipeId { rank: rid, index: 0 };
                    organ.ranks.push(RankDefinition {
                        id: rid,
                        name: stop_name.clone(),
                        first_midi_note: 60,
                        windchest_id: wc_id,
                        voicing,
                        pipe_family: PipeFamily::Percussion,
                        pipes,
                    });
                    report.ranks_imported += 1;
                    // Check linked [Switch###] DefaultToEngaged if present (Friesach convention).
                    let sw_id = get_u32(ssec, "Switch001", 0);
                    let default_enabled = if sw_id > 0 {
                        sections
                            .get(&format!("switch{sw_id:03}"))
                            .map(|sw| get_bool(sw, "DefaultToEngaged", true))
                            .unwrap_or(true)
                    } else {
                        get_bool(ssec, "DefaultToEngaged", true)
                    };
                    organ.utility_noises.push(UtilityNoiseDefinition {
                        kind: ukind,
                        name: stop_name,
                        pipe_id,
                        default_enabled,
                    });
                }
                continue;
            }
            let stop_kind = if !displayed && lower_name.contains("key action") {
                StopKind::KeyAction
            } else {
                StopKind::Musical
            };

            let mut mappings = Vec::new();
            if s_ranks > 0 {
                for r_i in 1..=s_ranks {
                    let rid = get_u32(ssec, &format!("Rank{r_i:03}"), 0) as u16;
                    if rid == 0 {
                        continue;
                    }
                    let first_pipe =
                        get_u32(ssec, &format!("Rank{r_i:03}FirstPipeNumber"), 1).saturating_sub(1)
                            as u16;
                    let default_count = organ
                        .rank(rid)
                        .map(|r| r.pipes.len() as u32)
                        .unwrap_or(num_acc as u32);
                    let pipe_count =
                        get_u32(ssec, &format!("Rank{r_i:03}PipeCount"), default_count) as u16;
                    let first_key = get_u32(
                        ssec,
                        &format!("Rank{r_i:03}FirstAccessibleKeyNumber"),
                        1,
                    )
                    .saturating_sub(1) as u16;
                    mappings.push(StopRankMapping {
                        rank_id: rid,
                        first_pipe_index: first_pipe,
                        pipe_count,
                        first_key_index: first_key,
                    });
                }
            } else if n_logical_pipes > 0 {
                // Inline-pipe stop: create a dedicated rank for this stop's pipes.
                let rid = next_rank_id;
                next_rank_id += 1;
                let wc_id = get_u32(ssec, "WindchestGroup", 1).max(1) as u16;
                let voicing = parse_voicing(ssec, "");
                let pipe_family = if voicing.percussive {
                    PipeFamily::Percussion
                } else {
                    PipeFamily::infer_from_rank_name(&stop_name)
                };
                let pipes = parse_pipes_from_section(
                    ssec,
                    base_dir,
                    rid,
                    first_midi,
                    n_logical_pipes as u16,
                    &mut pending_refs,
                    &mut report,
                );
                organ.ranks.push(RankDefinition {
                    id: rid,
                    name: stop_name.clone(),
                    first_midi_note: first_midi,
                    windchest_id: wc_id,
                    voicing,
                    pipe_family,
                    pipes,
                });
                report.ranks_imported += 1;
                let first_pipe =
                    get_u32(ssec, "FirstAccessiblePipeLogicalPipeNumber", 1).saturating_sub(1)
                        as u16;
                let first_key =
                    get_u32(ssec, "FirstAccessiblePipeLogicalKeyNumber", 1).saturating_sub(1)
                        as u16;
                let count = get_u32(ssec, "NumberOfAccessiblePipes", n_logical_pipes) as u16;
                mappings.push(StopRankMapping {
                    rank_id: rid,
                    first_pipe_index: first_pipe,
                    pipe_count: count,
                    first_key_index: first_key,
                });
            }

            if !mappings.is_empty() {
                manual_stops.push(sid);
                organ.stops.push(StopDefinition {
                    id: sid,
                    name: stop_name,
                    manual_id,
                    kind: stop_kind,
                    default_engaged: get_bool(ssec, "DefaultToEngaged", false),
                    store_in_divisional: get_bool(ssec, "StoreInDivisional", true),
                    store_in_general: get_bool(ssec, "StoreInGeneral", true),
                    mappings,
                });
                if stop_kind == StopKind::Musical {
                    report.stops_imported += 1;
                }
            }
        }

        let mut manual_couplers = Vec::new();
        let n_coups = get_u32(msec, "NumberOfCouplers", 0);
        for c_idx in 1..=n_coups {
            let cid = get_u32(msec, &format!("Coupler{c_idx:03}"), 0) as u16;
            if cid == 0 || !seen_couplers.insert(cid) {
                continue;
            }
            let Some(csec) = sections.get(&format!("coupler{cid:03}")) else {
                continue;
            };
            let dest_manual = get_u32(csec, "DestinationManual", manual_id as u32) as u16;
            let keyshift = get_i32(csec, "DestinationKeyshift", 0).clamp(-24, 24) as i8;
            let unison_off = get_bool(csec, "UnisonOff", false);
            let kind = match get_str(csec, "CouplerType")
                .unwrap_or("Normal")
                .to_ascii_lowercase()
                .as_str()
            {
                "bass" => CouplerKind::Bass,
                "melody" => CouplerKind::Melody,
                _ => CouplerKind::Normal,
            };
            manual_couplers.push(cid);
            organ.couplers.push(CouplerDefinition {
                id: cid,
                name: get_str(csec, "Name")
                    .unwrap_or(&format!("Coupler {cid}"))
                    .to_owned(),
                source_manual: manual_id,
                destination_manual: dest_manual,
                destination_keyshift: keyshift,
                kind,
                unison_off,
                key_window_midi: (0, 127),
                couple_to_subsequent_intermanual: get_bool(
                    csec,
                    "CoupleToSubsequentUnisonIntermanualCouplers",
                    true,
                ),
                couple_to_subsequent_intramanual: get_bool(
                    csec,
                    "CoupleToSubsequentUpwardIntramanualCouplers",
                    false,
                ),
                default_engaged: get_bool(csec, "DefaultToEngaged", false),
            });
            report.couplers_imported += 1;
        }

        organ.manuals.push(ManualDefinition {
            id: manual_id,
            name: m_name,
            first_midi_note: first_midi,
            num_logical_keys: num_logical,
            first_accessible_key_index: first_acc,
            num_accessible_keys: num_acc,
            stops: manual_stops,
            couplers: manual_couplers,
        });
        report.manuals_imported += 1;
    }

    // 6. Resolve GrandOrgue `REF:MMM:SSS:PPP` pipe borrowing into canonical `borrowed_from` PipeIds.
    if !pending_refs.is_empty() {
        let mut stop_primary_rank: HashMap<(u16, u16), u16> = HashMap::new();
        for st in &organ.stops {
            if let Some(m) = st.mappings.first() {
                stop_primary_rank.insert((st.manual_id, st.id), m.rank_id);
            }
        }
        // Also map `(manual_id, 1-based stop slot on manual)` since some ODFs reference manual-local index.
        let mut manual_slot_rank: HashMap<(u16, u16), u16> = HashMap::new();
        for m in &organ.manuals {
            for (slot_idx, &sid) in m.stops.iter().enumerate() {
                if let Some(&rid) = stop_primary_rank.get(&(m.id, sid)) {
                    manual_slot_rank.insert((m.id, (slot_idx + 1) as u16), rid);
                }
            }
        }
        for (src_pid, ref_m, ref_s, ref_p_1based) in pending_refs {
            let target_rank = stop_primary_rank
                .get(&(ref_m, ref_s))
                .or_else(|| manual_slot_rank.get(&(ref_m, ref_s)))
                .copied();
            if let Some(trid) = target_rank
                && let Some(src_rank) = organ.ranks.iter_mut().find(|r| r.id == src_pid.rank)
                && let Some(pipe) = src_rank.pipes.get_mut(src_pid.index as usize)
            {
                pipe.borrowed_from = Some(PipeId {
                    rank: trid,
                    index: ref_p_1based.saturating_sub(1),
                });
            }
        }
    }

    // 7. Built-in [General###] combinations
    let num_gens = get_u32(organ_sec, "NumberOfGenerals", 0);
    for g in 1..=num_gens {
        let Some(gsec) = sections.get(&format!("general{g:03}")) else {
            continue;
        };
        let name = get_str(gsec, "Name")
            .unwrap_or(&format!("General {g}"))
            .to_owned();
        let mut stops_on = Vec::new();
        let n_st = get_u32(gsec, "NumberOfStops", 0);
        for i in 1..=n_st {
            let sid = get_i32(gsec, &format!("StopNumber{i:03}"), 0);
            if sid != 0 {
                stops_on.push((sid.unsigned_abs() as u16, sid > 0));
            }
        }
        let mut couplers_on = Vec::new();
        let n_cp = get_u32(gsec, "NumberOfCouplers", 0);
        for i in 1..=n_cp {
            let cid = get_i32(gsec, &format!("CouplerNumber{i:03}"), 0);
            if cid != 0 {
                couplers_on.push((cid.unsigned_abs() as u16, cid > 0));
            }
        }
        let is_gc = stops_on.is_empty() && couplers_on.is_empty();
        organ.combinations.push(CombinationDefinition {
            id: g,
            name,
            is_general_cancel: is_gc,
            stops: stops_on,
            couplers: couplers_on,
        });
        report.combinations_imported += 1;
    }

    // 8. Graphical console panels ([Organ] main console + [Panel001..N])
    organ.panels = parse_grandorgue_panels(&sections, organ_sec, base_dir, &organ);

    Ok((organ, report))
}

fn parse_hit_rect(sec: &Section, prefix: &str) -> Option<PanelHitRect> {
    let w = get_f64(sec, &format!("{prefix}MouseRectWidth"), 0.0) as f32;
    let h = get_f64(sec, &format!("{prefix}MouseRectHeight"), 0.0) as f32;
    if w > 0.0 && h > 0.0 {
        Some(PanelHitRect {
            x: get_f64(sec, &format!("{prefix}MouseRectLeft"), 0.0) as f32,
            y: get_f64(sec, &format!("{prefix}MouseRectTop"), 0.0) as f32,
            width: w,
            height: h,
        })
    } else {
        None
    }
}

fn parse_go_image_path(sec: &Section, key: &str, base_dir: &Path) -> Option<PathBuf> {
    let raw = get_str(sec, key)?.trim();
    if raw.is_empty() {
        return None;
    }
    Some(resolve_go_path(base_dir, raw))
}

fn parse_go_manual_keys(
    msec: &Section,
    manual_id: u16,
    first_midi: u8,
    base_dir: &Path,
) -> Vec<PanelControlDefinition> {
    let mut controls = Vec::new();
    if !get_bool(msec, "Displayed", false) {
        return controls;
    }
    let Some(pos_x) = get_str(msec, "PositionX").and_then(|s| s.parse::<f32>().ok()) else {
        return controls;
    };
    let Some(pos_y) = get_str(msec, "PositionY").and_then(|s| s.parse::<f32>().ok()) else {
        return controls;
    };
    let display_keys = get_u32(msec, "DisplayKeys", 0);
    if display_keys == 0 {
        return controls;
    }
    let disp_first_midi = get_u32(msec, "DisplayFirstNote", first_midi as u32).min(127) as u8;
    let mut cursor_x = 0.0_f32;

    for k in 1..=display_keys {
        let kprefix = format!("Key{k:03}");
        let img_off = parse_go_image_path(msec, &format!("{kprefix}ImageOff"), base_dir);
        let img_on = parse_go_image_path(msec, &format!("{kprefix}ImageOn"), base_dir);
        let offset_x = get_f64(msec, &format!("{kprefix}Offset"), 0.0) as f32;
        let offset_y = get_f64(msec, &format!("{kprefix}YOffset"), 0.0) as f32;
        let width_step = get_f64(msec, &format!("{kprefix}Width"), 0.0) as f32;
        let midi_note = (disp_first_midi as u32 + (k - 1)).min(127) as u8;
        let is_sharp = matches!(midi_note % 12, 1 | 3 | 6 | 8 | 10);
        let x = pos_x + cursor_x + offset_x;
        let y = pos_y + offset_y;
        cursor_x += width_step;

        if img_off.is_none() && img_on.is_none() {
            continue;
        }
        controls.push(PanelControlDefinition {
            label: format!("Key {midi_note}"),
            target: PanelControlTarget::ManualKey {
                manual_id,
                midi_note,
            },
            x,
            y,
            width: None,
            height: None,
            hit_rect: parse_hit_rect(msec, &kprefix),
            image_off: img_off,
            image_on: img_on,
            stage_images: Vec::new(),
            overlay_text: None,
            overlay_color: None,
            z_order: if is_sharp { 2 } else { 1 },
        });
    }
    controls
}

fn parse_grandorgue_panels(
    sections: &HashMap<String, Section>,
    organ_sec: &Section,
    base_dir: &Path,
    organ: &OrganDefinition,
) -> Vec<ConsolePanelDefinition> {
    // 1. Identify which [Switch###] drives each Stop, Coupler, Tremulant, or Blower.
    let mut blower_switches: std::collections::HashSet<u32> = std::collections::HashSet::new();
    for (sec_name, sec) in sections {
        if let Some(num_str) = sec_name.strip_prefix("switch")
            && let Ok(sw_id) = num_str.parse::<u32>()
        {
            let name = get_str(sec, "Name").unwrap_or("").to_ascii_lowercase();
            if name.contains("blower") || name.contains("wind") && name.contains("motor") {
                blower_switches.insert(sw_id);
            }
        }
    }

    let mut switch_targets: HashMap<u32, (PanelControlTarget, String)> = HashMap::new();
    for &sw_id in &blower_switches {
        let name = sections
            .get(&format!("switch{sw_id:03}"))
            .and_then(|s| get_str(s, "Name"))
            .unwrap_or("Blower")
            .to_owned();
        switch_targets.insert(sw_id, (PanelControlTarget::Blower, name));
    }
    for st in &organ.stops {
        if st.kind != StopKind::Musical {
            continue;
        }
        if let Some(ssec) = sections.get(&format!("stop{:03}", st.id)) {
            let sw_count = get_u32(ssec, "SwitchCount", 0);
            for k in 1..=sw_count {
                let sw_id = get_u32(ssec, &format!("Switch{k:03}"), 0);
                if sw_id > 0 && !blower_switches.contains(&sw_id) {
                    switch_targets
                        .entry(sw_id)
                        .or_insert_with(|| (PanelControlTarget::Stop(st.id), st.name.clone()));
                }
            }
        }
    }
    for cp in &organ.couplers {
        if let Some(csec) = sections.get(&format!("coupler{:03}", cp.id)) {
            let sw_count = get_u32(csec, "SwitchCount", 0);
            for k in 1..=sw_count {
                let sw_id = get_u32(csec, &format!("Switch{k:03}"), 0);
                if sw_id > 0 && !blower_switches.contains(&sw_id) {
                    switch_targets
                        .entry(sw_id)
                        .or_insert_with(|| (PanelControlTarget::Coupler(cp.id), cp.name.clone()));
                }
            }
        }
    }
    for tr in &organ.tremulants {
        if let Some(tsec) = sections.get(&format!("tremulant{:03}", tr.id)) {
            let sw_count = get_u32(tsec, "SwitchCount", 0);
            for k in 1..=sw_count {
                let sw_id = get_u32(tsec, &format!("Switch{k:03}"), 0);
                if sw_id > 0 && !blower_switches.contains(&sw_id) {
                    switch_targets
                        .entry(sw_id)
                        .or_insert_with(|| (PanelControlTarget::Tremulant(tr.id), tr.name.clone()));
                }
            }
        }
    }

    let mut panels = Vec::new();

    // Helper to build a stateful control from a section with PositionX/Y + ImageOn/Off.
    let make_button = |sec: &Section,
                       label: String,
                       target: PanelControlTarget|
     -> Option<PanelControlDefinition> {
        let pos_x = get_str(sec, "PositionX")?.parse::<f32>().ok()?;
        let pos_y = get_str(sec, "PositionY")?.parse::<f32>().ok()?;
        let image_on = parse_go_image_path(sec, "ImageOn", base_dir);
        let image_off = parse_go_image_path(sec, "ImageOff", base_dir);
        if image_on.is_none() && image_off.is_none() {
            return None;
        }
        Some(PanelControlDefinition {
            label,
            target,
            x: pos_x,
            y: pos_y,
            width: None,
            height: None,
            hit_rect: parse_hit_rect(sec, ""),
            image_off,
            image_on,
            stage_images: Vec::new(),
            overlay_text: get_str(sec, "DispLabelText")
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty()),
            overlay_color: None,
            z_order: 10,
        })
    };

    let make_enclosure = |sec: &Section, eid: u16, label: String| -> Option<PanelControlDefinition> {
        let pos_x = get_str(sec, "PositionX")?.parse::<f32>().ok()?;
        let pos_y = get_str(sec, "PositionY")?.parse::<f32>().ok()?;
        let count = get_u32(sec, "BitmapCount", 0);
        let mut stages = Vec::with_capacity(count as usize);
        for b in 1..=count {
            if let Some(p) = parse_go_image_path(sec, &format!("Bitmap{b:03}"), base_dir) {
                stages.push(p);
            }
        }
        if stages.is_empty() {
            return None;
        }
        let first = stages.first().cloned();
        let last = stages.last().cloned();
        Some(PanelControlDefinition {
            label,
            target: PanelControlTarget::Enclosure(eid),
            x: pos_x,
            y: pos_y,
            width: None,
            height: None,
            hit_rect: parse_hit_rect(sec, ""),
            image_off: first,
            image_on: last,
            stage_images: stages,
            overlay_text: None,
            overlay_color: None,
            z_order: 10,
        })
    };

    // 2. Main Console Panel (Panel 0)
    let main_w = get_f64(organ_sec, "DispScreenSizeHoriz", 0.0) as f32;
    let main_h = get_f64(organ_sec, "DispScreenSizeVert", 0.0) as f32;
    let mut main_bgs = Vec::new();
    let num_main_imgs = get_u32(organ_sec, "NumberOfImages", 0);
    for idx in 1..=num_main_imgs {
        if let Some(isec) = sections.get(&format!("image{idx:03}"))
            && let Some(path) = parse_go_image_path(isec, "Image", base_dir)
        {
            main_bgs.push(PanelImageLayer {
                path,
                x: get_f64(isec, "PositionX", 0.0) as f32,
                y: get_f64(isec, "PositionY", 0.0) as f32,
                width: None,
                height: None,
            });
        }
    }
    let mut main_controls = Vec::new();

    // Displayed switches (used by Friesach and modern GO sets for Stops/Couplers/Tremulants/Blower)
    let num_switches = get_u32(organ_sec, "NumberOfSwitches", 0);
    for sw_id in 1..=num_switches {
        if let Some(sw_sec) = sections.get(&format!("switch{sw_id:03}"))
            && get_bool(sw_sec, "Displayed", false)
            && let Some((target, label)) = switch_targets.get(&sw_id)
            && let Some(ctrl) = make_button(sw_sec, label.clone(), target.clone())
        {
            main_controls.push(ctrl);
        }
    }
    // Directly displayed Stops, Couplers, Tremulants, Enclosures
    for st in &organ.stops {
        if st.kind != StopKind::Musical {
            continue;
        }
        if let Some(sec) = sections.get(&format!("stop{:03}", st.id))
            && get_bool(sec, "Displayed", false)
            && let Some(ctrl) = make_button(sec, st.name.clone(), PanelControlTarget::Stop(st.id))
        {
            main_controls.push(ctrl);
        }
    }
    for cp in &organ.couplers {
        if let Some(sec) = sections.get(&format!("coupler{:03}", cp.id))
            && get_bool(sec, "Displayed", false)
            && let Some(ctrl) =
                make_button(sec, cp.name.clone(), PanelControlTarget::Coupler(cp.id))
        {
            main_controls.push(ctrl);
        }
    }
    for tr in &organ.tremulants {
        if let Some(sec) = sections.get(&format!("tremulant{:03}", tr.id))
            && get_bool(sec, "Displayed", false)
            && let Some(ctrl) =
                make_button(sec, tr.name.clone(), PanelControlTarget::Tremulant(tr.id))
        {
            main_controls.push(ctrl);
        }
    }
    for enc in &organ.enclosures {
        if let Some(sec) = sections.get(&format!("enclosure{:03}", enc.id))
            && get_bool(sec, "Displayed", false)
            && let Some(ctrl) = make_enclosure(sec, enc.id, enc.name.clone())
        {
            main_controls.push(ctrl);
        }
    }
    // Displayed Manuals
    for m in &organ.manuals {
        if let Some(msec) = sections.get(&format!("manual{:03}", m.id)) {
            main_controls.extend(parse_go_manual_keys(
                msec,
                m.id,
                m.first_midi_note,
                base_dir,
            ));
        }
    }

    if main_w > 0.0 && main_h > 0.0 && (!main_bgs.is_empty() || !main_controls.is_empty()) {
        main_controls.sort_by_key(|c| c.z_order);
        panels.push(ConsolePanelDefinition {
            name: "Console".into(),
            width: main_w,
            height: main_h,
            backgrounds: main_bgs,
            controls: main_controls,
        });
    }

    // 3. Additional Panels ([Panel001..N])
    let num_panels = get_u32(organ_sec, "NumberOfPanels", 0);
    for p_idx in 1..=num_panels {
        let pkey = format!("panel{p_idx:03}");
        let Some(psec) = sections.get(&pkey) else {
            continue;
        };
        let pw = get_f64(psec, "DispScreenSizeHoriz", main_w as f64) as f32;
        let ph = get_f64(psec, "DispScreenSizeVert", main_h as f64) as f32;
        if pw <= 0.0 || ph <= 0.0 {
            continue;
        }
        let pname = get_str(psec, "Name")
            .unwrap_or(&format!("Panel {p_idx}"))
            .to_owned();

        let mut bgs = Vec::new();
        let n_imgs = get_u32(psec, "NumberOfImages", 0);
        for i in 1..=n_imgs {
            if let Some(isec) = sections.get(&format!("{pkey}image{i:03}"))
                && let Some(path) = parse_go_image_path(isec, "Image", base_dir)
            {
                bgs.push(PanelImageLayer {
                    path,
                    x: get_f64(isec, "PositionX", 0.0) as f32,
                    y: get_f64(isec, "PositionY", 0.0) as f32,
                    width: None,
                    height: None,
                });
            }
        }

        let mut controls = Vec::new();
        let n_sw = get_u32(psec, "NumberOfSwitches", 0);
        for i in 1..=n_sw {
            let sw_id = get_u32(psec, &format!("Switch{i:03}"), 0);
            if sw_id > 0
                && let Some((target, label)) = switch_targets.get(&sw_id)
                && let Some(p_sw_sec) = sections
                    .get(&format!("{pkey}switch{sw_id:03}"))
                    .or_else(|| sections.get(&format!("{pkey}switch{i:03}")))
                && let Some(ctrl) = make_button(p_sw_sec, label.clone(), target.clone())
            {
                controls.push(ctrl);
            }
        }
        let n_st = get_u32(psec, "NumberOfStops", 0);
        for i in 1..=n_st {
            let sid = get_u32(psec, &format!("Stop{i:03}"), 0) as u16;
            if sid > 0
                && let Some(st) = organ.stop(sid)
                && let Some(p_st_sec) = sections
                    .get(&format!("{pkey}stop{sid:03}"))
                    .or_else(|| sections.get(&format!("{pkey}stop{i:03}")))
                && let Some(ctrl) =
                    make_button(p_st_sec, st.name.clone(), PanelControlTarget::Stop(sid))
            {
                controls.push(ctrl);
            }
        }
        let n_cp = get_u32(psec, "NumberOfCouplers", 0);
        for i in 1..=n_cp {
            let cid = get_u32(psec, &format!("Coupler{i:03}"), 0) as u16;
            if cid > 0
                && let Some(cp) = organ.couplers.iter().find(|c| c.id == cid)
                && let Some(p_cp_sec) = sections
                    .get(&format!("{pkey}coupler{cid:03}"))
                    .or_else(|| sections.get(&format!("{pkey}coupler{i:03}")))
                && let Some(ctrl) =
                    make_button(p_cp_sec, cp.name.clone(), PanelControlTarget::Coupler(cid))
            {
                controls.push(ctrl);
            }
        }
        let n_tr = get_u32(psec, "NumberOfTremulants", 0);
        for i in 1..=n_tr {
            let tid = get_u32(psec, &format!("Tremulant{i:03}"), 0) as u16;
            if tid > 0
                && let Some(tr) = organ.tremulants.iter().find(|t| t.id == tid)
                && let Some(p_tr_sec) = sections
                    .get(&format!("{pkey}tremulant{tid:03}"))
                    .or_else(|| sections.get(&format!("{pkey}tremulant{i:03}")))
                && let Some(ctrl) = make_button(
                    p_tr_sec,
                    tr.name.clone(),
                    PanelControlTarget::Tremulant(tid),
                )
            {
                controls.push(ctrl);
            }
        }
        let n_enc = get_u32(psec, "NumberOfEnclosures", 0);
        for i in 1..=n_enc {
            let eid = get_u32(psec, &format!("Enclosure{i:03}"), 0) as u16;
            if eid > 0
                && let Some(enc) = organ.enclosures.iter().find(|e| e.id == eid)
                && let Some(p_e_sec) = sections
                    .get(&format!("{pkey}enclosure{eid:03}"))
                    .or_else(|| sections.get(&format!("{pkey}enclosure{i:03}")))
                && let Some(ctrl) = make_enclosure(p_e_sec, eid, enc.name.clone())
            {
                controls.push(ctrl);
            }
        }
        let n_man = get_u32(psec, "NumberOfManuals", 0);
        let p_has_ped = get_bool(psec, "HasPedals", false);
        let m_start = if p_has_ped { 0 } else { 1 };
        for m_id in m_start..=n_man {
            if let Some(p_m_sec) = sections.get(&format!("{pkey}manual{m_id:03}")) {
                let first_midi = organ
                    .manual(m_id as u16)
                    .map(|m| m.first_midi_note)
                    .unwrap_or(36);
                controls.extend(parse_go_manual_keys(p_m_sec, m_id as u16, first_midi, base_dir));
            }
        }

        if !bgs.is_empty() || !controls.is_empty() {
            controls.sort_by_key(|c| c.z_order);
            panels.push(ConsolePanelDefinition {
                name: pname,
                width: pw,
                height: ph,
                backgrounds: bgs,
                controls,
            });
        }
    }

    panels
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imports_grandorgue_organ_with_reed_family_ref_borrowing_and_generals() {
        let dir = std::env::temp_dir().join("sw_go_test");
        let _ = std::fs::create_dir_all(&dir);
        let odf_path = dir.join("TestOrgan.organ");
        let odf = r#"
[Organ]
ChurchName=Test Baroque Organ
OrganBuilder=Schwellwerk Test
NumberOfManuals=1
HasPedals=N
NumberOfWindchestGroups=1
NumberOfEnclosures=1
NumberOfTremulants=1
NumberOfRanks=2
NumberOfGenerals=1

[Enclosure001]
Name=Swell
AmpMinimumLevel=20

[Tremulant001]
Name=Main Tremulant
TremulantType=Synth
Period=200

[WindchestGroup001]
Name=Great Chest
NumberOfEnclosures=1
Enclosure001=001
NumberOfTremulants=1
Tremulant001=001

[Rank001]
Name=Principal 8'
NumberOfLogicalPipes=2
FirstMidiNoteNumber=60
WindchestGroup=1
Pipe001=pipes\060-C.wav
Pipe001ReleaseCount=1
Pipe001Release001=pipes\rel\060-C.wav
Pipe001Release001MaxKeyPressTime=180
Pipe002=pipes\061-C#.wav

[Rank002]
Name=Trompete 8'
NumberOfLogicalPipes=2
FirstMidiNoteNumber=60
WindchestGroup=1
Pipe001=pipes\tr\060-C.wav
Pipe002=REF:001:001:002

[Manual001]
Name=Hauptwerk
NumberOfLogicalKeys=61
FirstAccessibleKeyLogicalKeyNumber=1
FirstAccessibleKeyMIDINoteNumber=36
NumberOfAccessibleKeys=61
NumberOfStops=2
Stop001=001
Stop002=002
NumberOfCouplers=0

[Stop001]
Name=Principal 8'
NumberOfRanks=1
Rank001=001

[Stop002]
Name=Trompete 8'
NumberOfRanks=1
Rank001=002

[General001]
Name=Pleno
NumberOfStops=2
StopNumber001=001
StopNumber002=002
"#;
        std::fs::write(&odf_path, odf).unwrap();
        let (organ, report) = import_grandorgue_organ(&odf_path).unwrap();
        let _ = std::fs::remove_dir_all(&dir);

        assert_eq!(organ.metadata.name, "Test Baroque Organ");
        assert_eq!(report.ranks_imported, 2);
        assert_eq!(report.stops_imported, 2);
        assert_eq!(report.combinations_imported, 1);
        assert_eq!(organ.rank(1).unwrap().pipe_family, PipeFamily::Flue);
        assert_eq!(organ.rank(2).unwrap().pipe_family, PipeFamily::Reed);
        // REF:001:001:002 borrows Rank 1, Pipe index 1 (0-based)!
        assert_eq!(
            organ.rank(2).unwrap().pipes[1].borrowed_from,
            Some(PipeId { rank: 1, index: 1 })
        );
        assert_eq!(organ.combinations[0].name, "Pleno");
        assert_eq!(organ.combinations[0].stops, vec![(1, true), (2, true)]);
    }

    #[test]
    fn imports_blower_ambient_and_key_action_utility_layers_separately() {
        let dir = std::env::temp_dir().join("sw_go_util_test");
        let _ = std::fs::create_dir_all(&dir);
        let odf_path = dir.join("UtilOrgan.organ");
        let odf = r#"
[Organ]
ChurchName=Utility Test Organ
NumberOfManuals=1
HasPedals=N
NumberOfWindchestGroups=1
NumberOfRanks=1

[WindchestGroup001]
Name=Main

[Switch001]
Name=Blower
DefaultToEngaged=Y

[Switch002]
Name=Ambient
DefaultToEngaged=N

[Rank001]
Name=Principal 8'
NumberOfLogicalPipes=2
FirstMidiNoteNumber=60
WindchestGroup=1
Pipe001=p1.wav
Pipe002=p2.wav

[Manual001]
Name=Hauptwerk
NumberOfLogicalKeys=2
FirstAccessibleKeyLogicalKeyNumber=1
FirstAccessibleKeyMIDINoteNumber=60
NumberOfAccessibleKeys=2
NumberOfStops=4
Stop001=001
Stop002=002
Stop003=003
Stop004=004

[Stop001]
Name=Principal 8'
NumberOfRanks=1
Rank001=001

[Stop002]
Name=Key action Manual 1 Attack
Displayed=N
DefaultToEngaged=Y
NumberOfLogicalPipes=2
NumberOfAccessiblePipes=2
WindchestGroup=1
Percussive=Y
Pipe001=ka1.wav
Pipe002=ka2.wav

[Stop003]
Name=Stop attack noise Blower
Displayed=N
Switch001=001
NumberOfLogicalPipes=1
NumberOfAccessiblePipes=1
WindchestGroup=1
Pipe001=Noises\Blower.wav

[Stop004]
Name=Stop attack noise Ambient noise
Displayed=N
Switch001=002
NumberOfLogicalPipes=1
NumberOfAccessiblePipes=1
WindchestGroup=1
Pipe001=Noises\Ambient.wav
"#;
        std::fs::write(&odf_path, odf).unwrap();
        let (organ, report) = import_grandorgue_organ(&odf_path).unwrap();
        let _ = std::fs::remove_dir_all(&dir);

        // Only 1 musical stop counted in report; KeyAction tagged separately; Blower + Ambient in utility_noises.
        assert_eq!(report.stops_imported, 1);
        assert_eq!(organ.stops.len(), 2);
        assert_eq!(organ.stops[0].kind, StopKind::Musical);
        assert_eq!(organ.stops[1].kind, StopKind::KeyAction);
        assert_eq!(organ.utility_noises.len(), 2);
        assert_eq!(organ.utility_noises[0].kind, UtilityNoiseKind::Blower);
        assert!(organ.utility_noises[0].default_enabled);
        assert_eq!(organ.utility_noises[1].kind, UtilityNoiseKind::Ambient);
        assert!(!organ.utility_noises[1].default_enabled);
    }
}
