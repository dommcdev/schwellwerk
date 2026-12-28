//! Focused Stops view: all stops, couplers, and tremulants grouped cleanly by division,
//! with quiet trailing MIDI and voicing icon actions.

use crate::icons;
use crate::state::AppState;
use crate::style;
use crate::views::open_organ_dialog;
use rune::{Color, Cx, El, ScrollSpec, Tx, col, el, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, IconButton, IconButtonVariant, Kit, Slider};
use schwellwerk_core::{PipeVoicingOverride, RankId, RankVoicingOverride, StopKind};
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
                .min_w(46.0),
        )
}

fn voicing_drawer(s: &AppState, k: &Kit, rank_id: RankId) -> El {
    let rv = s.rank_voicing(rank_id);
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
                    text("Voicing")
                        .font(k.ty.text_xsmall_medium)
                        .color(k.c.text_muted)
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
            "Level",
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
                            .font(k.ty.text_xsmall_medium)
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
                "Level",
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
                "Tuning",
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
    midi_action: MidiControlAction,
    voicing_rank: Option<RankId>,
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
    let accent = k.c.text_accent;

    let toggle = row()
        .key(key)
        .grow(1.0)
        .min_w(0.0)
        .h(34.0)
        .px(10.0)
        .gap(8.0)
        .center_y()
        .radius(7.0)
        .fill(if on {
            accent.alpha(0.16)
        } else {
            Color::TRANSPARENT
        })
        .hover_fill(if on {
            accent.alpha(0.22)
        } else {
            k.c.hover
        })
        .role("switch")
        .checked(on)
        .focusable(true)
        .on_press(on_press)
        .child(style::dot(
            if on { accent } else { k.c.border_strong },
            7.0,
        ))
        .child(
            text(name.to_owned())
                .font(if on { k.ty.ui_medium } else { k.ty.ui })
                .color(if on { k.c.text_base } else { k.c.text_muted })
                .grow(1.0)
                .truncate(),
        );

    let midi_btn = IconButton::new(&icons::MIDI)
        .variant(IconButtonVariant::GhostMuted)
        .help(if listening {
            "Waiting for MIDI… Click to cancel"
        } else if has_midi {
            "MIDI assigned — click to reassign"
        } else {
            "Assign MIDI control"
        })
        .on_press(move |s: &mut AppState| {
            if listening {
                s.cancel_control_midi_learn();
            } else {
                s.start_control_midi_learn(midi_action, label_owned.clone());
            }
        })
        .build(k);

    let voice_btn = voicing_rank.map(|rid| {
        let open = s.voicing_open_rank == Some(rid);
        let modified = s.rank_voicing(rid) != RankVoicingOverride::default();
        row()
            .center_y()
            .gap(2.0)
            .children(modified.then(|| style::dot(accent, 5.0)))
            .child(
                IconButton::new(&icons::SLIDERS)
                    .variant(if open {
                        IconButtonVariant::Ghost
                    } else {
                        IconButtonVariant::GhostMuted
                    })
                    .help("Adjust stop sound")
                    .on_press(move |s: &mut AppState| {
                        s.voicing_open_rank = if open { None } else { Some(rid) };
                        s.voicing_pipe_index = 0;
                    })
                    .build(k),
            )
    });

    let line = row()
        .w_full()
        .gap(2.0)
        .center_y()
        .child(toggle)
        .child(midi_btn)
        .children(voice_btn);

    if let Some(rid) = voicing_rank
        && s.voicing_open_rank == Some(rid)
    {
        col().w_full().gap(6.0).child(line).child(voicing_drawer(s, k, rid))
    } else {
        line
    }
}

pub fn view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    let k = style::kit(cx.system_dark());
    let Some(organ) = &s.organ else {
        return col()
            .key("stops-empty")
            .w_full()
            .h_full()
            .min_w(0.0)
            .min_h(0.0)
            .center()
            .gap(12.0)
            .fill(k.c.bg_base)
            .child(style::dim_text(k, "Open an organ to see its stops."))
            .child(
                Button::new("Open organ…")
                    .variant(ButtonVariant::Submit)
                    .control_size(ControlSize::Small)
                    .on_press(|s: &mut AppState, tx: &mut Tx| open_organ_dialog(s, tx))
                    .build(k),
            );
    };

    let mut grid = row().w_full().gap(20.0).flex_wrap().items_start();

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

        let mut rows = col().w_full().gap(3.0);
        for sid in musical_stops {
            let Some(stop) = organ.stop(sid) else {
                continue;
            };
            let on = s.is_stop_on(sid);
            let rid = stop.mappings.first().map(|m| m.rank_id);
            rows = rows.child(control_row(
                s,
                k,
                format!("s-stop-{sid}"),
                &stop.name,
                on,
                MidiControlAction::ToggleStop(sid),
                rid,
                move |s: &mut AppState| s.toggle_stop(sid),
            ));
        }

        if !manual.couplers.is_empty() {
            rows = rows.child(el().w_full().h(1.0).my(4.0).fill(k.c.border_weak));
            for &cid in &manual.couplers {
                let Some(cp) = organ.couplers.iter().find(|c| c.id == cid) else {
                    continue;
                };
                let on = s.is_coupler_on(cid);
                rows = rows.child(control_row(
                    s,
                    k,
                    format!("s-coup-{cid}"),
                    &cp.name,
                    on,
                    MidiControlAction::ToggleCoupler(cid),
                    None,
                    move |s: &mut AppState| s.toggle_coupler(cid),
                ));
            }
        }

        grid = grid.child(
            col()
                .key(format!("s-div-{}", manual.id))
                .w(260.0)
                .gap(8.0)
                .child(
                    text(manual.name.clone())
                        .font(k.ty.body_medium)
                        .color(k.c.text_base)
                        .pl(10.0),
                )
                .child(rows),
        );
    }

    if !organ.tremulants.is_empty() {
        let mut rows = col().w_full().gap(3.0);
        for tr in &organ.tremulants {
            let tid = tr.id;
            let on = s.is_tremulant_on(tid);
            rows = rows.child(control_row(
                s,
                k,
                format!("s-trem-{tid}"),
                &tr.name,
                on,
                MidiControlAction::ToggleTremulant(tid),
                None,
                move |s: &mut AppState| s.toggle_tremulant(tid),
            ));
        }
        grid = grid.child(
            col()
                .key("s-div-trem")
                .w(260.0)
                .gap(8.0)
                .child(
                    text("Tremulants")
                        .font(k.ty.body_medium)
                        .color(k.c.text_base)
                        .pl(10.0),
                )
                .child(rows),
        );
    }

    let header = row()
        .w_full()
        .center_y()
        .child(style::page_title(k, "Stops"))
        .child(el().grow(1.0))
        .child(
            Button::new("General cancel")
                .variant(ButtonVariant::Outline)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut AppState| s.general_cancel())
                .build(k),
        );

    let body = col()
        .w_full()
        .max_w(1180.0)
        .px(28.0)
        .pt(24.0)
        .pb(48.0)
        .gap(20.0)
        .child(header)
        .child(grid);

    col()
        .key("stops")
        .w_full()
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .items_center()
        .fill(k.c.bg_base)
        .scroll(ScrollSpec::default())
        .child(body)
}
