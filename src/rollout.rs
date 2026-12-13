use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use serde_json::{Map, Value};

use crate::registry::Status;
use crate::transcript::{Facts, Tool, called, shown};

const DAYS: usize = 2;
const FILE_CLOCK: Duration = Duration::from_millis(50);
const FIRST_LINE: u64 = 256 * 1024;

#[derive(Default)]
pub(crate) struct Rejected {
    never: HashSet<PathBuf>,
    unfinished: HashMap<PathBuf, (u64, Option<SystemTime>)>,
}

pub(crate) struct Found {
    pub(crate) path: PathBuf,
    pub(crate) born: SystemTime,
    pub(crate) id: Option<String>,
}

pub(crate) struct Search<'a> {
    pub(crate) sessions: &'a Path,
    pub(crate) directory: &'a Path,
    pub(crate) skipped: &'a [PathBuf],
}

impl Search<'_> {
    pub(crate) fn first(&self, since: SystemTime, rejected: &mut Rejected) -> Option<Found> {
        let found = self.fresh(rejected, |born| born + FILE_CLOCK >= since);
        found.into_iter().min_by_key(|found| found.born)
    }

    pub(crate) fn newer(&self, than: SystemTime, rejected: &mut Rejected) -> Option<Found> {
        let found = self.fresh(rejected, |born| born > than);
        found.into_iter().max_by_key(|found| found.born)
    }

    fn fresh(&self, rejected: &mut Rejected, fresh: impl Fn(SystemTime) -> bool) -> Vec<Found> {
        let wanted =
            fs::canonicalize(self.directory).unwrap_or_else(|_| self.directory.to_path_buf());
        let mut found = Vec::new();
        for entry in days(self.sessions)
            .iter()
            .filter_map(|day| fs::read_dir(day).ok())
            .flat_map(|entries| entries.flatten())
        {
            let path = entry.path();
            let named = entry
                .file_name()
                .to_str()
                .is_some_and(|name| name.starts_with("rollout-") && name.ends_with(".jsonl"));
            if !named || rejected.never.contains(&path) || self.skipped.contains(&path) {
                continue;
            }
            let Some(meta) = entry.metadata().ok().filter(fs::Metadata::is_file) else {
                continue;
            };
            let created = meta.created().ok();
            if created.is_some_and(|created| !fresh(created)) {
                continue;
            }
            let stamp = (meta.len(), meta.modified().ok());
            if rejected.unfinished.get(&path) == Some(&stamp) {
                continue;
            }
            match first_line(&path) {
                Line::Unfinished => {
                    rejected.unfinished.insert(path, stamp);
                }
                Line::Whole(line) => match born(created, &line) {
                    Some(born) if opens_in(&line, &wanted) => {
                        if fresh(born) {
                            let id = line
                                .get("payload")
                                .and_then(|payload| text(payload.get("id")))
                                .map(str::to_string);
                            found.push(Found { path, born, id });
                        }
                    }
                    _ => {
                        rejected.never.insert(path);
                    }
                },
            }
        }
        found
    }
}

pub fn located(sessions: &Path, id: &str) -> Option<PathBuf> {
    rollouts(sessions)?
        .find(|(_, named)| named == id)
        .map(|(path, _)| path)
}

pub fn existing(sessions: &Path) -> Option<HashSet<String>> {
    Some(rollouts(sessions)?.map(|(_, id)| id).collect())
}

fn rollouts(sessions: &Path) -> Option<impl Iterator<Item = (PathBuf, String)>> {
    fs::read_dir(sessions).ok()?;
    let files = newest(sessions)
        .into_iter()
        .flat_map(|year| newest(&year))
        .flat_map(|month| newest(&month))
        .filter_map(|day| fs::read_dir(day).ok())
        .flat_map(|entries| entries.flatten())
        .filter_map(|entry| {
            let id = id_of(entry.file_name().to_str()?)?.to_string();
            Some((entry.path(), id))
        });
    Some(files)
}

fn id_of(name: &str) -> Option<&str> {
    let stem = name.strip_prefix("rollout-")?.strip_suffix(".jsonl")?;
    let id = stem.get(stem.len().checked_sub(36)?..)?;
    let shaped = id.split('-').map(str::len).eq([8, 4, 4, 4, 12])
        && id
            .bytes()
            .all(|byte| byte == b'-' || byte.is_ascii_hexdigit());
    shaped.then_some(id)
}

pub(crate) fn head(path: &Path, limit: u64, facts: &mut Facts) {
    let Ok(file) = File::open(path) else {
        return;
    };
    let mut head = Facts::default();
    for line in BufReader::new(file.take(limit))
        .split(b'\n')
        .map_while(Result::ok)
    {
        if let Ok(Value::Object(fields)) = serde_json::from_slice(&line) {
            learn(&mut head, &fields);
        }
    }
    facts.title = facts.title.take().or(head.title);
    facts.branch = facts.branch.take().or(head.branch);
    facts.directory = facts.directory.take().or(head.directory);
}

pub fn born(created: Option<SystemTime>, first_line: &Value) -> Option<SystemTime> {
    created.or_else(|| {
        let stamp = first_line.get("payload")?.get("timestamp")?.as_str()?;
        utc(stamp)
    })
}

pub(crate) fn moved_on(fields: &Map<String, Value>) -> Option<SystemTime> {
    let kind = fields.get("payload")?.get("type")?.as_str()?;
    let moved = match fields.get("type")?.as_str()? {
        "response_item" => matches!(
            kind,
            "function_call_output" | "custom_tool_call_output" | "mcp_tool_call_output"
        ),
        "event_msg" => matches!(kind, "task_complete" | "turn_aborted"),
        _ => false,
    };
    moved.then(|| {
        fields
            .get("timestamp")
            .and_then(Value::as_str)
            .and_then(utc)
            .unwrap_or_else(SystemTime::now)
    })
}

pub(crate) fn learn(facts: &mut Facts, fields: &Map<String, Value>) -> Option<Status> {
    let payload = fields.get("payload")?.as_object()?;
    match fields.get("type").and_then(Value::as_str)? {
        "session_meta" => {
            if let Some(branch) = text(payload.get("git").and_then(|git| git.get("branch"))) {
                facts.branch = Some(shown(branch));
            }
            if let Some(cwd) = text(payload.get("cwd")) {
                facts.directory = Some(PathBuf::from(cwd));
            }
            None
        }
        "turn_context" => {
            if let Some(cwd) = text(payload.get("cwd")) {
                facts.directory = Some(PathBuf::from(cwd));
            }
            None
        }
        "response_item" => {
            if let Some(tool) = tool(payload) {
                facts.tool = Some(tool);
            }
            None
        }
        "event_msg" => match payload.get("type").and_then(Value::as_str)? {
            "task_started" => Some(Status::Busy),
            "task_complete" | "turn_aborted" => Some(Status::Idle),
            "item_completed" => {
                if let Some(message) = user_message(payload.get("item")?) {
                    facts.title.get_or_insert_with(|| shown(&message));
                    facts.prompt = Some(shown(&message));
                }
                None
            }
            _ => None,
        },
        _ => None,
    }
}

fn tool(payload: &Map<String, Value>) -> Option<Tool> {
    let name = text(payload.get("name"))?;
    match payload.get("type")?.as_str()? {
        "function_call" => {
            let arguments = payload
                .get("arguments")
                .and_then(Value::as_str)
                .and_then(|arguments| serde_json::from_str::<Value>(arguments).ok());
            Some(called(
                name,
                arguments.as_ref().and_then(command).as_deref(),
                false,
            ))
        }
        "custom_tool_call" => {
            let input = payload
                .get("input")
                .and_then(Value::as_str)
                .unwrap_or_default();
            Some(match name {
                "exec" => scripted(input),
                "apply_patch" => called(name, patched(input), true),
                _ => called(name, None, false),
            })
        }
        _ => None,
    }
}

fn command(arguments: &Value) -> Option<String> {
    match arguments.get("cmd").or_else(|| arguments.get("command"))? {
        Value::String(line) => Some(line.clone()),
        Value::Array(words) => words
            .iter()
            .map(Value::as_str)
            .collect::<Option<Vec<_>>>()
            .map(|words| words.join(" ")),
        _ => None,
    }
}

fn scripted(script: &str) -> Tool {
    let Some((_, after)) = script.split_once("tools.") else {
        return called("exec", None, false);
    };
    let name: String = after
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect();
    if name.is_empty() {
        return called("exec", None, false);
    }
    let command = after[name.len()..]
        .strip_prefix("({cmd:")
        .filter(|_| name == "exec_command")
        .and_then(|rest| {
            serde_json::Deserializer::from_str(rest)
                .into_iter::<String>()
                .next()?
                .ok()
        });
    called(&name, command.as_deref(), false)
}

fn patched(patch: &str) -> Option<&str> {
    patch.lines().find_map(|line| {
        ["*** Add File: ", "*** Update File: ", "*** Delete File: "]
            .iter()
            .find_map(|start| line.strip_prefix(start))
    })
}

fn user_message(item: &Value) -> Option<String> {
    if item.get("type").and_then(Value::as_str) != Some("UserMessage") {
        return None;
    }
    let parts: Vec<&str> = item
        .get("content")?
        .as_array()?
        .iter()
        .filter(|part| part.get("type").and_then(Value::as_str) == Some("text"))
        .filter_map(|part| part.get("text").and_then(Value::as_str))
        .collect();
    let message = parts.join(" ");
    (!message.trim().is_empty()).then_some(message)
}

enum Line {
    Unfinished,
    Whole(Value),
}

fn first_line(path: &Path) -> Line {
    let Ok(file) = File::open(path) else {
        return Line::Unfinished;
    };
    let mut line = Vec::new();
    let read = BufReader::new(file.take(FIRST_LINE)).read_until(b'\n', &mut line);
    if read.is_err() || (line.last() != Some(&b'\n') && (line.len() as u64) < FIRST_LINE) {
        return Line::Unfinished;
    }
    Line::Whole(serde_json::from_slice(&line).unwrap_or(Value::Null))
}

fn opens_in(line: &Value, wanted: &Path) -> bool {
    let cwd = line
        .get("payload")
        .and_then(|payload| payload.get("cwd"))
        .and_then(Value::as_str)
        .map(PathBuf::from);
    interactive(line) && cwd.is_some_and(|cwd| fs::canonicalize(&cwd).unwrap_or(cwd) == wanted)
}

fn interactive(line: &Value) -> bool {
    from(line, &["cli"])
        || (from(line, &["vscode"]) && line["payload"]["originator"].as_str() == Some("codex-tui"))
}

fn from(line: &Value, sources: &[&str]) -> bool {
    let Some(payload) = line.get("payload").and_then(Value::as_object) else {
        return false;
    };
    let typed = match payload.get("source") {
        None => true,
        Some(source) => source
            .as_str()
            .is_some_and(|source| sources.contains(&source)),
    };
    line.get("type").and_then(Value::as_str) == Some("session_meta") && typed
}

#[derive(Default)]
pub(crate) struct Named {
    wanted: Option<String>,
    refused: Option<String>,
    looked_at: Option<Instant>,
    pub(crate) accepted: bool,
}

impl Named {
    pub(crate) fn heard(&mut self, id: &str, followed: &str) {
        if id == followed {
            self.accepted = true;
            self.wanted = None;
        } else if self.refused.as_deref() != Some(id) && self.wanted.as_deref() != Some(id) {
            self.wanted = Some(id.to_string());
            self.looked_at = None;
        }
    }

    pub(crate) fn hurry(&mut self) {
        self.looked_at = None;
    }

    pub(crate) fn found(&mut self, sessions: &Path, every: Duration) -> Option<(String, PathBuf)> {
        let id = self.wanted.clone()?;
        if self.looked_at.is_some_and(|at| at.elapsed() < every) {
            return None;
        }
        self.looked_at = Some(Instant::now());
        let path = located(sessions, &id)?;
        let Line::Whole(line) = first_line(&path) else {
            return None;
        };
        self.wanted = None;
        if !from(&line, &["cli", "vscode"]) {
            self.refused = Some(id);
            return None;
        }
        self.accepted = true;
        Some((id, path))
    }
}

fn utc(stamp: &str) -> Option<SystemTime> {
    let (date, time) = stamp.strip_suffix('Z')?.split_once('T')?;
    let mut date = date.splitn(3, '-').map(str::parse::<i64>);
    let (year, month, day) = (date.next()?.ok()?, date.next()?.ok()?, date.next()?.ok()?);
    let (clock, fraction) = time.split_once('.').unwrap_or((time, ""));
    let mut clock = clock.splitn(3, ':').map(str::parse::<i64>);
    let (hour, minute, second) = (
        clock.next()?.ok()?,
        clock.next()?.ok()?,
        clock.next()?.ok()?,
    );
    let valid = (1..=12).contains(&month)
        && (1..=31).contains(&day)
        && (0..24).contains(&hour)
        && (0..60).contains(&minute)
        && (0..61).contains(&second)
        && fraction.bytes().all(|byte| byte.is_ascii_digit());
    if !valid {
        return None;
    }
    let nanos = format!("{fraction:0<9}").get(..9)?.parse::<u32>().ok()?;
    let seconds = civil_days(year, month, day) * 86_400 + hour * 3_600 + minute * 60 + second;
    Some(SystemTime::UNIX_EPOCH + Duration::new(u64::try_from(seconds).ok()?, nanos))
}

fn civil_days(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let of_era = year - era * 400;
    let of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let of_cycle = of_era * 365 + of_era / 4 - of_era / 100 + of_year;
    era * 146_097 + of_cycle - 719_468
}

fn days(sessions: &Path) -> Vec<PathBuf> {
    let mut days = Vec::new();
    for year in newest(sessions) {
        for month in newest(&year) {
            for day in newest(&month) {
                days.push(day);
                if days.len() == DAYS {
                    return days;
                }
            }
        }
    }
    days
}

fn newest(folder: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| {
            entry
                .file_name()
                .to_str()
                .is_some_and(|name| !name.is_empty() && name.bytes().all(|b| b.is_ascii_digit()))
        })
        .map(|entry| entry.path())
        .collect();
    found.sort_by(|a, b| b.cmp(a));
    found
}

fn text(value: Option<&Value>) -> Option<&str> {
    value
        .and_then(Value::as_str)
        .filter(|text| !text.trim().is_empty())
}
