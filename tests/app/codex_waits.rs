use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::Duration;

use harbour::agent::Agent;
use harbour::agent::codex::hook;
use harbour::app::App;
use harbour::state::State;

use crate::{Screen, below, in_order, script, settled};

const CODEX_AGENT: &str = concat!(
    "exec '",
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/codex-agent.sh'"
);
const TITLE: &str = "Fix the flaky login test";
const FILE_CLOCK_TICK: Duration = Duration::from_millis(100);

#[test]
fn a_codex_session_waiting_on_a_permission_shows_the_waiting_dot_and_what_it_waits_for() {
    let codex = tempfile::tempdir().unwrap();
    let mut screen = Screen::of(hooked_app(codex.path(), CODEX_AGENT));
    screen.press('n');
    screen.wait_for(&titled(State::Working));

    told(codex.path(), "PermissionRequest");

    let waiting = titled(State::Blocked);
    let shown = screen.wait_until(&waiting, |shown| {
        below(shown, &waiting).contains(hook::WAITING_FOR)
    });
    assert_eq!(below(&shown, &waiting), hook::WAITING_FOR);
}

#[test]
fn a_codex_session_goes_back_to_its_rollouts_dot_once_the_wait_ends() {
    let codex = tempfile::tempdir().unwrap();
    let mut screen = Screen::of(hooked_app(codex.path(), CODEX_AGENT));
    screen.press('n');
    screen.wait_for(&titled(State::Working));
    told(codex.path(), "PermissionRequest");
    screen.wait_for(&titled(State::Blocked));

    told(codex.path(), "PostToolUse");

    let shown = screen.wait_for(&titled(State::Working));
    assert!(!shown.contains(hook::WAITING_FOR), "{shown}");
}

#[test]
fn a_token_count_written_while_codex_asks_keeps_the_wait() {
    let codex = tempfile::tempdir().unwrap();
    let mut screen = Screen::of(hooked_app(codex.path(), CODEX_AGENT));
    screen.press('n');
    screen.wait_for(&titled(State::Working));
    told(codex.path(), "PermissionRequest");
    screen.wait_for(&titled(State::Blocked));
    sleep(FILE_CLOCK_TICK);

    appended(
        codex.path(),
        r#"{"type":"event_msg","payload":{"type":"token_count"}}"#,
    );

    let shown = settled(&mut screen, |shown| shown.contains(&titled(State::Working)));
    assert!(shown.contains(&titled(State::Blocked)), "{shown}");
}

#[test]
fn a_tool_output_written_after_the_request_ends_the_wait() {
    let codex = tempfile::tempdir().unwrap();
    let mut screen = Screen::of(hooked_app(codex.path(), CODEX_AGENT));
    screen.press('n');
    screen.wait_for(&titled(State::Working));
    told(codex.path(), "PermissionRequest");
    screen.wait_for(&titled(State::Blocked));
    sleep(FILE_CLOCK_TICK);

    appended(
        codex.path(),
        r#"{"type":"response_item","payload":{"type":"function_call_output","call_id":"acme-1"}}"#,
    );

    let shown = screen.wait_for(&titled(State::Working));
    assert!(!shown.contains(hook::WAITING_FOR), "{shown}");
}

#[test]
fn starting_a_codex_session_installs_harbours_hook() {
    let codex = tempfile::tempdir().unwrap();
    let mut screen = Screen::of(hooked_app(codex.path(), CODEX_AGENT));

    screen.press('n');

    screen.wait_for(&titled(State::Working));
    let written = fs::read_to_string(config(codex.path())).unwrap();
    assert!(written.contains(hook::COMMAND), "{written}");
}

#[test]
fn a_hook_removed_while_harbour_runs_is_installed_at_the_next_codex_start() {
    let codex = tempfile::tempdir().unwrap();
    let silent = "echo 'acme codex ready'; exec sleep 600";
    let mut screen = Screen::of(hooked_app(codex.path(), silent));
    screen.press('n');
    screen.wait_for("acme codex ready");
    fs::write(config(codex.path()), "model = \"acme-1\"\n").unwrap();

    screen.press('n');

    screen.wait_for(&format!(
        "{} {} 2",
        State::Unknown.glyph(),
        crate::directory()
    ));
    let written = fs::read_to_string(config(codex.path())).unwrap();
    assert!(written.contains(hook::COMMAND), "{written}");
}

#[test]
fn a_claude_code_session_leaves_codexs_config_alone() {
    let codex = tempfile::tempdir().unwrap();
    let app = hooked_app(codex.path(), "echo 'acme claude ready'; exec sleep 600")
        .with_agent(Agent::ClaudeCode);
    let mut screen = Screen::of(app);

    screen.press('n');

    screen.wait_for("acme claude ready");
    assert!(!config(codex.path()).exists());
}

#[test]
fn a_hook_that_cannot_be_installed_says_why_on_the_message_line() {
    let codex = tempfile::tempdir().unwrap();
    fs::write(config(codex.path()), "hooks = 1\n").unwrap();
    let app = hooked_app(codex.path(), CODEX_AGENT).with_sidebar_width(100);
    let mut screen = Screen::wide(app);

    screen.press('n');

    let reason = hook::check(&config(codex.path())).unwrap_err();
    let message = hook::not_installed(&reason);
    let words: Vec<&str> = message.split(' ').collect();
    let shown = screen.wait_until(&message, |shown| in_order(shown, &words));
    assert!(in_order(&shown, &words), "{shown}");
}

fn hooked_app(codex: &Path, program: &str) -> App {
    let command = format!("export CODEX_HOME='{}'; {program}", codex.display());
    App::new(script(&command))
        .with_agent(Agent::Codex)
        .with_rollouts(codex.join("sessions"))
        .with_codex_hooks(config(codex), statuses(codex))
}

fn config(codex: &Path) -> PathBuf {
    hook::config_file(codex)
}

fn statuses(codex: &Path) -> PathBuf {
    codex.join("acme-state/codex")
}

fn titled(state: State) -> String {
    format!("{} {TITLE}", state.glyph())
}

fn rollout(codex: &Path) -> PathBuf {
    let day = codex.join("sessions/2026/12/04");
    fs::read_dir(day).unwrap().next().unwrap().unwrap().path()
}

fn appended(codex: &Path, line: &str) {
    let mut file = fs::OpenOptions::new()
        .append(true)
        .open(rollout(codex))
        .unwrap();
    writeln!(file, "{line}").unwrap();
}

fn told(codex: &Path, event: &str) {
    let rollout = rollout(codex);
    let name = rollout.file_name().unwrap().to_str().unwrap();
    let name = name.trim_end_matches(".jsonl");
    let id = &name[name.len() - 36..];
    let input = serde_json::json!({"session_id": id, "hook_event_name": event});
    hook::record(&statuses(codex), input.to_string().as_bytes());
}
