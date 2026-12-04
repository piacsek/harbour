use std::time::Instant;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph, Wrap};

use super::previous::Card;
use super::{App, UNFOCUSED_BORDER, remember};
use crate::mission::{MOST, Move, footer, label, step, tiles, title};
use crate::text::fit;

impl App {
    pub(super) fn toggle_mission(&mut self) {
        if self.mission.take().is_some() {
            return;
        }
        let tile = if self.selected < MOST {
            self.selected
        } else {
            0
        };
        if let Some(entry) = self.sessions.get(tile) {
            self.mission = Some(Card::of(entry));
            self.failed = None;
        }
    }

    pub(super) fn leave_mission(&mut self) {
        self.mission = None;
    }

    pub(super) fn settle_mission(&mut self) {
        let Some(tile) = self.tile() else {
            return;
        };
        let last = self.sessions.len().min(MOST).saturating_sub(1);
        self.mission = self.sessions.get(tile.min(last)).map(Card::of);
    }

    fn tile(&self) -> Option<usize> {
        let card = self.mission.as_ref()?;
        Some(
            self.index_of(card)
                .filter(|index| *index < MOST)
                .unwrap_or(0),
        )
    }

    fn select_tile(&mut self, tile: usize) {
        if let Some(entry) = self.sessions.get(tile) {
            self.mission = Some(Card::of(entry));
        }
    }

    pub(super) fn mission_key(&mut self, key: KeyEvent) -> bool {
        let Some(tile) = self.tile() else {
            return false;
        };
        let count = self.sessions.len();
        let plain = key.modifiers - KeyModifiers::SHIFT == KeyModifiers::NONE;
        let direction = match key.code {
            KeyCode::Left | KeyCode::Char('h') if plain => Some(Move::Left),
            KeyCode::Down | KeyCode::Char('j') if plain => Some(Move::Down),
            KeyCode::Up | KeyCode::Char('k') if plain => Some(Move::Up),
            KeyCode::Right | KeyCode::Char('l') if plain => Some(Move::Right),
            _ => None,
        };
        match key.code {
            KeyCode::Esc => self.mission = None,
            KeyCode::Enter => {
                self.mission = None;
                self.jump(tile);
            }
            KeyCode::Char(digit @ '1'..='9') if plain => {
                let chosen = usize::from(digit as u8 - b'1');
                if chosen < count.min(MOST) {
                    self.select_tile(chosen);
                }
            }
            _ => {
                if let Some(direction) = direction {
                    self.select_tile(step(tile, count, direction));
                }
            }
        }
        true
    }

    fn mission_bottom(&self, room: usize) -> Line<'static> {
        if let Some(failed) = &self.failed {
            return Line::from(fit(failed, room));
        }
        let Some(mark) = self.waiting_mark() else {
            return footer(room).centered();
        };
        let marked = mark.width() + 1;
        let mut spans = vec![mark, Span::from(" ")];
        let hints = footer(room.saturating_sub(marked));
        let style = hints.style;
        spans.extend(hints.spans.into_iter().map(|span| span.patch_style(style)));
        Line::from(spans).centered()
    }

    pub(super) fn draw_mission(&self, frame: &mut Frame, now: Instant) -> bool {
        let Some(selected) = self.tile() else {
            return false;
        };
        let area = frame.area();
        let room = usize::from(area.width);
        let top = Rect {
            height: 1.min(area.height),
            ..area
        };
        frame.render_widget(title(self.nerd_font, self.accent, room), top);
        let bottom = Rect {
            y: area.bottom().saturating_sub(1),
            height: 1.min(area.height.saturating_sub(1)),
            ..area
        };
        frame.render_widget(self.mission_bottom(room), bottom);
        let grid = Rect {
            y: area.y + top.height,
            height: area.height - top.height - bottom.height,
            ..area
        };
        for (index, tile) in tiles(grid, self.sessions.len()).into_iter().enumerate() {
            let Some(entry) = self.sessions.get(index) else {
                continue;
            };
            let named = self
                .headline_of(index)
                .map(|headline| {
                    label(
                        index + 1,
                        &headline,
                        usize::from(tile.width.saturating_sub(2)),
                        &self.colors,
                        self.nerd_font,
                    )
                })
                .unwrap_or_default();
            let mut block = Block::bordered().border_type(UNFOCUSED_BORDER).title(named);
            if index == selected {
                block = block
                    .border_style(Modifier::BOLD)
                    .title_style(Modifier::BOLD);
            }
            let inside = block.inner(tile);
            frame.render_widget(block, tile);
            match &entry.session {
                Some(session) => {
                    session.draw_tail(inside, frame.buffer_mut(), now);
                    if entry.exited_at.is_some() {
                        frame
                            .buffer_mut()
                            .set_style(inside, Style::new().add_modifier(Modifier::DIM));
                    }
                }
                None => frame.render_widget(
                    Paragraph::new(remember::pane(entry.why)).wrap(Wrap { trim: false }),
                    inside,
                ),
            }
        }
        true
    }
}
