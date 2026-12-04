use std::ffi::OsString;
use std::fs::{self, DirBuilder, File};
use std::io::Read;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, OnceLock};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const LATEST: &str = "https://api.github.com/repos/piacsek/harbour/releases/latest";
const EVERY: Duration = Duration::from_secs(24 * 60 * 60);
const LONGEST: u64 = 1024;

pub fn newer(running: &str, latest: &str) -> Option<String> {
    let running = parsed(running)?;
    let latest = parsed(latest)?;
    (latest > running).then(|| format!("{}.{}.{}", latest[0], latest[1], latest[2]))
}

pub fn latest(command: &[OsString], cache: Option<&Path>, now: SystemTime) -> Option<String> {
    if let Some(tag) = cache.and_then(|cache| cached(cache, now)) {
        return tag;
    }
    let tag = asked(command);
    if let Some(cache) = cache {
        keep(cache, tag.as_deref().unwrap_or(""), now);
    }
    tag
}

fn parsed(version: &str) -> Option<[u64; 3]> {
    let version = version.strip_prefix('v').unwrap_or(version);
    let parts: Vec<u64> = version
        .split('.')
        .map(|part| {
            part.bytes()
                .all(|byte| byte.is_ascii_digit())
                .then(|| part.parse().ok())
                .flatten()
        })
        .collect::<Option<_>>()?;
    parts.try_into().ok()
}

fn cached(cache: &Path, now: SystemTime) -> Option<Option<String>> {
    let mut text = String::new();
    File::open(cache)
        .ok()?
        .take(LONGEST)
        .read_to_string(&mut text)
        .ok()?;
    let mut lines = text.lines();
    let tag = lines.next()?;
    let seconds: u64 = lines.next()?.parse().ok()?;
    let age = now
        .duration_since(UNIX_EPOCH + Duration::from_secs(seconds))
        .ok()?;
    (age < EVERY).then(|| Some(tag.to_string()).filter(|tag| !tag.is_empty()))
}

fn asked(command: &[OsString]) -> Option<String> {
    let (program, arguments) = command.split_first()?;
    let output = Command::new(program)
        .args(arguments)
        .args(["-q", "-fsS", "--max-time", "5", LATEST])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let answer: serde_json::Value = serde_json::from_slice(&output.stdout).ok()?;
    answer
        .get("tag_name")?
        .as_str()
        .filter(|tag| !tag.contains(char::is_whitespace))
        .map(String::from)
}

fn keep(cache: &Path, tag: &str, now: SystemTime) {
    let Ok(since) = now.duration_since(UNIX_EPOCH) else {
        return;
    };
    if let Some(folder) = cache.parent() {
        let _ = DirBuilder::new().recursive(true).mode(0o700).create(folder);
    }
    let _ = fs::write(cache, format!("{tag}\n{}\n", since.as_secs()));
}

#[derive(Clone, Default)]
pub struct Update(Arc<OnceLock<String>>);

impl Update {
    pub fn ready(version: &str) -> Update {
        Update(Arc::new(OnceLock::from(version.to_string())))
    }

    pub fn available(&self) -> Option<&str> {
        self.0.get().map(String::as_str)
    }
}

pub fn checks(running: &str, enabled: bool) -> bool {
    enabled && running != "0.0.0"
}

pub fn check(command: Vec<OsString>, cache: Option<PathBuf>, running: &str) -> Update {
    let update = Update::default();
    let found = update.0.clone();
    let running = running.to_string();
    thread::spawn(move || {
        let latest = latest(&command, cache.as_deref(), SystemTime::now());
        if let Some(version) = latest.and_then(|tag| newer(&running, &tag)) {
            let _ = found.set(version);
        }
    });
    update
}
