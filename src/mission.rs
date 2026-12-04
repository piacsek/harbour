use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier};
use ratatui::text::{Line, Span};

use crate::icons;
use crate::state::State;
use crate::text::{columns, fit};

pub const MOST: usize = 9;

const HINTS: [&str; 4] = ["hjkl move", "1-9 select", "⏎ open", "Esc back"];
const NAME: &str = " mission control";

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

pub fn label(number: usize, state: State, title: &str, room: usize) -> Line<'static> {
    let number = Span::from(format!(" {number} "));
    if room < 3 {
        return Line::default();
    }
    if room < 5 {
        return Line::from(number);
    }
    let mut spans = vec![
        number,
        Span::styled(state.glyph(), state.style()),
        Span::from(" "),
    ];
    let left = room.saturating_sub(6);
    if left > 0 && !title.is_empty() {
        spans.push(Span::from(format!("{} ", fit(title, left))));
    }
    Line::from(spans)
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

pub fn title(nerd_font: bool, accent: Color, room: usize) -> Line<'static> {
    let icon = if nerd_font { icons::ANCHOR } else { "≈" };
    let mut spans = vec![Span::from(" "), Span::styled(icon, accent)];
    if 1 + columns(icon) + columns(NAME) <= room {
        spans.push(Span::from(NAME));
    }
    Line::from(spans)
}
