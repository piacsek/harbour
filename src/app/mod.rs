use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant, SystemTime};

use crossterm::event::{MouseEvent, MouseEventKind};
use ratatui::layout::{Position, Rect};
use ratatui::style::Color;
use ratatui::widgets::BorderType;

mod builders;
mod changelog;
mod draw;
mod find;
mod group;
mod handoff;
mod hook;
mod jump;
mod key;
mod logging;
mod mission;
mod navigate;
mod new_session;
mod prefix;
mod previous;
mod read;
mod remember;
mod rename;
mod side;
mod split;
mod start;
mod tidy;
mod update;
mod usage;
mod zoom;

use draw::exit_note;
use logging::Input;

use crate::agent::Agent;
use crate::card::Sidebar;
use crate::editor::{Changes, Editor, EditorDir, Program};
use crate::facts::Colors;
use crate::follow::{self, Follow};
use crate::handoff::Listener;
use crate::icons::{ClaudeIcon, CodexIcon};
use crate::keymap::Keymap;
use crate::memory::{Memory, Remembered, Reservation};
use crate::mouse::{self, Gesture, Target};
use crate::picker::{Pick, Picked, Picker};
use crate::registry::Record;
use crate::repo::Place;
use crate::session::{self, Session, Transport};
use crate::summary::Summary;
use crate::tmux::Tmux;
use crate::transcript::Transcript;

pub const FOCUSED_BORDER: BorderType = BorderType::Thick;
pub const UNFOCUSED_BORDER: BorderType = BorderType::Plain;

const READ_EVERY: Duration = Duration::from_millis(500);

pub struct App {
    command: Vec<String>,
    new_session: new_session::NewSession,
    home: PathBuf,
    picker: Option<Picker>,
    editor: Option<Program>,
    editor_dir: EditorDir,
    picking: Option<Pick>,
    finding: Option<Vec<find::Who>>,
    picking_area: Rect,
    usage: usage::Usage,
    screen: Rect,
    sessions: Vec<Entry>,
    selected: usize,
    after_g: bool,
    started: usize,
    named: usize,
    pane: Rect,
    shown_pane: Rect,
    beside: Rect,
    sidebar: Rect,
    cards: Sidebar,
    colors: Colors,
    accent: Color,
    nerd_font: bool,
    hints: bool,
    claude_icon: ClaudeIcon,
    codex_icon: CodexIcon,
    sidebar_width: Option<u16>,
    pane_focused: bool,
    zoomed: bool,
    mission: Option<previous::Card>,
    mission_sidebar_order: bool,
    mission_filter: mission::Filter,
    mission_zoomed: bool,
    mission_sized: Option<previous::Card>,
    side_by_side: bool,
    swapped: bool,
    gesture: Gesture,
    failed: Option<String>,
    asking: Option<Question>,
    closing: bool,
    helping: Option<key::HelpQuery>,
    changelog: String,
    reading: Option<changelog::Reading>,
    quitting: bool,
    shape: u8,
    cursor: Option<Position>,
    registry: Option<PathBuf>,
    transcripts: Option<PathBuf>,
    rollouts: Option<PathBuf>,
    left_rollouts: Vec<PathBuf>,
    naming: bool,
    read_at: Option<Instant>,
    summary: Option<Summary>,
    memories: Vec<(Agent, Memory)>,
    memory_left_out: bool,
    recalled: bool,
    follow: Option<Follow>,
    handoff: Option<Listener>,
    temporary: PathBuf,
    tmux: Option<Tmux>,
    keymap: Keymap,
    prefixing: prefix::Prefixing,
    recent: previous::Recent,
    renaming: Option<rename::Renaming>,
    logging: logging::Logging,
    hangup_grace: Duration,
    transport: Transport,
    tidy_after: Option<Duration>,
    tidy_every: Duration,
    tidied_at: Option<Instant>,
    tidy_clock: Box<dyn Fn() -> SystemTime>,
    transcript_paths: HashMap<String, PathBuf>,
    codex_hooks: Option<hook::CodexHooks>,
    codex_clock: Rc<dyn Fn() -> SystemTime>,
    update: crate::update::Update,
}

#[derive(Clone, Copy, PartialEq)]
enum Question {
    End(Changes),
    Quit(Changes),
}

struct Entry {
    id: usize,
    agent: Agent,
    name: String,
    given: Option<String>,
    session: Option<Session>,
    started_at: SystemTime,
    used_at: SystemTime,
    record: Option<Record>,
    place: Place,
    exited_at: Option<Instant>,
    exited_wall: Option<SystemTime>,
    transcript: Option<Transcript>,
    editors: Vec<Editor>,
    editor: Option<usize>,
    on_editor: bool,
    seen: PathBuf,
    followed: bool,
    directory: PathBuf,
    remembered: Option<String>,
    left: Vec<String>,
    kept: Option<Remembered>,
    why: &'static str,
    reservation: Option<Reservation>,
    card: Option<String>,
}

impl Entry {
    fn editor(&self) -> Option<&Editor> {
        self.editor.and_then(|index| self.editors.get(index))
    }

    fn showing_editor(&self) -> Option<&Editor> {
        self.editor().filter(|_| self.on_editor)
    }

    fn ended(&self) -> bool {
        self.session.is_none() || self.exited_at.is_some()
    }

    fn shown_id(&self) -> usize {
        self.showing_editor().map_or(self.id, |editor| editor.id)
    }

    fn running(&mut self) -> bool {
        self.sessions().any(|session| session.exit().is_none())
    }

    fn sessions(&mut self) -> impl Iterator<Item = &mut Session> {
        self.session
            .iter_mut()
            .chain(self.editors.iter_mut().map(|editor| &mut editor.session))
    }

    fn shown(&self) -> Option<&Session> {
        match self.showing_editor() {
            Some(editor) => Some(&editor.session),
            None => self.session.as_ref(),
        }
    }

    fn elapsed(&self) -> Option<Duration> {
        match self.exited_at {
            Some(at) => Some(at.elapsed()),
            None => self
                .record
                .as_ref()
                .and_then(|record| record.status_since)
                .map(|since| SystemTime::now().duration_since(since).unwrap_or_default()),
        }
    }
}

impl App {
    pub fn new(command: Vec<String>) -> App {
        let home = std::env::current_dir()
            .ok()
            .or_else(|| std::env::var_os("PWD").map(PathBuf::from))
            .unwrap_or_default();
        let usage = usage::Usage::new(Agent::ClaudeCode, &command);
        App {
            new_session: new_session::NewSession::new(&command),
            command,
            home,
            picker: None,
            editor: None,
            editor_dir: EditorDir::Root,
            picking: None,
            finding: None,
            picking_area: Rect::default(),
            usage,
            screen: Rect::new(0, 0, 80, 24),
            sessions: Vec::new(),
            selected: 0,
            after_g: false,
            started: 0,
            named: 0,
            pane: Rect::new(0, 0, 80, 24),
            shown_pane: Rect::default(),
            beside: Rect::default(),
            sidebar: Rect::default(),
            cards: Sidebar::default(),
            colors: Colors::default(),
            accent: Color::Cyan,
            nerd_font: false,
            hints: true,
            claude_icon: ClaudeIcon::Sparkle,
            codex_icon: CodexIcon::Console,
            sidebar_width: None,
            pane_focused: false,
            zoomed: false,
            mission: None,
            mission_sidebar_order: false,
            mission_filter: mission::Filter::default(),
            mission_zoomed: false,
            mission_sized: None,
            side_by_side: false,
            swapped: false,
            gesture: Gesture::Idle,
            failed: None,
            asking: None,
            closing: false,
            helping: None,
            changelog: crate::changelog::CHANGELOG.to_string(),
            reading: None,
            quitting: false,
            shape: 0,
            cursor: None,
            registry: None,
            transcripts: None,
            rollouts: None,
            left_rollouts: Vec::new(),
            naming: false,
            read_at: None,
            summary: None,
            memories: Vec::new(),
            memory_left_out: false,
            recalled: false,
            follow: None,
            handoff: None,
            temporary: follow::temporary(),
            tmux: None,
            keymap: Keymap::default(),
            prefixing: prefix::Prefixing::default(),
            recent: previous::Recent::default(),
            renaming: None,
            logging: logging::Logging::default(),
            hangup_grace: session::HANGUP_GRACE,
            transport: Transport::Pty,
            tidy_after: None,
            tidy_every: tidy::TIDY_EVERY,
            tidied_at: None,
            tidy_clock: Box::new(SystemTime::now),
            transcript_paths: HashMap::new(),
            codex_hooks: None,
            codex_clock: Rc::new(SystemTime::now),
            update: Default::default(),
        }
    }

    pub fn cursor_shape(&self) -> u8 {
        self.shape
    }

    pub fn cursor_position(&self) -> Option<Position> {
        self.cursor
    }

    pub fn running(&self) -> bool {
        !self.quitting
    }

    pub fn stop(&mut self, cause: &str) {
        if self.quitting {
            return;
        }
        self.log_stop(cause);
        self.asking = None;
        self.settle_all();
        self.quitting = true;
        self.log_changes();
    }

    pub fn paste(&mut self, text: &str) {
        self.paste_handled(text);
        self.log_paste();
    }

    fn paste_handled(&mut self, text: &str) {
        self.cancel_prefix();
        if self.mission_paste(text) {
            return;
        }
        if self.rename_paste(text) || self.new_session_open() && self.picking.is_none() {
            return;
        }
        if self.usage_paste(text) {
            return;
        }
        if let Some(pick) = &self.picking {
            let bytes = pick.session().paste(text);
            self.log_input(Input::Picker, bytes);
            return;
        }
        if self.dismiss(false) {
            return;
        }
        if let Some(session) = self.focused() {
            let bytes = session.paste(text);
            self.log_input(Input::Shown, bytes);
            self.touch();
        }
    }

    pub fn mouse(&mut self, event: MouseEvent) {
        self.mouse_handled(event);
        self.log_changes();
    }

    fn mouse_handled(&mut self, event: MouseEvent) {
        if matches!(event.kind, MouseEventKind::Down(_)) {
            self.cancel_prefix();
        }
        if self.renaming()
            || self.mission.is_some()
            || self.new_session_open() && self.picking.is_none()
        {
            self.gesture = Gesture::Idle;
            return;
        }
        if self.usage_mouse(event) {
            return;
        }
        if let Some(pick) = &self.picking {
            let (mode, encoding) = pick.session().mouse_protocol();
            let target = Target {
                session: 0,
                mode,
                encoding,
            };
            let (gesture, bytes) =
                mouse::route(self.gesture, event, self.picking_area, Some(target));
            self.gesture = gesture;
            if let Some(bytes) = bytes {
                pick.session().send(&bytes);
            }
            return;
        }
        if self.changelog_mouse(event) {
            self.gesture = Gesture::Idle;
            return;
        }
        if self.helping.is_some() || self.asking.is_some() {
            self.gesture = Gesture::Idle;
            if matches!(event.kind, MouseEventKind::Down(_)) {
                self.dismiss(false);
            }
            return;
        }
        if self.side_mouse(event) {
            return;
        }
        let at = Position::new(event.column, event.row);
        if matches!(event.kind, MouseEventKind::Down(_)) {
            if self.sidebar.contains(at) {
                self.pane_focused = false;
            } else if self.shown_pane.contains(at) {
                self.pane_focused = self.has_process();
            }
        }
        let shown = self
            .sessions
            .get(self.selected)
            .and_then(|entry| Some((entry.shown_id(), entry.shown()?)));
        let target = shown.map(|(id, session)| {
            let (mode, encoding) = session.mouse_protocol();
            Target {
                session: id,
                mode,
                encoding,
            }
        });
        let (gesture, bytes) = mouse::route(self.gesture, event, self.shown_pane, target);
        self.gesture = gesture;
        if let (Some((_, session)), Some(bytes)) = (shown, bytes) {
            session.send(&bytes);
            self.touch();
        }
    }

    fn dismiss(&mut self, yes: bool) -> bool {
        if self.helping.is_some() || self.reading.is_some() {
            self.helping = None;
            self.close_changelog();
            return true;
        }
        let Some(question) = self.asking.take() else {
            return false;
        };
        let closing = std::mem::take(&mut self.closing);
        if yes {
            self.answer_yes(question, closing);
        }
        true
    }

    fn focused(&self) -> Option<&Session> {
        self.sessions
            .get(self.selected)
            .filter(|_| self.pane_focused)
            .and_then(Entry::shown)
    }

    fn finish_editors(&mut self) {
        let Some(program) = &self.editor else {
            return;
        };
        for entry in &mut self.sessions {
            let mut index = 0;
            while index < entry.editors.len() {
                let Some(status) = entry.editors[index].session.exit().cloned() else {
                    index += 1;
                    continue;
                };
                entry.editors.remove(index);
                entry.editor = match entry.editor {
                    Some(shown) if shown == index => None,
                    Some(shown) if shown > index => Some(shown - 1),
                    other => other,
                };
                entry.on_editor &= entry.editor.is_some();
                if !status.success() {
                    self.failed = Some(format!("{} exited{}", program.name(), exit_note(&status)));
                }
            }
        }
    }

    fn answer_yes(&mut self, question: Question, closing: bool) {
        match question {
            Question::End(_) => {
                let Some(entry) = self.sessions.get_mut(self.selected) else {
                    return;
                };
                let exited = entry
                    .session
                    .as_mut()
                    .is_none_or(|session| session.exit().is_some());
                session::end_all(entry.sessions(), self.hangup_grace);
                entry.editors.clear();
                entry.editor = None;
                entry.on_editor = false;
                if exited || closing {
                    self.remove_selected();
                }
            }
            Question::Quit(_) => {
                self.settle_all();
                self.quitting = true;
            }
        }
    }

    fn remove_selected(&mut self) {
        let mut removed = self.sessions.remove(self.selected);
        removed.reservation = None;
        self.keep_rollouts_of(&removed);
        self.forget(&removed);
        self.keep_positions();
        self.selected = self.selected.min(self.sessions.len().saturating_sub(1));
        self.pane_focused = false;
    }

    fn finish_pick(&mut self) {
        let Some(picked) = self.picking.as_mut().and_then(Pick::picked) else {
            return;
        };
        self.picking = None;
        self.gesture = Gesture::Idle;
        let finding = self.finding.take();
        match picked {
            Picked::Cancelled => self.picked(None),
            Picked::Refused(refusal) => {
                self.picker_refused();
                self.failed = Some(refusal);
            }
            Picked::Line(line) => self.found(finding, &line),
            Picked::Chosen(directory) => self.picked(Some(&directory)),
        }
    }
}

impl Drop for App {
    fn drop(&mut self) {
        session::end_all(
            self.sessions.iter_mut().flat_map(Entry::sessions),
            self.hangup_grace,
        );
    }
}

fn user_home() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

fn refusal(program: &str, error: &io::Error) -> String {
    match error.kind() {
        io::ErrorKind::NotADirectory => error.to_string(),
        _ => format!("Could not start {program}: {error}"),
    }
}

fn folder_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}
