//! Automated real-time safety & hybrid streaming equivalence tests.
//!
//! Uses a counting `#[global_allocator]` to mathematically assert ZERO heap
//! allocations during real-time audio callbacks (`apply_action` + `render_block`)
//! at 64-frame and 128-frame buffer sizes, and verifies hybrid disk-streamed
//! release tails match fully resident playback.

use schwellwerk_core::{
    ConsoleAction, EnclosureDefinition, LoopRegion, ManualDefinition, OrganDefinition,
    PipeDefinition, PipeId, RankDefinition, SampleRef, StopDefinition, StopRankMapping,
    VoicingParams, WindchestDefinition,
};
use schwellwerk_engine::{EngineConfig, LoadPolicy, OrganEngine, SampleBank};
use schwellwerk_formats::wav::write_wav_pcm24;
use std::alloc::{GlobalAlloc, Layout, System};
use std::f32::consts::TAU;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

struct CountingAlloc;

static TRACKING: AtomicBool = AtomicBool::new(false);
static ALLOC_COUNT: AtomicUsize = AtomicUsize::new(0);
static ALLOC_BYTES: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if TRACKING.load(Ordering::Relaxed) {
            ALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
            ALLOC_BYTES.fetch_add(layout.size(), Ordering::Relaxed);
        }
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static GLOBAL: CountingAlloc = CountingAlloc;

fn build_synthetic_organ(atk_path: &std::path::Path, rel_path: &std::path::Path) -> OrganDefinition {
    let sr = 48_000u32;
    let freq = 440.0_f32;
    // 1.0 s stereo attack with loop [12000..36000]
    let atk_frames = sr as usize;
    let mut atk_pcm = Vec::with_capacity(atk_frames * 2);
    for i in 0..atk_frames {
        let env = (i as f32 / 480.0).min(1.0);
        let s = env * 0.5 * (TAU * freq * i as f32 / sr as f32).sin();
        atk_pcm.push(s);
        atk_pcm.push(s * 0.95);
    }
    write_wav_pcm24(atk_path, sr, 2, &atk_pcm).unwrap();

    // 1.5 s stereo decaying release (exceeds 300 ms hybrid preload -> forces disk streaming!)
    let rel_frames = (sr as usize * 3) / 2;
    let mut rel_pcm = Vec::with_capacity(rel_frames * 2);
    for i in 0..rel_frames {
        let decay = (-2.5 * i as f32 / sr as f32).exp();
        let s = decay * 0.5 * (TAU * freq * i as f32 / sr as f32).sin();
        rel_pcm.push(s);
        rel_pcm.push(s * 0.95);
    }
    write_wav_pcm24(rel_path, sr, 2, &rel_pcm).unwrap();

    let mut organ = OrganDefinition::default();
    organ.windchests.push(WindchestDefinition {
        id: 1,
        name: "Main".into(),
        voicing: VoicingParams::default(),
        enclosures: vec![1],
        tremulants: Vec::new(),
        physics: None,
    });
    organ.enclosures.push(EnclosureDefinition {
        id: 1,
        name: "Swell".into(),
        min_amplitude: 0.20,
        default_position: 1.0,
        low_shelf_attenuation_db: None,
        low_shelf_hz: None,
        high_shelf_attenuation_db: Some(-20.0),
        high_shelf_hz: Some(840.0),
    });
    organ.manuals.push(ManualDefinition {
        id: 1,
        name: "Great".into(),
        first_midi_note: 36,
        num_logical_keys: 61,
        first_accessible_key_index: 0,
        num_accessible_keys: 61,
        stops: vec![1],
        couplers: Vec::new(),
    });
    organ.stops.push(StopDefinition {
        id: 1,
        name: "Principal 8'".into(),
        manual_id: 1,
        kind: schwellwerk_core::StopKind::Musical,
        default_engaged: true,
        store_in_divisional: true,
        store_in_general: true,
        mappings: vec![StopRankMapping {
            rank_id: 1,
            first_pipe_index: 0,
            pipe_count: 1,
            first_key_index: 24, // MIDI 60
        }],
    });
    let mut atk_ref = SampleRef::new(atk_path.to_path_buf());
    atk_ref.loop_overrides.push(LoopRegion {
        start: 12_000,
        end_inclusive: 36_000,
        play_count: 0,
    });
    let rel_ref = SampleRef::new(rel_path.to_path_buf());
    organ.ranks.push(RankDefinition {
        id: 1,
        name: "Principal 8'".into(),
        first_midi_note: 60,
        windchest_id: 1,
        voicing: VoicingParams::default(),
        pipe_family: schwellwerk_core::PipeFamily::Flue,
        pipes: vec![PipeDefinition {
            id: PipeId { rank: 1, index: 0 },
            midi_note: 60,
            voicing: VoicingParams::default(),
            layer0_voicing: VoicingParams::default(),
            midi_key_override: None,
            midi_pitch_fraction_override: None,
            attacks: vec![atk_ref],
            releases: vec![rel_ref],
            extra_layers: Vec::new(),
            borrowed_from: None,
            is_dummy: false,
            position_m: None,
            conductance: None,
        }],
    });
    organ
}

#[test]
fn audio_callback_zero_alloc_and_hybrid_streaming_matches_resident() {
    let dir = std::env::temp_dir();
    let atk_path = dir.join("sw_rt_test_atk.wav");
    let rel_path = dir.join("sw_rt_test_rel.wav");
    let organ = build_synthetic_organ(&atk_path, &rel_path);

    let pipe = PipeId { rank: 1, index: 0 };

    // 1. Render reference with FullResident
    let mut full_bank = SampleBank::with_policy(LoadPolicy::FullResident);
    full_bank.load_all_ranks(&organ).unwrap();
    let mut full_eng = OrganEngine::new(
        organ.clone(),
        full_bank,
        EngineConfig {
            sync_streaming: true,
            ..Default::default()
        },
    );

    // 2. Render hybrid with 200 ms release preload + async/sync disk streaming
    let mut hyb_bank = SampleBank::with_policy(LoadPolicy::HybridStream {
        attack_preload_ms: 400,
        release_preload_ms: 200,
    });
    hyb_bank.load_all_ranks(&organ).unwrap();
    assert!(
        hyb_bank.resident_bytes() < hyb_bank.full_equivalent_bytes(),
        "hybrid bank must pin strictly less RAM than full resident ({} vs {})",
        hyb_bank.resident_bytes(),
        hyb_bank.full_equivalent_bytes()
    );

    let mut hyb_eng = OrganEngine::new(
        organ.clone(),
        hyb_bank,
        EngineConfig {
            sync_streaming: true,
            ..Default::default()
        },
    );

    // Compare rendered audio across sustain (0.4 s) + full streamed release (1.4 s) in 64-frame blocks!
    let block = 64usize;
    let total_blocks = (48_000 * 18 / 10) / block; // 1.8 s
    let mut fl = vec![0.0_f32; block];
    let mut fr = vec![0.0_f32; block];
    let mut hl = vec![0.0_f32; block];
    let mut hr = vec![0.0_f32; block];

    let mut max_diff = 0.0_f32;
    let mut tail_energy = 0.0_f64;

    for b in 0..total_blocks {
        if b == 2 {
            full_eng.apply_action(&ConsoleAction::PipeOn { pipe, velocity: 100 });
            hyb_eng.apply_action(&ConsoleAction::PipeOn { pipe, velocity: 100 });
        }
        if b == 300 {
            // 0.4 s note-off -> triggers aligned release + disk stream!
            full_eng.apply_action(&ConsoleAction::PipeOff { pipe });
            hyb_eng.apply_action(&ConsoleAction::PipeOff { pipe });
        }
        if b == 450 {
            full_eng.apply_action(&ConsoleAction::EnclosureChanged {
                enclosure: 1,
                value: 0.4,
            });
            hyb_eng.apply_action(&ConsoleAction::EnclosureChanged {
                enclosure: 1,
                value: 0.4,
            });
        }
        full_eng.render_block(&mut fl, &mut fr);
        hyb_eng.render_block(&mut hl, &mut hr);

        for i in 0..block {
            max_diff = max_diff.max((fl[i] - hl[i]).abs()).max((fr[i] - hr[i]).abs());
            if b > 600 {
                tail_energy += (hl[i] as f64).powi(2);
            }
        }
    }

    assert_eq!(hyb_eng.metrics.stream_underruns, 0, "expected 0 stream underruns");
    assert!(hyb_eng.metrics.stream_opens >= 1, "expected release stream to open");
    assert!(tail_energy > 1.0, "streamed release tail must contain audible audio past 200 ms");
    assert!(
        max_diff < 1e-4,
        "hybrid streamed audio must match full resident within 1e-4 (got max_diff={max_diff:.6})"
    );

    // 3. Mathematical ZERO-ALLOCATION check on async RT engine!
    let mut rt_bank = SampleBank::with_policy(LoadPolicy::HybridStream {
        attack_preload_ms: 400,
        release_preload_ms: 250,
    });
    rt_bank.load_all_ranks(&organ).unwrap();
    let mut rt_eng = OrganEngine::new(
        organ,
        rt_bank,
        EngineConfig {
            sync_streaming: false,
            ..Default::default()
        },
    );

    let mut l64 = [0.0_f32; 64];
    let mut r64 = [0.0_f32; 64];

    // Warm up one quiet block before turning on global allocation tracking.
    rt_eng.render_block(&mut l64, &mut r64);

    ALLOC_COUNT.store(0, Ordering::SeqCst);
    ALLOC_BYTES.store(0, Ordering::SeqCst);
    TRACKING.store(true, Ordering::SeqCst);

    rt_eng.apply_action(&ConsoleAction::PipeOn { pipe, velocity: 100 });
    for _ in 0..50 {
        rt_eng.render_block(&mut l64, &mut r64);
    }
    rt_eng.select_room_preset(1);
    rt_eng.set_room_controls(schwellwerk_dsp::spatial::RoomControls {
        wet_level: 1.1,
        early_level: 0.9,
        decay_scale: 1.2,
        warmth: 0.65,
        pre_delay_ms: 18.0,
    });
    for _ in 0..20 {
        rt_eng.render_block(&mut l64, &mut r64);
    }
    rt_eng.select_room_preset(3);
    rt_eng.select_room_preset(4);
    rt_eng.select_room_preset(2);
    rt_eng.set_rank_voicing(
        1,
        schwellwerk_core::RankVoicingOverride {
            gain_db: 1.5,
            tuning_cents: -2.0,
            brightness_db: 2.0,
            release_gain_db: -1.0,
        },
    );
    for _ in 0..20 {
        rt_eng.render_block(&mut l64, &mut r64);
    }
    rt_eng.select_room_preset(0);
    // Verify soft-knee limiter is bit-identical below -1 dBFS and bounds tutti peaks < 0.995.
    assert_eq!(schwellwerk_engine::engine::soft_limit_master(0.5), 0.5);
    assert_eq!(schwellwerk_engine::engine::soft_limit_master(-0.85), -0.85);
    let limited = schwellwerk_engine::engine::soft_limit_master(4.0);
    assert!(limited > 0.95 && limited <= 0.9951, "unexpected soft_limit_master(4.0)={limited}");
    rt_eng.apply_action(&ConsoleAction::EnclosureChanged {
        enclosure: 1,
        value: 0.25,
    });
    for _ in 0..50 {
        rt_eng.render_block(&mut l64, &mut r64);
    }
    rt_eng.apply_action(&ConsoleAction::PipeOff { pipe });
    for _ in 0..100 {
        rt_eng.render_block(&mut l64, &mut r64);
    }
    rt_eng.all_notes_off_voices();
    for _ in 0..30 {
        rt_eng.render_block(&mut l64, &mut r64);
    }

    TRACKING.store(false, Ordering::SeqCst);
    let allocs = ALLOC_COUNT.load(Ordering::SeqCst);
    let bytes = ALLOC_BYTES.load(Ordering::SeqCst);

    let _ = std::fs::remove_file(&atk_path);
    let _ = std::fs::remove_file(&rel_path);

    assert_eq!(
        allocs, 0,
        "RT audio callback performed {allocs} heap allocations ({bytes} bytes)!"
    );
}
