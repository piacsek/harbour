use std::collections::HashSet;
use std::time::SystemTime;

use ratatui::style::Stylize;
use ratatui::text::Line;

use super::previous::{NO_PREVIOUS, PREVIOUS_ENDED};
use super::{App, Entry, refusal, user_home};
use crate::agent::Agent;
use crate::memory::{Memory, Remembered};
use crate::registry;
use crate::repo;
use crate::rollout;
use crate::session::{Role, Session};
use crate::text;
use crate::transcript::Transcript;

pub(super) const STOPPED: &str = "stopped";
const DIRECTORY_GONE: &str = "directory gone";
const ELSEWHERE: &str = "open elsewhere";
const GONE: &str = "This conversation is gone:";
const HELD: &str = "This conversation is open elsewhere: close it there first.";
const COME_BACK: &str = "Conversations come back stopped.";

pub(super) enum Resumed {
    Not,
    Refused,
    Started(Option<String>),
}
const UNRESERVED: &str = "Could not reserve this conversation";
const RECALLED: usize = 100;

pub(super) fn pane(why: &str) -> &'static str {
    match why {
        DIRECTORY_GONE => "Its directory is gone. x forgets it.",
        ELSEWHERE => "Open elsewhere: close it there, then Enter resumes it here.",
        _ => "Stopped. Enter resumes it, x forgets it.",
    }
}

impl App {
    pub fn with_memory(self, memory: Memory) -> App {
        self.with_memory_of(Agent::ClaudeCode, memory)
    }

    pub fn with_a_memory_left_out(mut self) -> App {
        self.memory_left_out = true;
        self
    }

    pub fn with_memory_of(mut self, agent: Agent, memory: Memory) -> App {
        self.memories.push((agent, memory));
        self
    }

    fn recall(&mut self) {
        if self.memories.is_empty() {
            return;
        }
        self.recalled = true;
        let mut recalled: Vec<(Agent, Remembered)> = (0..self.memories.len())
            .flat_map(|at| self.recall_of(at))
            .collect();
        recalled.sort_by(|(_, a), (_, b)| {
            (a.position, &a.session_id).cmp(&(b.position, &b.session_id))
        });
        recalled.truncate(RECALLED);
        for (agent, remembered) in recalled {
            self.sessions.push(Entry {
                id: 0,
                agent,
                name: remembered.title,
                given: remembered.given_title,
                session: None,
                started_at: SystemTime::now(),
                used_at: SystemTime::now(),
                record: None,
                place: repo::place(&remembered.directory, user_home().as_deref()),
                exited_at: None,
                exited_wall: None,
                transcript: None,
                editors: Vec::new(),
                editor: None,
                on_editor: false,
                seen: remembered.directory.clone(),
                followed: false,
                directory: remembered.directory,
                remembered: Some(remembered.session_id),
                left: Vec::new(),
                kept: None,
                why: STOPPED,
                reservation: None,
            });
        }
    }

    fn recall_of(&self, at: usize) -> Vec<(Agent, Remembered)> {
        let (agent, memory) = &self.memories[at];
        let agent = *agent;
        let listed = match agent {
            Agent::ClaudeCode => self.transcripts.as_deref().map(Transcript::existing),
            Agent::Codex => self.rollouts.as_deref().map(rollout::existing),
        };
        let existing = match listed {
            None => None,
            Some(ids) => match ids {
                None => return Vec::new(),
                found => found,
            },
        };
        let mut recalled = Vec::new();
        for remembered in memory.recall() {
            if existing
                .as_ref()
                .is_some_and(|ids| !ids.contains(&remembered.session_id))
            {
                memory.forget_stale(&remembered.session_id);
            } else if recalled.len() < RECALLED {
                recalled.push((agent, remembered));
            }
        }
        recalled
    }

    pub(super) fn select(&mut self, index: usize) {
        self.selected = index;
        self.clear_refusal();
    }

    pub(super) fn keep_positions(&mut self) {
        if self.memory_left_out {
            return;
        }
        for (index, entry) in self.sessions.iter_mut().enumerate() {
            let (Some(id), Some(memory)) =
                (&entry.remembered, memory_in(&self.memories, entry.agent))
            else {
                continue;
            };
            if memory.place(id, index).is_ok()
                && let Some(kept) = &mut entry.kept
            {
                kept.position = index;
            }
        }
    }

    fn clear_refusal(&mut self) {
        if self.failed.as_deref().is_some_and(|failed| {
            failed.starts_with(GONE) || [HELD, NO_PREVIOUS, PREVIOUS_ENDED].contains(&failed)
        }) {
            self.failed = None;
        }
    }

    pub(super) fn resume(&mut self) -> Resumed {
        self.settle_exited();
        let Some(entry) = self.sessions.get_mut(self.selected) else {
            return Resumed::Not;
        };
        let Some(id) = entry.remembered.clone() else {
            return Resumed::Not;
        };
        if entry
            .session
            .as_mut()
            .is_some_and(|session| session.exit().is_none())
        {
            return Resumed::Not;
        }
        let agent = entry.agent;
        self.clear_refusal();
        if !self.transcript_exists(agent, &id) {
            let entry = &mut self.sessions[self.selected];
            if entry.running() {
                if let Some(memory) = memory_in(&self.memories, agent) {
                    leave(memory, entry);
                }
                self.failed = Some(gone(agent));
                return Resumed::Refused;
            }
            self.sessions.remove(self.selected);
            self.selected = self.selected.min(self.sessions.len().saturating_sub(1));
            self.failed = Some(gone(agent));
            return Resumed::Refused;
        }
        if self.held_ids().contains(&id) {
            self.failed = Some(HELD.to_string());
            return Resumed::Refused;
        }
        let reservation = match memory_in(&self.memories, agent).map(|memory| memory.reserve(&id)) {
            Some(Ok(None)) => {
                self.failed = Some(HELD.to_string());
                return Resumed::Refused;
            }
            Some(Ok(Some(reservation))) => Some(reservation),
            Some(Err(error)) => {
                self.failed = Some(format!("{UNRESERVED}: {error}"));
                return Resumed::Refused;
            }
            None => None,
        };
        let command = agent.resume(&self.command_of(agent), &id);
        let hook_failure = self.install_codex_hook(agent);
        self.forget_codex_wait(agent, &id);
        let started_at = SystemTime::now();
        let entry = &mut self.sessions[self.selected];
        let transcript = match agent {
            Agent::ClaudeCode => self
                .transcripts
                .as_deref()
                .map(|projects| Transcript::new(projects, &id).since(started_at)),
            Agent::Codex => self.rollouts.as_deref().map(|sessions| {
                let followed = entry
                    .transcript
                    .as_ref()
                    .map_or(&[][..], Transcript::followed);
                Transcript::rollout(sessions, &entry.directory)
                    .since(started_at)
                    .carrying(followed)
                    .resuming(&id)
            }),
        };
        match Session::start(
            self.transport,
            Role::Agent,
            &command,
            &entry.directory,
            self.pane.height,
            self.pane.width,
        ) {
            Ok(session) => {
                self.started += 1;
                entry.id = self.started;
                entry.session = Some(session);
                entry.started_at = started_at;
                entry.used_at = started_at;
                entry.record = None;
                entry.exited_at = None;
                entry.exited_wall = None;
                entry.transcript = transcript;
                entry.seen = entry.directory.clone();
                entry.followed = false;
                entry.reservation = reservation;
                entry.on_editor = false;
                self.failed = None;
                self.pane_focused = true;
                Resumed::Started(hook_failure)
            }
            Err(error) => {
                self.failed = Some(refusal(command.first().map_or("", String::as_str), &error));
                Resumed::Refused
            }
        }
    }

    pub(super) fn remember_all(&mut self) {
        if !self.recalled {
            self.recall();
        }
        let held = if self.sessions.iter().any(Entry::ended) {
            self.held_ids()
        } else {
            HashSet::new()
        };
        for entry in &mut self.sessions {
            if entry.ended() {
                entry.why = if !entry.directory.is_dir() {
                    DIRECTORY_GONE
                } else if entry
                    .remembered
                    .as_ref()
                    .is_some_and(|id| held.contains(id))
                {
                    ELSEWHERE
                } else {
                    STOPPED
                };
            }
        }
        if self
            .sessions
            .get(self.selected)
            .is_some_and(|entry| entry.why != ELSEWHERE)
            && self.failed.as_deref() == Some(HELD)
        {
            self.failed = None;
        }
        let mut index = 0;
        while index < self.sessions.len() {
            index = self.keep(index) + 1;
        }
    }

    fn keep(&mut self, mut index: usize) -> usize {
        let Some(memory) = memory_in(&self.memories, self.sessions[index].agent) else {
            return index;
        };
        let Some(mut wanted) = wanted(&self.sessions[index], index) else {
            return index;
        };
        let entry = &self.sessions[index];
        if entry.reservation.is_none()
            && entry.remembered.as_deref() == Some(wanted.session_id.as_str())
            && !memory.reserved().contains(&wanted.session_id)
        {
            self.sessions[index].reservation = memory.reserve(&wanted.session_id).ok().flatten();
        }
        let entry = &self.sessions[index];
        if entry.kept.as_ref() == Some(&wanted) && memory.holds(&wanted.session_id) {
            return index;
        }
        let old = entry
            .remembered
            .clone()
            .filter(|old| *old != wanted.session_id);
        let mut carried = None;
        if entry.remembered.as_deref() != Some(wanted.session_id.as_str()) {
            let other = self
                .sessions
                .iter()
                .position(|other| other.remembered.as_deref() == Some(wanted.session_id.as_str()));
            if let Some(other) = other {
                if self.sessions[other].running() {
                    leave(memory, &mut self.sessions[index]);
                    return index;
                }
                carried = self.sessions.remove(other).given;
                if other < index {
                    index -= 1;
                }
                if other == self.selected {
                    self.selected = index;
                } else if other < self.selected {
                    self.selected -= 1;
                }
            }
        }
        if let Some(given) = carried.filter(|_| self.sessions[index].given.is_none()) {
            wanted.given_title = Some(given.clone());
            self.sessions[index].given = Some(given);
        }
        let reservation = (self.sessions[index].remembered.as_deref()
            != Some(wanted.session_id.as_str()))
        .then(|| memory.reserve(&wanted.session_id).ok().flatten());
        let replaces = self.sessions[index].agent == Agent::ClaudeCode;
        let kept = match &old {
            Some(old) if replaces => memory.replace(old, &wanted),
            _ => memory.keep(&wanted),
        };
        if kept.is_ok() {
            let entry = &mut self.sessions[index];
            entry.left.extend(old.filter(|_| !replaces));
            if let Some(reservation) = reservation {
                entry.reservation = reservation;
            }
            entry.remembered = Some(wanted.session_id.clone());
            entry.kept = Some(wanted);
        }
        index
    }

    pub(super) fn forget(&self, entry: &Entry) {
        self.forget_unless(entry, &self.held_ids());
    }

    pub(super) fn forget_unless(&self, entry: &Entry, held: &HashSet<String>) {
        let Some(memory) = memory_in(&self.memories, entry.agent) else {
            return;
        };
        for id in entry.remembered.iter().chain(&entry.left) {
            let shared = self
                .sessions
                .iter()
                .any(|other| other.remembered.as_ref() == Some(id));
            if !shared && !held.contains(id) {
                memory.forget(id);
            }
        }
    }

    pub(super) fn renamable(&mut self) -> bool {
        let held = self
            .sessions
            .get(self.selected)
            .filter(|entry| entry.ended())
            .and_then(|entry| entry.remembered.as_ref())
            .is_some_and(|id| self.held_ids().contains(id));
        if held {
            self.failed = Some(HELD.to_string());
        }
        !held
    }

    pub(super) fn has_process(&self) -> bool {
        self.sessions
            .get(self.selected)
            .is_some_and(|entry| entry.session.is_some())
    }

    pub(super) fn quit_note(&self, width: u16) -> Vec<Line<'static>> {
        if self.memories.is_empty() {
            return Vec::new();
        }
        text::wrap(COME_BACK, usize::from(width))
            .into_iter()
            .map(|line| Line::from(line).dim())
            .collect()
    }

    fn transcript_exists(&self, agent: Agent, id: &str) -> bool {
        match agent {
            Agent::ClaudeCode => self
                .transcripts
                .as_deref()
                .is_none_or(|projects| Transcript::exists(projects, id)),
            Agent::Codex => self
                .rollouts
                .as_deref()
                .is_none_or(|sessions| rollout::located(sessions, id).is_some()),
        }
    }

    pub(super) fn held_ids(&self) -> HashSet<String> {
        let mut held = self
            .registry
            .as_deref()
            .map(registry::open_ids)
            .unwrap_or_default();
        for (_, memory) in &self.memories {
            held.extend(memory.reserved());
        }
        held
    }
}

pub(super) fn memory_in(memories: &[(Agent, Memory)], agent: Agent) -> Option<&Memory> {
    memories
        .iter()
        .find(|(each, _)| *each == agent)
        .map(|(_, memory)| memory)
}

fn gone(agent: Agent) -> String {
    format!("{GONE} {} no longer has it.", agent.name())
}

fn leave(memory: &Memory, entry: &mut Entry) {
    entry.reservation = None;
    entry.kept = None;
    if let Some(old) = entry.remembered.take() {
        memory.forget(&old);
    }
}

fn wanted(entry: &Entry, position: usize) -> Option<Remembered> {
    entry.session.as_ref()?;
    entry.exited_at.is_none().then_some(())?;
    let transcript = entry.transcript.as_ref().filter(|found| found.is_found())?;
    Some(Remembered {
        session_id: transcript.session_id().to_string(),
        directory: entry.directory.clone(),
        title: transcript
            .facts()
            .title
            .clone()
            .unwrap_or_else(|| entry.name.clone()),
        given_title: entry.given.clone(),
        position,
    })
}
