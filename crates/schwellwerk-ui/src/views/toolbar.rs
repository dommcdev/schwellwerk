//! Quiet, GNOME-HIG / macOS-style top toolbar:
//! Left: Menu, active organ title, and primary musical tabs (Organs, Console, Stops).
//! Center: Volume with live stereo meters, musical Transpose stepper, and Tuning readout.
//! Right: Sound & Keyboard status lights (click to configure), calm Silence button, Settings.

use crate::icons;
use crate::state::AppState;
use crate::style;
use crate::views;
use crate::workspace::Tab;
use rune::{Color, El, Tx, col, el, row, text};
use rune_kit::{
    Button, ButtonVariant, ControlSize, IconButton, IconButtonVariant, Kit, Menu, MenuItem, Slider,
};

fn close_menus(s: &mut AppState) {
    s.menu_open = None;
}

fn menu_item(
    label: &str,
    glyph: &'static rune::Icon,
    f: impl Fn(&mut AppState, &mut Tx) + 'static,
) -> MenuItem {
    MenuItem::new(label.to_owned())
        .icon(glyph)
        .on_select_tx(move |s: &mut AppState, tx: &mut Tx| {
            close_menus(s);
            f(s, tx);
        })
}

fn app_menu(s: &AppState, k: &Kit, layer: &mut Vec<El>) -> El {
    let has_organ = s.organ.is_some();
    let trigger = IconButton::new(&icons::MENU)
        .variant(IconButtonVariant::GhostMuted)
        .help("Menu")
        .on_press(|s: &mut AppState| {
            s.menu_open = if s.menu_open == Some("app") {
                None
            } else {
                Some("app")
            };
        })
        .build(k)
        .key("app-menu");

    let mut menu = Menu::new("app-menu-list")
        .trigger(trigger)
        .open(s.menu_open == Some("app"))
        .min_width(230.0)
        .on_close(close_menus)
        .item(
            menu_item("Open organ…", &icons::FOLDER_OPEN, |s, tx| {
                views::open_organ_dialog(s, tx)
            })
            .shortcut("Ctrl+O"),
        )
        .item(
            menu_item("Organ library", &icons::LIBRARY, |s, tx| {
                s.open_tab(Tab::Library, tx)
            })
            .shortcut("Ctrl+L"),
        )
        .item(menu_item("Add organ folder…", &icons::PLUS, |s, tx| {
            views::pick_organ_folder_dialog(s, tx)
        }))
        .separator();

    if has_organ {
        menu = menu
            .item(menu_item("Console", &icons::CONSOLE, |s, tx| {
                s.open_tab(Tab::Console, tx)
            }))
            .item(menu_item("Stops", &icons::STOPS, |s, tx| {
                s.open_tab(Tab::Stops, tx)
            }))
            .separator()
            .item(menu_item("Reload organ", &icons::REFRESH, |s, _| {
                s.reload_organ()
            }))
            .item(menu_item("Close organ", &icons::CLOSE, |s, _| {
                s.close_organ()
            }))
            .separator();
    }

    menu.item(
        menu_item("Settings", &icons::SETTINGS, |s, tx| {
            s.open_settings("audio", tx)
        })
        .shortcut("Ctrl+,"),
    )
    .item(menu_item("Diagnostics", &icons::LOG, |s, tx| {
        s.open_tab(Tab::Diagnostics, tx)
    }))
    .build(k, layer)
}

fn quick_tab_btn(
    s: &AppState,
    k: &Kit,
    tab: Tab,
    label: &str,
    glyph: &'static rune::Icon,
    disabled: bool,
) -> El {
    let active = s.ws.visible_tabs().contains(&tab);
    let tab_open = tab.clone();
    row()
        .key(format!("tb-tab-{}", tab.key()))
        .h(28.0)
        .px(8.0)
        .gap(6.0)
        .center_y()
        .radius(6.0)
        .fill(if active {
            k.c.surface_hover
        } else {
            Color::TRANSPARENT
        })
        .hover_fill(if disabled { Color::TRANSPARENT } else { k.c.hover })
        .role("button")
        .focusable(!disabled)
        .on_press(move |s: &mut AppState, tx: &mut Tx| {
            if !disabled {
                s.open_tab(tab_open.clone(), tx);
            }
        })
        .child(style::glyph(
            glyph,
            14.0,
            if disabled {
                k.c.icon_faint
            } else if active {
                k.c.icon_accent
            } else {
                k.c.icon_muted
            },
        ))
        .child(
            text(label.to_owned())
                .font(if active { k.ty.ui_medium } else { k.ty.ui })
                .color(if disabled {
                    k.c.text_faint
                } else if active {
                    k.c.text_base
                } else {
                    k.c.text_muted
                }),
        )
}

pub fn view(s: &AppState, k: &Kit, layer: &mut Vec<El>) -> El {
    let has_organ = s.organ.is_some();

    let organ_title = s
        .organ
        .as_ref()
        .map(|o| o.metadata.name.clone())
        .unwrap_or_else(|| "Schwellwerk".into());

    let left = row()
        .gap(6.0)
        .center_y()
        .child(app_menu(s, k, layer))
        .child(
            text(organ_title)
                .font(k.ty.ui_medium)
                .color(k.c.text_base)
                .max_w(210.0)
                .truncate(),
        )
        .child(el().w(6.0))
        .child(quick_tab_btn(
            s,
            k,
            Tab::Library,
            "Organs",
            &icons::LIBRARY,
            false,
        ))
        .child(quick_tab_btn(
            s,
            k,
            Tab::Console,
            "Console",
            &icons::CONSOLE,
            !has_organ,
        ))
        .child(quick_tab_btn(
            s,
            k,
            Tab::Stops,
            "Stops",
            &icons::STOPS,
            !has_organ,
        ));

    let meter_bar = |key: &str, level: f32, peak: f32, clip: f32| -> El {
        let w = 64.0_f32;
        let h = 4.5_f32;
        let fill_w = (w * level.clamp(0.0, 1.0)).max(0.0);
        let peak_x = (w * peak.clamp(0.0, 1.0) - 2.0).max(0.0);
        row()
            .key(key.to_owned())
            .gap(3.0)
            .center_y()
            .child(
                el().w(w)
                    .h(h)
                    .radius(h / 2.0)
                    .fill(k.c.surface_weak)
                    .child(
                        el().absolute(0.0, 0.0)
                            .w(fill_w)
                            .h(h)
                            .radius(h / 2.0)
                            .gradient(Color::srgb(style::OK), Color::srgb(style::BAD)),
                    )
                    .children((peak > 0.02).then(|| {
                        el().absolute(peak_x, 0.0)
                            .w(2.0)
                            .h(h)
                            .radius(1.0)
                            .fill(k.c.text_base.alpha(0.75))
                    })),
            )
            .child(
                el().size(h, h)
                    .radius(h / 2.0)
                    .fill(if clip > 0.05 {
                        Color::srgb(style::BAD)
                    } else {
                        k.c.surface_weak
                    }),
            )
    };
    let meters = col()
        .gap(2.5)
        .center_y()
        .child(meter_bar("meter-l", s.meter_l, s.peak_hold_l, s.clip_hold_l))
        .child(meter_bar("meter-r", s.meter_r, s.peak_hold_r, s.clip_hold_r));

    let tr = s.transpose_semitones;
    let transpose_stepper = row()
        .key("tb-transpose")
        .gap(2.0)
        .center_y()
        .child(
            text("Transpose")
                .font(k.ty.text_xsmall)
                .color(k.c.text_muted),
        )
        .child(
            IconButton::new(&icons::MINUS)
                .control_size(ControlSize::Small)
                .variant(IconButtonVariant::GhostMuted)
                .help("Transpose down one semitone")
                .disabled(tr <= -12)
                .on_press(move |s: &mut AppState| s.set_transpose_semitones(tr - 1))
                .build(k),
        )
        .child(
            text(if tr == 0 {
                "0".into()
            } else {
                format!("{tr:+}")
            })
            .font(k.ty.ui_medium)
            .color(if tr == 0 {
                k.c.text_muted
            } else {
                k.c.text_accent
            })
            .min_w(24.0)
            .align(rune::Align::Center)
            .help("Semitones transposed (click to reset to 0)")
            .role("button")
            .on_press(|s: &mut AppState| s.set_transpose_semitones(0)),
        )
        .child(
            IconButton::new(&icons::PLUS)
                .control_size(ControlSize::Small)
                .variant(IconButtonVariant::GhostMuted)
                .help("Transpose up one semitone")
                .disabled(tr >= 12)
                .on_press(move |s: &mut AppState| s.set_transpose_semitones(tr + 1))
                .build(k),
        );

    let temp_short = s.config.temperament_enum().name();
    let center = row()
        .gap(14.0)
        .center_y()
        .child(
            row()
                .gap(6.0)
                .center_y()
                .child(style::glyph(&icons::VOLUME, 14.0, k.c.icon_muted))
                .child(
                    Slider::new("toolbar-gain", s.config.master_gain_db)
                        .range(-36.0..=6.0)
                        .step(0.5)
                        .width(88.0)
                        .on_change(|s: &mut AppState, v: f32, committed: bool| {
                            s.set_master_gain_db(v, committed)
                        })
                        .build(k),
                )
                .child(meters),
        )
        .child(transpose_stepper)
        .child(
            row()
                .key("tb-tuning-jump")
                .h(26.0)
                .px(8.0)
                .gap(6.0)
                .center_y()
                .radius(6.0)
                .hover_fill(k.c.hover)
                .role("button")
                .focusable(true)
                .help("Change tuning or room acoustics")
                .on_press(|s: &mut AppState, tx: &mut Tx| s.open_settings("acoustics", tx))
                .child(style::glyph(&icons::MUSIC, 13.0, k.c.icon_muted))
                .child(
                    text(format!("{temp_short} · {:.0} Hz", s.config.reference_a4_hz))
                        .font(k.ty.text_xsmall)
                        .color(k.c.text_muted),
                ),
        );

    let audio_ok = s.session.is_some();
    let midi_ok = !s.connected_midi.is_empty();

    let status_pill =
        |key: &str, label: &str, ok: bool, help: &str, section: &'static str| -> El {
            row()
                .key(key.to_owned())
                .h(26.0)
                .px(8.0)
                .gap(6.0)
                .center_y()
                .radius(6.0)
                .hover_fill(k.c.hover)
                .role("button")
                .focusable(true)
                .help(help.to_owned())
                .on_press(move |s: &mut AppState, tx: &mut Tx| s.open_settings(section, tx))
                .child(style::dot(
                    if ok {
                        Color::srgb(style::OK)
                    } else {
                        k.c.icon_faint
                    },
                    7.0,
                ))
                .child(
                    text(label.to_owned())
                        .font(k.ty.text_xsmall)
                        .color(k.c.text_muted),
                )
        };

    let rec_label = if s.is_recording {
        let secs = s.recorded_secs as u64;
        format!("Stop {:02}:{:02}", secs / 60, secs % 60)
    } else {
        "Record".to_owned()
    };

    let right = row()
        .gap(6.0)
        .center_y()
        .child(
            Button::new(if s.midi_playing { "Stop MIDI" } else { "Play MIDI" })
                .variant(if s.midi_playing {
                    ButtonVariant::Submit
                } else {
                    ButtonVariant::Ghost
                })
                .control_size(ControlSize::Small)
                .disabled(!has_organ)
                .on_press(|s: &mut AppState, tx: &mut Tx| {
                    if s.midi_playing {
                        s.stop_midi_playback();
                    } else {
                        super::pick_midi_file_dialog(s, tx);
                    }
                })
                .build(k)
                .key("tb-midi-play")
                .help("Play a Standard MIDI File (.mid) through the loaded organ"),
        )
        .child(
            Button::new(rec_label)
                .variant(if s.is_recording {
                    ButtonVariant::Submit
                } else {
                    ButtonVariant::Ghost
                })
                .control_size(ControlSize::Small)
                .disabled(!has_organ)
                .on_press(|s: &mut AppState| s.toggle_recording())
                .build(k)
                .key("tb-record")
                .help("Record live 24-bit stereo WAV audio"),
        )
        .child(status_pill(
            "tb-audio-status",
            "Sound",
            audio_ok,
            if audio_ok {
                "Sound is active — open Audio settings"
            } else {
                "Open Audio settings"
            },
            "audio",
        ))
        .child(status_pill(
            "tb-midi-status",
            if midi_ok { "Keyboard" } else { "No keyboard" },
            midi_ok,
            "Configure keyboards and expression pedals",
            "midi",
        ))
        .child(
            Button::new("Silence")
                .variant(ButtonVariant::Outline)
                .control_size(ControlSize::Small)
                .disabled(!has_organ)
                .on_press(|s: &mut AppState| s.panic_all_notes_off())
                .build(k)
                .key("tb-silence")
                .help("Stop all sounding notes (Space)"),
        )
        .child(
            IconButton::new(&icons::SETTINGS)
                .variant(IconButtonVariant::GhostMuted)
                .help("Settings (Ctrl+,)")
                .on_press(|s: &mut AppState, tx: &mut Tx| s.open_settings("audio", tx))
                .build(k)
                .key("tb-settings"),
        );

    row()
        .key("toolbar")
        .w_full()
        .h(44.0)
        .px(10.0)
        .gap(12.0)
        .center_y()
        .fill(k.c.bg_deep)
        .border_sides([0.0, 0.0, 1.0, 0.0], k.c.border_weak)
        .child(left)
        .child(el().grow(1.0))
        .child(center)
        .child(el().grow(1.0))
        .child(right)
}
