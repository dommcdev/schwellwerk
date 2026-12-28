//! Stops & Voicing workbench: every stop, coupler, and tremulant grouped by division,
//! with live per-rank voicing (volume, tuning, brightness, release tail) and 1-click
//! MIDI button/tab assignment.

use crate::state::AppState;
use crate::style;
use rune::{Color, Cx, El, ScrollSpec, col, el, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit, Slider};
use schwellwerk_core::{PipeFamily, PipeVoicingOverride, RankId, RankVoicingOverride};
use schwellwerk_engine::MidiControlAction;

fn voicing_slider(
    k: &Kit,
    key: String,
    label: &str,
    value: f32,
    range: std::ops::RangeInclusive<f32>,
    step: f32,
    fmt_val: String,
    on_change: impl Fn(&mut AppState, f32, bool) + 'static,
) -> El {
    row()
        .w_full()
        .gap(8.0)
        .center_y()
        .child(
            text(label.to_owned())
                .font(k.ty.text_xsmall)
                .color(k.c.text_muted)
                .w(68.0),
        )
        .child(
            Slider::new(key, value)
                .range(range)
                .step(step)
                .width(120.0)
                .on_change(on_change)
                .build(k),
        )
        .child(
            text(fmt_val)
                .font(k.ty.text_xsmall)
                .color(k.c.text_base)
                .min_w(48.0),
        )
}

fn voicing_drawer(s: &AppState, k: &Kit, rank_id: RankId, family: PipeFamily) -> El {
    let rv = s.rank_voicing(rank_id);
    let fam_label = match family {
        PipeFamily::Flue => "Flue rank",
        PipeFamily::Reed => "Reed rank",
        PipeFamily::Percussion => "Percussion",
    };
    let is_modified = rv != RankVoicingOverride::default();

    let mut drawer = col()
        .w_full()
        .px(12.0)
        .py(10.0)
        .gap(6.0)
        .radius(8.0)
        .fill(k.c.surface_raised_base)
        .border(1.0, k.c.border_weak)
        .child(
            row()
                .w_full()
                .center_y()
                .child(
                    text(fam_label)
                        .font(k.ty.text_xsmall)
                        .color(k.c.text_faint)
                        .grow(1.0),
                )
                .children(is_modified.then(|| {
                    Button::new("Reset")
                        .variant(ButtonVariant::Ghost)
                        .control_size(ControlSize::Small)
                        .on_press(move |s: &mut AppState| {
                            s.set_rank_voicing(rank_id, RankVoicingOverride::default(), true);
                        })
                        .build(k)
                })),
        )
        .child(voicing_slider(
            k,
            format!("v-gain-{rank_id}"),
            "Volume",
            rv.gain_db,
            -12.0..=9.0,
            0.5,
            format!("{:+.1} dB", rv.gain_db),
            move |s, v, committed| {
                let mut next = s.rank_voicing(rank_id);
                next.gain_db = v;
                s.set_rank_voicing(rank_id, next, committed);
            },
        ))
        .child(voicing_slider(
            k,
            format!("v-tune-{rank_id}"),
            "Tuning",
            rv.tuning_cents as f32,
            -25.0..=25.0,
            0.5,
            format!("{:+.1} c", rv.tuning_cents),
            move |s, v, committed| {
                let mut next = s.rank_voicing(rank_id);
                next.tuning_cents = v as f64;
                s.set_rank_voicing(rank_id, next, committed);
            },
        ))
        .child(voicing_slider(
            k,
            format!("v-bright-{rank_id}"),
            "Brightness",
            rv.brightness_db,
            -9.0..=9.0,
            0.5,
            format!("{:+.1} dB", rv.brightness_db),
            move |s, v, committed| {
                let mut next = s.rank_voicing(rank_id);
                next.brightness_db = v;
                s.set_rank_voicing(rank_id, next, committed);
            },
        ))
        .child(voicing_slider(
            k,
            format!("v-rel-{rank_id}"),
            "Release",
            rv.release_gain_db,
            -9.0..=6.0,
            0.5,
            format!("{:+.1} dB", rv.release_gain_db),
            move |s, v, committed| {
                let mut next = s.rank_voicing(rank_id);
                next.release_gain_db = v;
                s.set_rank_voicing(rank_id, next, committed);
            },
        ));

    // Per-pipe fine voicing selector (individual pipe gain & tuning!)
    if let Some(rank) = s.organ.as_ref().and_then(|o| o.rank(rank_id))
        && !rank.pipes.is_empty()
    {
        let p_count = rank.pipes.len();
        let p_idx = (s.voicing_pipe_index as usize).min(p_count - 1);
        let pipe = &rank.pipes[p_idx];
        let pid = pipe.id;
        let pv = s.pipe_voicing(pid);
        let note_label = crate::state::format_midi_note(pipe.midi_note);
        let max_idx = (p_count - 1) as u16;
        drawer = drawer
            .child(el().w_full().h(1.0).fill(k.c.border_weak))
            .child(
                row()
                    .w_full()
                    .gap(4.0)
                    .center_y()
                    .child(
                        text(format!("Pipe {note_label}"))
                            .font(k.ty.text_xsmall)
                            .color(k.c.text_muted)
                            .grow(1.0),
                    )
                    .child(
                        Button::new("‹")
                            .variant(ButtonVariant::Ghost)
                            .control_size(ControlSize::Small)
                            .disabled(p_idx == 0)
                            .on_press(|s: &mut AppState| {
                                s.voicing_pipe_index = s.voicing_pipe_index.saturating_sub(1);
                            })
                            .build(k),
                    )
                    .child(
                        Button::new("›")
                            .variant(ButtonVariant::Ghost)
                            .control_size(ControlSize::Small)
                            .disabled(p_idx + 1 >= p_count)
                            .on_press(move |s: &mut AppState| {
                                s.voicing_pipe_index = (s.voicing_pipe_index + 1).min(max_idx);
                            })
                            .build(k),
                    )
                    .children((pv != PipeVoicingOverride::default()).then(|| {
                        Button::new("Reset")
                            .variant(ButtonVariant::Ghost)
                            .control_size(ControlSize::Small)
                            .on_press(move |s: &mut AppState| {
                                s.set_pipe_voicing(pid, PipeVoicingOverride::default(), true);
                            })
                            .build(k)
                    })),
            )
            .child(voicing_slider(
                k,
                format!("vp-gain-{rank_id}-{p_idx}"),
                "Pipe vol",
                pv.gain_db,
                -12.0..=9.0,
                0.5,
                format!("{:+.1} dB", pv.gain_db),
                move |s, v, committed| {
                    let mut next = s.pipe_voicing(pid);
                    next.gain_db = v;
                    s.set_pipe_voicing(pid, next, committed);
                },
            ))
            .child(voicing_slider(
                k,
                format!("vp-tune-{rank_id}-{p_idx}"),
                "Pipe tune",
                pv.tuning_cents as f32,
                -25.0..=25.0,
                0.5,
                format!("{:+.1} c", pv.tuning_cents),
                move |s, v, committed| {
                    let mut next = s.pipe_voicing(pid);
                    next.tuning_cents = v as f64;
                    s.set_pipe_voicing(pid, next, committed);
                },
            ));
    }

    drawer
}

fn control_row(
    s: &AppState,
    k: &Kit,
    key: String,
    name: &str,
    on: bool,
    accent: Color,
    midi_action: MidiControlAction,
    voicing_rank: Option<(RankId, PipeFamily)>,
    on_press: impl Fn(&mut AppState) + 'static,
) -> El {
    let listening = s
        .control_learn
        .as_ref()
        .is_some_and(|(a, _, _)| *a == midi_action);
    let has_midi = s
        .config
        .midi_control_bindings
        .iter()
        .any(|b| b.action == midi_action);
    let label_owned = name.to_owned();

    let chip = row()
        .key(key)
        .w_full()
        .h(32.0)
        .px(10.0)
        .gap(8.0)
        .center_y()
        .radius(7.0)
        .fill(if on {
            accent.alpha(0.18)
        } else {
            k.c.surface_base
        })
        .border(
            1.0,
            if listening {
                k.c.text_accent
            } else if on {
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
        .child(el().size(8.0, 8.0).radius(4.0).fill(if on {
            accent
        } else {
            k.c.border_base
        }))
        .child(
            text(name.to_owned())
                .font(if on { k.ty.ui_medium } else { k.ty.ui })
                .color(k.c.text_base)
                .truncate()
                .grow(1.0),
        );

    let midi_btn = Button::new(if listening {
        "…"
    } else if has_midi {
        "MIDI ✓"
    } else {
        "MIDI"
    })
    .variant(if listening {
        ButtonVariant::Submit
    } else {
        ButtonVariant::Ghost
    })
    .control_size(ControlSize::Small)
    .on_press(move |s: &mut AppState| {
        if listening {
            s.cancel_control_midi_learn();
        } else {
            s.start_control_midi_learn(midi_action, label_owned.clone());
        }
    })
    .build(k);

    let mut line = row().w_full().gap(4.0).center_y().child(chip.grow(1.0));
    if let Some((rank_id, _)) = voicing_rank {
        let open = s.voicing_open_rank == Some(rank_id);
        let modified = s.rank_voicing(rank_id) != RankVoicingOverride::default();
        line = line.child(
            Button::new(if modified { "Voice*" } else { "Voice" })
                .variant(if open {
                    ButtonVariant::Outline
                } else {
                    ButtonVariant::Ghost
                })
                .control_size(ControlSize::Small)
                .on_press(move |s: &mut AppState| {
                    s.voicing_open_rank = if s.voicing_open_rank == Some(rank_id) {
                        None
                    } else {
                        Some(rank_id)
                    };
                })
                .build(k),
        );
    }
    line = line.child(midi_btn);

    let mut wrapper = col().w_full().gap(4.0).child(line);
    if let Some((rank_id, family)) = voicing_rank
        && s.voicing_open_rank == Some(rank_id)
    {
        wrapper = wrapper.child(voicing_drawer(s, k, rank_id, family));
    }
    wrapper
}

pub fn view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    let k = style::kit(cx.system_dark());
    let Some(organ) = &s.organ else {
        return col()
            .key("stops-empty")
            .w_full()
            .h_full()
            .pt(60.0)
            .items_center()
            .child(style::dim_text(k, "No organ is loaded."));
    };

    let mut columns = row().w_full().gap(16.0).items_start().flex_wrap();
    for (di, m) in organ.manuals.iter().enumerate() {
        let mid = m.id;
        let mut chips = col().gap(5.0);
        let mut count = 0usize;

        for st in organ
            .stops
            .iter()
            .filter(|st| {
                st.kind == schwellwerk_core::StopKind::Musical
                    && st.manual_id == mid
                    && !st.mappings.is_empty()
            })
        {
            let sid = st.id;
            let on = s.is_stop_on(sid);
            let voicing_rank = st.mappings.first().map(|map| {
                let fam = organ
                    .rank(map.rank_id)
                    .map(|r| r.pipe_family)
                    .unwrap_or(PipeFamily::Flue);
                (map.rank_id, fam)
            });
            chips = chips.child(control_row(
                s,
                k,
                format!("st-stop-{sid}"),
                &st.name,
                on,
                k.c.text_accent,
                MidiControlAction::ToggleStop(sid),
                voicing_rank,
                move |s: &mut AppState| s.toggle_stop(sid),
            ));
            count += 1;
        }

        for c in organ.couplers.iter().filter(|c| c.source_manual == mid) {
            let cid = c.id;
            let on = s.is_coupler_on(cid);
            chips = chips.child(control_row(
                s,
                k,
                format!("st-coup-{cid}"),
                &c.name,
                on,
                k.c.info.icon,
                MidiControlAction::ToggleCoupler(cid),
                None,
                move |s: &mut AppState| s.toggle_coupler(cid),
            ));
            count += 1;
        }

        if count == 0 {
            continue;
        }

        columns = columns.child(
            col()
                .key(format!("st-div-{di}"))
                .w(290.0)
                .gap(8.0)
                .child(
                    text(m.name.clone())
                        .font(k.ty.text_small_medium)
                        .color(k.c.text_muted)
                        .pl(2.0),
                )
                .child(chips),
        );
    }

    if !organ.tremulants.is_empty() {
        let mut tchips = col().gap(5.0);
        for t in &organ.tremulants {
            let tid = t.id;
            let on = s.is_tremulant_on(tid);
            tchips = tchips.child(control_row(
                s,
                k,
                format!("st-trem-{tid}"),
                &t.name,
                on,
                k.c.warning.icon,
                MidiControlAction::ToggleTremulant(tid),
                None,
                move |s: &mut AppState| s.toggle_tremulant(tid),
            ));
        }
        columns = columns.child(
            col()
                .key("st-div-tremulants")
                .w(290.0)
                .gap(8.0)
                .child(
                    text("Tremulants")
                        .font(k.ty.text_small_medium)
                        .color(k.c.text_muted)
                        .pl(2.0),
                )
                .child(tchips),
        );
    }

    let body = col()
        .w_full()
        .px(28.0)
        .py(24.0)
        .gap(18.0)
        .child(
            row()
                .w_full()
                .center_y()
                .child(style::page_title(k, "Stops & Voicing").grow(1.0))
                .child(style::dim_text(
                    k,
                    "Click Voice to adjust rank level, tuning, brightness, or release tail live.",
                )),
        )
        .child(columns);

    el().key("stops")
        .w_full()
        .h_full()
        .fill(k.c.bg_base)
        .scroll(ScrollSpec::default())
        .child(body)
}
