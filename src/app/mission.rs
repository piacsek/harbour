use std::cell::Cell;
use std::time::{Instant, SystemTime};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::Frame;
use ratatui::layout::{Position, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph, Wrap};

use super::logging::Input;
use super::previous::Card;
use super::{App, remember};
use crate::agent::Agent;
use crate::card::Ended;
use crate::field::Field;
use crate::keymap::Action;
use crate::keys;
use crate::mission::{
    Marks, Move, border, dots, footer, input_box, label, marks, matches, note, nothing, order,
    page, small, step, strip, summary, tiles, title, turn, typing, zoom_areas, zoom_footer,
};
use crate::state::{Counts, State};
use crate::text::fit;

const QUERY_MOST: usize = 64;

pub(super) struct Filter {
    waiting: bool,
    query: Field,
    first: Cell<usize>,
    typing: bool,
}

impl Default for Filter {
    fn default() -> Self {
        Self {
            waiting: false,
            query: Field::new("", QUERY_MOST),
            first: Cell::new(0),
            typing: false,
        }
    }
}

impl App {
    pub(super) fn toggle_mission(&mut self) {
        self.mission_zoomed = false;
        if self.mission.take().is_some() {
            return;
        }
        self.mission_filter.query.clear();
        self.mission_filter.typing = false;
        let shown = self.shown();
        let index = shown
            .iter()
            .find(|index| **index == self.selected)
            .or(shown.first())
            .copied()
            .unwrap_or(self.selected);
        if let Some(entry) = self.sessions.get(index) {
            self.mission = Some(Card::of(entry));
            self.failed = None;
        }
    }

    pub(super) fn jump_tile(&mut self, shown: &[usize], position: usize) {
        let tile = match position {
            9 => shown.len().saturating_sub(1),
            position => position - 1,
        };
        if let Some(index) = shown.get(tile) {
            self.jump(*index);
        }
    }

    pub(super) fn shown(&self) -> Vec<usize> {
        let waits: Vec<_> = self
            .sessions
            .iter()
            .map(|entry| {
                let record = entry.record.as_ref();
                (State::of(entry.ended(), record) == State::Blocked)
                    .then(|| record.and_then(|record| record.status_since))
            })
            .collect();
        let filter = &self.mission_filter;
        order(&waits, self.mission_sidebar_order)
            .into_iter()
            .filter(|index| !filter.waiting || waits[*index].is_some())
            .filter(|index| {
                filter.query.text().is_empty()
                    || self
                        .headline_of(*index)
                        .is_some_and(|headline| matches(filter.query.text(), &headline))
            })
            .collect()
    }

    fn filter_key(&mut self, key: KeyEvent) {
        let filter = &mut self.mission_filter;
        match key.code {
            KeyCode::Esc => {
                filter.query.clear();
                filter.typing = false;
            }
            KeyCode::Enter => filter.typing = false,
            _ => filter.query.key(key),
        }
    }

    pub(super) fn leave_mission(&mut self) {
        self.mission = None;
        self.mission_zoomed = false;
    }

    pub(super) fn zoomed_index(&self) -> Option<usize> {
        let card = self.mission.as_ref().filter(|_| self.mission_zoomed)?;
        self.index_of(card)
    }

    pub(super) fn size_mission(&mut self, area: Rect) {
        let target = self.zoomed_index();
        let before = self
            .mission_sized
            .take()
            .and_then(|card| self.index_of(&card));
        if let Some(old) = before.filter(|old| Some(*old) != target) {
            let pane = self.pane;
            if let Some(session) = self
                .sessions
                .get_mut(old)
                .and_then(|entry| entry.session.as_mut())
            {
                session.resize(pane.height, pane.width);
            }
        }
        let Some(index) = target else {
            return;
        };
        let (tile, _) = zoom_areas(mission_grid(area));
        let inside = Block::bordered().inner(tile);
        let entry = &mut self.sessions[index];
        if let Some(session) = &mut entry.session {
            session.resize(inside.height, inside.width);
        }
        self.mission_sized = Some(Card::of(entry));
    }

    pub(super) fn zoomed_key(&mut self, key: KeyEvent) {
        let Some(index) = self.zoomed_index() else {
            return;
        };
        let entry = &mut self.sessions[index];
        let Some(session) = &entry.session else {
            if key.code == KeyCode::Enter {
                self.leave_mission();
                self.jump(index);
            }
            return;
        };
        let bytes = keys::encode(key, session.application_cursor());
        if bytes.is_empty() {
            return;
        }
        session.send(&bytes);
        entry.used_at = SystemTime::now();
        self.log_input(Input::Session(index), bytes.len());
    }

    pub(super) fn zoomed_action(&mut self, action: Action) -> bool {
        if !self.mission_zoomed {
            return false;
        }
        let Some((chips, chip)) = self.zoomed_strip() else {
            return false;
        };
        match action {
            Action::Zoom => self.mission_zoomed = false,
            Action::Sidebar => self.select_tile(&chips, chip.saturating_sub(1)),
            Action::Pane => self.select_tile(&chips, (chip + 1).min(chips.len() - 1)),
            Action::SendPrefix => self.zoomed_key(self.keymap.prefix_key()),
            _ => return false,
        }
        true
    }

    fn zoomed_strip(&self) -> Option<(Vec<usize>, usize)> {
        let index = self.zoomed_index()?;
        let shown = self.shown();
        let mut chips = match shown.iter().position(|shown| *shown == index) {
            Some(at) => shown[page(at, shown.len())].to_vec(),
            None => shown[page(0, shown.len())].to_vec(),
        };
        if !chips.contains(&index) {
            chips.push(index);
        }
        let chip = chips.iter().position(|shown| *shown == index)?;
        Some((chips, chip))
    }

    pub(super) fn mission_paste(&mut self, text: &str) -> bool {
        if self.mission.is_none() {
            return false;
        }
        let Some(index) = self.zoomed_index() else {
            return true;
        };
        let entry = &mut self.sessions[index];
        if let Some(session) = &entry.session {
            let bytes = session.paste(text);
            entry.used_at = SystemTime::now();
            self.log_input(Input::Session(index), bytes);
        }
        true
    }

    pub(super) fn page_tiles(&self) -> Vec<usize> {
        let shown = self.shown();
        let tile = self.tile(&shown).unwrap_or(0);
        shown[page(tile, shown.len())].to_vec()
    }

    pub(super) fn settle_mission(&mut self) {
        if self.zoomed_index().is_some() {
            return;
        }
        self.mission_zoomed = false;
        let shown = self.shown();
        if shown.is_empty() {
            return;
        }
        if let Some(tile) = self.tile(&shown) {
            self.select_tile(&shown, tile);
        }
    }

    fn tile(&self, shown: &[usize]) -> Option<usize> {
        let card = self.mission.as_ref()?;
        Some(
            self.index_of(card)
                .and_then(|index| shown.iter().position(|shown| *shown == index))
                .unwrap_or(0),
        )
    }

    fn select_tile(&mut self, shown: &[usize], tile: usize) {
        self.mission = shown
            .get(tile)
            .and_then(|index| self.sessions.get(*index))
            .map(Card::of);
    }

    pub(super) fn mission_key(&mut self, key: KeyEvent) -> bool {
        let shown = self.shown();
        let Some(tile) = self.tile(&shown) else {
            return false;
        };
        if self.mission_zoomed {
            self.zoomed_key(key);
            return true;
        }
        if self.mission_filter.typing {
            self.filter_key(key);
            return true;
        }
        let count = shown.len();
        let range = page(tile, count);
        let on_page = &shown[range.clone()];
        let at = tile - range.start;
        let plain = key.modifiers - KeyModifiers::SHIFT == KeyModifiers::NONE;
        let direction = match key.code {
            KeyCode::Left | KeyCode::Char('h') if plain => Some(Move::Left),
            KeyCode::Down | KeyCode::Char('j') if plain => Some(Move::Down),
            KeyCode::Up | KeyCode::Char('k') if plain => Some(Move::Up),
            KeyCode::Right | KeyCode::Char('l') if plain => Some(Move::Right),
            _ => None,
        };
        if count == 0 && (direction.is_some() || matches!(key.code, KeyCode::Char('[' | ']'))) {
            return true;
        }
        match key.code {
            KeyCode::Esc if !self.mission_filter.query.text().is_empty() => {
                self.mission_filter.query.clear();
            }
            KeyCode::Esc => self.mission = None,
            KeyCode::Char('/') if plain => {
                self.mission_filter.typing = true;
                self.failed = None;
            }
            KeyCode::Char('w') if plain => {
                self.mission_filter.waiting = !self.mission_filter.waiting;
            }
            KeyCode::Char('s') if plain => self.mission_sidebar_order = !self.mission_sidebar_order,
            KeyCode::Enter => self.mission_zoomed = count > 0,
            KeyCode::Char('z') if plain => self.mission_zoomed = count > 0,
            KeyCode::Char('[') if plain => self.select_tile(&shown, turn(tile, count, false)),
            KeyCode::Char(']') if plain => self.select_tile(&shown, turn(tile, count, true)),
            KeyCode::Char(digit @ '1'..='9') if plain => {
                let chosen = usize::from(digit as u8 - b'1');
                if chosen < on_page.len() {
                    self.select_tile(on_page, chosen);
                }
            }
            _ => {
                if let Some(direction) = direction {
                    self.select_tile(on_page, step(at, on_page.len(), direction));
                }
            }
        }
        true
    }

    fn mission_bottom(
        &self,
        room: usize,
        hints: impl FnOnce(usize) -> Line<'static>,
    ) -> Line<'static> {
        if let Some(failed) = self.failed.as_ref().filter(|_| !self.mission_filter.typing) {
            return Line::from(fit(failed, room));
        }
        let Some(mark) = self.waiting_mark() else {
            return hints(room).centered();
        };
        let marked = mark.width() + 1;
        let mut spans = vec![mark, Span::from(" ")];
        let hints = hints(room.saturating_sub(marked));
        let style = hints.style;
        spans.extend(hints.spans.into_iter().map(|span| span.patch_style(style)));
        Line::from(spans).centered()
    }

    pub(super) fn draw_mission(
        &self,
        frame: &mut Frame,
        now: Instant,
        counts: Counts,
        ended: &[Option<Ended>],
    ) -> Option<(Option<Position>, u8)> {
        let shown = self.shown();
        let selected = self.tile(&shown)?;
        let area = frame.area();
        let room = usize::from(area.width);
        let top = Rect {
            height: 1.min(area.height),
            ..area
        };
        let titled = title(self.nerd_font, self.accent, counts, room);
        let filter = &self.mission_filter;
        let shown_marks = Marks {
            waiting: filter.waiting,
            query: if filter.typing {
                ""
            } else {
                filter.query.text()
            },
            sidebar: self.mission_sidebar_order,
        };
        let mark = marks(&titled, &shown_marks, self.accent, room);
        frame.render_widget(titled, top);
        frame.render_widget(mark.right_aligned(), top);
        let bottom = Rect {
            y: area.bottom().saturating_sub(1),
            height: 1.min(area.height.saturating_sub(1)),
            ..area
        };
        let grid = mission_grid(area);
        if let Some((chips, chip)) = self.zoomed_strip() {
            let index = chips[chip];
            let (tile, row) = zoom_areas(grid);
            let headlines: Vec<_> = chips
                .iter()
                .filter_map(|index| self.headline_of(*index))
                .collect();
            frame.render_widget(strip(&headlines, chip, room), row);
            let named = self
                .headline_of(index)
                .map(|headline| headline.title)
                .unwrap_or_default();
            let hints = |room| zoom_footer(&named, &self.keymap, room);
            frame.render_widget(self.mission_bottom(room, hints), bottom);
            return Some(self.draw_tile(frame, tile, (chip, index), true, ended, now));
        }
        let paged = dots(selected, shown.len());
        let reserved = match paged.width() {
            0 => 0,
            wide => u16::try_from(wide + 1).unwrap_or(u16::MAX),
        };
        let left = Rect {
            width: bottom.width.saturating_sub(reserved),
            ..bottom
        };
        let bottom_room = usize::from(left.width);
        let mut cursor = None;
        let bottom_line = if filter.typing {
            let mut typed = (0, 0);
            let line = self.mission_bottom(bottom_room, |room| {
                let (line, at, first) = typing(
                    filter.query.text(),
                    filter.query.cursor(),
                    filter.first.get(),
                    room,
                );
                filter.first.set(first);
                typed = (line.width(), at);
                line
            });
            let (width, at) = typed;
            let start = left
                .width
                .saturating_sub(u16::try_from(line.width()).unwrap_or(0))
                / 2;
            let marked = line.width().saturating_sub(width);
            cursor = Some(Position::new(
                (left.x + start + u16::try_from(marked + at).unwrap_or(0))
                    .min(left.right().saturating_sub(1)),
                left.y,
            ));
            line
        } else {
            self.mission_bottom(bottom_room, footer)
        };
        frame.render_widget(bottom_line, left);
        if shown.is_empty() {
            let middle = Rect {
                y: grid.y + grid.height / 2,
                height: 1.min(grid.height),
                ..grid
            };
            frame.render_widget(nothing(filter.query.text()).centered(), middle);
        }
        frame.render_widget(paged.right_aligned(), bottom);
        let range = page(selected, shown.len());
        let selected = selected - range.start;
        let on_page = &shown[range];
        for ((position, index), tile) in on_page
            .iter()
            .copied()
            .enumerate()
            .zip(tiles(grid, on_page.len()))
        {
            self.draw_tile(
                frame,
                tile,
                (position, index),
                position == selected,
                ended,
                now,
            );
        }
        Some((cursor, 0))
    }

    fn draw_tile(
        &self,
        frame: &mut Frame,
        tile: Rect,
        (position, index): (usize, usize),
        selected: bool,
        ended: &[Option<Ended>],
        now: Instant,
    ) -> (Option<Position>, u8) {
        let Some(entry) = self.sessions.get(index) else {
            return (None, 0);
        };
        let headline = self.headline_of(index);
        let width = usize::from(tile.width.saturating_sub(2));
        let named = headline
            .as_ref()
            .map(|headline| label(position + 1, headline, width, &self.colors, self.nerd_font))
            .unwrap_or_default();
        let state = State::of(entry.ended(), entry.record.as_ref());
        let (kind, style) = border(state, selected, self.accent);
        let ending = ended.get(index).and_then(Option::as_ref);
        let noted = headline
            .as_ref()
            .filter(|_| tile.height >= 2)
            .map(|headline| note(headline, ending, width))
            .unwrap_or_default();
        let block = Block::bordered()
            .border_type(kind)
            .border_style(style)
            .title(named)
            .title_bottom(noted);
        let inside = block.inner(tile);
        frame.render_widget(block, tile);
        let mut cursor = (None, 0);
        let tool = entry
            .transcript
            .as_ref()
            .and_then(|transcript| transcript.facts().tool.as_deref());
        match (&entry.session, headline) {
            (_, Some(headline)) if !self.mission_zoomed && small(tile) => frame.render_widget(
                Paragraph::new(summary(&headline, ending, tool, usize::from(inside.width))),
                inside,
            ),
            (Some(session), _) if self.mission_zoomed && ending.is_none() => {
                cursor = session.draw(inside, frame.buffer_mut(), now);
            }
            (Some(session), _) if self.mission_zoomed => {
                session.draw_tail(inside, frame.buffer_mut(), now, |_, _| None);
            }
            (Some(session), _) => {
                session.draw_tail(inside, frame.buffer_mut(), now, |rows, width| {
                    (entry.agent == Agent::ClaudeCode)
                        .then(|| input_box(rows, width))
                        .flatten()
                })
            }
            (None, _) => frame.render_widget(
                Paragraph::new(remember::pane(entry.why)).wrap(Wrap { trim: false }),
                inside,
            ),
        }
        if matches!(state, State::Idle | State::Exited) {
            frame
                .buffer_mut()
                .set_style(inside, Style::new().add_modifier(Modifier::DIM));
        }
        cursor
    }
}

fn mission_grid(area: Rect) -> Rect {
    let top = 1.min(area.height);
    let bottom = 1.min(area.height.saturating_sub(1));
    Rect {
        y: area.y + top,
        height: area.height - top - bottom,
        ..area
    }
}
