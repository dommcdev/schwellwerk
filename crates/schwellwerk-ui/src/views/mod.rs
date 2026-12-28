//! Top-level views, overlays (guided MIDI sheet), and plain-language file dialogs.

pub mod console;
pub mod diagnostics;
pub mod library;
pub mod midi_sheet;
pub mod settings;
pub mod stops;
pub mod toolbar;
pub mod workspace_view;

use crate::state::AppState;
use crate::style;
use crate::workspace::Tab;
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
        title: "Open Organ".into(),
        directory: dir,
        ..Default::default()
    }
    .filter(
        "Organ files",
        &[
            "Organ_Hauptwerk_xml",
            "CustomOrgan_Hauptwerk_xml",
            "organ",
            "orgue",
            "xml",
        ],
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
        title: "Add Organ Folder".into(),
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
        title: "Choose Room Recording (WAV)".into(),
        directory: dir,
        ..Default::default()
    }
    .filter("WAV audio", &["wav", "WAV"]);
    tx.open_file(options, |s: &mut AppState, result, _tx| {
        if let Ok(Some(path)) = result {
            s.set_custom_ir_path(Some(path));
        }
    });
}

pub fn pick_midi_file_dialog(_s: &AppState, tx: &mut Tx) {
    let options = rune::FileDialogOptions {
        title: "Play MIDI File".into(),
        ..Default::default()
    }
    .filter("MIDI files", &["mid", "midi", "MID", "MIDI"]);
    tx.open_file(options, |s: &mut AppState, result, _tx| {
        if let Ok(Some(path)) = result {
            s.load_and_play_midi(path);
        }
    });
}

pub fn view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    let k = style::kit(cx.system_dark());
    let mut layer = Vec::new();

    let bar = toolbar::view(s, k, &mut layer);
    let dock = workspace_view::view(s, cx, &mut layer);
    let foot = status_footer(s, k);
    midi_sheet::view(s, k, &mut layer);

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
                        l == "xml" || l == "organ" || l == "orgue" || l.contains("hauptwerk")
                    })
            }) {
                s.start_load_organ(p.clone());
            }
        })
        .child(bar)
        .child(dock.grow(1.0).min_h(0.0))
        .children(foot);

    rune_kit::root(root, layer)
}

/// Quiet, conditional status strip — stays completely out of the way while playing,
/// appearing only when loading, showing a brief confirmation, or reporting a real issue.
fn status_footer(s: &AppState, k: &rune_kit::Kit) -> Option<El> {
    let has_dropouts = s.session.is_some()
        && (s.telemetry.deadline_misses > 0 || s.telemetry.stream_underruns > 0);
    if s.error_message.is_none()
        && s.loading_label.is_none()
        && s.status_message.is_none()
        && !has_dropouts
    {
        return None;
    }

    let mut left = row().gap(8.0).center_y().grow(1.0).min_w(0.0);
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
    }

    let right = has_dropouts.then(|| {
        row()
            .key("footer-dropout-warn")
            .h(20.0)
            .px(8.0)
            .gap(6.0)
            .center_y()
            .radius(5.0)
            .hover_fill(k.c.hover)
            .role("button")
            .focusable(true)
            .help("Audio dropouts detected — open Audio settings to try a safer response speed")
            .on_press(|s: &mut AppState, tx: &mut Tx| s.open_settings("audio", tx))
            .child(style::dot(k.c.text_accent, 6.0))
            .child(
                text("Audio dropouts — adjust speed")
                    .font(k.ty.text_xsmall)
                    .color(k.c.text_accent),
            )
    });

    let diag_btn = s.error_message.is_some().then(|| {
        row()
            .key("footer-open-diag")
            .h(20.0)
            .px(8.0)
            .center_y()
            .radius(5.0)
            .hover_fill(k.c.hover)
            .role("button")
            .focusable(true)
            .on_press(|s: &mut AppState, tx: &mut Tx| s.open_tab(Tab::Diagnostics, tx))
            .child(
                text("Diagnostics")
                    .font(k.ty.text_xsmall)
                    .color(k.c.text_muted),
            )
    });

    Some(
        row()
            .key("status-footer")
            .w_full()
            .h(28.0)
            .px(12.0)
            .gap(12.0)
            .center_y()
            .fill(k.c.bg_deep)
            .border_sides([1.0, 0.0, 0.0, 0.0], k.c.border_weak)
            .child(left)
            .children(right)
            .children(diag_btn),
    )
}
