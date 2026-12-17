//! Schwellwerk headless CLI: ODF inspection, objective DSP benchmarking,
//! and deterministic offline audio rendering.

use schwellwerk_dsp::enclosure::{SwellBoxParams, measure_insertion_loss_db};
use schwellwerk_dsp::release_align::{
    ReleaseAlignConfig, adaptive_crossfade_gains, align_release_go_baseline,
    align_release_multichannel,
};
use schwellwerk_dsp::wind::validate_against_koenig_2026;
use schwellwerk_engine::{
    EngineConfig, LoadPolicy, OrganEngine, SampleBank, list_audio_output_devices,
    list_midi_input_ports,
};
use schwellwerk_formats::odf::import_grandorgue_odf;
use schwellwerk_formats::wav::{read_wav, write_wav_pcm24};
use std::env;
use std::path::Path;
use std::time::Instant;

fn usage() {
    eprintln!(
        "Usage:
  schwellwerk-cli inspect <organ.organ>
  schwellwerk-cli bench-release <organ.organ> [max_pipes]
  schwellwerk-cli bench-wind
  schwellwerk-cli bench-swell
  schwellwerk-cli bench-stream <organ.organ> [block_frames]
  schwellwerk-cli render-demo <organ.organ> <output.wav>
  schwellwerk-cli devices"
    );
}

fn cmd_inspect(odf_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let t0 = Instant::now();
    let (organ, report) = import_grandorgue_odf(odf_path)?;
    let elapsed = t0.elapsed();

    println!("=== Schwellwerk ODF Inspection ===");
    println!("File:        {}", odf_path.display());
    println!("Parse time:  {:.2} ms", elapsed.as_secs_f64() * 1000.0);
    println!("Organ:       {} (Builder: {})", organ.metadata.name, organ.metadata.builder);
    println!("Format:      {} | Acoustics: {:?}", organ.metadata.source_format, organ.metadata.acoustics);
    println!(
        "Master gain: {:.1} dB ({:.1}%)",
        organ.voicing.gain_db, organ.voicing.amplitude_percent
    );
    println!();
    println!("Sections:    {} total ({} GUI/aux skipped)", report.total_sections, report.gui_or_auxiliary_sections_skipped);
    println!("Manuals:     {}", report.manuals_imported);
    println!("Windchests:  {}", report.windchests_imported);
    println!("Enclosures:  {}", report.enclosures_imported);
    println!("Tremulants:  {}", report.tremulants_imported);
    println!("Ranks:       {}", report.ranks_imported);
    println!("Stops:       {}", report.stops_imported);
    println!("Couplers:    {}", report.couplers_imported);
    println!(
        "Pipes:       {} ({} attacks, {} releases, {} borrowed, {} dummy)",
        report.total_pipes,
        report.total_attack_samples,
        report.total_release_samples,
        report.borrowed_pipes,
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
    let (organ, _) = import_grandorgue_odf(odf_path)?;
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
    let (organ, _) = import_grandorgue_odf(odf_path)?;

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
    let (organ, _) = import_grandorgue_odf(odf_path)?;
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
        "render-demo" if args.len() >= 4 => {
            cmd_render_demo(Path::new(&args[2]), Path::new(&args[3]))
        }
        _ => {
            usage();
            std::process::exit(1);
        }
    }
}
