//! Top toolbar — strict state separation, icon-backed status popovers, and zero idle clutter.
//!
//! - **No organ open:** App menu + wordmark on left; Audio, Keyboard, and Settings on right.
//!   Zero disabled organ controls (no Play MIDI, Record, Panic, Volume, Transpose, or meters).
//! - **Organ open:** App menu + Organ switcher + Console/Stops switch on left; width-responsive
//!   Volume + meters (and Transpose when wide or non-zero) in center; live Recording/MIDI pill
//!   only while active + Audio & Keyboard popovers + icon-only Panic + Settings on right.

use crate::icons;
use crate::names;
use crate::state::AppState;
use crate::style;
use crate::views::{open_organ_dialog, pick_midi_file_dialog, pick_organ_folder_dialog};
use crate::workspace::Tab;
use rune::{Color, Cx, El, Tx, col, el, row, text};
use rune_kit::{
    Button, ButtonVariant, ControlSize, IconButton, IconButtonVariant, Kit, Menu, MenuItem,
    Placement, Popover, Slider, Switch,
};

fn close_menu(s: &mut AppState) {
    s.menu_open = None;
}

fn toggle_menu(s: &mut AppState, which: &'static str) {
    if s.menu_open == Some(which) {
        s.menu_open = None;
    } else {
        if which == "audio" || which == "keyboard" {
            s.refresh_devices();
        }
        s.menu_open = Some(which);
    }
}

fn build_app_menu(s: &AppState, trigger: El, k: &Kit, layer: &mut Vec<El>) -> El {
    let has_organ = s.organ.is_some();
    let mut m = Menu::new("app-menu")
        .trigger(trigger)
        .open(s.menu_open == Some("app"))
        .placement(Placement::BottomStart)
        .on_close(close_menu)
        .item(
            MenuItem::new("Open organ…")
                .shortcut("Ctrl+O")
                .on_select_tx(|s: &mut AppState, tx: &mut Tx| {
                    s.menu_open = None;
                    open_organ_dialog(s, tx);
                }),
        )
        .item(MenuItem::new("Add folder…").on_select_tx(|s: &mut AppState, tx: &mut Tx| {
            s.menu_open = None;
            pick_organ_folder_dialog(s, tx);
        }));

    if has_organ {
        m = m
            .separator()
            .item(MenuItem::new("Reload organ").on_select(|s: &mut AppState| {
                s.menu_open = None;
                s.reload_organ();
            }))
            .item(MenuItem::new("Close organ").on_select(|s: &mut AppState| {
                s.menu_open = None;
                s.close_organ();
            }))
            .separator();
        if s.midi_playing {
            m = m.item(MenuItem::new("Stop MIDI playback").on_select(|s: &mut AppState| {
                s.menu_open = None;
                s.stop_midi_playback();
            }));
        } else {
            m = m.item(MenuItem::new("Play MIDI file…").on_select_tx(
                |s: &mut AppState, tx: &mut Tx| {
                    s.menu_open = None;
                    pick_midi_file_dialog(s, tx);
                },
            ));
        }
        m = m.item(
            MenuItem::new(if s.is_recording {
                "Stop recording"
            } else {
                "Record audio"
            })
            .on_select(|s: &mut AppState| {
                s.menu_open = None;
                s.toggle_recording();
            }),
        );
    }

    m.separator()
        .item(
            MenuItem::new("Settings…")
                .shortcut("Ctrl+,")
                .on_select_tx(|s: &mut AppState, tx: &mut Tx| {
                    s.menu_open = None;
                    s.open_settings_last(tx);
                }),
        )
        .item(MenuItem::new("Diagnostics").on_select_tx(|s: &mut AppState, tx: &mut Tx| {
            s.menu_open = None;
            s.open_tab(Tab::Diagnostics, tx);
        }))
        .separator()
        .item(MenuItem::new("Quit").on_select_tx(|s: &mut AppState, tx: &mut Tx| {
            s.session = None;
            tx.quit();
        }))
        .build(k, layer)
}

fn build_organ_switcher(s: &AppState, trigger: El, k: &Kit, layer: &mut Vec<El>) -> El {
    let mut m = Menu::new("organ-switcher")
        .trigger(trigger)
        .open(s.menu_open == Some("organs"))
        .placement(Placement::BottomStart)
        .on_close(close_menu);

    let mut had_entries = false;
    for entry in s.config.library.iter().take(10) {
        had_entries = true;
        let is_current = s.organ_path.as_ref() == Some(&entry.path);
        let path = entry.path.clone();
        let label = if is_current {
            format!("{} (open)", entry.name)
        } else {
            entry.name.clone()
        };
        let mut item = MenuItem::new(label).disabled(is_current);
        if !is_current {
            item = item.on_select(move |s: &mut AppState| {
                s.menu_open = None;
                s.start_load_organ(path.clone());
            });
        }
        m = m.item(item);
    }
    if had_entries {
        m = m.separator();
    }
    m.item(MenuItem::new("All organs").on_select_tx(|s: &mut AppState, tx: &mut Tx| {
        s.menu_open = None;
        s.open_tab(Tab::Library, tx);
    }))
    .item(MenuItem::new("Open organ…").on_select_tx(|s: &mut AppState, tx: &mut Tx| {
        s.menu_open = None;
        open_organ_dialog(s, tx);
    }))
    .build(k, layer)
}

fn stereo_meter_bar(k: &Kit, level: f32, peak: f32, clip: f32) -> El {
    const W: f32 = 44.0;
    let fill_w = (level.clamp(0.0, 1.0) * W).round();
    let fill_color = if clip > 0.1 {
        Color::srgb(style::BAD)
    } else if level > 0.85 {
        k.c.text_accent
    } else {
        Color::srgb(style::OK)
    };
    let peak_x = (peak.clamp(0.0, 1.0) * (W - 2.0)).round();

    el().w(W)
        .h(3.5)
        .radius(2.0)
        .fill(k.c.surface_hover)
        .child(
            el().absolute(0.0, 0.0)
                .w(fill_w)
                .h(3.5)
                .radius(2.0)
                .fill(fill_color),
        )
        .children((peak > 0.04).then(|| {
            el().absolute(peak_x, 0.0)
                .w(2.0)
                .h(3.5)
                .radius(1.0)
                .fill(if clip > 0.1 {
                    Color::srgb(style::BAD)
                } else {
                    k.c.text_base.alpha(0.75)
                })
        }))
}

fn audio_popover_body(s: &AppState, k: &Kit) -> El {
    let mut device_list = col()
        .key("pop-audio-dev-list")
        .w_full()
        .max_h(196.0)
        .min_h(0.0)
        .gap(2.0)
        .scroll(rune::ScrollSpec::default());
    let mut choices: Vec<(Option<String>, String)> = vec![(None, "System default".into())];
    for raw in &s.audio_devices {
        if !names::is_user_facing_audio_device(raw) {
            continue;
        }
        let friendly = names::audio_friendly(raw);
        if !choices.iter().any(|(_, f)| f.eq_ignore_ascii_case(&friendly)) {
            choices.push((Some(raw.clone()), friendly));
        }
    }

    for (idx, (raw_opt, friendly)) in choices.into_iter().enumerate() {
        let selected = s.config.audio_device == raw_opt;
        let raw_click = raw_opt.clone();
        device_list = device_list.child(
            row()
                .key(format!("pop-audio-dev-{idx}"))
                .w_full()
                .h(30.0)
                .px(8.0)
                .gap(8.0)
                .center_y()
                .radius(6.0)
                .fill(if selected {
                    k.c.text_accent.alpha(0.14)
                } else {
                    Color::TRANSPARENT
                })
                .hover_fill(if selected {
                    k.c.text_accent.alpha(0.18)
                } else {
                    k.c.hover
                })
                .role("menuitemradio")
                .a11y_selected(selected)
                .focusable(true)
                .on_press(move |s: &mut AppState| {
                    s.set_audio_device(raw_click.clone());
                })
                .child(style::dot(
                    if selected {
                        k.c.text_accent
                    } else {
                        Color::TRANSPARENT
                    },
                    6.0,
                ))
                .child(
                    text(friendly)
                        .font(if selected { k.ty.ui_medium } else { k.ty.ui })
                        .color(if selected { k.c.text_base } else { k.c.text_muted })
                        .grow(1.0)
                        .truncate(),
                ),
        );
    }

    let speed_choices: [(&str, u32); 3] = [("Fast", 128), ("Balanced", 256), ("Safe", 512)];
    let mut speed_row = row().w_full().gap(4.0);
    for (label, frames) in speed_choices {
        let active = (frames == 128 && s.config.buffer_frames <= 128)
            || (frames == 256 && s.config.buffer_frames > 128 && s.config.buffer_frames <= 256)
            || (frames == 512 && s.config.buffer_frames > 256);
        speed_row = speed_row.child(
            row()
                .key(format!("pop-speed-{frames}"))
                .grow(1.0)
                .h(28.0)
                .center()
                .radius(6.0)
                .fill(if active {
                    k.c.text_accent.alpha(0.16)
                } else {
                    k.c.surface_base
                })
                .border(
                    1.0,
                    if active {
                        k.c.text_accent.alpha(0.6)
                    } else {
                        k.c.border_weak
                    },
                )
                .hover_fill(k.c.hover)
                .role("radio")
                .a11y_selected(active)
                .focusable(true)
                .on_press(move |s: &mut AppState| s.set_buffer_frames(frames))
                .child(
                    text(label)
                        .font(if active { k.ty.text_small_medium } else { k.ty.text_small })
                        .color(if active { k.c.text_accent } else { k.c.text_muted }),
                ),
        );
    }

    let mut body = col()
        .w(268.0)
        .px(4.0)
        .py(4.0)
        .gap(12.0)
        .child(
            col()
                .gap(4.0)
                .child(
                    text("Output")
                        .font(k.ty.text_xsmall_medium)
                        .color(k.c.text_muted),
                )
                .child(device_list),
        )
        .child(
            col()
                .gap(6.0)
                .child(
                    text("Response speed")
                        .font(k.ty.text_xsmall_medium)
                        .color(k.c.text_muted),
                )
                .child(speed_row),
        );

    if s.organ.is_some() {
        let vol_pct = ((s.config.master_gain_db + 24.0) / 36.0 * 100.0).clamp(0.0, 100.0);
        body = body.child(
            col()
                .gap(4.0)
                .child(
                    row()
                        .w_full()
                        .center_y()
                        .child(
                            text("Volume")
                                .font(k.ty.text_xsmall_medium)
                                .color(k.c.text_muted)
                                .grow(1.0),
                        )
                        .child(
                            text(format!("{}%", vol_pct.round() as i32))
                                .font(k.ty.text_xsmall)
                                .color(k.c.text_muted),
                        ),
                )
                .child(
                    Slider::new("pop-master-vol", s.config.master_gain_db)
                        .range(-24.0..=12.0)
                        .step(0.5)
                        .width(244.0)
                        .on_change(|s: &mut AppState, v, committed| {
                            s.set_master_gain_db(v, committed)
                        })
                        .build(k),
                ),
        );
    }

    body.child(
        el().w_full()
            .h(1.0)
            .fill(k.c.border_weak),
    )
    .child(
        row()
            .key("pop-open-audio-settings")
            .w_full()
            .h(30.0)
            .px(8.0)
            .center_y()
            .radius(6.0)
            .hover_fill(k.c.hover)
            .role("menuitem")
            .focusable(true)
            .on_press(|s: &mut AppState, tx: &mut Tx| {
                s.menu_open = None;
                s.open_settings("audio", tx);
            })
            .child(
                text("Audio settings…")
                    .font(k.ty.ui)
                    .color(k.c.text_base),
            ),
    )
}

fn keyboard_popover_body(s: &AppState, k: &Kit) -> El {
    let real_ports: Vec<&String> = s
        .midi_ports
        .iter()
        .filter(|p| !names::is_virtual_midi(p))
        .collect();

    let mut list = col().w_full().gap(4.0);
    if real_ports.is_empty() {
        list = list.child(
            text("No MIDI keyboard detected.")
                .font(k.ty.text_small)
                .color(k.c.text_muted)
                .py(6.0),
        );
    } else {
        for (idx, port) in real_ports.iter().enumerate() {
            let connected = s.connected_midi.iter().any(|c| c == *port)
                || (s.session.is_none() && s.config.midi_ports.iter().any(|c| c == *port));
            let lit = s.is_midi_port_lit(port);
            let p_toggle = (*port).clone();
            list = list.child(
                row()
                    .key(format!("pop-midi-port-{idx}"))
                    .w_full()
                    .min_h(34.0)
                    .px(6.0)
                    .gap(8.0)
                    .center_y()
                    .child(style::dot(
                        if lit {
                            k.c.text_accent
                        } else if connected {
                            Color::srgb(style::OK)
                        } else {
                            k.c.border_strong
                        },
                        7.0,
                    ))
                    .child(
                        text(names::midi_short(port))
                            .font(k.ty.ui)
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

    col()
        .w(268.0)
        .px(4.0)
        .py(4.0)
        .gap(10.0)
        .child(
            row()
                .w_full()
                .center_y()
                .child(
                    text("Keyboards")
                        .font(k.ty.text_xsmall_medium)
                        .color(k.c.text_muted)
                        .grow(1.0),
                )
                .child(
                    Button::new("Refresh")
                        .variant(ButtonVariant::Ghost)
                        .control_size(ControlSize::Small)
                        .on_press(|s: &mut AppState| s.refresh_devices())
                        .build(k),
                ),
        )
        .child(list)
        .child(el().w_full().h(1.0).fill(k.c.border_weak))
        .child(
            row()
                .key("pop-open-midi-settings")
                .w_full()
                .h(30.0)
                .px(8.0)
                .center_y()
                .radius(6.0)
                .hover_fill(k.c.hover)
                .role("menuitem")
                .focusable(true)
                .on_press(|s: &mut AppState, tx: &mut Tx| {
                    s.menu_open = None;
                    s.open_settings("midi", tx);
                })
                .child(
                    text("Keyboard settings…")
                        .font(k.ty.ui)
                        .color(k.c.text_base),
                ),
        )
}

pub fn view(s: &AppState, cx: &mut Cx<AppState>, k: &Kit, layer: &mut Vec<El>) -> El {
    let has_organ = s.organ.is_some();
    let visible = s.ws.visible_tabs();
    let bar_width = cx.layout_size("toolbar").map(|z| z[0]).unwrap_or(1280.0);

    // 1. Left cluster: App menu + Wordmark (idle) OR Organ switcher + Console/Stops switch (organ open)
    let menu_trigger = IconButton::new(&icons::MENU)
        .variant(IconButtonVariant::GhostMuted)
        .help("Menu")
        .on_press(|s: &mut AppState| toggle_menu(s, "app"))
        .build(k);
    let menu_btn = build_app_menu(s, menu_trigger, k, layer);

    let mut left = row().gap(8.0).center_y().shrink().child(menu_btn);

    if let Some(organ) = &s.organ {
        let organ_trigger = row()
            .key("organ-switcher-btn")
            .h(30.0)
            .px(10.0)
            .gap(6.0)
            .center_y()
            .radius(6.0)
            .hover_fill(k.c.hover)
            .press_fill(k.c.pressed)
            .role("button")
            .focusable(true)
            .help("Switch organ")
            .on_press(|s: &mut AppState| toggle_menu(s, "organs"))
            .child(
                text(organ.metadata.name.clone())
                    .font(k.ty.body_medium)
                    .color(k.c.text_base)
                    .max_w(220.0)
                    .truncate(),
            )
            .child(style::glyph(&icons::CHEVRON_DOWN, 14.0, k.c.icon_muted));

        let organ_switcher = build_organ_switcher(s, organ_trigger, k, layer);

        left = left.child(organ_switcher);

        // Compact segmented view switcher (Console | Stops) when an organ is open
        let nav_seg = |key: &str, label: &str, tab: Tab| {
            let active = visible.contains(&tab);
            row()
                .key(key.to_owned())
                .h(26.0)
                .px(10.0)
                .center_y()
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
                .role("tab")
                .a11y_selected(active)
                .focusable(true)
                .on_press(move |s: &mut AppState, tx: &mut Tx| s.open_tab(tab.clone(), tx))
                .child(
                    text(label.to_owned())
                        .font(if active { k.ty.ui_medium } else { k.ty.ui })
                        .color(if active { k.c.text_base } else { k.c.text_muted }),
                )
        };
        left = left.child(
            row()
                .px(2.0)
                .py(2.0)
                .gap(2.0)
                .center_y()
                .radius(8.0)
                .fill(k.c.surface_base)
                .child(nav_seg("nav-console", "Console", Tab::Console))
                .child(nav_seg("nav-stops", "Stops", Tab::Stops)),
        );
    } else {
        left = left.child(
            text("Schwellwerk")
                .font(k.ty.body_medium)
                .color(k.c.text_base),
        );
    }

    // 2. Center cluster — ONLY present when an organ is open, adapting cleanly to window width
    let mut center = row().gap(16.0).center_y();
    if has_organ && bar_width >= 900.0 {
        let vol_group = row()
            .gap(8.0)
            .center_y()
            .child(style::glyph(&icons::VOLUME, 15.0, k.c.icon_muted))
            .child(
                Slider::new("toolbar-volume", s.config.master_gain_db)
                    .range(-24.0..=12.0)
                    .step(0.5)
                    .width(86.0)
                    .on_change(|s: &mut AppState, v, committed| s.set_master_gain_db(v, committed))
                    .build(k),
            )
            .child(
                col()
                    .gap(2.5)
                    .center_y()
                    .child(stereo_meter_bar(k, s.meter_l, s.peak_hold_l, s.clip_hold_l))
                    .child(stereo_meter_bar(k, s.meter_r, s.peak_hold_r, s.clip_hold_r)),
            );
        center = center.child(vol_group);

        if bar_width >= 1120.0 || s.transpose_semitones != 0 {
            let t_label = if s.transpose_semitones == 0 {
                "0".into()
            } else {
                format!("{:+}", s.transpose_semitones)
            };
            let transpose_pill = row()
                .gap(2.0)
                .center_y()
                .px(4.0)
                .h(28.0)
                .radius(7.0)
                .fill(if s.transpose_semitones != 0 {
                    k.c.text_accent.alpha(0.14)
                } else {
                    k.c.surface_base
                })
                .child(
                    IconButton::new(&icons::MINUS)
                        .variant(IconButtonVariant::GhostMuted)
                        .help("Transpose down")
                        .on_press(|s: &mut AppState| {
                            s.set_transpose_semitones(s.transpose_semitones - 1)
                        })
                        .build(k),
                )
                .child(
                    row()
                        .key("toolbar-transpose-reset")
                        .px(5.0)
                        .h(22.0)
                        .center()
                        .radius(4.0)
                        .hover_fill(k.c.hover)
                        .role("button")
                        .focusable(true)
                        .help("Transpose in semitones. Click to reset.")
                        .on_press(|s: &mut AppState| s.set_transpose_semitones(0))
                        .child(
                            text(t_label)
                                .font(k.ty.text_small_medium)
                                .color(if s.transpose_semitones != 0 {
                                    k.c.text_accent
                                } else {
                                    k.c.text_muted
                                }),
                        ),
                )
                .child(
                    IconButton::new(&icons::PLUS)
                        .variant(IconButtonVariant::GhostMuted)
                        .help("Transpose up")
                        .on_press(|s: &mut AppState| {
                            s.set_transpose_semitones(s.transpose_semitones + 1)
                        })
                        .build(k),
                );
            center = center.child(transpose_pill);
        }
    }

    // 3. Right cluster: active Recording/MIDI pill (only when running) + Audio + Keyboard + Panic (organ open) + Settings
    let mut right = row().gap(6.0).center_y();

    if has_organ && s.midi_playing {
        right = right.child(
            row()
                .key("tb-stop-midi")
                .h(28.0)
                .px(9.0)
                .gap(6.0)
                .center_y()
                .radius(6.0)
                .fill(k.c.text_accent.alpha(0.16))
                .hover_fill(k.c.text_accent.alpha(0.24))
                .role("button")
                .focusable(true)
                .help("Stop MIDI file playback")
                .on_press(|s: &mut AppState| s.stop_midi_playback())
                .child(style::glyph(&icons::SQUARE, 12.0, k.c.text_accent))
                .child(
                    text("Stop MIDI")
                        .font(k.ty.text_small_medium)
                        .color(k.c.text_accent),
                ),
        );
    }

    if has_organ && s.is_recording {
        let mins = (s.recorded_secs as u64) / 60;
        let secs = (s.recorded_secs as u64) % 60;
        right = right.child(
            row()
                .key("tb-stop-rec")
                .h(28.0)
                .px(9.0)
                .gap(6.0)
                .center_y()
                .radius(6.0)
                .fill(Color::srgb(style::BAD).alpha(0.18))
                .hover_fill(Color::srgb(style::BAD).alpha(0.26))
                .role("button")
                .focusable(true)
                .help("Stop recording audio")
                .on_press(|s: &mut AppState| s.toggle_recording())
                .child(style::dot(Color::srgb(style::BAD), 7.0))
                .child(
                    text(format!("{mins}:{secs:02}"))
                        .font(k.ty.text_small_medium)
                        .color(Color::srgb(style::BAD)),
                ),
        );
    }

    // Audio status button + anchored popover
    let audio_active = s.session.is_some();
    let audio_has_err = s.error_message.as_ref().is_some_and(|e| {
        let l = e.to_ascii_lowercase();
        l.contains("audio")
    });
    let audio_friendly = s
        .session
        .as_ref()
        .map(|sess| names::audio_friendly(&sess.device_name))
        .unwrap_or_else(|| names::audio_friendly(s.config.audio_device.as_deref().unwrap_or("")));
    let audio_help = format!("Audio output: {audio_friendly}");
    let audio_icon = if audio_has_err {
        &icons::VOLUME_OFF
    } else {
        &icons::VOLUME
    };
    let audio_icon_color = if audio_has_err {
        Color::srgb(style::BAD)
    } else if audio_active {
        Color::srgb(style::OK)
    } else {
        k.c.icon_muted
    };

    let audio_trigger = row()
        .key("toolbar-audio-btn")
        .h(30.0)
        .px(9.0)
        .gap(6.0)
        .center_y()
        .radius(6.0)
        .fill(if s.menu_open == Some("audio") {
            k.c.surface_hover
        } else {
            Color::TRANSPARENT
        })
        .hover_fill(k.c.hover)
        .press_fill(k.c.pressed)
        .role("button")
        .focusable(true)
        .help(audio_help)
        .on_press(|s: &mut AppState| toggle_menu(s, "audio"))
        .child(style::glyph(audio_icon, 15.0, audio_icon_color))
        .child(
            text(if audio_has_err {
                "Audio unavailable"
            } else {
                "Audio"
            })
            .font(k.ty.text_small_medium)
            .color(if audio_has_err {
                Color::srgb(style::BAD)
            } else {
                k.c.text_base
            }),
        );

    let audio_pop = Popover::new("audio-popover")
        .trigger(audio_trigger)
        .open(s.menu_open == Some("audio"))
        .placement(Placement::BottomEnd)
        .child(audio_popover_body(s, k))
        .on_close(close_menu)
        .build(k, layer);
    right = right.child(audio_pop);

    // Keyboard status button + anchored popover
    let detected_kbds = if s.session.is_some() {
        names::distinct_keyboards(&s.connected_midi)
    } else {
        names::distinct_keyboards(&s.midi_ports)
    };
    let midi_lit = s
        .connected_midi
        .iter()
        .any(|p| !names::is_virtual_midi(p) && s.is_midi_port_lit(p));
    let kbd_label = match detected_kbds.len() {
        0 => "No keyboard".to_owned(),
        1 => "Keyboard".to_owned(),
        n => format!("{n} keyboards"),
    };
    let kbd_help = if detected_kbds.is_empty() {
        "No MIDI keyboard connected".to_owned()
    } else {
        format!("Keyboards: {}", detected_kbds.join(", "))
    };
    let kbd_icon_color = if midi_lit {
        k.c.text_accent
    } else if !detected_kbds.is_empty() {
        Color::srgb(style::OK)
    } else {
        k.c.icon_muted
    };

    let kbd_trigger = row()
        .key("toolbar-kbd-btn")
        .h(30.0)
        .px(9.0)
        .gap(6.0)
        .center_y()
        .radius(6.0)
        .fill(if s.menu_open == Some("keyboard") {
            k.c.surface_hover
        } else {
            Color::TRANSPARENT
        })
        .hover_fill(k.c.hover)
        .press_fill(k.c.pressed)
        .role("button")
        .focusable(true)
        .help(kbd_help)
        .on_press(|s: &mut AppState| toggle_menu(s, "keyboard"))
        .child(style::glyph(&icons::KEYBOARD, 15.0, kbd_icon_color))
        .child(
            text(kbd_label)
                .font(k.ty.text_small_medium)
                .color(if detected_kbds.is_empty() {
                    k.c.text_muted
                } else {
                    k.c.text_base
                }),
        );

    let kbd_pop = Popover::new("keyboard-popover")
        .trigger(kbd_trigger)
        .open(s.menu_open == Some("keyboard"))
        .placement(Placement::BottomEnd)
        .child(keyboard_popover_body(s, k))
        .on_close(close_menu)
        .build(k, layer);
    right = right.child(kbd_pop);

    // Icon-only emergency Panic button — ONLY when an organ is open
    if has_organ {
        right = right.child(
            IconButton::new(&icons::PANIC)
                .variant(IconButtonVariant::GhostMuted)
                .help("Stop all notes (Esc)")
                .on_press(|s: &mut AppState| s.panic_all_notes_off())
                .build(k),
        );
    }

    // Settings gear
    right = right.child(
        IconButton::new(&icons::SETTINGS)
            .variant(IconButtonVariant::GhostMuted)
            .help("Settings (Ctrl+,)")
            .on_press(|s: &mut AppState, tx: &mut Tx| s.open_settings_last(tx))
            .build(k),
    );

    row()
        .key("toolbar")
        .w_full()
        .h(48.0)
        .px(12.0)
        .gap(12.0)
        .center_y()
        .fill(k.c.bg_deep)
        .border_sides([0.0, 0.0, 1.0, 0.0], k.c.border_weak)
        .child(left)
        .child(el().grow(1.0).min_w(8.0))
        .child(center)
        .child(el().grow(1.0).min_w(8.0))
        .child(right)
}
