//! Organ library tab (start page), following GNOME HIG empty states and boxed lists.

use crate::config::{OrganLibraryEntry, now_epoch_secs};
use crate::icons;
use crate::state::AppState;
use crate::style;
use crate::views;
use rune::{Cx, El, ScrollSpec, Tx, col, el, row, text, text_input};
use rune_kit::{Button, ButtonVariant, ControlSize, IconButton, IconButtonVariant, Kit};

const SEARCH_FROM: usize = 5;

fn ago(epoch: i64) -> String {
    if epoch <= 0 {
        return String::new();
    }
    let d = (now_epoch_secs() - epoch).max(0);
    match d {
        0..86_400 => "Today".into(),
        86_400..172_800 => "Yesterday".into(),
        172_800..2_592_000 => format!("{} days ago", d / 86_400),
        _ => format!("{} months ago", d / 2_592_000),
    }
}

fn organ_row(
    s: &AppState,
    k: &Kit,
    index: usize,
    entry: &OrganLibraryEntry,
    first: bool,
    last: bool,
) -> El {
    let loaded = s.organ_path.as_deref() == Some(entry.path.as_path());
    let usable = entry.exists();
    let busy = s.loading_label.is_some();
    let path_for_load = entry.path.clone();

    let title = row()
        .gap(8.0)
        .center_y()
        .child(
            text(entry.display_name())
                .font(k.ty.body_medium)
                .color(if usable { k.c.text_base } else { k.c.text_faint })
                .truncate(),
        )
        .children(loaded.then(|| style::badge(k, "Playing", k.c.text_accent)))
        .children((!usable).then(|| style::badge(k, "Missing", k.c.danger.icon)));

    let sub_text = if !entry.builder.is_empty() {
        entry.builder.clone()
    } else {
        style::shorten_home(&entry.path)
    };

    let words = col()
        .gap(2.0)
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .help(entry.path.display().to_string())
        .child(title)
        .child(
            text(sub_text)
                .font(k.ty.text_small)
                .color(k.c.text_muted)
                .truncate(),
        );

    let load_btn = Button::new(if loaded { "Reload" } else { "Play" })
        .variant(if loaded {
            ButtonVariant::Ghost
        } else {
            ButtonVariant::Outline
        })
        .disabled(!usable || busy)
        .on_press(move |s: &mut AppState| s.start_load_organ(path_for_load.clone()))
        .build(k);

    let small = |glyph: &'static rune::Icon, help: &str, disabled: bool| {
        IconButton::new(glyph)
            .control_size(ControlSize::Small)
            .variant(IconButtonVariant::GhostMuted)
            .help(help.to_owned())
            .disabled(disabled)
    };

    let fav_btn = Button::new(if entry.favorite { "★" } else { "☆" })
        .variant(ButtonVariant::Ghost)
        .control_size(ControlSize::Small)
        .on_press(move |s: &mut AppState| s.toggle_favorite_organ(index))
        .build(k)
        .help(if entry.favorite {
            "Remove from favorites"
        } else {
            "Mark as favorite"
        });

    let more = row()
        .gap(0.0)
        .center_y()
        .group_opacity(0.0, 1.0)
        .child(fav_btn)
        .child(
            small(&icons::ARROW_UP, "Move up", first)
                .on_press(move |s: &mut AppState| {
                    s.config.move_library_entry(index, index.saturating_sub(1));
                    s.save_config();
                })
                .build(k),
        )
        .child(
            small(&icons::ARROW_DOWN, "Move down", last)
                .on_press(move |s: &mut AppState| {
                    s.config.move_library_entry(index, index + 1);
                    s.save_config();
                })
                .build(k),
        )
        .child(
            small(&icons::TRASH, "Remove from library", loaded)
                .on_press(move |s: &mut AppState| {
                    s.config.remove_library_entry(index);
                    s.save_config();
                })
                .build(k),
        );

    row()
        .key(format!("organ-{index}"))
        .w_full()
        .min_h(60.0)
        .px(16.0)
        .py(10.0)
        .gap(16.0)
        .center_y()
        .hover_group()
        .hover_fill(k.c.hover)
        .child(words)
        .child(
            text(ago(entry.last_used_epoch))
                .font(k.ty.text_small)
                .color(k.c.text_faint)
                .min_w(80.0),
        )
        .child(more)
        .child(load_btn)
}

pub fn view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    let k = style::kit(cx.system_dark());
    let n = s.config.library.len();
    let filter = s.library_filter.text.trim().to_lowercase();

    let matching: Vec<(usize, &OrganLibraryEntry)> = s
        .config
        .library
        .iter()
        .enumerate()
        .filter(|(_, o)| {
            filter.is_empty()
                || format!("{} {} {}", o.name, o.builder, o.path.display())
                    .to_lowercase()
                    .contains(&filter)
        })
        .collect();

    let buttons = row()
        .gap(8.0)
        .child(
            Button::new("Add folder…")
                .variant(ButtonVariant::Ghost)
                .on_press(|s: &mut AppState, tx: &mut Tx| views::pick_organ_folder_dialog(s, tx))
                .build(k),
        )
        .children((n > 0).then(|| {
            Button::new("Open organ…")
                .variant(ButtonVariant::Submit)
                .on_press(|s: &mut AppState, tx: &mut Tx| views::open_organ_dialog(s, tx))
                .build(k)
        }));

    let header = row()
        .w_full()
        .gap(16.0)
        .center_y()
        .child(style::page_title(k, "Organs"))
        .child(el().grow(1.0))
        .child(buttons);

    let mut body = col()
        .w_full()
        .max_w(880.0)
        .px(32.0)
        .pt(28.0)
        .pb(48.0)
        .gap(20.0)
        .child(header);

    if let Some(loading) = &s.loading_label {
        body = body.child(
            row()
                .w_full()
                .px(16.0)
                .py(12.0)
                .gap(10.0)
                .center_y()
                .radius(10.0)
                .fill(k.c.text_accent.alpha(0.12))
                .child(style::dot(k.c.text_accent, 8.0))
                .child(
                    text(loading.clone())
                        .font(k.ty.ui_medium)
                        .color(k.c.text_accent),
                ),
        );
    }

    if n >= SEARCH_FROM {
        body = body.child(
            row()
                .w(280.0)
                .h(32.0)
                .px(10.0)
                .gap(8.0)
                .center_y()
                .radius(8.0)
                .fill(k.c.surface_base)
                .child(style::glyph(&icons::SEARCH, 14.0, k.c.icon_muted))
                .child(
                    text_input(&s.library_filter, k.ty.ui)
                        .key("library-filter")
                        .label("Search organs")
                        .single_line()
                        .grow(1.0)
                        .placeholder("Search organs", k.c.text_faint)
                        .on_edit(|s: &mut AppState| &mut s.library_filter),
                ),
        );
    }

    if n == 0 {
        body = body.child(
            col()
                .w_full()
                .py(64.0)
                .px(24.0)
                .gap(12.0)
                .items_center()
                .radius(10.0)
                .fill(k.c.surface_raised_base)
                .child(style::glyph(&icons::ORGAN, 40.0, k.c.icon_faint))
                .child(
                    text("No organs in your library yet")
                        .font(k.ty.body_medium)
                        .color(k.c.text_base),
                )
                .child(
                    style::dim_text(
                        k,
                        "Open an organ file, add a folder where you keep your organs, or drop an organ file onto this window.",
                    )
                    .align(rune::Align::Center)
                    .max_w(440.0),
                )
                .child(el().h(4.0))
                .child(
                    Button::new("Open organ…")
                        .variant(ButtonVariant::Submit)
                        .on_press(|s: &mut AppState, tx: &mut Tx| views::open_organ_dialog(s, tx))
                        .build(k),
                ),
        );
    } else if matching.is_empty() {
        body = body.child(style::dim_text(k, "No organs match your search."));
    } else {
        let filtered = !s.library_filter.text.trim().is_empty();
        let mlen = matching.len();
        let rows: Vec<El> = matching
            .into_iter()
            .enumerate()
            .map(|(pos, (idx, entry))| {
                organ_row(
                    s,
                    k,
                    idx,
                    entry,
                    filtered || pos == 0,
                    filtered || pos + 1 == mlen,
                )
            })
            .collect();
        body = body.child(style::rows_box(k, rows));
    }

    col()
        .key("library")
        .w_full()
        .h_full()
        .items_center()
        .fill(k.c.bg_base)
        .scroll(ScrollSpec::default())
        .child(body)
}
