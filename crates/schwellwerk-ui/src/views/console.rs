//! Organ console view.
//!
//! When the loaded organ includes console artwork (GrandOrgue panels or Hauptwerk
//! DisplayPages), the photorealistic interactive organ console is shown by default
//! via `panel_view`. Switching to **Controls** (or loading an organ without artwork)
//! shows a calm, uncluttered modern console with divisions and stops front and center.

use crate::config::USER_GENERAL_SLOTS;
use crate::icons;
use crate::state::AppState;
use crate::style;
use crate::views::{open_organ_dialog, panel_view};
use rune::{Color, Cx, Drag, El, Phase, ScrollSpec, Tx, col, el, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit, Slider};
use schwellwerk_core::{ManualId, OrganDefinition, StopKind};

pub fn view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    let k = style::kit(cx.system_dark());
    let Some(organ) = &s.organ else {
        return col()
            .key("console-empty")
            .w_full()
            .h_full()
            .min_w(0.0)
            .min_h(0.0)
            .center()
            .gap(12.0)
            .fill(k.c.bg_base)
            .child(style::dim_text(k, "Open an organ to use the console."))
            .child(
                Button::new("Open organ…")
                    .variant(ButtonVariant::Submit)
                    .control_size(ControlSize::Small)
                    .on_press(|s: &mut AppState, tx: &mut Tx| open_organ_dialog(s, tx))
                    .build(k),
            );
    };

    if !organ.panels.is_empty() && !s.console_mode_controls {
        return panel_view::view(s, cx);
    }

    let mut content = col()
        .w_full()
        .max_w(1180.0)
        .px(28.0)
        .pt(22.0)
        .pb(36.0)
        .gap(24.0)
        .child(combinations_strip(s, k, organ));

    if let Some(expr) = expression_strip(s, k, organ) {
        content = content.child(expr);
    }

    content = content.child(divisions_grid(s, k, organ));

    let main_scroll = col()
        .key("console-scroll")
        .w_full()
        .grow(1.0)
        .min_w(0.0)
        .min_h(0.0)
        .items_center()
        .scroll(ScrollSpec::default())
        .child(content);

    col()
        .key("console")
        .w_full()
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .fill(k.c.bg_base)
        .children(panel_view::console_mode_strip(s, k))
        .child(main_scroll)
        .children(s.show_screen_keyboard.then(|| keyboard_dock(s, cx, k, organ)))
}

fn combinations_strip(s: &AppState, k: &Kit, organ: &OrganDefinition) -> El {
    let mut bar = row().w_full().gap(6.0).flex_wrap().center_y();

    bar = bar.child(
        Button::new(if s.combination_set_mode {
            "Saving…"
        } else {
            "Save"
        })
        .variant(if s.combination_set_mode {
            ButtonVariant::Submit
        } else {
            ButtonVariant::Outline
        })
        .control_size(ControlSize::Small)
        .on_press(|s: &mut AppState| s.combination_set_mode = !s.combination_set_mode)
        .build(k),
    );

    for slot in 0..USER_GENERAL_SLOTS {
        let filled = s
            .user_memory
            .generals
            .get(slot)
            .and_then(|c| c.as_ref())
            .is_some();
        let active = s.active_general_slot == Some(slot);
        let accent = k.c.text_accent;
        let fill = if s.combination_set_mode {
            accent.alpha(0.14)
        } else if active {
            accent.alpha(0.24)
        } else if filled {
            k.c.surface_raised_base
        } else {
            Color::TRANSPARENT
        };
        bar = bar.child(
            row()
                .key(format!("gen-slot-{slot}"))
                .w(30.0)
                .h(28.0)
                .center()
                .radius(6.0)
                .fill(fill)
                .border(
                    1.0,
                    if active || s.combination_set_mode {
                        accent.alpha(0.65)
                    } else if filled {
                        k.c.border_base
                    } else {
                        k.c.border_weak
                    },
                )
                .hover_fill(k.c.hover)
                .role("button")
                .focusable(true)
                .on_press(move |s: &mut AppState| s.press_general(slot))
                .child(
                    text(format!("{}", slot + 1))
                        .font(if active || filled {
                            k.ty.text_small_medium
                        } else {
                            k.ty.text_small
                        })
                        .color(if active || s.combination_set_mode {
                            accent
                        } else if filled {
                            k.c.text_base
                        } else {
                            k.c.text_muted
                        }),
                ),
        );
    }

    bar = bar
        .child(
            Button::new("General cancel")
                .variant(ButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .help("Turn off all stops and couplers")
                .on_press(|s: &mut AppState| s.general_cancel())
                .build(k),
        )
        .child(el().grow(1.0))
        .child(
            Button::new("Keyboard")
                .variant(if s.show_screen_keyboard {
                    ButtonVariant::Neutral
                } else {
                    ButtonVariant::Ghost
                })
                .control_size(ControlSize::Small)
                .on_press(|s: &mut AppState| s.show_screen_keyboard = !s.show_screen_keyboard)
                .build(k),
        );

    let mut strip = col().w_full().gap(10.0).child(bar);

    let non_gc: Vec<_> = organ
        .combinations
        .iter()
        .filter(|c| !c.is_general_cancel)
        .take(12)
        .collect();
    if !non_gc.is_empty() {
        let mut built_in = row().w_full().gap(6.0).flex_wrap().center_y();
        for combo in non_gc {
            let cid = combo.id;
            built_in = built_in.child(
                Button::new(combo.name.clone())
                    .variant(ButtonVariant::Ghost)
                    .control_size(ControlSize::Small)
                    .on_press(move |s: &mut AppState| s.recall_combination(cid))
                    .build(k),
            );
        }
        strip = strip.child(built_in);
    }

    strip
}

fn expression_strip(s: &AppState, k: &Kit, organ: &OrganDefinition) -> Option<El> {
    let has_enc = !organ.enclosures.is_empty();
    let has_trem = !organ.tremulants.is_empty();
    let has_persp = organ.perspective_names.len() > 1;
    if !has_enc && !has_trem && !has_persp {
        return None;
    }

    let mut strip = row().w_full().gap(24.0).flex_wrap().items_start();

    if has_enc {
        let mut items = row().gap(16.0).flex_wrap().center_y();
        for enc in &organ.enclosures {
            let eid = enc.id;
            let val = s.enclosure_value(eid);
            items = items.child(
                row()
                    .gap(8.0)
                    .center_y()
                    .child(
                        text(enc.name.clone())
                            .font(k.ty.text_small)
                            .color(k.c.text_muted),
                    )
                    .child(
                        Slider::new(format!("enc-{eid}"), val)
                            .range(0.0..=1.0)
                            .step(0.01)
                            .width(120.0)
                            .on_change(move |s: &mut AppState, v, _| s.set_enclosure(eid, v))
                            .build(k),
                    )
                    .child(
                        text(format!("{}%", (val * 100.0).round() as u32))
                            .font(k.ty.text_xsmall)
                            .color(k.c.text_muted)
                            .min_w(32.0),
                    ),
            );
        }
        strip = strip.child(
            col()
                .gap(6.0)
                .child(
                    text("Expression pedals")
                        .font(k.ty.text_small_medium)
                        .color(k.c.text_muted),
                )
                .child(items),
        );
    }

    if has_trem {
        let mut items = row().gap(6.0).flex_wrap().center_y();
        for tr in &organ.tremulants {
            let tid = tr.id;
            let on = s.is_tremulant_on(tid);
            items = items.child(
                row()
                    .key(format!("trem-{tid}"))
                    .h(28.0)
                    .px(10.0)
                    .gap(6.0)
                    .center_y()
                    .radius(6.0)
                    .fill(if on {
                        k.c.text_accent.alpha(0.18)
                    } else {
                        k.c.surface_raised_base
                    })
                    .border(
                        1.0,
                        if on {
                            k.c.text_accent.alpha(0.6)
                        } else {
                            k.c.border_weak
                        },
                    )
                    .hover_fill(k.c.hover)
                    .role("switch")
                    .checked(on)
                    .focusable(true)
                    .on_press(move |s: &mut AppState| s.toggle_tremulant(tid))
                    .child(style::dot(
                        if on { k.c.text_accent } else { k.c.border_strong },
                        6.0,
                    ))
                    .child(
                        text(tr.name.clone())
                            .font(if on { k.ty.text_small_medium } else { k.ty.text_small })
                            .color(if on { k.c.text_base } else { k.c.text_muted }),
                    ),
            );
        }
        strip = strip.child(
            col()
                .gap(6.0)
                .child(
                    text("Tremulants")
                        .font(k.ty.text_small_medium)
                        .color(k.c.text_muted),
                )
                .child(items),
        );
    }

    if has_persp {
        let mut items = row().gap(14.0).flex_wrap().center_y();
        for (idx, pname) in organ.perspective_names.iter().enumerate().take(8) {
            let g = s.perspective_gains[idx];
            items = items.child(
                row()
                    .gap(8.0)
                    .center_y()
                    .child(
                        text(pname.clone())
                            .font(k.ty.text_small)
                            .color(k.c.text_muted),
                    )
                    .child(
                        Slider::new(format!("persp-{idx}"), g)
                            .range(0.0..=1.5)
                            .step(0.02)
                            .width(96.0)
                            .on_change(move |s: &mut AppState, v, _| {
                                s.set_perspective_gain(idx as u8, v)
                            })
                            .build(k),
                    ),
            );
        }
        strip = strip.child(
            col()
                .gap(6.0)
                .child(
                    text("Perspective")
                        .font(k.ty.text_small_medium)
                        .color(k.c.text_muted),
                )
                .child(items),
        );
    }

    Some(strip)
}

fn divisions_grid(s: &AppState, k: &Kit, organ: &OrganDefinition) -> El {
    let mut grid = row().w_full().gap(24.0).flex_wrap().items_start();

    for manual in &organ.manuals {
        let musical_stops: Vec<u16> = manual
            .stops
            .iter()
            .copied()
            .filter(|sid| {
                organ
                    .stop(*sid)
                    .is_some_and(|st| st.kind == StopKind::Musical)
            })
            .collect();
        if musical_stops.is_empty() && manual.couplers.is_empty() {
            continue;
        }

        let mut list = col().w_full().gap(3.0);
        for sid in musical_stops {
            let Some(stop) = organ.stop(sid) else {
                continue;
            };
            let on = s.is_stop_on(sid);
            list = list.child(
                row()
                    .key(format!("c-stop-{sid}"))
                    .w_full()
                    .h(32.0)
                    .px(10.0)
                    .gap(8.0)
                    .center_y()
                    .radius(6.0)
                    .fill(if on {
                        k.c.text_accent.alpha(0.16)
                    } else {
                        Color::TRANSPARENT
                    })
                    .hover_fill(if on {
                        k.c.text_accent.alpha(0.22)
                    } else {
                        k.c.hover
                    })
                    .role("switch")
                    .checked(on)
                    .focusable(true)
                    .on_press(move |s: &mut AppState| s.toggle_stop(sid))
                    .child(style::dot(
                        if on { k.c.text_accent } else { k.c.border_strong },
                        6.5,
                    ))
                    .child(
                        text(stop.name.clone())
                            .font(if on { k.ty.ui_medium } else { k.ty.ui })
                            .color(if on { k.c.text_base } else { k.c.text_muted })
                            .grow(1.0)
                            .truncate(),
                    ),
            );
        }

        if !manual.couplers.is_empty() {
            list = list.child(el().w_full().h(1.0).my(4.0).fill(k.c.border_weak));
            for &cid in &manual.couplers {
                let Some(cp) = organ.couplers.iter().find(|c| c.id == cid) else {
                    continue;
                };
                let on = s.is_coupler_on(cid);
                list = list.child(
                    row()
                        .key(format!("c-coup-{cid}"))
                        .w_full()
                        .h(30.0)
                        .px(10.0)
                        .gap(8.0)
                        .center_y()
                        .radius(6.0)
                        .fill(if on {
                            k.c.text_accent.alpha(0.14)
                        } else {
                            Color::TRANSPARENT
                        })
                        .hover_fill(k.c.hover)
                        .role("switch")
                        .checked(on)
                        .focusable(true)
                        .on_press(move |s: &mut AppState| s.toggle_coupler(cid))
                        .child(style::dot(
                            if on { k.c.text_accent } else { k.c.border_strong },
                            5.5,
                        ))
                        .child(
                            text(cp.name.clone())
                                .font(if on {
                                    k.ty.text_small_medium
                                } else {
                                    k.ty.text_small
                                })
                                .color(if on { k.c.text_base } else { k.c.text_muted })
                                .grow(1.0)
                                .truncate(),
                        ),
                );
            }
        }

        let div_col = col()
            .key(format!("c-div-{}", manual.id))
            .w(248.0)
            .gap(8.0)
            .child(
                text(manual.name.clone())
                    .font(k.ty.body_medium)
                    .color(k.c.text_base)
                    .pl(10.0),
            )
            .child(list);

        grid = grid.child(div_col);
    }

    grid
}

fn keyboard_dock(s: &AppState, cx: &mut Cx<AppState>, k: &Kit, organ: &OrganDefinition) -> El {
    let active_m = s.active_manual;
    let mut manual_tabs = row().gap(4.0).center_y();
    for m in &organ.manuals {
        let mid: ManualId = m.id;
        let is_active = mid == active_m;
        manual_tabs = manual_tabs.child(
            row()
                .key(format!("kbd-m-{mid}"))
                .h(24.0)
                .px(9.0)
                .center_y()
                .radius(6.0)
                .fill(if is_active {
                    k.c.text_accent.alpha(0.18)
                } else {
                    Color::TRANSPARENT
                })
                .hover_fill(k.c.hover)
                .role("tab")
                .a11y_selected(is_active)
                .focusable(true)
                .on_press(move |s: &mut AppState| s.active_manual = mid)
                .child(
                    text(m.name.clone())
                        .font(if is_active {
                            k.ty.text_xsmall_medium
                        } else {
                            k.ty.text_xsmall
                        })
                        .color(if is_active {
                            k.c.text_accent
                        } else {
                            k.c.text_muted
                        }),
                ),
        );
    }

    let first_midi = ((s.keyboard_octave as i32) * 12).clamp(24, 72) as u8;
    let num_whites = 29usize;
    let dock_w = cx.layout_size("keyboard-dock").map(|z| z[0]).unwrap_or(920.0);
    let white_w = ((dock_w - 32.0) / num_whites as f32).clamp(20.0, 29.0).floor();
    let white_h = 84.0_f32;
    let black_w = (white_w * 0.64).round().max(12.0);
    let black_h = 50.0_f32;

    let mut white_notes = Vec::with_capacity(num_whites);
    let mut note = first_midi;
    while white_notes.len() < num_whites && note <= 120 {
        if !matches!(note % 12, 1 | 3 | 6 | 8 | 10) {
            white_notes.push(note);
        }
        note += 1;
    }

    let total_w = white_notes.len() as f32 * white_w;
    let hit_notes = white_notes.clone();
    let mut kb = el()
        .key("screen-keyboard-bed")
        .w(total_w)
        .h(white_h)
        .radius(6.0)
        .clip_rounded(6.0)
        .on_drag(move |s: &mut AppState, d: &mut Drag, _| {
            let resolve = |x: f32, y: f32| -> Option<u8> {
                if x < 0.0 || x >= total_w || y < 0.0 || y >= white_h {
                    return None;
                }
                if y <= black_h {
                    for (i, &w_midi) in hit_notes.iter().enumerate() {
                        let sharp = w_midi + 1;
                        if matches!(sharp % 12, 1 | 3 | 6 | 8 | 10) && sharp <= 120 {
                            let bx = (i as f32 + 1.0) * white_w - black_w * 0.5;
                            if x >= bx && x <= bx + black_w {
                                return Some(sharp);
                            }
                        }
                    }
                }
                let wi = (x / white_w) as usize;
                hit_notes.get(wi).copied()
            };
            match d.phase {
                Phase::Down => {
                    if let Some(n) = resolve(d.x, d.y) {
                        s.ui_note_down(n);
                        s.active_kbd_drag_note = Some(n);
                    }
                }
                Phase::Move => {
                    let next = resolve(d.x, d.y);
                    if next != s.active_kbd_drag_note {
                        if let Some(prev) = s.active_kbd_drag_note.take() {
                            s.ui_note_up(prev);
                        }
                        if let Some(n) = next {
                            s.ui_note_down(n);
                            s.active_kbd_drag_note = Some(n);
                        }
                    }
                }
                Phase::Up => {
                    if let Some(prev) = s.active_kbd_drag_note.take() {
                        s.ui_note_up(prev);
                    }
                }
            }
        });

    for (i, &midi) in white_notes.iter().enumerate() {
        let down = s.held_ui_notes.contains(&midi) || s.active_midi_notes_ui.contains(&midi);
        kb = kb.child(
            el().key(format!("wk-{midi}"))
                .absolute(i as f32 * white_w, 0.0)
                .size(white_w - 1.0, white_h)
                .fill(if down {
                    k.c.text_accent
                } else {
                    Color::srgb(0xEDEAE4)
                })
                .border_sides([0.0, 1.0, 0.0, 0.0], Color::srgb(0x2B2B2E)),
        );
    }

    for (i, &midi) in white_notes.iter().enumerate() {
        let sharp = midi + 1;
        if matches!(sharp % 12, 1 | 3 | 6 | 8 | 10) && sharp <= 120 {
            let down = s.held_ui_notes.contains(&sharp) || s.active_midi_notes_ui.contains(&sharp);
            let x = (i as f32 + 1.0) * white_w - black_w * 0.5;
            kb = kb.child(
                el().key(format!("bk-{sharp}"))
                    .absolute(x, 0.0)
                    .size(black_w, black_h)
                    .radius(3.0)
                    .fill(if down {
                        k.c.text_accent
                    } else {
                        Color::srgb(0x1D1D20)
                    })
                    .border(1.0, Color::srgb(0x0E0E10)),
            );
        }
    }

    let top = row()
        .w_full()
        .gap(8.0)
        .center_y()
        .child(manual_tabs)
        .child(el().grow(1.0))
        .child(
            Button::new("−")
                .variant(ButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .help("Octave down")
                .on_press(|s: &mut AppState| s.keyboard_octave = (s.keyboard_octave - 1).max(1))
                .build(k),
        )
        .child(
            text(format!("Octave {}", s.keyboard_octave))
                .font(k.ty.text_xsmall_medium)
                .color(k.c.text_muted),
        )
        .child(
            Button::new("+")
                .variant(ButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .help("Octave up")
                .on_press(|s: &mut AppState| s.keyboard_octave = (s.keyboard_octave + 1).min(6))
                .build(k),
        )
        .child(
            rune_kit::IconButton::new(&icons::CLOSE)
                .variant(rune_kit::IconButtonVariant::GhostMuted)
                .help("Hide keyboard")
                .on_press(|s: &mut AppState| s.show_screen_keyboard = false)
                .build(k),
        );

    col()
        .key("keyboard-dock")
        .w_full()
        .px(16.0)
        .py(10.0)
        .gap(8.0)
        .items_center()
        .fill(k.c.bg_deep)
        .border_sides([1.0, 0.0, 0.0, 0.0], k.c.border_weak)
        .child(top)
        .child(kb)
}
