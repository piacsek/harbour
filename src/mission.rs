use std::time::SystemTime;

use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::BorderType;

use crate::card::{Ended, exited};
use crate::facts::Colors;
use crate::state::{Counts, State, named_title};
use crate::text::columns;
use crate::zoom::{Headline, info};

pub const MOST: usize = 9;

const HINTS: [&str; 5] = ["hjkl move", "1-9 select", "⏎ open", "Esc back", "s order"];
const SIDEBAR_ORDER: &str = "sidebar order";
const NAME: &str = "mission control";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    Left,
    Down,
    Up,
    Right,
}

pub fn grid(count: usize) -> (usize, usize) {
    match count.min(MOST) {
        0..=2 => (count.clamp(1, 2), 1),
        3..=4 => (2, 2),
        5..=6 => (3, 2),
        _ => (3, 3),
    }
}

pub fn tiles(area: Rect, count: usize) -> Vec<Rect> {
    let count = count.min(MOST);
    let (wide, high) = grid(count);
    let xs = cuts(area.x, area.width, wide);
    let ys = cuts(area.y, area.height, high);
    (0..count)
        .map(|index| {
            let (x, width) = xs[index % wide];
            let (y, height) = ys[index / wide];
            Rect::new(x, y, width, height)
        })
        .collect()
}

fn cuts(start: u16, length: u16, parts: usize) -> Vec<(u16, u16)> {
    let parts16 = u16::try_from(parts).unwrap_or(1);
    let each = length / parts16;
    (0..parts16)
        .map(|part| {
            let size = if part + 1 == parts16 {
                length - each * part
            } else {
                each
            };
            (start + each * part, size)
        })
        .collect()
}

pub fn label(
    number: usize,
    headline: &Headline,
    room: usize,
    colors: &Colors,
    icons: bool,
) -> Line<'static> {
    if room < 3 {
        return Line::default();
    }
    if room < 5 {
        return Line::from(format!(" {number} "));
    }
    let number = format!(" {number}");
    let mut spans = vec![Span::from(number.clone())];
    spans.extend(info(headline, room - columns(&number), colors, icons));
    Line::from(spans)
}

pub fn border(state: State, selected: bool, accent: Color) -> (BorderType, Style) {
    let kind = match state {
        State::Blocked => BorderType::Thick,
        _ => BorderType::Plain,
    };
    let style = match state {
        _ if selected => Style::new().fg(accent).add_modifier(Modifier::BOLD),
        State::Blocked | State::Idle | State::Exited => state.style(),
        State::Working | State::Unknown => Style::new(),
    };
    (kind, style)
}

pub fn note(headline: &Headline, ended: Option<&Ended>, room: usize) -> Line<'static> {
    let (text, style) = match (ended, headline.state, &headline.age) {
        (Some(Ended::Stopped(_)), _, _) => ("stopped".to_string(), Style::new()),
        (Some(Ended::Exited(code)), _, _) => exited(code),
        (None, State::Blocked, _) => ("waiting on you".to_string(), Style::new()),
        (None, State::Idle, Some(age)) => (format!("idle {age}"), Style::new()),
        (None, State::Idle, None) => ("idle".to_string(), Style::new()),
        (None, State::Exited, _) => ("exited".to_string(), Style::new()),
        (None, State::Working | State::Unknown, _) => return Line::default(),
    };
    if columns(&text) + 2 > room {
        return Line::default();
    }
    Line::from(vec![
        Span::from(" "),
        Span::styled(text, style),
        Span::from(" "),
    ])
    .right_aligned()
}

pub fn order(waits: &[Option<Option<SystemTime>>], sidebar: bool) -> Vec<usize> {
    let mut shown: Vec<usize> = (0..waits.len()).collect();
    if !sidebar {
        shown.sort_by_key(|&index| match waits[index] {
            Some(since) => (false, since.is_none(), since),
            None => (true, false, None),
        });
    }
    shown.truncate(MOST);
    shown
}

pub fn step(selected: usize, count: usize, direction: Move) -> usize {
    let count = count.min(MOST);
    let (wide, _) = grid(count);
    let last = count.saturating_sub(1);
    let column = selected % wide;
    match direction {
        Move::Left if column > 0 => selected - 1,
        Move::Right if column + 1 < wide => (selected + 1).min(last),
        Move::Up if selected >= wide => selected - wide,
        Move::Down if selected / wide < last / wide => (selected + wide).min(last),
        _ => selected,
    }
}

pub fn footer(room: usize) -> Line<'static> {
    let shown = (0..=HINTS.len())
        .rev()
        .map(|kept| HINTS[..kept].join(" · "))
        .find(|text| columns(text) <= room)
        .unwrap_or_default();
    Line::styled(shown, Modifier::DIM)
}

pub fn sidebar_mark(title: &Line, room: usize) -> Line<'static> {
    let mark = format!(" {SIDEBAR_ORDER} ");
    if title.width() + columns(&mark) > room {
        return Line::default();
    }
    Line::from(mark)
}

pub fn title(nerd_font: bool, accent: Color, counts: Counts, room: usize) -> Line<'static> {
    named_title(NAME, counts, room, nerd_font, accent)
}
