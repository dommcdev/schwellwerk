//! Top-level views, overlays (loading card, guided MIDI sheet), and file dialogs.

pub mod console;
pub mod diagnostics;
pub mod dialogs;
pub mod library;
pub mod midi_sheet;
pub mod panel_view;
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
        title: "Choose Room Recording".into(),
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

    let bar = toolbar::view(s, cx, k, &mut layer);
    let dock = workspace_view::view(s, cx, &mut layer);
    let foot = alert_footer(s, k);
    midi_sheet::view(s, k, &mut layer);
    dialogs::loading_card(s, k, &mut layer);

    let root = col()
        .key("root")
        .w_full()
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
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

/// Conditional alert strip — completely absent during normal use, surfacing only
/// actionable errors, audio dropouts, or active one-press MIDI learning.
fn alert_footer(s: &AppState, k: &rune_kit::Kit) -> Option<El> {
    let has_dropouts = s.session.is_some()
        && (s.telemetry.deadline_misses > 0 || s.telemetry.stream_underruns > 0);
    if s.error_message.is_none() && s.control_learn.is_none() && !has_dropouts {
        return None;
    }

    let mut bar = row()
        .key("alert-footer")
        .w_full()
        .h(30.0)
        .px(14.0)
        .gap(12.0)
        .center_y()
        .fill(k.c.bg_deep)
        .border_sides([1.0, 0.0, 0.0, 0.0], k.c.border_weak);

    if let Some((_, label, _)) = &s.control_learn {
        bar = bar
            .child(style::dot(k.c.text_accent, 7.0))
            .child(
                text(format!("Press a MIDI button or pedal to assign to {label}…"))
                    .font(k.ty.text_xsmall)
                    .color(k.c.text_base)
                    .grow(1.0)
                    .truncate(),
            )
            .child(
                row()
                    .key("footer-cancel-learn")
                    .h(22.0)
                    .px(8.0)
                    .center_y()
                    .radius(5.0)
                    .hover_fill(k.c.hover)
                    .role("button")
                    .focusable(true)
                    .on_press(|s: &mut AppState| s.cancel_control_midi_learn())
                    .child(
                        text("Cancel")
                            .font(k.ty.text_xsmall_medium)
                            .color(k.c.text_muted),
                    ),
            );
        return Some(bar);
    }

    if let Some(err) = &s.error_message {
        bar = bar
            .child(style::dot(Color::srgb(style::BAD), 7.0))
            .child(
                text(err.clone())
                    .font(k.ty.text_xsmall)
                    .color(Color::srgb(style::BAD))
                    .grow(1.0)
                    .truncate(),
            )
            .child(
                row()
                    .key("footer-open-diag")
                    .h(22.0)
                    .px(8.0)
                    .center_y()
                    .radius(5.0)
                    .hover_fill(k.c.hover)
                    .role("button")
                    .focusable(true)
                    .on_press(|s: &mut AppState, tx: &mut Tx| s.open_tab(Tab::Diagnostics, tx))
                    .child(
                        text("Diagnostics")
                            .font(k.ty.text_xsmall_medium)
                            .color(k.c.text_muted),
                    ),
            )
            .child(
                row()
                    .key("footer-dismiss-err")
                    .h(22.0)
                    .px(8.0)
                    .center_y()
                    .radius(5.0)
                    .hover_fill(k.c.hover)
                    .role("button")
                    .focusable(true)
                    .on_press(|s: &mut AppState| s.error_message = None)
                    .child(
                        text("Dismiss")
                            .font(k.ty.text_xsmall)
                            .color(k.c.text_muted),
                    ),
            );
        return Some(bar);
    }

    bar = bar
        .child(style::dot(k.c.text_accent, 7.0))
        .child(
            text("Audio dropouts detected")
                .font(k.ty.text_xsmall)
                .color(k.c.text_accent)
                .grow(1.0)
                .truncate(),
        )
        .child(
            row()
                .key("footer-dropout-fix")
                .h(22.0)
                .px(8.0)
                .center_y()
                .radius(5.0)
                .hover_fill(k.c.hover)
                .role("button")
                .focusable(true)
                .on_press(|s: &mut AppState, tx: &mut Tx| s.open_settings("audio", tx))
                .child(
                    text("Adjust speed")
                        .font(k.ty.text_xsmall_medium)
                        .color(k.c.text_accent),
                ),
        );
    Some(bar)
}
