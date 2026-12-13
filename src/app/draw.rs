use std::time::Instant;

use portable_pty::ExitStatus;
use ratatui::Frame;
use ratatui::layout::{Constraint, Position, Rect};
use ratatui::style::{Color, Modifier, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Paragraph, Wrap};

use super::key::HelpQuery;
use super::{App, FOCUSED_BORDER, Question, UNFOCUSED_BORDER, remember, user_home};
use crate::agent::Agent;
use crate::card::{self, Card, Ended};
use crate::editor::Changes;
use crate::footer;
use crate::group::Member;
use crate::help;
use crate::hints;
use crate::state;
use crate::tabs;
use crate::text;
use crate::transcript::Transcript;

impl App {
    fn follow_selected(&mut self) {
        if let Some(follow) = &mut self.follow {
            let session = self
                .sessions
                .get(self.selected)
                .map(|entry| (entry.seen.as_path(), entry.directory.as_path()));
            follow.to(session, &self.home, user_home().as_deref(), self.editor_dir);
        }
    }

    pub fn draw(&mut self, frame: &mut Frame) {
        let began = Instant::now();
        self.compose(frame, began);
        self.log_frame(began);
    }

    fn compose(&mut self, frame: &mut Frame, now: Instant) {
        self.log_start(frame.area());
        self.finish_pick();
        self.finish_editors();
        self.read_files();
        self.settle_exited();
        self.regroup();
        self.tidy();
        self.serve();
        self.follow_selected();
        self.screen = frame.area();
        self.log_changes();
        self.settle_side();
        self.settle_zoom();
        self.settle_mission();
        let (sidebar, pane) = self.areas(frame.area());
        self.sidebar = sidebar;
        let notes: Vec<Option<Ended>> = self
            .sessions
            .iter_mut()
            .map(|entry| match &mut entry.session {
                None => Some(Ended::Stopped(entry.why)),
                Some(_) if entry.exited_at.is_none() => None,
                Some(session) => session
                    .exit()
                    .map(|status| Ended::Exited(exit_note(status))),
            })
            .collect();
        let counts = state::counts(
            self.sessions
                .iter()
                .zip(&notes)
                .filter(|(entry, _)| entry.session.is_some())
                .map(|(entry, note)| (note.is_some(), entry.record.as_ref())),
        );
        if let Some(summary) = &mut self.summary {
            summary.publish(counts);
        }
        let beside = self
            .halves(frame.area())
            .map_or(Rect::default(), |[_, editor]| editor);
        let on_editor = self
            .sessions
            .get(self.selected)
            .is_some_and(|entry| entry.on_editor);
        let split = !beside.is_empty();
        let left_focused = self.pane_focused && !(split && on_editor);
        let mut beside_block = bordered(self.pane_focused && on_editor, self.accent);
        self.beside = beside_block.inner(beside);
        let mut pane_block = bordered(left_focused, self.accent);
        if split {
            [pane_block, beside_block] = self.side_borders(
                [pane_block, beside_block],
                [pane.width, beside.width],
                counts,
            );
        } else if self.zoomed {
            pane_block =
                self.zoom_heading(Block::new().title_style(self.accent), pane.width, counts);
        } else if self.side_by_side {
            pane_block = self.zoom_heading(pane_block, pane.width.saturating_sub(2), counts);
        } else if let Some(tabs) = self.tabs(usize::from(pane.width.saturating_sub(2))) {
            pane_block = pane_block.title(tabs);
        }
        if let Some(mark) = self.bordered_mark().filter(|_| !self.zoomed) {
            if split && self.pane_focused && on_editor {
                beside_block = beside_block.title_bottom(mark);
            } else {
                pane_block = pane_block.title_bottom(mark);
            }
        }
        self.pane = pane_block.inner(if pane.is_empty() { frame.area() } else { pane });
        self.shown_pane = if pane.is_empty() {
            Rect::default()
        } else {
            self.pane
        };
        self.size_mission(frame.area());
        if let Some(cursor) = self.draw_mission(frame, now, counts, &notes) {
            self.shown_pane = pane;
            (self.cursor, self.shape) = cursor;
            return;
        }
        let editing = if self.beside.is_empty() {
            self.pane
        } else {
            self.beside
        };
        for entry in &mut self.sessions {
            if let Some(session) = &mut entry.session {
                session.resize(self.pane.height, self.pane.width);
            }
            for editor in &mut entry.editors {
                editor.session.resize(editing.height, editing.width);
            }
        }
        let members = self.members();
        let cards: Vec<Card> = self
            .sessions
            .iter()
            .zip(notes)
            .zip(members)
            .map(|((entry, note), member)| {
                let card = Card::new(
                    &entry.name,
                    note,
                    entry.record.as_ref(),
                    &entry.place,
                    entry.elapsed(),
                    entry.transcript.as_ref().map(Transcript::facts),
                )
                .renamed(entry.given.as_deref());
                let card = match member {
                    Member::Alone => card,
                    Member::First => card.in_group(true),
                    Member::Later => card.in_group(false),
                };
                if self.nerd_font {
                    card.with_icons()
                } else {
                    card
                }
            })
            .collect();
        let title = state::sidebar_title(
            counts,
            usize::from(sidebar.width.saturating_sub(2)),
            self.nerd_font,
            self.accent,
        );
        let mut sidebar_block = bordered(!self.pane_focused, self.accent).title(title);
        let room = sidebar.width.saturating_sub(2);
        let sidebar_mark = if pane.is_empty() {
            self.bordered_mark()
        } else {
            None
        };
        let inside = sidebar_block.inner(sidebar);
        let hint_row = (self.hints
            && usize::from(inside.height) > card::needed(&cards, self.selected))
        .then(|| Rect {
            y: inside.bottom() - 1,
            height: 1,
            ..inside
        });
        let covered = self.asking.is_some()
            || self.failed.is_some()
            || self.renaming()
            || self.new_session_open()
            || self.picking.is_some()
            || self.usage_open();
        let hint_bar = hint_row.filter(|_| !covered);
        let newer = self.update.available();
        let bottoms = match sidebar_mark {
            Some(mark) => vec![mark],
            None => footer::fitted(
                self.help_hint().filter(|_| hint_bar.is_none()),
                footer::version(newer.unwrap_or(env!("CARGO_PKG_VERSION"))),
                newer.is_some(),
                self.accent,
                usize::from(room),
            ),
        };
        for bottom in bottoms {
            sidebar_block = sidebar_block.title_bottom(bottom);
        }
        let below_rows = sidebar_block.inner(sidebar);
        let card_rows = Rect {
            height: below_rows.height - u16::from(hint_row.is_some()),
            ..below_rows
        };
        let exited = self.sessions.get_mut(self.selected).is_some_and(|entry| {
            !entry.on_editor && entry.session.is_some() && entry.exited_at.is_some()
        });
        let mut cursor = (None, 0);
        match self.sessions.get(self.selected) {
            None => {
                let nothing = hints::no_session(&self.keymap);
                let mut message = vec![Line::from(self.failed.as_deref().unwrap_or(&nothing))];
                if let Some(hint) = self.help_hint() {
                    message.extend([Line::default(), Line::styled(hint, Modifier::DIM)]);
                }
                frame.render_widget(sidebar_block, sidebar);
                let message_rows = if hint_bar.is_some() {
                    card_rows
                } else {
                    below_rows
                };
                frame.render_widget(
                    Paragraph::new(nothing.as_str()).wrap(Wrap { trim: false }),
                    message_rows,
                );
                frame.render_widget(
                    Paragraph::new(message)
                        .wrap(Wrap { trim: false })
                        .block(pane_block),
                    pane,
                );
            }
            Some(shown) => {
                frame.render_widget(sidebar_block, sidebar);
                self.cards.draw(
                    &cards,
                    self.selected,
                    self.accent,
                    card_rows,
                    frame.buffer_mut(),
                );
                if !pane.is_empty() {
                    let left = if split {
                        shown.session.as_ref()
                    } else {
                        shown.shown()
                    };
                    match left {
                        Some(session) => {
                            frame.render_widget(pane_block, pane);
                            cursor = session.draw(self.pane, frame.buffer_mut(), now);
                            cursor.0 = cursor.0.filter(|_| left_focused);
                        }
                        None => frame.render_widget(
                            Paragraph::new(remember::pane(shown.why))
                                .wrap(Wrap { trim: false })
                                .block(pane_block),
                            pane,
                        ),
                    }
                    if exited {
                        frame.buffer_mut().set_style(self.pane, Modifier::DIM);
                        cursor = (None, 0);
                    }
                }
                if let Some(editor) = shown.editor().filter(|_| split) {
                    frame.render_widget(beside_block, beside);
                    let drawn = editor.session.draw(self.beside, frame.buffer_mut(), now);
                    if self.pane_focused && on_editor {
                        cursor = drawn;
                    }
                }
            }
        }
        if let Some(bar) = hint_bar {
            let room = usize::from(bar.width);
            let line = if self.sessions.is_empty() {
                hints::empty(&self.keymap, self.accent, room)
            } else if self.pane_focused {
                hints::pane(&self.keymap, self.accent, room)
            } else {
                hints::sidebar(&self.keymap, self.accent, room)
            };
            frame.render_widget(line, bar);
        }
        let bottom = if sidebar.is_empty() && !self.sessions.is_empty() {
            self.pane
        } else {
            below_rows
        };
        let mut free = bottom;
        if let Some(question) = self.asking {
            let mut lines = question_lines(question, self.closing, bottom.width);
            if matches!(question, Question::Quit(_)) {
                lines.splice(0..0, self.quit_note(bottom.width));
            }
            free = draw_bottom(frame, lines, free);
        }
        if let Some(failed) = &self.failed {
            free = draw_bottom(frame, failure_lines(failed, free.width), free);
        }
        if cursor
            .0
            .is_some_and(|at| bottom.contains(at) && !free.contains(at))
        {
            cursor.0 = None;
        }
        if let Some(at) = self.draw_rename(frame) {
            cursor = (Some(at), 0);
        }
        if self.draw_new_session(frame) {
            cursor = (None, 0);
        }
        if let Some(query) = &self.helping {
            cursor = (self.draw_help(frame, query), 0);
        }
        if self.draw_changelog(frame) {
            cursor = (None, 0);
        }
        if let Some(pick) = &mut self.picking {
            let area = popup(frame.area());
            let title = if self.finding.is_some() {
                " sessions "
            } else {
                " directory "
            };
            let block = bordered(true, self.accent).title(title);
            let inner = block.inner(area);
            self.picking_area = inner;
            pick.resize(inner.height, inner.width);
            frame.render_widget(Clear, area);
            frame.render_widget(block, area);
            cursor = pick.session().draw(inner, frame.buffer_mut(), now);
        }
        if self.draw_usage(frame) {
            cursor = (None, 0);
        }
        (self.cursor, self.shape) = cursor;
    }

    pub(super) fn tabs(&self, room: usize) -> Option<Line<'static>> {
        let program = self.editor.as_ref()?;
        let entry = self.sessions.get(self.selected)?;
        let directory = entry.editor().map(|editor| editor.label.as_str());
        let agent = entry.agent;
        let [claude, editor] = if self.nerd_font {
            tabs::iconed(
                agent,
                self.glyph(agent),
                program.name(),
                program.is_neovim(),
                directory,
                room,
            )
        } else {
            tabs::strip(agent, program.name(), directory, room)
        };
        if claude.is_empty() {
            return None;
        }
        let (claude_style, editor_style) = if entry.on_editor {
            (Modifier::DIM, Modifier::BOLD)
        } else {
            (Modifier::BOLD, Modifier::DIM)
        };
        Some(Line::from(vec![
            Span::from(" "),
            Span::styled(claude, claude_style),
            Span::from(" | "),
            Span::styled(editor, editor_style),
            Span::from(" "),
        ]))
    }

    fn draw_help(&self, frame: &mut Frame, search: &HelpQuery) -> Option<Position> {
        let query = search.field.text();
        let area = frame.area();
        let whole = help::lines(&self.keymap, self.accent, usize::from(area.width));
        let width = help::width(&whole);
        let lines = if query.is_empty() {
            let mut whole = whole;
            if let Some(newer) = self.update.available() {
                let room = width.min(usize::from(area.width)).saturating_sub(2);
                let running = env!("CARGO_PKG_VERSION");
                whole.extend(help::upgrade(running, newer, self.accent, room));
            }
            whole
        } else {
            help::found(
                &self.keymap,
                self.accent,
                width.min(usize::from(area.width)),
                query,
            )
        };
        let height = lines.len() + 2;
        let shown = area.centered(
            Constraint::Length(u16::try_from(width).unwrap_or(u16::MAX).min(area.width)),
            Constraint::Length(u16::try_from(height).unwrap_or(u16::MAX).min(area.height)),
        );
        let inner = usize::from(shown.width.saturating_sub(2));
        let prefix = help::prefix_title(&self.keymap, self.accent);
        let (footer, at) = if query.is_empty() {
            (help::footer(&self.keymap), None)
        } else {
            let (footer, at, first) =
                help::search_footer(query, search.field.cursor(), search.first.get(), inner);
            search.first.set(first);
            (footer, Some(at))
        };
        let mut block = Block::bordered()
            .border_type(BorderType::Rounded)
            .title(help::TITLE);
        if help::TITLE.len() + 1 + prefix.width() <= inner {
            block = block.title(prefix.right_aligned());
        }
        let fits = footer.width() <= inner;
        let cursor = at.filter(|_| fits).map(|at| {
            let start = shown.x + 1 + u16::try_from(inner - footer.width()).unwrap_or(0);
            Position::new(
                start + u16::try_from(at).unwrap_or(0),
                shown.bottom().saturating_sub(1),
            )
        });
        if fits {
            block = block.title_bottom(footer.right_aligned());
        }
        frame.render_widget(Clear, shown);
        frame.render_widget(Paragraph::new(lines).block(block), shown);
        cursor
    }
}

fn failure_lines(failed: &str, width: u16) -> Vec<Line<'static>> {
    text::wrap(failed, usize::from(width))
        .into_iter()
        .map(Line::from)
        .collect()
}

fn question_lines(question: Question, closing: bool, width: u16) -> Vec<Line<'static>> {
    text::wrap(&asked(question, closing), usize::from(width))
        .into_iter()
        .map(|line| Line::from(line).bold())
        .collect()
}

fn draw_bottom(frame: &mut Frame, lines: Vec<Line<'static>>, area: Rect) -> Rect {
    let height = u16::try_from(lines.len())
        .unwrap_or(u16::MAX)
        .min(area.height);
    let bottom = Rect::new(area.x, area.bottom() - height, area.width, height);
    frame.render_widget(Clear, bottom);
    frame.render_widget(Paragraph::new(lines), bottom);
    Rect {
        height: area.height - height,
        ..area
    }
}

pub(super) fn exit_note(status: &ExitStatus) -> String {
    match (status.signal(), status.exit_code()) {
        (Some(signal), _) => format!(" ({signal})"),
        (None, 0) => String::new(),
        (None, code) => format!(" {code}"),
    }
}

pub(super) fn bordered(focused: bool, accent: Color) -> Block<'static> {
    if focused {
        Block::bordered()
            .border_type(FOCUSED_BORDER)
            .border_style(accent)
    } else {
        Block::bordered().border_type(UNFOCUSED_BORDER)
    }
}

pub(super) fn popup(area: Rect) -> Rect {
    area.centered(Constraint::Percentage(80), Constraint::Percentage(80))
}

fn asked(question: Question, closing: bool) -> String {
    let (changes, what) = match question {
        Question::End(changes) if closing => (changes, "End and remove"),
        Question::End(changes) => (changes, "End"),
        Question::Quit(changes) => (changes, "Quit"),
    };
    let lead = match changes {
        Changes::Saved => "",
        Changes::Unknown => "May have unsaved changes. ",
        Changes::Unsaved => "Unsaved changes. ",
    };
    format!("{lead}{what}? y/n")
}

impl App {
    pub(super) fn shown_agent(&self) -> Agent {
        self.sessions
            .get(self.selected)
            .map_or(Agent::ClaudeCode, |entry| entry.agent)
    }

    pub(super) fn glyph(&self, agent: Agent) -> &'static str {
        match agent {
            Agent::ClaudeCode => self.claude_icon.glyph(),
            Agent::Codex => self.codex_icon.glyph(),
        }
    }
}
