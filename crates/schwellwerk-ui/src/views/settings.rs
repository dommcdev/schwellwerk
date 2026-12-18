//! Program settings tab matching grandorgue-rune's clean 4-page layout:
//! - Left sidebar navigation on wide screens / segmented tabs on narrow panes
//! - Live search across all pages (including Advanced)
//! - Grouped `rows_box` settings with collapsible Advanced disclosure
//! - Every change persists immediately to `$XDG_CONFIG_HOME/schwellwerk/config.json`.

use crate::icons;
use crate::state::{AppState, MidiLearnTarget};
use crate::style;
use crate::views;
use rune::{Color, Cx, El, Icon, ScrollSpec, TextEdit, Tx, col, el, row, text, text_input};
use rune_kit::{
    Button, ButtonVariant, ControlSize, IconButton, IconButtonVariant, Kit, SegmentedControl,
    Select, SelectOption, Slider, Switch,
};
use schwellwerk_dsp::resampler::ResamplerQuality;
use schwellwerk_dsp::temperament::Temperament;

const PAGES: &[(&str, &str, &str, &Icon)] = &[
    ("audio", "Audio output", "Audio", &icons::VOLUME),
    ("midi", "MIDI keyboards", "MIDI", &icons::MIDI),
    ("acoustics", "Acoustics & tuning", "Acoustics", &icons::MUSIC),
    ("general", "General & paths", "General", &icons::SETTINGS),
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

fn r_help(k: &Kit, label: &str, help: &str, control: El, words: &str) -> RowItem {
    RowItem {
        words: format!("{label} {help} {words}"),
        el: style::row_help(k, label, help, control),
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
    let dev_state = s
        .pickers
        .get("audio-device")
        .cloned()
        .unwrap_or_default();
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
                .help("Rescan audio devices")
                .on_press(|s: &mut AppState| s.refresh_devices())
                .build(k),
        );

    let buf_choices: &[(u32, &str)] = &[
        (64, "64 (1.3 ms)"),
        (128, "128 (2.7 ms)"),
        (256, "256 (5.3 ms)"),
        (512, "512 (10.7 ms)"),
    ];
    let buf_labels: Vec<&str> = buf_choices.iter().map(|c| c.1).collect();
    let buf_selected = buf_choices
        .iter()
        .position(|(f, _)| *f == s.config.buffer_frames);
    let buf_ctrl = SegmentedControl::new(&buf_labels, buf_selected)
        .fit()
        .label("Buffer size")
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
            text(format!("{:+.1} dB", s.config.master_gain_db))
                .font(k.ty.ui_medium)
                .color(k.c.text_base)
                .min_w(56.0),
        );

    let qual_opts = vec![
        SelectOption::new("reference32", "Reference 32-tap Kaiser Sinc"),
        SelectOption::new("balanced16", "Balanced 16-tap Sinc"),
        SelectOption::new("fast_hermite", "Fast Cubic Hermite"),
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
        .width(240.0)
        .on_choose(|s: &mut AppState, id: &str, _tx: &mut Tx| {
            let q = match id {
                "balanced16" => ResamplerQuality::Balanced16,
                "fast_hermite" => ResamplerQuality::FastHermite,
                _ => ResamplerQuality::Reference32,
            };
            s.set_resampler_quality(q);
        })
        .build(k, layer);

    let latency_ms = s.config.buffer_frames as f64 / 48.0;
    let status_text = if let Some(sess) = &s.session {
        format!(
            "Active on {} · last callback {} µs ({} misses)",
            sess.device_name, s.telemetry.callback_last_us, s.telemetry.deadline_misses
        )
    } else {
        format!("Target callback latency {:.1} ms @ 48 kHz", latency_ms)
    };

    Page {
        groups: vec![
            Group::new(
                "Output",
                vec![
                    r_of(k, "Output device", dev_ctrl, "sound card speakers headphones alsa pipewire"),
                    r_sub(
                        k,
                        "Buffer size",
                        "Smaller buffers reduce playing lag; larger buffers give extra headroom.",
                        buf_ctrl,
                        "latency lag frames xrun dropouts",
                    ),
                    r_of(k, "Master volume", gain_ctrl, "gain level loudness db"),
                ],
            )
            .hint(style::hint(k, status_text)),
        ],
        advanced: vec![Group::new(
            "DSP quality",
            vec![r_help(
                k,
                "Pitch resampler",
                "Reference 32-tap Kaiser-windowed sinc provides >90 dB alias rejection for live temperament & A4 tuning changes.",
                qual_select,
                "sinc interpolation aliasing cpu quality",
            )],
        )],
    }
}

fn midi_page(s: &AppState, k: &Kit, _layer: &mut Vec<El>) -> Page {
    let mut port_rows = Vec::new();
    if s.midi_ports.is_empty() {
        port_rows.push(RowItem {
            words: "midi keyboard input ports".into(),
            el: style::row_of(
                k,
                "No MIDI input ports detected",
                Button::new("Rescan")
                    .variant(ButtonVariant::Outline)
                    .on_press(|s: &mut AppState| s.refresh_devices())
                    .build(k),
            ),
        });
    } else {
        for (i, port) in s.midi_ports.iter().enumerate() {
            let connected = s.connected_midi.iter().any(|c| c == port);
            let preferred = s.config.midi_ports.iter().any(|c| c == port);
            let lit = s.is_midi_port_lit(port);
            let port_name = port.clone();
            let ctrl = row()
                .gap(8.0)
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
                .children(connected.then(|| style::badge(k, "Connected", Color::srgb(style::OK))))
                .children(
                    (!connected && preferred)
                        .then(|| style::badge(k, "Auto-connect", k.c.text_accent)),
                )
                .child(
                    Button::new(if connected { "Connected" } else { "Connect" })
                        .variant(if connected {
                            ButtonVariant::Ghost
                        } else {
                            ButtonVariant::Outline
                        })
                        .disabled(connected)
                        .on_press(move |s: &mut AppState| s.connect_midi(Some(&port_name)))
                        .build(k)
                        .key(format!("midi-conn-{i}")),
                );
            port_rows.push(r_of(k, port, ctrl, "midi keyboard usb controller port"));
        }
    }

    let mut groups = vec![
        Group::new("MIDI input ports", port_rows).hint(style::hint(
            k,
            "Press a key on a connected keyboard to see its activity light flash. Connected ports persist in XDG config.",
        )),
    ];

    // Interactive MIDI Learn for manuals & enclosures of the loaded organ
    if let Some(organ) = &s.organ {
        let mut learn_rows = Vec::new();
        for m in &organ.manuals {
            let mid = m.id;
            let target = MidiLearnTarget::Manual(mid);
            let learning = s.midi_learn.is_some_and(|(t, _)| t == target);
            let existing = s
                .config
                .midi_manual_bindings
                .iter()
                .find(|b| b.manual_id == mid);
            let desc = if learning {
                "Press any key on this manual…".to_owned()
            } else if let Some(b) = existing {
                let dev = b.device_name.as_deref().unwrap_or("Any port");
                let ch = b
                    .channel
                    .map(|c| format!("ch {}", c + 1))
                    .unwrap_or_else(|| "omni".into());
                format!("{dev} · {ch}")
            } else {
                "Default channel mapping".to_owned()
            };
            let ctrl = row()
                .gap(6.0)
                .center_y()
                .child(
                    Button::new(if learning { "Cancel" } else { "Listen…" })
                        .variant(if learning {
                            ButtonVariant::Submit
                        } else {
                            ButtonVariant::Outline
                        })
                        .control_size(ControlSize::Small)
                        .on_press(move |s: &mut AppState| {
                            if learning {
                                s.cancel_midi_learn();
                            } else {
                                s.start_midi_learn(target);
                            }
                        })
                        .build(k)
                        .key(format!("learn-m-{mid}")),
                )
                .children(existing.is_some().then(|| {
                    Button::new("Clear")
                        .variant(ButtonVariant::Ghost)
                        .control_size(ControlSize::Small)
                        .on_press(move |s: &mut AppState| s.clear_manual_binding(mid))
                        .build(k)
                        .key(format!("clear-m-{mid}"))
                }));
            learn_rows.push(r_sub(
                k,
                &m.name,
                &desc,
                ctrl,
                "midi learn manual keyboard pedal great swell channel assign",
            ));
        }

        for enc in &organ.enclosures {
            let eid = enc.id;
            let target = MidiLearnTarget::Enclosure(eid);
            let learning = s.midi_learn.is_some_and(|(t, _)| t == target);
            let existing = s
                .config
                .midi_enclosure_bindings
                .iter()
                .find(|b| b.enclosure_id == eid);
            let desc = if learning {
                "Move your expression pedal / CC control…".to_owned()
            } else if let Some(b) = existing {
                let dev = b.device_name.as_deref().unwrap_or("Any port");
                let ch = b
                    .channel
                    .map(|c| format!("ch {}", c + 1))
                    .unwrap_or_else(|| "omni".into());
                format!("{dev} · {ch} · CC {}", b.cc)
            } else {
                "Default CC 7 / CC 11".to_owned()
            };
            let ctrl = row()
                .gap(6.0)
                .center_y()
                .child(
                    Button::new(if learning { "Cancel" } else { "Listen…" })
                        .variant(if learning {
                            ButtonVariant::Submit
                        } else {
                            ButtonVariant::Outline
                        })
                        .control_size(ControlSize::Small)
                        .on_press(move |s: &mut AppState| {
                            if learning {
                                s.cancel_midi_learn();
                            } else {
                                s.start_midi_learn(target);
                            }
                        })
                        .build(k)
                        .key(format!("learn-e-{eid}")),
                )
                .children(existing.is_some().then(|| {
                    Button::new("Clear")
                        .variant(ButtonVariant::Ghost)
                        .control_size(ControlSize::Small)
                        .on_press(move |s: &mut AppState| s.clear_enclosure_binding(eid))
                        .build(k)
                        .key(format!("clear-e-{eid}"))
                }));
            learn_rows.push(r_sub(
                k,
                &format!("{} (enclosure)", enc.name),
                &desc,
                ctrl,
                "midi learn swell expression shoe pedal cc",
            ));
        }

        if !learn_rows.is_empty() {
            groups.push(Group::new("Manual & enclosure assignments", learn_rows));
        }
    }

    let actions = row()
        .gap(8.0)
        .child(
            Button::new("Rescan")
                .variant(ButtonVariant::Outline)
                .on_press(|s: &mut AppState| s.refresh_devices())
                .build(k),
        )
        .child(
            Button::new("Disconnect all")
                .variant(ButtonVariant::Ghost)
                .disabled(s.connected_midi.is_empty() && s.config.midi_ports.is_empty())
                .on_press(|s: &mut AppState| s.disconnect_all_midi())
                .build(k),
        );

    groups.push(Group::new(
        "Connection actions",
        vec![r_of(k, "Manage MIDI connections", actions, "refresh disconnect")],
    ));

    Page {
        groups,
        advanced: vec![Group::new(
            "Default channel mapping",
            vec![r_sub(
                k,
                "Fallback MIDI channels",
                "Used when no explicit MIDI Learn assignment exists: Ch 1 → Manual I, Ch 2 → Manual II, Ch 3 → Pedal, CC 7/11 → Enclosure.",
                style::badge(k, "Fallback", k.c.text_muted),
                "channel manual pedal swell expression cc",
            )],
        )],
    }
}

fn acoustics_page(s: &AppState, k: &Kit, layer: &mut Vec<El>) -> Page {
    let wind_on = s.config.wind_enabled;
    let wind_ctrl = Switch::new(wind_on)
        .label("Coupled pneumatic wind network")
        .hide_label()
        .on_toggle(move |s: &mut AppState| s.set_wind_enabled(!wind_on))
        .build(k);

    let room_opts = vec![
        SelectOption::new("0", "Off (use sample set acoustics)"),
        SelectOption::new("1", "St. Jakobus Church, Ilmenau (FDN + ER)"),
        SelectOption::new("2", "Romantic Cathedral (long FDN + ER)"),
    ];
    let room_key = s.config.room_preset.to_string();
    let room_state = s.pickers.get("room-preset").cloned().unwrap_or_default();
    let room_select = Select::options("room-preset", &room_opts)
        .current(Some(&room_key))
        .open_state(&room_state, |s: &mut AppState| {
            s.pickers.entry("room-preset".into()).or_default()
        })
        .width(260.0)
        .on_choose(|s: &mut AppState, id: &str, _tx: &mut Tx| {
            let preset = id.parse::<u8>().unwrap_or(0);
            s.set_room_preset(preset);
        })
        .build(k, layer);

    let ir_label = s
        .config
        .custom_ir_path
        .as_ref()
        .map(|p| style::shorten_home(p))
        .unwrap_or_else(|| "None".into());
    let has_ir = s.config.custom_ir_path.is_some();
    let ir_ctrl = row()
        .gap(8.0)
        .center_y()
        .child(
            text(ir_label)
                .font(k.ty.text_small)
                .color(k.c.text_muted)
                .max_w(200.0)
                .truncate(),
        )
        .child(
            Button::new("Choose WAV…")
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
            text(format!("{:.1} Hz", s.config.reference_a4_hz))
                .font(k.ty.ui_medium)
                .color(k.c.text_base)
                .min_w(62.0),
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
            Button::new("436 Hz (Lemmer)")
                .variant(ButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut AppState| s.set_reference_a4_hz(436.0, true))
                .build(k),
        )
        .child(
            Button::new("440 Hz (Modern)")
                .variant(ButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut AppState| s.set_reference_a4_hz(440.0, true))
                .build(k),
        );

    Page {
        groups: vec![
            Group::new(
                "Tuning & temperament",
                vec![
                    r_sub(
                        k,
                        "Historical temperament",
                        "Retunes every pipe live via the 64-bit phase accumulator with no sample reload.",
                        temp_select,
                        "tuning pitch kirnberger werckmeister vallotti meantone silbermann equal",
                    ),
                    r_of(k, "Reference pitch (A4)", a4_ctrl, "pitch hz tuning baroque"),
                    r_of(k, "Quick pitch presets", quick_a4, "415 436 440 hz"),
                ],
            ),
            Group::new(
                "Wind & room acoustics",
                vec![
                    r_sub(
                        k,
                        "Coupled pneumatic wind network",
                        "Simulates bellows, trunks, chests, and pipe flow sag (validated against Koenig 2026).",
                        wind_ctrl,
                        "wind sag pressure bellows breathing physics",
                    ),
                    r_sub(
                        k,
                        "Spatial room engine",
                        "3-D image-source early reflections + 8-channel unitary Hadamard FDN.",
                        room_select,
                        "reverb room church cathedral acoustic space",
                    ),
                ],
            ),
        ],
        advanced: vec![Group::new(
            "Convolution reverb (custom SRIR)",
            vec![r_sub(
                k,
                "Custom stereo WAV impulse response",
                "Uses the zero-alloc partitioned FFT convolver when set (reload organ to apply).",
                ir_ctrl,
                "ir srir convolution wav impulse response church",
            )],
        )],
    }
}

fn general_page(s: &AppState, k: &Kit, _layer: &mut Vec<El>) -> Page {
    let auto_load = s.config.auto_load_last_organ;
    let auto_ctrl = Switch::new(auto_load)
        .label("Load last organ on startup")
        .hide_label()
        .on_toggle(move |s: &mut AppState| s.set_auto_load_last_organ(!auto_load))
        .build(k);

    let mut folder_rows: Vec<RowItem> = s
        .config
        .organ_search_dirs
        .iter()
        .enumerate()
        .map(|(idx, dir)| {
            let is_default_xdg = *dir == s.xdg.organs_dir();
            let shown = style::shorten_home(dir);
            let ctrl = row()
                .gap(6.0)
                .center_y()
                .children(is_default_xdg.then(|| style::badge(k, "XDG Default", k.c.text_accent)))
                .children((!is_default_xdg).then(|| {
                    IconButton::new(&icons::TRASH)
                        .control_size(ControlSize::Small)
                        .variant(IconButtonVariant::GhostMuted)
                        .help("Remove search folder")
                        .on_press(move |s: &mut AppState| s.remove_search_dir(idx))
                        .build(k)
                }));
            r_of(k, &shown, ctrl, "organ folder path hauptwerk library directory")
        })
        .collect();

    folder_rows.push(r_of(
        k,
        "Organ library folders",
        row()
            .gap(8.0)
            .child(
                Button::new("Rescan now")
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
        groups: vec![
            Group::new(
                "Startup",
                vec![r_sub(
                    k,
                    "Load last organ automatically",
                    "Re-opens your most recently played organ when Schwellwerk starts.",
                    auto_ctrl,
                    "startup auto load last organ",
                )],
            ),
            Group::new("Organ search folders", folder_rows),
        ],
        advanced: vec![Group::new(
            "XDG Base Directory locations",
            vec![
                r_of(
                    k,
                    "Config file ($XDG_CONFIG_HOME)",
                    text(style::shorten_home(&s.xdg.config_file()))
                        .font(k.ty.text_small)
                        .color(k.c.text_muted),
                    "xdg config json path",
                ),
                r_of(
                    k,
                    "Organs data ($XDG_DATA_HOME)",
                    text(style::shorten_home(&s.xdg.organs_dir()))
                        .font(k.ty.text_small)
                        .color(k.c.text_muted),
                    "xdg data organs path",
                ),
                r_of(
                    k,
                    "Impulse responses ($XDG_DATA_HOME)",
                    text(style::shorten_home(&s.xdg.ir_dir()))
                        .font(k.ty.text_small)
                        .color(k.c.text_muted),
                    "xdg ir impulse response path",
                ),
                r_of(
                    k,
                    "Cache ($XDG_CACHE_HOME)",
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
