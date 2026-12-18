use std::fs::{self, DirBuilder, File, OpenOptions, Permissions};
use std::io::{self, Read, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::agent::Agent;
use nix::unistd::{AccessFlags, access};
use serde_json::Value;
use toml_edit::{
    Array, ArrayOfTables, DocumentMut, InlineTable, Item, Table, TableLike, Value as Toml, value,
};

pub const COMMAND: &str = "harbour codex-hook >/dev/null 2>&1 || cat >/dev/null";
pub const WAITING_FOR: &str = "permission prompt";
pub const GRACE: Duration = Duration::from_secs(5);

const EVENTS: [&str; 4] = ["PermissionRequest", "PostToolUse", "Stop", "Interrupt"];
const WAITS: &str = "PermissionRequest";
const LONGEST_STATUS: u64 = 4096;
const NEW_FILE: u32 = 0o600;
const HOPS: usize = 40;
const CHECKED: (u64, u64, u64) = (0, 156, 1);
const VERSION_PATIENCE: Duration = Duration::from_secs(2);
const STATUS_AGE: Duration = Duration::from_secs(30 * 24 * 60 * 60);

pub fn config_from_env() -> Option<PathBuf> {
    let agent = Agent::Codex;
    config_for(
        std::env::var_os(agent.home_variable()).map(Into::into),
        std::env::var_os("HOME").map(Into::into),
    )
}

pub fn config_for(codex_home: Option<PathBuf>, home: Option<PathBuf>) -> Option<PathBuf> {
    Some(config_file(&Agent::Codex.home(codex_home, home)?)).filter(|config| config.is_absolute())
}

pub fn supports(version: &str) -> Option<bool> {
    version
        .split_whitespace()
        .find_map(release)
        .map(|number| number >= CHECKED)
}

fn release(word: &str) -> Option<(u64, u64, u64)> {
    let number = word.split(['-', '+']).next().unwrap_or_default();
    let parts: Vec<Option<u64>> = number.split('.').map(|part| part.parse().ok()).collect();
    match parts[..] {
        [Some(major), Some(minor), Some(patch)] => Some((major, minor, patch)),
        _ => None,
    }
}

pub fn version_command(command: &[String]) -> Option<Vec<String>> {
    let at = super::program(command)?;
    let mut asked = command[..=at].to_vec();
    asked.push("--version".to_string());
    Some(asked)
}

pub const NOT_SUPPORTED: &str =
    "Codex hook not installed: harbour adds it only for a Codex that says it is 0.156.1 or newer";

pub const VERSION_UNKNOWN: &str = "Codex hook not installed: Codex did not say its version";
pub const RELATIVE_HOME: &str =
    "Codex hook not installed: CODEX_HOME, or HOME without it, is not an absolute path";

pub fn version_known(command: &[String]) -> Option<bool> {
    let Some(asked) = version_command(command) else {
        return Some(false);
    };
    let mut child = Command::new(&asked[0])
        .args(&asked[1..])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let out = child.stdout.take()?;
    let (sent, printed) = mpsc::channel();
    thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = out.take(LONGEST_STATUS).read_to_end(&mut bytes);
        let _ = sent.send(String::from_utf8_lossy(&bytes).into_owned());
    });
    let answer = printed.recv_timeout(VERSION_PATIENCE);
    let _ = child.kill();
    let _ = child.wait();
    answer.ok().and_then(|text| supports(&text))
}

pub fn config_file(codex_home: &Path) -> PathBuf {
    codex_home.join("config.toml")
}

pub fn statuses(summary: &Path) -> PathBuf {
    summary.with_file_name("codex")
}

pub fn not_installed(failure: &str) -> String {
    format!(
        "Codex hook not installed: {failure}; to add it by hand, run `{COMMAND}` for {}",
        "PermissionRequest, PostToolUse, Stop and Interrupt"
    )
}

pub fn install(config: &Path) -> Result<(), String> {
    install_with(config, |_| {})
}

pub fn install_with(config: &Path, mut between: impl FnMut(&Path)) -> Result<(), String> {
    for _ in 0..2 {
        let plan = planned(config)?;
        let Some(document) = plan.edited else {
            return Ok(());
        };
        writable(config, &plan.target)?;
        let staged = staged(&plan.target, &document.to_string())
            .map_err(|error| failed(config, &error.to_string()))?;
        between(&plan.target);
        if fs::read_to_string(&plan.target).unwrap_or_default() != plan.text {
            let _ = fs::remove_file(&staged);
            continue;
        }
        return fs::rename(&staged, &plan.target).map_err(|error| {
            let _ = fs::remove_file(&staged);
            failed(config, &error.to_string())
        });
    }
    Err(failed(config, "changed while harbour wrote it"))
}

pub fn check(config: &Path) -> Result<(), String> {
    let plan = planned(config)?;
    let Some(folder) = plan
        .target
        .ancestors()
        .skip(1)
        .find(|folder| folder.exists())
    else {
        return Ok(());
    };
    if plan.edited.is_none() {
        return Ok(());
    }
    writable(config, &plan.target)?;
    access(folder, AccessFlags::W_OK)
        .map_err(|errno| failed(config, &io::Error::from(errno).to_string()))
}

fn writable(config: &Path, target: &Path) -> Result<(), String> {
    if !target.exists() {
        return Ok(());
    }
    access(target, AccessFlags::W_OK)
        .map_err(|errno| failed(config, &io::Error::from(errno).to_string()))
}

fn failed(config: &Path, reason: &str) -> String {
    format!("{}: {reason}", config.display())
}

struct Plan {
    target: PathBuf,
    text: String,
    edited: Option<DocumentMut>,
}

fn target(config: &Path) -> PathBuf {
    if let Ok(target) = fs::canonicalize(config) {
        return target;
    }
    let mut target = config.to_path_buf();
    for _ in 0..HOPS {
        match fs::read_link(&target) {
            Ok(link) => target = target.parent().unwrap_or(Path::new("/")).join(link),
            Err(_) => break,
        }
    }
    target
}

fn planned(config: &Path) -> Result<Plan, String> {
    let target = target(config);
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
    Ok(Plan {
        target,
        text,
        edited: changed.then_some(document),
    })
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
        .filter(|group| matches_every_tool(*group))
        .filter_map(|group| group.get("hooks"))
        .flat_map(tables)
        .filter_map(|entry| entry.get("command").and_then(Item::as_str))
        .any(runs_codex_hook)
}

fn matches_every_tool(group: &dyn TableLike) -> bool {
    group
        .get("matcher")
        .is_none_or(|matcher| matches!(matcher.as_str(), Some("" | "*")))
}

fn runs_codex_hook(command: &str) -> bool {
    let words: Vec<&str> = command
        .split_whitespace()
        .map(|word| word.trim_matches(|c| c == '"' || c == '\''))
        .collect();
    words.windows(2).any(|pair| {
        let program = pair[0].rsplit('/').next().unwrap_or_default();
        matches!(program, "harbour" | "harbour-dev") && pair[1] == "codex-hook"
    })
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

fn staged(target: &Path, text: &str) -> io::Result<PathBuf> {
    let folder = target.parent().unwrap_or(Path::new("/"));
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder)?;
    let mode = fs::metadata(target).map_or(NEW_FILE, |meta| meta.permissions().mode() & 0o7777);
    let name = target.file_name().unwrap_or_default().to_string_lossy();
    let staged = folder.join(format!(".{name}.harbour-{}.tmp", std::process::id()));
    match staged_write(&staged, text, mode) {
        Ok(()) => Ok(staged),
        Err(error) => {
            let _ = fs::remove_file(&staged);
            Err(error)
        }
    }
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
        swept(statuses);
    }
}

pub const CARD: &str = "HARBOUR_CARD";

pub fn record_card(statuses: &Path, card: &str, input: &[u8]) {
    let Ok(Value::Object(fields)) = serde_json::from_slice::<Value>(input) else {
        return;
    };
    let Some(id) = fields.get("session_id").and_then(Value::as_str) else {
        return;
    };
    if plain(card) && plain(id) {
        let on = serde_json::json!({ "session_id": id });
        let _ = written(statuses, &card_file(card), &on);
    }
}

pub fn card(statuses: &Path, card: &str) -> Option<String> {
    if !plain(card) {
        return None;
    }
    let (fields, _) = read(&statuses.join(format!("{}.json", card_file(card))))?;
    let id = fields.get("session_id")?.as_str()?;
    plain(id).then(|| id.to_string())
}

fn card_file(card: &str) -> String {
    format!("card-{card}")
}

fn swept(statuses: &Path) {
    let Ok(entries) = fs::read_dir(statuses) else {
        return;
    };
    let Some(before) = SystemTime::now().checked_sub(STATUS_AGE) else {
        return;
    };
    for entry in entries.flatten() {
        let old = entry.metadata().is_ok_and(|meta| {
            meta.is_file() && meta.modified().is_ok_and(|modified| modified < before)
        });
        if old {
            let _ = fs::remove_file(entry.path());
        }
    }
}

fn status_written(statuses: &Path, id: &str, event: &str) -> io::Result<()> {
    let at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| {
            u64::try_from(since.as_nanos()).unwrap_or(u64::MAX)
        });
    written(
        statuses,
        id,
        &serde_json::json!({ "event": event, "at": at }),
    )
}

fn written(statuses: &Path, name: &str, fields: &Value) -> io::Result<()> {
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(statuses)?;
    let staged = statuses.join(format!("{name}.{}.tmp", std::process::id()));
    let written = staged_fields(&staged, fields)
        .and_then(|()| fs::rename(&staged, statuses.join(format!("{name}.json"))));
    if written.is_err() {
        let _ = fs::remove_file(&staged);
    }
    written
}

fn staged_fields(staged: &Path, fields: &Value) -> io::Result<()> {
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(NEW_FILE)
        .open(staged)?;
    file.write_all(fields.to_string().as_bytes())
}

pub fn forget(statuses: &Path, id: &str) {
    if plain(id) {
        let _ = fs::remove_file(statuses.join(format!("{id}.json")));
    }
}

pub fn waiting(statuses: &Path, id: &str, activity: Option<SystemTime>) -> Option<SystemTime> {
    if !plain(id) {
        return None;
    }
    let (fields, meta) = read(&statuses.join(format!("{id}.json")))?;
    if fields.get("event")?.as_str()? != WAITS {
        return None;
    }
    let asked = match fields.get("at").and_then(Value::as_u64) {
        Some(at) => UNIX_EPOCH + Duration::from_nanos(at),
        None => meta.modified().ok()?,
    };
    (!activity.is_some_and(|activity| activity > asked)).then_some(asked)
}

fn read(path: &Path) -> Option<(Value, fs::Metadata)> {
    if !fs::symlink_metadata(path).ok()?.is_file() {
        return None;
    }
    let file = File::open(path).ok()?;
    let meta = file.metadata().ok()?;
    if !meta.is_file() {
        return None;
    }
    let mut text = String::new();
    file.take(LONGEST_STATUS).read_to_string(&mut text).ok()?;
    Some((serde_json::from_str(&text).ok()?, meta))
}

fn plain(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}
