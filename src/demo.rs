use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use tempfile::TempDir;

use crate::agent::{Agent, claude};
use crate::editor::Program;
use crate::memory::{Memory, Remembered};
use crate::picker::Picker;

const WORKING: &str = r#"printf '\033[38;5;209m*\033[0m \033[1macme agent\033[0m in ~/%s\n\n' "${PWD##*/}"
printf '\033[2m>\033[0m fix the flaky retry test in acme/api\n\n'
printf '\033[38;5;114m*\033[0m Read src/retry.rs\n'
printf '\033[38;5;114m*\033[0m Bash cargo test retry\n'
printf '  \033[2m12 passed, 0 failed\033[0m\n\n'
printf 'The retry now waits on the clock it is given, so the test no longer races.\n'
exec sleep 86400"#;

const BLOCKED: &str = r#"printf '\033[2m>\033[0m publish the new acme-api crate\n\n'
printf '\033[38;5;209m*\033[0m Bash cargo publish -p acme-api\n\n'
printf 'Do you want to proceed?\n\033[1m> 1. Yes\033[0m\n  2. No\n'
exec sleep 86400"#;

const IDLE: &str = r#"printf '\033[2m>\033[0m bump acme/web to the new api client\n\n'
printf 'Done: acme/web builds against acme-api 0.4.1 and its tests pass.\n'
exec sleep 86400"#;

const FAILED: &str = r#"printf 'acme agent: could not reach acme/web\n'
exit 1"#;

const PLACES: &str = r#"printf '%s\n' /home/acme/api /home/acme/web /home/acme/infra /home/acme/docs /home/acme/api/crates/retry"#;

pub fn picker() -> Picker {
    Picker::Fuzzy {
        fzf: vec!["fzf".to_string()],
        list: script(PLACES),
        here_first: false,
        required: false,
        home: None,
        typed_paths: false,
    }
}

const EDITOR: &str = r#"printf '\033[2m  1 \033[0muse acme_clock::Clock;\n'
printf '\033[2m  2 \033[0m\n'
printf '\033[2m  3 \033[0mpub fn retry<T>(clock: &impl Clock, mut attempt: impl FnMut() -> Option<T>) -> Option<T> {\n'
printf '\033[2m  4 \033[0m    for wait in [10, 100, 1000] {\n'
printf '\033[2m  5 \033[0m        if let Some(done) = attempt() {\n'
printf '\033[2m  6 \033[0m            return Some(done);\n'
printf '\033[2m  7 \033[0m        }\n'
printf '\033[2m  8 \033[0m        clock.sleep_ms(wait);\n'
printf '\033[2m  9 \033[0m    }\n'
printf '\033[2m 10 \033[0m    attempt()\n'
printf '\033[2m 11 \033[0m}\n'
printf '\033[34m~\033[0m\n\033[34m~\033[0m\n'
printf '"src/retry.rs" 11L\n'
exec sleep 86400"#;

pub fn editor() -> Program {
    Program::new("nvim", script(EDITOR))
}

const UNKNOWN: &str = r#"printf 'acme shell in ~/%s\n' "${PWD##*/}"
exec sleep 86400"#;

const USAGE: &str = r#"printf 'You are on the acme team plan\n\n'
printf 'Current session: 12%% used · resets 3:40pm (Acme/Harbour)\n'
printf 'Current week (all models): 74%% used · resets Mon 9:00am (Acme/Harbour)\n'
printf 'Current week (acme-large): 93%% used · resets Mon 9:00am (Acme/Harbour)\n\n'
printf '\033[1mWhat'"'"'s contributing to your usage?\033[0m\n'
printf 'Estimates from this machine · shares overlap\n\n'
printf 'Last 24h · 1240 requests · 12 sessions\n'
printf '  62%%  Long sessions keep their whole context · start fresh more often\n'
printf '  31%%  Restart when the task changes · run /clear\n'
printf '  9%%  Run reviews on a smaller model\n'
printf '  Top skills: tdd 14%%, review 6%%\n'
printf '  Top subagents: Explore 22%%, Plan 4%%\n\n'
printf 'Last 7d · 6815 requests · 41 sessions\n'
printf '  48%%  Long sessions keep their whole context · start fresh more often\n'
printf '  27%%  Restart when the task changes · run /clear\n'
printf '  Top skills: tdd 9%%\n'"#;

pub fn fresh() -> Vec<String> {
    script(WORKING)
}

pub fn working(registry: &Path) -> Vec<String> {
    carded(
        registry,
        Card {
            id: "6f0c2a9e-31d4-4b7a-9e58-0d2c7f41a3b6",
            checkout: "acme-api",
            branch: "fix-retry",
            record: r#""status":"busy""#,
            minutes: 3,
            transcript: &[
                r#"{"type":"ai-title","aiTitle":"Fix the flaky retry test"}"#,
                r#"{"type":"pr-link","prNumber":128}"#,
                r#"{"type":"last-prompt","lastPrompt":"fix the flaky retry test in acme/api"}"#,
                r#"{"type":"assistant","message":{"content":[{"type":"tool_use","name":"Bash","input":{"command":"cargo test retry"}}]}}"#,
            ],
            subagents: 2,
            tasks: &[
                "completed",
                "completed",
                "completed",
                "in_progress",
                "pending",
                "pending",
                "pending",
            ],
        },
        WORKING,
    )
}

pub fn blocked(registry: &Path) -> Vec<String> {
    carded(
        registry,
        Card {
            id: "b83e5d17-c0a2-4f69-8d14-7e9a2b6c05f1",
            checkout: "acme-api",
            branch: "release-0.4.1",
            record: r#""status":"waiting","waitingFor":"permission prompt""#,
            minutes: 1,
            transcript: &[
                r#"{"type":"ai-title","aiTitle":"Publish the acme-api crate"}"#,
                r#"{"type":"assistant","message":{"content":[{"type":"tool_use","name":"Bash","input":{"command":"cargo publish -p acme-api"}}]}}"#,
            ],
            subagents: 0,
            tasks: &[],
        },
        BLOCKED,
    )
}

pub fn idle(registry: &Path) -> Vec<String> {
    carded(
        registry,
        Card {
            id: "1d9f4c62-8e07-4a3b-b5c1-f2a6e8d03c97",
            checkout: "acme-web",
            branch: "main",
            record: r#""status":"idle""#,
            minutes: 12,
            transcript: &[
                r#"{"type":"ai-title","aiTitle":"Bump acme-web to the new client"}"#,
                r#"{"type":"last-prompt","lastPrompt":"bump acme/web to the new api client"}"#,
                r#"{"type":"pr-link","prNumber":131}"#,
                r#"{"type":"assistant","message":{"content":[{"type":"tool_use","name":"Edit","input":{"file_path":"src/api/client.ts"}}]}}"#,
            ],
            subagents: 0,
            tasks: &["completed", "completed", "completed", "completed"],
        },
        IDLE,
    )
}

const STOPPED: &str = "e47b9c05-2d81-4f36-a0c9-5b13d8e6f27a";

pub fn stopped(registry: &Path) -> Memory {
    let memory = Memory::new(&registry.join("sessions"));
    let projects = Agent::ClaudeCode.transcripts(registry).join("demo");
    let title = "Tidy the acme-docs links";
    let line = serde_json::json!({"type": "ai-title", "aiTitle": title}).to_string();
    let _ = fs::create_dir_all(&projects)
        .and_then(|()| fs::write(projects.join(claude::transcript_file(STOPPED)), line + "\n"))
        .and_then(|()| {
            memory.keep(&Remembered {
                session_id: STOPPED.to_string(),
                directory: checkout(registry, "acme-docs", "main"),
                title: title.to_string(),
                given_title: Some("acme-docs cleanup".to_string()),
                position: 5,
            })
        });
    memory
}

pub fn checkout(registry: &Path, name: &str, branch: &str) -> PathBuf {
    let directory = registry.join(name);
    let git = directory.join(".git");
    let _ = fs::create_dir_all(&git)
        .and_then(|()| fs::write(git.join("HEAD"), format!("ref: refs/heads/{branch}\n")));
    directory
}

const GIT: &str = r#"read -r head < .git/HEAD
printf '## %s\n' "${head#ref: refs/heads/}""#;

pub fn git() -> Vec<String> {
    script(GIT)
}

pub fn usage() -> Vec<String> {
    script(USAGE)
}

const CODEX: &str = r#"day="$CODEX_SESSIONS/2026/12/04"
file="$day/rollout-2026-12-04T09-15-00-3f6a9c2e-7b14-4d58-a0e3-9c5b2d7f1e84.jsonl"
mkdir -p "$day"
printf '{"type":"session_meta","payload":{"id":"3f6a9c2e-7b14-4d58-a0e3-9c5b2d7f1e84","cwd":"%s","source":"cli","originator":"acme","git":{"branch":"json-output"}}}\n' "$(pwd -P)" > "$file"
printf '{"type":"event_msg","payload":{"type":"task_started"}}\n' >> "$file"
printf '%s\n' '{"type":"response_item","payload":{"type":"function_call","name":"exec_command","arguments":"{\"cmd\":\"cargo test -p acme-cli\"}","call_id":"acme-1"}}' >> "$file"
printf '{"type":"event_msg","payload":{"type":"item_completed","item":{"type":"UserMessage","content":[{"type":"text","text":"Add a --json flag to acme-cli"}]}}}\n' >> "$file"
printf '\033[1m>_ acme codex\033[0m in ~/%s\n\n' "${PWD##*/}"
printf '\033[2m>\033[0m Add a --json flag to acme-cli\n\n'
printf '\033[38;5;114m*\033[0m Ran cargo test -p acme-cli\n'
printf '  \033[2m31 passed, 0 failed\033[0m\n\n'
printf 'Working: the list command prints one JSON object a line.\n'
exec sleep 86400"#;

pub fn update(running: &str) -> String {
    let mut parts = running.split('.');
    let major = parts.next().unwrap_or("0");
    let minor: u64 = parts
        .next()
        .and_then(|minor| minor.parse().ok())
        .unwrap_or(0);
    format!("{major}.{}.0", minor + 1)
}

pub fn rollouts(registry: &Path) -> PathBuf {
    Agent::Codex.transcripts(&registry.join("codex"))
}

pub fn codex(registry: &Path) -> Vec<String> {
    let sessions = quoted(&rollouts(registry));
    script(&format!("CODEX_SESSIONS={sessions}\n{CODEX}"))
}

pub fn failed() -> Vec<String> {
    script(FAILED)
}

pub fn unknown() -> Vec<String> {
    script(UNKNOWN)
}

struct Card {
    id: &'static str,
    checkout: &'static str,
    branch: &'static str,
    record: &'static str,
    minutes: u64,
    transcript: &'static [&'static str],
    subagents: usize,
    tasks: &'static [&'static str],
}

fn carded(registry: &Path, card: Card, text: &str) -> Vec<String> {
    let dir = registry.display().to_string().replace('\'', r"'\''");
    let Card {
        id,
        checkout: name,
        branch,
        record,
        minutes,
        transcript,
        subagents,
        tasks,
    } = card;
    let user = serde_json::json!({
        "type": "user",
        "cwd": checkout(registry, name, "main").display().to_string(),
        "gitBranch": branch,
        "message": {},
    })
    .to_string();
    let lines = std::iter::once(user.as_str())
        .chain(transcript.iter().copied())
        .map(|line| format!("'{}'", line.replace('\'', r"'\''")))
        .collect::<Vec<_>>()
        .join(" ");
    let agent = Agent::ClaudeCode;
    let transcripts = agent.transcripts(registry);
    let folder = transcripts.join("demo");
    let file = folder.join(claude::transcript_file(id));
    let mut setup = String::new();
    if let Some(list) = claude::tasks(&transcripts, id) {
        let list = quoted(&list);
        for (number, status) in tasks.iter().enumerate() {
            setup.push_str(&format!(
                "mkdir -p {list}\nprintf '%s' '{{\"id\":\"{task}\",\"status\":\"{status}\"}}' > {list}/{task}.json\n",
                task = number + 1
            ));
        }
    }
    setup.push_str(&format!(
        "mkdir -p {}\nprintf '%s\\n' {lines} > {}\n",
        quoted(&folder),
        quoted(&file)
    ));
    if let Some(running) = agent.subagents(&file) {
        let running = quoted(&running);
        setup.push_str(&format!("mkdir -p {running}\n"));
        for number in 1..=subagents {
            setup.push_str(&format!(
                "printf '%s' '{{\"agentType\":\"Explore\"}}' > {running}/agent-{number}.meta.json\n"
            ));
        }
    }
    let since = SystemTime::now()
        .checked_sub(Duration::from_secs(minutes * 60))
        .and_then(|since| since.duration_since(SystemTime::UNIX_EPOCH).ok())
        .map_or(0, |since| since.as_millis());
    script(&format!(
        "{setup}printf '%s' '{{{record},\"sessionId\":\"{id}\",\"statusUpdatedAt\":{since}}}' > '{dir}'/$$.json\n{text}"
    ))
}

fn quoted(path: &Path) -> String {
    format!("'{}'", path.display().to_string().replace('\'', r"'\''"))
}

fn script(text: &str) -> Vec<String> {
    vec!["/bin/sh".to_string(), "-c".to_string(), text.to_string()]
}

pub struct Registry(TempDir);

impl Registry {
    pub fn create_in(parent: &Path) -> io::Result<Registry> {
        tempfile::Builder::new()
            .prefix("harbour-demo-")
            .tempdir_in(parent)
            .map(Registry)
    }

    pub fn path(&self) -> &Path {
        self.0.path()
    }
}
