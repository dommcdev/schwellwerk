//! Guided MIDI assignment sheet (GNOME HIG / paid macOS craft).
//!
//! Designed for musicians who barely know what MIDI is:
//! - Manuals present TWO prominent, unmistakable side-by-side action cards:
//!     1. "Detect keyboard" (Press any key)
//!     2. "Detect key range" (Press lowest, then highest key — for split/compact keyboards)
//! - Expression pedals present ONE prominent "Detect expression pedal" card
//!   ("Move pedal from closed to open") with live travel meter & Reverse toggle.
//! - Raw channels, CC numbers, and MIDI note numbers are tucked cleanly inside
//!   a collapsed "Edit manually" disclosure at the bottom of the sheet.

use crate::icons;
use crate::state::{
    AppState, MidiAssignSheet, MidiLearnMode, MidiLearnTarget, format_enclosure_binding,
    format_manual_binding, format_midi_note,
};
use crate::style;
use rune::{Color, El, Tx, col, el, row, text};
use rune_kit::{
    Button, ButtonVariant, Callout, ControlSize, Dialog as KitDialog, IconButton,
    IconButtonVariant, Kit, Select, SelectOption, Switch,
};
use schwellwerk_core::{EnclosureId, ManualId};
use schwellwerk_engine::{MidiEnclosureBinding, MidiManualBinding};

pub fn view(s: &AppState, k: &Kit, layer: &mut Vec<El>) {
    let Some(sheet) = &s.midi_sheet else {
        return;
    };

    let mut select_layer = Vec::new();
    let title = match sheet.target {
        MidiLearnTarget::Manual(_) => format!("Assign keyboard to {}", sheet.display_name),
        MidiLearnTarget::Enclosure(_) => format!("Assign pedal to {}", sheet.display_name),
    };

    let body = match sheet.target {
        MidiLearnTarget::Manual(mid) => manual_sheet_body(s, k, sheet, mid, &mut select_layer),
        MidiLearnTarget::Enclosure(eid) => {
            enclosure_sheet_body(s, k, sheet, eid, &mut select_layer)
        }
    };

    let footer = row()
        .w_full()
        .gap(8.0)
        .justify_end()
        .center_y()
        .child(
            Button::new("Done")
                .variant(ButtonVariant::Submit)
                .on_press(|s: &mut AppState| s.close_midi_sheet())
                .build(k),
        );

    let dialog = KitDialog::new("midi-assign-sheet", title)
        .open(true)
        .modal(true)
        .body_padded(true)
        .width(580.0)
        .fit()
        .child(body)
        .footer(footer)
        .on_close(|s: &mut AppState| s.close_midi_sheet());

    dialog.build(k, layer);
    layer.extend(select_layer);
}

fn action_card(
    k: &Kit,
    key: &str,
    glyph: &'static rune::Icon,
    title: &str,
    subtitle: &str,
    description: &str,
    active: bool,
    on_press: impl Fn(&mut AppState) + 'static,
) -> El {
    let accent = k.c.text_accent;
    col()
        .key(key.to_owned())
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .min_h(128.0)
        .px(16.0)
        .py(16.0)
        .gap(6.0)
        .radius(10.0)
        .fill(if active {
            accent.alpha(0.14)
        } else {
            k.c.surface_raised_base
        })
        .border(
            1.5,
            if active {
                accent.alpha(0.8)
            } else {
                k.c.border_weak
            },
        )
        .hover_fill(if active {
            accent.alpha(0.18)
        } else {
            k.c.surface_hover
        })
        .press_fill(k.c.pressed)
        .role("button")
        .focusable(true)
        .on_press(on_press)
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(style::glyph(
                    glyph,
                    18.0,
                    if active { accent } else { k.c.icon_accent },
                ))
                .child(
                    text(title.to_owned())
                        .font(k.ty.body_medium)
                        .color(k.c.text_base),
                ),
        )
        .child(
            text(subtitle.to_owned())
                .font(k.ty.ui_medium)
                .color(if active { accent } else { k.c.text_accent }),
        )
        .child(
            text(description.to_owned())
                .font(k.ty.text_small)
                .color(k.c.text_muted)
                .wrap(),
        )
}

fn manual_sheet_body(
    s: &AppState,
    k: &Kit,
    sheet: &MidiAssignSheet,
    manual_id: ManualId,
    layer: &mut Vec<El>,
) -> El {
    let any_active = matches!(sheet.mode, MidiLearnMode::AnyKey { .. });
    let range_active = matches!(
        sheet.mode,
        MidiLearnMode::RangeLow { .. } | MidiLearnMode::RangeHigh { .. }
    );
    let existing = s
        .config
        .midi_manual_bindings
        .iter()
        .find(|b| b.manual_id == manual_id)
        .cloned();

    // 1. Two big, unmistakable primary action cards
    let cards = row()
        .w_full()
        .gap(12.0)
        .items_start()
        .child(action_card(
            k,
            "sheet-any-key",
            &icons::MIDI,
            "Detect keyboard",
            "Press any key",
            "Use a whole keyboard or pedalboard for this manual.",
            any_active,
            |s: &mut AppState| s.start_sheet_any_key(),
        ))
        .child(action_card(
            k,
            "sheet-key-range",
            &icons::SLIDERS,
            "Detect key range",
            "Press lowest, then highest key",
            "Split one keyboard across manuals, or match a compact keyboard.",
            range_active,
            |s: &mut AppState| s.start_sheet_key_range(),
        ));

    let mut content = col().w_full().gap(16.0).child(cards);

    // 2. Live guided prompt or current assignment summary
    if any_active || range_active {
        let mut actions = row().gap(8.0).center_y();
        if matches!(sheet.mode, MidiLearnMode::RangeHigh { .. }) {
            actions = actions.child(
                Button::new("Start over")
                    .variant(ButtonVariant::Ghost)
                    .control_size(ControlSize::Small)
                    .on_press(|s: &mut AppState| s.start_sheet_key_range())
                    .build(k),
            );
        }
        actions = actions.child(
            Button::new("Cancel")
                .variant(ButtonVariant::Outline)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut AppState| s.cancel_sheet_listening())
                .build(k),
        );

        let step_title = match &sheet.mode {
            MidiLearnMode::AnyKey { .. } => "Listening for a key press…",
            MidiLearnMode::RangeLow { .. } => "Step 1 of 2 — Press the lowest key",
            MidiLearnMode::RangeHigh { .. } => "Step 2 of 2 — Press the highest key",
            _ => "Listening…",
        };
        let desc = sheet
            .feedback
            .clone()
            .unwrap_or_else(|| "Play a key on your MIDI keyboard.".into());

        content = content.child(
            Callout::info()
                .title(step_title)
                .description(desc)
                .action(actions)
                .build(k),
        );
    } else if let Some(b) = &existing {
        let summary = format_manual_binding(b);
        let note_hint = sheet
            .last_played_note
            .map(|n| format!(" · Last note: {}", format_midi_note(n)))
            .unwrap_or_default();
        content = content.child(
            row()
                .w_full()
                .px(14.0)
                .py(12.0)
                .gap(10.0)
                .center_y()
                .radius(10.0)
                .fill(Color::srgb(style::OK).alpha(0.10))
                .child(style::dot(Color::srgb(style::OK), 8.0))
                .child(
                    col()
                        .gap(2.0)
                        .grow(1.0)
                        .min_w(0.0)
                        .child(
                            text(format!("Assigned: {summary}"))
                                .font(k.ty.ui_medium)
                                .color(k.c.text_base),
                        )
                        .child(
                            text(format!(
                                "Play a few keys on your keyboard to test it.{note_hint}"
                            ))
                            .font(k.ty.text_small)
                            .color(k.c.text_muted),
                        ),
                )
                .child(
                    Button::new("Clear")
                        .variant(ButtonVariant::Ghost)
                        .control_size(ControlSize::Small)
                        .on_press(move |s: &mut AppState| s.clear_manual_binding(manual_id))
                        .build(k),
                ),
        );
    } else if s.midi_ports.is_empty() {
        content = content.child(
            Callout::warning()
                .title("No keyboard connected yet")
                .description(
                    "Connect a USB MIDI keyboard or organ console, then click one of the options above.",
                )
                .build(k),
        );
    }

    // 3. Visual key-zone preview strip (C1..C7 = MIDI 24..96)
    let preview_range = match &sheet.mode {
        MidiLearnMode::RangeHigh { first_note, .. } => Some((*first_note, *first_note)),
        _ => existing
            .as_ref()
            .map(|b| (b.low_note.min(b.high_note), b.low_note.max(b.high_note))),
    };
    content = content.child(range_preview_strip(k, preview_range, sheet.last_played_note));

    // 4. Secondary collapsed "Edit manually" disclosure for power users
    let open = sheet.manual_open;
    content = content.child(row().w_full().child(
        style::disclosure(k, "midi-manual-disclosure", "Edit manually", open).on_press(
            |s: &mut AppState| {
                if let Some(sh) = s.midi_sheet.as_mut() {
                    sh.manual_open = !sh.manual_open;
                }
            },
        ),
    ));

    if open {
        let b = existing.unwrap_or(MidiManualBinding {
            manual_id,
            ..Default::default()
        });

        let mut dev_opts = vec![SelectOption::new("__any__", "Any keyboard")];
        for p in &s.midi_ports {
            dev_opts.push(SelectOption::new(p.clone(), p.clone()));
        }
        let cur_dev = b.device_name.as_deref().unwrap_or("__any__").to_owned();
        let dev_state = s.pickers.get("sheet-m-dev").cloned().unwrap_or_default();
        let b_dev = b.clone();
        let dev_select = Select::options("sheet-m-dev", &dev_opts)
            .current(Some(&cur_dev))
            .open_state(&dev_state, |s: &mut AppState| {
                s.pickers.entry("sheet-m-dev".into()).or_default()
            })
            .width(220.0)
            .on_choose(move |s: &mut AppState, id: &str, _tx: &mut Tx| {
                let mut next = b_dev.clone();
                next.device_name = if id == "__any__" {
                    None
                } else {
                    Some(id.to_owned())
                };
                s.upsert_manual_binding(next);
            })
            .build(k, layer);

        let mut ch_opts = vec![SelectOption::new("any", "Any channel")];
        for c in 0..16u8 {
            ch_opts.push(SelectOption::new(c.to_string(), format!("Channel {}", c + 1)));
        }
        let cur_ch = b
            .channel
            .map(|c| c.to_string())
            .unwrap_or_else(|| "any".into());
        let ch_state = s.pickers.get("sheet-m-ch").cloned().unwrap_or_default();
        let b_ch = b.clone();
        let ch_select = Select::options("sheet-m-ch", &ch_opts)
            .current(Some(&cur_ch))
            .open_state(&ch_state, |s: &mut AppState| {
                s.pickers.entry("sheet-m-ch".into()).or_default()
            })
            .width(150.0)
            .on_choose(move |s: &mut AppState, id: &str, _tx: &mut Tx| {
                let mut next = b_ch.clone();
                next.channel = id.parse::<u8>().ok();
                s.upsert_manual_binding(next);
            })
            .build(k, layer);

        let b_lo = b.clone();
        let lo_ctrl = note_stepper(k, b.low_note, move |s, n| {
            let mut next = b_lo.clone();
            next.low_note = n.min(next.high_note);
            s.upsert_manual_binding(next);
        });

        let b_hi = b.clone();
        let hi_ctrl = note_stepper(k, b.high_note, move |s, n| {
            let mut next = b_hi.clone();
            next.high_note = n.max(next.low_note);
            s.upsert_manual_binding(next);
        });

        let b_tr = b.clone();
        let tr_ctrl = int_stepper(
            k,
            b.transpose as i32,
            -24,
            24,
            12,
            format!("{:+} st", b.transpose),
            move |s, v| {
                let mut next = b_tr.clone();
                next.transpose = v as i8;
                s.upsert_manual_binding(next);
            },
        );

        content = content.child(style::rows_box(
            k,
            vec![
                style::row_of(k, "Keyboard", dev_select),
                style::row_of(k, "MIDI channel", ch_select),
                style::row_of(k, "Lowest key", lo_ctrl),
                style::row_of(k, "Highest key", hi_ctrl),
                style::row_of(k, "Octave shift", tr_ctrl),
            ],
        ));
    }

    content
}

fn enclosure_sheet_body(
    s: &AppState,
    k: &Kit,
    sheet: &MidiAssignSheet,
    enclosure_id: EnclosureId,
    layer: &mut Vec<El>,
) -> El {
    let listening = matches!(sheet.mode, MidiLearnMode::PedalSweep { .. });
    let existing = s
        .config
        .midi_enclosure_bindings
        .iter()
        .find(|b| b.enclosure_id == enclosure_id)
        .cloned();
    let live_val = s.enclosure_value(enclosure_id);

    let card = action_card(
        k,
        "sheet-pedal-sweep",
        &icons::SLIDERS,
        "Detect expression pedal",
        "Move pedal from closed to open",
        "Rock your swell pedal smoothly through its full travel to detect and calibrate it automatically.",
        listening,
        |s: &mut AppState| s.start_sheet_pedal_sweep(),
    );

    let mut content = col().w_full().gap(16.0).child(card);

    if listening {
        let desc = sheet
            .feedback
            .clone()
            .unwrap_or_else(|| "Move your expression pedal from closed to open.".into());
        content = content.child(
            Callout::info()
                .title("Listening for expression pedal movement…")
                .description(desc)
                .action(
                    Button::new("Stop listening")
                        .variant(ButtonVariant::Outline)
                        .control_size(ControlSize::Small)
                        .on_press(|s: &mut AppState| s.cancel_sheet_listening())
                        .build(k),
                )
                .build(k),
        );
    } else if let Some(b) = &existing {
        content = content.child(
            row()
                .w_full()
                .px(14.0)
                .py(12.0)
                .gap(10.0)
                .center_y()
                .radius(10.0)
                .fill(Color::srgb(style::OK).alpha(0.10))
                .child(style::dot(Color::srgb(style::OK), 8.0))
                .child(
                    text(format!("Assigned: {}", format_enclosure_binding(b)))
                        .font(k.ty.ui_medium)
                        .color(k.c.text_base)
                        .grow(1.0),
                )
                .child(
                    Button::new("Clear")
                        .variant(ButtonVariant::Ghost)
                        .control_size(ControlSize::Small)
                        .on_press(move |s: &mut AppState| s.clear_enclosure_binding(enclosure_id))
                        .build(k),
                ),
        );
    }

    // Live calibrated travel preview + instant Reverse direction toggle
    let bar_w = 280.0_f32;
    let fill_w = (bar_w * live_val.clamp(0.0, 1.0)).max(0.0);
    let rev = existing.as_ref().is_some_and(|b| b.reversed);
    let existing_for_rev = existing.clone();
    let live_bar = row()
        .gap(10.0)
        .center_y()
        .child(
            text("Closed")
                .font(k.ty.text_xsmall)
                .color(k.c.text_muted),
        )
        .child(
            el().w(bar_w)
                .h(8.0)
                .radius(4.0)
                .fill(k.c.surface_weak)
                .child(
                    el().absolute(0.0, 0.0)
                        .w(fill_w)
                        .h(8.0)
                        .radius(4.0)
                        .fill(k.c.text_accent),
                ),
        )
        .child(
            text(format!("Open ({:.0}%)", live_val * 100.0))
                .font(k.ty.text_xsmall)
                .color(k.c.text_muted)
                .min_w(68.0),
        );

    content = content.child(style::rows_box(
        k,
        vec![
            style::row_of(k, "Pedal position", live_bar),
            style::row_of(
                k,
                "Reverse direction",
                Switch::new(rev)
                    .label("Reverse direction")
                    .hide_label()
                    .disabled(existing_for_rev.is_none())
                    .on_toggle(move |s: &mut AppState| {
                        if let Some(mut next) = existing_for_rev.clone() {
                            next.reversed = !rev;
                            s.upsert_enclosure_binding(next);
                        }
                    })
                    .build(k),
            ),
        ],
    ));

    // Collapsed "Edit manually" disclosure
    let open = sheet.manual_open;
    content = content.child(row().w_full().child(
        style::disclosure(k, "midi-enc-disclosure", "Edit manually", open).on_press(
            |s: &mut AppState| {
                if let Some(sh) = s.midi_sheet.as_mut() {
                    sh.manual_open = !sh.manual_open;
                }
            },
        ),
    ));

    if open {
        let b = existing.unwrap_or(MidiEnclosureBinding {
            enclosure_id,
            ..Default::default()
        });
        let b_cc = b.clone();
        let cc_ctrl = int_stepper(k, b.cc as i32, 0, 119, 1, format!("CC {}", b.cc), move |s, v| {
            let mut next = b_cc.clone();
            next.cc = v as u8;
            s.upsert_enclosure_binding(next);
        });

        let b_min = b.clone();
        let min_ctrl = int_stepper(
            k,
            b.min_cc as i32,
            0,
            126,
            1,
            b.min_cc.to_string(),
            move |s, v| {
                let mut next = b_min.clone();
                next.min_cc = (v as u8).min(next.max_cc.saturating_sub(1));
                s.upsert_enclosure_binding(next);
            },
        );

        let b_max = b.clone();
        let max_ctrl = int_stepper(
            k,
            b.max_cc as i32,
            1,
            127,
            1,
            b.max_cc.to_string(),
            move |s, v| {
                let mut next = b_max.clone();
                next.max_cc = (v as u8).max(next.min_cc.saturating_add(1));
                s.upsert_enclosure_binding(next);
            },
        );

        let mut dev_opts = vec![SelectOption::new("__any__", "Any controller")];
        for p in &s.midi_ports {
            dev_opts.push(SelectOption::new(p.clone(), p.clone()));
        }
        let dev_cur = b
            .device_name
            .clone()
            .unwrap_or_else(|| "__any__".to_owned());
        let dev_key = format!("sheet-enc-dev-{enclosure_id}");
        let dev_state = s.pickers.get(&dev_key).cloned().unwrap_or_default();
        let dev_key_c = dev_key.clone();
        let b_dev = b.clone();
        let dev_ctrl = Select::options(&dev_key, &dev_opts)
            .current(Some(&dev_cur))
            .open_state(&dev_state, move |s: &mut AppState| {
                s.pickers.entry(dev_key_c.clone()).or_default()
            })
            .width(210.0)
            .on_choose(move |s: &mut AppState, id: &str, _tx: &mut Tx| {
                let mut next = b_dev.clone();
                next.device_name = if id == "__any__" {
                    None
                } else {
                    Some(id.to_owned())
                };
                s.upsert_enclosure_binding(next);
            })
            .build(k, layer);

        let mut ch_opts = vec![SelectOption::new("any", "Any channel")];
        for c in 0..16u8 {
            ch_opts.push(SelectOption::new(c.to_string(), format!("Channel {}", c + 1)));
        }
        let ch_cur = b
            .channel
            .map(|c| c.to_string())
            .unwrap_or_else(|| "any".to_owned());
        let ch_key = format!("sheet-enc-ch-{enclosure_id}");
        let ch_state = s.pickers.get(&ch_key).cloned().unwrap_or_default();
        let ch_key_c = ch_key.clone();
        let b_ch = b.clone();
        let ch_ctrl = Select::options(&ch_key, &ch_opts)
            .current(Some(&ch_cur))
            .open_state(&ch_state, move |s: &mut AppState| {
                s.pickers.entry(ch_key_c.clone()).or_default()
            })
            .width(150.0)
            .on_choose(move |s: &mut AppState, id: &str, _tx: &mut Tx| {
                let mut next = b_ch.clone();
                next.channel = if id == "any" {
                    None
                } else {
                    id.parse::<u8>().ok()
                };
                s.upsert_enclosure_binding(next);
            })
            .build(k, layer);

        content = content.child(style::rows_box(
            k,
            vec![
                style::row_of(k, "Controller", dev_ctrl),
                style::row_of(k, "MIDI channel", ch_ctrl),
                style::row_of(k, "Controller number", cc_ctrl),
                style::row_of(k, "Closed calibration", min_ctrl),
                style::row_of(k, "Open calibration", max_ctrl),
            ],
        ));
    }

    content
}

/// Compact visual 6-octave keyboard preview (`C1..C7`, MIDI 24..=96) highlighting
/// the assigned key zone and the most recently pressed note.
fn range_preview_strip(k: &Kit, range: Option<(u8, u8)>, last_note: Option<u8>) -> El {
    let mut keys = row().w_full().gap(1.0).h(26.0).items_end();
    for note in 24u8..=96u8 {
        let pc = note % 12;
        let is_black = matches!(pc, 1 | 3 | 6 | 8 | 10);
        let in_range = range.is_some_and(|(lo, hi)| note >= lo && note <= hi);
        let is_last = last_note == Some(note);
        let fill = if is_last {
            Color::srgb(style::OK)
        } else if in_range {
            if is_black {
                k.c.text_accent.alpha(0.75)
            } else {
                k.c.text_accent
            }
        } else if is_black {
            k.c.bg_deep
        } else {
            k.c.surface_weak
        };
        keys = keys.child(
            el().grow(1.0)
                .h(if is_black { 15.0 } else { 24.0 })
                .radius(2.0)
                .fill(fill),
        );
    }

    let caption = match range {
        Some((0, 127)) => "Active zone: Full keyboard".to_owned(),
        Some((lo, hi)) if lo == hi => format!("Lowest key: {}", format_midi_note(lo)),
        Some((lo, hi)) => format!(
            "Active zone: {} – {}",
            format_midi_note(lo),
            format_midi_note(hi)
        ),
        None => "Active zone: Default".to_owned(),
    };

    col()
        .w_full()
        .px(12.0)
        .py(10.0)
        .gap(6.0)
        .radius(8.0)
        .fill(k.c.surface_base)
        .child(
            text(caption)
                .font(k.ty.text_xsmall)
                .color(k.c.text_muted),
        )
        .child(keys)
}

fn note_stepper(
    k: &Kit,
    value: u8,
    apply: impl Fn(&mut AppState, u8) + Clone + 'static,
) -> El {
    int_stepper(
        k,
        value as i32,
        0,
        127,
        1,
        format!("{} ({value})", format_midi_note(value)),
        move |s, v| apply(s, v as u8),
    )
}

fn int_stepper(
    k: &Kit,
    value: i32,
    min: i32,
    max: i32,
    step: i32,
    label: String,
    apply: impl Fn(&mut AppState, i32) + Clone + 'static,
) -> El {
    let down = apply.clone();
    let up = apply;
    row()
        .gap(2.0)
        .center_y()
        .child(
            IconButton::new(&icons::MINUS)
                .control_size(ControlSize::Small)
                .variant(IconButtonVariant::GhostMuted)
                .disabled(value <= min)
                .on_press(move |s: &mut AppState| down(s, (value - step).max(min)))
                .build(k),
        )
        .child(
            text(label)
                .font(k.ty.ui_medium)
                .color(k.c.text_base)
                .min_w(72.0)
                .align(rune::Align::Center),
        )
        .child(
            IconButton::new(&icons::PLUS)
                .control_size(ControlSize::Small)
                .variant(IconButtonVariant::GhostMuted)
                .disabled(value >= max)
                .on_press(move |s: &mut AppState| up(s, (value + step).min(max)))
                .build(k),
        )
}
