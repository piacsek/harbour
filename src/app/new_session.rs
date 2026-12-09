use std::fs::{self, DirBuilder};
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, OnceLock};
use std::thread;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::style::Stylize;
use ratatui::text::Line;
use ratatui::widgets::{Block, BorderType, Clear, Paragraph};

use super::{App, draw, refusal, user_home};
use crate::agent::Agent;
use crate::new_session::{self, Checkout, Form, Row};
use crate::picker::Pick;
use crate::text::columns;

const WIDEST: u16 = 62;
const TALLEST: u16 = 10;
const LONGEST_FILE: usize = 64;
const KEPT: usize = 3;
const DIRECTORIES: &str = "directories";

type Exists = Arc<dyn Fn(&Path) -> bool + Send + Sync>;

pub(super) struct NewSession {
    agents: Vec<(Agent, Vec<String>)>,
    open: Option<Open>,
    picking: Option<Agent>,
    last_directory: Option<PathBuf>,
    last_agent: Option<Agent>,
    recent: Vec<PathBuf>,
    place: Option<PathBuf>,
    git: Vec<String>,
    exists: Exists,
    reading: Option<(PathBuf, Arc<OnceLock<Checkout>>)>,
}

struct Open {
    directory: Option<PathBuf>,
    recent: Arc<OnceLock<Vec<PathBuf>>>,
    chosen: usize,
    focused: Row,
    checkout: Arc<OnceLock<Checkout>>,
}

impl NewSession {
    pub(super) fn new(command: &[String]) -> NewSession {
        NewSession {
            agents: vec![(Agent::ClaudeCode, command.to_vec())],
            open: None,
            picking: None,
            last_directory: None,
            last_agent: None,
            recent: Vec::new(),
            place: None,
            git: vec!["git".to_string()],
            exists: Arc::new(Path::is_dir),
            reading: None,
        }
    }
}

impl App {
    pub fn with_agents(mut self, agents: Vec<(Agent, Vec<String>)>) -> App {
        if !agents.iter().any(|(agent, _)| *agent == Agent::ClaudeCode)
            && let Some((agent, command)) = agents.first()
        {
            self.usage_of(*agent, &command.clone());
        }
        if !agents.is_empty() {
            self.new_session.agents = agents;
        }
        self
    }

    pub fn with_agent_place(mut self, place: Option<PathBuf>) -> App {
        self.new_session.last_agent = place.as_deref().and_then(last_agent);
        self.new_session.recent = place
            .as_deref()
            .map(|place| recent_directories(&place.with_file_name(DIRECTORIES)))
            .unwrap_or_default();
        self.new_session.place = place;
        self
    }

    pub fn with_notice(mut self, notice: Option<String>) -> App {
        self.failed = notice;
        self
    }

    pub fn with_directory_check(
        mut self,
        exists: impl Fn(&Path) -> bool + Send + Sync + 'static,
    ) -> App {
        self.new_session.exists = Arc::new(exists);
        self
    }

    pub fn with_git(mut self, program: Vec<String>) -> App {
        self.new_session.git = program;
        self
    }

    pub(super) fn runs_agent(&self, agent: Agent) -> bool {
        self.new_session
            .agents
            .iter()
            .any(|(each, _)| *each == agent)
    }

    pub(super) fn command_of(&self, agent: Agent) -> Vec<String> {
        match self
            .new_session
            .agents
            .iter()
            .find(|(each, _)| *each == agent)
        {
            Some((_, command)) => command.clone(),
            None if agent == Agent::ClaudeCode => self.command.clone(),
            None => vec![agent.program().to_string()],
        }
    }

    pub(super) fn new_session(&mut self) {
        let agents = &self.new_session.agents;
        if agents.len() < 2 {
            self.pick_or_start(agents[0].0);
            return;
        }
        if box_size(self.screen, 0).is_none() {
            return;
        }
        let wanted = self.new_session.last_agent.unwrap_or(Agent::ClaudeCode);
        let chosen = agents
            .iter()
            .position(|(agent, _)| *agent == wanted)
            .or_else(|| {
                agents
                    .iter()
                    .position(|(agent, _)| *agent == Agent::ClaudeCode)
            })
            .unwrap_or(0);
        let directory = self
            .sessions
            .get(self.selected)
            .map(|entry| entry.directory.clone())
            .or_else(|| self.new_session.last_directory.clone());
        let checkout = match &directory {
            Some(directory) => self.checkout_of(directory),
            None => Arc::new(OnceLock::new()),
        };
        let candidates = self
            .new_session
            .recent
            .iter()
            .filter(|recent| Some(*recent) != directory.as_ref())
            .cloned()
            .collect();
        let recent = read_recent(&self.new_session.exists, candidates);
        self.failed = None;
        self.new_session.open = Some(Open {
            directory,
            recent,
            chosen,
            focused: Row::Directory,
            checkout,
        });
    }

    fn checkout_of(&mut self, directory: &Path) -> Arc<OnceLock<Checkout>> {
        if let Some((read, checkout)) = &self.new_session.reading
            && read == directory
            && checkout.get().is_none()
        {
            return Arc::clone(checkout);
        }
        let checkout = read_checkout(&self.new_session.git, directory);
        self.new_session.reading = Some((directory.to_path_buf(), Arc::clone(&checkout)));
        checkout
    }

    pub(super) fn new_session_open(&self) -> bool {
        self.new_session.open.is_some()
    }

    pub(super) fn new_session_key(&mut self, key: KeyEvent) -> bool {
        let last = self.new_session.agents.len() - 1;
        let Some(open) = &mut self.new_session.open else {
            return false;
        };
        if !key.modifiers.difference(KeyModifiers::SHIFT).is_empty() {
            return true;
        }
        let shown = shown(recent_of(open).len(), self.screen);
        let focused = open.focused;
        match key.code {
            KeyCode::Esc => self.new_session.open = None,
            KeyCode::Enter => self.start_chosen(),
            KeyCode::Char('j') | KeyCode::Down | KeyCode::Tab => {
                open.focused = below(focused, shown);
            }
            KeyCode::Char('k') | KeyCode::Up | KeyCode::BackTab => {
                open.focused = above(focused, shown);
            }
            KeyCode::Char('h') | KeyCode::Left if focused == Row::Agents => {
                open.chosen = open.chosen.saturating_sub(1);
            }
            KeyCode::Char('l') | KeyCode::Right if focused == Row::Agents => {
                open.chosen = (open.chosen + 1).min(last);
            }
            KeyCode::Char('l') | KeyCode::Right if focused == Row::Directory => {
                let agent = self.new_session.agents[open.chosen].0;
                let before = self.started;
                self.pick_or_start(agent);
                if self.started > before {
                    self.pane_focused = true;
                }
            }
            _ => {}
        }
        true
    }

    fn start_chosen(&mut self) {
        let Some(open) = &self.new_session.open else {
            return;
        };
        let chosen = match open.focused {
            Row::Recent(index) => recent_of(open).get(index),
            Row::Directory | Row::Agents => open.directory.as_ref(),
        };
        let Some(directory) = chosen.cloned() else {
            return;
        };
        let agent = self.new_session.agents[open.chosen].0;
        let before = self.started;
        self.start_new(agent, &directory);
        if self.started > before {
            self.pane_focused = true;
        }
    }

    pub(super) fn pick_or_start(&mut self, agent: Agent) {
        let Some(picker) = &self.picker else {
            self.start_new(agent, &self.home.clone());
            return;
        };
        let popup = draw::popup(self.screen);
        match Pick::open(
            picker,
            &self.home,
            &self.temporary,
            popup.height,
            popup.width,
            self.transport,
        ) {
            Ok(Some(pick)) => {
                self.gesture = crate::mouse::Gesture::Idle;
                self.picking = Some(pick);
                self.new_session.picking = Some(agent);
            }
            Ok(None) => self.start_new(agent, &self.home.clone()),
            Err(error) => {
                self.new_session.open = None;
                self.failed = Some(refusal(picker.program(), &error));
            }
        }
    }

    pub(super) fn picked(&mut self, directory: Option<&Path>) {
        let agent = self.new_session.picking.take();
        match (agent, directory) {
            (Some(agent), Some(directory)) => {
                let before = self.started;
                self.start_new(agent, directory);
                if self.started > before {
                    self.pane_focused = true;
                }
            }
            (_, Some(_)) => self.new_session.open = None,
            (_, None) => {}
        }
    }

    pub(super) fn picker_refused(&mut self) {
        self.new_session.picking = None;
        self.new_session.open = None;
    }

    pub(super) fn started_in(&mut self, directory: &Path) {
        self.new_session.last_directory = Some(directory.to_path_buf());
        if !keepable(directory) {
            return;
        }
        let recent = &mut self.new_session.recent;
        recent.retain(|recent| recent != directory);
        recent.insert(0, directory.to_path_buf());
        recent.truncate(KEPT);
        if let Some(place) = &self.new_session.place {
            keep_directories(&place.with_file_name(DIRECTORIES), recent);
        }
    }

    fn start_new(&mut self, agent: Agent, directory: &Path) {
        self.new_session.open = None;
        let before = self.started;
        self.start_as(agent, &self.command_of(agent), directory);
        if self.started > before {
            self.new_session.last_agent = Some(agent);
            if let Some(place) = &self.new_session.place {
                keep_agent(place, agent);
            }
        }
    }

    pub(super) fn draw_new_session(&mut self, frame: &mut Frame) -> bool {
        if let Some(open) = &mut self.new_session.open {
            open.focused = visible(open.focused, shown(recent_of(open).len(), frame.area()));
        }
        let Some(open) = self
            .new_session
            .open
            .as_ref()
            .filter(|_| self.picking.is_none())
        else {
            return false;
        };
        let screen = frame.area();
        let shown = shown(recent_of(open).len(), screen);
        let Some((width, height)) = box_size(screen, shown) else {
            self.new_session.open = None;
            return false;
        };
        let area = screen.centered(Constraint::Length(width), Constraint::Length(height));
        let mut block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(self.accent)
            .title(new_session::TITLE);
        if columns(new_session::FOOTER) + 2 <= usize::from(width) {
            block = block.title_bottom(Line::from(new_session::FOOTER).dim().centered());
        }
        let inner = block.inner(area);
        let glyphs: Vec<(Agent, &str)> = self
            .new_session
            .agents
            .iter()
            .map(|(agent, _)| {
                let icon = self.nerd_font.then(|| self.glyph(*agent));
                (*agent, new_session::glyph(*agent, icon))
            })
            .collect();
        let label = open
            .directory
            .as_deref()
            .map(|directory| new_session::label(directory, user_home().as_deref()));
        let recent: Vec<String> = recent_of(open)[..shown]
            .iter()
            .map(|directory| new_session::label(directory, user_home().as_deref()))
            .collect();
        let checkout = open.checkout.get().cloned().unwrap_or(Checkout::Unknown);
        let form = Form {
            directory: label.as_deref(),
            checkout: &checkout,
            agents: &glyphs,
            recent: &recent,
            chosen: open.chosen,
            focused: open.focused,
            folder: new_session::folder(self.nerd_font),
        };
        let lines = new_session::lines(&form, usize::from(inner.width), self.accent);
        frame.render_widget(Clear, area);
        frame.render_widget(block, area);
        frame.render_widget(Paragraph::new(lines), inner);
        true
    }
}

fn box_size(screen: Rect, shown: usize) -> Option<(u16, u16)> {
    let width = WIDEST.min(screen.width.saturating_sub(4));
    let rows = u16::try_from(shown).unwrap_or(u16::MAX);
    let height = TALLEST.saturating_add(rows).min(screen.height);
    (width >= 3 && height >= 3).then_some((width, height))
}

fn read_recent(exists: &Exists, candidates: Vec<PathBuf>) -> Arc<OnceLock<Vec<PathBuf>>> {
    let recent = Arc::new(OnceLock::new());
    let answer = Arc::clone(&recent);
    let exists = Arc::clone(exists);
    thread::spawn(move || {
        let _ = answer.set(
            candidates
                .into_iter()
                .filter(|directory| exists(directory))
                .collect(),
        );
    });
    recent
}

fn recent_of(open: &Open) -> &[PathBuf] {
    open.recent.get().map_or(&[], Vec::as_slice)
}

fn shown(recent: usize, screen: Rect) -> usize {
    recent.min(usize::from(screen.height.saturating_sub(TALLEST)))
}

fn visible(focused: Row, shown: usize) -> Row {
    match focused {
        Row::Recent(index) if index >= shown => Row::Directory,
        row => row,
    }
}

fn below(focused: Row, shown: usize) -> Row {
    match focused {
        Row::Directory if shown > 0 => Row::Recent(0),
        Row::Recent(index) if index + 1 < shown => Row::Recent(index + 1),
        _ => Row::Agents,
    }
}

fn above(focused: Row, shown: usize) -> Row {
    match focused {
        Row::Agents if shown > 0 => Row::Recent(shown - 1),
        Row::Recent(index) if index > 0 => Row::Recent(index - 1),
        _ => Row::Directory,
    }
}

fn read_checkout(git: &[String], directory: &Path) -> Arc<OnceLock<Checkout>> {
    let checkout = Arc::new(OnceLock::new());
    let answer = Arc::clone(&checkout);
    let git = git.to_vec();
    let directory = directory.to_path_buf();
    thread::spawn(move || {
        let Some((program, arguments)) = git.split_first() else {
            return;
        };
        let read = Command::new(program)
            .args(arguments)
            .args(["--no-optional-locks", "status", "--porcelain", "--branch"])
            .current_dir(&directory)
            .env("LC_ALL", "C")
            .stdin(Stdio::null())
            .output();
        let _ = answer.set(match read {
            Ok(output) => new_session::checkout(
                output.status.success(),
                &String::from_utf8_lossy(&output.stdout),
                &String::from_utf8_lossy(&output.stderr),
            ),
            Err(_) => Checkout::Unreadable,
        });
    });
    checkout
}

fn last_agent(place: &Path) -> Option<Agent> {
    let text = fs::read_to_string(place).ok()?;
    let name = text.get(..text.len().min(LONGEST_FILE))?.trim();
    [Agent::ClaudeCode, Agent::Codex]
        .into_iter()
        .find(|agent| agent.program() == name)
}

fn keep_agent(place: &Path, agent: Agent) {
    keep(place, format!("{}\n", agent.program()));
}

fn recent_directories(place: &Path) -> Vec<PathBuf> {
    let Ok(text) = fs::read_to_string(place) else {
        return Vec::new();
    };
    let directories: Vec<PathBuf> = text.lines().take(KEPT).map(PathBuf::from).collect();
    if directories.iter().all(|directory| keepable(directory)) {
        directories
    } else {
        Vec::new()
    }
}

fn keepable(directory: &Path) -> bool {
    directory.is_absolute()
        && directory
            .to_str()
            .is_some_and(|text| !text.contains(['\n', '\r']))
}

fn keep_directories(place: &Path, directories: &[PathBuf]) {
    let text: String = directories
        .iter()
        .filter_map(|directory| directory.to_str())
        .map(|directory| format!("{directory}\n"))
        .collect();
    keep(place, text);
}

fn keep(place: &Path, text: String) {
    if let Some(folder) = place.parent() {
        let _ = DirBuilder::new().recursive(true).mode(0o700).create(folder);
    }
    let _ = fs::write(place, text);
}
