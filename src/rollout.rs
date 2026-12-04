use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use serde_json::{Map, Value};

use crate::registry::Status;
use crate::transcript::{Facts, shown};

const DAYS: usize = 2;
const FILE_CLOCK: Duration = Duration::from_millis(50);
const FIRST_LINE: u64 = 256 * 1024;

pub(crate) type Rejected = HashMap<PathBuf, (u64, Option<SystemTime>)>;

pub(crate) fn find(
    sessions: &Path,
    directory: &Path,
    since: SystemTime,
    skipped: &[PathBuf],
    rejected: &mut Rejected,
) -> Option<PathBuf> {
    let wanted = fs::canonicalize(directory).unwrap_or_else(|_| directory.to_path_buf());
    let mut fresh: Vec<(SystemTime, PathBuf, (u64, Option<SystemTime>))> = days(sessions)
        .iter()
        .filter_map(|day| fs::read_dir(day).ok())
        .flat_map(|entries| entries.flatten())
        .filter_map(|entry| {
            let name = entry.file_name();
            let name = name.to_str()?;
            if !name.starts_with("rollout-") || !name.ends_with(".jsonl") {
                return None;
            }
            let meta = entry.metadata().ok().filter(fs::Metadata::is_file)?;
            let created = meta.created().or_else(|_| meta.modified()).ok()?;
            let path = entry.path();
            let stamp = (meta.len(), meta.modified().ok());
            let unread = rejected.get(&path) != Some(&stamp);
            (created + FILE_CLOCK >= since && unread && !skipped.contains(&path))
                .then_some((created, path, stamp))
        })
        .collect();
    fresh.sort_by_key(|(created, _, _)| *created);
    for (_, path, stamp) in fresh {
        if opens_in(&path, &wanted) {
            return Some(path);
        }
        rejected.insert(path, stamp);
    }
    None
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

fn opens_in(path: &Path, wanted: &Path) -> bool {
    let Ok(file) = File::open(path) else {
        return false;
    };
    let mut line = Vec::new();
    if BufReader::new(file.take(FIRST_LINE))
        .read_until(b'\n', &mut line)
        .is_err()
    {
        return false;
    }
    let Ok(Value::Object(fields)) = serde_json::from_slice::<Value>(&line) else {
        return false;
    };
    let Some(payload) = fields.get("payload").and_then(Value::as_object) else {
        return false;
    };
    let interactive = match payload.get("source") {
        None => true,
        Some(source) => source.as_str() == Some("cli"),
    };
    let cwd = payload
        .get("cwd")
        .and_then(Value::as_str)
        .map(PathBuf::from);
    fields.get("type").and_then(Value::as_str) == Some("session_meta")
        && interactive
        && cwd.is_some_and(|cwd| fs::canonicalize(&cwd).unwrap_or(cwd) == wanted)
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
