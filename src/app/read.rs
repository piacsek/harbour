use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Instant, SystemTime};

use super::{App, Entry, READ_EVERY, hook, split, user_home};
use crate::agent::Agent;
use crate::registry;
use crate::repo;
use crate::transcript::Transcript;

impl App {
    pub(super) fn read_files(&mut self) {
        self.hear_codex_version();
        if self.read_at.is_some_and(|at| at.elapsed() < READ_EVERY) {
            return;
        }
        self.read_at = Some(Instant::now());
        let mut folders = self.folders();
        for at in self.by_start() {
            read_entry(&mut self.sessions[at], &mut folders, Reading::Timed);
        }
        self.regroup();
        self.remember_all();
    }

    pub(super) fn settle_exited(&mut self) {
        let mut settling = Vec::new();
        let mut folders = self.folders();
        for at in self.by_start() {
            let entry = &mut self.sessions[at];
            let exited = entry.exited_at.is_none()
                && entry
                    .session
                    .as_mut()
                    .is_some_and(|session| session.exit().is_some());
            if exited {
                read_entry(entry, &mut folders, Reading::Last);
                settling.push(entry.id);
            }
        }
        if settling.is_empty() {
            return;
        }
        self.remember_all();
        for entry in &mut self.sessions {
            if entry.session.is_some() && settling.contains(&entry.id) {
                entry.exited_at = Some(Instant::now());
                entry.exited_wall = Some(SystemTime::now());
                entry.reservation = None;
            }
        }
        let succeeded = self
            .sessions
            .get_mut(self.selected)
            .filter(|entry| settling.contains(&entry.id))
            .and_then(|entry| entry.session.as_mut()?.exit())
            .is_some_and(|status| status.success());
        if succeeded {
            self.leave_ended();
        }
    }

    pub(super) fn settle_focus(&mut self, width: u16) {
        if split::shows_both(width) {
            self.leave_ended();
        }
    }

    pub(super) fn leave_ended(&mut self) {
        self.pane_focused &= self
            .sessions
            .get(self.selected)
            .is_none_or(|entry| !entry.ended() || entry.showing_editor().is_some());
    }

    pub(super) fn settle_all(&mut self) {
        let mut folders = self.folders();
        for at in self.by_start() {
            let entry = &mut self.sessions[at];
            if entry.exited_at.is_none() {
                read_entry(entry, &mut folders, Reading::Last);
            }
        }
        self.regroup();
        self.remember_all();
    }
}

pub(super) struct Folders {
    registry: Option<PathBuf>,
    transcripts: Option<PathBuf>,
    rollouts: Option<PathBuf>,
    followed: Vec<PathBuf>,
    codex_directories: Vec<PathBuf>,
    codex_statuses: Option<PathBuf>,
    codex_clock: Rc<dyn Fn() -> SystemTime>,
}

impl App {
    pub(super) fn folders(&self) -> Folders {
        Folders {
            registry: self.registry.clone(),
            transcripts: self.transcripts.clone(),
            rollouts: self.rollouts.clone(),
            followed: self
                .sessions
                .iter()
                .flat_map(rollouts_of)
                .chain(&self.left_rollouts)
                .cloned()
                .collect(),
            codex_directories: self
                .sessions
                .iter()
                .filter(|entry| entry.agent == Agent::Codex && entry.session.is_some())
                .filter(|entry| entry.exited_at.is_none())
                .map(|entry| entry.directory.clone())
                .collect(),
            codex_statuses: self.codex_statuses(),
            codex_clock: Rc::clone(&self.codex_clock),
        }
    }

    fn by_start(&self) -> Vec<usize> {
        let mut order: Vec<usize> = (0..self.sessions.len()).collect();
        order.sort_by_key(|at| self.sessions[*at].started_at);
        order
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Reading {
    Timed,
    Now,
    Last,
}

pub(super) fn read_entry(entry: &mut Entry, folders: &mut Folders, reading: Reading) {
    let Some(session) = entry.session.as_mut() else {
        return;
    };
    if reading != Reading::Last && session.exit().is_some() {
        return;
    }
    if entry.agent == Agent::Codex {
        read_rollout(entry, folders, reading);
        return;
    }
    let last = entry.record.take();
    let pid = session.pid();
    let registry = folders.registry.as_deref();
    let transcripts = folders.transcripts.as_deref();
    entry.record = registry.and_then(|dir| registry::read(dir, pid?, entry.started_at, last));
    follow(entry, reading);
    let id = entry
        .record
        .as_ref()
        .and_then(|record| record.session_id.clone());
    if let (Some(id), Some(projects)) = (id, transcripts)
        && entry
            .transcript
            .as_ref()
            .is_none_or(|transcript| transcript.session_id() != id)
    {
        entry.transcript = Some(Transcript::new(projects, &id).since(entry.started_at));
        follow(entry, reading);
    }
    let cwd = entry.record.as_ref().and_then(|record| record.cwd.clone());
    if let Some(cwd) = cwd
        && !entry.followed
    {
        entry.seen = cwd;
    }
    entry.place = repo::place(&entry.seen, user_home().as_deref());
}

fn read_rollout(entry: &mut Entry, folders: &mut Folders, reading: Reading) {
    if entry.transcript.is_none()
        && let Some(sessions) = &folders.rollouts
    {
        entry.transcript =
            Some(Transcript::rollout(sessions, &entry.directory).since(entry.started_at));
    }
    let own = rollouts_of(entry).to_vec();
    if let Some(transcript) = &mut entry.transcript {
        let others = folders.followed.iter().filter(|path| !own.contains(path));
        transcript.skip(others.cloned().collect());
        let sharing = folders
            .codex_directories
            .iter()
            .filter(|directory| **directory == entry.directory)
            .count();
        transcript.alone(sharing <= 1);
        if let (Some(card), Some(statuses)) = (&entry.card, &folders.codex_statuses) {
            hook::heard(transcript, card, statuses);
        }
    }
    follow(entry, reading);
    entry.record = entry.transcript.as_ref().and_then(Transcript::record);
    if let (Some(record), Some(transcript), Some(statuses)) = (
        entry.record.as_mut(),
        entry.transcript.as_ref(),
        folders.codex_statuses.as_ref(),
    ) {
        hook::waited(record, transcript, statuses, &*folders.codex_clock);
    }
    if let Some(session) = &entry.session {
        let record = entry.record.as_ref();
        let waiting = record.is_some_and(|r| r.status == registry::Status::Waiting);
        if (waiting || record.is_none_or(|r| r.status_since.is_none()))
            && codex_working(&session.text())
        {
            let turn = entry
                .transcript
                .as_ref()
                .and_then(Transcript::record)
                .filter(|r| r.status == registry::Status::Busy && r.status_since.is_some());
            entry.record = Some(turn.unwrap_or(registry::Record {
                status: registry::Status::Busy,
                waiting_for: None,
                status_since: None,
                session_id: None,
                cwd: None,
            }));
        }
    }
    folders.followed.extend(rollouts_of(entry).iter().cloned());
    entry.place = repo::place(&entry.seen, user_home().as_deref());
}

fn codex_working(screen: &str) -> bool {
    let mut rows = screen
        .lines()
        .rev()
        .map(str::trim)
        .filter(|row| !row.is_empty() && !row.chars().all(|c| c == '─'));
    if !rows.any(|row| row.starts_with('›')) {
        return false;
    }
    let mut status = rows.next();
    if status.is_some_and(|row| row.starts_with("└ Tip:") || row.starts_with("Tip:")) {
        status = rows.next();
    }
    if status.is_some_and(|row| row.starts_with("└ ")) {
        status = rows.next();
    }
    let Some(line) = status.and_then(|row| row.strip_suffix(" • esc to interrupt)")) else {
        return false;
    };
    let active = |label| {
        line.split_once(label).is_some_and(|(spinner, elapsed)| {
            spinner.trim().chars().count() <= 1
                && elapsed.starts_with(|c: char| c.is_ascii_digit())
                && elapsed.ends_with('s')
        })
    };
    active("Reviewing approval request (") || active("Working (")
}

fn rollouts_of(entry: &Entry) -> &[PathBuf] {
    match &entry.transcript {
        Some(transcript) if entry.agent == Agent::Codex => transcript.followed(),
        _ => &[],
    }
}

impl App {
    pub(super) fn keep_rollouts_of(&mut self, removed: &Entry) {
        self.left_rollouts
            .extend(rollouts_of(removed).iter().cloned());
    }
}

fn follow(entry: &mut Entry, reading: Reading) {
    let Some(transcript) = &mut entry.transcript else {
        return;
    };
    if reading != Reading::Timed {
        transcript.read_now();
    } else {
        transcript.read();
    }
    if let Some(directory) = transcript.facts().directory.clone() {
        entry.seen = directory;
        entry.followed = true;
    }
}
