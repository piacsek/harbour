use std::path::Path;

use harbour::agent::Agent;
use harbour::app::App;
use harbour::editor::Program;
use harbour::state::State;
use ratatui::style::Color;

use crate::{Screen, directory, script};

const CODEX_AGENT: &str = concat!(
    "exec '",
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/codex-agent.sh'"
);

#[test]
fn a_codex_session_shows_its_rollouts_title_and_works_once_its_task_starts() {
    let codex = tempfile::tempdir().unwrap();
    let mut screen = Screen::of(codex_app(codex.path(), CODEX_AGENT));
    screen.press('n');

    let shown = screen.wait_for("● Fix the flaky login test");

    assert!(shown.contains("● Fix the flaky login test"), "{shown}");
    assert_eq!(screen.cell(3, 1).fg, Color::Yellow);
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
         sleep 1; ACME_TITLE=\"acme task $n\" {CODEX_AGENT}",
        first = first.display()
    );
    let mut screen = Screen::of(codex_app(codex.path(), &numbered));
    screen.press('n');
    screen.press('n');

    let shown = screen.wait_for_all(&["acme task 1", "acme task 2"]);

    assert!(shown.contains("acme task 1"), "{shown}");
    assert!(shown.contains("acme task 2"), "{shown}");
}

#[test]
fn usage_under_codex_says_codex_has_no_report() {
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
    App::new(script(&command))
        .with_agent(Agent::Codex)
        .with_rollouts(codex.join("sessions"))
        .with_editor(Program::new("acme-edit", script("exec sleep 600")))
}
