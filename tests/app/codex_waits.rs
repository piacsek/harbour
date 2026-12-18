use std::cell::Cell;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use harbour::agent::Agent;
use harbour::agent::codex::hook;
use harbour::app::App;
use harbour::state::State;

use crate::timing::deadline;
use crate::{Screen, below, in_order, settled};

const CODEX_SH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/codex-sh/codex");
const CODEX: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/codex-bin/codex"
);
const WORKING_SCREEN: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/codex-screens/working.txt"
);
const PROMPT_SCREEN: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/codex-screens/approval-prompt.txt"
);
const PATCH_SCREEN: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/codex-screens/patch-prompt.txt"
);
const TITLE: &str = "Fix the flaky login test";
const FILE_CLOCK_TICK: Duration = Duration::from_millis(100);
const VERSION_PATIENCE: Duration = Duration::from_secs(2);

#[test]
fn a_codex_approval_review_works_until_it_hands_the_decision_to_the_user() {
    let codex = tempfile::tempdir().unwrap();
    let command = vec![
        "/usr/bin/env".to_string(),
        format!("CODEX_HOME={}", codex.path().display()),
        "ACME_REVIEW=1".to_string(),
        CODEX.to_string(),
    ];
    let mut screen = Screen::of(hooked(codex.path(), command));
    screen.press('n');
    screen.wait_for_all(&[&titled(State::Working), "Reviewing approval request"]);
    told(codex.path(), "PermissionRequest");

    let shown = screen.wait_for_stable();
    assert!(shown.contains(&titled(State::Working)), "{shown}");
    assert!(!shown.contains(hook::WAITING_FOR), "{shown}");

    screen.prefixed('l');
    screen.press('d');
    screen.wait_for_all(&[
        "Approve this action?",
        &titled(State::Blocked),
        hook::WAITING_FOR,
    ]);
}

#[test]
fn a_waiting_codex_card_whose_pane_runs_a_command_keeps_the_working_dot() {
    let codex = tempfile::tempdir().unwrap();
    let mut screen = Screen::of(screened(codex.path(), WORKING_SCREEN));
    screen.press('n');
    screen.wait_for_all(&[&titled(State::Working), "Working ("]);

    told(codex.path(), "PermissionRequest");

    let shown = settled(&mut screen, |shown| shown.contains(&titled(State::Blocked)));
    assert!(shown.contains(&titled(State::Working)), "{shown}");
    assert!(!shown.contains(hook::WAITING_FOR), "{shown}");
}

#[test]
fn a_waiting_codex_card_whose_pane_runs_a_command_keeps_its_turns_age() {
    let codex = tempfile::tempdir().unwrap();
    let mut screen = Screen::of(screened(codex.path(), WORKING_SCREEN));
    screen.press('n');
    screen.wait_for_all(&[&titled(State::Working), "Working ("]);

    told(codex.path(), "PermissionRequest");

    let shown = settled(&mut screen, |shown| !card_line(shown).ends_with("<1m"));
    assert!(card_line(&shown).ends_with("<1m"), "{shown}");
}

#[test]
fn a_waiting_codex_card_whose_pane_shows_codexs_approval_prompt_shows_waiting() {
    let codex = tempfile::tempdir().unwrap();
    let mut screen = Screen::of(screened(codex.path(), PROMPT_SCREEN));
    screen.press('n');
    screen.wait_for_all(&[&titled(State::Working), "Would you like to run"]);

    told(codex.path(), "PermissionRequest");

    let waiting = titled(State::Blocked);
    let shown = screen.wait_until(&waiting, |shown| {
        below(shown, &waiting).contains(hook::WAITING_FOR)
    });
    assert_eq!(below(&shown, &waiting), hook::WAITING_FOR);
}

#[test]
fn a_waiting_codex_card_whose_pane_shows_codexs_patch_prompt_shows_waiting() {
    let codex = tempfile::tempdir().unwrap();
    let mut screen = Screen::of(screened(codex.path(), PATCH_SCREEN));
    screen.press('n');
    screen.wait_for_all(&[&titled(State::Working), "make the following edits"]);

    told(codex.path(), "PermissionRequest");

    let waiting = titled(State::Blocked);
    let shown = screen.wait_until(&waiting, |shown| {
        below(shown, &waiting).contains(hook::WAITING_FOR)
    });
    assert_eq!(below(&shown, &waiting), hook::WAITING_FOR);
}

#[test]
fn a_codex_session_waiting_on_a_permission_shows_the_waiting_dot_and_what_it_waits_for() {
    let codex = tempfile::tempdir().unwrap();
    let mut screen = Screen::of(hooked_app(codex.path()));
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
fn a_codex_permission_request_keeps_the_working_dot_until_its_grace_ends() {
    let codex = tempfile::tempdir().unwrap();
    let frozen = Rc::new(Cell::new(None));
    let clock = Rc::clone(&frozen);
    let app = hooked_app(codex.path()).with_codex_clock(Box::new(move || {
        clock.get().unwrap_or_else(SystemTime::now)
    }));
    let mut screen = Screen::of(app);
    screen.press('n');
    screen.wait_for(&titled(State::Working));
    told(codex.path(), "PermissionRequest");
    let asked = SystemTime::now();
    frozen.set(Some(asked));

    let shown = settled(&mut screen, |shown| shown.contains(&titled(State::Blocked)));
    assert!(shown.contains(&titled(State::Working)), "{shown}");
    assert!(!shown.contains(hook::WAITING_FOR), "{shown}");

    frozen.set(Some(asked + hook::GRACE));

    let waiting = titled(State::Blocked);
    let shown = screen.wait_until(&waiting, |shown| {
        below(shown, &waiting).contains(hook::WAITING_FOR)
    });
    assert_eq!(below(&shown, &waiting), hook::WAITING_FOR);
}

#[test]
fn a_codex_permission_request_timed_after_the_clock_shows_waiting() {
    let codex = tempfile::tempdir().unwrap();
    let app = hooked_app(codex.path()).with_codex_clock(Box::new(|| UNIX_EPOCH));
    let mut screen = Screen::of(app);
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
fn a_codex_permission_request_written_while_harbour_reads_keeps_the_working_dot() {
    let codex = tempfile::tempdir().unwrap();
    let asking = Rc::new(Cell::new(None));
    let clock = Rc::clone(&asking);
    let folder = codex.path().to_path_buf();
    let app = hooked_app(codex.path()).with_codex_clock(Box::new(move || {
        let now = SystemTime::now();
        if let Some(times) = clock.get() {
            told(&folder, "PermissionRequest");
            clock.set(Some(times + 1));
        }
        now
    }));
    let mut screen = Screen::of(app);
    screen.press('n');
    screen.wait_for(&titled(State::Working));

    asking.set(Some(0));

    let shown = settled(&mut screen, |shown| shown.contains(&titled(State::Blocked)));
    assert!(asking.get() > Some(1));
    assert!(shown.contains(&titled(State::Working)), "{shown}");
    assert!(!shown.contains(hook::WAITING_FOR), "{shown}");
}

#[test]
fn a_codex_session_goes_back_to_its_rollouts_dot_once_the_wait_ends() {
    let codex = tempfile::tempdir().unwrap();
    let mut screen = Screen::of(hooked_app(codex.path()));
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
    let mut screen = Screen::of(hooked_app(codex.path()));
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
    let mut screen = Screen::of(hooked_app(codex.path()));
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
    let mut screen = Screen::of(hooked_app(codex.path()));

    screen.press('n');

    screen.wait_for(&titled(State::Working));
    let written = installed(&mut screen, &config(codex.path()));
    assert!(written.contains(hook::COMMAND), "{written}");
}

#[test]
fn a_hook_removed_while_harbour_runs_is_installed_at_the_next_codex_start() {
    let codex = tempfile::tempdir().unwrap();
    let silent = "echo 'acme codex ready'; exec sleep 600";
    let mut screen = Screen::of(scripted_app(codex.path(), silent));
    screen.press('n');
    screen.wait_for("acme codex ready");
    fs::write(config(codex.path()), "model = \"acme-1\"\n").unwrap();

    screen.press('n');

    screen.wait_for(&format!(
        "{} {} 2",
        State::Unknown.glyph(),
        crate::directory()
    ));
    let written = installed(&mut screen, &config(codex.path()));
    assert!(written.contains(hook::COMMAND), "{written}");
}

#[test]
fn a_claude_code_session_leaves_codexs_config_alone() {
    let codex = tempfile::tempdir().unwrap();
    let command = vec![
        CODEX_SH.to_string(),
        "-c".to_string(),
        "echo 'acme claude ready'; exec sleep 600".to_string(),
    ];
    let app = with_hooks(codex.path(), App::new(command));
    let mut screen = Screen::of(app);

    screen.press('n');

    screen.wait_for("acme claude ready");
    assert!(!config(codex.path()).exists());
}

#[test]
fn a_hook_that_cannot_be_installed_says_why_on_the_message_line() {
    let codex = tempfile::tempdir().unwrap();
    fs::write(config(codex.path()), "hooks = 1\n").unwrap();
    let app = hooked_app(codex.path()).with_sidebar_width(100);
    let mut screen = Screen::wide(app);

    screen.press('n');

    let reason = hook::check(&config(codex.path())).unwrap_err();
    let message = hook::not_installed(&reason);
    let words: Vec<&str> = message.split(' ').collect();
    let shown = screen.wait_until(&message, |shown| in_order(shown, &words));
    assert!(in_order(&shown, &words), "{shown}");
}

#[test]
fn a_hook_that_cannot_be_installed_says_so_once_a_run() {
    let codex = tempfile::tempdir().unwrap();
    fs::write(config(codex.path()), "hooks = 1\n").unwrap();
    let app = scripted_app(codex.path(), "echo 'acme codex ready'; exec sleep 600")
        .with_sidebar_width(100);
    let mut screen = Screen::wide(app);
    let message = hook::not_installed(&hook::check(&config(codex.path())).unwrap_err());
    let words: Vec<&str> = message.split(' ').collect();
    screen.press('n');
    screen.wait_until(&message, |shown| in_order(shown, &words));

    screen.press('n');

    let second = format!("{} 2", crate::directory());
    let shown = screen.wait_for(&second);
    assert!(!in_order(&shown, &words), "{shown}");
}

#[test]
fn an_older_codex_gets_no_hook() {
    let codex = tempfile::tempdir().unwrap();
    let command = vec![
        "/usr/bin/env".to_string(),
        "ACME_CODEX_VERSION=0.150.0".to_string(),
        CODEX_SH.to_string(),
        "-c".to_string(),
        "echo 'acme codex ready'; exec sleep 600".to_string(),
    ];
    let mut screen = Screen::of(hooked(codex.path(), command));

    screen.press('n');

    screen.wait_for("acme codex ready");
    assert!(!config(codex.path()).exists());
}

#[test]
fn codex_is_asked_its_version_once_a_run() {
    let codex = tempfile::tempdir().unwrap();
    let log = codex.path().join("asked");
    let command = vec![
        "/usr/bin/env".to_string(),
        format!("ACME_VERSION_LOG={}", log.display()),
        CODEX_SH.to_string(),
        "-c".to_string(),
        "echo 'acme codex ready'; exec sleep 600".to_string(),
    ];
    let mut screen = Screen::of(hooked(codex.path(), command));
    screen.press('n');
    screen.wait_for("acme codex ready");

    screen.press('n');

    screen.wait_for(&format!("{} 2", crate::directory()));
    assert_eq!(fs::read_to_string(&log).unwrap(), "asked\n");
}

#[test]
fn a_codex_slow_to_say_its_version_does_not_hold_harbour_up() {
    let codex = tempfile::tempdir().unwrap();
    let mut screen = Screen::of(hanging_once(codex.path()));
    let began = Instant::now();

    screen.press('n');

    screen.wait_for("acme codex ready");
    assert!(began.elapsed() < deadline());
}

#[test]
fn a_codex_that_did_not_say_its_version_in_time_is_asked_again_at_the_next_start() {
    let codex = tempfile::tempdir().unwrap();
    let mut screen = Screen::of(hanging_once(codex.path()));
    screen.press('n');
    screen.wait_for("acme codex ready");
    sleep(VERSION_PATIENCE + FILE_CLOCK_TICK);
    screen.draw();

    screen.press('n');

    let written = installed(&mut screen, &config(codex.path()));
    assert!(written.contains(hook::COMMAND), "{written}");
}

pub(crate) fn installed(screen: &mut Screen, config: &Path) -> String {
    let until = Instant::now() + 5 * deadline();
    loop {
        screen.draw();
        let written = fs::read_to_string(config).unwrap_or_default();
        if written.contains(hook::COMMAND) {
            return written;
        }
        assert!(
            Instant::now() < until,
            "no hook in {}: {written}",
            config.display()
        );
        sleep(Duration::from_millis(20));
    }
}

fn hanging_once(codex: &Path) -> App {
    let marker = codex.join("hung");
    let command = vec![
        "/usr/bin/env".to_string(),
        format!("ACME_VERSION_HANG_ONCE={}", marker.display()),
        CODEX_SH.to_string(),
        "-c".to_string(),
        "echo 'acme codex ready'; exec sleep 600".to_string(),
    ];
    hooked(codex, command)
}

fn scripted_app(codex: &Path, text: &str) -> App {
    hooked(
        codex,
        vec![CODEX_SH.to_string(), "-c".to_string(), text.to_string()],
    )
}

fn hooked_app(codex: &Path) -> App {
    let command = vec![
        "/usr/bin/env".to_string(),
        format!("CODEX_HOME={}", codex.display()),
        CODEX.to_string(),
    ];
    hooked(codex, command)
}

fn screened(codex: &Path, screen: &str) -> App {
    let command = vec![
        "/usr/bin/env".to_string(),
        format!("CODEX_HOME={}", codex.display()),
        format!("ACME_SCREEN={screen}"),
        CODEX.to_string(),
    ];
    hooked(codex, command)
}

fn hooked(codex: &Path, command: Vec<String>) -> App {
    let app = App::new(command.clone()).with_agents(vec![(Agent::Codex, command)]);
    with_hooks(codex, app)
}

fn with_hooks(codex: &Path, app: App) -> App {
    app.with_rollouts(codex.join("sessions"))
        .with_codex_hooks(config(codex), statuses(codex))
        .with_codex_clock(Box::new(|| SystemTime::now() + hook::GRACE))
}

fn config(codex: &Path) -> PathBuf {
    hook::config_file(codex)
}

fn statuses(codex: &Path) -> PathBuf {
    codex.join("acme-state/codex")
}

fn card_line(shown: &str) -> String {
    shown
        .lines()
        .map(crate::inside)
        .find(|line| line.contains(TITLE))
        .unwrap_or_default()
        .trim_end()
        .to_string()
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
