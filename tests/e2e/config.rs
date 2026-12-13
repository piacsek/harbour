use std::path::{Path, PathBuf};

use harbour::agent::Agent;
use harbour::hints;
use harbour::icons::{ClaudeIcon, CodexIcon};
use harbour::keymap::{self, Keymap};
use harbour::picker;
use harbour::state::State;
use harbour::tabs;
use harbour::tui::{DIR_PICKER, SESSION_COMMAND};
use ratatui::style::Color;

use crate::{
    AGENT, ARGS_AGENT, FAKE_FZF, PICKER, REGISTERED_AGENT, Server, focused_corner, in_order,
    pane_corner, tools,
};

const HOME_FZF: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/home-fzf/fzf");
const FIXTURE_EDITOR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/editor.sh");
const MOVED_AGENT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/moved-agent.sh");
const RESUMABLE_AGENT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/resumable-agent.sh"
);

#[test]
#[ignore]
fn a_refused_file_stops_harbour_before_the_interface_opens() {
    let home = tempfile::tempdir().unwrap();
    let path = write_config(home.path(), "accent = \"cyan\"\neditor = [\"nvim\"\n");
    let server = Server::start("config-refused", 200, 20);

    server.run(home.path(), &[], &[]);

    let screen = server.wait_for_screen("harbour exited 1");
    assert!(
        screen.contains(&format!("harbour: {}:2: ", path.display())),
        "{screen}"
    );
    assert!(!screen.contains("No session yet"), "{screen}");
}

#[test]
#[ignore]
fn the_demo_never_reads_the_file() {
    let home = tempfile::tempdir().unwrap();
    write_config(home.path(), "retention_days = 7\n");
    let server = Server::start("config-demo", 160, 26);

    server.run(home.path(), &[], &["--demo"]);

    let screen = server.wait_for_screen("permission prompt");
    assert!(!screen.contains("retention_days"), "{screen}");
}

#[test]
#[ignore]
fn the_session_command_from_the_file_runs_with_its_arguments() {
    let home = tempfile::tempdir().unwrap();
    write_config(
        home.path(),
        &format!("session_command = [{ARGS_AGENT:?}, \"--model\", \"acme\"]\n"),
    );
    let server = Server::start("config-command", 160, 20);
    server.run(home.path(), &[], &[]);
    server.wait_for_screen("press n to start one");

    server.send_keys(&["n"]);

    let screen = server.wait_for_screen("acme agent args:");
    assert!(
        screen.contains("acme agent args:[--model acme]"),
        "{screen}"
    );
}

#[test]
#[ignore]
fn a_session_command_named_claude_from_the_file_gets_a_session_id_after_its_arguments() {
    let home = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(ARGS_AGENT, Path::new(&tools(home.path())).join("claude")).unwrap();
    write_config(
        home.path(),
        "session_command = [\"claude\", \"--model\", \"acme\"]\n",
    );
    let server = Server::start("config-claude", 160, 20);
    server.run(home.path(), &[], &[]);
    server.wait_for_screen("press n to start one");

    server.send_keys(&["n"]);

    let screen = server.wait_for_screen("acme agent args:");
    assert!(
        screen.contains("acme agent args:[--model acme --session-id "),
        "{screen}"
    );
}

#[test]
#[ignore]
fn a_conversation_resumes_with_the_session_command_from_the_file() {
    let home = tempfile::tempdir().unwrap();
    let claude = tempfile::tempdir().unwrap();
    let claude_dir = claude.path().display().to_string();
    let env = [("CLAUDE_CONFIG_DIR", claude_dir.as_str())];
    write_config(
        home.path(),
        &format!("session_command = [{RESUMABLE_AGENT:?}, \"--model\", \"acme\"]\n"),
    );
    let server = Server::start("config-resume", 160, 20);
    server.run(home.path(), &env, &[]);
    server.wait_for_screen("press n to start one");
    server.send_keys(&["n"]);
    server.wait_for_screen_all(&["acme agent started", "Fix the flaky login test"]);
    server.send_keys(&["C-/", "q"]);
    server.wait_for_screen("Quit? y/n");
    server.send_keys(&["y"]);
    server.wait_for_screen("harbour exited 0");
    server.run(home.path(), &env, &[]);
    server.wait_for_screen("Enter resumes it");

    server.send_keys(&["Enter"]);

    let resumed = server.wait_for_screen("acme agent args:");
    assert!(
        resumed.contains(
            "acme agent args:[--model acme --resume 0f1e2d3c-4b5a-6978-8a9b-0c1d2e3f4a5b]"
        ),
        "{resumed}"
    );
}

#[test]
#[ignore]
fn the_editor_from_the_file_runs_with_its_arguments() {
    let home = tempfile::tempdir().unwrap();
    write_config(
        home.path(),
        &format!("editor = [{FIXTURE_EDITOR:?}, \"--acme-flag\"]\n"),
    );
    let server = Server::start("config-editor", 160, 20);
    server.run(home.path(), &[(SESSION_COMMAND, AGENT)], &[]);
    server.wait_for_screen("press n to start one");
    server.send_keys(&["n"]);
    server.wait_for_screen("acme agent in acme-api");

    server.send_keys(&["Enter", "C-l"]);

    let screen = server.wait_for_screen("acme editor in acme-api");
    assert!(screen.contains("first arg:[--acme-flag]"), "{screen}");
    assert!(in_order(&screen, &["claude ", " editor.sh: "]), "{screen}");
}

#[test]
#[ignore]
fn the_exact_editor_dir_from_the_file_opens_the_editor_in_the_folder_the_session_started_in() {
    let home = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(home.path().join("acme-api/.git")).unwrap();
    std::fs::create_dir_all(home.path().join("acme-api/rust")).unwrap();
    write_config(
        home.path(),
        &format!("editor = [{FIXTURE_EDITOR:?}]\neditor_dir = \"exact\"\n"),
    );
    let server = Server::start("config-editor-dir", 160, 20);
    server.run(
        home.path(),
        &[(SESSION_COMMAND, AGENT), (DIR_PICKER, PICKER)],
        &[],
    );
    server.wait_for_screen("press n to start one");
    server.send_keys(&["n"]);
    server.wait_for_screen("acme picker: type a directory");
    server.send_keys(&["rust", "Enter"]);
    server.wait_for_screen("acme agent in rust");

    server.send_keys(&["Enter", "C-l"]);

    let screen =
        server.wait_for_screen_all(&["acme editor in rust", " editor.sh: ", "/acme-api/rust "]);
    let top = screen.lines().next().unwrap_or_default();
    assert!(screen.contains("acme editor in rust"), "{screen}");
    assert!(in_order(top, &[" editor.sh: ", "/acme-api/rust "]), "{top}");
}

#[test]
#[ignore]
fn the_mirror_editor_dir_from_the_file_opens_the_start_folder_in_the_worktree_claude_code_moved_to()
{
    let home = tempfile::tempdir().unwrap();
    let git_dir = home.path().join("acme-api/.git/worktrees/acme-api-feature");
    std::fs::create_dir_all(&git_dir).unwrap();
    std::fs::write(git_dir.join("commondir"), "../..\n").unwrap();
    std::fs::create_dir_all(home.path().join("acme-api/rust")).unwrap();
    let feature = home.path().join("acme-api-feature");
    std::fs::create_dir_all(feature.join("rust")).unwrap();
    std::fs::write(
        feature.join(".git"),
        format!("gitdir: {}\n", git_dir.display()),
    )
    .unwrap();
    write_config(
        home.path(),
        &format!("editor = [{FIXTURE_EDITOR:?}]\neditor_dir = \"mirror\"\n"),
    );
    let server = Server::start("config-editor-dir-mirror", 160, 20);
    let moved_to = feature.display().to_string();
    server.run(
        home.path(),
        &[
            (SESSION_COMMAND, MOVED_AGENT),
            (DIR_PICKER, PICKER),
            ("ACME_MOVED_TO", &moved_to),
        ],
        &[],
    );
    server.wait_for_screen("press n to start one");
    server.send_keys(&["n"]);
    server.wait_for_screen("acme picker: type a directory");
    server.send_keys(&["rust", "Enter"]);
    server.wait_for_screen("acme agent moved");

    server.send_keys(&["Enter", "C-l"]);

    let screen = server.wait_for_screen_all(&[
        "acme editor in rust",
        " editor.sh: ",
        "/acme-api-feature/rust ",
    ]);
    let top = screen.lines().next().unwrap_or_default();
    assert!(
        in_order(top, &[" editor.sh: ", "/acme-api-feature/rust "]),
        "{top}"
    );
}

#[test]
#[ignore]
fn a_picker_from_the_file_runs_alone_with_its_arguments() {
    let home = tempfile::tempdir().unwrap();
    std::fs::create_dir(home.path().join("acme-web")).unwrap();
    write_config(home.path(), &format!("picker = [{PICKER:?}, \"--dirs\"]\n"));
    let server = Server::start("config-picker", 160, 20);
    server.run(home.path(), &[(SESSION_COMMAND, AGENT)], &[]);
    server.wait_for_screen("press n to start one");
    server.send_keys(&["n"]);
    server.wait_for_screen("acme picker: type a directory");

    server.send_keys(&["../acme-web", "Enter"]);

    let screen = server.wait_for_screen("acme agent in acme-web");
    assert!(screen.contains("acme agent in acme-web"), "{screen}");
}

#[test]
#[ignore]
fn an_fzf_picker_from_the_file_runs_over_the_list_with_its_arguments() {
    let home = tempfile::tempdir().unwrap();
    write_config(
        home.path(),
        &format!("picker = [\"{FAKE_FZF}/fzf\", \"--height=40%\"]\n"),
    );
    let server = Server::start("config-fzf", 160, 20);
    server.run(home.path(), &[(SESSION_COMMAND, AGENT)], &[]);
    server.wait_for_screen("press n to start one");

    server.send_keys(&["n"]);

    let screen = server.wait_for_screen("acme fzf lists:");
    assert!(
        screen.contains("acme fzf args: --height=40% --no-expect"),
        "{screen}"
    );
}

#[test]
#[ignore]
fn fzf_lists_where_claude_code_ran_then_the_subdirectories() {
    let home = tempfile::tempdir().unwrap();
    write_config(home.path(), &format!("picker = [\"{FAKE_FZF}/fzf\"]\n"));
    let web = home.path().join("acme-web");
    std::fs::create_dir_all(&web).unwrap();
    std::fs::create_dir_all(home.path().join("acme-api/crates")).unwrap();
    let project = home.path().join(".claude/projects/-acme-web");
    std::fs::create_dir_all(&project).unwrap();
    std::fs::write(
        project.join("acme.jsonl"),
        format!("{{\"type\":\"user\",\"cwd\":\"{}\"}}\n", web.display()),
    )
    .unwrap();
    let server = Server::start("config-places", 200, 20);
    server.run(home.path(), &[(SESSION_COMMAND, AGENT)], &[]);
    server.wait_for_screen("press n to start one");

    server.send_keys(&["n"]);

    let screen = server.wait_for_screen_all(&["acme fzf lists:", "/acme-web", "acme-api/crates"]);
    assert!(
        in_order(
            &screen,
            &["acme fzf lists:", "/acme-web", "acme-api/crates"]
        ),
        "{screen}"
    );
}

#[test]
#[ignore]
fn fzf_lists_what_the_picker_list_prints_in_place_of_the_places() {
    let home = tempfile::tempdir().unwrap();
    write_config(
        home.path(),
        &format!(
            "picker = [\"{FAKE_FZF}/fzf\"]\npicker_list = [\"/bin/sh\", \"-c\", \"printf '/acme/jumped\\\\n'\"]\n"
        ),
    );
    std::fs::create_dir_all(home.path().join("acme-api/crates")).unwrap();
    let server = Server::start("config-picker-list", 200, 20);
    server.run(home.path(), &[(SESSION_COMMAND, AGENT)], &[]);
    server.wait_for_screen("press n to start one");

    server.send_keys(&["n"]);

    let screen =
        server.wait_for_screen_all(&["acme fzf lists:", "/acme/jumped", "acme fzf listed all"]);
    assert!(
        in_order(&screen, &["acme fzf lists:", "/acme/jumped"]),
        "{screen}"
    );
    assert!(!screen.contains("acme-api/crates"), "{screen}");
}

#[test]
#[ignore]
fn a_typed_path_from_the_home_directory_starts_a_session_there() {
    let home = tempfile::tempdir().unwrap();
    write_config(home.path(), &format!("picker = [\"{HOME_FZF}\"]\n"));
    std::fs::create_dir_all(home.path().join("acme-web")).unwrap();
    let server = Server::start("config-typed-home", 160, 20);
    server.run(home.path(), &[(SESSION_COMMAND, AGENT)], &[]);
    server.wait_for_screen("press n to start one");

    server.send_keys(&["n"]);
    let header = format!("acme fzf arg: {}", picker::TYPED_PATH[1]);
    let waiting = server.wait_for_screen_all(&[&header, "acme fzf waits for a key"]);
    assert!(waiting.contains(&header), "{waiting}");
    server.send_keys(&["C-o"]);

    let screen = server.wait_for_screen("acme-web 1");
    assert!(screen.contains("acme-web 1"), "{screen}");
}

#[test]
#[ignore]
fn an_fzf_picker_from_the_file_that_cannot_start_is_refused() {
    let home = tempfile::tempdir().unwrap();
    write_config(home.path(), "picker = [\"/opt/acme/bin/fzf\"]\n");
    let server = Server::start("config-fzf-missing", 160, 20);
    server.run(home.path(), &[(SESSION_COMMAND, AGENT)], &[]);
    server.wait_for_screen("press n to start one");

    server.send_keys(&["n"]);

    let screen = server.wait_for_screen("Could not start");
    assert!(
        screen.contains("Could not start /opt/acme/bin/fzf"),
        "{screen}"
    );
    assert!(!screen.contains("acme agent in"), "{screen}");
}

#[test]
#[ignore]
fn an_fzf_picker_variable_that_cannot_start_is_refused() {
    let home = tempfile::tempdir().unwrap();
    let server = Server::start("config-fzf-variable-missing", 160, 20);
    server.run(
        home.path(),
        &[(SESSION_COMMAND, AGENT), (DIR_PICKER, "/opt/acme/bin/fzf")],
        &[],
    );
    server.wait_for_screen("press n to start one");

    server.send_keys(&["n"]);

    let screen = server.wait_for_screen("Could not start");
    assert!(
        screen.contains("Could not start /opt/acme/bin/fzf"),
        "{screen}"
    );
    assert!(!screen.contains("acme agent in"), "{screen}");
}

#[test]
#[ignore]
fn the_accent_from_the_file_colours_the_focused_border() {
    let home = tempfile::tempdir().unwrap();
    write_config(home.path(), "accent = \"red\"\n");
    let server = Server::start("config-accent", 160, 20);
    server.run(home.path(), &[(SESSION_COMMAND, AGENT)], &[]);
    server.wait_for_screen("press n to start one");

    let first = coloured(&server);

    assert!(
        first
            .split("\u{1b}[38;5;1m")
            .skip(1)
            .any(|after| after.starts_with(focused_corner)),
        "{first:?}"
    );
}

#[test]
#[ignore]
fn the_sidebar_width_from_the_file_sets_the_sidebar_columns() {
    let home = tempfile::tempdir().unwrap();
    write_config(home.path(), "sidebar_width = 30\n");
    let server = Server::start("config-width", 160, 20);
    server.run(home.path(), &[(SESSION_COMMAND, AGENT)], &[]);

    let screen = server.wait_for_screen("press n to start one");

    let top = screen.lines().next().unwrap_or_default();
    assert_eq!(pane_corner(top), Some(30), "{top}");
}

#[test]
#[ignore]
fn the_openai_icon_from_the_file_leads_the_codex_name_in_the_pane_border() {
    let home = tempfile::tempdir().unwrap();
    write_config(home.path(), "nerd_font = true\ncodex_icon = \"openai\"\n");
    std::os::unix::fs::symlink(AGENT, Path::new(&tools(home.path())).join("codex")).unwrap();
    let server = Server::start("config-openai-icon", 160, 20);
    server.run(home.path(), &[], &[]);
    server.wait_for_screen("press n to start one");

    server.send_keys(&["n"]);

    let screen = server.wait_for_screen("acme agent in acme-api");
    let top = screen.lines().next().unwrap_or_default();
    let pane = pane_corner(&screen).unwrap();
    let room = top.chars().count() - pane - 2;
    let [codex, editor] = tabs::iconed(
        Agent::Codex,
        CodexIcon::Openai.glyph(),
        "nvim",
        true,
        None,
        room,
    );
    assert!(in_order(top, &[&codex, &editor]), "{top}");
}

#[test]
#[ignore]
fn an_agent_line_left_in_the_file_is_said_to_be_ignored_once_the_interface_opens() {
    let home = tempfile::tempdir().unwrap();
    write_config(home.path(), "agent = \"codex\"\n");
    let server = Server::start("config-old-agent", 200, 20);

    server.run(home.path(), &[], &[]);

    let screen = server.wait_for_screen("agent: ignored (the file's agent line)");
    assert!(
        screen.contains("agent: ignored (the file's agent line)"),
        "{screen}"
    );
}

#[test]
#[ignore]
fn the_clawd_icon_from_the_file_leads_the_claude_name_in_the_pane_border() {
    let home = tempfile::tempdir().unwrap();
    write_config(home.path(), "nerd_font = true\nclaude_icon = \"clawd\"\n");
    let server = Server::start("config-clawd-icon", 160, 20);
    server.run(home.path(), &[(SESSION_COMMAND, AGENT)], &[]);
    server.wait_for_screen("press n to start one");

    server.send_keys(&["n"]);

    let screen = server.wait_for_screen("acme agent in acme-api");
    let top = screen.lines().next().unwrap_or_default();
    let pane = pane_corner(&screen).unwrap();
    let room = top.chars().count() - pane - 2;
    let [claude, editor] = tabs::iconed(
        Agent::ClaudeCode,
        ClaudeIcon::Clawd.glyph(),
        "nvim",
        true,
        None,
        room,
    );
    assert!(in_order(top, &[&claude, &editor]), "{top}");
}

#[test]
#[ignore]
fn the_sidebar_shows_the_hint_bar_by_default() {
    let home = tempfile::tempdir().unwrap();
    let server = Server::start("config-hints-on", 120, 20);
    server.run(home.path(), &[(SESSION_COMMAND, AGENT)], &[]);

    server.wait_for_screen(&empty_sidebar_hints());
}

#[test]
#[ignore]
fn hints_false_in_the_file_hides_the_hint_bar() {
    let home = tempfile::tempdir().unwrap();
    write_config(home.path(), "hints = false\n");
    let server = Server::start("config-hints-off", 120, 20);
    server.run(home.path(), &[(SESSION_COMMAND, AGENT)], &[]);

    let screen = server.wait_for_screen("press n to start one");

    assert!(!screen.contains(&empty_sidebar_hints()), "{screen}");
}

#[test]
#[ignore]
fn the_bindings_from_the_file_start_a_session_and_name_the_prefix() {
    let home = tempfile::tempdir().unwrap();
    write_config(home.path(), "prefix = \"C-]\"\n[keys]\nnew = \"a\"\n");
    let server = Server::start("config-keys", 200, 20);
    server.run(home.path(), &[(SESSION_COMMAND, AGENT)], &[]);
    server.wait_for_screen("No session yet");

    server.send_keys(&["a"]);
    server.wait_for_screen("acme agent in");
    server.send_keys(&["C-]", "w"]);

    server.wait_for_screen("C-] w does nothing; C-] ? lists the keys");
}

#[test]
#[ignore]
fn a_ctrl_semicolon_prefix_from_the_file_opens_on_the_xterm_form_of_ctrl_semicolon() {
    let home = tempfile::tempdir().unwrap();
    write_config(home.path(), "prefix = \"C-;\"\n");
    let server = Server::start("config-ctrl-semicolon", 200, 20);
    server.run(home.path(), &[(SESSION_COMMAND, AGENT)], &[]);
    server.wait_for_screen("No session yet");

    server.send_bytes("\x1b[27;5;59~");
    server.send_keys(&["w"]);

    server.wait_for_screen(&format!("{} w does nothing", keymap::prefix_name(';')));
}

#[test]
#[ignore]
fn the_fact_colours_from_the_file_colour_the_cards_third_line() {
    let home = tempfile::tempdir().unwrap();
    let git = home.path().join("acme-api").join(".git");
    std::fs::create_dir_all(&git).unwrap();
    std::fs::write(git.join("HEAD"), "ref: refs/heads/acme-fix\n").unwrap();
    write_config(home.path(), "[colors]\nbranch = \"red\"\n");
    let server = Server::start("config-colors", 160, 20);
    server.run(home.path(), &[(SESSION_COMMAND, AGENT)], &[]);
    server.wait_for_screen("press n to start one");

    server.send_keys(&["n"]);
    server.wait_for_screen_all(&["acme agent in acme-api", "acme-fix"]);

    let third = coloured_row(&server, 4);
    assert!(third.contains("\u{1b}[38;5;1macme-fix"), "{third:?}");
}

#[test]
#[ignore]
fn an_old_sidebar_line_is_ignored_and_a_card_grows_when_it_starts_waiting() {
    let home = tempfile::tempdir().unwrap();
    write_config(home.path(), "sidebar = \"cards\"\n");
    let server = Server::start("config-compact", 160, 24);
    server.run(home.path(), &[(SESSION_COMMAND, REGISTERED_AGENT)], &[]);
    server.wait_for_screen("press n to start one");
    server.send_keys(&["n"]);
    server.wait_for_screen("acme-api 1");
    server.send_keys(&["C-/", "n"]);
    let dot = State::Working.glyph();
    let working =
        server.wait_for_screen_all(&[&format!("{dot} acme-api 1"), &format!("{dot} acme-api 2")]);
    assert_eq!(rows_between(&working, "acme-api 1", "acme-api 2"), Some(2));

    let sessions = home.path().join(".claude/sessions");
    for file in std::fs::read_dir(&sessions).unwrap() {
        std::fs::write(
            file.unwrap().path(),
            "{\"status\":\"waiting\",\"waitingFor\":\"acme approval\"}",
        )
        .unwrap();
    }

    let waiting = server.wait_until("the first card waiting", |screen| {
        rows_between(screen, "acme-api 1", "acme-api 2") == Some(3)
    });
    assert!(
        in_order(&waiting, &["acme-api 1", "acme approval", "acme-api 2"]),
        "{waiting}"
    );
}

fn rows_between(screen: &str, first: &str, second: &str) -> Option<usize> {
    let row = |text: &str| screen.lines().position(|line| line.contains(text));
    row(second)?.checked_sub(row(first)?)
}

fn coloured(server: &Server) -> String {
    let output = server
        .tmux(&["capture-pane", "-p", "-e", "-t", "e2e"])
        .output()
        .unwrap();
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .next()
        .unwrap_or_default()
        .to_string()
}

fn write_config(home: &Path, text: &str) -> PathBuf {
    let path = home.join(".config/harbour/config.toml");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, text).unwrap();
    path
}

fn coloured_row(server: &Server, row: usize) -> String {
    let output = server
        .tmux(&["capture-pane", "-p", "-e", "-t", "e2e"])
        .output()
        .unwrap();
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .nth(row)
        .unwrap_or_default()
        .to_string()
}

fn empty_sidebar_hints() -> String {
    hints::empty(&Keymap::default(), Color::Cyan, 38)
        .spans
        .iter()
        .map(|span| span.content.as_ref())
        .collect()
}
