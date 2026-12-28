//! Photorealistic graphical organ console view.
//!
//! Renders the organ sample set's own console artwork (GrandOrgue `.organ` panels
//! or Hauptwerk XML `DisplayPage`s) aspect-preserved to fill the viewport, with
//! per-control `rune::memo` caching so clicking a drawstop or playing a key only
//! rebuilds that single control.

use crate::state::{AppState, MidiLearnTarget};
use crate::style;
use rune::{Color, Cx, Drag, El, Phase, PointerEvent, Tx, WheelEvent, col, el, memo, row, text};
use rune_kit::Kit;
use schwellwerk_core::{ConsolePanelDefinition, PanelControlDefinition, PanelControlTarget};
use schwellwerk_engine::MidiControlAction;
use std::collections::HashMap;
use std::path::PathBuf;

/// Aspect-preserving scale factor that fits `panel` as large as possible inside `space`.
pub fn fit_scale(space: [f32; 2], panel: &ConsolePanelDefinition) -> f32 {
    if panel.width <= 0.0 || panel.height <= 0.0 || space[0] <= 0.0 || space[1] <= 0.0 {
        return 1.0;
    }
    (space[0] / panel.width)
        .min(space[1] / panel.height)
        .clamp(0.15, 4.0)
}

fn control_image_path<'a>(
    s: &AppState,
    ctrl: &'a PanelControlDefinition,
) -> Option<&'a PathBuf> {
    match ctrl.target {
        PanelControlTarget::Enclosure(eid) => {
            if ctrl.stage_images.is_empty() {
                ctrl.image_off.as_ref().or(ctrl.image_on.as_ref())
            } else {
                let v = s.enclosure_value(eid).clamp(0.0, 1.0);
                let idx = ((v * (ctrl.stage_images.len() - 1) as f32).round() as usize)
                    .min(ctrl.stage_images.len() - 1);
                ctrl.stage_images.get(idx)
            }
        }
        _ => {
            if s.is_panel_control_on(&ctrl.target) {
                ctrl.image_on.as_ref().or(ctrl.image_off.as_ref())
            } else {
                ctrl.image_off.as_ref().or(ctrl.image_on.as_ref())
            }
        }
    }
}

fn control_state_key(s: &AppState, ctrl: &PanelControlDefinition) -> u16 {
    match ctrl.target {
        PanelControlTarget::Enclosure(eid) => {
            if ctrl.stage_images.is_empty() {
                0
            } else {
                let v = s.enclosure_value(eid).clamp(0.0, 1.0);
                ((v * (ctrl.stage_images.len() - 1) as f32).round() as u16)
                    .min(ctrl.stage_images.len().saturating_sub(1) as u16)
            }
        }
        _ => u16::from(s.is_panel_control_on(&ctrl.target)),
    }
}

fn control_bounds(
    ctrl: &PanelControlDefinition,
    pixels_map: &HashMap<PathBuf, rune::Pixels>,
) -> (f32, f32, f32, f32) {
    let sample_path = ctrl
        .image_off
        .as_ref()
        .or(ctrl.image_on.as_ref())
        .or_else(|| ctrl.stage_images.first());
    let (nat_w, nat_h) = sample_path
        .and_then(|p| pixels_map.get(p))
        .map(|px| {
            let (w, h) = px.size();
            (w as f32, h as f32)
        })
        .unwrap_or((32.0, 32.0));
    let w = ctrl.width.unwrap_or(nat_w);
    let h = ctrl.height.unwrap_or(nat_h);
    (ctrl.x, ctrl.y, w, h)
}

fn hit_control<'a>(
    panel: &'a ConsolePanelDefinition,
    pixels_map: &HashMap<PathBuf, rune::Pixels>,
    px: f32,
    py: f32,
) -> Option<&'a PanelControlDefinition> {
    // Controls are sorted ascending by `z_order`; walk in reverse so top controls (e.g. sharps) win.
    for ctrl in panel.controls.iter().rev() {
        let (x, y, w, h) = control_bounds(ctrl, pixels_map);
        let (hx, hy, hw, hh) = if let Some(hr) = ctrl.hit_rect {
            (x + hr.x, y + hr.y, hr.width, hr.height)
        } else {
            (x, y, w, h)
        };
        if px >= hx && px <= hx + hw && py >= hy && py <= hy + hh {
            return Some(ctrl);
        }
    }
    None
}

/// Subtle top switcher strip shown only when the organ has multiple artwork panels
/// or to switch between the organ's graphical console and the clean Controls view.
pub fn console_mode_strip(s: &AppState, k: &Kit) -> Option<El> {
    let organ = s.organ.as_ref()?;
    if organ.panels.is_empty() {
        return None;
    }

    let mut pills = row().gap(2.0).center_y().px(3.0).py(3.0).radius(8.0).fill(k.c.surface_base);

    for (idx, panel) in organ.panels.iter().enumerate() {
        let active = !s.console_mode_controls && s.active_panel_index == idx;
        pills = pills.child(
            row()
                .key(format!("console-panel-btn-{idx}"))
                .h(24.0)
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
                .on_press(move |s: &mut AppState| {
                    s.console_mode_controls = false;
                    s.active_panel_index = idx;
                    s.panel_zoom = 1.0;
                    s.panel_pan = [0.0, 0.0];
                })
                .child(
                    text(panel.name.clone())
                        .font(if active { k.ty.text_small_medium } else { k.ty.text_small })
                        .color(if active { k.c.text_base } else { k.c.text_muted }),
                ),
        );
    }

    let controls_active = s.console_mode_controls;
    pills = pills.child(
        row()
            .key("console-mode-controls-btn")
            .h(24.0)
            .px(10.0)
            .center_y()
            .radius(6.0)
            .fill(if controls_active {
                k.c.surface_raised_base
            } else {
                Color::TRANSPARENT
            })
            .hover_fill(if controls_active {
                k.c.surface_raised_base
            } else {
                k.c.hover
            })
            .role("tab")
            .a11y_selected(controls_active)
            .focusable(true)
            .on_press(|s: &mut AppState| {
                s.console_mode_controls = true;
            })
            .child(
                text("Controls")
                    .font(if controls_active {
                        k.ty.text_small_medium
                    } else {
                        k.ty.text_small
                    })
                    .color(if controls_active {
                        k.c.text_base
                    } else {
                        k.c.text_muted
                    }),
            ),
    );

    let zoom_controls = (!s.console_mode_controls).then(|| {
        let zoomed = s.panel_zoom > 1.02;
        row()
            .gap(4.0)
            .center_y()
            .children(zoomed.then(|| {
                row()
                    .key("panel-zoom-fit")
                    .h(24.0)
                    .px(8.0)
                    .center_y()
                    .radius(6.0)
                    .fill(k.c.surface_base)
                    .hover_fill(k.c.hover)
                    .role("button")
                    .focusable(true)
                    .help("Reset zoom to fit window")
                    .on_press(|s: &mut AppState| {
                        s.panel_zoom = 1.0;
                        s.panel_pan = [0.0, 0.0];
                    })
                    .child(
                        text(format!("{}% · Fit", (s.panel_zoom * 100.0).round() as u32))
                            .font(k.ty.text_xsmall_medium)
                            .color(k.c.text_muted),
                    )
            }))
    });

    Some(
        row()
            .key("console-mode-strip")
            .w_full()
            .h(38.0)
            .px(14.0)
            .gap(12.0)
            .center_y()
            .fill(k.c.bg_deep)
            .border_sides([0.0, 0.0, 1.0, 0.0], k.c.border_weak)
            .child(el().grow(1.0))
            .child(pills)
            .child(
                row()
                    .grow(1.0)
                    .justify_end()
                    .center_y()
                    .children(zoom_controls),
            ),
    )
}

/// Render the active graphical console panel, aspect-fitted to the available viewport.
pub fn view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    let k = style::kit(cx.system_dark());
    let Some(organ) = &s.organ else {
        return el();
    };
    let panel_idx = s.active_panel_index.min(organ.panels.len().saturating_sub(1));
    let Some(panel) = organ.panels.get(panel_idx) else {
        return el();
    };

    let area_key = "console-artwork-viewport";
    let space = cx.layout_size(area_key).unwrap_or([panel.width, panel.height]);
    let base_scale = fit_scale(space, panel);
    let zoom = s.panel_zoom.clamp(1.0, 3.0);
    let scale = base_scale * zoom;
    let cw = (panel.width * scale).max(1.0);
    let ch = (panel.height * scale).max(1.0);
    let scale_bits = scale.to_bits();
    let pix_ver = s.panel_pixels_version;

    // Clamp pan so the console artwork never drifts offscreen.
    let max_pan_x = ((cw - space[0]) * 0.5).max(0.0);
    let max_pan_y = ((ch - space[1]) * 0.5).max(0.0);
    let pan_x = s.panel_pan[0].clamp(-max_pan_x, max_pan_x);
    let pan_y = s.panel_pan[1].clamp(-max_pan_y, max_pan_y);
    let origin_x = (space[0] - cw) * 0.5 + pan_x;
    let origin_y = (space[1] - ch) * 0.5 + pan_y;

    // 1. Background layers (memoized together)
    let bg_el = memo(
        format!("panel-bg-{panel_idx}"),
        (panel_idx, scale_bits, pix_ver),
        || {
            let mut layer = el().absolute(0.0, 0.0).size(cw, ch);
            for bg in &panel.backgrounds {
                if let Some(px) = s.panel_pixels.get(&bg.path) {
                    let (nw, nh) = px.size();
                    let w = bg.width.unwrap_or(nw as f32) * scale;
                    let h = bg.height.unwrap_or(nh as f32) * scale;
                    layer = layer.child(
                        el().absolute(bg.x * scale, bg.y * scale)
                            .size(w, h)
                            .pixels(px),
                    );
                }
            }
            layer
        },
    );

    let mut canvas = el()
        .key(format!("panel-canvas-{panel_idx}"))
        .size(cw, ch)
        .clip_rounded(0.0)
        .child(bg_el);

    // 2. Interactive controls (each memoized independently on its own engaged/stage state)
    for (ci, ctrl) in panel.controls.iter().enumerate() {
        let state_key = control_state_key(s, ctrl);
        canvas = canvas.child(memo(
            format!("panel-{panel_idx}-c{ci}"),
            (state_key, scale_bits, pix_ver),
            || {
                let Some(path) = control_image_path(s, ctrl) else {
                    return el();
                };
                let Some(px) = s.panel_pixels.get(path) else {
                    return el();
                };
                let (nw, nh) = px.size();
                let w = ctrl.width.unwrap_or(nw as f32) * scale;
                let h = ctrl.height.unwrap_or(nh as f32) * scale;
                let base = el()
                    .absolute(ctrl.x * scale, ctrl.y * scale)
                    .size(w, h)
                    .pixels(px);
                if let Some(lbl) = &ctrl.overlay_text {
                    let fs = (h * 0.38).clamp(8.0, 14.0);
                    let txt_col = ctrl
                        .overlay_color
                        .map(|[r, g, b]| Color::srgb_u8(r, g, b))
                        .unwrap_or_else(|| Color::srgb(0x141414));
                    base.child(
                        col()
                            .w_full()
                            .h_full()
                            .center()
                            .child(
                                text(lbl.clone())
                                    .font(rune::TextStyle::new(fs, 600.0))
                                    .color(txt_col),
                            ),
                    )
                } else {
                    base
                }
            },
        ));
    }

    // 3. Mouse, drag, scroll-wheel, and right-click MIDI Learn handlers
    let canvas = canvas
        .on_drag(move |s: &mut AppState, d: &mut Drag, _tx: &mut Tx| {
            let px = d.x / scale;
            let py = d.y / scale;
            match d.phase {
                Phase::Down => {
                    let hit = s
                        .organ
                        .as_ref()
                        .and_then(|o| o.panels.get(panel_idx))
                        .and_then(|p| hit_control(p, &s.panel_pixels, px, py))
                        .map(|c| c.target.clone());
                    if let Some(target) = hit {
                        match target {
                            PanelControlTarget::ManualKey {
                                manual_id,
                                midi_note,
                            } => {
                                s.panel_note_down(manual_id, midi_note);
                                s.active_panel_drag_key = Some((manual_id, midi_note));
                            }
                            PanelControlTarget::Enclosure(eid) => {
                                let start_val = s.enclosure_value(eid);
                                s.active_panel_drag_enclosure = Some((eid, d.y, start_val));
                            }
                            other => s.activate_panel_control(&other),
                        }
                    } else if s.panel_zoom > 1.02 {
                        s.active_panel_pan_drag = Some(([d.x, d.y], s.panel_pan));
                    }
                }
                Phase::Move => {
                    if let Some((start_pt, start_pan)) = s.active_panel_pan_drag {
                        s.panel_pan = [
                            (start_pan[0] + (d.x - start_pt[0])).clamp(-max_pan_x, max_pan_x),
                            (start_pan[1] + (d.y - start_pt[1])).clamp(-max_pan_y, max_pan_y),
                        ];
                    } else if let Some((eid, start_y, start_val)) = s.active_panel_drag_enclosure {
                        let delta = (start_y - d.y) / (90.0 * scale.max(0.4));
                        s.set_enclosure(eid, (start_val + delta).clamp(0.0, 1.0));
                    } else if let Some(prev_key) = s.active_panel_drag_key {
                        let next_key = s
                            .organ
                            .as_ref()
                            .and_then(|o| o.panels.get(panel_idx))
                            .and_then(|p| hit_control(p, &s.panel_pixels, px, py))
                            .and_then(|c| match c.target {
                                PanelControlTarget::ManualKey {
                                    manual_id,
                                    midi_note,
                                } => Some((manual_id, midi_note)),
                                _ => None,
                            });
                        if next_key != Some(prev_key) {
                            s.panel_note_up(prev_key.0, prev_key.1);
                            if let Some((m, n)) = next_key {
                                s.panel_note_down(m, n);
                            }
                            s.active_panel_drag_key = next_key;
                        }
                    }
                }
                Phase::Up => {
                    if let Some((m, n)) = s.active_panel_drag_key.take() {
                        s.panel_note_up(m, n);
                    }
                    s.active_panel_drag_enclosure = None;
                    s.active_panel_pan_drag = None;
                }
            }
        })
        .on_secondary_press_local(move |s: &mut AppState, p: PointerEvent, _tx: &mut Tx| {
            let px = p.x / scale;
            let py = p.y / scale;
            let hit = s
                .organ
                .as_ref()
                .and_then(|o| o.panels.get(panel_idx))
                .and_then(|pan| hit_control(pan, &s.panel_pixels, px, py))
                .map(|c| (c.target.clone(), c.label.clone()));
            if let Some((target, label)) = hit {
                match target {
                    PanelControlTarget::Stop(id) => {
                        s.start_control_midi_learn(MidiControlAction::ToggleStop(id), label);
                    }
                    PanelControlTarget::Coupler(id) => {
                        s.start_control_midi_learn(MidiControlAction::ToggleCoupler(id), label);
                    }
                    PanelControlTarget::Tremulant(id) => {
                        s.start_control_midi_learn(MidiControlAction::ToggleTremulant(id), label);
                    }
                    PanelControlTarget::Combination(cid) => {
                        if let Some(idx) = s
                            .organ
                            .as_ref()
                            .and_then(|o| o.combinations.iter().position(|c| c.id == cid))
                            && idx < 10
                        {
                            s.start_control_midi_learn(
                                MidiControlAction::GeneralPiston(idx as u8),
                                label,
                            );
                        }
                    }
                    PanelControlTarget::GeneralCancel => {
                        s.start_control_midi_learn(MidiControlAction::GeneralCancel, label);
                    }
                    PanelControlTarget::Enclosure(eid) => {
                        s.open_midi_sheet(MidiLearnTarget::Enclosure(eid), label);
                    }
                    PanelControlTarget::ManualKey { manual_id, .. } => {
                        let mname = s
                            .organ
                            .as_ref()
                            .and_then(|o| o.manual(manual_id))
                            .map(|m| m.name.clone())
                            .unwrap_or_else(|| format!("Manual {manual_id}"));
                        s.open_midi_sheet(MidiLearnTarget::Manual(manual_id), mname);
                    }
                    _ => {}
                }
            }
        })
        .on_wheel(move |s: &mut AppState, wheel: WheelEvent, _tx: &mut Tx| {
            if wheel.dy.abs() < 0.5 {
                return false;
            }
            let px = wheel.x / scale;
            let py = wheel.y / scale;
            let hit_enc = s
                .organ
                .as_ref()
                .and_then(|o| o.panels.get(panel_idx))
                .and_then(|pan| hit_control(pan, &s.panel_pixels, px, py))
                .and_then(|c| match c.target {
                    PanelControlTarget::Enclosure(eid) => Some(eid),
                    _ => None,
                });
            if let Some(eid) = hit_enc {
                let step = if wheel.dy < 0.0 { 0.05 } else { -0.05 };
                let cur = s.enclosure_value(eid);
                s.set_enclosure(eid, (cur + step).clamp(0.0, 1.0));
                return true;
            }
            // Wheel outside swell pedals zooms dense organ consoles smoothly (1.0× .. 3.0×).
            let factor = if wheel.dy < 0.0 { 1.12 } else { 1.0 / 1.12 };
            let next = (s.panel_zoom * factor).clamp(1.0, 3.0);
            s.panel_zoom = if next < 1.03 { 1.0 } else { next };
            if s.panel_zoom <= 1.0 {
                s.panel_pan = [0.0, 0.0];
            }
            true
        });

    let matte = if cx.system_dark() {
        Color::srgb(0x0E0E10)
    } else {
        k.c.bg_base
    };

    let viewport = el()
        .key(area_key)
        .w_full()
        .grow(1.0)
        .min_w(0.0)
        .min_h(0.0)
        .clip_rounded(0.0)
        .fill(matte)
        .child(canvas.absolute(origin_x, origin_y));

    col()
        .key("console-artwork-root")
        .w_full()
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .fill(matte)
        .children(console_mode_strip(s, k))
        .child(viewport)
}
