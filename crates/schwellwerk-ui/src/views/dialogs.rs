//! Floating modal progress card for organ loading (determinate bar + Cancel).

use crate::state::AppState;
use rune::{Color, El, col, el, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit};

/// Single authoritative loading surface — centered floating card over a quiet scrim.
pub fn loading_card(s: &AppState, k: &Kit, layer: &mut Vec<El>) {
    let (Some(organ_name), Some(progress)) = (&s.loading_organ_name, &s.loading_progress) else {
        return;
    };

    let stage = progress.stage();
    let frac = progress.fraction();
    let cancelling = progress.is_cancelled();

    let pct_label = frac.map(|f| format!("{}%", (f * 100.0).round() as u32));

    // Track + determinate fill (or calm sliding indicator during indeterminate ODF parse).
    const TRACK_W: f32 = 340.0;
    let fill_el = if let Some(f) = frac {
        el().h(6.0)
            .w((TRACK_W * f.clamp(0.02, 1.0)).min(TRACK_W))
            .radius(3.0)
            .fill(k.c.text_accent)
    } else {
        let phase = ((s.now_secs * 0.75) % 1.0) as f32;
        let bar_w = 104.0_f32;
        let x = -bar_w + (TRACK_W + bar_w) * phase;
        el().absolute(x, 0.0)
            .h(6.0)
            .w(bar_w)
            .radius(3.0)
            .fill(k.c.text_accent.alpha(0.85))
    };

    let bar = el()
        .key("load-progress-track")
        .w(TRACK_W)
        .h(6.0)
        .radius(3.0)
        .clip_rounded(3.0)
        .fill(k.c.surface_hover)
        .child(fill_el);

    let meta_row = row()
        .w(TRACK_W)
        .center_y()
        .child(
            text(stage)
                .font(k.ty.text_small)
                .color(k.c.text_muted)
                .grow(1.0)
                .truncate(),
        )
        .children(pct_label.map(|p| {
            text(p)
                .font(k.ty.text_small_medium)
                .color(k.c.text_base)
        }));

    let cancel_btn = Button::new(if cancelling { "Cancelling…" } else { "Cancel" })
        .variant(ButtonVariant::Outline)
        .control_size(ControlSize::Small)
        .disabled(cancelling)
        .on_press(|s: &mut AppState| s.cancel_load())
        .build(k);

    let card = col()
        .key("load-progress-card")
        .px(24.0)
        .py(22.0)
        .gap(14.0)
        .radius(12.0)
        .fill(k.c.surface_raised_base)
        .border(1.0, k.c.border_weak)
        .shadow(18.0, 42.0, Color::srgb(0x000000).alpha(0.42))
        .child(
            text(organ_name.clone())
                .font(k.ty.body_medium)
                .color(k.c.text_base)
                .max_w(TRACK_W)
                .truncate(),
        )
        .child(bar)
        .child(meta_row)
        .child(row().w(TRACK_W).justify_end().pt(2.0).child(cancel_btn));

    let overlay = col()
        .key("load-progress-overlay")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .center()
        .fill(Color::srgb(0x000000).alpha(0.46))
        .child(card);

    layer.push(overlay);
}
