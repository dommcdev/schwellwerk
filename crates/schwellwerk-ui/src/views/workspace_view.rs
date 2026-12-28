//! Dockable panels-as-tabs workspace view.
//!
//! When only a single pane with a single tab is open, the tab header hides cleanly
//! so Library and photorealistic Console artwork have zero redundant chrome. Opening
//! a second tab or splitting reveals the full drag-reorder / split / pop-out tab strip.

use std::cell::RefCell;
use std::collections::HashMap;

use crate::icons;
use crate::state::AppState;
use crate::style;
use crate::views::{console, diagnostics, library, settings, stops};
use crate::workspace::{Group, Tab};
use rune::{Cx, El, SharedWindowSpec, Tx, col, el, row, text};
use rune_kit::shell::{
    Dock, DockDropTarget, DockEdge, DockZoneConfig, TabItem, TabOrientation, TabReorder, TabStrip,
    TabTearMove, TabTearOut, TearOutSpec, resolve_drop_target,
};
use rune_kit::{IconButton, IconButtonVariant, Kit};

pub fn title(s: &AppState, tab: &Tab) -> String {
    match tab {
        Tab::Library => "Organs".into(),
        Tab::Console => s
            .organ
            .as_ref()
            .map(|o| o.metadata.name.clone())
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| "Console".into()),
        Tab::Stops => "Stops".into(),
        Tab::Settings => "Settings".into(),
        Tab::Diagnostics => "Diagnostics".into(),
    }
}

fn tab_icon(tab: &Tab) -> &'static rune::Icon {
    match tab {
        Tab::Library => &icons::LIBRARY,
        Tab::Console => &icons::CONSOLE,
        Tab::Stops => &icons::STOPS,
        Tab::Settings => &icons::SETTINGS,
        Tab::Diagnostics => &icons::LOG,
    }
}

pub fn tab_content(s: &AppState, tab: &Tab, cx: &mut Cx<AppState>, layer: &mut Vec<El>) -> El {
    match tab {
        Tab::Library => library::view(s, cx, layer),
        Tab::Console => console::view(s, cx),
        Tab::Stops => stops::view(s, cx),
        Tab::Settings => settings::view(s, cx, layer),
        Tab::Diagnostics => diagnostics::view(s, cx),
    }
}

fn select(s: &mut AppState, id: &str, tx: &mut Tx) {
    if let Some(tab) = Tab::from_key(id) {
        s.open_tab(tab, tx);
    }
}

fn close(s: &mut AppState, id: &str, _tx: &mut Tx) {
    if let Some(tab) = Tab::from_key(id) {
        s.ws.close(&tab);
    }
}

pub fn split(s: &mut AppState, group: u32, edge: DockEdge) {
    if let Some(tab) = s
        .ws
        .groups
        .get(&group)
        .and_then(|g| g.active_tab().cloned())
    {
        s.ws.split(&tab, group, edge);
    }
}

pub fn pop_out(s: &mut AppState, tab: Tab, tx: &mut Tx) {
    s.ws.pop_out(&tab);
    let label = title(s, &tab);
    let spec = SharedWindowSpec::new(
        tab.key(),
        format!("{label} — Schwellwerk"),
        (960.0, 720.0),
        window_view,
    )
    .on_close(window_closed);
    tx.open_shared_window(spec);
}

fn window_view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    let k = style::kit(cx.system_dark());
    let mut layer = Vec::new();
    let tab = cx.window_key().and_then(Tab::from_key);
    let body = match &tab {
        Some(tab) if s.ws.windows.contains(tab) => tab_content(s, tab, cx, &mut layer),
        _ => col()
            .w_full()
            .h_full()
            .min_h(0.0)
            .center()
            .child(style::dim_text(k, "This panel is closed.")),
    };
    let bar = tab.as_ref().map(|tab| {
        let tab_back = tab.clone();
        row()
            .h(36.0)
            .px(10.0)
            .gap(8.0)
            .center_y()
            .fill(k.c.bg_deep)
            .border_sides([0.0, 0.0, 1.0, 0.0], k.c.border_weak)
            .child(style::glyph(tab_icon(tab), 14.0, k.c.icon_muted))
            .child(
                text(title(s, tab))
                    .font(k.ty.ui_medium)
                    .color(k.c.text_base)
                    .grow(1.0),
            )
            .child(
                IconButton::new(&icons::SIDEBAR)
                    .variant(IconButtonVariant::GhostMuted)
                    .help("Dock back into main window")
                    .on_press(move |s: &mut AppState, tx: &mut Tx| {
                        s.ws.dock_back(&tab_back);
                        tx.close_window();
                    })
                    .build(k),
            )
    });
    let root = col()
        .key("window-root")
        .w_full()
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .fill(k.c.bg_base)
        .children(bar)
        .child(body.grow(1.0).min_h(0.0));
    rune_kit::root(root, layer)
}

fn window_closed(s: &mut AppState, tx: &mut Tx) {
    if let Some(tab) = tx.window_key().and_then(Tab::from_key) {
        s.ws.windows.retain(|t| *t != tab);
    }
}

fn zones() -> DockZoneConfig {
    DockZoneConfig::default().outer_edge_band(16.0)
}

fn drop_target(
    s: &AppState,
    gid: u32,
    index: usize,
    point: [f32; 2],
) -> Option<Option<DockDropTarget<u32>>> {
    let tab = s.ws.groups.get(&gid)?.tabs.get(index)?;
    let rect = s.ws.rect?;
    let target = resolve_drop_target(&s.ws.layout, rect, point, zones())?;
    Some((!s.ws.drop_is_noop(tab, &target)).then_some(target))
}

fn group_view(
    s: &AppState,
    gid: u32,
    cx: &mut Cx<AppState>,
    k: &'static Kit,
    layer: &mut Vec<El>,
) -> El {
    let Some(group) = s.ws.groups.get(&gid) else {
        return el();
    };

    // Hide the tab strip when there is a single lone tab in a single pane so
    // Library and photorealistic Console views stay completely uncluttered.
    let show_header = s.ws.groups.len() > 1 || group.tabs.len() > 1;
    let header = show_header.then(|| {
        let strip_key = format!("tabs-{gid}");
        let items: Vec<TabItem<'_, AppState>> = group
            .tabs
            .iter()
            .map(|tab| TabItem::new(tab.key(), title(s, tab)).icon(tab_icon(tab)))
            .collect();
        let active_key = group.active_tab().map(|t| t.key());

        let strip = TabStrip::new(strip_key.clone(), TabOrientation::Horizontal)
            .tabs(items)
            .active(active_key)
            .viewport_width(cx.layout_size(&strip_key).map(|z| z[0]))
            .drag_state(&group.drag, move |s: &mut AppState| {
                &mut s.ws.groups.entry(gid).or_insert_with(Group::empty).drag
            })
            .tear_out(Some(TearOutSpec {
                lone: true,
                ..TearOutSpec::default()
            }))
            .close_icon(&icons::CLOSE)
            .on_select(select)
            .on_close(close)
            .on_reorder(move |s: &mut AppState, r: TabReorder, _tx: &mut Tx| {
                if let Some(g) = s.ws.groups.get_mut(&gid)
                    && r.from < g.tabs.len()
                    && r.to < g.tabs.len()
                {
                    let t = g.tabs.remove(r.from);
                    g.tabs.insert(r.to, t);
                    g.active = r.to;
                }
            })
            .on_tear_move(move |s: &mut AppState, t: TabTearMove, tx: &mut Tx| {
                let next = if t.torn {
                    drop_target(s, gid, t.index, t.window_point).flatten()
                } else {
                    None
                };
                if s.ws.drop == next {
                    tx.live_only();
                } else {
                    s.ws.drop = next;
                }
            })
            .on_tear_out(move |s: &mut AppState, t: TabTearOut, tx: &mut Tx| {
                s.ws.drop = None;
                let Some(tab) = s
                    .ws
                    .groups
                    .get(&gid)
                    .and_then(|g| g.tabs.get(t.index).cloned())
                else {
                    return;
                };
                match t.window_point.and_then(|p| drop_target(s, gid, t.index, p)) {
                    Some(Some(target)) => {
                        let ratio = zones().split_ratio_for(&target);
                        s.ws.drop_tab(&tab, &target, ratio);
                    }
                    Some(None) => {}
                    None => pop_out(s, tab, tx),
                }
            })
            .build_layered(k, layer);

        let action = |glyph: &'static rune::Icon, help: &str, f: fn(&mut AppState, u32, &mut Tx)| {
            IconButton::new(glyph)
                .variant(IconButtonVariant::GhostMuted)
                .help(help.to_owned())
                .on_press(move |s: &mut AppState, tx: &mut Tx| f(s, gid, tx))
                .build(k)
        };
        let actions = row()
            .gap(2.0)
            .pr(6.0)
            .center_y()
            .child(action(&icons::SPLIT_RIGHT, "Split right", |s, g, _| {
                split(s, g, DockEdge::Right)
            }))
            .child(action(&icons::SPLIT_DOWN, "Split down", |s, g, _| {
                split(s, g, DockEdge::Bottom)
            }))
            .child(action(
                &icons::POP_OUT,
                "Open in a new window",
                |s, g, tx| {
                    if let Some(tab) = s.ws.groups.get(&g).and_then(|g| g.active_tab().cloned()) {
                        pop_out(s, tab, tx);
                    }
                },
            ));

        let focused = s.ws.focused == gid && s.ws.groups.len() > 1;
        row()
            .key(format!("group-head-{gid}"))
            .h(36.0)
            .w_full()
            .center_y()
            .fill(k.c.bg_deep)
            .border_sides(
                [0.0, 0.0, 1.0, 0.0],
                if focused {
                    k.c.border_focus.alpha(0.6)
                } else {
                    k.c.border_weak
                },
            )
            .child(
                el().key(strip_key)
                    .grow(1.0)
                    .min_w(0.0)
                    .h_full()
                    .pl(4.0)
                    .center_y()
                    .child(strip),
            )
            .child(actions)
    });

    let body = match group.active_tab() {
        Some(tab) => tab_content(s, tab, cx, layer),
        None => el(),
    };

    col()
        .key(format!("group-{gid}"))
        .w_full()
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .fill(k.c.bg_base)
        .on_any_press(move |s: &mut AppState, _b, _p, _tx| {
            if s.ws.focused != gid && s.ws.groups.contains_key(&gid) {
                s.ws.focused = gid;
            }
        })
        .children(header)
        .child(
            col()
                .w_full()
                .grow(1.0)
                .min_w(0.0)
                .min_h(0.0)
                .child(body.grow(1.0).min_h(0.0)),
        )
}

pub fn view(s: &AppState, cx: &mut Cx<AppState>, layer: &mut Vec<El>) -> El {
    let k = style::kit(cx.system_dark());
    let ids: Vec<u32> = s.ws.groups.keys().copied().collect();
    let built: RefCell<HashMap<u32, El>> = RefCell::new(
        ids.iter()
            .map(|id| (*id, group_view(s, *id, cx, k, layer)))
            .collect(),
    );
    let hovered = s
        .ws
        .drop
        .as_ref()
        .filter(|_| s.ws.groups.values().any(|g| g.drag.torn_out()));
    let dock = Dock::new(&s.ws.layout, move |id: &u32| {
        built.borrow_mut().remove(id).unwrap_or_else(el)
    })
    .key("dock")
    .zones(zones())
    .hovered(hovered)
    .min_pane_size(180.0)
    .divider_width(1.0)
    .divider_color(k.c.border_weak)
    .on_ratio_change(|s: &mut AppState, path, ratio| {
        s.ws.layout.set_ratio(&path, ratio);
    })
    .build(k);

    el().key("dock-area")
        .w_full()
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .on_layout(|s: &mut AppState, rect| s.ws.rect = Some(rect))
        .child(dock)
}
