use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::ffi::{OsStr, OsString};
use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use serde_json::{Map, Value};

use crate::agent::{Agent, claude};
use crate::registry::{Record, Status};
use crate::rollout;

const TAIL: u64 = 1024 * 1024;
const SEARCH_EVERY: Duration = Duration::from_secs(5);
const META: u64 = 64 * 1024;
const CLOCK_SLACK: Duration = Duration::from_secs(2);
const SHOWN: usize = 4096;
const TASK_FILES: usize = 256;
const WRITING: Duration = Duration::from_secs(2);

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Facts {
    pub title: Option<String>,
    pub prompt: Option<String>,
    pub branch: Option<String>,
    pub directory: Option<PathBuf>,
    pub pull_request: Option<u64>,
    pub subagents: usize,
    pub tasks: Option<Tasks>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tasks {
    pub done: usize,
    pub total: usize,
}

pub struct Transcript {
    agent: Agent,
    projects: PathBuf,
    session_id: String,
    path: Option<PathBuf>,
    searched_at: Option<Instant>,
    offset: u64,
    partial: Vec<u8>,
    skipping: bool,
    facts: Facts,
    since: SystemTime,
    done: HashSet<OsString>,
    list: Option<List>,
    writing: Duration,
    directory: PathBuf,
    skipped: Vec<PathBuf>,
    rejected: rollout::Rejected,
    born: Option<SystemTime>,
    alone: bool,
    turn: Option<(Status, SystemTime)>,
    moved_on: Option<SystemTime>,
    settled: u64,
    resumed: bool,
    followed: Vec<PathBuf>,
    found_one: bool,
    removed: Vec<PathBuf>,
}

#[derive(Default)]
struct List {
    seen: BTreeMap<u64, bool>,
    done: BTreeSet<u64>,
    largest: Option<u64>,
}

impl List {
    fn replaced_by(&self, present: &BTreeMap<u64, bool>) -> bool {
        let Some(&first) = present.keys().next() else {
            return false;
        };
        self.largest.is_none_or(|largest| first > largest)
    }
}

enum Listing {
    Missing,
    Partial,
    Whole(BTreeMap<u64, bool>, Option<u64>),
}

impl Transcript {
    pub fn new(projects: &Path, session_id: &str) -> Transcript {
        Transcript {
            agent: Agent::ClaudeCode,
            projects: projects.to_path_buf(),
            session_id: session_id.to_string(),
            path: None,
            searched_at: None,
            offset: 0,
            partial: Vec::new(),
            skipping: false,
            facts: Facts::default(),
            since: SystemTime::UNIX_EPOCH,
            done: HashSet::new(),
            list: None,
            writing: WRITING,
            directory: PathBuf::new(),
            skipped: Vec::new(),
            rejected: rollout::Rejected::default(),
            born: None,
            alone: true,
            turn: None,
            moved_on: None,
            settled: 0,
            resumed: false,
            followed: Vec::new(),
            found_one: false,
            removed: Vec::new(),
        }
    }

    pub fn rollout(sessions: &Path, directory: &Path) -> Transcript {
        Transcript {
            agent: Agent::Codex,
            directory: directory.to_path_buf(),
            ..Transcript::new(sessions, "")
        }
    }

    pub fn resuming(mut self, session_id: &str) -> Transcript {
        self.session_id = session_id.to_string();
        self.resumed = true;
        self.locate_resumed();
        self
    }

    fn locate_resumed(&mut self) -> bool {
        if self
            .searched_at
            .is_some_and(|at| at.elapsed() < SEARCH_EVERY)
        {
            return false;
        }
        self.searched_at = Some(Instant::now());
        let Some(path) = rollout::located(&self.projects, &self.session_id) else {
            return false;
        };
        if self.resumed {
            self.settled = fs::metadata(&path).map_or(0, |meta| meta.len());
            self.resumed = false;
        }
        self.take(path);
        true
    }

    pub fn carrying(mut self, followed: &[PathBuf]) -> Transcript {
        self.followed = followed.to_vec();
        self
    }

    fn take(&mut self, path: PathBuf) {
        if !self.followed.contains(&path) {
            self.followed.push(path.clone());
        }
        self.path = Some(path);
        self.found_one = true;
    }

    pub fn followed(&self) -> &[PathBuf] {
        &self.followed
    }

    pub fn skip(&mut self, followed: Vec<PathBuf>) {
        self.skipped = followed;
    }

    pub fn skip_removed(&mut self, removed: Vec<PathBuf>) {
        self.removed = removed;
    }

    pub fn alone(&mut self, alone: bool) {
        self.alone = alone;
    }

    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    pub fn record(&self) -> Option<Record> {
        self.path.as_ref()?;
        if self.agent != Agent::Codex {
            return None;
        }
        Some(Record {
            status: self.turn.map_or(Status::Idle, |(status, _)| status),
            waiting_for: None,
            status_since: self.turn.map(|(_, since)| since),
            session_id: None,
            cwd: None,
        })
    }

    pub fn since(mut self, started: SystemTime) -> Transcript {
        self.since = started;
        self
    }

    pub fn with_writing(mut self, window: Duration) -> Transcript {
        self.writing = window;
        self
    }

    pub fn session_id(&self) -> &str {
        &self.session_id
    }

    pub fn moved_on(&self) -> Option<SystemTime> {
        self.moved_on
    }

    pub fn existing(projects: &Path) -> Option<HashSet<String>> {
        let folders = fs::read_dir(projects).ok()?;
        let ids = folders
            .flatten()
            .filter_map(|folder| fs::read_dir(folder.path()).ok())
            .flat_map(|files| files.flatten())
            .filter_map(|file| {
                let name = file.file_name();
                let id = claude::transcript_id(name.to_str()?)?;
                (plain(id) && file.path().is_file()).then(|| id.to_string())
            })
            .collect();
        Some(ids)
    }

    pub fn located(projects: &Path, session_id: &str) -> Option<PathBuf> {
        Transcript::new(projects, session_id).found()
    }

    pub fn exists(projects: &Path, session_id: &str) -> bool {
        Transcript::new(projects, session_id).found().is_some()
    }

    pub fn is_found(&self) -> bool {
        self.path.is_some()
    }

    pub fn facts(&self) -> &Facts {
        &self.facts
    }

    pub fn read_now(&mut self) {
        self.searched_at = None;
        self.read();
    }

    pub fn read(&mut self) {
        self.read_tasks();
        let Some(path) = self.found() else {
            return;
        };
        self.read_lines(&path);
        if let Some(folder) = self.agent.subagents(&path) {
            self.facts.subagents = self.running(&folder);
        }
    }

    fn read_lines(&mut self, path: &Path) {
        let Ok(mut file) = File::open(path) else {
            self.lost();
            return;
        };
        let Ok(length) = file.metadata().map(|meta| meta.len()) else {
            return;
        };
        if length < self.offset {
            self.offset = 0;
            self.settled = 0;
            self.partial.clear();
            self.skipping = false;
            self.forget_rollout();
        }
        let fresh = self.offset == 0;
        let start = if length - self.offset > TAIL {
            length - TAIL
        } else {
            self.offset
        };
        if start != self.offset || (fresh && start > 0) {
            self.partial.clear();
            self.skipping = start > 0;
        }
        let mut bytes = Vec::new();
        if file.seek(SeekFrom::Start(start)).is_err()
            || file.take(length - start).read_to_end(&mut bytes).is_err()
        {
            return;
        }
        if self.agent == Agent::Codex && fresh && start > 0 {
            rollout::head(path, TAIL, &mut self.facts);
        }
        self.offset = start + bytes.len() as u64;
        self.take_lines(&bytes, start);
    }

    fn lost(&mut self) {
        self.path = None;
        self.settled = 0;
        self.searched_at = None;
        self.offset = 0;
        self.partial.clear();
        self.skipping = false;
        self.forget_rollout();
    }

    fn follow_rollout(&mut self) {
        if self.path.is_none() && !self.session_id.is_empty() {
            let lost = self.found_one;
            if self.locate_resumed() || lost {
                return;
            }
        }
        let search = rollout::Search {
            sessions: &self.projects,
            directory: &self.directory,
            skipped: &self.skipped,
            removed: &self.removed,
        };
        let since = self.born.unwrap_or(self.since);
        let scan = self.alone
            && self
                .searched_at
                .is_none_or(|at| at.elapsed() >= SEARCH_EVERY);
        let written = |after: Option<SystemTime>,
                       rejected: &mut rollout::Rejected,
                       taken: &dyn Fn(&rollout::Found) -> bool| {
            after
                .filter(|_| scan)
                .and_then(|after| search.written(after, rejected, taken))
        };
        let found = match &self.path {
            None => search
                .first(since, &mut self.rejected)
                .or_else(|| written(Some(since), &mut self.rejected, &|_| true)),
            Some(path) if self.alone => {
                let last = fs::metadata(path).and_then(|meta| meta.modified()).ok();
                let last = last.map(|last| last.max(self.since));
                let followed = &self.followed;
                search.newer(since, &mut self.rejected).or_else(|| {
                    let before = rollout::born_at(path);
                    let taken = |found: &rollout::Found| {
                        found.path != *path
                            && (followed.contains(&found.path)
                                || before.is_some_and(|before| found.born < before))
                    };
                    written(last, &mut self.rejected, &taken)
                })
            }
            Some(_) => None,
        };
        if scan {
            self.searched_at = Some(Instant::now());
        }
        let Some(found) = found else {
            return;
        };
        if self.path.is_some() {
            self.lost();
        }
        self.take(found.path);
        self.born = Some(since.max(found.born));
        self.session_id = found.id.unwrap_or_default();
        self.resumed = false;
    }

    fn forget_rollout(&mut self) {
        if self.agent == Agent::Codex {
            self.facts = Facts::default();
            self.turn = None;
            self.moved_on = None;
        }
    }

    fn found(&mut self) -> Option<PathBuf> {
        if self.agent == Agent::Codex {
            self.follow_rollout();
            return self.path.clone();
        }
        if let Some(path) = &self.path {
            return Some(path.clone());
        }
        if self
            .searched_at
            .is_some_and(|at| at.elapsed() < SEARCH_EVERY)
        {
            return None;
        }
        self.searched_at = Some(Instant::now());
        if !plain(&self.session_id) {
            return None;
        }
        let name = claude::transcript_file(&self.session_id);
        self.path = fs::read_dir(&self.projects)
            .ok()?
            .flatten()
            .map(|folder| folder.path().join(&name))
            .find(|path| path.is_file());
        self.path.clone()
    }

    fn read_tasks(&mut self) {
        let folder = (self.agent == Agent::ClaudeCode && plain(&self.session_id))
            .then(|| claude::tasks(&self.projects, &self.session_id))
            .flatten();
        let listing = match folder {
            Some(folder) => listing(&folder, self.writing),
            None => Listing::Missing,
        };
        let (present, largest) = match listing {
            Listing::Missing => {
                self.list = None;
                self.facts.tasks = None;
                return;
            }
            Listing::Partial => return,
            Listing::Whole(present, largest) => (present, largest),
        };
        let list = self.list.get_or_insert_with(List::default);
        if list.replaced_by(&present) {
            *list = List::default();
        }
        list.largest = list.largest.max(largest);
        let emptied = present.is_empty();
        for (id, completed) in &list.seen {
            if !present.contains_key(id) && (*completed || emptied) {
                list.done.insert(*id);
            }
        }
        list.seen = present;
        let completed = list.seen.values().filter(|completed| **completed).count();
        let total = list.seen.len() + list.done.len();
        self.facts.tasks = (total > 0).then_some(Tasks {
            done: completed + list.done.len(),
            total,
        });
    }

    fn running(&mut self, folder: &Path) -> usize {
        let Ok(entries) = fs::read_dir(folder) else {
            return 0;
        };
        let mut count = 0;
        for entry in entries.flatten() {
            let name = entry.file_name();
            if self.done.contains(&name) || !name.to_string_lossy().ends_with(".meta.json") {
                continue;
            }
            match meta(&entry.path(), self.since) {
                Meta::Running => count += 1,
                Meta::Done => {
                    self.done.insert(name);
                }
                Meta::Unread => {}
            }
        }
        count
    }

    fn take_lines(&mut self, bytes: &[u8], start: u64) {
        let mut rest = bytes;
        while let Some(end) = rest.iter().position(|byte| *byte == b'\n') {
            let (line, after) = rest.split_at(end);
            rest = &after[1..];
            let ends_at = start + (bytes.len() - rest.len()) as u64;
            if self.skipping {
                self.skipping = false;
                self.partial.clear();
                continue;
            }
            self.partial.extend_from_slice(line);
            let whole = std::mem::take(&mut self.partial);
            if whole.len() as u64 > TAIL {
                continue;
            }
            if let Ok(Value::Object(fields)) = serde_json::from_slice(&whole) {
                self.learn(&fields, ends_at);
            }
        }
        if self.skipping {
            return;
        }
        self.partial.extend_from_slice(rest);
        if self.partial.len() as u64 > TAIL {
            self.partial.clear();
            self.skipping = true;
        }
    }

    fn learn(&mut self, fields: &Map<String, Value>, ends_at: u64) {
        if self.agent == Agent::Codex {
            if ends_at > self.settled
                && let Some(at) = rollout::moved_on(fields)
            {
                self.moved_on = self.moved_on.max(Some(at));
            }
            if let Some(status) = rollout::learn(&mut self.facts, fields)
                && ends_at > self.settled
                && self.turn.is_none_or(|(was, _)| was != status)
            {
                self.turn = Some((status, SystemTime::now()));
            }
            return;
        }
        let text = |key: &str| {
            fields
                .get(key)
                .and_then(Value::as_str)
                .filter(|value| !value.trim().is_empty())
        };
        if let Some(branch) = text("gitBranch") {
            self.facts.branch = Some(shown(branch));
        }
        if let Some(directory) = text("cwd") {
            self.facts.directory = Some(PathBuf::from(directory));
        }
        if let Some(agent) = ended_agent(fields) {
            self.done.insert(format!("agent-{agent}.meta.json").into());
        }
        match fields.get("type").and_then(Value::as_str) {
            Some("ai-title") => {
                if let Some(title) = text("aiTitle") {
                    self.facts.title = Some(shown(title));
                }
            }
            Some("last-prompt") => {
                if let Some(prompt) = text("lastPrompt") {
                    self.facts.prompt = Some(shown(prompt));
                }
            }
            Some("pr-link") => {
                if let Some(number) = fields.get("prNumber").and_then(Value::as_u64) {
                    self.facts.pull_request = Some(number);
                }
            }
            _ => {}
        }
    }
}

pub fn new_session_id() -> io::Result<String> {
    let mut bytes = [0u8; 16];
    File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    bytes[6] = bytes[6] & 0x0f | 0x40;
    bytes[8] = bytes[8] & 0x3f | 0x80;
    let hex: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    Ok(format!(
        "{}-{}-{}-{}-{}",
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..]
    ))
}

fn plain(id: &str) -> bool {
    !id.is_empty()
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

pub(crate) fn shown(text: &str) -> String {
    let mut end = text.len().min(SHOWN);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    text[..end].to_string()
}

fn listing(folder: &Path, writing: Duration) -> Listing {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Listing::Missing,
        Err(_) => return Listing::Partial,
    };
    let mut files = BTreeMap::new();
    let mut largest = None;
    for entry in entries {
        let Ok(entry) = entry else {
            return Listing::Partial;
        };
        let Some(id) = task_id(&entry.file_name()) else {
            continue;
        };
        match entry.file_type() {
            Ok(kind) if kind.is_file() => {
                largest = largest.max(Some(id));
                files.insert(id, entry.path());
                if files.len() > TASK_FILES {
                    files.pop_last();
                }
            }
            Ok(_) => {}
            Err(_) => return Listing::Partial,
        }
    }
    let mut present = BTreeMap::new();
    for (id, path) in files {
        let completed = match task_completed(&path) {
            Err(_) => return Listing::Partial,
            Ok(Some(completed)) => completed,
            Ok(None) if being_written(&path, writing) => return Listing::Partial,
            Ok(None) => false,
        };
        present.insert(id, completed);
    }
    Listing::Whole(present, largest)
}

fn task_id(name: &OsStr) -> Option<u64> {
    let digits = name.to_str()?.strip_suffix(".json")?;
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

fn being_written(path: &Path, writing: Duration) -> bool {
    let Ok(modified) = fs::metadata(path).and_then(|meta| meta.modified()) else {
        return true;
    };
    let now = SystemTime::now();
    let age = now
        .duration_since(modified)
        .or_else(|_| modified.duration_since(now))
        .unwrap_or_default();
    age < writing
}

fn task_completed(path: &Path) -> io::Result<Option<bool>> {
    let mut bytes = Vec::new();
    File::open(path)?.take(META).read_to_end(&mut bytes)?;
    Ok(match serde_json::from_slice(&bytes) {
        Ok(Value::Object(fields)) => {
            Some(fields.get("status").and_then(Value::as_str) == Some("completed"))
        }
        _ => None,
    })
}

fn ended_agent(fields: &Map<String, Value>) -> Option<&str> {
    let result = fields.get("toolUseResult")?.as_object()?;
    let ended = matches!(
        result.get("status").and_then(Value::as_str),
        Some("forked" | "completed")
    );
    if !ended || result.get("background") == Some(&Value::Bool(true)) {
        return None;
    }
    result.get("agentId")?.as_str()
}

enum Meta {
    Running,
    Done,
    Unread,
}

fn meta(path: &Path, since: SystemTime) -> Meta {
    let Ok(file) = File::open(path) else {
        return Meta::Unread;
    };
    let modified = file.metadata().and_then(|meta| meta.modified());
    if modified.is_ok_and(|modified| modified + CLOCK_SLACK < since) {
        return Meta::Done;
    }
    let mut bytes = Vec::new();
    if file.take(META).read_to_end(&mut bytes).is_err() {
        return Meta::Unread;
    }
    match serde_json::from_slice(&bytes) {
        Ok(Value::Object(fields)) if fields.get("finished") == Some(&Value::Bool(true)) => {
            Meta::Done
        }
        Ok(Value::Object(_)) => Meta::Running,
        _ => Meta::Unread,
    }
}
