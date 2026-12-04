use std::time::Instant;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::widgets::{Block, Paragraph, Wrap};

use super::{App, UNFOCUSED_BORDER, remember};
use crate::mission::{MOST, Move, footer, label, step, tiles, title};
use crate::state::State;

impl App {
    pub(super) fn toggle_mission(&mut self) {
        self.mission = match self.mission {
            Some(_) => None,
            None if self.selected < MOST => Some(self.selected),
            None => Some(0),
        };
    }

    pub(super) fn leave_mission(&mut self) {
        self.mission = None;
    }

    pub(super) fn settle_mission(&mut self) {
        let count = self.sessions.len().min(MOST);
        self.mission = self
            .mission
            .filter(|_| count > 0)
            .map(|tile| tile.min(count - 1));
    }

    pub(super) fn mission_key(&mut self, key: KeyEvent) -> bool {
        let Some(tile) = self.mission else {
            return false;
        };
        let count = self.sessions.len();
        let moved = |direction| Some(step(tile, count, direction));
        let plain = key.modifiers - KeyModifiers::SHIFT == KeyModifiers::NONE;
        self.mission = match key.code {
            KeyCode::Esc => None,
            KeyCode::Enter => {
                self.mission = None;
                self.jump(tile);
                return true;
            }
            KeyCode::Left | KeyCode::Char('h') if plain => moved(Move::Left),
            KeyCode::Down | KeyCode::Char('j') if plain => moved(Move::Down),
            KeyCode::Up | KeyCode::Char('k') if plain => moved(Move::Up),
            KeyCode::Right | KeyCode::Char('l') if plain => moved(Move::Right),
            KeyCode::Char(digit @ '1'..='9') if plain => {
                let chosen = usize::from(digit as u8 - b'1');
                Some(if chosen < count.min(MOST) {
                    chosen
                } else {
                    tile
                })
            }
            _ => Some(tile),
        };
        true
    }

    pub(super) fn draw_mission(&self, frame: &mut Frame, now: Instant) -> bool {
        let Some(selected) = self.mission else {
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
        frame.render_widget(footer(room).centered(), bottom);
        let grid = Rect {
            y: area.y + top.height,
            height: area.height - top.height - bottom.height,
            ..area
        };
        for (index, tile) in tiles(grid, self.sessions.len()).into_iter().enumerate() {
            let Some(entry) = self.sessions.get(index) else {
                continue;
            };
            let state = State::of(entry.ended(), entry.record.as_ref());
            let shown_title = self.title_of(index).unwrap_or_default();
            let named = label(
                index + 1,
                state,
                &shown_title,
                usize::from(tile.width.saturating_sub(2)),
            );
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
