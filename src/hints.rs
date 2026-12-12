use ratatui::style::{Color, Modifier};
use ratatui::text::{Line, Span};

use crate::help;
use crate::keymap::{Action, Keymap};
use crate::text;

struct Hint {
    keys: String,
    prefixed: bool,
    what: &'static str,
}

const GAP: &str = "  ";

pub fn sidebar(keymap: &Keymap, accent: Color, room: usize) -> Line<'static> {
    fitted(
        vec![
            plain(keymap.key_of(Action::New).map(String::from), "new"),
            plain(keymap.key_of(Action::End).map(String::from), "end"),
            plain(Some("⏎".to_string()), "open"),
            plain(Some("j/k".to_string()), "select"),
            prefixed(keymap, Action::Find, "find"),
        ],
        keymap,
        accent,
        room,
    )
}

pub fn empty(keymap: &Keymap, accent: Color, room: usize) -> Line<'static> {
    fitted(
        vec![plain(keymap.key_of(Action::New).map(String::from), "new")],
        keymap,
        accent,
        room,
    )
}

pub fn no_session(keymap: &Keymap) -> String {
    match keymap.key_of(Action::New) {
        Some(key) => format!("No session yet: press {key} to start one."),
        None => "No session yet.".to_string(),
    }
}

pub fn pane(keymap: &Keymap, accent: Color, room: usize) -> Line<'static> {
    fitted(
        vec![
            prefixed(keymap, Action::Sidebar, "sidebar"),
            prefixed(keymap, Action::Zoom, "zoom"),
            prefixed(keymap, Action::Editor, "editor"),
        ],
        keymap,
        accent,
        room,
    )
}

fn plain(keys: Option<String>, what: &'static str) -> Option<Hint> {
    keys.map(|keys| Hint {
        keys,
        prefixed: false,
        what,
    })
}

fn prefixed(keymap: &Keymap, action: Action, what: &'static str) -> Option<Hint> {
    keymap.key_of(action).map(|key| Hint {
        keys: format!("{} {key}", help::prefix(keymap)),
        prefixed: true,
        what,
    })
}

fn fitted(hints: Vec<Option<Hint>>, keymap: &Keymap, accent: Color, room: usize) -> Line<'static> {
    let help = prefixed(keymap, Action::Help, "help");
    let mut shown: Vec<Hint> = hints.into_iter().flatten().collect();
    loop {
        let all: Vec<&Hint> = shown.iter().chain(help.iter()).collect();
        if all.is_empty() {
            return Line::default();
        }
        if width(&all) <= room {
            return drawn(&all, accent);
        }
        if shown.pop().is_none() {
            return Line::default();
        }
    }
}

fn width(hints: &[&Hint]) -> usize {
    hints
        .iter()
        .map(|hint| GAP.len() + text::columns(&hint.keys) + 1 + hint.what.len())
        .sum::<usize>()
        - 1
}

fn drawn(hints: &[&Hint], accent: Color) -> Line<'static> {
    let mut spans = Vec::new();
    for (at, hint) in hints.iter().enumerate() {
        spans.push(Span::from(if at == 0 { " " } else { GAP }));
        spans.push(Span::styled(
            hint.keys.clone(),
            help::key_style(hint.prefixed, accent),
        ));
        spans.push(Span::from(" "));
        spans.push(Span::styled(hint.what, Modifier::DIM));
    }
    Line::from(spans)
}
