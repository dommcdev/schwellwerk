//! Organ library — calm first-run experience and clean organ picker.

use crate::config::OrganLibraryEntry;
use crate::icons;
use crate::state::AppState;
use crate::style;
use crate::views::{open_organ_dialog, pick_organ_folder_dialog};
use rune::{Cx, El, ScrollSpec, Tx, col, el, row, text};
use rune_kit::{
    Button, ButtonVariant, ControlSize, IconButton, IconButtonVariant, Kit, Menu, MenuItem,
    Placement, TextField,
};

fn organ_row(
    s: &AppState,
    k: &Kit,
    entry: &OrganLibraryEntry,
    index: usize,
    total: usize,
    layer: &mut Vec<El>,
) -> El {
    let is_open = s.organ_path.as_ref() == Some(&entry.path);
    let is_loading = s.loading_progress.is_some();
    let path_open = entry.path.clone();

    let subtitle = if !entry.builder.is_empty() {
        entry.builder.clone()
    } else {
        entry
            .path
            .parent()
            .map(style::shorten_home)
            .unwrap_or_else(|| style::shorten_home(&entry.path))
    };

    let title_row = row()
        .gap(8.0)
        .center_y()
        .children(entry.favorite.then(|| style::glyph(&icons::STAR, 13.0, k.c.text_accent)))
        .child(
            text(entry.name.clone())
                .font(k.ty.body_medium)
                .color(k.c.text_base)
                .truncate(),
        )
        .children(is_open.then(|| style::badge(k, "Open", k.c.text_accent)));

    let info = col()
        .gap(2.0)
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .child(title_row)
        .child(
            text(subtitle)
                .font(k.ty.text_small)
                .color(k.c.text_muted)
                .truncate(),
        );

    let open_btn = Button::new(if is_open { "Reload" } else { "Open" })
        .variant(if is_open {
            ButtonVariant::Outline
        } else {
            ButtonVariant::Submit
        })
        .control_size(ControlSize::Small)
        .disabled(is_loading)
        .on_press(move |s: &mut AppState| s.start_load_organ(path_open.clone()))
        .build(k);

    let more_trigger = IconButton::new(&icons::MORE)
        .variant(IconButtonVariant::GhostMuted)
        .help("More actions")
        .on_press(move |s: &mut AppState| {
            s.library_row_menu = if s.library_row_menu == Some(index) {
                None
            } else {
                Some(index)
            };
        })
        .build(k);

    let mut more_menu_builder = Menu::new(format!("lib-row-menu-{index}"))
        .trigger(more_trigger)
        .open(s.library_row_menu == Some(index))
        .placement(Placement::BottomEnd)
        .on_close(|s: &mut AppState| s.library_row_menu = None)
        .item(
            MenuItem::new(if entry.favorite {
                "Remove from favorites"
            } else {
                "Add to favorites"
            })
            .on_select(move |s: &mut AppState| {
                s.library_row_menu = None;
                s.toggle_favorite_organ(index);
            }),
        );
    if index > 0 {
        more_menu_builder = more_menu_builder.item(MenuItem::new("Move up").on_select(
            move |s: &mut AppState| {
                s.library_row_menu = None;
                s.move_library_entry(index, -1);
            },
        ));
    }
    if index + 1 < total {
        more_menu_builder = more_menu_builder.item(MenuItem::new("Move down").on_select(
            move |s: &mut AppState| {
                s.library_row_menu = None;
                s.move_library_entry(index, 1);
            },
        ));
    }
    let more_menu = more_menu_builder
        .separator()
        .item(
            MenuItem::new("Remove from library")
                .danger(true)
                .on_select(move |s: &mut AppState| {
                    s.library_row_menu = None;
                    s.remove_library_entry(index);
                }),
        )
        .build(k, layer);

    row()
        .key(format!("organ-row-{index}"))
        .w_full()
        .min_h(58.0)
        .px(16.0)
        .py(10.0)
        .gap(12.0)
        .center_y()
        .hover_fill(k.c.hover)
        .child(info)
        .child(open_btn)
        .child(more_menu)
}

pub fn view(s: &AppState, cx: &mut Cx<AppState>, layer: &mut Vec<El>) -> El {
    let k = style::kit(cx.system_dark());
    let query = s.library_filter.text.trim().to_ascii_lowercase();

    let mut filtered: Vec<(usize, &OrganLibraryEntry)> = s
        .config
        .library
        .iter()
        .enumerate()
        .filter(|(_, e)| {
            query.is_empty()
                || e.name.to_ascii_lowercase().contains(&query)
                .then_some(())
                .is_some()
                || e.builder.to_ascii_lowercase().contains(&query)
        })
        .collect();
    filtered.sort_by_key(|(idx, e)| (!e.favorite, *idx));

    if s.config.library.is_empty() {
        let empty = col()
            .w_full()
            .max_w(420.0)
            .items_center()
            .gap(14.0)
            .child(style::glyph(&icons::ORGAN, 40.0, k.c.icon_muted))
            .child(
                text("No organs yet")
                    .font(k.ty.body_medium)
                    .color(k.c.text_base),
            )
            .child(
                text("Open an organ file or add the folder where you keep your organs.")
                    .font(k.ty.text_small)
                    .color(k.c.text_muted)
                    .align(rune::Align::Center)
                    .wrap(),
            )
            .child(
                row()
                    .pt(6.0)
                    .gap(10.0)
                    .center_y()
                    .child(
                        Button::new("Open organ…")
                            .variant(ButtonVariant::Submit)
                            .on_press(|s: &mut AppState, tx: &mut Tx| open_organ_dialog(s, tx))
                            .build(k),
                    )
                    .child(
                        Button::new("Add folder…")
                            .variant(ButtonVariant::Outline)
                            .on_press(|s: &mut AppState, tx: &mut Tx| pick_organ_folder_dialog(s, tx))
                            .build(k),
                    ),
            );

        return col()
            .key("library")
            .w_full()
            .h_full()
            .min_w(0.0)
            .min_h(0.0)
            .center()
            .px(32.0)
            .fill(k.c.bg_base)
            .child(empty);
    }

    let header = row()
        .w_full()
        .gap(8.0)
        .center_y()
        .child(style::page_title(k, "Organs"))
        .child(el().grow(1.0))
        .child(
            Button::new("Add folder…")
                .variant(ButtonVariant::Outline)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut AppState, tx: &mut Tx| pick_organ_folder_dialog(s, tx))
                .build(k),
        )
        .child(
            Button::new("Open organ…")
                .variant(ButtonVariant::Submit)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut AppState, tx: &mut Tx| open_organ_dialog(s, tx))
                .build(k),
        );

    let mut content = col()
        .w_full()
        .max_w(820.0)
        .px(32.0)
        .pt(28.0)
        .pb(48.0)
        .gap(18.0)
        .child(header);

    if s.config.library.len() >= 3 {
        let search_row = row()
            .w_full()
            .gap(8.0)
            .center_y()
            .child(
                el().w(280.0).child(
                    TextField::new("Search organs", &s.library_filter)
                        .hide_label()
                        .placeholder("Search organs")
                        .on_edit(|s: &mut AppState| &mut s.library_filter)
                        .build(k),
                ),
            )
            .child(el().grow(1.0))
            .child(
                IconButton::new(&icons::REFRESH)
                    .variant(IconButtonVariant::GhostMuted)
                    .help("Scan organ folders")
                    .on_press(|s: &mut AppState| s.rescan_library())
                    .build(k),
            );
        content = content.child(search_row);
    }

    if filtered.is_empty() {
        content = content.child(
            col()
                .w_full()
                .py(36.0)
                .items_center()
                .child(style::dim_text(k, "No organs match your search.")),
        );
    } else {
        let total = s.config.library.len();
        let rows: Vec<El> = filtered
            .into_iter()
            .map(|(idx, entry)| organ_row(s, k, entry, idx, total, layer))
            .collect();
        content = content.child(style::rows_box(k, rows));
    }

    col()
        .key("library")
        .w_full()
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .items_center()
        .fill(k.c.bg_base)
        .scroll(ScrollSpec::default())
        .child(content)
}
