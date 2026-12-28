//! Program settings following GNOME HIG boxed lists + progressive disclosure:
//! - 4 plain-language pages: Audio, Keyboards, Sound, General
//! - Synonym-aware search across every page (including Advanced)
//! - Immediate apply, zero raw jargon on primary surfaces, one-click MIDI Assign sheets.

use crate::icons;
use crate::state::{
    AppState, MidiLearnTarget, format_enclosure_binding, format_manual_binding,
};
use crate::style;
use crate::views;
use rune::{Color, Cx, El, Icon, ScrollSpec, TextEdit, Tx, col, el, row, text, text_input};
use rune_kit::{
    Button, ButtonVariant, Callout, ControlSize, IconButton, IconButtonVariant, Kit,
    SegmentedControl, Select, SelectOption, Slider, Switch,
};
use schwellwerk_dsp::resampler::ResamplerQuality;
use schwellwerk_dsp::temperament::Temperament;

const PAGES: &[(&str, &str, &str, &Icon)] = &[
    ("audio", "Audio", "Audio", &icons::VOLUME),
    ("midi", "Keyboards", "Keyboards", &icons::MIDI),
    ("acoustics", "Sound", "Sound", &icons::MUSIC),
    ("general", "General", "General", &icons::SETTINGS),
];

struct RowItem {
    words: String,
    el: El,
}

struct Group {
    title: String,
    rows: Vec<RowItem>,
    hint: Option<El>,
}

impl Group {
    fn new(title: &str, rows: Vec<RowItem>) -> Self {
        Self {
            title: title.into(),
            rows,
            hint: None,
        }
    }

    fn hint(mut self, hint: El) -> Self {
        self.hint = Some(hint);
        self
    }
}

#[derive(Default)]
struct Page {
    notices: Vec<El>,
    groups: Vec<Group>,
    advanced: Vec<Group>,
}

fn r_of(k: &Kit, label: &str, control: El, words: &str) -> RowItem {
    RowItem {
        words: format!("{label} {words}"),
        el: style::row_of(k, label, control),
    }
}

fn r_sub(k: &Kit, label: &str, sub: &str, control: El, words: &str) -> RowItem {
    RowItem {
        words: format!("{label} {sub} {words}"),
        el: style::row_sub(k, label, sub, control),
    }
}

fn choose_page(s: &mut AppState, key: &str) {
    s.settings_filter = TextEdit::new("");
    s.settings_section = key.into();
    if key == "audio" || key == "midi" {
        s.refresh_devices();
    }
}

fn audio_page(s: &AppState, k: &Kit, layer: &mut Vec<El>) -> Page {
    let mut notices = Vec::new();
    if s.audio_needs_apply && s.organ_path.is_some() {
        notices.push(
            Callout::info()
                .title("Audio setting changed")
                .description("Apply now to switch the live audio stream to your new setting.")
                .action(
                    Button::new("Apply now")
                        .variant(ButtonVariant::Submit)
                        .control_size(ControlSize::Small)
                        .on_press(|s: &mut AppState| s.reload_organ())
                        .build(k),
                )
                .build(k),
        );
    } else if s.session.is_some() && s.telemetry.deadline_misses > 0 {
        notices.push(
            Callout::warning()
                .title("Audio dropouts detected")
                .description(
                    "Your computer couldn't keep up with the current response speed. Try Balanced or Safe below.",
                )
                .action(
                    Button::new("Use Balanced")
                        .variant(ButtonVariant::Outline)
                        .control_size(ControlSize::Small)
                        .on_press(|s: &mut AppState| {
                            s.set_buffer_frames(256);
                            s.reload_organ();
                        })
                        .build(k),
                )
                .build(k),
        );
    }

    let mut dev_opts = vec![SelectOption::new("__default__", "System default")];
    for d in &s.audio_devices {
        dev_opts.push(SelectOption::new(d.clone(), d.clone()));
    }
    let current_dev = s
        .config
        .audio_device
        .as_deref()
        .unwrap_or("__default__")
        .to_owned();
    let dev_state = s.pickers.get("audio-device").cloned().unwrap_or_default();
    let dev_select = Select::options("audio-device", &dev_opts)
        .current(Some(&current_dev))
        .open_state(&dev_state, |s: &mut AppState| {
            s.pickers.entry("audio-device".into()).or_default()
        })
        .width(240.0)
        .max_height(320.0)
        .on_choose(|s: &mut AppState, id: &str, _tx: &mut Tx| {
            let next = if id == "__default__" {
                None
            } else {
                Some(id.to_owned())
            };
            s.set_audio_device(next);
        })
        .build(k, layer);

    let dev_ctrl = row()
        .gap(6.0)
        .center_y()
        .child(dev_select)
        .child(
            IconButton::new(&icons::REFRESH)
                .variant(IconButtonVariant::GhostMuted)
                .help("Look for audio devices")
                .on_press(|s: &mut AppState| s.refresh_devices())
                .build(k),
        );

    let speed_choices: &[(u32, &str)] = &[
        (64, "Fastest"),
        (128, "Fast"),
        (256, "Balanced"),
        (512, "Safe"),
    ];
    let speed_labels: Vec<&str> = speed_choices.iter().map(|c| c.1).collect();
    let speed_selected = speed_choices
        .iter()
        .position(|(f, _)| *f == s.config.buffer_frames)
        .or(Some(1));
    let speed_ctrl = SegmentedControl::new(&speed_labels, speed_selected)
        .fit()
        .label("Response speed")
        .on_pick(|s: &mut AppState, idx: usize, _tx: &mut Tx| {
            let sizes = [64u32, 128, 256, 512];
            if let Some(&sz) = sizes.get(idx) {
                s.set_buffer_frames(sz);
            }
        })
        .build(k);

    let gain_ctrl = row()
        .gap(10.0)
        .center_y()
        .child(
            Slider::new("settings-gain", s.config.master_gain_db)
                .range(-36.0..=6.0)
                .step(0.5)
                .width(160.0)
                .on_change(|s: &mut AppState, v: f32, committed: bool| {
                    s.set_master_gain_db(v, committed)
                })
                .build(k),
        )
        .child(
            text(format!("{:+.0} dB", s.config.master_gain_db))
                .font(k.ty.ui_medium)
                .color(k.c.text_base)
                .min_w(48.0),
        );

    let qual_opts = vec![
        SelectOption::new("reference32", "Studio (highest clarity)"),
        SelectOption::new("balanced16", "Balanced"),
        SelectOption::new("fast_hermite", "Low CPU"),
    ];
    let qual_state = s
        .pickers
        .get("resampler-quality")
        .cloned()
        .unwrap_or_default();
    let qual_select = Select::options("resampler-quality", &qual_opts)
        .current(Some(&s.config.resampler_quality))
        .open_state(&qual_state, |s: &mut AppState| {
            s.pickers.entry("resampler-quality".into()).or_default()
        })
        .width(220.0)
        .on_choose(|s: &mut AppState, id: &str, _tx: &mut Tx| {
            let q = match id {
                "balanced16" => ResamplerQuality::Balanced16,
                "fast_hermite" => ResamplerQuality::FastHermite,
                _ => ResamplerQuality::Reference32,
            };
            s.set_resampler_quality(q);
        })
        .build(k, layer);

    let sr_khz = if s.telemetry.sample_rate > 0 {
        s.telemetry.sample_rate as f64 / 1000.0
    } else {
        48.0
    };
    let latency_ms = s.config.buffer_frames as f64 / sr_khz;
    let speed_hint = format!(
        "About {:.1} ms delay. If you hear crackles or dropouts, choose a slower setting.",
        latency_ms
    );

    Page {
        notices,
        groups: vec![
            Group::new(
                "Output",
                vec![
                    r_of(
                        k,
                        "Speakers or headphones",
                        dev_ctrl,
                        "audio output device sound card alsa pipewire",
                    ),
                    r_of(k, "Volume", gain_ctrl, "master gain loudness level db"),
                ],
            ),
            Group::new(
                "Responsiveness",
                vec![r_of(
                    k,
                    "Response speed",
                    speed_ctrl,
                    "latency lag crackles buffer size frames dropouts xrun",
                )],
            )
            .hint(style::hint(k, speed_hint)),
        ],
        advanced: vec![Group::new(
            "Audio processing",
            vec![
                r_sub(
                    k,
                    "Pitch quality",
                    "Higher clarity reduces artifacts when changing tuning or temperament.",
                    qual_select,
                    "resampler sinc interpolation aliasing cpu quality",
                ),
                r_of(
                    k,
                    "Buffer size",
                    text(format!("{} frames", s.config.buffer_frames))
                        .font(k.ty.text_small)
                        .color(k.c.text_muted),
                    "samples buffer frames",
                ),
            ],
        )],
    }
}

fn midi_page(s: &AppState, k: &Kit, _layer: &mut Vec<El>) -> Page {
    // 1. Connected keyboards (auto-connected, clean GNOME Switch toggles + live activity lights)
    let mut port_rows = Vec::new();
    if s.midi_ports.is_empty() {
        port_rows.push(RowItem {
            words: "midi keyboard usb controller input".into(),
            el: style::row_sub(
                k,
                "No keyboards found",
                "Plug in a USB MIDI keyboard or organ console, then click Refresh.",
                Button::new("Refresh")
                    .variant(ButtonVariant::Outline)
                    .on_press(|s: &mut AppState| s.refresh_devices())
                    .build(k),
            ),
        });
    } else {
        for (i, port) in s.midi_ports.iter().enumerate() {
            let connected = s.connected_midi.iter().any(|c| c == port);
            let enabled = connected || s.config.midi_ports.iter().any(|c| c == port);
            let lit = s.is_midi_port_lit(port);
            let port_name = port.clone();
            let ctrl = row()
                .gap(12.0)
                .center_y()
                .child(style::dot(
                    if lit {
                        Color::srgb(style::OK)
                    } else if connected {
                        Color::srgb(style::OK).alpha(0.30)
                    } else {
                        k.c.border_base
                    },
                    8.0,
                ))
                .child(
                    Switch::new(enabled)
                        .label(port.clone())
                        .hide_label()
                        .on_toggle(move |s: &mut AppState| s.toggle_midi_port(&port_name, !enabled))
                        .build(k)
                        .key(format!("midi-sw-{i}")),
                );
            port_rows.push(r_of(k, port, ctrl, "midi keyboard usb controller port"));
        }
        port_rows.push(r_of(
            k,
            "Look for new keyboards",
            Button::new("Refresh")
                .variant(ButtonVariant::Ghost)
                .on_press(|s: &mut AppState| s.refresh_devices())
                .build(k),
            "refresh scan midi",
        ));
    }

    // 2. Manual & expression pedal assignments — always visible, opening the guided sheet!
    let mut assign_rows = Vec::new();
    let manuals: Vec<(u16, String)> = if let Some(organ) = &s.organ {
        organ
            .manuals
            .iter()
            .map(|m| (m.id, m.name.clone()))
            .collect()
    } else {
        vec![
            (0, "Pedal".into()),
            (1, "Great".into()),
            (2, "Swell".into()),
        ]
    };

    for (mid, mname) in manuals {
        let binding = s
            .config
            .midi_manual_bindings
            .iter()
            .find(|b| b.manual_id == mid);
        let summary = binding
            .map(format_manual_binding)
            .unwrap_or_else(|| "Not assigned (uses automatic order)".into());
        let label_clone = mname.clone();
        let ctrl = Button::new("Assign…")
            .variant(ButtonVariant::Outline)
            .on_press(move |s: &mut AppState| {
                s.open_midi_sheet(MidiLearnTarget::Manual(mid), label_clone.clone())
            })
            .build(k)
            .key(format!("assign-m-{mid}"));
        assign_rows.push(r_sub(
            k,
            &mname,
            &summary,
            ctrl,
            "midi learn assign keyboard split range manual pedal great swell",
        ));
    }

    let mut enclosures: Vec<(u16, String)> = if let Some(organ) = &s.organ {
        organ
            .enclosures
            .iter()
            .map(|e| (e.id, e.name.clone()))
            .collect()
    } else {
        vec![(1, "Swell pedal".into())]
    };
    // Always expose Crescendo (Walze) pedal as enclosure_id = 0 for guided MIDI pedal Learn!
    enclosures.push((0, "Crescendo pedal (Walze)".into()));

    for (eid, ename) in enclosures {
        let binding = s
            .config
            .midi_enclosure_bindings
            .iter()
            .find(|b| b.enclosure_id == eid);
        let summary = binding
            .map(format_enclosure_binding)
            .unwrap_or_else(|| "Not assigned (uses standard expression pedal)".into());
        let label_clone = ename.clone();
        let ctrl = Button::new("Assign…")
            .variant(ButtonVariant::Outline)
            .on_press(move |s: &mut AppState| {
                s.open_midi_sheet(MidiLearnTarget::Enclosure(eid), label_clone.clone())
            })
            .build(k)
            .key(format!("assign-e-{eid}"));
        assign_rows.push(r_sub(
            k,
            &format!("{ename} (expression)"),
            &summary,
            ctrl,
            "midi learn swell expression shoe pedal cc calibrate reverse",
        ));
    }

    let mut groups = vec![
        Group::new("Connected keyboards", port_rows).hint(style::hint(
            k,
            "Press a key on a connected keyboard to see its green indicator flash.",
        )),
        Group::new("Manuals & expression pedals", assign_rows).hint(style::hint(
            k,
            "Click Assign to detect a full keyboard, split one keyboard into key ranges, or calibrate an expression pedal.",
        )),
    ];

    // Pistons & Stepper MIDI Learn group
    let ctrl_targets = [
        (
            schwellwerk_engine::MidiControlAction::StepperPrev,
            "Previous preset",
            "Step backward through saved presets",
        ),
        (
            schwellwerk_engine::MidiControlAction::StepperNext,
            "Next preset",
            "Step forward through saved presets",
        ),
        (
            schwellwerk_engine::MidiControlAction::GeneralCancel,
            "Clear all stops",
            "General Cancel piston",
        ),
    ];
    let mut ctrl_rows = Vec::new();
    for (act, title, sub) in ctrl_targets {
        let listening = s
            .control_learn
            .as_ref()
            .is_some_and(|(a, _, _)| *a == act);
        let bound = s
            .config
            .midi_control_bindings
            .iter()
            .find(|b| b.action == act)
            .cloned();
        let bound_text = if listening {
            "Press any MIDI button…".to_owned()
        } else if let Some(b) = &bound {
            let trig = match b.trigger {
                schwellwerk_engine::MidiTrigger::NoteOn { note } => {
                    format!("Note {}", crate::state::format_midi_note(note))
                }
                schwellwerk_engine::MidiTrigger::ControlChange { cc } => format!("CC {cc}"),
                schwellwerk_engine::MidiTrigger::ProgramChange { program } => {
                    format!("Program {}", program + 1)
                }
            };
            let dev = b.device_name.as_deref().unwrap_or("Any");
            format!("{dev} · {trig}")
        } else {
            "Not assigned".to_owned()
        };
        let label_owned = title.to_owned();
        let right_ctrl = row()
            .gap(8.0)
            .center_y()
            .child(
                text(bound_text)
                    .font(k.ty.text_small)
                    .color(if listening { k.c.text_accent } else { k.c.text_muted }),
            )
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
                            s.start_control_midi_learn(act, label_owned.clone());
                        }
                    })
                    .build(k),
            )
            .children(bound.is_some().then(|| {
                Button::new("Clear")
                    .variant(ButtonVariant::Ghost)
                    .control_size(ControlSize::Small)
                    .on_press(move |s: &mut AppState| s.clear_control_binding(act))
                    .build(k)
            }));
        ctrl_rows.push(r_sub(
            k,
            title,
            sub,
            right_ctrl,
            "midi piston stepper next previous general cancel footswitch learn",
        ));
    }
    groups.push(Group::new("Pistons & stepper", ctrl_rows));

    Page {
        notices: Vec::new(),
        groups,
        advanced: Vec::new(),
    }
}

fn acoustics_page(s: &AppState, k: &Kit, layer: &mut Vec<El>) -> Page {
    let wind_on = s.config.wind_enabled;
    let wind_ctrl = Switch::new(wind_on)
        .label("Natural wind sag")
        .hide_label()
        .on_toggle(move |s: &mut AppState| s.set_wind_enabled(!wind_on))
        .build(k);

    let wind_str = s.config.wind_strength;
    let wind_str_ctrl = row()
        .gap(8.0)
        .center_y()
        .child(
            Slider::new("settings-wind-str", wind_str * 100.0)
                .range(0.0..=200.0)
                .step(10.0)
                .width(150.0)
                .on_change(|s: &mut AppState, v: f32, committed: bool| {
                    s.set_wind_strength(v * 0.01, committed)
                })
                .build(k),
        )
        .child(
            text(format!("{:.0}%", wind_str * 100.0))
                .font(k.ty.ui_medium)
                .color(k.c.text_base)
                .min_w(44.0),
        );

    let wet_pitch = s.config.allow_wet_wind_pitch_mod;
    let wet_pitch_ctrl = Switch::new(wet_pitch)
        .label("Wind pitch breathing on wet organs")
        .hide_label()
        .on_toggle(move |s: &mut AppState| s.set_allow_wet_wind_pitch_mod(!wet_pitch))
        .build(k);

    let coupling_on = s.config.pipe_coupling_enabled;
    let coupling_ctrl = Switch::new(coupling_on)
        .label("Natural pipe blending")
        .hide_label()
        .on_toggle(move |s: &mut AppState| s.set_pipe_coupling_enabled(!coupling_on))
        .build(k);

    let blower_on = s.config.blower_ambient_enabled;
    let blower_ctrl = Switch::new(blower_on)
        .label("Blower & room ambience")
        .hide_label()
        .on_toggle(move |s: &mut AppState| s.set_blower_ambient_enabled(!blower_on))
        .build(k);

    let key_action_on = s.config.key_action_noise_enabled;
    let key_action_ctrl = Switch::new(key_action_on)
        .label("Mechanical key action")
        .hide_label()
        .on_toggle(move |s: &mut AppState| s.set_key_action_noise_enabled(!key_action_on))
        .build(k);

    let wet_dd_on = s.config.wet_direct_diffuse_enabled;
    let wet_dd_ctrl = Switch::new(wet_dd_on)
        .label("Preserve room tail on swell")
        .hide_label()
        .on_toggle(move |s: &mut AppState| s.set_wet_direct_diffuse_enabled(!wet_dd_on))
        .build(k);

    let spectral_on = s.config.spectral_sustain_enabled;
    let spectral_ctrl = Switch::new(spectral_on)
        .label("Harmonic flue sustain (experimental)")
        .hide_label()
        .on_toggle(move |s: &mut AppState| s.set_spectral_sustain_enabled(!spectral_on))
        .build(k);

    let nat_var = s.config.natural_variation;
    let nat_ctrl = row()
        .gap(8.0)
        .center_y()
        .child(
            Slider::new("settings-nat-var", nat_var * 100.0)
                .range(0.0..=100.0)
                .step(5.0)
                .width(150.0)
                .on_change(|s: &mut AppState, v: f32, committed: bool| {
                    s.set_natural_variation(v * 0.01, committed)
                })
                .build(k),
        )
        .child(
            text(format!("{:.0}%", nat_var * 100.0))
                .font(k.ty.ui_medium)
                .color(k.c.text_base)
                .min_w(44.0),
        );

    let touch = s.config.touch_sensitivity;
    let touch_ctrl = row()
        .gap(8.0)
        .center_y()
        .child(
            Slider::new("settings-touch", touch * 100.0)
                .range(0.0..=100.0)
                .step(5.0)
                .width(150.0)
                .on_change(|s: &mut AppState, v: f32, committed: bool| {
                    s.set_touch_sensitivity(v * 0.01, committed)
                })
                .build(k),
        )
        .child(
            text(if touch < 0.01 {
                "Off".to_owned()
            } else {
                format!("{:.0}%", touch * 100.0)
            })
            .font(k.ty.ui_medium)
            .color(k.c.text_base)
            .min_w(44.0),
        );

    let room_opts = vec![
        SelectOption::new("0", "Organ's own recording"),
        SelectOption::new("3", "Intimate chapel (1.4 s)"),
        SelectOption::new("1", "Warm parish church (2.1 s)"),
        SelectOption::new("4", "Symphonic hall (2.4 s)"),
        SelectOption::new("2", "Grand cathedral (3.6 s)"),
    ];
    let room_key = s.config.room_preset.to_string();
    let room_state = s.pickers.get("room-preset").cloned().unwrap_or_default();
    let room_select = Select::options("room-preset", &room_opts)
        .current(Some(&room_key))
        .open_state(&room_state, |s: &mut AppState| {
            s.pickers.entry("room-preset".into()).or_default()
        })
        .width(230.0)
        .on_choose(|s: &mut AppState, id: &str, _tx: &mut Tx| {
            let preset = id.parse::<u8>().unwrap_or(0);
            s.set_room_preset(preset);
        })
        .build(k, layer);

    let ir_label = s
        .config
        .custom_ir_path
        .as_ref()
        .and_then(|p| p.file_name().and_then(|n| n.to_str()))
        .map(|s| s.to_owned())
        .unwrap_or_else(|| "None".into());
    let has_ir = s.config.custom_ir_path.is_some();
    let ir_ctrl = row()
        .gap(8.0)
        .center_y()
        .child(
            text(ir_label)
                .font(k.ty.text_small)
                .color(k.c.text_muted)
                .max_w(180.0)
                .truncate(),
        )
        .child(
            Button::new("Choose…")
                .variant(ButtonVariant::Outline)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut AppState, tx: &mut Tx| views::pick_ir_file_dialog(s, tx))
                .build(k),
        )
        .children(has_ir.then(|| {
            Button::new("Clear")
                .variant(ButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut AppState| s.set_custom_ir_path(None))
                .build(k)
        }));

    let temp_opts: Vec<SelectOption> = Temperament::ALL
        .iter()
        .map(|t| SelectOption::new(t.id(), t.name()))
        .collect();
    let temp_state = s.pickers.get("temperament").cloned().unwrap_or_default();
    let temp_select = Select::options("temperament", &temp_opts)
        .current(Some(&s.config.temperament))
        .open_state(&temp_state, |s: &mut AppState| {
            s.pickers.entry("temperament".into()).or_default()
        })
        .width(240.0)
        .max_height(360.0)
        .on_choose(|s: &mut AppState, id: &str, _tx: &mut Tx| {
            s.set_temperament(Temperament::from_id(id));
        })
        .build(k, layer);

    let a4 = s.config.reference_a4_hz as f32;
    let a4_ctrl = row()
        .gap(8.0)
        .center_y()
        .child(
            Slider::new("settings-a4", a4)
                .range(392.0..=466.0)
                .step(0.5)
                .width(150.0)
                .on_change(|s: &mut AppState, v: f32, committed: bool| {
                    s.set_reference_a4_hz(v as f64, committed)
                })
                .build(k),
        )
        .child(
            text(format!("{:.0} Hz", s.config.reference_a4_hz))
                .font(k.ty.ui_medium)
                .color(k.c.text_base)
                .min_w(54.0),
        );

    let quick_a4 = row()
        .gap(6.0)
        .child(
            Button::new("415 Hz (Baroque)")
                .variant(ButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut AppState| s.set_reference_a4_hz(415.0, true))
                .build(k),
        )
        .child(
            Button::new("436 Hz")
                .variant(ButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut AppState| s.set_reference_a4_hz(436.0, true))
                .build(k),
        )
        .child(
            Button::new("440 Hz (Standard)")
                .variant(ButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut AppState| s.set_reference_a4_hz(440.0, true))
                .build(k),
        );

    Page {
        notices: Vec::new(),
        groups: vec![
            Group::new(
                "Tuning",
                {
                    let mut t_rows = vec![
                        r_sub(
                            k,
                            "Temperament",
                            "Changes tuning immediately with no reload.",
                            temp_select,
                            "tuning pitch kirnberger werckmeister vallotti meantone silbermann equal custom",
                        ),
                        r_of(k, "Concert pitch (A4)", a4_ctrl, "pitch hz tuning baroque"),
                        r_of(k, "Common pitches", quick_a4, "415 436 440 hz"),
                    ];
                    if s.config.temperament == "custom" {
                        const NOTE_NAMES: [&str; 12] = [
                            "C", "C#", "D", "Eb", "E", "F", "F#", "G", "G#", "A", "Bb", "B",
                        ];
                        for (pc, &name) in NOTE_NAMES.iter().enumerate() {
                            let val = s.config.custom_temperament_cents[pc] as f32;
                            let ctrl = row()
                                .gap(8.0)
                                .center_y()
                                .child(
                                    Slider::new(format!("ctemp-{pc}"), val)
                                        .range(-30.0..=30.0)
                                        .step(0.5)
                                        .width(150.0)
                                        .on_change(move |s: &mut AppState, v: f32, committed: bool| {
                                            s.set_custom_temperament_note(pc, v as f64, committed)
                                        })
                                        .build(k),
                                )
                                .child(
                                    text(format!("{:+.1} c", val))
                                        .font(k.ty.ui_medium)
                                        .color(k.c.text_base)
                                        .min_w(52.0),
                                );
                            t_rows.push(r_of(
                                k,
                                &format!("Note {name}"),
                                ctrl,
                                "custom temperament cents note tuning",
                            ));
                        }
                    }
                    t_rows
                },
            ),
            Group::new(
                "Room & wind",
                {
                    let mut rows = vec![
                        r_sub(
                            k,
                            "Natural wind sag",
                            "Pipes gently breathe and dip under heavy chords (flues shift pitch & tone; reeds stay pitch-steady).",
                            wind_ctrl,
                            "wind sag pressure bellows breathing physics flue reed",
                        ),
                        r_of(
                            k,
                            "Wind sag strength",
                            wind_str_ctrl,
                            "wind sag depth strength flexible bellows",
                        ),
                        r_sub(
                            k,
                            "Wind pitch breathing on wet organs",
                            "Allow subtle pitch sag on reverberant recordings (off by default to keep recorded room tails pitch-pure).",
                            wet_pitch_ctrl,
                            "wind pitch bend wet organ breathing",
                        ),
                        r_sub(
                            k,
                            "Natural pipe blending",
                            "Nearby unison flue pipes gently pull together acoustically while keeping celeste beats intact.",
                            coupling_ctrl,
                            "pipe coupling synchronization mitnahme unison chorus blending",
                        ),
                        r_sub(
                            k,
                            "Blower & room ambience",
                            "Play the organ's recorded wind blower and church room tone when included in the sample set.",
                            blower_ctrl,
                            "blower motor ambient room noise wind utility layer",
                        ),
                        r_sub(
                            k,
                            "Mechanical key action",
                            "Play recorded key-press and key-release tracker action sounds when included in the sample set.",
                            key_action_ctrl,
                            "key action tracker mechanical click attack release noise",
                        ),
                        r_sub(
                            k,
                            "Preserve room tail on swell",
                            "Keep reverberation tails ringing naturally in the church when closing the swell shutters on wet recordings.",
                            wet_dd_ctrl,
                            "direct diffuse swell box room tail isolation wet organ",
                        ),
                        r_sub(
                            k,
                            "Harmonic flue sustain (experimental)",
                            "Resynthesize steady flue sustain harmonically so living wind sag and pipe blending work cleanly on wet sets (reloads on next organ open).",
                            spectral_ctrl,
                            "spectral harmonic sustain flue wind pitch wet organ",
                        ),
                        r_sub(
                            k,
                            "Natural pipe life",
                            "Subtle tracker onset spread and micro-variation so chords bloom organically instead of sounding mechanical.",
                            nat_ctrl,
                            "natural variation tracker onset micro pitch life realism",
                        ),
                        r_sub(
                            k,
                            "Key touch sensitivity",
                            "Gently softens pipe speech on lighter keystrokes while keeping full sustained volume.",
                            touch_ctrl,
                            "touch velocity tracker chiff attack onset key sensitivity",
                        ),
                        r_sub(
                            k,
                            "Room acoustics",
                            "Add realistic church or hall reverb around drier organ recordings.",
                            room_select,
                            "reverb room church cathedral chapel hall acoustic space",
                        ),
                    ];

                    if s.config.room_preset != 0 || s.config.custom_ir_path.is_some() {
                        let rc = s.config.room_controls();
                        let wet_ctrl = row()
                            .gap(8.0)
                            .center_y()
                            .child(
                                Slider::new("room-wet", rc.wet_level * 100.0)
                                    .range(0.0..=150.0)
                                    .step(5.0)
                                    .width(150.0)
                                    .on_change(|s: &mut AppState, v: f32, committed: bool| {
                                        let mut c = s.config.room_controls();
                                        c.wet_level = v * 0.01;
                                        s.set_room_controls(c, committed);
                                    })
                                    .build(k),
                            )
                            .child(
                                text(format!("{:.0}%", rc.wet_level * 100.0))
                                    .font(k.ty.ui_medium)
                                    .color(k.c.text_base)
                                    .min_w(44.0),
                            );
                        rows.push(r_of(
                            k,
                            "Reverb level",
                            wet_ctrl,
                            "reverb wet dry mix level amount",
                        ));

                        if s.config.custom_ir_path.is_none() {
                            let decay_ctrl = row()
                                .gap(8.0)
                                .center_y()
                                .child(
                                    Slider::new("room-decay", rc.decay_scale * 100.0)
                                        .range(40.0..=180.0)
                                        .step(5.0)
                                        .width(150.0)
                                        .on_change(|s: &mut AppState, v: f32, committed: bool| {
                                            let mut c = s.config.room_controls();
                                            c.decay_scale = v * 0.01;
                                            s.set_room_controls(c, committed);
                                        })
                                        .build(k),
                                )
                                .child(
                                    text(format!("{:.0}%", rc.decay_scale * 100.0))
                                        .font(k.ty.ui_medium)
                                        .color(k.c.text_base)
                                        .min_w(44.0),
                                );
                            let warmth_ctrl = row()
                                .gap(8.0)
                                .center_y()
                                .child(
                                    Slider::new("room-warmth", rc.warmth * 100.0)
                                        .range(0.0..=100.0)
                                        .step(5.0)
                                        .width(150.0)
                                        .on_change(|s: &mut AppState, v: f32, committed: bool| {
                                            let mut c = s.config.room_controls();
                                            c.warmth = v * 0.01;
                                            s.set_room_controls(c, committed);
                                        })
                                        .build(k),
                                )
                                .child(
                                    text(format!("{:.0}%", rc.warmth * 100.0))
                                        .font(k.ty.ui_medium)
                                        .color(k.c.text_base)
                                        .min_w(44.0),
                                );
                            let early_ctrl = row()
                                .gap(8.0)
                                .center_y()
                                .child(
                                    Slider::new("room-early", rc.early_level * 100.0)
                                        .range(0.0..=150.0)
                                        .step(5.0)
                                        .width(150.0)
                                        .on_change(|s: &mut AppState, v: f32, committed: bool| {
                                            let mut c = s.config.room_controls();
                                            c.early_level = v * 0.01;
                                            s.set_room_controls(c, committed);
                                        })
                                        .build(k),
                                )
                                .child(
                                    text(format!("{:.0}%", rc.early_level * 100.0))
                                        .font(k.ty.ui_medium)
                                        .color(k.c.text_base)
                                        .min_w(44.0),
                                );
                            let predelay_ctrl = row()
                                .gap(8.0)
                                .center_y()
                                .child(
                                    Slider::new("room-predelay", rc.pre_delay_ms)
                                        .range(0.0..=80.0)
                                        .step(2.0)
                                        .width(150.0)
                                        .on_change(|s: &mut AppState, v: f32, committed: bool| {
                                            let mut c = s.config.room_controls();
                                            c.pre_delay_ms = v;
                                            s.set_room_controls(c, committed);
                                        })
                                        .build(k),
                                )
                                .child(
                                    text(format!("{:.0} ms", rc.pre_delay_ms))
                                        .font(k.ty.ui_medium)
                                        .color(k.c.text_base)
                                        .min_w(48.0),
                                );
                            rows.push(r_of(
                                k,
                                "Reverb length",
                                decay_ctrl,
                                "reverb decay time rt60 length",
                            ));
                            rows.push(r_of(
                                k,
                                "Room warmth",
                                warmth_ctrl,
                                "reverb damping warmth brightness stone wood",
                            ));
                            rows.push(r_of(
                                k,
                                "Early reflections",
                                early_ctrl,
                                "early reflections clarity presence",
                            ));
                            rows.push(r_of(
                                k,
                                "Pre-delay",
                                predelay_ctrl,
                                "reverb pre-delay clarity speech attack",
                            ));
                        }
                    }
                    rows
                },
            ),
        ],
        advanced: {
            let eq = s.config.master_eq();
            let eq_low_ctrl = row()
                .gap(8.0)
                .center_y()
                .child(
                    Slider::new("eq-low", eq.low_db)
                        .range(-9.0..=9.0)
                        .step(0.5)
                        .width(150.0)
                        .on_change(|s: &mut AppState, v: f32, committed: bool| {
                            let mut e = s.config.master_eq();
                            e.low_db = v;
                            s.set_master_eq(e, committed);
                        })
                        .build(k),
                )
                .child(
                    text(format!("{:+.1} dB", eq.low_db))
                        .font(k.ty.ui_medium)
                        .color(k.c.text_base)
                        .min_w(52.0),
                );
            let eq_mid_ctrl = row()
                .gap(8.0)
                .center_y()
                .child(
                    Slider::new("eq-mid", eq.mid_db)
                        .range(-9.0..=9.0)
                        .step(0.5)
                        .width(150.0)
                        .on_change(|s: &mut AppState, v: f32, committed: bool| {
                            let mut e = s.config.master_eq();
                            e.mid_db = v;
                            s.set_master_eq(e, committed);
                        })
                        .build(k),
                )
                .child(
                    text(format!("{:+.1} dB", eq.mid_db))
                        .font(k.ty.ui_medium)
                        .color(k.c.text_base)
                        .min_w(52.0),
                );
            let eq_high_ctrl = row()
                .gap(8.0)
                .center_y()
                .child(
                    Slider::new("eq-high", eq.high_db)
                        .range(-9.0..=9.0)
                        .step(0.5)
                        .width(150.0)
                        .on_change(|s: &mut AppState, v: f32, committed: bool| {
                            let mut e = s.config.master_eq();
                            e.high_db = v;
                            s.set_master_eq(e, committed);
                        })
                        .build(k),
                )
                .child(
                    text(format!("{:+.1} dB", eq.high_db))
                        .font(k.ty.ui_medium)
                        .color(k.c.text_base)
                        .min_w(52.0),
                );

            let rel_scale = s.config.release_tail_scale;
            let rel_scale_ctrl = row()
                .gap(8.0)
                .center_y()
                .child(
                    Slider::new("room-rel-scale", rel_scale * 100.0)
                        .range(15.0..=100.0)
                        .step(5.0)
                        .width(150.0)
                        .on_change(|s: &mut AppState, v: f32, committed: bool| {
                            s.set_release_tail_scale(v * 0.01, committed)
                        })
                        .build(k),
                )
                .child(
                    text(if rel_scale >= 0.99 {
                        "Full".to_owned()
                    } else {
                        format!("{:.0}%", rel_scale * 100.0)
                    })
                    .font(k.ty.ui_medium)
                    .color(k.c.text_base)
                    .min_w(48.0),
                );

            let width = s.config.stereo_width;
            let width_ctrl = row()
                .gap(8.0)
                .center_y()
                .child(
                    Slider::new("room-stereo-width", width * 100.0)
                        .range(0.0..=150.0)
                        .step(5.0)
                        .width(150.0)
                        .on_change(|s: &mut AppState, v: f32, committed: bool| {
                            s.set_stereo_width(v * 0.01, committed)
                        })
                        .build(k),
                )
                .child(
                    text(format!("{:.0}%", width * 100.0))
                        .font(k.ty.ui_medium)
                        .color(k.c.text_base)
                        .min_w(48.0),
                );

            let temp_c = s.config.temperature_delta_c;
            let temp_c_ctrl = row()
                .gap(8.0)
                .center_y()
                .child(
                    Slider::new("room-temp-c", temp_c)
                        .range(-5.0..=5.0)
                        .step(0.5)
                        .width(150.0)
                        .on_change(|s: &mut AppState, v: f32, committed: bool| {
                            s.set_temperature_delta_c(v, committed)
                        })
                        .build(k),
                )
                .child(
                    text(if temp_c.abs() < 0.05 {
                        "Reference".to_owned()
                    } else {
                        format!("{:+.1} °C", temp_c)
                    })
                    .font(k.ty.ui_medium)
                    .color(k.c.text_base)
                    .min_w(64.0),
                );

            vec![
                Group::new(
                    "Room & speaker EQ",
                    vec![
                        r_of(k, "Pedal bass (85 Hz)", eq_low_ctrl, "eq bass low 16 32 pedal"),
                        r_of(k, "Chorus presence (900 Hz)", eq_mid_ctrl, "eq mid presence"),
                        r_of(k, "Brilliance (4.2 kHz)", eq_high_ctrl, "eq high treble brilliance"),
                        r_sub(
                            k,
                            "Recorded release length",
                            "Shorten built-in sample tails (dry out wet sets before adding a custom church or IR).",
                            rel_scale_ctrl,
                            "release tail length dry out wet reverb shortening",
                        ),
                        r_sub(
                            k,
                            "Stereo width",
                            "Adjust soundstage width (narrower for headphones, wider for speakers).",
                            width_ctrl,
                            "stereo width mid side headphones crossfeed",
                        ),
                        r_sub(
                            k,
                            "Church temperature drift",
                            "Models real flue (+3 c/°C) vs. reed (+0.3 c/°C) thermal pitch drift.",
                            temp_c_ctrl,
                            "temperature celsius winter summer drift flue reed pitch",
                        ),
                    ],
                ),
                Group::new(
                    "Custom room recording",
                    vec![r_sub(
                        k,
                        "Room impulse response (WAV)",
                        "Use your own stereo church recording for room reverb (loads instantly).",
                        ir_ctrl,
                        "ir srir convolution wav impulse response church reverb",
                    )],
                ),
            ]
        },
    }
}

fn general_page(s: &AppState, k: &Kit, _layer: &mut Vec<El>) -> Page {
    let auto_load = s.config.auto_load_last_organ;
    let auto_ctrl = Switch::new(auto_load)
        .label("Open last organ on startup")
        .hide_label()
        .on_toggle(move |s: &mut AppState| s.set_auto_load_last_organ(!auto_load))
        .build(k);

    let mut folder_rows: Vec<RowItem> = s
        .config
        .organ_search_dirs
        .iter()
        .enumerate()
        .map(|(idx, dir)| {
            let is_default = *dir == s.xdg.organs_dir();
            let shown = style::shorten_home(dir);
            let ctrl = row()
                .gap(6.0)
                .center_y()
                .children(is_default.then(|| style::badge(k, "Default", k.c.text_muted)))
                .children((!is_default).then(|| {
                    IconButton::new(&icons::TRASH)
                        .control_size(ControlSize::Small)
                        .variant(IconButtonVariant::GhostMuted)
                        .help("Remove folder")
                        .on_press(move |s: &mut AppState| s.remove_search_dir(idx))
                        .build(k)
                }));
            r_of(k, &shown, ctrl, "organ folder path hauptwerk library directory")
        })
        .collect();

    folder_rows.push(r_of(
        k,
        "Manage folders",
        row()
            .gap(8.0)
            .child(
                Button::new("Rescan")
                    .variant(ButtonVariant::Ghost)
                    .on_press(|s: &mut AppState| s.rescan_library())
                    .build(k),
            )
            .child(
                Button::new("Add folder…")
                    .variant(ButtonVariant::Outline)
                    .on_press(|s: &mut AppState, tx: &mut Tx| views::pick_organ_folder_dialog(s, tx))
                    .build(k),
            ),
        "add folder scan library",
    ));

    Page {
        notices: Vec::new(),
        groups: vec![
            Group::new(
                "Startup",
                vec![r_sub(
                    k,
                    "Open last organ automatically",
                    "Reload the organ you played last time when Schwellwerk opens.",
                    auto_ctrl,
                    "startup auto load last organ",
                )],
            ),
            Group::new("Organ folders", folder_rows),
        ],
        advanced: vec![Group::new(
            "Files & folders",
            vec![
                r_of(
                    k,
                    "Settings file",
                    text(style::shorten_home(&s.xdg.config_file()))
                        .font(k.ty.text_small)
                        .color(k.c.text_muted),
                    "xdg config json path",
                ),
                r_of(
                    k,
                    "Organs folder",
                    text(style::shorten_home(&s.xdg.organs_dir()))
                        .font(k.ty.text_small)
                        .color(k.c.text_muted),
                    "xdg data organs path",
                ),
                r_of(
                    k,
                    "Saved presets folder",
                    text(style::shorten_home(&s.xdg.registrations_dir()))
                        .font(k.ty.text_small)
                        .color(k.c.text_muted),
                    "presets registrations combinations path",
                ),
                r_of(
                    k,
                    "Cache folder",
                    text(style::shorten_home(&s.xdg.cache_dir))
                        .font(k.ty.text_small)
                        .color(k.c.text_muted),
                    "xdg cache path",
                ),
            ],
        )],
    }
}

fn build_page(s: &AppState, k: &Kit, layer: &mut Vec<El>, key: &str) -> Page {
    match key {
        "midi" => midi_page(s, k, layer),
        "acoustics" => acoustics_page(s, k, layer),
        "general" => general_page(s, k, layer),
        _ => audio_page(s, k, layer),
    }
}

fn groups_view(k: &Kit, groups: Vec<Group>) -> El {
    let mut c = col().w_full().gap(26.0);
    for g in groups {
        let mut block = col().w_full().gap(8.0).child(style::group(
            k,
            &g.title,
            g.rows.into_iter().map(|r| r.el).collect(),
        ));
        if let Some(hint) = g.hint {
            block = block.child(hint);
        }
        c = c.child(block);
    }
    c
}

fn search_field(s: &AppState, k: &Kit) -> El {
    row()
        .w(232.0)
        .h(32.0)
        .px(10.0)
        .gap(8.0)
        .center_y()
        .radius(8.0)
        .fill(k.c.surface_base)
        .child(style::glyph(&icons::SEARCH, 14.0, k.c.icon_muted))
        .child(
            text_input(&s.settings_filter, k.ty.ui)
                .key("settings-filter")
                .label("Search settings")
                .single_line()
                .grow(1.0)
                .placeholder("Search settings", k.c.text_faint)
                .on_edit(|s: &mut AppState| &mut s.settings_filter),
        )
}

fn navigation(s: &AppState, k: &Kit) -> El {
    let mut nav = col()
        .w(240.0)
        .gap(6.0)
        .pt(28.0)
        .child(style::page_title(k, "Settings"))
        .child(el().h(8.0))
        .child(search_field(s, k))
        .child(el().h(8.0));

    for &(key, title, _, icon) in PAGES {
        let active = s.settings_filter.text.trim().is_empty() && key == s.settings_section;
        nav = nav.child(
            row()
                .key(format!("settings-nav-{key}"))
                .role("button")
                .label(title)
                .checked(active)
                .focusable(true)
                .on_press(move |s: &mut AppState| choose_page(s, key))
                .w_full()
                .h(38.0)
                .radius(8.0)
                .px(12.0)
                .gap(12.0)
                .center_y()
                .fill(if active {
                    k.c.surface_hover
                } else {
                    Color::TRANSPARENT
                })
                .hover_fill(k.c.hover)
                .press_fill(k.c.pressed)
                .child(style::glyph(
                    icon,
                    16.0,
                    if active {
                        k.c.icon_accent
                    } else {
                        k.c.icon_muted
                    },
                ))
                .child(text(title).font(k.ty.ui_medium).color(k.c.text_base)),
        );
    }

    el().w(240.0)
        .h_full()
        .scroll(ScrollSpec::default())
        .child(nav)
}

fn narrow_tabs(s: &AppState, k: &Kit) -> El {
    let labels: Vec<&str> = PAGES.iter().map(|p| p.2).collect();
    let searching = !s.settings_filter.text.trim().is_empty();
    let selected = if searching {
        None
    } else {
        PAGES.iter().position(|p| p.0 == s.settings_section)
    };
    SegmentedControl::new(&labels, selected)
        .as_tabs()
        .fit()
        .label("Settings pages")
        .on_pick(|s: &mut AppState, i: usize, _tx: &mut Tx| {
            choose_page(s, PAGES[i].0);
        })
        .build(k)
}

fn search_results(s: &AppState, k: &Kit, layer: &mut Vec<El>, query: &str) -> El {
    let words: Vec<String> = query
        .to_lowercase()
        .split_whitespace()
        .map(String::from)
        .collect();
    let mut groups = Vec::new();
    for &(key, title, _, _) in PAGES {
        let page = build_page(s, k, layer, key);
        for (g, advanced) in page
            .groups
            .into_iter()
            .map(|g| (g, false))
            .chain(page.advanced.into_iter().map(|g| (g, true)))
        {
            let rows: Vec<RowItem> = g
                .rows
                .into_iter()
                .filter(|r| {
                    let hay = r.words.to_lowercase();
                    words.iter().all(|w| hay.contains(w.as_str()))
                })
                .collect();
            if !rows.is_empty() {
                let place = if advanced {
                    format!("{title} › Advanced › {}", g.title)
                } else {
                    format!("{title} › {}", g.title)
                };
                groups.push(Group::new(&place, rows));
            }
        }
    }
    if groups.is_empty() {
        style::dim_text(k, format!("Nothing matches “{}”.", query.trim()))
    } else {
        groups_view(k, groups)
    }
}

pub fn view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    let k = style::kit(cx.system_dark());
    let mut layer = Vec::new();
    let query = s.settings_filter.text.trim().to_owned();

    let width = cx.layout_size("settings").map_or(1000.0, |size| size[0]);
    let wide = width >= 900.0;
    let title = if query.is_empty() {
        PAGES
            .iter()
            .find(|p| p.0 == s.settings_section)
            .map_or("Settings", |p| p.1)
    } else {
        "Search results"
    };

    let mut body = col()
        .w_full()
        .max_w(720.0)
        .px(if width < 640.0 { 16.0 } else { 32.0 })
        .pt(28.0)
        .pb(48.0)
        .gap(20.0);

    body = if wide {
        body.child(style::page_title(k, title))
    } else if width >= 640.0 {
        body.child(
            row()
                .w_full()
                .center_y()
                .child(narrow_tabs(s, k))
                .child(el().grow(1.0))
                .child(search_field(s, k)),
        )
    } else {
        body.child(search_field(s, k)).child(narrow_tabs(s, k))
    };

    if !query.is_empty() {
        body = body.child(search_results(s, k, &mut layer, &query));
    } else {
        let section = s.settings_section.clone();
        let page = build_page(s, k, &mut layer, &section);
        for notice in page.notices {
            body = body.child(notice);
        }
        body = body.child(groups_view(k, page.groups));
        if !page.advanced.is_empty() {
            let open = s.settings_advanced_open.contains(&section);
            let toggle_key = section.clone();
            body = body.child(row().w_full().child(
                style::disclosure(k, "settings-advanced", "Advanced", open).on_press(
                    move |s: &mut AppState| {
                        if !s.settings_advanced_open.remove(&toggle_key) {
                            s.settings_advanced_open.insert(toggle_key.clone());
                        }
                    },
                ),
            ));
            if open {
                body = body.child(groups_view(k, page.advanced));
            }
        }
    }

    let section_key = if !wide || query.is_empty() {
        s.settings_section.as_str()
    } else {
        "search"
    };

    let content = row()
        .w_full()
        .max_w(if wide { 1000.0 } else { 720.0 })
        .h_full()
        .pl(if wide { 16.0 } else { 0.0 })
        .gap(8.0)
        .children(wide.then(|| navigation(s, k)))
        .child(
            el().key(format!("settings-content-{section_key}"))
                .grow(1.0)
                .min_w(0.0)
                .h_full()
                .scroll(ScrollSpec::default())
                .child(body),
        );

    rune_kit::root(
        col()
            .key("settings")
            .items_center()
            .w_full()
            .h_full()
            .fill(k.c.bg_base)
            .child(content),
        layer,
    )
}
