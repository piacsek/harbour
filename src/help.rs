use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use unicode_segmentation::UnicodeSegmentation;

use crate::footer;
use crate::keymap::{Action, Keymap};
use crate::rename;
use crate::state;
use crate::text;

pub enum Keys {
    Fixed,
    Footer,
    Bound(Action),
    Pair(Action, Action, &'static str, &'static str),
    Prefix,
}

pub type Group = (&'static str, &'static [(Keys, &'static str, &'static str)]);

pub const KEYS: &[Group] = &[
    (
        "SESSIONS",
        &[
            (Keys::Bound(Action::New), "n", "start: directory and agent"),
            (Keys::Bound(Action::End), "x", "end, or forget if ended"),
            (Keys::Bound(Action::Close), "X", "end and forget"),
            (Keys::Fixed, "C-/ 1‥9", "jump to card (9 = last)"),
            (Keys::Prefix, "C-/ C-/", "previous session"),
            (
                Keys::Bound(Action::Mission),
                "C-/ m",
                "every session as a tile",
            ),
        ],
    ),
    (
        "MOVE",
        &[
            (Keys::Fixed, "j k", "select down / up"),
            (Keys::Fixed, "gg G", "select first / last"),
            (Keys::Fixed, "J K", "move card down / up"),
            (Keys::Fixed, "⏎  C-l", "focus or resume"),
            (Keys::Fixed, "C-l", "editor, from Claude Code"),
            (Keys::Fixed, "C-h", "back to sidebar / Claude Code"),
            (
                Keys::Pair(
                    Action::Sidebar,
                    Action::Pane,
                    "focus the sidebar",
                    "focus the pane",
                ),
                "C-/ h l",
                "sidebar / pane",
            ),
        ],
    ),
    (
        "LAYOUT",
        &[
            (
                Keys::Bound(Action::Zoom),
                "C-/ z",
                "zoom to full screen / back",
            ),
            (
                Keys::Bound(Action::Side),
                "C-/ \\",
                "side by side (120+ cols)",
            ),
            (
                Keys::Pair(
                    Action::SwapLeft,
                    Action::SwapRight,
                    "swap the halves",
                    "swap the halves",
                ),
                "C-/ { }",
                "swap the halves",
            ),
            (
                Keys::Pair(
                    Action::Narrower,
                    Action::Wider,
                    "sidebar narrower",
                    "sidebar wider",
                ),
                "C-/ - =",
                "sidebar narrower / wider",
            ),
        ],
    ),
    (
        "FIND & EDIT",
        &[
            (Keys::Bound(Action::Find), "C-/ s", "find a session by name"),
            (Keys::Bound(Action::Rename), "C-/ r", "rename the card"),
            (
                Keys::Bound(Action::Editor),
                "C-/ e",
                "next editor (one per dir)",
            ),
        ],
    ),
    (
        "OTHER",
        &[
            (Keys::Bound(Action::Usage), "C-/ u", "Claude Code usage"),
            (Keys::Bound(Action::Changelog), "C-/ c", "changelog"),
            (
                Keys::Bound(Action::SendPrefix),
                "C-/ p",
                "send C-/ to the program",
            ),
            (Keys::Bound(Action::Quit), "C-/ q", "quit (asks if busy)"),
            (Keys::Footer, "C-/ ?", "this help"),
        ],
    ),
];

pub const TITLE: &str = " harbour help ";
const MARGIN: &str = "  ";
const DEFAULT_PREFIX: &str = "C-/";
const GAP: usize = 4;
const NARROWEST_KEYS: usize = 6;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub keys: String,
    pub what: String,
    pub prefixed: bool,
}

type Cell = Vec<Span<'static>>;

pub fn groups(keymap: &Keymap) -> Vec<(&'static str, Vec<Row>)> {
    gathered(keymap, false)
}

pub fn every(keymap: &Keymap) -> Vec<(&'static str, Vec<Row>)> {
    gathered(keymap, true)
}

fn gathered(keymap: &Keymap, footer: bool) -> Vec<(&'static str, Vec<Row>)> {
    let prefix = prefix(keymap);
    KEYS.iter()
        .map(|(title, rows)| {
            let rows = rows
                .iter()
                .filter_map(|(keys, written, what)| {
                    row(keymap, &prefix, keys, written, what, footer)
                })
                .collect();
            (*title, rows)
        })
        .filter(|(_, rows): &(&str, Vec<Row>)| !rows.is_empty())
        .collect()
}

pub fn lines(keymap: &Keymap, accent: Color, room: usize) -> Vec<Line<'static>> {
    let wide = laid_out(keymap, accent, true);
    if width(&wide) <= room {
        wide
    } else {
        laid_out(keymap, accent, false)
    }
}

pub fn matching(keymap: &Keymap, query: &str) -> Vec<(&'static str, Vec<Row>)> {
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    groups(keymap)
        .into_iter()
        .map(|(title, rows)| {
            let rows = rows
                .into_iter()
                .filter(|row| words.is_empty() || words.iter().any(|word| holds(row, word)))
                .collect();
            (title, rows)
        })
        .filter(|(_, rows): &(&str, Vec<Row>)| !rows.is_empty())
        .collect()
}

pub fn found(keymap: &Keymap, accent: Color, room: usize, query: &str) -> Vec<Line<'static>> {
    let groups = matching(keymap, query);
    if groups.is_empty() {
        let said = format!("no action matches \"{query}\"");
        let room = room.saturating_sub(2 * MARGIN.len() + 2);
        return vec![Line::from(format!("{MARGIN}{}", text::fit(&said, room)))];
    }
    let wide = arranged(&groups, accent, true);
    if width(&wide) <= room {
        wide
    } else {
        arranged(&groups, accent, false)
    }
}

pub fn search_footer(
    query: &str,
    cursor: usize,
    first: usize,
    room: usize,
) -> (Line<'static>, usize, usize) {
    let graphemes: Vec<&str> = query.graphemes(true).collect();
    let cleaned = |graphemes: &[&str]| -> String {
        graphemes
            .iter()
            .map(|grapheme| match *grapheme {
                " " => (*grapheme).to_string(),
                _ => text::clean(grapheme),
            })
            .collect()
    };
    let query = cleaned(&graphemes);
    let before = cleaned(&graphemes[..cursor.min(graphemes.len())]);
    let lead = " / ";
    let whole = format!("{lead}{query}  Esc clear \u{b7} Esc close ");
    if text::columns(&whole) <= room {
        return (
            Line::from(whole),
            text::columns(lead) + text::columns(&before),
            0,
        );
    }
    let (shown, at, first) = rename::scrolled(
        &query,
        before.graphemes(true).count(),
        first,
        room.saturating_sub(text::columns(lead) + 1),
    );
    (
        Line::from(format!("{lead}{shown} ")),
        text::columns(lead) + at,
        first,
    )
}

fn holds(row: &Row, word: &str) -> bool {
    row.what.to_lowercase().contains(word) || row.keys.to_lowercase().contains(word)
}

pub fn width(lines: &[Line]) -> usize {
    lines.iter().map(Line::width).max().unwrap_or_default() + MARGIN.len() + 2
}

fn laid_out(keymap: &Keymap, accent: Color, wide: bool) -> Vec<Line<'static>> {
    let mut lines = arranged(&groups(keymap), accent, wide);
    let mut legend = vec![Span::from(MARGIN)];
    legend.extend(state::legend().spans);
    lines.push(Line::default());
    lines.push(Line::from(legend));
    lines
}

fn arranged(groups: &[(&'static str, Vec<Row>)], accent: Color, wide: bool) -> Vec<Line<'static>> {
    let keys = groups
        .iter()
        .flat_map(|(_, rows)| rows)
        .map(|row| text::columns(&row.keys))
        .max()
        .unwrap_or_default()
        .max(NARROWEST_KEYS)
        + 1;
    let split = if wide { split(groups) } else { groups.len() };
    let left = column(&groups[..split], keys, accent);
    let right = column(&groups[split..], keys, accent);
    let width = left.iter().map(cell_width).max().unwrap_or_default();
    (0..left.len().max(right.len()))
        .map(|at| {
            let mut spans = vec![Span::from(MARGIN)];
            let left = left.get(at).cloned().unwrap_or_default();
            let right = right.get(at).cloned().unwrap_or_default();
            if !right.is_empty() {
                let pad = width - cell_width(&left) + GAP;
                spans.extend(left);
                spans.push(Span::from(" ".repeat(pad)));
                spans.extend(right);
            } else if !left.is_empty() {
                spans.extend(left);
            } else {
                return Line::default();
            }
            Line::from(spans)
        })
        .collect()
}

pub fn prefix_title(keymap: &Keymap, accent: Color) -> Line<'static> {
    Line::from(vec![
        Span::from(" "),
        Span::styled(prefix(keymap), key_style(true, accent)),
        Span::from(" is the prefix "),
    ])
}

pub fn footer(keymap: &Keymap) -> Line<'static> {
    match keymap.key_of(Action::Help) {
        Some(help) => Line::from(format!(" {help} or Esc to close ")),
        None => Line::from(" Esc to close "),
    }
}

pub fn prefix(keymap: &Keymap) -> String {
    keymap.prefix_name().replace("Space", "\u{2423}")
}

fn row(
    keymap: &Keymap,
    prefix: &str,
    keys: &Keys,
    written: &str,
    what: &str,
    footer: bool,
) -> Option<Row> {
    let (prefixed, fixed) = match written.strip_prefix(DEFAULT_PREFIX) {
        Some(rest) => (true, rest.trim_start()),
        None => (false, written),
    };
    let (keys, what) = match keys {
        Keys::Fixed => (fixed.to_string(), what),
        Keys::Footer if footer => (keymap.key_of(Action::Help)?.to_string(), what),
        Keys::Footer => return None,
        Keys::Bound(action) => (keymap.key_of(*action)?.to_string(), what),
        Keys::Pair(first, second, alone_first, alone_second) => {
            match (keymap.key_of(*first), keymap.key_of(*second)) {
                (Some(a), Some(b)) => (format!("{a} {b}"), what),
                (Some(a), None) => (a.to_string(), *alone_first),
                (None, Some(b)) => (b.to_string(), *alone_second),
                (None, None) => return None,
            }
        }
        Keys::Prefix => (prefix.to_string(), what),
    };
    Some(Row {
        keys,
        what: what.replace(DEFAULT_PREFIX, prefix),
        prefixed,
    })
}

fn split(groups: &[(&str, Vec<Row>)]) -> usize {
    (1..groups.len())
        .min_by_key(|at| height(&groups[..*at]).max(height(&groups[*at..])))
        .unwrap_or(groups.len())
}

fn height(groups: &[(&str, Vec<Row>)]) -> usize {
    groups.iter().map(|(_, rows)| rows.len() + 2).sum::<usize>() - 1
}

fn column(groups: &[(&'static str, Vec<Row>)], keys: usize, accent: Color) -> Vec<Cell> {
    let mut cells = Vec::new();
    for (title, rows) in groups {
        if !cells.is_empty() {
            cells.push(Cell::new());
        }
        cells.push(vec![Span::styled(*title, Modifier::BOLD)]);
        for row in rows {
            let pad = keys - text::columns(&row.keys);
            cells.push(vec![
                Span::styled(row.keys.clone(), key_style(row.prefixed, accent)),
                Span::from(" ".repeat(pad)),
                Span::styled(row.what.clone(), Modifier::DIM),
            ]);
        }
    }
    cells
}

fn cell_width(cell: &Cell) -> usize {
    cell.iter().map(|span| text::columns(&span.content)).sum()
}

pub fn key_style(prefixed: bool, accent: Color) -> Style {
    let bold = Style::default().add_modifier(Modifier::BOLD);
    if prefixed { bold.fg(accent) } else { bold }
}

pub fn upgrade(running: &str, newer: &str, accent: Color, room: usize) -> Vec<Line<'static>> {
    let whole = format!(
        "{MARGIN}harbour {} \u{b7} v{newer} available: brew upgrade harbour",
        footer::version(running)
    );
    vec![
        Line::default(),
        Line::styled(text::fit(&whole, room), accent),
    ]
}
