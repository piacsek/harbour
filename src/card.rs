use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use std::time::Duration;

use crate::facts::{self, Colors, Kind};
use crate::registry::Record;
use crate::repo::Place;
use crate::state::{self, Counts, State};
use crate::text::{clean, columns, fit};
use crate::transcript::Facts;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};

const FULL: usize = 4;
const INDENT: &str = "  ";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    Cards,
    Compact,
}

impl Layout {
    pub fn name(self) -> &'static str {
        match self {
            Layout::Cards => "cards",
            Layout::Compact => "compact",
        }
    }
}

pub enum Ended {
    Exited(String),
    Stopped(&'static str),
}

pub struct Card {
    state: State,
    title: String,
    doing: Option<(String, Style)>,
    moves: bool,
    parts: Vec<(Kind, String)>,
    activity: Vec<(Kind, String)>,
    iconed: bool,
    age: Option<String>,
    repository: String,
    rows: usize,
    stopped: bool,
    compact: bool,
}

impl Card {
    pub fn new(
        title: &str,
        ended: Option<Ended>,
        record: Option<&Record>,
        place: &Place,
        elapsed: Option<Duration>,
        facts: Option<&Facts>,
    ) -> Card {
        let state = State::of(ended.is_some(), record);
        let stopped = matches!(ended, Some(Ended::Stopped(_)));
        let fact = |pick: fn(&Facts) -> Option<&String>| {
            facts
                .and_then(pick)
                .map(|text| clean(text))
                .filter(|text| !text.is_empty())
        };
        let doing = match (ended, state) {
            (Some(Ended::Exited(note)), _) => Some(exited(&note)),
            (Some(Ended::Stopped(why)), _) => Some((
                why.to_string(),
                Style::default().add_modifier(Modifier::DIM),
            )),
            (None, State::Blocked) => record
                .and_then(|record| record.waiting_for.as_deref())
                .map(|reason| (clean(reason), state.style())),
            (None, State::Working | State::Idle) => fact(|facts| facts.prompt.as_ref())
                .map(|prompt| (prompt, Style::default().add_modifier(Modifier::DIM))),
            _ => None,
        };
        let branch = facts
            .and_then(|facts| facts.branch.as_ref())
            .or(place.branch.as_ref());
        let number = facts.and_then(|facts| facts.pull_request);
        let parts = [
            branch.map(|branch| (Kind::Branch, clean(branch))),
            number.map(|number| (Kind::PullRequest, format!("#{number}"))),
        ]
        .into_iter()
        .flatten()
        .collect();
        let activity = facts
            .filter(|_| state != State::Exited)
            .map(|facts| {
                let tasks = facts.tasks.map(|tasks| {
                    let kind = if tasks.done == tasks.total {
                        Kind::TasksDone
                    } else {
                        Kind::Tasks
                    };
                    (kind, format!("{}/{}", tasks.done, tasks.total))
                });
                [
                    (facts.subagents > 0).then(|| (Kind::Subagents, facts.subagents.to_string())),
                    tasks,
                ]
                .into_iter()
                .flatten()
                .collect()
            })
            .unwrap_or_default();
        Card {
            state,
            title: fact(|facts| facts.title.as_ref()).unwrap_or_else(|| clean(title)),
            doing,
            moves: matches!(state, State::Working | State::Idle),
            parts,
            activity,
            iconed: false,
            age: elapsed.map(age),
            repository: clean(&place.repository),
            rows: FULL,
            stopped,
            compact: false,
        }
    }

    pub fn renamed(mut self, given: Option<&str>) -> Card {
        if let Some(given) = given.map(clean).filter(|given| !given.is_empty()) {
            self.title = given;
        }
        self
    }

    pub fn with_icons(mut self) -> Card {
        self.iconed = true;
        self
    }

    pub fn with_rows(mut self, rows: usize) -> Card {
        self.rows = rows;
        self
    }

    pub fn compact(mut self, selected: bool) -> Card {
        self.compact = true;
        if !selected {
            self.rows = match self.state {
                State::Working => 2,
                State::Blocked => 3,
                State::Idle | State::Exited | State::Unknown => 1,
            };
        }
        self
    }

    fn header_line(&self, room: usize, counts: Counts) -> Line<'static> {
        let tally = Line::from(state::tally(counts, " "));
        let rule = room.saturating_sub(columns(&self.repository) + tally.width() + 2);
        if !tally.spans.is_empty() && rule > 0 {
            let mut spans = vec![
                Span::styled(
                    format!("{} {}", self.repository, "─".repeat(rule)),
                    Modifier::DIM,
                ),
                Span::from(" "),
            ];
            spans.extend(tally.spans);
            return Line::from(spans);
        }
        let name = fit(&self.repository, room);
        let mut text = name.clone();
        if room > columns(&name) + 1 {
            text.push(' ');
            text.push_str(&"─".repeat(room - columns(&name) - 1));
        }
        Line::styled(text, Modifier::DIM)
    }

    fn lines(&self, width: usize, selected: bool, colors: &Colors) -> [Line<'static>; FULL] {
        let room = width.saturating_sub(INDENT.len());
        let first = self.first_line(width);
        let second = match self.doing.as_ref().filter(|_| !(selected && self.moves)) {
            Some((text, style)) => Line::from(vec![
                Span::from(INDENT),
                Span::styled(fit(text, room), *style),
            ]),
            None => Line::default(),
        };
        let mut third = vec![Span::from(INDENT)];
        third.extend(facts::fitted(&self.parts, self.iconed, colors, room));
        let mut fourth = vec![Span::from(INDENT)];
        fourth.extend(facts::fitted(&self.activity, self.iconed, colors, room));
        [first, second, Line::from(third), Line::from(fourth)]
    }

    fn compact_lines(&self, width: usize, colors: &Colors) -> [Line<'static>; FULL] {
        let room = width.saturating_sub(INDENT.len());
        let mut facts = vec![Span::from(INDENT)];
        facts.extend(facts::joined(
            &self.parts,
            &self.activity,
            self.iconed,
            colors,
            room,
        ));
        let facts = Line::from(facts);
        let first = self.first_line(width);
        if self.state != State::Blocked {
            return [first, facts, Line::default(), Line::default()];
        }
        let waiting = match &self.doing {
            Some((text, style)) => Line::from(vec![
                Span::from(INDENT),
                Span::styled(fit(text, room), *style),
            ]),
            None => Line::default(),
        };
        [first, waiting, facts, Line::default()]
    }

    fn first_line(&self, width: usize) -> Line<'static> {
        let glyph = Span::styled(self.state.glyph(), self.state.style());
        let room = width.saturating_sub(INDENT.len());
        match &self.age {
            Some(age) if room > columns(age) + 1 => {
                let title = fit(&self.title, room.saturating_sub(columns(age) + 1));
                let gap = room.saturating_sub(columns(&title) + columns(age));
                Line::from(vec![
                    glyph,
                    Span::from(format!(" {title}{}", " ".repeat(gap))),
                    Span::styled(age.clone(), Modifier::DIM),
                ])
            }
            _ => Line::from(vec![
                glyph,
                Span::from(format!(" {}", fit(&self.title, room))),
            ]),
        }
    }
}

#[derive(Default)]
pub struct Sidebar {
    offset: usize,
    colors: Colors,
}

impl Sidebar {
    pub fn with_colors(colors: Colors) -> Sidebar {
        Sidebar { offset: 0, colors }
    }

    pub fn draw(
        &mut self,
        cards: &[Card],
        selected: usize,
        accent: Color,
        area: Rect,
        buffer: &mut Buffer,
    ) {
        if area.height == 0 {
            return;
        }
        let height = usize::from(area.height);
        let items = items(cards);
        self.scroll(&items, selected, height);
        let width = usize::from(area.width.saturating_sub(2));
        let first = items.get(self.offset).map_or(0, |item| item.top);
        for item in items.iter().skip(self.offset) {
            let top = item.top - first;
            if top >= height {
                break;
            }
            let index = item.card;
            let card = &cards[index];
            if item.header {
                if let Some(row) = u16::try_from(top).ok().filter(|_| top + 1 < height) {
                    buffer.set_line(
                        area.x + 2,
                        area.y + row,
                        &card.header_line(width, group_counts(&cards[index..])),
                        area.width.saturating_sub(2),
                    );
                }
                continue;
            }
            let chosen = index == selected;
            if let Some(digit) = digit(index, cards.len()).filter(|_| !chosen && area.width > 0)
                && let Ok(row) = u16::try_from(top)
            {
                buffer.set_string(
                    area.x,
                    area.y + row,
                    digit.to_string(),
                    Style::default().add_modifier(Modifier::DIM),
                );
            }
            let lines = if card.compact && !chosen {
                card.compact_lines(width, &self.colors)
            } else {
                card.lines(width, chosen, &self.colors)
            };
            for (line_index, line) in lines.iter().take(card.rows).enumerate() {
                let Some(row) = u16::try_from(top + line_index)
                    .ok()
                    .filter(|row| *row < area.height)
                else {
                    break;
                };
                let y = area.y + row;
                if chosen && area.width > 0 {
                    buffer.set_string(area.x, y, "▌", Style::default().fg(accent));
                }
                buffer.set_line(area.x + 2, y, line, area.width.saturating_sub(2));
                if chosen {
                    buffer.set_style(Rect::new(area.x, y, area.width, 1), Modifier::BOLD);
                } else if card.state == State::Exited {
                    buffer.set_style(Rect::new(area.x, y, area.width, 1), Modifier::DIM);
                }
            }
        }
    }

    fn scroll(&mut self, items: &[Item], selected: usize, height: usize) {
        let Some(shown) = items
            .iter()
            .position(|item| item.card == selected && !item.header)
        else {
            self.offset = 0;
            return;
        };
        let start = if shown > 0 && items[shown - 1].header {
            shown - 1
        } else {
            shown
        };
        let bottom = items[shown].top + items[shown].rows;
        self.offset = self.offset.min(start);
        while self.offset < shown && bottom - items[self.offset].top > height {
            self.offset += 1;
        }
        let end = items.last().map_or(0, |item| item.top + item.rows);
        while self.offset > 0 && end - items[self.offset - 1].top <= height {
            self.offset -= 1;
        }
    }
}

struct Item {
    top: usize,
    rows: usize,
    card: usize,
    header: bool,
}

fn items(cards: &[Card]) -> Vec<Item> {
    let mut items = Vec::new();
    let mut top = 0;
    for (card, shown) in cards.iter().enumerate() {
        let heads = card
            .checked_sub(1)
            .is_none_or(|above| cards[above].repository != shown.repository);
        if heads && card > 0 && shown.compact {
            top += 1;
        }
        if heads {
            items.push(Item {
                top,
                rows: 1,
                card,
                header: true,
            });
            top += 1;
        }
        items.push(Item {
            top,
            rows: shown.rows,
            card,
            header: false,
        });
        top += shown.rows + usize::from(!shown.compact);
    }
    items
}

fn group_counts(cards: &[Card]) -> Counts {
    let repository = cards.first().map(|card| &card.repository);
    Counts::of(
        cards
            .iter()
            .take_while(|card| Some(&card.repository) == repository)
            .filter(|card| !card.stopped)
            .map(|card| card.state),
    )
}

pub fn reached(position: usize, count: usize) -> usize {
    match position {
        9 => count.saturating_sub(1),
        position => position - 1,
    }
}

fn digit(index: usize, count: usize) -> Option<usize> {
    (1..=9).find(|position| reached(*position, count) == index)
}

pub fn needed(cards: &[Card], selected: usize) -> usize {
    cards.get(selected).map_or(FULL, |card| card.rows)
}

pub fn exited(note: &str) -> (String, Style) {
    let style = if note.is_empty() {
        Style::default().add_modifier(Modifier::DIM)
    } else {
        Style::default().fg(Color::Red)
    };
    (format!("exited{note}"), style)
}

pub fn age(elapsed: Duration) -> String {
    let minutes = elapsed.as_secs() / 60;
    match minutes {
        0 => "<1m".to_string(),
        1..60 => format!("{minutes}m"),
        60..1440 => format!("{}h", minutes / 60),
        _ => format!("{}d", minutes / 1440),
    }
}
