//! Interactive organ console tab:
//! - Presets bar (Set mode with clear guidance banner, 1–10 numbered presets, Clear all)
//! - Expression pedals (with one-click "Assign pedal…") & Tremulants & Listening position
//! - Division stop/coupler cards (with inline "Assign…" keyboard button per manual)
//! - Clean collapsible On-screen keyboard dock.

use crate::icons;
use crate::state::{AppState, MidiLearnTarget};
use crate::style;
use rune::{Color, Cx, El, ScrollSpec, col, el, row, text};
use rune_kit::{
    Button, ButtonVariant, Callout, ControlSize, IconButton, IconButtonVariant, Kit, Slider,
};
use schwellwerk_core::OrganDefinition;

pub fn view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    let k = style::kit(cx.system_dark());
    let Some(organ) = &s.organ else {
        return col()
            .key("console-empty")
            .w_full()
            .h_full()
            .center()
            .gap(8.0)
            .child(style::dim_text(
                k,
                "No organ loaded. Choose an organ from the Organs tab.",
            ));
    };

    let mut content = col().w_full().px(24.0).py(20.0).gap(18.0);

    // 1. Presets bar (user-saved 1–10 + Set + Clear all + optional organ presets)
    {
        let mut user_row = row().gap(6.0).flex_wrap().center_y();
        user_row = user_row
            .child(
                text("Presets")
                    .font(k.ty.text_small_medium)
                    .color(k.c.text_muted)
                    .pr(4.0),
            )
            .child(
                Button::new("Set")
                    .variant(if s.combination_set_mode {
                        ButtonVariant::Submit
                    } else {
                        ButtonVariant::Outline
                    })
                    .control_size(ControlSize::Small)
                    .on_press(|s: &mut AppState| {
                        s.combination_set_mode = !s.combination_set_mode;
                    })
                    .build(k)
                    .key("gen-set"),
            )
            .child(
                Button::new("‹")
                    .variant(ButtonVariant::Ghost)
                    .control_size(ControlSize::Small)
                    .on_press(|s: &mut AppState| s.step_general(-1))
                    .build(k)
                    .key("gen-prev")
                    .help("Previous saved preset"),
            )
            .child(
                Button::new("›")
                    .variant(ButtonVariant::Ghost)
                    .control_size(ControlSize::Small)
                    .on_press(|s: &mut AppState| s.step_general(1))
                    .build(k)
                    .key("gen-next")
                    .help("Next saved preset"),
            );

        for slot in 0..crate::config::USER_GENERAL_SLOTS {
            let filled = s
                .user_memory
                .generals
                .get(slot)
                .is_some_and(|c| c.is_some());
            let active = s.active_general_slot == Some(slot);
            let label = format!("{}", slot + 1);
            user_row = user_row.child(
                Button::new(label)
                    .variant(if active {
                        ButtonVariant::Submit
                    } else if filled {
                        ButtonVariant::Outline
                    } else {
                        ButtonVariant::Ghost
                    })
                    .control_size(ControlSize::Small)
                    .on_press(move |s: &mut AppState| s.press_general(slot))
                    .build(k)
                    .key(format!("gen-slot-{slot}")),
            );
        }

        user_row = user_row
            .child(el().grow(1.0))
            .child(
                Button::new("Clear all")
                    .variant(ButtonVariant::Ghost)
                    .control_size(ControlSize::Small)
                    .on_press(|s: &mut AppState| s.general_cancel())
                    .build(k)
                    .key("gen-cancel")
                    .help("Turn off all stops and couplers"),
            )
            .child(
                Button::new(if s.show_screen_keyboard {
                    "Hide keyboard"
                } else {
                    "On-screen keyboard"
                })
                .variant(ButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut AppState| {
                    s.show_screen_keyboard = !s.show_screen_keyboard;
                })
                .build(k)
                .key("toggle-screen-kb"),
            );

        let seq_len = s.user_memory.sequencer.len();
        let seq_label = match s.active_sequencer_step {
            Some(i) if seq_len > 0 => format!("Step {} / {seq_len}", i + 1),
            _ if seq_len > 0 => format!("Sequencer ({seq_len})"),
            _ => "Sequencer".to_owned(),
        };
        let mut seq_row = row()
            .gap(6.0)
            .center_y()
            .child(
                text(seq_label)
                    .font(k.ty.text_xsmall)
                    .color(k.c.text_muted)
                    .pr(4.0),
            )
            .child(
                Button::new("‹ Prev")
                    .variant(ButtonVariant::Ghost)
                    .control_size(ControlSize::Small)
                    .disabled(seq_len == 0)
                    .on_press(|s: &mut AppState| s.step_sequencer(-1))
                    .build(k)
                    .key("seq-prev"),
            )
            .child(
                Button::new("Next ›")
                    .variant(ButtonVariant::Ghost)
                    .control_size(ControlSize::Small)
                    .disabled(seq_len == 0)
                    .on_press(|s: &mut AppState| s.step_sequencer(1))
                    .build(k)
                    .key("seq-next"),
            )
            .child(
                Button::new("+ Save step")
                    .variant(ButtonVariant::Outline)
                    .control_size(ControlSize::Small)
                    .on_press(|s: &mut AppState| s.sequencer_append_current())
                    .build(k)
                    .key("seq-add"),
            );
        if s.active_sequencer_step.is_some() {
            seq_row = seq_row.child(
                Button::new("Remove step")
                    .variant(ButtonVariant::Ghost)
                    .control_size(ControlSize::Small)
                    .on_press(|s: &mut AppState| s.sequencer_delete_active())
                    .build(k)
                    .key("seq-del"),
            );
        }

        let mut card = col()
            .w_full()
            .px(14.0)
            .py(10.0)
            .gap(10.0)
            .radius(10.0)
            .fill(k.c.surface_raised_base)
            .child(user_row)
            .child(seq_row);

        if s.combination_set_mode {
            card = card.child(
                Callout::info()
                    .title("Save preset")
                    .description(
                        "Click a preset number (1–10) above to save your current stops and couplers.",
                    )
                    .action(
                        Button::new("Cancel")
                            .variant(ButtonVariant::Ghost)
                            .control_size(ControlSize::Small)
                            .on_press(|s: &mut AppState| s.combination_set_mode = false)
                            .build(k),
                    )
                    .build(k),
            );
        }

        if !organ.combinations.is_empty() {
            let mut p_row = row().gap(6.0).flex_wrap().center_y();
            p_row = p_row.child(
                text("Organ presets")
                    .font(k.ty.text_xsmall)
                    .color(k.c.text_faint)
                    .pr(4.0),
            );
            for combo in &organ.combinations {
                let cid = combo.id;
                let variant = if combo.is_general_cancel {
                    ButtonVariant::Outline
                } else {
                    ButtonVariant::Ghost
                };
                p_row = p_row.child(
                    Button::new(combo.name.clone())
                        .variant(variant)
                        .control_size(ControlSize::Small)
                        .on_press(move |s: &mut AppState| s.recall_combination(cid))
                        .build(k)
                        .key(format!("combo-{cid}")),
                );
            }
            card = card.child(p_row);
        }
        content = content.child(card);
    }

    // 2. Expression pedals, Tremulants, and Listening position
    let has_enclosures = !organ.enclosures.is_empty();
    let has_tremulants = !organ.tremulants.is_empty();
    let has_perspectives = organ.perspective_names.len() > 1;
    if has_enclosures || has_tremulants || has_perspectives {
        let mut strip = row().w_full().gap(14.0).items_start().flex_wrap();

        if has_enclosures {
            let mut enc_rows = col().gap(10.0);
            for enc in &organ.enclosures {
                let id = enc.id;
                let enc_name = enc.name.clone();
                let val = s.enclosure_value(id);
                enc_rows = enc_rows.child(
                    row()
                        .key(format!("enc-{id}"))
                        .gap(10.0)
                        .center_y()
                        .child(
                            text(enc.name.clone())
                                .font(k.ty.ui)
                                .color(k.c.text_base)
                                .min_w(86.0)
                                .truncate(),
                        )
                        .child(
                            Slider::new(format!("enc-sl-{id}"), val)
                                .range(0.0..=1.0)
                                .step(0.01)
                                .width(144.0)
                                .on_change(move |s: &mut AppState, v: f32, _committed: bool| {
                                    s.set_enclosure(id, v)
                                })
                                .build(k),
                        )
                        .child(
                            text(format!("{:.0}%", val * 100.0))
                                .font(k.ty.text_xsmall)
                                .color(k.c.text_muted)
                                .min_w(34.0),
                        )
                        .child(
                            IconButton::new(&icons::MIDI)
                                .control_size(ControlSize::Small)
                                .variant(IconButtonVariant::GhostMuted)
                                .help(format!("Assign expression pedal to {enc_name}"))
                                .on_press(move |s: &mut AppState| {
                                    s.open_midi_sheet(
                                        MidiLearnTarget::Enclosure(id),
                                        enc_name.clone(),
                                    )
                                })
                                .build(k),
                        ),
                );
            }
            strip = strip.child(
                col()
                    .px(14.0)
                    .py(12.0)
                    .gap(8.0)
                    .radius(10.0)
                    .fill(k.c.surface_raised_base)
                    .child(
                        text("Expression")
                            .font(k.ty.text_small_medium)
                            .color(k.c.text_muted),
                    )
                    .child(enc_rows),
            );
        }

        if has_tremulants {
            let mut trem_row = row().gap(6.0).flex_wrap();
            for trem in &organ.tremulants {
                let tid = trem.id;
                let on = s.is_tremulant_on(tid);
                let accent = k.c.warning.icon;
                trem_row = trem_row.child(
                    row()
                        .key(format!("console-trem-{tid}"))
                        .h(30.0)
                        .px(10.0)
                        .gap(8.0)
                        .center_y()
                        .radius(7.0)
                        .fill(if on {
                            accent.alpha(0.20)
                        } else {
                            k.c.surface_base
                        })
                        .border(
                            1.0,
                            if on {
                                accent.alpha(0.65)
                            } else {
                                k.c.border_weak
                            },
                        )
                        .hover_fill(if on { accent.alpha(0.28) } else { k.c.hover })
                        .role("switch")
                        .checked(on)
                        .focusable(true)
                        .on_press(move |s: &mut AppState| s.toggle_tremulant(tid))
                        .child(style::dot(
                            if on { accent } else { k.c.border_base },
                            7.0,
                        ))
                        .child(
                            text(trem.name.clone())
                                .font(if on { k.ty.ui_medium } else { k.ty.ui })
                                .color(k.c.text_base),
                        ),
                );
            }
            strip = strip.child(
                col()
                    .px(14.0)
                    .py(12.0)
                    .gap(8.0)
                    .radius(10.0)
                    .fill(k.c.surface_raised_base)
                    .child(
                        text("Tremulants")
                            .font(k.ty.text_small_medium)
                            .color(k.c.text_muted),
                    )
                    .child(trem_row),
            );
        }

        // Automatic Crescendo pedal (Walze) slider
        let cresc = s.crescendo_pos;
        strip = strip.child(
            col()
                .px(14.0)
                .py(12.0)
                .gap(8.0)
                .radius(10.0)
                .fill(k.c.surface_raised_base)
                .child(
                    row()
                        .gap(8.0)
                        .center_y()
                        .child(
                            text("Crescendo")
                                .font(k.ty.text_small_medium)
                                .color(k.c.text_muted),
                        )
                        .child(
                            text(if cresc <= 0.01 {
                                "Off".to_owned()
                            } else {
                                format!("{:.0}%", cresc * 100.0)
                            })
                            .font(k.ty.text_xsmall)
                            .color(if cresc > 0.01 {
                                k.c.text_accent
                            } else {
                                k.c.text_faint
                            }),
                        ),
                )
                .child(
                    Slider::new("console-crescendo", cresc * 100.0)
                        .range(0.0..=100.0)
                        .step(2.0)
                        .width(140.0)
                        .on_change(|s: &mut AppState, v: f32, _| s.set_crescendo(v * 0.01))
                        .build(k),
                ),
        );

        if has_perspectives {
            let mut persp_rows = col().gap(8.0);
            for (idx, pname) in organ.perspective_names.iter().enumerate().take(8) {
                let gain = s.perspective_gains[idx];
                let layer = idx as u8;
                persp_rows = persp_rows.child(
                    row()
                        .key(format!("persp-{idx}"))
                        .gap(10.0)
                        .center_y()
                        .child(
                            text(pname.clone())
                                .font(k.ty.ui)
                                .color(k.c.text_base)
                                .min_w(86.0)
                                .truncate(),
                        )
                        .child(
                            Slider::new(format!("persp-sl-{idx}"), gain)
                                .range(0.0..=1.5)
                                .step(0.02)
                                .width(120.0)
                                .on_change(move |s: &mut AppState, v: f32, _committed: bool| {
                                    s.set_perspective_gain(layer, v)
                                })
                                .build(k),
                        )
                        .child(
                            text(format!("{:.0}%", gain * 100.0))
                                .font(k.ty.text_xsmall)
                                .color(k.c.text_muted)
                                .min_w(36.0),
                        ),
                );
            }
            strip = strip.child(
                col()
                    .px(14.0)
                    .py(12.0)
                    .gap(8.0)
                    .radius(10.0)
                    .fill(k.c.surface_raised_base)
                    .child(
                        text("Listening position")
                            .font(k.ty.text_small_medium)
                            .color(k.c.text_muted),
                    )
                    .child(persp_rows),
            );
        }

        content = content.child(strip);
    }

    // 3. Division Stop & Coupler Columns
    let mut divisions = row().w_full().gap(14.0).items_start().flex_wrap();
    for manual in &organ.manuals {
        let mid = manual.id;
        let mname = manual.name.clone();
        let stops: Vec<_> = organ
            .stops
            .iter()
            .filter(|st| {
                st.kind == schwellwerk_core::StopKind::Musical
                    && st.manual_id == mid
                    && !st.mappings.is_empty()
            })
            .collect();
        let couplers: Vec<_> = organ
            .couplers
            .iter()
            .filter(|c| c.source_manual == mid)
            .collect();
        if stops.is_empty() && couplers.is_empty() {
            continue;
        }

        let is_active = s.show_screen_keyboard && s.active_manual == mid;
        let mut items = col().gap(4.0);
        for st in stops {
            let sid = st.id;
            let on = s.is_stop_on(sid);
            items = items.child(switch_chip(
                k,
                format!("c-stop-{sid}"),
                &st.name,
                on,
                k.c.text_accent,
                move |s: &mut AppState| s.toggle_stop(sid),
            ));
        }
        for c in couplers {
            let cid = c.id;
            let on = s.is_coupler_on(cid);
            items = items.child(switch_chip(
                k,
                format!("c-coup-{cid}"),
                &c.name,
                on,
                k.c.info.icon,
                move |s: &mut AppState| s.toggle_coupler(cid),
            ));
        }

        let mut div_pistons = row().gap(4.0).center_y();
        for slot in 0..crate::config::USER_DIVISIONAL_SLOTS {
            let filled = s
                .user_memory
                .divisionals
                .get(&mid)
                .and_then(|v| v.get(slot))
                .is_some_and(|c| c.is_some());
            div_pistons = div_pistons.child(
                Button::new(format!("D{}", slot + 1))
                    .variant(if filled {
                        ButtonVariant::Outline
                    } else {
                        ButtonVariant::Ghost
                    })
                    .control_size(ControlSize::Small)
                    .on_press(move |s: &mut AppState| s.press_divisional(mid, slot))
                    .build(k)
                    .key(format!("div-{mid}-p-{slot}")),
            );
        }

        divisions = divisions.child(
            col()
                .key(format!("c-div-{mid}"))
                .w(238.0)
                .px(12.0)
                .py(12.0)
                .gap(8.0)
                .radius(10.0)
                .fill(k.c.surface_raised_base)
                .border(
                    1.0,
                    if is_active {
                        k.c.text_accent.alpha(0.55)
                    } else {
                        k.c.border_weak
                    },
                )
                .child(
                    row()
                        .w_full()
                        .center_y()
                        .gap(6.0)
                        .child(
                            text(manual.name.clone())
                                .font(k.ty.ui_medium)
                                .color(if is_active {
                                    k.c.text_accent
                                } else {
                                    k.c.text_base
                                })
                                .grow(1.0)
                                .truncate()
                                .role("button")
                                .on_press(move |s: &mut AppState| s.active_manual = mid),
                        )
                        .child(
                            IconButton::new(&icons::MIDI)
                                .control_size(ControlSize::Small)
                                .variant(IconButtonVariant::GhostMuted)
                                .help(format!("Assign keyboard to {mname}"))
                                .on_press(move |s: &mut AppState| {
                                    s.open_midi_sheet(MidiLearnTarget::Manual(mid), mname.clone())
                                })
                                .build(k),
                        ),
                )
                .child(div_pistons)
                .child(items),
        );
    }

    content = content.child(divisions);

    col()
        .key("console-tab")
        .w_full()
        .h_full()
        .fill(k.c.bg_base)
        .child(
            el().key("console-scroll")
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .scroll(ScrollSpec::default())
                .child(content),
        )
        .children(s.show_screen_keyboard.then(|| keyboard_dock(s, k, organ)))
}

fn switch_chip(
    k: &Kit,
    key: String,
    label: &str,
    on: bool,
    accent: Color,
    on_press: impl Fn(&mut AppState) + 'static,
) -> El {
    row()
        .key(key)
        .w_full()
        .h(30.0)
        .px(10.0)
        .gap(8.0)
        .center_y()
        .radius(6.0)
        .fill(if on {
            accent.alpha(0.18)
        } else {
            k.c.surface_base
        })
        .border(
            1.0,
            if on {
                accent.alpha(0.6)
            } else {
                k.c.border_weak
            },
        )
        .hover_fill(if on { accent.alpha(0.26) } else { k.c.hover })
        .role("switch")
        .checked(on)
        .focusable(true)
        .on_press(on_press)
        .child(style::dot(if on { accent } else { k.c.border_base }, 7.0))
        .child(
            text(label.to_owned())
                .font(if on { k.ty.ui_medium } else { k.ty.ui })
                .color(k.c.text_base)
                .truncate(),
        )
}

fn keyboard_dock(s: &AppState, k: &Kit, organ: &OrganDefinition) -> El {
    let mut manual_tabs = row().gap(4.0).center_y();
    for m in &organ.manuals {
        let mid = m.id;
        let active = s.active_manual == mid;
        manual_tabs = manual_tabs.child(
            Button::new(m.name.clone())
                .variant(if active {
                    ButtonVariant::Submit
                } else {
                    ButtonVariant::Ghost
                })
                .control_size(ControlSize::Small)
                .on_press(move |s: &mut AppState| s.active_manual = mid)
                .build(k)
                .key(format!("kb-m-{mid}")),
        );
    }

    let base_midi = ((s.keyboard_octave as i32 + 1) * 12).clamp(24, 84) as u8;
    let note_names = [
        ("C", false),
        ("C#", true),
        ("D", false),
        ("D#", true),
        ("E", false),
        ("F", false),
        ("F#", true),
        ("G", false),
        ("G#", true),
        ("A", false),
        ("A#", true),
        ("B", false),
    ];

    let mut keys = row().gap(2.0).items_start();
    for semi in 0..25u8 {
        let midi = (base_midi + semi).min(127);
        let (name, sharp) = note_names[(semi % 12) as usize];
        let oct = (midi as i32 / 12) - 1;
        let held = s.held_ui_notes.contains(&midi) || s.active_midi_notes_ui.contains(&midi);
        let fill = if held {
            k.c.text_accent
        } else if sharp {
            k.c.bg_deep
        } else {
            k.c.surface_raised_base
        };
        let fg = if held {
            k.c.bg_deep
        } else if sharp {
            k.c.text_muted
        } else {
            k.c.text_base
        };
        keys = keys.child(
            col()
                .key(format!("kb-key-{midi}"))
                .w(if sharp { 24.0 } else { 32.0 })
                .h(if sharp { 42.0 } else { 62.0 })
                .pb(4.0)
                .justify_end()
                .items_center()
                .radius(4.0)
                .fill(fill)
                .border(1.0, k.c.border_weak)
                .hover_fill(if held {
                    k.c.text_accent
                } else {
                    k.c.surface_hover
                })
                .role("button")
                .focusable(true)
                .on_press(move |s: &mut AppState| {
                    if s.held_ui_notes.contains(&midi) {
                        s.ui_note_up(midi);
                    } else {
                        s.ui_note_down(midi);
                    }
                })
                .child(
                    text(if semi % 12 == 0 {
                        format!("{name}{oct}")
                    } else {
                        name.to_owned()
                    })
                    .font(k.ty.text_xsmall)
                    .color(fg),
                ),
        );
    }

    col()
        .key("keyboard-dock")
        .w_full()
        .px(16.0)
        .py(10.0)
        .gap(8.0)
        .fill(k.c.bg_deep)
        .border_sides([1.0, 0.0, 0.0, 0.0], k.c.border_weak)
        .child(
            row()
                .w_full()
                .center_y()
                .gap(8.0)
                .child(manual_tabs)
                .child(el().grow(1.0))
                .child(
                    text(format!("Octave {} · Press A–K to play", s.keyboard_octave))
                        .font(k.ty.text_xsmall)
                        .color(k.c.text_muted),
                )
                .child(
                    Button::new("Lower")
                        .variant(ButtonVariant::Ghost)
                        .control_size(ControlSize::Small)
                        .on_press(|s: &mut AppState| {
                            s.keyboard_octave = (s.keyboard_octave - 1).max(1)
                        })
                        .build(k),
                )
                .child(
                    Button::new("Higher")
                        .variant(ButtonVariant::Ghost)
                        .control_size(ControlSize::Small)
                        .on_press(|s: &mut AppState| {
                            s.keyboard_octave = (s.keyboard_octave + 1).min(6)
                        })
                        .build(k),
                ),
        )
        .child(keys)
}
