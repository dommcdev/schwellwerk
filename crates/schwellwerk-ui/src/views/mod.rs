//! Top-level views and native file dialog helpers for Schwellwerk.

pub mod console;
pub mod diagnostics;
pub mod library;
pub mod settings;
pub mod stops;
pub mod toolbar;
pub mod workspace_view;

use crate::state::AppState;
use crate::style;
use rune::{Color, Cx, El, Tx, col, row, text};
use std::path::PathBuf;

pub fn open_organ_dialog(s: &AppState, tx: &mut Tx) {
    let dir = s
        .config
        .organ_search_dirs
        .iter()
        .find(|d| d.is_dir())
        .cloned()
        .or_else(|| Some(s.xdg.organs_dir()).filter(|d| d.is_dir()));
    let options = rune::FileDialogOptions {
        title: "Open Hauptwerk Organ Definition".into(),
        directory: dir,
        ..Default::default()
    }
    .filter(
        "Hauptwerk Organ XML",
        &["Organ_Hauptwerk_xml", "CustomOrgan_Hauptwerk_xml", "xml"],
    );
    tx.open_file(options, |s: &mut AppState, result, _tx| {
        if let Ok(Some(path)) = result {
            s.start_load_organ(path);
        }
    });
}

pub fn pick_organ_folder_dialog(s: &AppState, tx: &mut Tx) {
    let dir = s
        .config
        .organ_search_dirs
        .first()
        .cloned()
        .filter(|d| d.is_dir());
    let options = rune::FileDialogOptions {
        title: "Add Organ Library Folder".into(),
        directory: dir,
        ..Default::default()
    };
    tx.open_folder(options, |s: &mut AppState, result, _tx| {
        if let Ok(Some(path)) = result {
            s.add_search_dir(path);
        }
    });
}

pub fn pick_ir_file_dialog(s: &AppState, tx: &mut Tx) {
    let dir = s
        .config
        .custom_ir_path
        .as_ref()
        .and_then(|p| p.parent().map(|x| x.to_path_buf()))
        .filter(|d| d.is_dir())
        .or_else(|| Some(s.xdg.ir_dir()).filter(|d| d.is_dir()));
    let options = rune::FileDialogOptions {
        title: "Choose Stereo Room Impulse Response (WAV)".into(),
        directory: dir,
        ..Default::default()
    }
    .filter("WAV Impulse Response", &["wav", "WAV"]);
    tx.open_file(options, |s: &mut AppState, result, _tx| {
        if let Ok(Some(path)) = result {
            s.set_custom_ir_path(Some(path));
        }
    });
}

pub fn view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    let k = style::kit(cx.system_dark());
    let mut layer = Vec::new();

    let bar = toolbar::view(s, k, &mut layer);
    let dock = workspace_view::view(s, cx, &mut layer);
    let foot = status_footer(s, k);

    let root = col()
        .key("root")
        .w_full()
        .h_full()
        .fill(k.c.bg_base)
        .on_drop_files(|s: &mut AppState, paths: &[PathBuf], _tx: &mut Tx| {
            if let Some(p) = paths.iter().find(|p| {
                p.extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| {
                        let l = e.to_ascii_lowercase();
                        l == "xml" || l.contains("hauptwerk")
                    })
            }) {
                s.start_load_organ(p.clone());
            }
        })
        .child(bar)
        .child(dock.grow(1.0).min_h(0.0))
        .child(foot);

    rune_kit::root(root, layer)
}

fn status_footer(s: &AppState, k: &rune_kit::Kit) -> El {
    let mut left = row().gap(10.0).center_y().grow(1.0).min_w(0.0);
    if let Some(err) = &s.error_message {
        left = left
            .child(style::dot(Color::srgb(style::BAD), 7.0))
            .child(
                text(err.clone())
                    .font(k.ty.text_xsmall)
                    .color(Color::srgb(style::BAD))
                    .truncate(),
            );
    } else if let Some(loading) = &s.loading_label {
        left = left
            .child(style::dot(k.c.text_accent, 7.0))
            .child(
                text(loading.clone())
                    .font(k.ty.text_xsmall)
                    .color(k.c.text_accent)
                    .truncate(),
            );
    } else if let Some(msg) = &s.status_message {
        left = left.child(
            text(msg.clone())
                .font(k.ty.text_xsmall)
                .color(k.c.text_muted)
                .truncate(),
        );
    } else {
        left = left.child(
            text("Ready — Ctrl+O open organ · Ctrl+L library · Ctrl+, settings · A–K play · Space panic")
                .font(k.ty.text_xsmall)
                .color(k.c.text_faint)
                .truncate(),
        );
    }

    let mut right = row().gap(14.0).center_y();
    if let Some(sess) = &s.session {
        let t = s.telemetry;
        let voices = t.active_sustain_voices + t.active_release_voices;
        let budget_us = if t.sample_rate > 0 {
            (t.buffer_frames as f64 * 1_000_000.0 / t.sample_rate as f64) as u32
        } else {
            2666
        };
        let stat = |label: String, color: Color| {
            text(label).font(k.ty.text_xsmall).color(color)
        };
        right = right
            .child(stat(format!("{voices} voices"), k.c.text_muted))
            .child(stat(format!("{} streams", t.active_stream_slots), k.c.text_muted))
            .child(stat(
                format!("{:.0} Pa", t.primary_chest_pressure_pa),
                if s.config.wind_enabled {
                    k.c.text_accent
                } else {
                    k.c.text_faint
                },
            ))
            .child(stat(
                format!("{} / {} µs", t.callback_last_us, budget_us),
                if t.deadline_misses > 0 {
                    Color::srgb(style::BAD)
                } else {
                    k.c.text_muted
                },
            ))
            .child(stat(
                format!("{:.0} MB RAM", s.resident_mb),
                k.c.text_faint,
            ))
            .child(stat(sess.device_name.clone(), k.c.text_faint));
    }

    row()
        .key("status-footer")
        .w_full()
        .h(26.0)
        .px(12.0)
        .gap(12.0)
        .center_y()
        .fill(k.c.bg_deep)
        .border_sides([1.0, 0.0, 0.0, 0.0], k.c.border_weak)
        .child(left)
        .child(right)
}
