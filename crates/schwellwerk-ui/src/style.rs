//! Shared visual language: quiet neutral surfaces with warm brass accents,
//! matching the clean hierarchy of grandorgue-rune.

use std::sync::OnceLock;

use rune::{Color, El, Icon, TextStyle, col, el, icon, row, text};
use rune_kit::{Kit, PaletteSeed};

use crate::icons;

pub const OK: u32 = 0x3FB950;
pub const BAD: u32 = 0xE5534B;

/// The kit for the window's appearance: neutral greys with a warm brass accent.
pub fn kit(dark: bool) -> &'static Kit {
    static DARK: OnceLock<Kit> = OnceLock::new();
    static LIGHT: OnceLock<Kit> = OnceLock::new();
    let build = |dark: bool| {
        let base = Kit::neutral(dark);
        let seed = PaletteSeed {
            bg: base.c.bg_base,
            fg: base.c.text_base,
            accent: if dark {
                Color::srgb(0xD9A441)
            } else {
                Color::srgb(0xA8701A)
            },
        };
        let mut k = Kit::from_palette(seed);
        k.dark = dark;
        k
    };
    if dark {
        DARK.get_or_init(|| build(true))
    } else {
        LIGHT.get_or_init(|| build(false))
    }
}

pub fn glyph(i: &'static Icon, size: f32, color: Color) -> El {
    icon(i, size).color(color)
}

pub fn page_title(k: &Kit, title: &str) -> El {
    text(title.to_owned())
        .font(TextStyle {
            line_height: 26.0,
            ..TextStyle::new(20.0, 600.0)
        })
        .color(k.c.text_base)
}

/// A titled group of rows on one shared rounded background.
pub fn group(k: &Kit, title: &str, rows: Vec<El>) -> El {
    let mut c = col().w_full().gap(8.0);
    if !title.is_empty() {
        c = c.child(
            text(title.to_owned())
                .font(k.ty.text_small_medium)
                .color(k.c.text_muted)
                .pl(2.0),
        );
    }
    c.child(rows_box(k, rows))
}

/// Rows on one rounded surface, separated by inset hairlines.
pub fn rows_box(k: &Kit, rows: Vec<El>) -> El {
    let mut body = col().w_full().radius(10.0).fill(k.c.surface_raised_base);
    let n = rows.len();
    for (i, r) in rows.into_iter().enumerate() {
        body = body.child(r);
        if i + 1 < n {
            body = body.child(
                el().w_full()
                    .pl(16.0)
                    .child(el().h(1.0).w_full().fill(k.c.border_weak)),
            );
        }
    }
    body
}

/// Standard setting row: label on the left, control on the right.
pub fn row_of(k: &Kit, label: &str, control: El) -> El {
    row()
        .w_full()
        .min_h(48.0)
        .px(16.0)
        .py(8.0)
        .gap(16.0)
        .center_y()
        .child(
            text(label.to_owned())
                .font(k.ty.body)
                .color(k.c.text_base)
                .wrap()
                .grow(1.0)
                .shrink()
                .min_w(0.0),
        )
        .child(control)
}

/// Setting row with a muted second line under the label.
pub fn row_sub(k: &Kit, label: &str, sub: &str, control: El) -> El {
    row()
        .w_full()
        .min_h(56.0)
        .px(16.0)
        .py(10.0)
        .gap(16.0)
        .center_y()
        .child(
            col()
                .gap(2.0)
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .child(text(label.to_owned()).font(k.ty.body).color(k.c.text_base))
                .child(
                    text(sub.to_owned())
                        .font(k.ty.text_small)
                        .color(k.c.text_muted)
                        .wrap(),
                ),
        )
        .child(control)
}

/// Setting row with an inline info icon tooltip beside the label.
pub fn row_help(k: &Kit, label: &str, help: &str, control: El) -> El {
    row()
        .w_full()
        .min_h(48.0)
        .px(16.0)
        .py(8.0)
        .gap(16.0)
        .center_y()
        .child(
            row()
                .gap(6.0)
                .center_y()
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .child(
                    text(label.to_owned())
                        .font(k.ty.body)
                        .color(k.c.text_base)
                        .wrap()
                        .shrink()
                        .min_w(0.0),
                )
                .child(
                    glyph(&icons::INFO, 14.0, k.c.icon_faint)
                        .help(help.to_owned())
                        .focusable(true)
                        .label(format!("About {label}")),
                ),
        )
        .child(control)
}

/// Collapsible disclosure header (chevron + label); attach `.on_press(...)`.
pub fn disclosure(k: &Kit, key: &str, label: &str, open: bool) -> El {
    row()
        .key(key.to_owned())
        .h(32.0)
        .px(6.0)
        .gap(6.0)
        .center_y()
        .radius(6.0)
        .hover_fill(k.c.hover)
        .press_fill(k.c.pressed)
        .role("button")
        .expanded(open)
        .focusable(true)
        .child(glyph(
            if open {
                &icons::CHEVRON_DOWN
            } else {
                &icons::CHEVRON_RIGHT
            },
            16.0,
            k.c.icon_muted,
        ))
        .child(
            text(label.to_owned())
                .font(k.ty.ui_medium)
                .color(k.c.text_muted),
        )
}

pub fn hint(k: &Kit, s: impl Into<String>) -> El {
    text(s.into())
        .font(k.ty.text_small)
        .color(k.c.text_muted)
        .wrap()
        .pl(2.0)
}

pub fn dot(color: Color, size: f32) -> El {
    el().size(size, size).radius(size / 2.0).fill(color)
}

pub fn badge(k: &Kit, label: &str, color: Color) -> El {
    row()
        .px(7.0)
        .h(20.0)
        .center_y()
        .radius(10.0)
        .fill(color.alpha(0.14))
        .child(
            text(label.to_owned())
                .font(k.ty.text_xsmall_medium)
                .color(color),
        )
}

pub fn dim_text(k: &Kit, s: impl Into<String>) -> El {
    text(s.into())
        .font(k.ty.text_small)
        .color(k.c.text_muted)
        .wrap()
}

pub fn shorten_home(path: &std::path::Path) -> String {
    let raw = path.display().to_string();
    if let Ok(home) = std::env::var("HOME")
        && !home.is_empty()
        && let Some(rest) = raw.strip_prefix(&home)
    {
        return format!("~{rest}");
    }
    raw
}
