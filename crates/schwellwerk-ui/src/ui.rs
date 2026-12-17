//! Native Rune interface for Schwellwerk.
//!
//! Design direction: quiet neutral architectural console with warm organ-brass
//! accents marking engaged stops, active couplers, and live wind/audio state.

use crate::state::{ActiveTab, AppState};
use rune::{Color, Cx, El, ScrollSpec, TextStyle, Tx, col, el, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit, PaletteSeed, Slider};
use std::path::PathBuf;
use std::sync::OnceLock;

pub fn kit(dark: bool) -> &'static Kit {
    static DARK: OnceLock<Kit> = OnceLock::new();
    static LIGHT: OnceLock<Kit> = OnceLock::new();
    let build = |dark: bool| {
        let base = Kit::neutral(dark);
        let seed = PaletteSeed {
            bg: base.c.bg_base,
            fg: base.c.text_base,
            accent: if dark {
                Color::srgb(0xD9A441)
            } else {
                Color::srgb(0xA8701A)
            },
        };
        let mut k = Kit::from_palette(seed);
        k.dark = dark;
        k
    };
    if dark {
        DARK.get_or_init(|| build(true))
    } else {
        LIGHT.get_or_init(|| build(false))
    }
}

pub fn open_organ_dialog(tx: &mut Tx) {
    let dir = std::env::var("HOME")
        .ok()
        .map(|h| PathBuf::from(h).join("programs/GrandOrgue/Organs/Hauptwerk"))
        .filter(|d| d.is_dir());
    let options = rune::FileDialogOptions {
        title: "Open Hauptwerk Organ Definition".into(),
        directory: dir,
        ..Default::default()
    }
    .filter("Hauptwerk Organ XML", &["Organ_Hauptwerk_xml", "CustomOrgan_Hauptwerk_xml", "xml"]);
    tx.open_file(options, |s: &mut AppState, result, _tx| {
        if let Ok(Some(path)) = result {
            s.start_load_organ(path);
        }
    });
}

pub fn view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    let k = kit(cx.system_dark());
    let layer = Vec::new();

    let body = col()
        .key("root")
        .w_full()
        .h_full()
        .fill(k.c.bg_base)
        .on_drop_files(|s: &mut AppState, paths: &[PathBuf], _tx: &mut Tx| {
            if let Some(p) = paths.iter().find(|p| {
                p.extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| {
                        let l = e.to_ascii_lowercase();
                        l == "xml" || l.contains("hauptwerk")
                    })
            }) {
                s.start_load_organ(p.clone());
            }
        })
        .child(toolbar(s, k))
        .child(
            el().key("main-body")
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .child(match s.tab {
                    ActiveTab::Console => console_view(s, k),
                    ActiveTab::Setup => setup_view(s, k),
                }),
        )
        .child(telemetry_bar(s, k));

    rune_kit::root(body, layer)
}

fn toolbar(s: &AppState, k: &Kit) -> El {
    let title = s
        .organ
        .as_ref()
        .map(|o| o.metadata.name.clone())
        .unwrap_or_else(|| "Schwellwerk".to_owned());

    let open_btn = Button::new("Open Organ")
        .control_size(ControlSize::Small)
        .variant(ButtonVariant::Submit)
        .on_press(|_s: &mut AppState, tx: &mut Tx| open_organ_dialog(tx))
        .build(k)
        .key("open-organ");

    let tab_console = tab_pill(k, "tab-console", "Console", s.tab == ActiveTab::Console, ActiveTab::Console);
    let tab_setup = tab_pill(k, "tab-setup", "Audio & MIDI", s.tab == ActiveTab::Setup, ActiveTab::Setup);

    let gain_slider = Slider::new("master-gain", s.master_gain_db)
        .range(-36.0..=6.0)
        .step(0.5)
        .label("Gain")
        .hide_label()
        .width(100.0)
        .value_text(format!("{:+.1} dB", s.master_gain_db))
        .on_change(|s: &mut AppState, v: f32, _done: bool| s.set_master_gain_db(v))
        .build(k);

    let wind_btn = Button::new(if s.wind_enabled { "Wind: On" } else { "Wind: Off" })
        .control_size(ControlSize::Small)
        .variant(if s.wind_enabled {
            ButtonVariant::Neutral
        } else {
            ButtonVariant::Ghost
        })
        .on_press(|s: &mut AppState| s.toggle_wind())
        .build(k)
        .key("toggle-wind");

    let room_btn = Button::new(if s.room_enabled { "Room: St. Jakobus" } else { "Room: Off" })
        .control_size(ControlSize::Small)
        .variant(if s.room_enabled {
            ButtonVariant::Neutral
        } else {
            ButtonVariant::Ghost
        })
        .on_press(|s: &mut AppState| s.toggle_room())
        .build(k)
        .key("toggle-room");

    let panic_btn = Button::new("All Notes Off")
        .control_size(ControlSize::Small)
        .variant(ButtonVariant::Ghost)
        .on_press(|s: &mut AppState| s.panic_all_notes_off())
        .build(k)
        .key("panic");

    col().w_full().child(
        row()
            .key("toolbar")
            .w_full()
            .h(52.0)
            .px(18.0)
            .gap(14.0)
            .center_y()
            .fill(k.c.surface_raised_base)
            .child(
                text(title)
                    .font(TextStyle::new(15.0, 600.0))
                    .color(k.c.text_base),
            )
            .child(open_btn)
            .child(row().gap(4.0).child(tab_console).child(tab_setup))
            .child(el().grow(1.0))
            .child(
                row()
                    .gap(8.0)
                    .center_y()
                    .child(text("Gain").font(k.ty.text_small).color(k.c.text_muted))
                    .child(gain_slider)
                    .child(
                        text(format!("{:+.1} dB", s.master_gain_db))
                            .font(k.ty.text_small)
                            .color(k.c.text_muted)
                            .min_w(52.0),
                    ),
            )
            .child(wind_btn)
            .child(room_btn)
            .child(panic_btn),
    )
    .child(el().w_full().h(1.0).fill(k.c.border_weak))
}

fn tab_pill(k: &Kit, key: &str, label: &str, active: bool, target: ActiveTab) -> El {
    el().key(key.to_owned())
        .h(30.0)
        .px(12.0)
        .center()
        .radius(7.0)
        .fill(if active {
            k.c.text_accent.alpha(0.18)
        } else {
            Color::TRANSPARENT
        })
        .border(
            1.0,
            if active {
                k.c.text_accent.alpha(0.55)
            } else {
                Color::TRANSPARENT
            },
        )
        .hover_fill(k.c.hover)
        .role("tab")
        .focusable(true)
        .on_press(move |s: &mut AppState| {
            s.tab = target;
            if target == ActiveTab::Setup {
                s.refresh_devices();
            }
        })
        .child(
            text(label.to_owned())
                .font(if active { k.ty.ui_medium } else { k.ty.ui })
                .color(if active { k.c.text_base } else { k.c.text_muted }),
        )
}

fn console_view(s: &AppState, k: &Kit) -> El {
    if let Some(loading) = &s.loading_label {
        return col()
            .w_full()
            .h_full()
            .center()
            .gap(12.0)
            .child(
                text(loading.clone())
                    .font(TextStyle::new(18.0, 500.0))
                    .color(k.c.text_base),
            )
            .child(
                text("Scanning RIFF headers and pinning attack/release prefixes...")
                    .font(k.ty.body)
                    .color(k.c.text_muted),
            );
    }

    let Some(organ) = &s.organ else {
        return welcome_view(s, k);
    };

    // 1. Stops & Couplers grouped by Manual
    let mut columns = row().w_full().gap(16.0).items_start().flex_wrap();
    for manual in &organ.manuals {
        let mut items = col().gap(5.0);
        for &sid in &manual.stops {
            if let Some(stop) = organ.stop(sid) {
                let on = s.is_stop_on(sid);
                let accent = k.c.text_accent;
                let chip = row()
                    .key(format!("stop-{sid}"))
                    .w_full()
                    .h(32.0)
                    .px(11.0)
                    .gap(9.0)
                    .center_y()
                    .radius(7.0)
                    .fill(if on { accent.alpha(0.18) } else { k.c.surface_base })
                    .border(
                        1.0,
                        if on { accent.alpha(0.60) } else { k.c.border_weak },
                    )
                    .hover_fill(if on { accent.alpha(0.26) } else { k.c.hover })
                    .role("switch")
                    .checked(on)
                    .focusable(true)
                    .on_press(move |s: &mut AppState| s.toggle_stop(sid))
                    .child(
                        el().size(8.0, 8.0)
                            .radius(4.0)
                            .fill(if on { accent } else { k.c.border_base }),
                    )
                    .child(
                        text(stop.name.clone())
                            .font(if on { k.ty.ui_medium } else { k.ty.ui })
                            .color(k.c.text_base)
                            .truncate(),
                    );
                items = items.child(chip);
            }
        }
        for &cid in &manual.couplers {
            if let Some(c) = organ.couplers.iter().find(|c| c.id == cid) {
                let on = s.is_coupler_on(cid);
                let accent = k.c.info.icon;
                let chip = row()
                    .key(format!("coupler-{cid}"))
                    .w_full()
                    .h(30.0)
                    .px(11.0)
                    .gap(9.0)
                    .center_y()
                    .radius(7.0)
                    .fill(if on { accent.alpha(0.18) } else { k.c.surface_base })
                    .border(
                        1.0,
                        if on { accent.alpha(0.55) } else { k.c.border_weak },
                    )
                    .hover_fill(if on { accent.alpha(0.25) } else { k.c.hover })
                    .role("switch")
                    .checked(on)
                    .focusable(true)
                    .on_press(move |s: &mut AppState| s.toggle_coupler(cid))
                    .child(
                        el().size(7.0, 7.0)
                            .radius(3.5)
                            .fill(if on { accent } else { k.c.border_base }),
                    )
                    .child(
                        text(c.name.clone())
                            .font(k.ty.text_small)
                            .color(k.c.text_base)
                            .truncate(),
                    );
                items = items.child(chip);
            }
        }
        let is_active_manual = s.active_manual == manual.id;
        let m_id = manual.id;
        let header = row()
            .w_full()
            .px(4.0)
            .py(2.0)
            .center_y()
            .gap(6.0)
            .radius(5.0)
            .hover_fill(k.c.hover)
            .on_press(move |s: &mut AppState| s.active_manual = m_id)
            .child(
                text(manual.name.clone())
                    .font(k.ty.text_small_medium)
                    .color(if is_active_manual {
                        k.c.text_accent
                    } else {
                        k.c.text_muted
                    }),
            )
            .child(
                text(if is_active_manual { "● Active" } else { "" })
                    .font(k.ty.text_small)
                    .color(k.c.text_accent),
            );

        columns = columns.child(
            col()
                .key(format!("manual-col-{}", manual.id))
                .w(224.0)
                .gap(8.0)
                .child(header)
                .child(items),
        );
    }

    // 2. Expression Enclosures (Dal Moro two-path swell boxes)
    let mut enc_row = row().w_full().gap(16.0).flex_wrap();
    for enc in &organ.enclosures {
        let val = s.enclosure_value(enc.id);
        let eid = enc.id;
        let slider = Slider::new(format!("enc-{eid}"), val * 100.0)
            .range(0.0..=100.0)
            .step(1.0)
            .label(enc.name.clone())
            .hide_label()
            .width(180.0)
            .value_text(format!("{:.0}%", val * 100.0))
            .on_change(move |s: &mut AppState, v: f32, _done: bool| {
                s.set_enclosure(eid, (v / 100.0).clamp(0.0, 1.0));
            })
            .build(k);

        enc_row = enc_row.child(
            row()
                .key(format!("enc-box-{eid}"))
                .px(14.0)
                .py(10.0)
                .gap(12.0)
                .center_y()
                .radius(9.0)
                .fill(k.c.surface_raised_base)
                .border(1.0, k.c.border_weak)
                .child(text(enc.name.clone()).font(k.ty.ui_medium).color(k.c.text_base))
                .child(slider)
                .child(
                    text(format!("{:.0}%", val * 100.0))
                        .font(k.ty.text_small)
                        .color(k.c.text_muted)
                        .min_w(38.0),
                ),
        );
    }

    // 3. Multi-Perspective Microphone Mixer (shown whenever organ has >1 perspective layer)
    let mut persp_row = row().w_full().gap(14.0).flex_wrap();
    if organ.perspective_names.len() > 1 {
        for (li, pname) in organ.perspective_names.iter().enumerate().take(8) {
            let g = s.perspective_gains[li];
            let layer_idx = li as u8;
            let slider = Slider::new(format!("persp-{li}"), g * 100.0)
                .range(0.0..=150.0)
                .step(1.0)
                .label(pname.clone())
                .hide_label()
                .width(140.0)
                .value_text(format!("{:.0}%", g * 100.0))
                .on_change(move |s: &mut AppState, v: f32, _done: bool| {
                    s.set_perspective_gain(layer_idx, v / 100.0);
                })
                .build(k);
            persp_row = persp_row.child(
                row()
                    .key(format!("persp-box-{li}"))
                    .px(12.0)
                    .py(8.0)
                    .gap(10.0)
                    .center_y()
                    .radius(8.0)
                    .fill(k.c.surface_raised_base)
                    .border(1.0, k.c.border_weak)
                    .child(text(pname.clone()).font(k.ty.text_small_medium).color(k.c.text_base))
                    .child(slider)
                    .child(
                        text(format!("{:.0}%", g * 100.0))
                            .font(k.ty.text_small)
                            .color(k.c.text_muted)
                            .min_w(38.0),
                    ),
            );
        }
    }

    // 4. Combination Pistons (General Cancel + first 12 Generals/Divisionals)
    let mut piston_row = row().w_full().gap(6.0).flex_wrap().center_y();
    for combo in organ.combinations.iter().take(13) {
        let cid = combo.id;
        let variant = if combo.is_general_cancel {
            ButtonVariant::Danger
        } else {
            ButtonVariant::Neutral
        };
        piston_row = piston_row.child(
            Button::new(combo.name.clone())
                .control_size(ControlSize::Small)
                .variant(variant)
                .on_press(move |s: &mut AppState| s.recall_combination(cid))
                .build(k)
                .key(format!("piston-{cid}")),
        );
    }

    // 5. Interactive Test Keyboard Strip (also driven by A W S E D F T G Y H U J K!)
    let kb = keyboard_strip(s, k);

    let mut content = col().w_full().px(24.0).py(20.0).gap(18.0);
    if let Some(err) = &s.error_message {
        content = content.child(banner(k, err, true));
    } else if let Some(msg) = &s.status_message {
        content = content.child(banner(k, msg, false));
    }
    if !organ.enclosures.is_empty() {
        content = content.child(enc_row);
    }
    if organ.perspective_names.len() > 1 {
        content = content.child(persp_row);
    }
    if !organ.combinations.is_empty() {
        content = content.child(piston_row);
    }
    content = content.child(columns);

    col()
        .w_full()
        .h_full()
        .child(
            el().key("stops-scroll")
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .scroll(ScrollSpec::default())
                .child(content),
        )
        .child(kb)
}

fn keyboard_strip(s: &AppState, k: &Kit) -> El {
    let base_note = ((s.keyboard_octave as i32 + 1) * 12).clamp(24, 84) as u8;
    let labels = [
        ("C", false), ("C#", true), ("D", false), ("D#", true), ("E", false),
        ("F", false), ("F#", true), ("G", false), ("G#", true), ("A", false),
        ("A#", true), ("B", false), ("C+", false),
    ];

    let mut keys_row = row().gap(3.0).items_end();
    for (i, &(lbl, is_black)) in labels.iter().enumerate() {
        let note = base_note + i as u8;
        let held = s.held_ui_notes.contains(&note);
        let fill = if held {
            k.c.text_accent
        } else if is_black {
            Color::srgb(0x23252A)
        } else {
            Color::srgb(0xEDEAE2)
        };
        let fg = if held || is_black {
            Color::srgb(0xF5F3EE)
        } else {
            Color::srgb(0x23252A)
        };
        let key_el = el()
            .key(format!("kbd-{note}"))
            .w(if is_black { 32.0 } else { 42.0 })
            .h(if is_black { 46.0 } else { 64.0 })
            .radius(5.0)
            .fill(fill)
            .border(1.0, k.c.border_base)
            .center()
            .on_press(move |s: &mut AppState| {
                if s.held_ui_notes.contains(&note) {
                    s.ui_note_up(note);
                } else {
                    s.ui_note_down(note);
                }
            })
            .child(text(lbl.to_owned()).font(k.ty.text_small).color(fg));
        keys_row = keys_row.child(key_el);
    }

    col()
        .w_full()
        .child(el().w_full().h(1.0).fill(k.c.border_weak))
        .child(
            row()
                .key("keyboard-dock")
                .w_full()
                .px(20.0)
                .py(10.0)
                .gap(16.0)
                .center_y()
                .fill(k.c.surface_raised_base)
                .child(
                    col()
                        .gap(3.0)
                        .child(
                            text(format!("Manual {} · Octave C{}", s.active_manual, s.keyboard_octave))
                                .font(k.ty.ui_medium)
                                .color(k.c.text_base),
                        )
                        .child(
                            text("Keys: A–K toggle note · Z/X octave · Space panic")
                                .font(k.ty.text_small)
                                .color(k.c.text_muted),
                        ),
                )
                .child(keys_row),
        )
}

fn welcome_view(s: &AppState, k: &Kit) -> El {
    let mut quick = col().gap(8.0).w(460.0);
    for (i, path) in s.discovered_organs.iter().enumerate() {
        let name = path
            .file_stem()
            .and_then(|x| x.to_str())
            .unwrap_or("Organ")
            .to_owned();
        let p_clone = path.clone();
        quick = quick.child(
            row()
                .key(format!("quick-organ-{i}"))
                .w_full()
                .px(16.0)
                .py(12.0)
                .center_y()
                .radius(9.0)
                .fill(k.c.surface_raised_base)
                .border(1.0, k.c.border_weak)
                .hover_fill(k.c.hover)
                .on_press(move |s: &mut AppState| s.start_load_organ(p_clone.clone()))
                .child(
                    col()
                        .grow(1.0)
                        .gap(2.0)
                        .child(text(name).font(k.ty.ui_medium).color(k.c.text_base))
                        .child(
                            text(path.display().to_string())
                                .font(k.ty.text_small)
                                .color(k.c.text_muted)
                                .truncate(),
                        ),
                )
                .child(text("Open →").font(k.ty.ui_medium).color(k.c.text_accent)),
        );
    }

    let mut box_col = col()
        .w_full()
        .h_full()
        .center()
        .gap(16.0)
        .child(
            text("Schwellwerk Virtual Pipe Organ")
                .font(TextStyle::new(22.0, 600.0))
                .color(k.c.text_base),
        )
        .child(
            text("Open an unencrypted Hauptwerk .Organ_Hauptwerk_xml file or drop it onto this window.")
                .font(k.ty.body)
                .color(k.c.text_muted),
        )
        .child(
            Button::new("Choose Hauptwerk XML…")
                .variant(ButtonVariant::Submit)
                .on_press(|_s: &mut AppState, tx: &mut Tx| open_organ_dialog(tx))
                .build(k)
                .key("welcome-open"),
        );

    if let Some(err) = &s.error_message {
        box_col = box_col.child(banner(k, err, true));
    }
    if !s.discovered_organs.is_empty() {
        box_col = box_col
            .child(
                text("Detected Local Organs")
                    .font(k.ty.text_small_medium)
                    .color(k.c.text_muted)
                    .pt(8.0),
            )
            .child(quick);
    }
    box_col
}

fn setup_view(s: &AppState, k: &Kit) -> El {
    let refresh_btn = Button::new("Refresh Audio & MIDI Devices")
        .control_size(ControlSize::Small)
        .variant(ButtonVariant::Neutral)
        .on_press(|s: &mut AppState| s.refresh_devices())
        .build(k)
        .key("refresh-dev");

    let mut audio_list = col().gap(6.0);
    if s.audio_devices.is_empty() {
        audio_list = audio_list.child(
            text("No ALSA/PipeWire output devices detected.")
                .font(k.ty.body)
                .color(k.c.text_muted),
        );
    } else {
        for (i, dev) in s.audio_devices.iter().enumerate() {
            let selected = s.selected_audio_device.as_deref() == Some(dev.as_str());
            let d_clone = dev.clone();
            audio_list = audio_list.child(
                row()
                    .key(format!("adev-{i}"))
                    .w_full()
                    .px(14.0)
                    .py(9.0)
                    .center_y()
                    .radius(8.0)
                    .fill(if selected {
                        k.c.text_accent.alpha(0.18)
                    } else {
                        k.c.surface_raised_base
                    })
                    .border(
                        1.0,
                        if selected {
                            k.c.text_accent.alpha(0.55)
                        } else {
                            k.c.border_weak
                        },
                    )
                    .hover_fill(k.c.hover)
                    .on_press(move |s: &mut AppState| {
                        s.selected_audio_device = Some(d_clone.clone());
                        if let Some(p) = s.organ_path.clone() {
                            s.start_load_organ(p);
                        }
                    })
                    .child(text(dev.clone()).font(k.ty.ui).color(k.c.text_base)),
            );
        }
    }

    let mut buf_row = row().gap(8.0);
    for &frames in &[64u32, 128, 256, 512] {
        let active = s.buffer_frames == frames;
        buf_row = buf_row.child(
            Button::new(format!("{frames} frames"))
                .control_size(ControlSize::Small)
                .variant(if active {
                    ButtonVariant::Submit
                } else {
                    ButtonVariant::Neutral
                })
                .on_press(move |s: &mut AppState| {
                    s.buffer_frames = frames;
                    if let Some(p) = s.organ_path.clone() {
                        s.start_load_organ(p);
                    }
                })
                .build(k)
                .key(format!("buf-{frames}")),
        );
    }

    let mut midi_list = col().gap(6.0);
    if s.midi_ports.is_empty() {
        midi_list = midi_list.child(
            text("No MIDI input ports detected (connect a controller and click Refresh).")
                .font(k.ty.body)
                .color(k.c.text_muted),
        );
    } else {
        for (i, port) in s.midi_ports.iter().enumerate() {
            let connected = s.connected_midi.contains(port);
            let p_clone = port.clone();
            midi_list = midi_list.child(
                row()
                    .key(format!("mport-{i}"))
                    .w_full()
                    .px(14.0)
                    .py(9.0)
                    .center_y()
                    .radius(8.0)
                    .fill(if connected {
                        k.c.text_accent.alpha(0.16)
                    } else {
                        k.c.surface_raised_base
                    })
                    .border(1.0, k.c.border_weak)
                    .hover_fill(k.c.hover)
                    .on_press(move |s: &mut AppState| s.connect_midi(Some(&p_clone)))
                    .child(
                        text(port.clone())
                            .font(k.ty.ui)
                            .color(k.c.text_base)
                            .grow(1.0),
                    )
                    .child(
                        text(if connected { "Connected" } else { "Connect" })
                            .font(k.ty.text_small_medium)
                            .color(if connected {
                                k.c.text_accent
                            } else {
                                k.c.text_muted
                            }),
                    ),
            );
        }
    }

    el().w_full()
        .h_full()
        .scroll(ScrollSpec::default())
        .child(
            col()
                .w(680.0)
                .px(28.0)
                .py(24.0)
                .gap(20.0)
                .child(
                    row()
                        .w_full()
                        .center_y()
                        .child(
                            text("Audio & MIDI Setup")
                                .font(TextStyle::new(20.0, 600.0))
                                .color(k.c.text_base)
                                .grow(1.0),
                        )
                        .child(refresh_btn),
                )
                .child(
                    col()
                        .gap(8.0)
                        .child(text("Audio Buffer Size").font(k.ty.text_small_medium).color(k.c.text_muted))
                        .child(buf_row),
                )
                .child(
                    col()
                        .gap(8.0)
                        .child(text("Audio Output Devices").font(k.ty.text_small_medium).color(k.c.text_muted))
                        .child(audio_list),
                )
                .child(
                    col()
                        .gap(8.0)
                        .child(
                            row()
                                .center_y()
                                .child(
                                    text("MIDI Input Ports")
                                        .font(k.ty.text_small_medium)
                                        .color(k.c.text_muted)
                                        .grow(1.0),
                                )
                                .child(
                                    Button::new("Disconnect All")
                                        .control_size(ControlSize::Small)
                                        .variant(ButtonVariant::Ghost)
                                        .on_press(|s: &mut AppState| s.disconnect_all_midi())
                                        .build(k)
                                        .key("midi-disconnect"),
                                ),
                        )
                        .child(midi_list),
                ),
        )
}

fn telemetry_bar(s: &AppState, k: &Kit) -> El {
    let t = s.telemetry;
    let voices = t.active_sustain_voices + t.active_release_voices;
    let info = if s.session.is_some() {
        format!(
            "Voices: {voices} ({} sus / {} rel, peak {})  ·  Streams: {} (underruns: {})  ·  Wind: {:.1} Pa  ·  Callback: {} / {} us  ·  RAM: {:.0} MB",
            t.active_sustain_voices,
            t.active_release_voices,
            t.peak_voices,
            t.active_stream_slots,
            t.stream_underruns,
            t.primary_chest_pressure_pa,
            t.callback_last_us,
            t.callback_max_us,
            s.resident_mb,
        )
    } else {
        "Engine idle — open an organ to start real-time audio".to_owned()
    };

    let meter = |val: f32| {
        let frac = if val > 1e-4 {
            ((20.0 * val.log10() + 48.0) / 48.0).clamp(0.0, 1.0)
        } else {
            0.0
        };
        el().w(68.0)
            .h(6.0)
            .radius(3.0)
            .fill(k.c.border_weak)
            .child(
                el().w(68.0 * frac)
                    .h(6.0)
                    .radius(3.0)
                    .fill(if val > 0.95 {
                        Color::srgb(0xE5534B)
                    } else {
                        k.c.text_accent
                    }),
            )
    };

    col()
        .w_full()
        .child(el().w_full().h(1.0).fill(k.c.border_weak))
        .child(
            row()
                .key("telemetry-bar")
                .w_full()
                .h(32.0)
                .px(18.0)
                .gap(14.0)
                .center_y()
                .fill(k.c.surface_raised_base)
                .child(
                    text(info)
                        .font(k.ty.text_small)
                        .color(k.c.text_muted)
                        .grow(1.0)
                        .truncate(),
                )
                .child(col().gap(3.0).child(meter(t.peak_l)).child(meter(t.peak_r))),
        )
}

fn banner(k: &Kit, msg: &str, is_error: bool) -> El {
    let accent = if is_error {
        Color::srgb(0xE5534B)
    } else {
        k.c.text_accent
    };
    row()
        .w_full()
        .px(14.0)
        .py(9.0)
        .radius(8.0)
        .fill(accent.alpha(0.14))
        .border(1.0, accent.alpha(0.45))
        .child(text(msg.to_owned()).font(k.ty.text_small).color(k.c.text_base))
}
