use std::fs::{self, DirBuilder, File, OpenOptions, Permissions};
use std::io::{self, Read, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use crate::agent::Agent;
use nix::unistd::{AccessFlags, access};
use serde_json::Value;
use toml_edit::{
    Array, ArrayOfTables, DocumentMut, InlineTable, Item, Table, TableLike, Value as Toml, value,
};

pub const COMMAND: &str = "harbour codex-hook";
pub const WAITING_FOR: &str = "permission prompt";

const EVENTS: [&str; 4] = ["PermissionRequest", "PostToolUse", "Stop", "Interrupt"];
const WAITS: &str = "PermissionRequest";
const CLOCK_SLACK: Duration = Duration::from_secs(2);
const LONGEST_STATUS: u64 = 4096;
const NEW_FILE: u32 = 0o600;

pub fn config_from_env() -> Option<PathBuf> {
    let agent = Agent::Codex;
    let home = agent.home(
        std::env::var_os(agent.home_variable()).map(Into::into),
        std::env::var_os("HOME").map(Into::into),
    )?;
    std::path::absolute(config_file(&home)).ok()
}

pub fn config_file(codex_home: &Path) -> PathBuf {
    codex_home.join("config.toml")
}

pub fn statuses(summary: &Path) -> PathBuf {
    summary.with_file_name("codex")
}

pub fn not_installed(failure: &str) -> String {
    format!("Codex hook not installed: {failure}")
}

pub fn install(config: &Path) -> Result<(), String> {
    let (target, edited) = planned(config)?;
    let Some(document) = edited else {
        return Ok(());
    };
    written(&target, &document.to_string()).map_err(|error| failed(config, &error.to_string()))
}

pub fn check(config: &Path) -> Result<(), String> {
    let (target, edited) = planned(config)?;
    let folder = target.parent().unwrap_or(Path::new("/"));
    if edited.is_none() || !folder.exists() {
        return Ok(());
    }
    access(folder, AccessFlags::W_OK)
        .map_err(|errno| failed(config, &io::Error::from(errno).to_string()))
}

fn failed(config: &Path, reason: &str) -> String {
    format!("{}: {reason}", config.display())
}

fn planned(config: &Path) -> Result<(PathBuf, Option<DocumentMut>), String> {
    let target = fs::canonicalize(config).unwrap_or_else(|_| config.to_path_buf());
    let text = match fs::read_to_string(&target) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(failed(config, &error.to_string())),
    };
    let mut document: DocumentMut = text.parse().map_err(|error: toml_edit::TomlError| {
        let at = error
            .to_string()
            .lines()
            .next()
            .unwrap_or_default()
            .to_string();
        failed(config, &format!("{at}: {}", error.message().trim()))
    })?;
    let changed = added(&mut document).map_err(|reason| failed(config, &reason))?;
    Ok((target, changed.then_some(document)))
}

fn added(document: &mut DocumentMut) -> Result<bool, String> {
    let hooks = document.entry("hooks").or_insert_with(|| {
        let mut table = Table::new();
        table.set_implicit(true);
        Item::Table(table)
    });
    let inline = hooks.is_inline_table();
    let hooks = hooks
        .as_table_like_mut()
        .ok_or_else(|| "hooks is not a table".to_string())?;
    let mut changed = false;
    for event in EVENTS {
        let groups = hooks.entry(event).or_insert_with(|| match inline {
            true => Item::Value(Toml::Array(Array::new())),
            false => Item::ArrayOfTables(ArrayOfTables::new()),
        });
        if holds_ours(groups) {
            continue;
        }
        match groups {
            Item::ArrayOfTables(array) => array.push(group()),
            Item::Value(Toml::Array(array)) => array.push(inline_group()),
            _ => return Err(format!("hooks.{event} is not a list")),
        }
        changed = true;
    }
    Ok(changed)
}

fn tables(item: &Item) -> Vec<&dyn TableLike> {
    match item {
        Item::ArrayOfTables(array) => array.iter().map(|table| table as &dyn TableLike).collect(),
        Item::Value(Toml::Array(array)) => array
            .iter()
            .filter_map(Toml::as_inline_table)
            .map(|table| table as &dyn TableLike)
            .collect(),
        _ => Vec::new(),
    }
}

fn holds_ours(groups: &Item) -> bool {
    tables(groups)
        .into_iter()
        .filter_map(|group| group.get("hooks"))
        .flat_map(tables)
        .any(|entry| entry.get("command").and_then(Item::as_str) == Some(COMMAND))
}

fn group() -> Table {
    let mut entry = Table::new();
    entry["type"] = value("command");
    entry["command"] = value(COMMAND);
    let mut entries = ArrayOfTables::new();
    entries.push(entry);
    let mut group = Table::new();
    group.insert("hooks", Item::ArrayOfTables(entries));
    group
}

fn inline_group() -> InlineTable {
    let mut entry = InlineTable::new();
    entry.insert("type", "command".into());
    entry.insert("command", COMMAND.into());
    let mut entries = Array::new();
    entries.push(entry);
    let mut group = InlineTable::new();
    group.insert("hooks", Toml::Array(entries));
    group
}

fn written(target: &Path, text: &str) -> io::Result<()> {
    let folder = target.parent().unwrap_or(Path::new("/"));
    fs::create_dir_all(folder)?;
    let mode = fs::metadata(target).map_or(NEW_FILE, |meta| meta.permissions().mode() & 0o7777);
    let name = target.file_name().unwrap_or_default().to_string_lossy();
    let staged = folder.join(format!(".{name}.harbour-{}.tmp", std::process::id()));
    let result = staged_write(&staged, text, mode).and_then(|()| fs::rename(&staged, target));
    if result.is_err() {
        let _ = fs::remove_file(&staged);
    }
    result
}

fn staged_write(staged: &Path, text: &str, mode: u32) -> io::Result<()> {
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(NEW_FILE)
        .open(staged)?;
    file.set_permissions(Permissions::from_mode(mode))?;
    file.write_all(text.as_bytes())?;
    file.sync_all()
}

pub fn record(statuses: &Path, input: &[u8]) {
    let Ok(Value::Object(fields)) = serde_json::from_slice::<Value>(input) else {
        return;
    };
    let text = |key: &str| fields.get(key).and_then(Value::as_str);
    let (Some(id), Some(event)) = (text("session_id"), text("hook_event_name")) else {
        return;
    };
    if plain(id) {
        let _ = status_written(statuses, id, event);
    }
}

fn status_written(statuses: &Path, id: &str, event: &str) -> io::Result<()> {
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(statuses)?;
    let staged = statuses.join(format!("{id}.{}.tmp", std::process::id()));
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(NEW_FILE)
        .open(&staged)?;
    file.write_all(serde_json::json!({ "event": event }).to_string().as_bytes())?;
    fs::rename(&staged, statuses.join(format!("{id}.json")))
}

pub fn waiting(statuses: &Path, id: &str, since: SystemTime) -> Option<SystemTime> {
    if !plain(id) {
        return None;
    }
    let file = File::open(statuses.join(format!("{id}.json"))).ok()?;
    let meta = file.metadata().ok()?;
    let modified = meta.modified().ok()?;
    if !meta.is_file() || modified + CLOCK_SLACK < since {
        return None;
    }
    let mut text = String::new();
    file.take(LONGEST_STATUS).read_to_string(&mut text).ok()?;
    let fields: Value = serde_json::from_str(&text).ok()?;
    (fields.get("event")?.as_str()? == WAITS).then_some(modified)
}

fn plain(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}
