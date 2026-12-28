//! Automated layout, scrolling, and headless GPU screenshot verification tests.

use crate::config::OrganLibraryEntry;
use crate::state::{AppState, MidiLearnTarget};
use crate::views;
use crate::workspace::Tab;
use rune::{Env, Runtime};
use schwellwerk_engine::{LoadProgress, LoadStage};
use schwellwerk_formats::import_organ;
use std::path::{Path, PathBuf};

fn clean_state() -> AppState {
    let mut s = AppState::new(None);
    s.open_at_start = None;
    s.config.library.clear();
    s.audio_devices = vec![
        "pipewire".into(),
        "sysdefault:CARD=PCH".into(),
        "hdmi:CARD=NVidia,DEV=0".into(),
    ];
    s.midi_ports = vec![];
    s
}

#[test]
fn settings_content_scrolls_cleanly_on_wheel_events() {
    let mut s = clean_state();
    s.settings_section = "sound".into();
    s.settings_advanced_open.insert("sound".into());
    s.config.room_preset = 2; // Medium room exposes reverb controls + EQ + Release + Touch
    s.ws.open(Tab::Settings);

    let mut rt = Runtime::new(s, views::view, (1080.0, 560.0), Env::new(true, 1.0));
    rt.frame(0.0);
    rt.frame(0.016);

    let max_scroll = rt
        .scroll_max_f64("settings-scroll-sound")
        .expect("settings-scroll-sound viewport should exist");
    assert!(
        max_scroll.1 > 80.0,
        "Settings Sound + Advanced at 560px height must have scrollable overflow (got max_y={:.1})",
        max_scroll.1
    );

    let before = rt
        .scroll_offset_f64("settings-scroll-sound")
        .unwrap_or((0.0, 0.0));
    // Wheel down over the right-hand settings content pane (x=640, y=320)
    rt.wheel_xy(640.0, 320.0, 0.0, -240.0);
    rt.frame(0.032);
    rt.frame(0.048);

    let after = rt
        .scroll_offset_f64("settings-scroll-sound")
        .unwrap_or((0.0, 0.0));
    assert!(
        after.1 > before.1 + 20.0,
        "Settings page MUST scroll on wheel events (before={:.1}, after={:.1}, max={:.1})",
        before.1,
        after.1,
        max_scroll.1
    );
}

#[test]
fn no_organ_toolbar_hides_organ_only_controls() {
    let s = clean_state();
    let mut rt = Runtime::new(s, views::view, (1280.0, 820.0), Env::new(true, 1.0));
    rt.frame(0.0);
    let has_key = |k: &str| {
        rt.elements()
            .iter()
            .any(|e| e.path.ends_with(k))
    };
    assert!(!has_key("toolbar-volume"));
    assert!(!has_key("toolbar-transpose-reset"));
    assert!(!has_key("tb-stop-midi"));
    assert!(!has_key("tb-stop-rec"));
    assert!(has_key("toolbar-audio-btn"));
    assert!(has_key("toolbar-kbd-btn"));
}

#[test]
fn load_progress_composite_is_monotonic_and_never_stalls_at_100() {
    let p = LoadProgress::new("Reading organ…");
    let s0 = p.snapshot();
    assert!(s0.fraction.is_none());

    p.begin_pipes_phase(44, 1000, 0.04, 0.84);
    p.advance_units(500, "samples", 22, Some("SW Principal 8'"));
    let s1 = p.snapshot();
    assert!((s1.fraction.unwrap() - 0.44).abs() < 0.01);
    assert!(s1.detail.as_deref().unwrap().contains("22 of 44 ranks"));

    p.finish_phase();
    let s2 = p.snapshot();
    assert!((s2.fraction.unwrap() - 0.84).abs() < 0.01, "pipes finish at 84%, not 100%");

    p.begin_phase(LoadStage::PreparingConsole, "Preparing console…", 40, 0.84, 0.96);
    p.advance_units(20, "images", 0, None);
    let s3 = p.snapshot();
    assert!(s3.fraction.unwrap() > s2.fraction.unwrap() && s3.fraction.unwrap() < 0.96);
    assert_eq!(s3.detail.as_deref(), Some("20 of 40 images"));

    p.cancel();
    let s4 = p.snapshot();
    assert!(s4.cancelling);
    assert!((s4.fraction.unwrap() - s3.fraction.unwrap()).abs() < 0.001);
}

fn attach_organ_for_preview(s: &mut AppState, path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }
    let Ok((organ, report)) = import_organ(path) else {
        return false;
    };
    s.panel_pixels.clear();
    let mut seen = std::collections::HashSet::new();
    for panel in &organ.panels {
        for bg in &panel.backgrounds {
            if seen.insert(bg.path.clone())
                && let Ok(img) = image::open(&bg.path)
            {
                let rgba = img.to_rgba8();
                let (w, h) = rgba.dimensions();
                s.panel_pixels
                    .insert(bg.path.clone(), rune::Pixels::from_rgba(w, h, rgba.into_raw()));
            }
        }
        for ctrl in &panel.controls {
            for p in ctrl
                .image_off
                .iter()
                .chain(ctrl.image_on.iter())
                .chain(ctrl.stage_images.iter())
            {
                if seen.insert(p.clone())
                    && let Ok(img) = image::open(p)
                {
                    let rgba = img.to_rgba8();
                    let (w, h) = rgba.dimensions();
                    s.panel_pixels
                        .insert(p.clone(), rune::Pixels::from_rgba(w, h, rgba.into_raw()));
                }
            }
        }
    }
    s.panel_pixels_version += 1;
    s.organ_path = Some(path.to_path_buf());
    s.import_report = Some(report);
    s.organ = Some(organ);
    s.active_panel_index = 0;
    s.console_mode_controls = false;
    true
}

#[test]
#[ignore = "Visual audit screenshot generator — run with --ignored"]
fn render_visual_audit_screenshots() {
    use rune::render::{OFFSCREEN_FORMAT, Offscreen, Renderer, write_png};
    use rune::Gpu;

    let out_dir = PathBuf::from("/tmp/sw_shots");
    std::fs::create_dir_all(&out_dir).expect("create /tmp/sw_shots");

    let gpu = Gpu::headless();
    let mut renderer = Renderer::new(&gpu.device, OFFSCREEN_FORMAT);
    let target = Offscreen::new(&gpu.device, 1280, 820);

    let mut snap = |name: &str, s: AppState, dark: bool, post: Option<fn(&mut Runtime<AppState>)>| {
        let mut rt = Runtime::new(s, views::view, (1280.0, 820.0), Env::new(dark, 1.0));
        rt.frame(0.0);
        rt.frame(0.016);
        if let Some(f) = post {
            f(&mut rt);
            rt.frame(0.032);
            rt.frame(0.048);
        }
        renderer.render_runtime_to_offscreen(&gpu.device, &gpu.queue, &target, &mut rt);
        let rgba = target.read(&gpu.device);
        let p = out_dir.join(name);
        write_png(&p, 1280, 820, &rgba).expect("write png");
        println!("Wrote {}", p.display());
    };

    // 1. First launch (empty library, dark)
    snap("01_first_launch_empty.png", clean_state(), true, None);

    // 2. Populated library + Audio popover open
    let mut s2 = clean_state();
    s2.config.library = vec![
        OrganLibraryEntry {
            name: "Friesach".into(),
            builder: "Eisenbarth (2000)".into(),
            path: PathBuf::from("/home/dominic/programs/GrandOrgue/Organs/Friesach.organ"),
            last_used_epoch: 0,
            favorite: true,
        },
        OrganLibraryEntry {
            name: "Lemmer".into(),
            builder: "Van Dam (1862)".into(),
            path: PathBuf::from(
                "/home/dominic/programs/GrandOrgue/Organs/Hauptwerk/Lemmer/OrganDefinitions/Lemmer far.Organ_Hauptwerk_xml",
            ),
            last_used_epoch: 0,
            favorite: false,
        },
    ];
    s2.midi_ports = vec!["Yamaha P-125:Yamaha P-125 MIDI 1 24:0".into()];
    s2.menu_open = Some("audio");
    snap("02_library_audio_popover.png", s2, true, None);

    // 3. Loading progress card (atomic composite progress with rank + sample units)
    let mut s3 = clean_state();
    s3.config.library = vec![OrganLibraryEntry {
        name: "Friesach".into(),
        builder: "Eisenbarth (2000)".into(),
        path: PathBuf::from("/home/dominic/programs/GrandOrgue/Organs/Friesach.organ"),
        last_used_epoch: 0,
        favorite: true,
    }];
    let prog = LoadProgress::new("Reading organ…");
    prog.begin_pipes_phase(44, 12728, 0.04, 0.84);
    prog.advance_units(9200, "samples", 31, Some("SW Principal 8'"));
    s3.loading_organ_name = Some("Friesach".into());
    s3.loading_progress = Some(prog);
    snap("03_loading_progress.png", s3, true, None);

    // 4. Photorealistic Friesach main console
    let friesach = Path::new("/home/dominic/programs/GrandOrgue/Organs/Friesach.organ");
    let mut s4 = clean_state();
    if attach_organ_for_preview(&mut s4, friesach) {
        s4.ws = crate::workspace::Workspace::new(Tab::Console);
        s4.midi_ports = vec!["Yamaha P-125:Yamaha P-125 MIDI 1 24:0".into()];
        s4.connected_midi = s4.midi_ports.clone();
        snap("04_console_friesach.png", s4, true, None);
    }

    // 5. Friesach Left Jamb
    let mut s5 = clean_state();
    if attach_organ_for_preview(&mut s5, friesach) {
        s5.ws = crate::workspace::Workspace::new(Tab::Console);
        s5.active_panel_index = 1;
        snap("05_console_friesach_jamb.png", s5, true, None);
    }

    // 6. Photorealistic Lemmer Hauptwerk console
    let lemmer = Path::new(
        "/home/dominic/programs/GrandOrgue/Organs/Hauptwerk/Lemmer/OrganDefinitions/Lemmer far.Organ_Hauptwerk_xml",
    );
    let mut s6 = clean_state();
    if attach_organ_for_preview(&mut s6, lemmer) {
        s6.ws = crate::workspace::Workspace::new(Tab::Console);
        snap("06_console_lemmer.png", s6, true, None);
    }

    // 7. Clean Controls fallback console + on-screen keyboard
    let mut s7 = clean_state();
    if attach_organ_for_preview(&mut s7, friesach) {
        s7.ws = crate::workspace::Workspace::new(Tab::Console);
        s7.console_mode_controls = true;
        s7.show_screen_keyboard = true;
        snap("07_console_controls.png", s7, true, None);
    }

    // 8. Stops view
    let mut s8 = clean_state();
    if attach_organ_for_preview(&mut s8, friesach) {
        s8.ws = crate::workspace::Workspace::new(Tab::Stops);
        snap("08_stops.png", s8, true, None);
    }

    // 9. Settings — Audio
    let mut s9 = clean_state();
    s9.ws = crate::workspace::Workspace::new(Tab::Settings);
    s9.settings_section = "audio".into();
    snap("09_settings_audio.png", s9, true, None);

    // 10. Settings — Sound + Advanced scrolled down
    let mut s10 = clean_state();
    s10.ws = crate::workspace::Workspace::new(Tab::Settings);
    s10.settings_section = "sound".into();
    s10.settings_advanced_open.insert("sound".into());
    s10.config.room_preset = 2;
    snap(
        "10_settings_sound_scrolled.png",
        s10,
        true,
        Some(|rt| {
            rt.wheel_xy(700.0, 400.0, 0.0, -280.0);
        }),
    );

    // 11. Guided MIDI Learn sheet
    let mut s11 = clean_state();
    if attach_organ_for_preview(&mut s11, friesach) {
        s11.ws = crate::workspace::Workspace::new(Tab::Settings);
        s11.settings_section = "midi".into();
        s11.midi_ports = vec!["Yamaha P-125:Yamaha P-125 MIDI 1 24:0".into()];
        s11.open_midi_sheet(MidiLearnTarget::Manual(1), "2. Hauptwerk".into());
        snap("11_midi_sheet.png", s11, true, None);
    }

    // 12. Light mode first launch
    snap("12_first_launch_light.png", clean_state(), false, None);

    // 13. Diagnostics with plain-language health summary
    let mut s13 = clean_state();
    if attach_organ_for_preview(&mut s13, friesach) {
        s13.ws = crate::workspace::Workspace::new(Tab::Diagnostics);
        snap("13_diagnostics.png", s13, true, None);
    }

    // 14. Light mode photorealistic Friesach console
    let mut s14 = clean_state();
    if attach_organ_for_preview(&mut s14, friesach) {
        s14.ws = crate::workspace::Workspace::new(Tab::Console);
        snap("14_console_friesach_light.png", s14, false, None);
    }
}
