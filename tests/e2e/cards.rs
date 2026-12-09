use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use harbour::agent::codex::hook;
use harbour::facts::{self, Colors, Kind};
use harbour::memory::{Memory, Remembered};
use harbour::state::State;
use harbour::tui::SESSION_COMMAND;
use harbour::{demo, footer, new_session};

use super::{AGENT, Server, in_order, tools};
use crate::sidebar_name;

const CODEX_AGENT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/codex-bin/codex"
);

const RESUMABLE_AGENT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/resumable-agent.sh"
);

#[test]
#[ignore]
fn the_demo_shows_the_last_prompt_of_its_working_session_once_another_card_is_selected() {
    let home = tempfile::tempdir().unwrap();
    let server = Server::start("demo-prompt", 160, 26);
    server.run(home.path(), &[], &["--demo"]);
    server.wait_for_screen("permission prompt");

    server.send_keys(&["j"]);

    let screen = server.wait_until("the blocked pane and the working card's prompt", |screen| {
        screen.contains("Do you want to proceed?")
            && line_below(screen, "● Fix the flaky retry test")
                .contains("fix the flaky retry test in acme/api")
    });
    let prompt = line_below(&screen, "● Fix the flaky retry test");
    assert!(
        prompt.contains("fix the flaky retry test in acme/api"),
        "{screen}"
    );
}

#[test]
#[ignore]
fn the_demo_shows_a_codex_card_beside_claude_codes() {
    let home = tempfile::tempdir().unwrap();
    let server = Server::start("demo-codex", 160, 40);
    server.run(home.path(), &[], &["--demo"]);

    let screen = server.wait_for_screen("Add a --json flag to acme-cli");

    assert!(
        screen.contains("● Add a --json flag to acme-cli"),
        "{screen}"
    );
}

#[test]
#[ignore]
fn with_only_codex_on_path_n_starts_codex_and_shows_its_rollouts_title() {
    let home = tempfile::tempdir().unwrap();
    let codex = home.path().join("acme-codex");
    codex_on_path(home.path());
    let server = Server::start("codex", 160, 20);
    server.run(
        home.path(),
        &[("CODEX_HOME", &codex.display().to_string())],
        &[],
    );
    server.wait_for_screen("press n to start one");

    server.send_keys(&["n"]);

    let screen = server.wait_for_screen("● Fix the flaky login test");
    assert!(screen.contains("● Fix the flaky login test"), "{screen}");
}

#[test]
#[ignore]
fn with_both_agents_on_path_n_asks_which_and_starts_codex() {
    let home = tempfile::tempdir().unwrap();
    let codex = home.path().join("acme-codex");
    codex_on_path(home.path());
    std::os::unix::fs::symlink(AGENT, Path::new(&tools(home.path())).join("claude")).unwrap();
    let server = Server::start("new-session", 160, 24);
    server.run(
        home.path(),
        &[("CODEX_HOME", &codex.display().to_string())],
        &[],
    );
    server.wait_for_screen("press n to start one");
    server.send_keys(&["n"]);
    let window = server.wait_for_screen(new_session::TITLE.trim());
    assert!(in_order(&window, &["claude", "codex"]), "{window}");

    server.send_keys(&["j", "l"]);
    server.wait_for_screen("h l");
    server.send_keys(&["k", "l"]);

    let screen = server.wait_for_screen("● Fix the flaky login test");
    assert!(screen.contains("● Fix the flaky login test"), "{screen}");
    let last = std::fs::read_to_string(home.path().join(".local/state/harbour/agent")).unwrap();
    assert_eq!(last, "codex\n");
}

#[test]
#[ignore]
fn a_recent_directory_from_an_earlier_run_starts_a_session_there() {
    let home = tempfile::tempdir().unwrap();
    let web = home.path().join("acme-web");
    std::fs::create_dir(&web).unwrap();
    let state = home.path().join(".local/state/harbour");
    std::fs::create_dir_all(&state).unwrap();
    std::fs::write(state.join("directories"), format!("{}\n", web.display())).unwrap();
    codex_on_path(home.path());
    std::os::unix::fs::symlink(AGENT, Path::new(&tools(home.path())).join("claude")).unwrap();
    let server = Server::start("recent-directory", 160, 24);
    server.run(home.path(), &[], &[]);
    server.wait_for_screen("press n to start one");
    server.send_keys(&["n"]);
    server.wait_for_screen("~/acme-web");

    server.send_keys(&["j", "Enter"]);

    let screen = server.wait_for_screen("acme agent in acme-web");
    assert!(screen.contains("acme agent in acme-web"), "{screen}");
}

#[test]
#[ignore]
fn a_codex_session_asking_for_a_permission_shows_it_waits_through_harbours_hook() {
    let home = tempfile::tempdir().unwrap();
    let codex = home.path().join("acme-codex");
    let server = Server::start("codex-hook", 160, 20);
    server.run(
        home.path(),
        &[
            (SESSION_COMMAND, CODEX_AGENT),
            ("CODEX_HOME", &codex.display().to_string()),
            ("ACME_PERMISSION", "1"),
        ],
        &[],
    );
    server.wait_for_screen("press n to start one");

    server.send_keys(&["n"]);

    let waiting = format!("{} Fix the flaky login test", State::Blocked.glyph());
    let screen = server.wait_for_screen_all(&[&waiting, hook::WAITING_FOR]);
    assert!(
        in_order(&screen, &[&waiting, hook::WAITING_FOR]),
        "{screen}"
    );
}

#[test]
#[ignore]
fn a_codex_session_comes_back_stopped_after_quitting_and_resumes_on_its_rollout() {
    let home = tempfile::tempdir().unwrap();
    let codex = home.path().join("acme-codex").display().to_string();
    codex_on_path(home.path());
    let env = [("CODEX_HOME", codex.as_str())];
    let server = Server::start("codex-resume", 160, 20);
    server.run(home.path(), &env, &[]);
    server.wait_for_screen("press n to start one");
    server.send_keys(&["n"]);
    let started = server.wait_for_screen("● Fix the flaky login test");
    assert!(started.contains("● Fix the flaky login test"), "{started}");
    server.send_keys(&["C-/", "q"]);
    server.wait_for_screen("Quit? y/n");
    server.send_keys(&["y"]);
    let quit = server.wait_for_screen("harbour exited 0");
    assert!(quit.contains("harbour exited 0"), "{quit}");

    server.run(home.path(), &env, &[]);
    let stopped = server.wait_for_screen("Enter resumes it");
    assert!(stopped.contains("Fix the flaky login test"), "{stopped}");
    server.send_keys(&["Enter"]);

    let resumed = server.wait_for_screen_all(&["acme codex resumed", "● Fix the flaky login test"]);
    assert!(resumed.contains("● Fix the flaky login test"), "{resumed}");
}

#[test]
#[ignore]
fn a_remembered_codex_session_stays_away_while_codex_is_not_on_path() {
    let home = tempfile::tempdir().unwrap();
    let codex = home.path().join("acme-codex").display().to_string();
    codex_on_path(home.path());
    let env = [("CODEX_HOME", codex.as_str())];
    let server = Server::start("codex-gone", 160, 20);
    server.run(home.path(), &env, &[]);
    server.wait_for_screen("press n to start one");
    server.send_keys(&["n"]);
    server.wait_for_screen("● Fix the flaky login test");
    server.send_keys(&["C-/", "q"]);
    server.wait_for_screen("Quit? y/n");
    server.send_keys(&["y"]);
    server.wait_for_screen("harbour exited 0");
    std::fs::remove_file(Path::new(&tools(home.path())).join("codex")).unwrap();

    server.run(home.path(), &env, &[]);

    let shown = server.wait_for_screen("press n to start one");
    assert!(!shown.contains("Fix the flaky login test"), "{shown}");
}

#[test]
#[ignore]
fn the_prefix_then_r_renames_the_selected_card() {
    let home = tempfile::tempdir().unwrap();
    let server = Server::start("rename", 160, 26);
    server.run(home.path(), &[], &["--demo"]);
    server.wait_for_screen("permission prompt");

    server.send_keys(&["C-/", "r"]);
    server.wait_for_screen_all(&[" rename ", "Title: "]);
    let erased = vec!["BSpace"; 40];
    server.send_keys(&erased);
    server.send_keys(&["acme deploy", "Enter"]);

    let screen = server.wait_for_screen_showing_without("acme deploy", "Title: ");
    assert!(screen.contains("acme deploy"), "{screen}");
}

#[test]
#[ignore]
fn a_home_directory_kept_in_git_is_not_the_repository_of_a_folder_below_it() {
    let home = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(home.path().join(".git")).unwrap();
    std::fs::write(
        home.path().join(".git/HEAD"),
        "ref: refs/heads/acme-dotfiles\n",
    )
    .unwrap();
    let server = Server::start("home-repository", 160, 20);
    server.run(home.path(), &[(SESSION_COMMAND, AGENT)], &[]);
    server.wait_for_screen("press n to start one");

    server.send_keys(&["n"]);

    let screen = server.wait_for_screen("acme-api 1");
    assert!(screen.contains("acme-api 1"), "{screen}");
    assert!(!screen.contains("acme-dotfiles"), "{screen}");
}

#[test]
#[ignore]
fn capital_x_answered_yes_ends_a_running_session_and_removes_its_card() {
    let home = tempfile::tempdir().unwrap();
    let server = Server::start("close", 160, 20);
    server.run(home.path(), &[(SESSION_COMMAND, AGENT)], &[]);
    server.wait_for_screen("press n to start one");
    server.send_keys(&["n"]);
    server.wait_for_screen("acme-api 1");
    server.send_keys(&["X"]);
    server.wait_for_screen("End and remove? y/n");

    server.send_keys(&["y"]);

    let screen = server.wait_for_screen("press n to start one");
    assert!(!screen.contains("acme-api 1"), "{screen}");
    assert!(!screen.contains("exited"), "{screen}");
}

#[test]
#[ignore]
fn a_session_comes_back_stopped_after_quitting_and_resumes_with_enter() {
    let home = tempfile::tempdir().unwrap();
    let config = tempfile::tempdir().unwrap();
    let config_dir = config.path().display().to_string();
    let env = [
        (SESSION_COMMAND, RESUMABLE_AGENT),
        ("CLAUDE_CONFIG_DIR", config_dir.as_str()),
    ];
    let server = Server::start("resume", 160, 20);
    server.run(home.path(), &env, &[]);
    let empty = server.wait_for_screen("press n to start one");
    assert!(empty.contains("press n to start one"), "{empty}");
    server.send_keys(&["n"]);
    let started = server.wait_for_screen_all(&["acme agent started", "Fix the flaky login test"]);
    assert!(started.contains("Fix the flaky login test"), "{started}");
    server.send_keys(&["C-/", "q"]);
    let asked = server.wait_for_screen("Quit? y/n");
    assert!(
        asked.contains("Conversations come back stopped."),
        "{asked}"
    );
    server.send_keys(&["y"]);
    let quit = server.wait_for_screen("harbour exited 0");
    assert!(quit.contains("harbour exited 0"), "{quit}");

    server.run(home.path(), &env, &[]);
    let stopped = server.wait_for_screen("Enter resumes it");
    assert!(stopped.contains("Fix the flaky login test"), "{stopped}");
    server.send_keys(&["Enter"]);

    let resumed = server.wait_for_screen("acme agent resumed 0f1e2d3c-4b5a-6978-8a9b-0c1d2e3f4a5b");
    assert!(
        resumed.contains("acme agent resumed 0f1e2d3c-4b5a-6978-8a9b-0c1d2e3f4a5b"),
        "{resumed}"
    );
}

#[test]
#[ignore]
fn a_conversation_comes_back_only_under_the_claude_code_configuration_it_was_made_in() {
    let home = tempfile::tempdir().unwrap();
    let work = tempfile::tempdir().unwrap();
    let personal = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(personal.path().join("projects")).unwrap();
    let work_dir = work.path().display().to_string();
    let personal_dir = personal.path().display().to_string();
    let at_work = [
        (SESSION_COMMAND, RESUMABLE_AGENT),
        ("CLAUDE_CONFIG_DIR", work_dir.as_str()),
    ];
    let at_home = [
        (SESSION_COMMAND, RESUMABLE_AGENT),
        ("CLAUDE_CONFIG_DIR", personal_dir.as_str()),
    ];
    let server = Server::start("configurations", 160, 20);
    server.run(home.path(), &at_work, &[]);
    let empty = server.wait_for_screen("press n to start one");
    assert!(empty.contains("press n to start one"), "{empty}");
    server.send_keys(&["n"]);
    let started = server.wait_for_screen_all(&["acme agent started", "Fix the flaky login test"]);
    assert!(started.contains("Fix the flaky login test"), "{started}");
    server.send_keys(&["C-/", "q"]);
    let asked = server.wait_for_screen("Quit? y/n");
    assert!(asked.contains("Quit? y/n"), "{asked}");
    server.send_keys(&["y"]);
    let quit = server.wait_for_screen("harbour exited 0");
    assert!(quit.contains("harbour exited 0"), "{quit}");
    let remembered = remembered_files(&home.path().join(".local/state/harbour/sessions"));
    assert_eq!(remembered.len(), 1);
    std::fs::File::options()
        .write(true)
        .open(&remembered[0])
        .unwrap()
        .set_modified(SystemTime::now() - Duration::from_secs(31 * 24 * 60 * 60))
        .unwrap();

    server.run(home.path(), &at_home, &[]);
    let elsewhere = server.wait_for_screen("press n to start one");
    assert!(elsewhere.contains("press n to start one"), "{elsewhere}");
    assert!(
        !elsewhere.contains("Fix the flaky login test"),
        "{elsewhere}"
    );
    server.send_keys(&["C-/", "q"]);
    let left = server.wait_for_screen("harbour exited 0");
    assert!(left.contains("harbour exited 0"), "{left}");

    server.run(home.path(), &at_work, &[]);
    let back = server.wait_for_screen("Enter resumes it");
    assert!(back.contains("Fix the flaky login test"), "{back}");
}

#[test]
#[ignore]
fn a_stopped_card_left_alone_longer_than_the_tidy_variable_is_gone_at_start() {
    let home = tempfile::tempdir().unwrap();
    let config = tempfile::tempdir().unwrap();
    let config_dir = config.path().display().to_string();
    let memory = stopped_pair(home.path(), config.path());
    let kept = Server::start("tidy-default", 160, 20);
    kept.run(
        home.path(),
        &[("CLAUDE_CONFIG_DIR", config_dir.as_str())],
        &[],
    );
    let both = kept.wait_for_screen_all(&["The first one", "The second one"]);
    assert!(both.contains("The second one"), "{both}");

    let tidied = Server::start("tidy-hour", 160, 20);
    tidied.run(
        home.path(),
        &[
            ("CLAUDE_CONFIG_DIR", config_dir.as_str()),
            ("HARBOUR_TIDY_AFTER", "1h"),
        ],
        &[],
    );

    let shown = tidied.wait_for_screen("The first one");
    assert!(!shown.contains("The second one"), "{shown}");
    assert_eq!(memory.recall().len(), 1);
}

#[test]
#[ignore]
fn the_demo_shows_the_version_on_the_sidebars_bottom_border_under_the_hint_bar() {
    let home = tempfile::tempdir().unwrap();
    let server = Server::start("demo-version", 160, 36);

    server.run(home.path(), &[], &["--demo"]);

    let newer = demo::update(env!("CARGO_PKG_VERSION"));
    let version = format!(" {} ", footer::version(&newer));
    let under_the_bar = |screen: &str| {
        let lines: Vec<&str> = screen.lines().collect();
        lines.len() >= 2
            && lines[lines.len() - 1].contains(&version)
            && lines[lines.len() - 2].contains("? help")
    };
    let screen = server.wait_until("the version under the hint bar", under_the_bar);
    assert!(under_the_bar(&screen), "{screen}");
}

#[test]
#[ignore]
fn the_demo_shows_a_stopped_session_it_remembers() {
    let home = tempfile::tempdir().unwrap();
    let server = Server::start("demo-stopped", 160, 42);

    server.run(home.path(), &[], &["--demo"]);

    let counted = format!(" {} ● 2 ◉ 1 ○ 2 · 1 ", sidebar_name());
    let rows = [
        "○ acme-docs cleanup",
        "stopped",
        "acme-docs · main",
        counted.as_str(),
    ];
    let screen = server.wait_for_screen_all(&rows);
    assert!(screen.contains(rows[0]), "{screen}");
    assert!(screen.contains(rows[1]), "{screen}");
    assert!(screen.contains(rows[2]), "{screen}");
    assert!(screen.contains(rows[3]), "{screen}");
}

#[test]
#[ignore]
fn capital_k_moves_the_selected_card_above_the_one_before_it() {
    let home = tempfile::tempdir().unwrap();
    let server = Server::start("reorder", 160, 20);
    server.run(home.path(), &[(SESSION_COMMAND, AGENT)], &[]);
    server.wait_for_screen("press n to start one");
    server.send_keys(&["n"]);
    server.wait_for_screen("acme-api 1");
    server.send_keys(&["n"]);
    server.wait_for_screen("acme-api 2");

    server.send_keys(&["K"]);

    let screen = server.wait_until("acme-api 2 above acme-api 1", |screen| {
        in_order(&sidebar(screen), &["acme-api 2", "acme-api 1"])
    });
    assert!(
        in_order(&sidebar(&screen), &["acme-api 2", "acme-api 1"]),
        "{screen}"
    );
}

#[test]
#[ignore]
fn the_demo_puts_the_sessions_of_one_repository_under_its_name() {
    let home = tempfile::tempdir().unwrap();
    let server = Server::start("demo-groups", 160, 30);

    server.run(home.path(), &[], &["--demo"]);

    let rows = [
        "acme-api ─",
        "Fix the flaky retry test",
        "Publish the acme-api",
        "acme-web ─",
    ];
    let screen = server.wait_until("the acme-api and acme-web groups", |screen| {
        in_order(&sidebar(screen), &rows)
    });
    assert!(in_order(&sidebar(&screen), &rows), "{screen}");
}

fn sidebar(screen: &str) -> String {
    screen
        .lines()
        .map(|line| line.chars().take(30).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

fn line_below(screen: &str, text: &str) -> String {
    let mut lines = screen.lines().skip_while(|line| !line.contains(text));
    lines.next();
    lines.next().unwrap_or_default().to_string()
}

fn remembered_files(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .flatten()
        .flat_map(|entry| {
            let path = entry.path();
            if path.is_dir() {
                remembered_files(&path)
            } else if path
                .extension()
                .is_some_and(|extension| extension == "json")
            {
                vec![path]
            } else {
                Vec::new()
            }
        })
        .collect()
}

fn stopped_pair(home: &Path, config: &Path) -> Memory {
    let projects = config.join("projects");
    let folder = projects.join("-home-acme-api");
    std::fs::create_dir_all(&folder).unwrap();
    let memory = Memory::of(&home.join(".local/state/harbour/sessions"), &projects);
    let cards = [
        (
            "0f1e2d3c-4b5a-6978-8a9b-0c1d2e3f4a5b",
            "The first one",
            0,
            0,
        ),
        (
            "9a8b7c6d-5e4f-4a3b-2c1d-0e9f8a7b6c5d",
            "The second one",
            2,
            1,
        ),
    ];
    for (id, title, hours, position) in cards {
        let transcript = folder.join(format!("{id}.jsonl"));
        std::fs::write(&transcript, "{\"type\":\"user\"}\n").unwrap();
        std::fs::File::options()
            .write(true)
            .open(&transcript)
            .unwrap()
            .set_modified(SystemTime::now() - Duration::from_secs(hours * 60 * 60))
            .unwrap();
        memory
            .keep(&Remembered {
                session_id: id.to_string(),
                directory: home.join("acme-api"),
                title: title.to_string(),
                given_title: None,
                position,
            })
            .unwrap();
    }
    memory
}

pub(crate) fn activity(parts: &[(Kind, &str)]) -> String {
    let parts: Vec<(Kind, String)> = parts
        .iter()
        .map(|(kind, text)| (*kind, text.to_string()))
        .collect();
    facts::fitted(&parts, false, &Colors::default(), 80)
        .iter()
        .map(|span| span.content.as_ref())
        .collect()
}

fn codex_on_path(home: &Path) {
    std::os::unix::fs::symlink(CODEX_AGENT, Path::new(&tools(home)).join("codex")).unwrap();
}
