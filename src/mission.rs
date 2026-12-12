use std::ops::Range;
use std::time::SystemTime;

use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::BorderType;
use unicode_segmentation::UnicodeSegmentation;

use crate::card::{Ended, exited};
use crate::facts::Colors;
use crate::keymap::{Action, Keymap};
use crate::rename::scrolled;
use crate::state::{Counts, State, named_title};
use crate::text::{clean, columns, fit, fit_end};
use crate::transcript::Tool;
use crate::zoom::{Headline, info};

pub const MOST: usize = 9;

const HINTS: [&str; 8] = [
    "hjkl move",
    "1-9 select",
    "⏎ zoom",
    "Esc back",
    "s order",
    "/ filter",
    "w waiting",
    "[ ] page",
];
const TYPING: [&str; 2] = ["⏎ keep", "Esc clear"];
const WAITING_ONLY: &str = "waiting only";
const SIDEBAR_ORDER: &str = "sidebar order";
const NAME: &str = "mission control";
const CUT: &str = "…";
const CHIP_GAP: &str = "   ";
const WIDE_OF: (usize, usize) = (3, 4);
const STATUS_ROWS: usize = 4;
const SMALL: (u16, u16) = (30, 6);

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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Marks<'a> {
    pub waiting: bool,
    pub query: &'a str,
    pub sidebar: bool,
}

pub fn marks(title: &Line, marks: &Marks, accent: Color, room: usize) -> Line<'static> {
    let candidates = [
        marks
            .waiting
            .then(|| Span::styled(format!(" {WAITING_ONLY} "), Style::new().fg(accent))),
        query_mark(title, marks, room),
        marks
            .sidebar
            .then(|| Span::from(format!(" {SIDEBAR_ORDER} "))),
    ];
    let mut wide = title.width();
    let mut spans = Vec::new();
    for span in candidates.into_iter().flatten() {
        wide += span.width();
        if wide > room {
            break;
        }
        spans.push(span);
    }
    Line::from(spans)
}

fn query_mark(title: &Line, marks: &Marks, room: usize) -> Option<Span<'static>> {
    if marks.query.is_empty() {
        return None;
    }
    let others = usize::from(marks.waiting) * columns(&format!(" {WAITING_ONLY} "))
        + usize::from(marks.sidebar) * columns(&format!(" {SIDEBAR_ORDER} "));
    let left = room.saturating_sub(title.width() + others);
    let whole = format!(" /{} ", marks.query);
    if columns(&whole) <= left {
        return Some(Span::from(whole));
    }
    let inner = left.saturating_sub(3);
    (inner > columns(CUT)).then(|| Span::from(format!(" /{} ", cut_start(marks.query, inner))))
}

pub fn page(selected: usize, count: usize) -> Range<usize> {
    let start = selected / MOST * MOST;
    start.min(count)..(start + MOST).min(count)
}

pub fn turn(selected: usize, count: usize, forward: bool) -> usize {
    let start = selected / MOST * MOST;
    match forward {
        true if start + MOST < count => start + MOST,
        false if start >= MOST => start - MOST,
        _ => selected,
    }
}

pub fn dots(selected: usize, count: usize) -> Line<'static> {
    let pages = count.div_ceil(MOST);
    if pages < 2 {
        return Line::default();
    }
    let current = selected / MOST;
    let mut spans = Vec::new();
    for shown in 0..pages {
        if shown > 0 {
            spans.push(Span::from(" "));
        }
        spans.push(if shown == current {
            Span::from("●")
        } else {
            Span::styled("○", Modifier::DIM)
        });
    }
    Line::from(spans)
}

pub fn matches(query: &str, headline: &Headline) -> bool {
    let query = query.to_lowercase();
    headline.title.to_lowercase().contains(&query)
        || headline.repository.to_lowercase().contains(&query)
}

pub fn typing(
    query: &str,
    cursor: usize,
    first: usize,
    room: usize,
) -> (Line<'static>, usize, usize) {
    let typed = format!("/{query}");
    let before: String = query.graphemes(true).take(cursor).collect();
    let shown = (1..=TYPING.len()).rev().find_map(|kept| {
        let hints: String = TYPING[..kept]
            .iter()
            .map(|hint| format!(" · {hint}"))
            .collect();
        (columns(&typed) + columns(&hints) <= room).then_some(hints)
    });
    let Some(hints) = shown else {
        let (shown, at, first) = scrolled(
            query,
            before.graphemes(true).count(),
            first,
            room.saturating_sub(1),
        );
        let at = (1 + at).min(room.saturating_sub(1));
        return (Line::from(format!("/{shown}")), at, first);
    };
    (
        Line::from(vec![Span::from(typed), Span::styled(hints, Modifier::DIM)]),
        1 + columns(&before),
        0,
    )
}

fn cut_start(text: &str, room: usize) -> String {
    let mut kept: Vec<char> = Vec::new();
    for c in text.chars().rev() {
        let mut next = kept.clone();
        next.insert(0, c);
        let joined: String = next.iter().collect();
        if columns(&joined) + columns(CUT) > room {
            break;
        }
        kept = next;
    }
    format!("{CUT}{}", kept.iter().collect::<String>())
}

pub fn nothing(query: &str) -> Line<'static> {
    let text = if query.is_empty() {
        "no session is waiting".to_string()
    } else {
        format!("no session matches \"{query}\"")
    };
    Line::styled(text, Modifier::DIM)
}

pub fn title(nerd_font: bool, accent: Color, counts: Counts, room: usize) -> Line<'static> {
    named_title(NAME, counts, room, nerd_font, accent)
}

pub fn zoom_areas(grid: Rect) -> (Rect, Rect) {
    let tile = Rect {
        height: grid.height.saturating_sub(1),
        ..grid
    };
    let row = Rect {
        y: tile.bottom(),
        height: grid.height - tile.height,
        ..grid
    };
    (tile, row)
}

pub fn strip(chips: &[Headline], zoomed: usize, room: usize) -> Line<'static> {
    let texts: Vec<String> = chips
        .iter()
        .enumerate()
        .map(|(index, chip)| format!("{} {} {}", index + 1, chip.state.glyph(), chip.title))
        .collect();
    let Some(zoomed_text) = texts.get(zoomed) else {
        return Line::default();
    };
    let last = texts.len().saturating_sub(1);
    let (mut low, mut high) = (0, last);
    let wide = |low: usize, high: usize| {
        let markers = usize::from(low > 0) + usize::from(high < last);
        1 + texts[low..=high]
            .iter()
            .map(|text| columns(text))
            .sum::<usize>()
            + 2
            + markers * (columns(CUT) + CHIP_GAP.len())
            + (high - low) * CHIP_GAP.len()
    };
    while wide(low, high) > room && (low < zoomed || high > zoomed) {
        if zoomed - low > high - zoomed {
            low += 1;
        } else {
            high -= 1;
        }
    }
    let over = wide(low, high).saturating_sub(room);
    let zoomed_text = fit(zoomed_text, columns(zoomed_text).saturating_sub(over));
    let mut spans = vec![Span::from(" ")];
    let mut pieces: Vec<Span<'static>> = Vec::new();
    if low > 0 {
        pieces.push(Span::from(CUT));
    }
    for index in low..=high {
        let style = chips[index].state.style();
        pieces.push(if index == zoomed {
            Span::styled(
                format!("[{zoomed_text}]"),
                style.add_modifier(Modifier::BOLD),
            )
        } else {
            Span::styled(texts[index].clone(), style)
        });
    }
    if high < last {
        pieces.push(Span::from(CUT));
    }
    for (index, piece) in pieces.into_iter().enumerate() {
        if index > 0 {
            spans.push(Span::from(CHIP_GAP));
        }
        spans.push(piece);
    }
    Line::from(spans)
}

pub fn zoom_footer(title: &str, keymap: &Keymap, room: usize) -> Line<'static> {
    let prefix = keymap.prefix_name();
    let mut hints = vec![format!("typing goes to {title}")];
    match (keymap.key_of(Action::Sidebar), keymap.key_of(Action::Pane)) {
        (Some(back), Some(next)) => hints.push(format!("{prefix} {back} {next} flip")),
        (Some(key), None) | (None, Some(key)) => hints.push(format!("{prefix} {key} flip")),
        (None, None) => {}
    }
    if let Some(grid) = keymap.key_of(Action::Zoom) {
        hints.push(format!("{prefix} {grid} grid"));
    }
    let shown = (1..=hints.len())
        .rev()
        .map(|kept| hints[..kept].join(" · "))
        .find(|text| columns(text) <= room)
        .unwrap_or_else(|| fit(&hints[0], room));
    Line::styled(shown, Modifier::DIM)
}

pub fn input_box(rows: &[String], width: u16) -> Option<usize> {
    (0..rows.len().saturating_sub(1))
        .rev()
        .find(|top| boxed(rows, *top, width))
}

fn boxed(rows: &[String], top: usize, width: u16) -> bool {
    if !rule(&rows[top], '╭', '╮', width) || !prompt(&rows[top + 1]) {
        return false;
    }
    let bottom = rows[top + 2..]
        .iter()
        .position(|row| row.trim().is_empty() || rule(row, '╰', '╯', 0))
        .map(|offset| top + 2 + offset);
    bottom.is_some_and(|bottom| {
        rule(&rows[bottom], '╰', '╯', width)
            && rows[bottom + 1..]
                .iter()
                .filter(|row| !row.trim().is_empty())
                .count()
                <= STATUS_ROWS
    })
}

fn rule(row: &str, left: char, right: char, width: u16) -> bool {
    let row = row.trim();
    let line = row.strip_prefix(left).unwrap_or(row);
    let line = line.strip_suffix(right).unwrap_or(line);
    let wide = row.chars().count() * WIDE_OF.1 >= usize::from(width) * WIDE_OF.0;
    wide && !line.is_empty() && line.chars().all(|c| c == '─')
}

fn prompt(row: &str) -> bool {
    let row = row.trim();
    let row = row.strip_prefix('│').unwrap_or(row).trim_start();
    row.starts_with(['>', '❯', '!', '#'])
}

pub fn small(tile: Rect) -> bool {
    tile.width < SMALL.0 || tile.height < SMALL.1
}

pub fn summary(
    headline: &Headline,
    ended: Option<&Ended>,
    tool: Option<&Tool>,
    room: usize,
) -> Vec<Line<'static>> {
    vec![
        Line::from(fit(&headline.title, room)),
        state_line(headline, ended, room),
        Line::from(tool.map(|tool| called(tool, room)).unwrap_or_default()),
    ]
}

fn called(tool: &Tool, room: usize) -> String {
    let name = clean(&tool.name);
    let left = room.saturating_sub(columns(&name) + 1);
    match &tool.input {
        Some(path) if tool.path && left > 0 => format!("{name} {}", fit_end(&clean(path), left)),
        _ => fit(&clean(&tool.to_string()), room),
    }
}

fn state_line(headline: &Headline, ended: Option<&Ended>, room: usize) -> Line<'static> {
    if room == 0 {
        return Line::default();
    }
    let (word, style) = match (ended, headline.state) {
        (Some(Ended::Stopped(_)), _) => ("stopped".to_string(), Style::new()),
        (Some(Ended::Exited(code)), _) => exited(code),
        (None, State::Working) => ("working".to_string(), Style::new()),
        (None, State::Blocked) => ("waiting on you".to_string(), Style::new()),
        (None, State::Idle) => ("idle".to_string(), Style::new()),
        (None, State::Exited) => ("exited".to_string(), Style::new()),
        (None, State::Unknown) => ("unknown".to_string(), Style::new()),
    };
    let state = headline.state;
    let mut spans = vec![Span::styled(state.glyph(), state.style())];
    if room < 3 {
        return Line::from(spans);
    }
    let worded = 2 + columns(&word);
    spans.push(Span::from(" "));
    spans.push(Span::styled(fit(&word, room - 2), style));
    if let Some(age) = &headline.age
        && worded + 1 + columns(age) <= room
    {
        spans.push(Span::from(" "));
        spans.push(Span::styled(age.clone(), Modifier::DIM));
    }
    Line::from(spans)
}
