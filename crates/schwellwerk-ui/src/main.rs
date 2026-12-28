//! Native Rune standalone application for Schwellwerk Virtual Pipe Organ.
//!
//! Run with:
//!   cargo run --manifest-path crates/schwellwerk-ui/Cargo.toml -- [path/to/Organ.Organ_Hauptwerk_xml]

mod config;
mod icons;
mod names;
mod state;
mod style;
#[cfg(test)]
mod ui_tests;
mod views;
mod workspace;

use rune::{App, AppSpec, Key, KeyEvent, Tx, Waker};
use state::AppState;
use std::path::PathBuf;
use workspace::Tab;

fn init() -> AppState {
    AppState::new(None)
}

fn setup(s: &mut AppState, waker: Waker) {
    s.waker = Some(waker);
}

fn poll(s: &mut AppState, now: f64, _tx: &mut Tx) -> bool {
    s.poll(now)
}

/// Map QWERTY home row (`A W S E D F T G Y H U J K`) to chromatic notes C..C+1
/// so any loaded organ can be played immediately even without a MIDI keyboard.
fn qwerty_semitone(c: char) -> Option<u8> {
    match c.to_ascii_lowercase() {
        'a' => Some(0),
        'w' => Some(1),
        's' => Some(2),
        'e' => Some(3),
        'd' => Some(4),
        'f' => Some(5),
        't' => Some(6),
        'g' => Some(7),
        'y' => Some(8),
        'h' => Some(9),
        'u' => Some(10),
        'j' => Some(11),
        'k' => Some(12),
        _ => None,
    }
}

fn on_key(s: &mut AppState, event: &KeyEvent, tx: &mut Tx) -> bool {
    if event.key == Key::Escape {
        if s.loading_progress.is_some() {
            s.cancel_load();
            return true;
        }
        if s.menu_open.is_some() || s.library_row_menu.is_some() {
            s.menu_open = None;
            s.library_row_menu = None;
            return true;
        }
        if s.midi_sheet.is_some() {
            s.close_midi_sheet();
            return true;
        }
        if s.combination_set_mode {
            s.combination_set_mode = false;
            return true;
        }
        if s.session.is_some() {
            s.panic_all_notes_off();
            return true;
        }
    }

    if s.midi_sheet.is_some() {
        return false;
    }

    if event.mods.cmd || event.mods.ctrl {
        if event.is_command('o') {
            views::open_organ_dialog(s, tx);
            return true;
        }
        if event.is_command('l') {
            s.open_tab(Tab::Library, tx);
            return true;
        }
        if event.is_command(',') {
            s.open_settings("audio", tx);
            return true;
        }
    }

    // Do not intercept plain letter keys when Settings or Library is open (prevents
    // swallowing the first character typed into an empty search box).
    let visible = s.ws.visible_tabs();
    let in_text_tab = visible.contains(&Tab::Settings) || visible.contains(&Tab::Library);
    if in_text_tab {
        return false;
    }

    if let Key::Text(t) = &event.key
        && let Some(c) = t.chars().next()
        && t.len() == 1
    {
        if s.session.is_some()
            && let Some(semi) = qwerty_semitone(c)
        {
            let note = ((s.keyboard_octave as i32 + 1) * 12 + semi as i32).clamp(0, 127) as u8;
            if s.held_ui_notes.contains(&note) {
                s.ui_note_up(note);
            } else {
                s.ui_note_down(note);
            }
            return true;
        }
        match c.to_ascii_lowercase() {
            'z' if s.session.is_some() => {
                s.keyboard_octave = (s.keyboard_octave - 1).max(1);
                return true;
            }
            'x' if s.session.is_some() => {
                s.keyboard_octave = (s.keyboard_octave + 1).min(6);
                return true;
            }
            ' ' if s.session.is_some() => {
                s.panic_all_notes_off();
                return true;
            }
            '0'..='4' if s.session.is_some() => {
                let m = (c as u8 - b'0') as u16;
                if s.organ.as_ref().is_some_and(|o| o.manual(m).is_some()) {
                    s.active_manual = m;
                    return true;
                }
            }
            _ => {}
        }
    }
    false
}

fn main() {
    let open_at_start: Option<PathBuf> = std::env::args()
        .skip(1)
        .map(PathBuf::from)
        .find(|p| p.is_file());

    let spec = AppSpec {
        min_size: Some((860.0, 560.0)),
        setup: Some(setup),
        poll: Some(poll),
        on_key: Some(on_key),
        ..AppSpec::new("Schwellwerk", (1280.0, 820.0), init, views::view)
    };

    rune::set_app_id("dev.schwellwerk.organ");
    let app = App::new(spec).on_close(|s: &mut AppState, _| {
        s.session = None;
    });
    let handle = app.handle();
    let app = app.on_ready(move |_| {
        if let Some(path) = open_at_start.clone() {
            handle.update(move |s: &mut AppState, _| {
                s.open_at_start = Some(path);
            });
        }
    });
    app.run();
}
