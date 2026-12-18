//! Stops tab: every stop, coupler, and tremulant as clean switches grouped by division,
//! matching grandorgue-rune's `stops_view.rs`.

use crate::state::AppState;
use crate::style;
use rune::{Color, Cx, El, ScrollSpec, col, el, row, text};
use rune_kit::Kit;

fn chip(
    k: &Kit,
    key: String,
    name: &str,
    on: bool,
    accent: Color,
    on_press: impl Fn(&mut AppState) + 'static,
) -> El {
    row()
        .key(key)
        .w_full()
        .h(32.0)
        .px(12.0)
        .gap(10.0)
        .center_y()
        .radius(7.0)
        .fill(if on {
            accent.alpha(0.18)
        } else {
            k.c.surface_base
        })
        .border(
            1.0,
            if on {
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
                .truncate(),
        )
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
        let mut chips = col().gap(4.0);
        let mut count = 0usize;

        for st in organ
            .stops
            .iter()
            .filter(|st| st.manual_id == mid && !st.mappings.is_empty())
        {
            let sid = st.id;
            let on = s.is_stop_on(sid);
            chips = chips.child(chip(
                k,
                format!("st-stop-{sid}"),
                &st.name,
                on,
                k.c.text_accent,
                move |s: &mut AppState| s.toggle_stop(sid),
            ));
            count += 1;
        }

        for c in organ.couplers.iter().filter(|c| c.source_manual == mid) {
            let cid = c.id;
            let on = s.is_coupler_on(cid);
            chips = chips.child(chip(
                k,
                format!("st-coup-{cid}"),
                &c.name,
                on,
                k.c.info.icon,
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
                .w(224.0)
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
        let mut tchips = col().gap(4.0);
        for t in &organ.tremulants {
            let tid = t.id;
            let on = s.is_tremulant_on(tid);
            tchips = tchips.child(chip(
                k,
                format!("st-trem-{tid}"),
                &t.name,
                on,
                k.c.warning.icon,
                move |s: &mut AppState| s.toggle_tremulant(tid),
            ));
        }
        columns = columns.child(
            col()
                .key("st-div-tremulants")
                .w(224.0)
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
        .child(style::page_title(k, "Stops"))
        .child(columns);

    el().key("stops")
        .w_full()
        .h_full()
        .fill(k.c.bg_base)
        .scroll(ScrollSpec::default())
        .child(body)
}
