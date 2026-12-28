//! Preferences view — calm GNOME HIG / macOS Settings craft.
//!
//! - Uses the top-level `layer` (never a nested `rune_kit::root`) and sets `.min_h(0.0)`
//!   on every flex ancestor so both sidebar and content panes scroll cleanly at any size.
//! - Exposes only genuine user-facing settings; acoustic physics run automatically with
//!   optimal defaults under the hood, and hardware/room tuning sits behind collapsed
//!   **Advanced** disclosures.

use crate::icons;
use crate::names;
use crate::state::{AppState, MidiLearnTarget, format_enclosure_binding, format_manual_binding};
use crate::style;
use crate::views::{pick_ir_file_dialog, pick_organ_folder_dialog};
use rune::{Color, Cx, El, Icon, ScrollSpec, Tx, col, row, text};
use rune_kit::{
    Button, ButtonVariant, ControlSize, IconButton, IconButtonVariant, Kit, Select, SelectOption,
    Slider, Switch, TextField,
};
use schwellwerk_dsp::resampler::ResamplerQuality;
use schwellwerk_dsp::temperament::Temperament;
use schwellwerk_engine::MidiControlAction;

struct Section {
    id: &'static str,
    title: &'static str,
    icon: &'static Icon,
}

const SECTIONS: &[Section] = &[
    Section {
        id: "audio",
        title: "Audio",
        icon: &icons::VOLUME,
    },
    Section {
        id: "midi",
        title: "Keyboards",
        icon: &icons::KEYBOARD,
    },
    Section {
        id: "sound",
        title: "Sound",
        icon: &icons::MUSIC,
    },
    Section {
        id: "general",
        title: "General",
        icon: &icons::SETTINGS,
    },
];

struct SearchItem {
    section: &'static str,
    section_title: &'static str,
    label: &'static str,
    keywords: &'static str,
    advanced: bool,
}

const SEARCH_INDEX: &[SearchItem] = &[
    SearchItem {
        section: "audio",
        section_title: "Audio",
        label: "Output device",
        keywords: "speakers headphones audio output device pipewire alsa jack volume",
        advanced: false,
    },
    SearchItem {
        section: "audio",
        section_title: "Audio",
        label: "Response speed",
        keywords: "latency buffer speed fast balanced safe crackle dropout",
        advanced: false,
    },
    SearchItem {
        section: "audio",
        section_title: "Audio",
        label: "Resampling quality",
        keywords: "resampler pitch quality sinc cpu",
        advanced: true,
    },
    SearchItem {
        section: "midi",
        section_title: "Keyboards",
        label: "Connected keyboards",
        keywords: "midi keyboard usb controller refresh",
        advanced: false,
    },
    SearchItem {
        section: "midi",
        section_title: "Keyboards",
        label: "Manuals & pedals",
        keywords: "assign learn split range manual pedal swell expression",
        advanced: false,
    },
    SearchItem {
        section: "midi",
        section_title: "Keyboards",
        label: "Buttons & presets",
        keywords: "piston cancel next previous crescendo midi button",
        advanced: true,
    },
    SearchItem {
        section: "sound",
        section_title: "Sound",
        label: "Temperament",
        keywords: "tuning temperament werckmeister kirnberger meantone vallotti equal",
        advanced: false,
    },
    SearchItem {
        section: "sound",
        section_title: "Sound",
        label: "Concert pitch",
        keywords: "a4 pitch 440 415 436 466 hz tuning",
        advanced: false,
    },
    SearchItem {
        section: "sound",
        section_title: "Sound",
        label: "Reverb",
        keywords: "room reverb hall church chapel acoustics",
        advanced: false,
    },
    SearchItem {
        section: "sound",
        section_title: "Sound",
        label: "Custom room recording",
        keywords: "impulse response ir wav convolution",
        advanced: true,
    },
    SearchItem {
        section: "sound",
        section_title: "Sound",
        label: "Equalizer",
        keywords: "eq low mid high bass brilliance tone",
        advanced: true,
    },
    SearchItem {
        section: "sound",
        section_title: "Sound",
        label: "Release tail",
        keywords: "release decay length tail",
        advanced: true,
    },
    SearchItem {
        section: "sound",
        section_title: "Sound",
        label: "Key touch sensitivity",
        keywords: "velocity touch tracker sensitivity",
        advanced: true,
    },
    SearchItem {
        section: "general",
        section_title: "General",
        label: "Open last organ automatically",
        keywords: "startup reopen last organ",
        advanced: false,
    },
    SearchItem {
        section: "general",
        section_title: "General",
        label: "Organ folders",
        keywords: "folder library path scan organs",
        advanced: false,
    },
];

fn select_field(
    s: &AppState,
    k: &Kit,
    layer: &mut Vec<El>,
    key: &str,
    a11y_label: &str,
    options: &[SelectOption],
    current: &str,
    width: f32,
    on_choose: impl Fn(&mut AppState, &str, &mut Tx) + Clone + 'static,
) -> El {
    let key_owned = key.to_owned();
    let state = s.pickers.get(key).cloned().unwrap_or_default();
    Select::options(key.to_owned(), options)
        .label(a11y_label)
        .current(Some(current))
        .open_state(&state, move |s: &mut AppState| {
            s.pickers.entry(key_owned.clone()).or_default()
        })
        .width(width)
        .on_choose(on_choose)
        .build(k, layer)
}

fn segmented_choice<T: Copy + PartialEq + 'static>(
    k: &Kit,
    prefix: &str,
    choices: &[(&str, T)],
    current: T,
    on_select: impl Fn(&mut AppState, T) + Copy + 'static,
) -> El {
    let mut r = row()
        .px(2.0)
        .py(2.0)
        .gap(2.0)
        .radius(8.0)
        .fill(k.c.surface_base);
    for (idx, &(label, val)) in choices.iter().enumerate() {
        let active = current == val;
        r = r.child(
            row()
                .key(format!("{prefix}-{idx}"))
                .h(26.0)
                .px(10.0)
                .center()
                .radius(6.0)
                .fill(if active {
                    k.c.surface_raised_base
                } else {
                    Color::TRANSPARENT
                })
                .hover_fill(if active {
                    k.c.surface_raised_base
                } else {
                    k.c.hover
                })
                .role("radio")
                .a11y_selected(active)
                .focusable(true)
                .on_press(move |s: &mut AppState| on_select(s, val))
                .child(
                    text(label.to_owned())
                        .font(if active {
                            k.ty.text_small_medium
                        } else {
                            k.ty.text_small
                        })
                        .color(if active { k.c.text_base } else { k.c.text_muted }),
                ),
        );
    }
    r
}

fn audio_page(s: &AppState, k: &Kit, layer: &mut Vec<El>) -> El {
    let mut dev_opts = vec![SelectOption::new("__default__", "System default")];
    let mut seen_labels: Vec<String> = vec!["system default".into()];
    for raw in &s.audio_devices {
        if !names::is_user_facing_audio_device(raw) {
            continue;
        }
        let friendly = names::audio_friendly(raw);
        let lower = friendly.to_ascii_lowercase();
        if !seen_labels.contains(&lower) {
            seen_labels.push(lower);
            dev_opts.push(SelectOption::new(raw.clone(), friendly));
        }
    }
    if let Some(cur) = &s.config.audio_device
        && !dev_opts.iter().any(|o| o.id() == *cur)
    {
        dev_opts.push(SelectOption::new(cur.clone(), names::audio_friendly(cur)));
    }
    let cur_dev = s.config.audio_device.as_deref().unwrap_or("__default__");

    let device_control = row()
        .gap(6.0)
        .center_y()
        .child(select_field(
            s,
            k,
            layer,
            "audio-dev",
            "Output device",
            &dev_opts,
            cur_dev,
            230.0,
            |s, val, _| {
                if val == "__default__" {
                    s.set_audio_device(None);
                } else {
                    s.set_audio_device(Some(val.to_owned()));
                }
            },
        ))
        .child(
            IconButton::new(&icons::REFRESH)
                .variant(IconButtonVariant::GhostMuted)
                .help("Refresh audio devices")
                .on_press(|s: &mut AppState| s.refresh_devices())
                .build(k),
        );

    let speed_tier: u32 = if s.config.buffer_frames <= 128 {
        128
    } else if s.config.buffer_frames <= 256 {
        256
    } else {
        512
    };
    let speed_ctrl = segmented_choice(
        k,
        "resp-speed",
        &[("Fast", 128), ("Balanced", 256), ("Safe", 512)],
        speed_tier,
        |s, frames| s.set_buffer_frames(frames),
    );

    let mut page = col()
        .w_full()
        .gap(24.0)
        .child(style::page_title(k, "Audio"))
        .child(
            col()
                .w_full()
                .gap(8.0)
                .child(style::group(
                    k,
                    "Output",
                    vec![
                        style::row_of(k, "Output device", device_control),
                        style::row_of(k, "Response speed", speed_ctrl),
                    ],
                ))
                .child(style::hint(
                    k,
                    "Faster response speeds may crackle on slower computers.",
                )),
        );

    let adv_open = s.settings_advanced_open.contains("audio");
    page = page.child(row().w_full().child(
        style::disclosure(k, "adv-audio-btn", "Advanced", adv_open).on_press(
            |s: &mut AppState| {
                if !s.settings_advanced_open.remove("audio") {
                    s.settings_advanced_open.insert("audio".into());
                }
            },
        ),
    ));

    if adv_open {
        let q_opts = vec![
            SelectOption::new("fast", "Standard"),
            SelectOption::new("balanced", "High"),
            SelectOption::new("reference", "Reference"),
        ];
        page = page.child(style::rows_box(
            k,
            vec![style::row_of(
                k,
                "Resampling quality",
                select_field(
                    s,
                    k,
                    layer,
                    "resampler-q",
                    "Resampling quality",
                    &q_opts,
                    &s.config.resampler_quality,
                    180.0,
                    |s, val, _| {
                        let q = match val {
                            "fast" => ResamplerQuality::FastHermite,
                            "balanced" => ResamplerQuality::Balanced16,
                            _ => ResamplerQuality::Reference32,
                        };
                        s.set_resampler_quality(q);
                    },
                ),
            )],
        ));
    }

    page
}

fn midi_page(s: &AppState, k: &Kit) -> El {
    let real_ports: Vec<&String> = s
        .midi_ports
        .iter()
        .filter(|p| !names::is_virtual_midi(p))
        .collect();

    let mut device_rows = Vec::new();
    if real_ports.is_empty() {
        device_rows.push(style::row_of(
            k,
            "No keyboard found",
            Button::new("Refresh")
                .variant(ButtonVariant::Outline)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut AppState| s.refresh_devices())
                .build(k),
        ));
    } else {
        for (idx, port) in real_ports.iter().enumerate() {
            let connected = s.connected_midi.iter().any(|c| c == *port)
                || (s.session.is_none() && s.config.midi_ports.iter().any(|c| c == *port));
            let lit = s.is_midi_port_lit(port);
            let p_toggle = (*port).clone();
            device_rows.push(
                row()
                    .key(format!("midi-dev-{idx}"))
                    .w_full()
                    .min_h(48.0)
                    .px(16.0)
                    .py(8.0)
                    .gap(12.0)
                    .center_y()
                    .child(style::dot(
                        if lit {
                            k.c.text_accent
                        } else if connected {
                            Color::srgb(style::OK)
                        } else {
                            k.c.border_strong
                        },
                        8.0,
                    ))
                    .child(
                        text(names::midi_short(port))
                            .font(k.ty.body)
                            .color(k.c.text_base)
                            .grow(1.0)
                            .truncate(),
                    )
                    .child(
                        Switch::new(connected)
                            .on_toggle(move |s: &mut AppState| {
                                s.toggle_midi_port(&p_toggle, !connected);
                            })
                            .build(k),
                    ),
            );
        }
    }

    let kbds_header = row()
        .w_full()
        .center_y()
        .child(
            text("Connected keyboards")
                .font(k.ty.text_small_medium)
                .color(k.c.text_muted)
                .pl(2.0)
                .grow(1.0),
        )
        .children((!real_ports.is_empty()).then(|| {
            Button::new("Refresh")
                .variant(ButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut AppState| s.refresh_devices())
                .build(k)
        }));

    let mut page = col()
        .w_full()
        .gap(24.0)
        .child(style::page_title(k, "Keyboards"))
        .child(
            col()
                .w_full()
                .gap(8.0)
                .child(kbds_header)
                .child(style::rows_box(k, device_rows)),
        );

    if let Some(organ) = &s.organ {
        let mut assign_rows = Vec::new();
        for m in &organ.manuals {
            let mid = m.id;
            let mname = m.name.clone();
            let summary = s
                .config
                .midi_manual_bindings
                .iter()
                .find(|b| b.manual_id == mid)
                .map(format_manual_binding)
                .unwrap_or_else(|| "Automatic".into());
            assign_rows.push(style::row_sub(
                k,
                &m.name,
                &summary,
                Button::new("Assign…")
                    .variant(ButtonVariant::Outline)
                    .control_size(ControlSize::Small)
                    .on_press(move |s: &mut AppState| {
                        s.open_midi_sheet(MidiLearnTarget::Manual(mid), mname.clone())
                    })
                    .build(k),
            ));
        }
        for enc in &organ.enclosures {
            let eid = enc.id;
            let ename = enc.name.clone();
            let summary = s
                .config
                .midi_enclosure_bindings
                .iter()
                .find(|b| b.enclosure_id == eid)
                .map(format_enclosure_binding)
                .unwrap_or_else(|| "Automatic".into());
            assign_rows.push(style::row_sub(
                k,
                &enc.name,
                &summary,
                Button::new("Assign…")
                    .variant(ButtonVariant::Outline)
                    .control_size(ControlSize::Small)
                    .on_press(move |s: &mut AppState| {
                        s.open_midi_sheet(MidiLearnTarget::Enclosure(eid), ename.clone())
                    })
                    .build(k),
            ));
        }

        if !assign_rows.is_empty() {
            page = page.child(style::group(k, "Manuals & pedals", assign_rows));
        }

        let adv_open = s.settings_advanced_open.contains("midi");
        page = page.child(row().w_full().child(
            style::disclosure(k, "adv-midi-btn", "Buttons & presets", adv_open).on_press(
                |s: &mut AppState| {
                    if !s.settings_advanced_open.remove("midi") {
                        s.settings_advanced_open.insert("midi".into());
                    }
                },
            ),
        ));

        if adv_open {
            let actions: Vec<(MidiControlAction, String)> = vec![
                (MidiControlAction::GeneralCancel, "General cancel".into()),
                (MidiControlAction::StepperPrev, "Previous preset".into()),
                (MidiControlAction::StepperNext, "Next preset".into()),
                (MidiControlAction::GeneralPiston(0), "Preset 1".into()),
                (MidiControlAction::GeneralPiston(1), "Preset 2".into()),
                (MidiControlAction::GeneralPiston(2), "Preset 3".into()),
                (MidiControlAction::GeneralPiston(3), "Preset 4".into()),
                (MidiControlAction::GeneralPiston(4), "Preset 5".into()),
                (MidiControlAction::GeneralPiston(5), "Preset 6".into()),
            ];
            let mut btn_rows = Vec::new();
            for (act, label) in actions {
                let listening = s
                    .control_learn
                    .as_ref()
                    .is_some_and(|(a, _, _)| *a == act);
                let bound = s
                    .config
                    .midi_control_bindings
                    .iter()
                    .find(|b| b.action == act);
                let sub = if listening {
                    "Press a MIDI button…".to_owned()
                } else if let Some(b) = bound {
                    format!("{:?}", b.trigger)
                } else {
                    "Not assigned".to_owned()
                };
                let label_btn = label.clone();
                let ctrl = row()
                    .gap(6.0)
                    .center_y()
                    .children(bound.is_some().then(|| {
                        Button::new("Clear")
                            .variant(ButtonVariant::Ghost)
                            .control_size(ControlSize::Small)
                            .on_press(move |s: &mut AppState| s.clear_control_binding(act))
                            .build(k)
                    }))
                    .child(
                        Button::new(if listening { "Cancel" } else { "Assign" })
                            .variant(if listening {
                                ButtonVariant::Submit
                            } else {
                                ButtonVariant::Outline
                            })
                            .control_size(ControlSize::Small)
                            .on_press(move |s: &mut AppState| {
                                if listening {
                                    s.cancel_control_midi_learn();
                                } else {
                                    s.start_control_midi_learn(act, label_btn.clone());
                                }
                            })
                            .build(k),
                    );
                btn_rows.push(style::row_sub(k, &label, &sub, ctrl));
            }
            page = page.child(style::rows_box(k, btn_rows));
        }
    }

    page
}

fn sound_page(s: &AppState, k: &Kit, layer: &mut Vec<El>) -> El {
    let temp_opts: Vec<SelectOption> = Temperament::ALL
        .iter()
        .map(|t| SelectOption::new(t.id(), t.name()))
        .collect();
    let cur_temp = s.config.temperament_enum().id();

    let pitch_presets = [415.0_f64, 440.0, 466.0];
    let mut pitch_pills = row().gap(4.0).center_y();
    for p in pitch_presets {
        let active = (s.config.reference_a4_hz - p).abs() < 0.5;
        pitch_pills = pitch_pills.child(
            row()
                .key(format!("pitch-{}", p as u32))
                .h(26.0)
                .px(8.0)
                .center()
                .radius(6.0)
                .fill(if active {
                    k.c.text_accent.alpha(0.16)
                } else {
                    k.c.surface_base
                })
                .hover_fill(k.c.hover)
                .role("radio")
                .a11y_selected(active)
                .focusable(true)
                .on_press(move |s: &mut AppState| s.set_reference_a4_hz(p, true))
                .child(
                    text(format!("{}", p as u32))
                        .font(if active {
                            k.ty.text_xsmall_medium
                        } else {
                            k.ty.text_xsmall
                        })
                        .color(if active {
                            k.c.text_accent
                        } else {
                            k.c.text_muted
                        }),
                ),
        );
    }

    let pitch_ctrl = row()
        .gap(10.0)
        .center_y()
        .child(pitch_pills)
        .child(
            Slider::new("a4-pitch", s.config.reference_a4_hz as f32)
                .range(380.0..=480.0)
                .step(0.5)
                .width(124.0)
                .on_change(|s: &mut AppState, v, committed| s.set_reference_a4_hz(v as f64, committed))
                .build(k),
        )
        .child(
            text(format!("{:.1} Hz", s.config.reference_a4_hz))
                .font(k.ty.text_small)
                .color(k.c.text_muted)
                .min_w(54.0),
        );

    let mut tuning_rows = vec![
        style::row_of(
            k,
            "Temperament",
            select_field(
                s,
                k,
                layer,
                "temperament",
                "Temperament",
                &temp_opts,
                cur_temp,
                220.0,
                |s, val, _| {
                    s.set_temperament(Temperament::from_id(val));
                },
            ),
        ),
        style::row_of(k, "Concert pitch (A4)", pitch_ctrl),
    ];

    if s.config.temperament_enum() == Temperament::Custom {
        const NOTES: [&str; 12] = [
            "C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B",
        ];
        let mut grid = row().w_full().gap(10.0).flex_wrap().px(16.0).py(12.0);
        for (pc, nname) in NOTES.iter().enumerate() {
            let cents = s.config.custom_temperament_cents[pc];
            grid = grid.child(
                row()
                    .w(176.0)
                    .gap(6.0)
                    .center_y()
                    .child(
                        text(*nname)
                            .font(k.ty.text_small_medium)
                            .color(k.c.text_base)
                            .w(22.0),
                    )
                    .child(
                        Slider::new(format!("ctemp-{pc}"), cents as f32)
                            .range(-50.0..=50.0)
                            .step(0.5)
                            .width(96.0)
                            .on_change(move |s: &mut AppState, v, committed| {
                                s.set_custom_temperament_note(pc, v as f64, committed);
                            })
                            .build(k),
                    )
                    .child(
                        text(format!("{cents:+.0}"))
                            .font(k.ty.text_xsmall)
                            .color(k.c.text_muted)
                            .min_w(32.0),
                    ),
            );
        }
        tuning_rows.push(grid);
    }

    let room_opts = vec![
        SelectOption::new("0", "Use organ recording"),
        SelectOption::new("1", "Small"),
        SelectOption::new("2", "Medium"),
        SelectOption::new("4", "Large"),
    ];
    let cur_room = match s.config.room_preset {
        0 => "0",
        1 => "1",
        2 | 3 => "2",
        _ => "4",
    };

    let mut reverb_rows = vec![style::row_of(
        k,
        "Room",
        select_field(
            s,
            k,
            layer,
            "room-preset",
            "Room",
            &room_opts,
            cur_room,
            210.0,
            |s, val, _| {
                if let Ok(idx) = val.parse::<u8>() {
                    s.set_room_preset(idx);
                }
            },
        ),
    )];

    if s.config.room_preset != 0 {
        let amt = (s.config.room_wet_level * 100.0).round() as u32;
        reverb_rows.push(style::row_of(
            k,
            "Amount",
            row()
                .gap(10.0)
                .center_y()
                .child(
                    Slider::new("room-wet", s.config.room_wet_level)
                        .range(0.0..=1.5)
                        .step(0.02)
                        .width(140.0)
                        .on_change(|s: &mut AppState, v, committed| {
                            let mut rc = s.config.room_controls();
                            rc.wet_level = v;
                            s.set_room_controls(rc, committed);
                        })
                        .build(k),
                )
                .child(
                    text(format!("{amt}%"))
                        .font(k.ty.text_small)
                        .color(k.c.text_muted)
                        .align(rune::Align::End)
                        .w(48.0),
                ),
        ));
    }

    let mut page = col()
        .w_full()
        .gap(24.0)
        .child(style::page_title(k, "Sound"))
        .child(style::group(k, "Tuning", tuning_rows))
        .child(style::group(k, "Reverb", reverb_rows));

    let adv_open = s.settings_advanced_open.contains("sound");
    page = page.child(row().w_full().child(
        style::disclosure(k, "adv-sound-btn", "Advanced", adv_open).on_press(
            |s: &mut AppState| {
                if !s.settings_advanced_open.remove("sound") {
                    s.settings_advanced_open.insert("sound".into());
                }
            },
        ),
    ));

    if adv_open {
        let ir_name = s
            .config
            .custom_ir_path
            .as_ref()
            .and_then(|p| p.file_name().and_then(|n| n.to_str()))
            .unwrap_or("None")
            .to_owned();
        let ir_ctrl = row()
            .gap(6.0)
            .center_y()
            .child(
                text(ir_name)
                    .font(k.ty.text_small)
                    .color(k.c.text_muted)
                    .max_w(140.0)
                    .truncate(),
            )
            .children(s.config.custom_ir_path.is_some().then(|| {
                Button::new("Clear")
                    .variant(ButtonVariant::Ghost)
                    .control_size(ControlSize::Small)
                    .on_press(|s: &mut AppState| s.set_custom_ir_path(None))
                    .build(k)
            }))
            .child(
                Button::new("Choose…")
                    .variant(ButtonVariant::Outline)
                    .control_size(ControlSize::Small)
                    .on_press(|s: &mut AppState, tx: &mut Tx| pick_ir_file_dialog(s, tx))
                    .build(k),
            );

        let mut adv_rows = vec![style::row_of(k, "Custom room recording", ir_ctrl)];

        if s.config.room_preset != 0 {
            let warmth_pct = (s.config.room_warmth * 100.0).round() as i32;
            let early_pct = (s.config.room_early_level * 100.0).round() as u32;
            adv_rows.push(style::row_of(
                k,
                "Reverb decay",
                row()
                    .gap(10.0)
                    .center_y()
                    .child(
                        Slider::new("room-decay", s.config.room_decay_scale)
                            .range(0.5..=2.0)
                            .step(0.05)
                            .width(140.0)
                            .on_change(|s: &mut AppState, v, committed| {
                                let mut rc = s.config.room_controls();
                                rc.decay_scale = v;
                                s.set_room_controls(rc, committed);
                            })
                            .build(k),
                    )
                    .child(
                        text(format!("{:.2}×", s.config.room_decay_scale))
                            .font(k.ty.text_small)
                            .color(k.c.text_muted)
                            .align(rune::Align::End)
                            .w(48.0),
                    ),
            ));
            adv_rows.push(style::row_of(
                k,
                "Reverb warmth",
                row()
                    .gap(10.0)
                    .center_y()
                    .child(
                        Slider::new("room-warmth", s.config.room_warmth)
                            .range(0.0..=1.0)
                            .step(0.05)
                            .width(140.0)
                            .on_change(|s: &mut AppState, v, committed| {
                                let mut rc = s.config.room_controls();
                                rc.warmth = v;
                                s.set_room_controls(rc, committed);
                            })
                            .build(k),
                    )
                    .child(
                        text(format!("{warmth_pct}%"))
                            .font(k.ty.text_small)
                            .color(k.c.text_muted)
                            .align(rune::Align::End)
                            .w(48.0),
                    ),
            ));
            adv_rows.push(style::row_of(
                k,
                "Early reflections",
                row()
                    .gap(10.0)
                    .center_y()
                    .child(
                        Slider::new("room-er", s.config.room_early_level)
                            .range(0.0..=1.5)
                            .step(0.05)
                            .width(140.0)
                            .on_change(|s: &mut AppState, v, committed| {
                                let mut rc = s.config.room_controls();
                                rc.early_level = v;
                                s.set_room_controls(rc, committed);
                            })
                            .build(k),
                    )
                    .child(
                        text(format!("{early_pct}%"))
                            .font(k.ty.text_small)
                            .color(k.c.text_muted)
                            .align(rune::Align::End)
                            .w(48.0),
                    ),
            ));
        }

        adv_rows.push(style::row_of(
            k,
            "Release tail",
            row()
                .gap(10.0)
                .center_y()
                .child(
                    Slider::new("rel-tail", s.config.release_tail_scale)
                        .range(0.25..=1.0)
                        .step(0.05)
                        .width(140.0)
                        .on_change(|s: &mut AppState, v, committed| {
                            s.set_release_tail_scale(v, committed)
                        })
                        .build(k),
                )
                .child(
                    text(format!("{}%", (s.config.release_tail_scale * 100.0).round() as u32))
                        .font(k.ty.text_small)
                        .color(k.c.text_muted)
                        .align(rune::Align::End)
                        .w(48.0),
                ),
        ));

        adv_rows.push(style::row_of(
            k,
            "Key touch sensitivity",
            row()
                .gap(10.0)
                .center_y()
                .child(
                    Slider::new("touch-sens", s.config.touch_sensitivity)
                        .range(0.0..=1.0)
                        .step(0.05)
                        .width(140.0)
                        .on_change(|s: &mut AppState, v, committed| {
                            s.set_touch_sensitivity(v, committed)
                        })
                        .build(k),
                )
                .child(
                    text(format!("{}%", (s.config.touch_sensitivity * 100.0).round() as u32))
                        .font(k.ty.text_small)
                        .color(k.c.text_muted)
                        .align(rune::Align::End)
                        .w(48.0),
                ),
        ));

        let eq_rows = vec![
            style::row_of(
                k,
                "Low",
                row()
                    .gap(10.0)
                    .center_y()
                    .child(
                        Slider::new("eq-low", s.config.eq_low_db)
                            .range(-9.0..=9.0)
                            .step(0.5)
                            .width(140.0)
                            .on_change(|s: &mut AppState, v, committed| {
                                let mut eq = s.config.master_eq();
                                eq.low_db = v;
                                s.set_master_eq(eq, committed);
                            })
                            .build(k),
                    )
                    .child(
                        text(format!("{:+.1} dB", s.config.eq_low_db))
                            .font(k.ty.text_small)
                            .color(k.c.text_muted)
                            .align(rune::Align::End)
                            .w(48.0),
                    ),
            ),
            style::row_of(
                k,
                "Mid",
                row()
                    .gap(10.0)
                    .center_y()
                    .child(
                        Slider::new("eq-mid", s.config.eq_mid_db)
                            .range(-9.0..=9.0)
                            .step(0.5)
                            .width(140.0)
                            .on_change(|s: &mut AppState, v, committed| {
                                let mut eq = s.config.master_eq();
                                eq.mid_db = v;
                                s.set_master_eq(eq, committed);
                            })
                            .build(k),
                    )
                    .child(
                        text(format!("{:+.1} dB", s.config.eq_mid_db))
                            .font(k.ty.text_small)
                            .color(k.c.text_muted)
                            .align(rune::Align::End)
                            .w(48.0),
                    ),
            ),
            style::row_of(
                k,
                "High",
                row()
                    .gap(10.0)
                    .center_y()
                    .child(
                        Slider::new("eq-high", s.config.eq_high_db)
                            .range(-9.0..=9.0)
                            .step(0.5)
                            .width(140.0)
                            .on_change(|s: &mut AppState, v, committed| {
                                let mut eq = s.config.master_eq();
                                eq.high_db = v;
                                s.set_master_eq(eq, committed);
                            })
                            .build(k),
                    )
                    .child(
                        text(format!("{:+.1} dB", s.config.eq_high_db))
                            .font(k.ty.text_small)
                            .color(k.c.text_muted)
                            .align(rune::Align::End)
                            .w(48.0),
                    ),
            ),
        ];

        page = page
            .child(style::rows_box(k, adv_rows))
            .child(style::group(k, "Equalizer", eq_rows));
    }

    page
}

fn general_page(s: &AppState, k: &Kit) -> El {
    let mut folder_rows: Vec<El> = s
        .config
        .organ_search_dirs
        .iter()
        .enumerate()
        .map(|(idx, dir)| {
            style::row_of(
                k,
                &style::shorten_home(dir),
                IconButton::new(&icons::TRASH)
                    .variant(IconButtonVariant::GhostMuted)
                    .help("Remove folder")
                    .on_press(move |s: &mut AppState| s.remove_search_dir(idx))
                    .build(k),
            )
        })
        .collect();

    if folder_rows.is_empty() {
        folder_rows.push(style::row_of(
            k,
            "No folders added",
            Button::new("Add folder…")
                .variant(ButtonVariant::Outline)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut AppState, tx: &mut Tx| pick_organ_folder_dialog(s, tx))
                .build(k),
        ));
    }

    let folders_header = row()
        .w_full()
        .center_y()
        .child(
            text("Organ folders")
                .font(k.ty.text_small_medium)
                .color(k.c.text_muted)
                .pl(2.0)
                .grow(1.0),
        )
        .children((!s.config.organ_search_dirs.is_empty()).then(|| {
            Button::new("Add folder…")
                .variant(ButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut AppState, tx: &mut Tx| pick_organ_folder_dialog(s, tx))
                .build(k)
        }));

    col()
        .w_full()
        .gap(24.0)
        .child(style::page_title(k, "General"))
        .child(style::group(
            k,
            "Startup",
            vec![style::row_of(
                k,
                "Open last organ automatically",
                Switch::new(s.config.auto_load_last_organ)
                    .on_toggle(|s: &mut AppState| {
                        let next = !s.config.auto_load_last_organ;
                        s.set_auto_load_last_organ(next);
                    })
                    .build(k),
            )],
        ))
        .child(
            col()
                .w_full()
                .gap(8.0)
                .child(folders_header)
                .child(style::rows_box(k, folder_rows)),
        )
}

fn search_results_page(k: &Kit, query: &str) -> El {
    let matches: Vec<&SearchItem> = SEARCH_INDEX
        .iter()
        .filter(|it| {
            it.label.to_ascii_lowercase().contains(query)
                || it.keywords.contains(query)
                || it.section_title.to_ascii_lowercase().contains(query)
        })
        .collect();

    if matches.is_empty() {
        return col()
            .w_full()
            .gap(16.0)
            .child(style::page_title(k, "Settings"))
            .child(style::dim_text(k, "No matching settings."));
    }

    let rows: Vec<El> = matches
        .into_iter()
        .enumerate()
        .map(|(i, it)| {
            let sec = it.section;
            let open_adv = it.advanced;
            let trail = if it.advanced {
                format!("{} · Advanced", it.section_title)
            } else {
                it.section_title.to_owned()
            };
            row()
                .key(format!("search-hit-{i}"))
                .w_full()
                .min_h(46.0)
                .px(16.0)
                .gap(12.0)
                .center_y()
                .hover_fill(k.c.hover)
                .role("button")
                .focusable(true)
                .on_press(move |s: &mut AppState| {
                    s.settings_section = sec.into();
                    s.settings_filter = rune::TextEdit::new("");
                    if open_adv {
                        s.settings_advanced_open.insert(sec.into());
                    }
                })
                .child(
                    text(it.label)
                        .font(k.ty.body)
                        .color(k.c.text_base)
                        .grow(1.0),
                )
                .child(
                    text(trail)
                        .font(k.ty.text_small)
                        .color(k.c.text_muted),
                )
                .child(style::glyph(&icons::CHEVRON_RIGHT, 14.0, k.c.icon_muted))
        })
        .collect();

    col()
        .w_full()
        .gap(16.0)
        .child(style::page_title(k, "Search results"))
        .child(style::rows_box(k, rows))
}

pub fn view(s: &AppState, cx: &mut Cx<AppState>, layer: &mut Vec<El>) -> El {
    let k = style::kit(cx.system_dark());
    let query = s.settings_filter.text.trim().to_ascii_lowercase();

    // Normalize legacy section name `"acoustics"` -> `"sound"`
    let active_sec = match s.settings_section.as_str() {
        "audio" | "midi" | "sound" | "general" => s.settings_section.as_str(),
        "acoustics" => "sound",
        _ => "audio",
    };

    let mut nav_items = col().w_full().gap(2.0);
    for sec in SECTIONS {
        let active = query.is_empty() && active_sec == sec.id;
        let id = sec.id;
        nav_items = nav_items.child(
            row()
                .key(format!("settings-nav-{id}"))
                .w_full()
                .h(34.0)
                .px(10.0)
                .gap(10.0)
                .center_y()
                .radius(7.0)
                .fill(if active {
                    k.c.text_accent.alpha(0.15)
                } else {
                    Color::TRANSPARENT
                })
                .hover_fill(if active {
                    k.c.text_accent.alpha(0.19)
                } else {
                    k.c.hover
                })
                .role("tab")
                .a11y_selected(active)
                .focusable(true)
                .on_press(move |s: &mut AppState| {
                    s.settings_section = id.into();
                    s.settings_filter = rune::TextEdit::new("");
                    if id == "audio" || id == "midi" {
                        s.refresh_devices();
                    }
                })
                .child(style::glyph(
                    sec.icon,
                    16.0,
                    if active {
                        k.c.text_accent
                    } else {
                        k.c.icon_muted
                    },
                ))
                .child(
                    text(sec.title)
                        .font(if active { k.ty.ui_medium } else { k.ty.ui })
                        .color(if active {
                            k.c.text_base
                        } else {
                            k.c.text_muted
                        }),
                ),
        );
    }

    let sidebar = col()
        .key("settings-sidebar")
        .w(220.0)
        .h_full()
        .min_h(0.0)
        .px(12.0)
        .py(16.0)
        .gap(14.0)
        .fill(k.c.bg_deep)
        .border_sides([0.0, 1.0, 0.0, 0.0], k.c.border_weak)
        .child(
            TextField::new("Search settings", &s.settings_filter)
                .hide_label()
                .placeholder("Search settings")
                .on_edit(|s: &mut AppState| &mut s.settings_filter)
                .build(k),
        )
        .child(
            col()
                .key("settings-sidebar-scroll")
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .scroll(ScrollSpec::default())
                .child(nav_items),
        );

    let page_inner = if !query.is_empty() {
        search_results_page(k, &query)
    } else {
        match active_sec {
            "audio" => audio_page(s, k, layer),
            "midi" => midi_page(s, k),
            "sound" => sound_page(s, k, layer),
            "general" => general_page(s, k),
            _ => audio_page(s, k, layer),
        }
    };

    // Critical Rune flex scroll rule: EVERY ancestor of a `.scroll(...)` container MUST have `.min_h(0.0)`
    // so CSS/Taffy flex does not expand the container to fit its overflowing children.
    let content_scroll = col()
        .key(format!("settings-scroll-{active_sec}"))
        .grow(1.0)
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .items_center()
        .scroll(ScrollSpec::default())
        .child(
            col()
                .w_full()
                .max_w(680.0)
                .px(32.0)
                .pt(28.0)
                .pb(56.0)
                .child(page_inner),
        );

    row()
        .key("settings")
        .w_full()
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .fill(k.c.bg_base)
        .child(sidebar)
        .child(content_scroll)
}
