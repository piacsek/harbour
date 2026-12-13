use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};

use crate::icons;
use crate::registry::{Record, Status};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Working,
    Blocked,
    Idle,
    Exited,
    Unknown,
}

impl State {
    pub fn of(exited: bool, record: Option<&Record>) -> State {
        if exited {
            return State::Exited;
        }
        match record.map(|record| record.status) {
            Some(Status::Busy | Status::Shell) => State::Working,
            Some(Status::Waiting) => State::Blocked,
            Some(Status::Idle) => State::Idle,
            _ => State::Unknown,
        }
    }

    pub fn glyph(self) -> &'static str {
        match self {
            State::Working => "●",
            State::Blocked => "◉",
            State::Idle | State::Exited => "○",
            State::Unknown => "·",
        }
    }

    pub fn style(self) -> Style {
        match self {
            State::Working => Style::default().fg(Color::Yellow),
            State::Blocked => Style::default().fg(Color::Red),
            State::Idle | State::Exited => Style::default().add_modifier(Modifier::DIM),
            State::Unknown => Style::default(),
        }
    }

    pub fn sgr(self) -> Option<&'static str> {
        let style = self.style();
        match style.fg {
            Some(Color::Yellow) => Some("33"),
            Some(Color::Red) => Some("31"),
            _ if style.add_modifier.contains(Modifier::DIM) => Some("2"),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Counts {
    pub blocked: usize,
    pub working: usize,
    pub idle: usize,
    pub unknown: usize,
}

impl Counts {
    pub fn of(states: impl Iterator<Item = State>) -> Counts {
        states.fold(Counts::default(), |mut counts, state| {
            match state {
                State::Working => counts.working += 1,
                State::Blocked => counts.blocked += 1,
                State::Idle | State::Exited => counts.idle += 1,
                State::Unknown => counts.unknown += 1,
            }
            counts
        })
    }

    pub fn plus(self, other: Counts) -> Counts {
        Counts {
            blocked: self.blocked.saturating_add(other.blocked),
            working: self.working.saturating_add(other.working),
            idle: self.idle.saturating_add(other.idle),
            unknown: self.unknown.saturating_add(other.unknown),
        }
    }
}

pub fn status_line(counts: Counts) -> String {
    [
        (State::Blocked, "fg=red", counts.blocked),
        (State::Working, "fg=yellow", counts.working),
        (State::Idle, "dim", counts.idle),
        (State::Unknown, "fg=brightblack", counts.unknown),
    ]
    .into_iter()
    .filter(|(_, _, count)| *count > 0)
    .map(|(state, style, count)| format!("#[{style}]{} {count}#[default]", state.glyph()))
    .collect::<Vec<_>>()
    .join(" ")
}

pub fn counts<'a>(sessions: impl Iterator<Item = (bool, Option<&'a Record>)>) -> Counts {
    Counts::of(sessions.map(|(exited, record)| State::of(exited, record)))
}

pub fn sidebar_title(
    counts: Counts,
    width: usize,
    nerd_font: bool,
    accent: Color,
) -> Line<'static> {
    named_title("harbour", counts, width, nerd_font, accent)
}

pub fn named_title(
    name: &str,
    counts: Counts,
    width: usize,
    nerd_font: bool,
    accent: Color,
) -> Line<'static> {
    let icon = Span::styled(if nerd_font { icons::ANCHOR } else { "≈" }, accent);
    let iconed = |rest: &str| vec![Span::from(" "), icon.clone(), Span::from(rest.to_string())];
    let mut fitting = [
        tallied(iconed(&format!(" {name} ")), counts, " "),
        tallied(iconed(" "), counts, " "),
        tallied(iconed(" "), counts, ""),
    ]
    .into_iter();
    fitting
        .find(|line| line.width() <= width)
        .unwrap_or_else(|| match counts == Counts::default() {
            true => Line::default(),
            false => counted(" ", counts, ""),
        })
}

pub fn title(counts: Counts, width: usize) -> Line<'static> {
    let full = counted(" sessions ", counts, " ");
    if full.width() <= width {
        full
    } else if counts == Counts::default() {
        Line::default()
    } else {
        counted(" ", counts, "")
    }
}

fn counted(lead: &str, counts: Counts, gap: &str) -> Line<'static> {
    tallied(vec![Span::from(lead.to_string())], counts, gap)
}

fn tallied(mut spans: Vec<Span<'static>>, counts: Counts, gap: &str) -> Line<'static> {
    let tally = tally(counts, gap);
    if !tally.is_empty() {
        spans.extend(tally);
        spans.push(Span::from(" "));
    }
    Line::from(spans)
}

pub fn tally(counts: Counts, gap: &str) -> Vec<Span<'static>> {
    let mut spans = Vec::new();
    for (glyph, style, count) in [
        ("●", State::Working.style(), counts.working),
        ("◉", State::Blocked.style(), counts.blocked),
        ("○", Style::default(), counts.idle),
        ("·", Style::default(), counts.unknown),
    ] {
        if count > 0 {
            if !spans.is_empty() {
                spans.push(Span::from(" "));
            }
            spans.push(Span::styled(glyph, style));
            spans.push(Span::from(format!("{gap}{count}")));
        }
    }
    spans
}

pub fn legend() -> Line<'static> {
    let mut spans = Vec::new();
    for (state, what) in [
        (State::Working, " working"),
        (State::Blocked, " waiting on you"),
        (State::Idle, " idle / exited / stopped"),
        (State::Unknown, " unknown"),
    ] {
        if !spans.is_empty() {
            spans.push(Span::from("   "));
        }
        spans.push(Span::styled(state.glyph(), state.style()));
        spans.push(Span::styled(what, Modifier::DIM));
    }
    Line::from(spans)
}
