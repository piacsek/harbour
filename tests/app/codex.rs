use std::fs;
use std::path::Path;
use std::thread::sleep;
use std::time::Duration;

use harbour::agent::Agent;
use harbour::app::App;
use harbour::editor::Program;
use harbour::state::State;
use ratatui::style::Color;

use crate::{Screen, directory, home, script, settled};

const FILE_CLOCK_TICK: Duration = Duration::from_millis(100);
const FIRST: &str = "0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d";
const SECOND: &str = "5e6f7a8b-9c0d-4e1f-a2b3-c4d5e6f7a8b9";
const SCREENS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/codex-screens");
const CODEX_AGENT: &str = concat!(
    "exec '",
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/codex-agent.sh'"
);

#[test]
fn a_codex_rollout_with_no_visible_turn_line_can_still_show_work() {
    let codex = tempfile::tempdir().unwrap();
    let program = "echo '• Working (12s • esc to interrupt)'; echo '› Ask Codex'; exec sleep 600";
    let mut screen = Screen::of(codex_app(codex.path(), program));
    screen.press('n');
    screen.wait_for("› Ask Codex");
    rollout(codex.path(), FIRST, "acme long turn");

    screen.wait_for("acme long turn");
    let shown = screen.wait_for_stable();
    assert!(
        shown.contains(&format!("{} acme long turn", State::Working.glyph())),
        "{shown}"
    );
}

#[test]
fn a_codex_pane_running_a_command_shows_work() {
    let codex = tempfile::tempdir().unwrap();
    let program = format!("cat '{SCREENS}/working.txt'; exec sleep 600");
    let mut screen = Screen::of(codex_app(codex.path(), &program));
    screen.press('n');
    screen.wait_for("Working (");

    let shown = screen.wait_for_stable();

    assert!(
        shown.contains(&format!("{} {} 1", State::Working.glyph(), directory())),
        "{shown}"
    );
}

#[test]
fn a_codex_pane_asking_for_approval_is_not_current_activity() {
    let codex = tempfile::tempdir().unwrap();
    let program = format!("cat '{SCREENS}/approval-prompt.txt'; exec sleep 600");
    let mut screen = Screen::of(codex_app(codex.path(), &program));
    screen.press('n');
    screen.wait_for("Would you like to run");

    let shown = screen.wait_for_stable();

    assert!(
        shown.contains(&format!("{} {} 1", State::Unknown.glyph(), directory())),
        "{shown}"
    );
}

#[test]
fn a_finished_reply_after_a_working_line_is_not_current_activity() {
    let codex = tempfile::tempdir().unwrap();
    let program = "echo '• Working (12s • esc to interrupt)'; echo 'Done'; echo '› Ask Codex'; exec sleep 600";
    let mut screen = Screen::of(codex_app(codex.path(), program));
    screen.press('n');
    screen.wait_for("› Ask Codex");

    let shown = screen.wait_for_stable();

    assert!(
        shown.contains(&format!("{} {} 1", State::Unknown.glyph(), directory())),
        "{shown}"
    );
}

#[test]
fn an_unmatched_codex_card_works_only_while_the_pane_shows_the_working_indicator() {
    let codex = tempfile::tempdir().unwrap();
    let program = r"echo '• Working (3m 47s • esc to interrupt)'; echo '  └ Tip: acme'; echo '› Ask Codex'; dd bs=1 count=1 >/dev/null 2>&1; printf '\033[2J\033[H› Ask Codex'; exec sleep 600";
    let mut screen = Screen::of(codex_app(codex.path(), program));
    screen.press('n');

    screen.wait_for(&format!("{} {} 1", State::Working.glyph(), directory()));
    assert_eq!(screen.cell(3, 2).fg, Color::Yellow);
    screen.prefixed('l');
    screen.press('d');

    screen.wait_for(&format!("{} {} 1", State::Unknown.glyph(), directory()));
}

#[test]
fn a_codex_session_shows_its_rollouts_title_and_works_once_its_task_starts() {
    let codex = tempfile::tempdir().unwrap();
    let mut screen = Screen::of(codex_app(codex.path(), CODEX_AGENT));
    screen.press('n');

    let shown = screen.wait_for("● Fix the flaky login test");

    assert!(shown.contains("● Fix the flaky login test"), "{shown}");
    assert_eq!(screen.cell(3, 2).fg, Color::Yellow);
}

#[test]
fn a_codex_session_names_codex_on_the_pane_border() {
    let codex = tempfile::tempdir().unwrap();
    let mut screen = Screen::of(codex_app(codex.path(), CODEX_AGENT));
    screen.press('n');

    let shown = screen.wait_for("acme codex ready");

    assert!(shown.contains(" codex | acme-edit"), "{shown}");
    assert!(!shown.contains(" claude "), "{shown}");
}

#[test]
fn a_codex_session_without_a_rollout_yet_has_the_unknown_dot() {
    let codex = tempfile::tempdir().unwrap();
    let silent = "echo 'acme codex ready'; exec sleep 600";
    let mut screen = Screen::of(codex_app(codex.path(), silent));
    screen.press('n');

    screen.wait_for("acme codex ready");
    let shown = screen.wait_for_stable();

    let unknown = format!("{} {} 1", State::Unknown.glyph(), directory());
    assert!(shown.contains(&unknown), "{shown}");
}

#[test]
fn two_codex_sessions_in_one_directory_each_follow_their_own_rollout() {
    let codex = tempfile::tempdir().unwrap();
    let first = codex.path().join("first");
    let numbered = format!(
        "if mkdir '{first}' 2>/dev/null; then n=1; else n=2; fi; \
         ACME_TITLE=\"acme task $n\" {CODEX_AGENT}",
        first = first.display()
    );
    let mut screen = Screen::of(codex_app(codex.path(), &numbered));
    screen.press('n');
    screen.wait_for("acme task 1");
    screen.press('n');

    let shown = screen.wait_for("acme task 2");

    assert!(
        row_of(&shown, "acme task 1") < row_of(&shown, "acme task 2"),
        "{shown}"
    );
}

#[test]
fn rollouts_written_together_go_to_the_cards_in_the_order_they_started() {
    let codex = tempfile::tempdir().unwrap();
    let silent = "echo 'acme codex ready'; exec sleep 600";
    let mut screen = Screen::of(codex_app(codex.path(), silent));
    screen.press('n');
    screen.press('n');
    screen.wait_for("acme codex ready");
    rollout(codex.path(), FIRST, "acme earlier card");
    sleep(FILE_CLOCK_TICK);
    rollout(codex.path(), SECOND, "acme later card");

    let shown = screen.wait_for_all(&["acme earlier card", "acme later card"]);

    assert!(
        row_of(&shown, "acme earlier card") < row_of(&shown, "acme later card"),
        "{shown}"
    );
}

#[test]
fn a_card_moved_above_an_earlier_one_still_gets_the_later_rollout() {
    let codex = tempfile::tempdir().unwrap();
    let silent = "echo 'acme codex ready'; exec sleep 600";
    let mut screen = Screen::of(codex_app(codex.path(), silent));
    screen.press('n');
    screen.press('n');
    screen.wait_for("acme codex ready");
    screen.press('K');
    rollout(codex.path(), FIRST, "acme earlier card");
    sleep(FILE_CLOCK_TICK);
    rollout(codex.path(), SECOND, "acme later card");

    let shown = screen.wait_for_all(&["acme earlier card", "acme later card"]);

    assert!(
        row_of(&shown, "acme later card") < row_of(&shown, "acme earlier card"),
        "{shown}"
    );
}

#[test]
fn a_new_conversation_in_a_codex_card_shows_its_newer_rollout() {
    let codex = tempfile::tempdir().unwrap();
    let silent = "echo 'acme codex ready'; exec sleep 600";
    let mut screen = Screen::of(codex_app(codex.path(), silent));
    screen.press('n');
    screen.wait_for("acme codex ready");
    rollout(codex.path(), FIRST, "acme first conversation");
    screen.wait_for("acme first conversation");
    sleep(FILE_CLOCK_TICK);
    rollout(codex.path(), SECOND, "acme second conversation");

    let shown = screen.wait_until("the second conversation alone", |shown| {
        shown.contains("acme second conversation") && !shown.contains("acme first conversation")
    });

    assert!(shown.contains("acme second conversation"), "{shown}");
    assert!(!shown.contains("acme first conversation"), "{shown}");
}

#[test]
fn a_card_left_alone_by_a_removed_card_keeps_its_own_rollout() {
    let codex = tempfile::tempdir().unwrap();
    let silent = "echo 'acme codex ready'; exec sleep 600";
    let mut screen = Screen::of(codex_app(codex.path(), silent));
    screen.press('n');
    screen.press('n');
    screen.wait_for("acme codex ready");
    rollout(codex.path(), FIRST, "acme earlier card");
    sleep(FILE_CLOCK_TICK);
    rollout(codex.path(), SECOND, "acme later card");
    screen.wait_for_all(&["acme earlier card", "acme later card"]);

    screen.press('X');
    screen.wait_for("End and remove");
    screen.press('y');

    let shown = settled(&mut screen, |shown| shown.contains("acme later card"));
    assert!(shown.contains("acme earlier card"), "{shown}");
    assert!(!shown.contains("acme later card"), "{shown}");
}

#[test]
fn a_card_left_alone_by_a_tidied_card_keeps_its_own_rollout() {
    let codex = tempfile::tempdir().unwrap();
    let go = codex.path().join("go");
    let first = codex.path().join("first");
    let ending = format!(
        "echo 'acme codex ready'; mkdir '{first}' 2>/dev/null && exec sleep 600; \
         while [ ! -e '{go}' ]; do sleep 0.05; done; exit 0",
        first = first.display(),
        go = go.display()
    );
    let app = codex_app(codex.path(), &ending)
        .with_tidy_after(Duration::from_millis(100))
        .with_tidy_every(Duration::from_millis(50));
    let mut screen = Screen::of(app);
    screen.press('n');
    screen.press('n');
    screen.wait_for("acme codex ready");
    rollout(codex.path(), FIRST, "acme earlier card");
    sleep(FILE_CLOCK_TICK);
    rollout(codex.path(), SECOND, "acme later card");
    screen.wait_for_all(&["acme earlier card", "acme later card"]);
    screen.press('k');
    fs::write(&go, "").unwrap();

    screen.wait_until("the exited card tidied", |shown| {
        !shown.contains("acme later card")
    });

    let shown = settled(&mut screen, |shown| shown.contains("acme later card"));
    assert!(shown.contains("acme earlier card"), "{shown}");
    assert!(!shown.contains("acme later card"), "{shown}");
}

#[test]
fn usage_with_only_codex_on_path_says_codex_has_no_report() {
    let codex = tempfile::tempdir().unwrap();
    let mut screen = Screen::of(codex_app(codex.path(), CODEX_AGENT));

    screen.prefixed('u');

    let shown = screen.draw();
    assert!(shown.contains("Codex has no usage report"), "{shown}");
}

#[test]
fn the_demo_shows_its_codex_card_working() {
    let scratch = tempfile::tempdir().unwrap();
    let registry = harbour::demo::Registry::create_in(scratch.path()).unwrap();
    let mut screen = Screen::wide(App::demo(registry.path().to_path_buf()));
    screen.prefixed('9');

    let shown = screen.wait_for("● Add a --json flag to acme-cli");

    assert!(shown.contains("● Add a --json flag to acme-cli"), "{shown}");
}

fn codex_app(codex: &Path, program: &str) -> App {
    let command = format!("export CODEX_HOME='{}'; {program}", codex.display());
    App::new(script("exec sleep 600"))
        .with_agents(vec![(Agent::Codex, script(&command))])
        .with_rollouts(codex.join("sessions"))
        .with_editor(Program::new("acme-edit", script("exec sleep 600")))
}

fn row_of(shown: &str, title: &str) -> usize {
    shown
        .lines()
        .position(|line| crate::inside(line).contains(title))
        .unwrap()
}

fn rollout(codex: &Path, id: &str, title: &str) {
    let day = codex.join("sessions/2026/12/04");
    fs::create_dir_all(&day).unwrap();
    let cwd = fs::canonicalize(home()).unwrap();
    let meta = serde_json::json!({
        "type": "session_meta",
        "payload": {"id": id, "cwd": cwd.display().to_string(), "source": "cli"},
    });
    let user = serde_json::json!({
        "type": "event_msg",
        "payload": {
            "type": "item_completed",
            "item": {"type": "UserMessage", "content": [{"type": "text", "text": title}]},
        },
    });
    fs::write(
        day.join(format!("rollout-2026-12-04T09-15-00-{id}.jsonl")),
        format!("{meta}\n{user}\n"),
    )
    .unwrap();
}
