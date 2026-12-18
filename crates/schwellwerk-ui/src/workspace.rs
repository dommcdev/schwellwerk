//! Panels-as-tabs dockable workspace (matching grandorgue-rune's editor-style dock).
//!
//! Each leaf in the dock is a tab group (`TabStrip`). Tabs can be reordered, split
//! horizontally/vertically, dragged across groups, or popped out into separate windows.

use std::collections::BTreeMap;

use rune_kit::shell::{DockDropTarget, DockEdge, DockLayout, TabDragState};

/// What a workspace tab shows.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Tab {
    /// Organ library (start page)
    Library,
    /// Interactive organ console (pistons, swell boxes, tremulants, stops, keyboard)
    Console,
    /// All stops, couplers, and tremulants grouped cleanly by division
    Stops,
    /// Program settings (Audio, MIDI, Acoustics & Tuning, General/XDG)
    Settings,
    /// Live engine diagnostics, import report, and windchest telemetry
    Diagnostics,
}

impl Tab {
    pub fn key(&self) -> &'static str {
        match self {
            Tab::Library => "library",
            Tab::Console => "console",
            Tab::Stops => "stops",
            Tab::Settings => "settings",
            Tab::Diagnostics => "diagnostics",
        }
    }

    pub fn from_key(key: &str) -> Option<Tab> {
        Some(match key {
            "library" => Tab::Library,
            "console" => Tab::Console,
            "stops" => Tab::Stops,
            "settings" => Tab::Settings,
            "diagnostics" => Tab::Diagnostics,
            _ => return None,
        })
    }
}

pub struct Group {
    pub tabs: Vec<Tab>,
    pub active: usize,
    pub drag: TabDragState,
}

impl Group {
    fn new(tab: Tab) -> Group {
        Group {
            tabs: vec![tab],
            active: 0,
            drag: TabDragState::new(),
        }
    }

    pub fn empty() -> Group {
        Group {
            tabs: Vec::new(),
            active: 0,
            drag: TabDragState::new(),
        }
    }

    pub fn active_tab(&self) -> Option<&Tab> {
        self.tabs.get(self.active)
    }
}

pub struct Workspace {
    pub layout: DockLayout<u32>,
    pub groups: BTreeMap<u32, Group>,
    pub focused: u32,
    next_id: u32,
    /// Tabs popped out into separate OS windows.
    pub windows: Vec<Tab>,
    /// Dock bounding rect in window points (for drag-drop hit-testing).
    pub rect: Option<[f32; 4]>,
    /// Active drop target while dragging a tab.
    pub drop: Option<DockDropTarget<u32>>,
}

impl Default for Workspace {
    fn default() -> Self {
        Workspace::new(Tab::Library)
    }
}

impl Workspace {
    pub fn new(tab: Tab) -> Workspace {
        let mut groups = BTreeMap::new();
        groups.insert(1, Group::new(tab));
        Workspace {
            layout: DockLayout::single(1),
            groups,
            focused: 1,
            next_id: 2,
            windows: Vec::new(),
            rect: None,
            drop: None,
        }
    }

    pub fn find(&self, tab: &Tab) -> Option<(u32, usize)> {
        self.groups
            .iter()
            .find_map(|(id, g)| g.tabs.iter().position(|t| t == tab).map(|i| (*id, i)))
    }

    pub fn visible_tabs(&self) -> Vec<Tab> {
        self.groups
            .values()
            .filter_map(|g| g.active_tab().cloned())
            .collect()
    }

    /// Activates `tab` if already open, otherwise inserts it into the focused group.
    pub fn open(&mut self, tab: Tab) {
        if let Some((id, i)) = self.find(&tab) {
            if let Some(g) = self.groups.get_mut(&id) {
                g.active = i;
            }
            self.focused = id;
        } else if !self.windows.contains(&tab) {
            if !self.groups.contains_key(&self.focused) {
                self.reset_to(tab);
                return;
            }
            let g = self.groups.get_mut(&self.focused).expect("focused group");
            let at = (g.active + 1).min(g.tabs.len());
            g.tabs.insert(at, tab);
            g.active = at;
        }
    }

    pub fn close(&mut self, tab: &Tab) {
        if let Some((id, i)) = self.find(tab) {
            self.close_at(id, i);
        }
        self.windows.retain(|t| t != tab);
    }

    pub fn close_at(&mut self, id: u32, index: usize) {
        let Some(g) = self.groups.get_mut(&id) else {
            return;
        };
        if index >= g.tabs.len() {
            return;
        }
        g.tabs.remove(index);
        if g.active >= g.tabs.len() || g.active > index {
            g.active = g.active.saturating_sub(1);
        }
        if g.tabs.is_empty() {
            self.remove_group(id);
        }
    }

    fn remove_group(&mut self, id: u32) {
        if self.groups.len() == 1 {
            if let Some(g) = self.groups.get_mut(&id) {
                g.tabs = vec![Tab::Library];
                g.active = 0;
            }
            return;
        }
        self.groups.remove(&id);
        self.layout.remove(&id);
        if self.focused == id {
            self.focused = *self.groups.keys().next().unwrap_or(&1);
        }
    }

    fn reset_to(&mut self, tab: Tab) {
        let windows = std::mem::take(&mut self.windows);
        let rect = self.rect;
        *self = Workspace::new(tab);
        self.windows = windows;
        self.rect = rect;
    }

    pub fn split(&mut self, tab: &Tab, target: u32, edge: DockEdge) {
        let Some((from, i)) = self.find(tab) else {
            return;
        };
        self.split_at(tab, from, i, target, edge, 0.5);
    }

    fn split_at(
        &mut self,
        tab: &Tab,
        from: u32,
        i: usize,
        target: u32,
        edge: DockEdge,
        ratio: f32,
    ) {
        if from == target && self.groups.get(&from).is_some_and(|g| g.tabs.len() == 1) {
            return;
        }
        let id = self.next_id;
        self.next_id += 1;
        self.groups.insert(id, Group::new(tab.clone()));
        self.layout.dock_at_leaf(id, &target, edge, ratio);
        self.focused = id;
        self.close_at(from, i);
    }

    pub fn drop_is_noop(&self, tab: &Tab, target: &DockDropTarget<u32>) -> bool {
        let Some((from, _)) = self.find(tab) else {
            return true;
        };
        let lone = self.groups.get(&from).is_some_and(|g| g.tabs.len() == 1);
        match target {
            DockDropTarget::Leaf { pane, edge } => *pane == from && (lone || edge.is_center()),
            DockDropTarget::Outer(_) => lone && self.groups.len() == 1,
            DockDropTarget::Empty => true,
        }
    }

    pub fn drop_tab(&mut self, tab: &Tab, target: &DockDropTarget<u32>, ratio: f32) {
        if self.drop_is_noop(tab, target) {
            return;
        }
        let Some((from, i)) = self.find(tab) else {
            return;
        };
        match target {
            DockDropTarget::Leaf {
                pane,
                edge: DockEdge::Center,
            } => {
                if let Some(g) = self.groups.get_mut(pane) {
                    let at = (g.active + 1).min(g.tabs.len());
                    g.tabs.insert(at, tab.clone());
                    g.active = at;
                    self.focused = *pane;
                    self.close_at(from, i);
                }
            }
            DockDropTarget::Leaf { pane, edge } => self.split_at(tab, from, i, *pane, *edge, ratio),
            DockDropTarget::Outer(edge) => {
                let id = self.next_id;
                self.next_id += 1;
                self.groups.insert(id, Group::new(tab.clone()));
                self.layout.dock_at_root(id, *edge, ratio);
                self.focused = id;
                self.close_at(from, i);
            }
            DockDropTarget::Empty => {}
        }
    }

    pub fn pop_out(&mut self, tab: &Tab) {
        if let Some((id, i)) = self.find(tab) {
            self.close_at(id, i);
        }
        if !self.windows.contains(tab) {
            self.windows.push(tab.clone());
        }
    }

    pub fn dock_back(&mut self, tab: &Tab) {
        self.windows.retain(|t| t != tab);
        self.open(tab.clone());
    }

    pub fn close_organ_tabs(&mut self) {
        for tab in [Tab::Console, Tab::Stops] {
            self.close(&tab);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tabs_open_split_and_fallback_to_library() {
        let mut ws = Workspace::new(Tab::Library);
        ws.open(Tab::Console);
        ws.open(Tab::Stops);
        ws.split(&Tab::Stops, 1, DockEdge::Right);
        assert_eq!(ws.groups.len(), 2);
        ws.close(&Tab::Stops);
        assert_eq!(ws.groups.len(), 1);
        ws.close(&Tab::Console);
        ws.close(&Tab::Library);
        assert_eq!(ws.visible_tabs(), vec![Tab::Library]);
    }

    #[test]
    fn tab_keys_roundtrip() {
        for t in [
            Tab::Library,
            Tab::Console,
            Tab::Stops,
            Tab::Settings,
            Tab::Diagnostics,
        ] {
            assert_eq!(Tab::from_key(t.key()), Some(t));
        }
    }
}
