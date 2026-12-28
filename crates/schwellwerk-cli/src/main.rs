//! Schwellwerk headless CLI: ODF inspection, objective DSP benchmarking,
//! and deterministic offline audio rendering.

use schwellwerk_dsp::enclosure::{SwellBoxParams, measure_insertion_loss_db};
use schwellwerk_dsp::release_align::{
    ReleaseAlignConfig, adaptive_crossfade_gains, align_release_go_baseline,
    align_release_multichannel,
};
use schwellwerk_dsp::resampler::ResamplerQuality;
use schwellwerk_dsp::spatial::{RoomPreset, ST_JAKOBUS_BANDS, validate_room_against_st_jakobus};
use schwellwerk_dsp::wind::validate_against_koenig_2026;
use schwellwerk_engine::{
    EngineConfig, LoadPolicy, OrganEngine, SampleBank, list_audio_output_devices,
    list_midi_input_ports,
};
use schwellwerk_formats::import_organ;
use schwellwerk_formats::midi::{MidiTrackMsg, parse_midi_file};
use schwellwerk_formats::wav::{read_wav, write_wav_pcm24};
use serde::Serialize;
use std::env;
use std::path::Path;
use std::time::Instant;

fn usage() {
    eprintln!(
        "Usage:
  schwellwerk-cli inspect <organ.Organ_Hauptwerk_xml>
  schwellwerk-cli bench-release <organ.Organ_Hauptwerk_xml> [max_pipes]
  schwellwerk-cli bench-wind
  schwellwerk-cli bench-swell
  schwellwerk-cli bench-room
  schwellwerk-cli bench-stream <organ.Organ_Hauptwerk_xml|organ.organ> [block_frames]
  schwellwerk-cli render-demo <organ.Organ_Hauptwerk_xml|organ.organ> <output.wav>
  schwellwerk-cli render-midi <organ.Organ_Hauptwerk_xml|organ.organ> <song.mid> <output.wav> [--stops id1,id2,...] [--pedal-first]
  schwellwerk-cli ab-kit <organ.Organ_Hauptwerk_xml|organ.organ> <out_dir> [seed]
  schwellwerk-cli devices"
    );
}

fn cmd_inspect(odf_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let t0 = Instant::now();
    let (organ, report) = import_organ(odf_path)?;
    let elapsed = t0.elapsed();

    println!("=== Schwellwerk ODF Inspection ===");
    println!("File:        {}", odf_path.display());
    println!("Parse time:  {:.2} ms", elapsed.as_secs_f64() * 1000.0);
    println!("Organ:       {} (Builder: {})", organ.metadata.name, organ.metadata.builder);
    println!(
        "Format:      {} | Acoustics: {:?} | Base pitch: A4 = {:.1} Hz",
        organ.metadata.source_format, organ.metadata.acoustics, organ.metadata.base_pitch_hz
    );
    println!(
        "Master gain: {:.1} dB ({:.1}%)",
        organ.voicing.gain_db, organ.voicing.amplitude_percent
    );
    println!();
    println!("Objects:     {} total ({} included XML files)", report.total_objects, report.included_files);
    println!("Manuals:     {}", report.manuals_imported);
    println!("Windchests:  {}", report.windchests_imported);
    println!("Enclosures:  {}", report.enclosures_imported);
    println!("Tremulants:  {}", report.tremulants_imported);
    println!("Ranks:       {}", report.ranks_imported);
    println!("Stops:       {}", report.stops_imported);
    println!("Couplers:    {}", report.couplers_imported);
    println!("Combinations:{}", report.combinations_imported);
    println!("Perspectives:{} ({:?})", report.perspectives_imported, organ.perspective_names);
    println!("Panels:      {}", organ.panels.len());
    for p in &organ.panels {
        let missing_bg = p.backgrounds.iter().filter(|b| !b.path.exists()).count();
        let missing_ctrl = p
            .controls
            .iter()
            .filter(|c| {
                c.image_off.as_ref().is_some_and(|x| !x.exists())
                    || c.image_on.as_ref().is_some_and(|x| !x.exists())
                    || c.stage_images.iter().any(|x| !x.exists())
            })
            .count();
        println!(
            "  - {:20} {:.0}x{:.0} bgs={} controls={} (missing_bg={}, missing_ctrl={})",
            p.name,
            p.width,
            p.height,
            p.backgrounds.len(),
            p.controls.len(),
            missing_bg,
            missing_ctrl
        );
    }
    println!(
        "Pipes:       {} ({} attacks, {} releases, {} 3D-pos, {} wind-flow, {} dummy)",
        report.total_pipes,
        report.total_attack_samples,
        report.total_release_samples,
        report.pipes_with_3d_pos,
        report.pipes_with_wind_flow,
        report.dummy_pipes
    );
    if !report.warnings.is_empty() {
        println!("Warnings:    {}", report.warnings.len());
        for w in report.warnings.iter().take(10) {
            println!("  - {w}");
        }
    }
    println!();
    println!("Manuals:");
    for m in &organ.manuals {
        println!(
            "  [{}] {:20} keys={} first_midi={} stops={} couplers={}",
            m.id,
            m.name,
            m.num_accessible_keys,
            m.first_midi_note,
            m.stops.len(),
            m.couplers.len()
        );
    }
    println!();
    println!("First 15 Ranks:");
    for r in organ.ranks.iter().take(15) {
        let rels: usize = r.pipes.iter().map(|p| p.releases.len()).sum();
        println!(
            "  Rank {:03}: {:32} pipes={:2} releases={:3} wc={} gain={:+.1} dB",
            r.id,
            r.name,
            r.pipes.len(),
            rels,
            r.windchest_id,
            r.voicing.gain_db
        );
    }
    Ok(())
}

/// Measure crossfade seam RMS dip (in dB relative to ideal sustain/release RMS)
/// and multichannel NCC at a chosen release offset.
fn measure_seam(
    sus_seg: &[f32],
    rel_buf: &[f32],
    rel_offset: usize,
    xfade_frames: usize,
    linear_blend: f32,
) -> (f32, f32) {
    let ch = 2usize;
    let rel_frames = rel_buf.len() / ch;
    let sus_frames = sus_seg.len() / ch;
    let n = xfade_frames
        .min(sus_frames)
        .min(rel_frames.saturating_sub(rel_offset));
    if n < 16 {
        return (0.0, 0.0);
    }

    // Multichannel NCC over the first 64 frames of the crossfade.
    let w = 64.min(n);
    let mut dot = 0.0_f64;
    let mut es = 0.0_f64;
    let mut er = 0.0_f64;
    for i in 0..w * ch {
        let s = sus_seg[i] as f64;
        let r = rel_buf[rel_offset * ch + i] as f64;
        dot += s * r;
        es += s * s;
        er += r * r;
    }
    let ncc = if es * er > 1e-18 {
        (dot / (es * er).sqrt()) as f32
    } else {
        0.0
    };

    // Measure worst-case RMS level deviation ("gulp" dip) across the crossfade
    // relative to the linear interpolation of sustain and release RMS.
    let mut mix_e = 0.0_f64;
    let mut ref_e = 0.0_f64;
    for f in 0..n {
        let t = f as f32 / n as f32;
        let (gs, gr) = adaptive_crossfade_gains(t, linear_blend);
        for c in 0..ch {
            let s = sus_seg[f * ch + c];
            let r = rel_buf[(rel_offset + f) * ch + c];
            let y = s * gs + r * gr;
            mix_e += (y as f64) * (y as f64);
            ref_e += ((1.0 - t as f64) * (s as f64).powi(2)) + ((t as f64) * (r as f64).powi(2));
        }
    }
    let dip_db = if ref_e > 1e-18 {
        10.0 * (mix_e / ref_e).max(1e-12).log10() as f32
    } else {
        0.0
    };
    (ncc, dip_db)
}

fn cmd_bench_release(odf_path: &Path, max_pipes: usize) -> Result<(), Box<dyn std::error::Error>> {
    let (organ, _) = import_organ(odf_path)?;
    let cfg = ReleaseAlignConfig::default();

    let mut sw_nccs = Vec::new();
    let mut go_nccs = Vec::new();
    let mut sw_dips = Vec::new();
    let mut go_dips = Vec::new();
    let mut sw_time_us = Vec::new();
    let mut tested_pipes = 0usize;

    // Sample pipes evenly across distinct ranks (only ranks with real loops + releases).
    'outer: for rank in &organ.ranks {
        if rank.pipes.len() < 12 {
            continue;
        }
        // Pick one representative middle-register pipe per rank.
        let pipe = &rank.pipes[rank.pipes.len() / 2];
        let (Some(atk_ref), Some(rel_ref)) = (pipe.attacks.first(), pipe.releases.first()) else {
            continue;
        };
        let Ok(atk) = read_wav(&atk_ref.path) else {
            continue;
        };
        let Ok(rel) = read_wav(&rel_ref.path) else {
            continue;
        };
        if atk.channels != 2 || rel.channels != 2 {
            continue;
        }
        let Some(lp) = atk.loops.first() else {
            continue;
        };
        let loop_start = lp.start as usize;
        let loop_end = (lp.end_inclusive as usize).min(atk.num_frames().saturating_sub(1));
        if loop_end <= loop_start + 2048 || rel.num_frames() < 4096 {
            continue;
        }

        let cue = rel.cue_points.first().copied().unwrap_or(0) as usize;
        let rel_slice = &rel.samples[(cue * 2).min(rel.samples.len())..];
        let xfade_frames = (0.015 * atk.sample_rate as f32) as usize; // 15 ms

        // Test 40 evenly spaced arbitrary note-off phases inside the sustain loop.
        let n_trials = 40usize;
        let span = loop_end - loop_start - xfade_frames - 128;
        for trial in 0..n_trials {
            let off_frame = loop_start + 64 + (trial * span) / n_trials;
            let tail_window = &atk.samples[(off_frame - 64) * 2..off_frame * 2];
            let sus_xfade = &atk.samples[off_frame * 2..(off_frame + xfade_frames) * 2];

            // 1. Schwellwerk multichannel NCC aligner
            let t0 = Instant::now();
            let sw = align_release_multichannel(tail_window, rel_slice, 2, cfg);
            sw_time_us.push(t0.elapsed().as_secs_f64() * 1e6);
            let (sw_ncc, sw_dip) = measure_seam(
                sus_xfade,
                rel_slice,
                sw.offset_frames,
                xfade_frames,
                sw.linear_fade_blend,
            );
            sw_nccs.push(sw_ncc);
            sw_dips.push(sw_dip);

            // 2. GrandOrgue 64-bin amplitude/slope baseline (linear fade, as in GO)
            let last_two = &atk.samples[(off_frame - 2) * 2..off_frame * 2];
            let go_off = align_release_go_baseline(last_two, rel_slice, 2, cfg.max_search_frames);
            let (go_ncc, go_dip) = measure_seam(sus_xfade, rel_slice, go_off, xfade_frames, 1.0);
            go_nccs.push(go_ncc);
            go_dips.push(go_dip);
        }

        tested_pipes += 1;
        if tested_pipes >= max_pipes {
            break 'outer;
        }
    }

    let mean = |v: &[f32]| v.iter().copied().sum::<f32>() / v.len().max(1) as f32;
    let abs_mean = |v: &[f32]| v.iter().map(|x| x.abs()).sum::<f32>() / v.len().max(1) as f32;
    let min_v = |v: &[f32]| v.iter().copied().fold(f32::INFINITY, f32::min);
    let worst_dip = |v: &[f32]| v.iter().copied().fold(0.0_f32, f32::min);
    let mean_us = sw_time_us.iter().sum::<f64>() / sw_time_us.len().max(1) as f64;

    println!("=== Release Alignment Benchmark (Real Organ Pipes) ===");
    println!("Organ:         {}", organ.metadata.name);
    println!("Pipes tested:  {} ({} random note-off seams)", tested_pipes, sw_nccs.len());
    println!();
    println!("{:<28} | {:>12} | {:>12}", "Metric", "Schwellwerk", "GO Baseline");
    println!("{:-<28}-+-{:-<12}-+-{:-<12}", "", "", "");
    println!(
        "{:<28} | {:>12.4} | {:>12.4}",
        "Mean multichannel NCC",
        mean(&sw_nccs),
        mean(&go_nccs)
    );
    println!(
        "{:<28} | {:>12.4} | {:>12.4}",
        "Worst multichannel NCC",
        min_v(&sw_nccs),
        min_v(&go_nccs)
    );
    println!(
        "{:<28} | {:>10.2} dB | {:>10.2} dB",
        "Mean |seam energy err|",
        abs_mean(&sw_dips),
        abs_mean(&go_dips)
    );
    println!(
        "{:<28} | {:>10.2} dB | {:>10.2} dB",
        "Worst seam gulp dip",
        worst_dip(&sw_dips),
        worst_dip(&go_dips)
    );
    println!();
    println!("Schwellwerk align time: {:.1} us/note-off", mean_us);
    Ok(())
}

fn cmd_render_demo(odf_path: &Path, out_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let t_load = Instant::now();
    let (organ, _) = import_organ(odf_path)?;

    // Choose representative stops on Hauptwerk (manual 1) and Pedal (manual 0) if available.
    let mut chosen_stops = Vec::new();
    for m_id in [0u16, 1u16] {
        if let Some(m) = organ.manual(m_id) {
            let mut picked = 0usize;
            for &sid in &m.stops {
                if let Some(s) = organ.stop(sid) {
                    let lname = s.name.to_lowercase();
                    if lname.contains("noise") || lname.contains("action") || s.mappings.is_empty() {
                        continue;
                    }
                    // Pick Principal / Octave / Subbass / Flute ranks
                    let good = lname.contains("principal")
                        || lname.contains("prinzipal")
                        || lname.contains("oktave")
                        || lname.contains("octave")
                        || lname.contains("subbass")
                        || lname.contains("gedeckt")
                        || lname.contains("bordun")
                        || lname.contains("fl");
                    if good || picked == 0 {
                        chosen_stops.push(sid);
                        picked += 1;
                        if (m_id == 0 && picked >= 1) || (m_id == 1 && picked >= 2) {
                            break;
                        }
                    }
                }
            }
        }
    }

    // Load only the exact pipes we will play (instant load, tiny RAM!).
    let mut bank = SampleBank::new();
    let hw_notes: Vec<u8> = vec![48, 52, 55, 57, 59, 60, 62, 64, 65, 67, 69, 71, 72];
    let ped_notes: Vec<u8> = vec![36, 41, 43, 48];
    for &sid in &chosen_stops {
        if let Some(stop) = organ.stop(sid) {
            let (lo, hi) = if stop.manual_id == 0 { (36, 48) } else { (48, 72) };
            for map in &stop.mappings {
                bank.load_rank(&organ, map.rank_id, Some((lo, hi)))?;
            }
        }
    }
    let load_ms = t_load.elapsed().as_secs_f64() * 1000.0;

    let sr = 48_000u32;
    let block = 128usize;
    let mut engine = OrganEngine::new(
        organ,
        bank,
        EngineConfig {
            sample_rate: sr,
            sync_streaming: true,
            ..Default::default()
        },
    );
    for &sid in &chosen_stops {
        engine.set_stop(sid, true);
    }

    // Build a deterministic 9-second musical test sequence:
    // - 0.0..2.0s: C major cadence chord (held sustain)
    // - 2.0..3.6s: Rapid staccato repetition on G4 (tests duration-aware short releases & overlap!)
    // - 3.6..5.2s: F major -> G7 -> C major cadence with pedal bass
    // - 5.2..9.0s: Full release tail decay
    #[derive(Clone, Copy)]
    enum Ev {
        Down(u16, u8),
        Up(u16, u8),
    }
    let mut events: Vec<(usize, Ev)> = Vec::new();
    let at = |sec: f64| (sec * sr as f64) as usize;

    // Chord 1: C major
    for &n in &[48, 55, 60, 64] {
        events.push((at(0.05), Ev::Down(1, n)));
    }
    events.push((at(0.05), Ev::Down(0, 36)));
    for &n in &[48, 55, 60, 64] {
        events.push((at(1.80), Ev::Up(1, n)));
    }
    events.push((at(1.80), Ev::Up(0, 36)));

    // Rapid staccato notes (120 ms held, 80 ms gap) -> exercises short release classes!
    for i in 0..6 {
        let t = 2.05 + i as f64 * 0.22;
        let note = hw_notes[(i + 5) % hw_notes.len()];
        events.push((at(t), Ev::Down(1, note)));
        events.push((at(t + 0.12), Ev::Up(1, note)));
    }

    // Final cadence: F -> G -> C
    for &n in &[53, 57, 60, 65] {
        events.push((at(3.50), Ev::Down(1, n)));
    }
    events.push((at(3.50), Ev::Down(0, ped_notes[1])));
    for &n in &[53, 57, 60, 65] {
        events.push((at(4.15), Ev::Up(1, n)));
    }
    events.push((at(4.15), Ev::Up(0, ped_notes[1])));

    for &n in &[55, 59, 62, 67] {
        events.push((at(4.20), Ev::Down(1, n)));
    }
    events.push((at(4.20), Ev::Down(0, ped_notes[2])));
    for &n in &[55, 59, 62, 67] {
        events.push((at(4.85), Ev::Up(1, n)));
    }
    events.push((at(4.85), Ev::Up(0, ped_notes[2])));

    for &n in &[48, 52, 55, 60, 64, 72] {
        events.push((at(4.90), Ev::Down(1, n)));
    }
    events.push((at(4.90), Ev::Down(0, 36)));
    for &n in &[48, 52, 55, 60, 64, 72] {
        events.push((at(6.20), Ev::Up(1, n)));
    }
    events.push((at(6.20), Ev::Up(0, 36)));

    events.sort_by_key(|(f, _)| *f);

    let total_frames = at(9.5);
    let mut interleaved = Vec::with_capacity(total_frames * 2);
    let mut buf_l = vec![0.0_f32; block];
    let mut buf_r = vec![0.0_f32; block];

    let t_render = Instant::now();
    let mut ev_idx = 0usize;
    let mut frame = 0usize;
    while frame < total_frames {
        let chunk = block.min(total_frames - frame);
        while ev_idx < events.len() && events[ev_idx].0 < frame + chunk {
            match events[ev_idx].1 {
                Ev::Down(m, n) => engine.key_down(1, m, n, 100),
                Ev::Up(m, n) => engine.key_up(1, m, n),
            }
            ev_idx += 1;
        }
        engine.render_block(&mut buf_l[..chunk], &mut buf_r[..chunk]);
        for i in 0..chunk {
            interleaved.push(buf_l[i]);
            interleaved.push(buf_r[i]);
        }
        frame += chunk;
    }
    let render_s = t_render.elapsed().as_secs_f64();
    let audio_s = total_frames as f64 / sr as f64;

    write_wav_pcm24(out_path, sr, 2, &interleaved)?;

    let peak_dbfs = 20.0 * engine.metrics.peak_output_abs.max(1e-12).log10();
    let nan_count = interleaved.iter().filter(|x| !x.is_finite()).count();

    println!("=== Schwellwerk Offline Render Complete ===");
    println!("Output:          {}", out_path.display());
    println!("Stops engaged:   {:?}", chosen_stops);
    for &sid in &chosen_stops {
        if let Some(s) = engine.organ.stop(sid) {
            println!("  - [{}] {} (Manual {})", s.id, s.name, s.manual_id);
        }
    }
    println!(
        "Loaded pipes:    {} ({:.1} MB RAM in {:.1} ms)",
        engine.samples.loaded_pipe_count(),
        engine.samples.resident_bytes() as f64 / (1024.0 * 1024.0),
        load_ms
    );
    println!(
        "Rendered audio:  {:.2} s in {:.3} s ({:.1}x real-time)",
        audio_s,
        render_s,
        audio_s / render_s.max(1e-9)
    );
    println!("Peak voices:     {} (steals: {})", engine.metrics.peak_voices, engine.metrics.voice_steals);
    println!(
        "Releases:        {} aligned (mean NCC={:.4}, min NCC={:.4})",
        engine.metrics.total_releases_aligned,
        engine.metrics.mean_release_ncc(),
        engine.metrics.min_release_ncc
    );
    println!("Peak level:      {:.2} dBFS | NaNs: {}", peak_dbfs, nan_count);
    Ok(())
}

fn cmd_bench_wind() {
    println!("=== Lumped Wind Solver Validation vs Koenig 2026 (22 Pipes @ 51.2 kHz) ===");
    println!("Reference: Villegas Curulla et al., Acta Acustica 2026, Zenodo 10.5281/zenodo.20445756");
    println!();
    println!(
        "{:<8} | {:>11} | {:>11} | {:>13} | {:>13}",
        "Sigma", "Pg RMSE", "Pf RMSE", "PRT_grv RMSE", "PRT_f RMSE"
    );
    println!("{:-<8}-+-{:-<11}-+-{:-<11}-+-{:-<13}-+-{:-<13}", "", "", "", "", "");
    for sigma in [0.0, 0.5, 0.85, 0.95, 1.0] {
        let r = validate_against_koenig_2026(sigma, 1.0);
        println!(
            "{:<8.2} | {:>8.4} Pa | {:>8.4} Pa | {:>10.3} ms | {:>10.3} ms",
            r.sigma, r.pg_steady_rmse_pa, r.pf_steady_rmse_pa, r.prt_grv_rmse_ms, r.prt_f_rmse_ms
        );
    }
}

fn cmd_bench_swell() {
    let p = SwellBoxParams::default();
    println!("=== Dal Moro (2023) Two-Path Swell Box Insertion Loss (dB vs Open) ===");
    println!(
        "Params: wall_floor={:.2}, wall_hf_iso={:.1} dB, gamma={:.2}, internal_buildup=+{:.1} dB",
        p.min_wall_gain, p.wall_hf_isolation_db, p.opening_gamma, p.internal_buildup_db
    );
    println!();
    println!(
        "{:<10} | {:>10} | {:>12} | {:>10} | {:>10}",
        "Freq (Hz)", "Closed 0%", "Slit 4%", "Half 50%", "Open 100%"
    );
    println!("{:-<10}-+-{:-<10}-+-{:-<12}-+-{:-<10}-+-{:-<10}", "", "", "", "", "");
    for freq in [125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0] {
        let il0 = measure_insertion_loss_db(p, 0.0, freq);
        let il4 = measure_insertion_loss_db(p, 0.04, freq);
        let il50 = measure_insertion_loss_db(p, 0.50, freq);
        let il100 = measure_insertion_loss_db(p, 1.0, freq);
        println!(
            "{:<10.0} | {:>7.2} dB | {:>9.2} dB | {:>7.2} dB | {:>7.2} dB",
            freq, il0, il4, il50, il100
        );
    }
}

fn cmd_bench_stream(odf_path: &Path, block_frames: usize) -> Result<(), Box<dyn std::error::Error>> {
    let t_parse = Instant::now();
    let (organ, _) = import_organ(odf_path)?;
    let parse_ms = t_parse.elapsed().as_secs_f64() * 1000.0;

    let t_load = Instant::now();
    let mut bank = SampleBank::with_policy(LoadPolicy::HybridStream {
        attack_preload_ms: 400,
        release_preload_ms: 300,
    });
    bank.load_all_ranks(&organ)?;
    let load_s = t_load.elapsed().as_secs_f64();

    let res_mb = bank.resident_bytes() as f64 / (1024.0 * 1024.0);
    let full_mb = bank.full_equivalent_bytes() as f64 / (1024.0 * 1024.0);
    let savings_pct = (1.0 - res_mb / full_mb.max(1e-6)) * 100.0;

    // Stress-test real-time callback latency with 6 stops engaged + dense chords + rapid staccato releases!
    let sr = 48_000u32;
    let mut engine = OrganEngine::new(
        organ,
        bank,
        EngineConfig {
            sample_rate: sr,
            stream_slots: 256,
            sync_streaming: false,
            ..Default::default()
        },
    );

    let mut engaged = 0usize;
    let stop_ids: Vec<u16> = engine
        .organ
        .stops
        .iter()
        .filter(|s| {
            let l = s.name.to_lowercase();
            !l.contains("noise") && !l.contains("action") && !s.mappings.is_empty() && s.manual_id == 1
        })
        .take(6)
        .map(|s| s.id)
        .collect();
    for sid in stop_ids {
        engine.set_stop(sid, true);
        engaged += 1;
    }

    let budget_us = (block_frames as f64 / sr as f64) * 1e6;
    let total_blocks = (sr as usize * 4) / block_frames; // 4 seconds of dense play
    let mut buf_l = vec![0.0_f32; block_frames];
    let mut buf_r = vec![0.0_f32; block_frames];
    let mut times_us = Vec::with_capacity(total_blocks);

    let chord = [48u8, 52, 55, 60, 64, 67, 72];
    for b in 0..total_blocks {
        let t_sec = (b * block_frames) as f64 / sr as f64;
        // Repeatedly strike & release 7-note chords across 6 stops (= 42 pipes/chord -> rapid release stacking!)
        let step_in_cycle = (t_sec * 4.0) as usize;
        let prev_step = if b == 0 {
            usize::MAX
        } else {
            (((b - 1) * block_frames) as f64 / sr as f64 * 4.0) as usize
        };
        if step_in_cycle != prev_step {
            if step_in_cycle % 2 == 0 {
                for &n in &chord {
                    engine.key_down(1, 1, n, 100);
                }
            } else {
                for &n in &chord {
                    engine.key_up(1, 1, n);
                }
            }
        }

        let t0 = Instant::now();
        engine.render_block(&mut buf_l, &mut buf_r);
        times_us.push(t0.elapsed().as_secs_f64() * 1e6);

        // Pace slightly less than RT? No — sleep briefly every 10 blocks so the async disk thread
        // runs on a realistic real-time cadence.
        if b % 4 == 0 {
            std::thread::sleep(std::time::Duration::from_micros(
                (budget_us * 0.5) as u64,
            ));
        }
    }

    times_us.sort_by(|a, b| a.total_cmp(b));
    let mean_us = times_us.iter().sum::<f64>() / times_us.len().max(1) as f64;
    let p99 = times_us[(times_us.len() * 99) / 100];
    let p9999 = times_us[(times_us.len() * 9999) / 10000];
    let max_us = *times_us.last().unwrap_or(&0.0);
    let misses = times_us.iter().filter(|&&t| t > budget_us).count();

    println!("=== Full-Organ Hybrid Streaming & Real-Time Deadline Benchmark ===");
    println!("Organ:           {}", engine.organ.metadata.name);
    println!("ODF parse time:  {:.1} ms", parse_ms);
    println!("Full load time:  {:.2} s ({} pipes, {} samples)", load_s, engine.samples.loaded_pipe_count(), engine.samples.loaded_sample_count());
    println!(
        "RAM footprint:   {:.1} MB resident vs {:.1} MB full-PCM ({:.1}% saved)",
        res_mb, full_mb, savings_pct
    );
    println!("Workload:        {} stops x 7-note chord cycling, block={} frames @ {} Hz (budget {:.0} us)", engaged, block_frames, sr, budget_us);
    println!(
        "Peak voices:     {} | Stream opens: {} | Stream underruns: {}",
        engine.metrics.peak_voices, engine.metrics.stream_opens, engine.metrics.stream_underruns
    );
    println!(
        "Callback latency: mean={:.1} us | p99={:.1} us | p99.99={:.1} us | max={:.1} us | deadline misses={}/{}",
        mean_us, p99, p9999, max_us, misses, times_us.len()
    );
    Ok(())
}

fn cmd_bench_room() {
    let preset = RoomPreset::st_jakobus_ilmenau();
    let rep = validate_room_against_st_jakobus(preset);
    println!("=== Spatial Room Engine Validation vs MusicSphere St. Jakobus Church Ilmenau ===");
    println!("Preset:    {}", preset.name);
    println!("Reference: Zenodo 10.5281/zenodo.19496982 (108 omnidirectional SRIRs, 2.0 s @ 48 kHz)");
    println!();
    println!(
        "Full-band 20-dB decay (D20): {:.3} s  (St. Jakobus median: 0.657 s, p10-p90: 0.541-0.682 s)",
        rep.fullband_d20_s
    );
    println!(
        "Early energy (first 10 ms):  {:.1}%   (St. Jakobus median: 24.3%,  p10-p90: 7.2-65.5%)",
        rep.energy_10ms_pct
    );
    println!(
        "Early energy (first 50 ms):  {:.1}%   (St. Jakobus median: 52.9%,  p10-p90: 31.3-88.6%)",
        rep.energy_50ms_pct
    );
    println!("Clarity index C80:           {:+.2} dB", rep.c80_db);
    println!();
    println!(
        "{:<14} | {:>10} | {:>12} | {:>10} | {:>16}",
        "Octave Band", "Model D20", "Jakobus Med", "Error", "Jakobus p10-p90"
    );
    println!(
        "{:-<14}-+-{:-<10}-+-{:-<12}-+-{:-<10}-+-{:-<16}",
        "", "", "", "", ""
    );
    for (i, b) in ST_JAKOBUS_BANDS.iter().enumerate() {
        println!(
            "{:<14} | {:>8.3} s | {:>10.3} s | {:>+8.3} s | {:.3} - {:.3} s",
            b.label, rep.band_d20_s[i], b.median_d20_s, rep.band_err_s[i], b.p10_d20_s, b.p90_d20_s
        );
    }
    println!();
    println!("6-Band D20 RMSE: {:.3} s", rep.band_rmse_s);
}

#[derive(Debug, Serialize)]
struct AbClipMetrics {
    file: String,
    condition: String,
    rms_dbfs: f32,
    peak_dbfs: f32,
    stereo_corr: f32,
    hf_brightness_db: f32,
    mean_release_ncc: f32,
    peak_voices: usize,
    render_x_rt: f64,
}

#[derive(Debug, Serialize)]
struct AbPairRecord {
    pair_id: String,
    experiment: String,
    description: String,
    clip_a: AbClipMetrics,
    clip_b: AbClipMetrics,
}

#[derive(Debug, Serialize)]
struct AbKitManifest {
    organ_name: String,
    seed: u64,
    target_rms_dbfs: f32,
    pairs: Vec<AbPairRecord>,
}

fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn analyze_and_normalize_stereo(samples: &mut [f32], target_rms_dbfs: f32) -> (f32, f32, f32, f32) {
    let frames = samples.len() / 2;
    if frames == 0 {
        return (-120.0, -120.0, 0.0, 0.0);
    }
    let mut sum_sq = 0.0_f64;
    let mut peak = 0.0_f32;
    for &s in samples.iter() {
        sum_sq += (s as f64) * (s as f64);
        peak = peak.max(s.abs());
    }
    let rms = (sum_sq / samples.len() as f64).sqrt() as f32;
    let target_rms = 10.0_f32.powf(target_rms_dbfs / 20.0);
    // Match integrated RMS while capping peak safely below -1.0 dBFS.
    let mut gain = if rms > 1e-7 { target_rms / rms } else { 1.0 };
    let max_peak_gain = if peak > 1e-7 { 0.89 / peak } else { 1.0 };
    gain = gain.min(max_peak_gain);
    for s in samples.iter_mut() {
        *s *= gain;
    }

    // Compute post-normalization metrics: RMS dBFS, Peak dBFS, stereo correlation,
    // and simple first-difference HF brightness ratio (dB).
    let mut e_l = 0.0_f64;
    let mut e_r = 0.0_f64;
    let mut dot = 0.0_f64;
    let mut e_diff = 0.0_f64;
    let mut norm_peak = 0.0_f32;
    for f in 0..frames {
        let l = samples[f * 2];
        let r = samples[f * 2 + 1];
        norm_peak = norm_peak.max(l.abs()).max(r.abs());
        e_l += (l as f64).powi(2);
        e_r += (r as f64).powi(2);
        dot += (l as f64) * (r as f64);
        if f > 0 {
            let dl = l - samples[(f - 1) * 2];
            let dr = r - samples[(f - 1) * 2 + 1];
            e_diff += (dl as f64).powi(2) + (dr as f64).powi(2);
        }
    }
    let final_rms = ((e_l + e_r) / samples.len() as f64).sqrt().max(1e-12) as f32;
    let rms_db = 20.0 * final_rms.log10();
    let peak_db = 20.0 * norm_peak.max(1e-12).log10();
    let corr = if e_l * e_r > 1e-18 {
        (dot / (e_l * e_r).sqrt()) as f32
    } else {
        0.0
    };
    let hf_db = (10.0 * (e_diff / (e_l + e_r).max(1e-18)).max(1e-12).log10()) as f32;
    (rms_db, peak_db, corr, hf_db)
}

fn cmd_ab_kit(
    organ_path: &Path,
    out_dir: &Path,
    seed: u64,
) -> Result<(), Box<dyn std::error::Error>> {
    std::fs::create_dir_all(out_dir)?;
    let (organ, _) = import_organ(organ_path)?;

    // Prefer an enclosed manual when available so Pair 1's Dal Moro swell sweep is active!
    let is_stop_enclosed = |sid: u16| -> bool {
        organ.stop(sid).is_some_and(|s| {
            s.mappings.iter().any(|m| {
                organ
                    .rank(m.rank_id)
                    .and_then(|r| organ.windchest(r.windchest_id))
                    .is_some_and(|wc| !wc.enclosures.is_empty())
            })
        })
    };
    let target_manual = organ
        .manuals
        .iter()
        .find(|m| m.id != 0 && m.stops.iter().any(|&sid| is_stop_enclosed(sid)))
        .or_else(|| organ.manuals.iter().find(|m| m.id != 0 && !m.stops.is_empty()))
        .or_else(|| organ.manuals.first())
        .map(|m| m.id)
        .unwrap_or(1);

    let chosen_stops: Vec<u16> = organ
        .manual(target_manual)
        .map(|m| {
            let mut picks: Vec<u16> = m
                .stops
                .iter()
                .copied()
                .filter(|&sid| {
                    organ.stop(sid).is_some_and(|s| {
                        let l = s.name.to_lowercase();
                        !l.contains("noise")
                            && !l.contains("action")
                            && !s.mappings.is_empty()
                            && is_stop_enclosed(sid)
                    })
                })
                .take(2)
                .collect();
            if picks.is_empty() {
                picks = m
                    .stops
                    .iter()
                    .copied()
                    .filter(|&sid| {
                        organ.stop(sid).is_some_and(|s| {
                            let l = s.name.to_lowercase();
                            !l.contains("noise") && !l.contains("action") && !s.mappings.is_empty()
                        })
                    })
                    .take(2)
                    .collect();
            }
            picks
        })
        .unwrap_or_default();

    let mut bank = SampleBank::with_policy(LoadPolicy::HybridStream {
        attack_preload_ms: 400,
        release_preload_ms: 300,
    });
    for &sid in &chosen_stops {
        if let Some(s) = organ.stop(sid) {
            for map in &s.mappings {
                bank.load_rank(&organ, map.rank_id, Some((48, 72)))?;
            }
        }
    }

    let sr = 48_000u32;
    let total_frames = (sr as usize) * 5; // 5.0 s musical cadence per clip
    let block = 128usize;
    let target_rms_dbfs = -18.0_f32;

    let render_variant = |cfg: EngineConfig,
                          sweep_swell: bool,
                          detune_cents: f64|
     -> (Vec<f32>, f32, usize, f64) {
        let mut org_copy = organ.clone();
        org_copy.voicing.pitch_tuning_cents += detune_cents;
        // Build fresh bank view referencing already-loaded ranks (fast!).
        let mut local_bank = SampleBank::with_policy(LoadPolicy::HybridStream {
            attack_preload_ms: 400,
            release_preload_ms: 300,
        });
        for &sid in &chosen_stops {
            if let Some(s) = org_copy.stop(sid) {
                for map in &s.mappings {
                    let _ = local_bank.load_rank(&org_copy, map.rank_id, Some((48, 72)));
                }
            }
        }
        let mut eng = OrganEngine::new(org_copy, local_bank, cfg);
        for &sid in &chosen_stops {
            eng.set_stop(sid, true);
        }
        let enc_id = eng.organ.enclosures.first().map(|e| e.id);
        let chord1 = [48u8, 55, 60, 64];
        let chord2 = [53u8, 57, 60, 65];
        let chord3 = [48u8, 52, 55, 60, 64, 72];

        let mut out = Vec::with_capacity(total_frames * 2);
        let mut bl = vec![0.0_f32; block];
        let mut br = vec![0.0_f32; block];
        let t0 = Instant::now();
        let mut frame = 0usize;
        let mut stage = 0u8;
        while frame < total_frames {
            let chunk = block.min(total_frames - frame);
            let t = frame as f64 / sr as f64;
            if stage == 0 && t >= 0.05 {
                for &n in &chord1 {
                    eng.key_down(1, target_manual, n, 100);
                }
                stage = 1;
            } else if stage == 1 && t >= 1.40 {
                for &n in &chord1 {
                    eng.key_up(1, target_manual, n);
                }
                for &n in &chord2 {
                    eng.key_down(1, target_manual, n, 100);
                }
                stage = 2;
            } else if stage == 2 && t >= 2.20 {
                for &n in &chord2 {
                    eng.key_up(1, target_manual, n);
                }
                for &n in &chord3 {
                    eng.key_down(1, target_manual, n, 100);
                }
                stage = 3;
            } else if stage == 3 && t >= 3.20 {
                for &n in &chord3 {
                    eng.key_up(1, target_manual, n);
                }
                stage = 4;
            }
            if sweep_swell && let Some(eid) = enc_id {
                // Smooth closed -> open -> closed swell sweep
                let pos = (0.5 - 0.5 * (std::f64::consts::TAU * (t / 3.2).min(1.0)).cos()) as f32;
                eng.set_enclosure(1, eid, pos);
            }
            eng.render_block(&mut bl[..chunk], &mut br[..chunk]);
            for i in 0..chunk {
                out.push(bl[i]);
                out.push(br[i]);
            }
            frame += chunk;
        }
        let elapsed = t0.elapsed().as_secs_f64().max(1e-9);
        let x_rt = (total_frames as f64 / sr as f64) / elapsed;
        (
            out,
            eng.metrics.mean_release_ncc(),
            eng.metrics.peak_voices,
            x_rt,
        )
    };

    let experiments: Vec<(&str, &str, &str, EngineConfig, bool, f64, &str, EngineConfig, bool, f64)> = vec![
        (
            "pair_01",
            "Dal Moro Two-Path Swell Sweep vs Static Open",
            "sw_two_path_swell",
            EngineConfig { sample_rate: sr, sync_streaming: true, ..Default::default() },
            true,
            0.0,
            "static_open_reference",
            EngineConfig { sample_rate: sr, sync_streaming: true, ..Default::default() },
            false,
            0.0,
        ),
        (
            "pair_02",
            "Persistent St. Jakobus Spatial Room Engine ON vs OFF",
            "st_jakobus_room_on",
            EngineConfig { sample_rate: sr, sync_streaming: true, enable_room_engine: true, ..Default::default() },
            false,
            0.0,
            "room_engine_off",
            EngineConfig { sample_rate: sr, sync_streaming: true, enable_room_engine: false, ..Default::default() },
            false,
            0.0,
        ),
        (
            "pair_03",
            "32-Tap Adaptive Sinc vs 4-Tap Hermite (+35c Retuning Stress)",
            "sinc_reference32",
            EngineConfig { sample_rate: sr, sync_streaming: true, resampler_quality: ResamplerQuality::Reference32, ..Default::default() },
            false,
            35.0,
            "fast_hermite4",
            EngineConfig { sample_rate: sr, sync_streaming: true, resampler_quality: ResamplerQuality::FastHermite, ..Default::default() },
            false,
            35.0,
        ),
    ];

    let mut pairs = Vec::new();
    let mut sheet = String::from("# Schwellwerk Blind A/B Listening Evaluation Sheet\n\n");
    sheet.push_str(&format!("Organ: **{}** (all pairs loudness-matched to {:.1} dBFS RMS)\n\n", organ.metadata.name, target_rms_dbfs));
    sheet.push_str("Listen to each pair (`A` vs `B`) without opening `answer_key.json`. Note which clip sounds more natural/realistic and why.\n\n");
    sheet.push_str("| Pair | Files | Preferred (A / B / Tie) | Notes |\n|---|---|---|---|\n");

    for (idx, (pid, desc, name_x, cfg_x, sw_x, dt_x, name_y, cfg_y, sw_y, dt_y)) in
        experiments.into_iter().enumerate()
    {
        let (mut pcm_x, ncc_x, pv_x, xrt_x) = render_variant(cfg_x, sw_x, dt_x);
        let (mut pcm_y, ncc_y, pv_y, xrt_y) = render_variant(cfg_y, sw_y, dt_y);
        let (rms_x, pk_x, corr_x, hf_x) = analyze_and_normalize_stereo(&mut pcm_x, target_rms_dbfs);
        let (rms_y, pk_y, corr_y, hf_y) = analyze_and_normalize_stereo(&mut pcm_y, target_rms_dbfs);

        let flip = (splitmix64(seed.wrapping_add(idx as u64 + 1)) & 1) == 1;
        let file_a = format!("{pid}_A.wav");
        let file_b = format!("{pid}_B.wav");

        let (clip_a, clip_b) = if !flip {
            write_wav_pcm24(out_dir.join(&file_a), sr, 2, &pcm_x)?;
            write_wav_pcm24(out_dir.join(&file_b), sr, 2, &pcm_y)?;
            (
                AbClipMetrics { file: file_a.clone(), condition: name_x.into(), rms_dbfs: rms_x, peak_dbfs: pk_x, stereo_corr: corr_x, hf_brightness_db: hf_x, mean_release_ncc: ncc_x, peak_voices: pv_x, render_x_rt: xrt_x },
                AbClipMetrics { file: file_b.clone(), condition: name_y.into(), rms_dbfs: rms_y, peak_dbfs: pk_y, stereo_corr: corr_y, hf_brightness_db: hf_y, mean_release_ncc: ncc_y, peak_voices: pv_y, render_x_rt: xrt_y },
            )
        } else {
            write_wav_pcm24(out_dir.join(&file_a), sr, 2, &pcm_y)?;
            write_wav_pcm24(out_dir.join(&file_b), sr, 2, &pcm_x)?;
            (
                AbClipMetrics { file: file_a.clone(), condition: name_y.into(), rms_dbfs: rms_y, peak_dbfs: pk_y, stereo_corr: corr_y, hf_brightness_db: hf_y, mean_release_ncc: ncc_y, peak_voices: pv_y, render_x_rt: xrt_y },
                AbClipMetrics { file: file_b.clone(), condition: name_x.into(), rms_dbfs: rms_x, peak_dbfs: pk_x, stereo_corr: corr_x, hf_brightness_db: hf_x, mean_release_ncc: ncc_x, peak_voices: pv_x, render_x_rt: xrt_x },
            )
        };

        sheet.push_str(&format!("| `{pid}` | `{file_a}` vs `{file_b}` | | |\n"));
        pairs.push(AbPairRecord {
            pair_id: pid.into(),
            experiment: pid.into(),
            description: desc.into(),
            clip_a,
            clip_b,
        });
    }

    let manifest = AbKitManifest {
        organ_name: organ.metadata.name.clone(),
        seed,
        target_rms_dbfs,
        pairs,
    };
    std::fs::write(out_dir.join("README.md"), sheet)?;
    std::fs::write(
        out_dir.join("answer_key.json"),
        serde_json::to_string_pretty(&manifest)?,
    )?;

    println!("=== Schwellwerk Blind A/B Evaluation Kit Generated ===");
    println!("Directory:   {}", out_dir.display());
    println!("Organ:       {} (seed={seed})", manifest.organ_name);
    println!("Pairs:       {} (6 loudness-matched 24-bit stereo WAVs)", manifest.pairs.len());
    println!("Sheet:       {}", out_dir.join("README.md").display());
    println!("Sealed key:  {}", out_dir.join("answer_key.json").display());
    let _ = bank;
    Ok(())
}

fn cmd_bench_spectral(odf_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let t0 = Instant::now();
    let (organ, _) = import_organ(odf_path)?;
    let mut bank = SampleBank::with_policy(LoadPolicy::HybridStream {
        attack_preload_ms: 400,
        release_preload_ms: 300,
    });
    bank.load_all_ranks(&organ)?;
    let load_s = t0.elapsed().as_secs_f64();

    let ta = Instant::now();
    let (analyzed, eligible, mean_h) = bank.analyze_flue_spectral_sustains(&organ);
    let ana_s = ta.elapsed().as_secs_f64();

    let model_bytes = analyzed * std::mem::size_of::<schwellwerk_dsp::spectral_sustain::SpectralSustainModel>();
    println!("=== Hybrid Spectral Flue Sustain Benchmark ===");
    println!("Organ:          {} ({} ranks)", organ.metadata.name, organ.ranks.len());
    println!("Load time:      {:.2} s | Parallel analysis: {:.2} s", load_s, ana_s);
    println!(
        "Qualified:      {analyzed} / {eligible} eligible flue loops ({:.1}%), mean harmonicity = {:.3}",
        100.0 * analyzed as f64 / eligible.max(1) as f64,
        mean_h
    );
    println!(
        "Model RAM:      {:.2} MB ({} B / pipe) vs full sustain loop RAM",
        model_bytes as f64 / (1024.0 * 1024.0),
        std::mem::size_of::<schwellwerk_dsp::spectral_sustain::SpectralSustainModel>()
    );
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn cmd_render_midi(
    odf_path: &Path,
    midi_path: &Path,
    out_wav: &Path,
    stop_filter: Option<&[String]>,
    trem_filter: Option<&[String]>,
    pedal_first: bool,
    enable_blower: bool,
    enable_key_action: bool,
    enable_pipe_coupling: bool,
    allow_wet_pitch: bool,
    enable_spectral_sustain: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let t0 = Instant::now();
    let (organ, _) = import_organ(odf_path)?;
    let song = parse_midi_file(midi_path)?;
    let mut bank = SampleBank::with_policy(LoadPolicy::HybridStream {
        attack_preload_ms: 400,
        release_preload_ms: 300,
    });
    bank.load_all_ranks(&organ)?;
    if enable_spectral_sustain {
        let ta = Instant::now();
        let (analyzed, eligible, mean_h) = bank.analyze_flue_spectral_sustains(&organ);
        println!(
            "Spectral sustain: analyzed {analyzed}/{eligible} flue pipes (mean harmonicity {mean_h:.3}) in {:.2} s",
            ta.elapsed().as_secs_f64()
        );
    }
    let load_s = t0.elapsed().as_secs_f64();

    let sr = 48_000u32;
    let mut engine = OrganEngine::new(
        organ.clone(),
        bank,
        EngineConfig {
            sample_rate: sr,
            sync_streaming: true,
            enable_wind_model: true,
            allow_wet_wind_pitch_mod: allow_wet_pitch,
            enable_pipe_coupling,
            enable_blower_ambient: enable_blower,
            enable_key_action_noise: enable_key_action,
            enable_spectral_sustain,
            ..Default::default()
        },
    );

    if let Some(filters) = stop_filter {
        // Disengage all musical stops first (leaving KeyAction utility layers untouched),
        // then engage matching stops (by numeric ID or substring).
        for st in &organ.stops {
            if st.kind == schwellwerk_core::StopKind::Musical {
                engine.set_stop(st.id, false);
            }
        }
        let mut engaged = Vec::new();
        for f in filters {
            let fl = f.trim().to_lowercase();
            if fl.is_empty() {
                continue;
            }
            if let Ok(id) = fl.parse::<u16>() {
                if let Some(st) = organ.stops.iter().find(|s| s.id == id) {
                    engine.set_stop(st.id, true);
                    engaged.push(format!("[{}] {}", st.id, st.name));
                    continue;
                }
            }
            if let Some(st) = organ
                .stops
                .iter()
                .find(|s| s.kind == schwellwerk_core::StopKind::Musical && s.name.to_lowercase().contains(&fl))
            {
                engine.set_stop(st.id, true);
                engaged.push(format!("[{}] {}", st.id, st.name));
            } else {
                eprintln!("Warning: stop filter '{f}' matched no stop");
            }
        }
        println!("Engaged {} stops: {}", engaged.len(), engaged.join(", "));
    } else if !organ
        .stops
        .iter()
        .any(|s| s.kind == schwellwerk_core::StopKind::Musical && s.default_engaged)
    {
        // Engage a balanced default registration if none are engaged by default.
        for m in &organ.manuals {
            for st in organ
                .stops
                .iter()
                .filter(|s| {
                    s.kind == schwellwerk_core::StopKind::Musical
                        && s.manual_id == m.id
                        && !s.mappings.is_empty()
                })
                .take(3)
            {
                engine.set_stop(st.id, true);
            }
        }
    }

    if let Some(tfilters) = trem_filter {
        let mut t_engaged = Vec::new();
        for f in tfilters {
            let fl = f.trim().to_lowercase();
            if fl.is_empty() {
                continue;
            }
            if let Some(tr) = organ
                .tremulants
                .iter()
                .find(|t| t.name.to_lowercase().contains(&fl) || t.id.to_string() == fl)
            {
                engine.set_tremulant(tr.id, true);
                t_engaged.push(format!("[{}] {}", tr.id, tr.name));
            } else {
                eprintln!("Warning: tremulant filter '{f}' matched no tremulant");
            }
        }
        println!("Engaged {} tremulants: {}", t_engaged.len(), t_engaged.join(", "));
    }

    // Build sequential MIDI channel -> manual map.
    let mut ch_to_manual = [1u16; 16];
    let mut ordered: Vec<u16> = Vec::new();
    if pedal_first && organ.manuals.iter().any(|m| m.id == 0) {
        ordered.push(0);
    }
    ordered.extend(organ.manuals.iter().map(|m| m.id).filter(|&id| id != 0));
    if !pedal_first && organ.manuals.iter().any(|m| m.id == 0) {
        ordered.push(0);
    }
    if !ordered.is_empty() {
        for (ch, slot) in ch_to_manual.iter_mut().enumerate() {
            *slot = ordered.get(ch).copied().unwrap_or(ordered[0]);
        }
    }

    let total_secs = song.duration_secs + 5.5;
    let total_frames = (total_secs * sr as f64).ceil() as usize;
    let block = 128usize;
    let mut out = Vec::with_capacity(total_frames * 2);
    let mut bl = vec![0.0_f32; block];
    let mut br = vec![0.0_f32; block];

    let render_t0 = Instant::now();
    let mut ev_idx = 0usize;
    let mut frame_pos = 0usize;
    while frame_pos < total_frames {
        let cur_secs = frame_pos as f64 / sr as f64;
        while ev_idx < song.events.len() && song.events[ev_idx].time_secs <= cur_secs {
            match song.events[ev_idx].msg {
                MidiTrackMsg::NoteOn {
                    channel,
                    note,
                    velocity,
                } => {
                    let mid = ch_to_manual[(channel as usize) & 15];
                    engine.key_down(1, mid, note, velocity);
                }
                MidiTrackMsg::NoteOff { channel, note } => {
                    let mid = ch_to_manual[(channel as usize) & 15];
                    engine.key_up(1, mid, note);
                }
                MidiTrackMsg::ControlChange { cc: 7 | 11, value, .. } => {
                    if let Some(enc) = organ.enclosures.first() {
                        engine.set_enclosure(1, enc.id, value as f32 / 127.0);
                    }
                }
                _ => {}
            }
            ev_idx += 1;
        }
        let n = (total_frames - frame_pos).min(block);
        engine.render_block(&mut bl[..n], &mut br[..n]);
        for i in 0..n {
            out.push(bl[i]);
            out.push(br[i]);
        }
        frame_pos += n;
    }
    let render_s = render_t0.elapsed().as_secs_f64();
    write_wav_pcm24(out_wav, sr, 2, &out)?;

    println!(
        "Rendered '{}' on {} ({:.1} s audio) in {:.2} s ({:.1}x RT, load {:.2} s) -> {}",
        song.name,
        organ.metadata.name,
        total_secs,
        render_s,
        total_secs / render_s.max(1e-6),
        load_s,
        out_wav.display()
    );
    println!(
        "Peak: {:.4} | Peak voices: {} | Mean release NCC: {:.4} | Underruns: {}",
        engine.metrics.peak_output_abs,
        engine.metrics.peak_voices,
        engine.metrics.mean_release_ncc(),
        engine.metrics.stream_underruns
    );
    Ok(())
}

fn cmd_devices() {
    println!("=== Audio Output Devices ===");
    for (i, d) in list_audio_output_devices().iter().enumerate() {
        println!("  [{i}] {d}");
    }
    println!();
    println!("=== MIDI Input Ports ===");
    let ports = list_midi_input_ports();
    if ports.is_empty() {
        println!("  (none detected)");
    } else {
        for (i, p) in ports.iter().enumerate() {
            println!("  [{i}] {p}");
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        usage();
        std::process::exit(1);
    }
    match args[1].as_str() {
        "bench-wind" => {
            cmd_bench_wind();
            Ok(())
        }
        "bench-swell" => {
            cmd_bench_swell();
            Ok(())
        }
        "bench-room" => {
            cmd_bench_room();
            Ok(())
        }
        "devices" => {
            cmd_devices();
            Ok(())
        }
        "inspect" if args.len() >= 3 => cmd_inspect(Path::new(&args[2])),
        "bench-release" if args.len() >= 3 => {
            let max_pipes = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(20);
            cmd_bench_release(Path::new(&args[2]), max_pipes)
        }
        "bench-stream" if args.len() >= 3 => {
            let block = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(64);
            cmd_bench_stream(Path::new(&args[2]), block)
        }
        "bench-spectral" if args.len() >= 3 => cmd_bench_spectral(Path::new(&args[2])),
        "render-demo" if args.len() >= 4 => {
            cmd_render_demo(Path::new(&args[2]), Path::new(&args[3]))
        }
        "render-midi" if args.len() >= 5 => {
            let mut stop_filter: Option<Vec<String>> = None;
            let mut trem_filter: Option<Vec<String>> = None;
            let mut pedal_first = false;
            let mut enable_blower = true;
            let mut enable_key_action = true;
            let mut enable_pipe_coupling = true;
            let mut allow_wet_pitch = false;
            let mut enable_spectral_sustain = false;
            let mut i = 5;
            while i < args.len() {
                if args[i] == "--stops" && i + 1 < args.len() {
                    stop_filter = Some(args[i + 1].split(',').map(|s| s.to_string()).collect());
                    i += 2;
                } else if args[i] == "--tremulants" && i + 1 < args.len() {
                    trem_filter = Some(args[i + 1].split(',').map(|s| s.to_string()).collect());
                    i += 2;
                } else if args[i] == "--pedal-first" {
                    pedal_first = true;
                    i += 1;
                } else if args[i] == "--no-blower" {
                    enable_blower = false;
                    i += 1;
                } else if args[i] == "--no-key-action" {
                    enable_key_action = false;
                    i += 1;
                } else if args[i] == "--no-pipe-coupling" {
                    enable_pipe_coupling = false;
                    i += 1;
                } else if args[i] == "--allow-wet-pitch" {
                    allow_wet_pitch = true;
                    i += 1;
                } else if args[i] == "--spectral-sustain" {
                    enable_spectral_sustain = true;
                    i += 1;
                } else {
                    i += 1;
                }
            }
            cmd_render_midi(
                Path::new(&args[2]),
                Path::new(&args[3]),
                Path::new(&args[4]),
                stop_filter.as_deref(),
                trem_filter.as_deref(),
                pedal_first,
                enable_blower,
                enable_key_action,
                enable_pipe_coupling,
                allow_wet_pitch,
                enable_spectral_sustain,
            )
        }
        "ab-kit" if args.len() >= 4 => {
            let seed = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(42);
            cmd_ab_kit(Path::new(&args[2]), Path::new(&args[3]), seed)
        }
        _ => {
            usage();
            std::process::exit(1);
        }
    }
}
