use std::ffi::OsStr;
use std::io::Write;
use std::os::unix::ffi::OsStrExt;
use std::process::{Command, Output, Stdio};

use harbour::agent::codex::hook;
use harbour::topics::{USAGE, answer, first_page};

#[test]
fn version_prints_the_crate_version_on_stdout() {
    assert_eq!(stdout(&launch(&["--version"])), version_line());
}

#[test]
fn version_exits_zero() {
    assert!(launch(&["--version"]).status.success());
}

#[test]
fn the_short_version_flag_prints_the_crate_version() {
    assert_eq!(stdout(&launch(&["-V"])), version_line());
}

#[test]
fn the_short_version_flag_exits_zero() {
    assert!(launch(&["-V"]).status.success());
}

#[test]
fn the_version_word_prints_the_crate_version() {
    assert_eq!(stdout(&launch(&["version"])), version_line());
}

#[test]
fn the_version_word_exits_zero() {
    assert!(launch(&["version"]).status.success());
}

#[test]
fn version_writes_nothing_on_stderr() {
    assert!(launch(&["--version"]).stderr.is_empty());
}

#[test]
fn help_prints_the_first_page_on_stdout() {
    assert_eq!(stdout(&launch(&["--help"])), first_page(false));
}

#[test]
fn help_exits_zero() {
    assert!(launch(&["--help"]).status.success());
}

#[test]
fn the_short_help_flag_prints_the_first_page() {
    assert_eq!(stdout(&launch(&["-h"])), first_page(false));
}

#[test]
fn the_short_help_flag_exits_zero() {
    assert!(launch(&["-h"]).status.success());
}

#[test]
fn the_help_word_prints_the_first_page() {
    assert_eq!(stdout(&launch(&["help"])), first_page(false));
}

#[test]
fn the_help_word_exits_zero() {
    assert!(launch(&["help"]).status.success());
}

#[test]
fn help_writes_nothing_on_stderr() {
    assert!(launch(&["--help"]).stderr.is_empty());
}

#[test]
fn help_piped_prints_no_escape_sequence() {
    assert!(!stdout(&launch(&["help", "keys"])).contains('\x1b'));
}

#[test]
fn help_with_a_topic_prints_that_topic() {
    assert_eq!(stdout(&launch(&["help", "config"])), topic("config"));
}

#[test]
fn help_with_a_topic_exits_zero() {
    assert!(launch(&["help", "config"]).status.success());
}

#[test]
fn help_all_prints_every_topic() {
    assert_eq!(stdout(&launch(&["help", "all"])), topic("all"));
}

#[test]
fn help_with_a_word_prints_the_entries_that_mention_it() {
    assert_eq!(stdout(&launch(&["help", "tidy"])), topic("tidy"));
}

#[test]
fn help_with_a_word_exits_zero() {
    assert!(launch(&["help", "tidy"]).status.success());
}

#[test]
fn help_with_a_word_nothing_mentions_says_so_on_stderr() {
    assert_eq!(
        stderr(&launch(&["help", "frobnicate"])),
        answer("frobnicate", false).unwrap_err()
    );
}

#[test]
fn help_with_a_word_nothing_mentions_prints_nothing_on_stdout() {
    assert!(launch(&["help", "frobnicate"]).stdout.is_empty());
}

#[test]
fn help_with_a_word_nothing_mentions_exits_one() {
    assert_eq!(launch(&["help", "frobnicate"]).status.code(), Some(1));
}

#[test]
fn help_with_two_words_prints_the_usage_on_stderr() {
    assert_eq!(stderr(&launch(&["help", "tidy", "after"])), USAGE);
}

#[test]
fn help_with_two_words_exits_one() {
    assert_eq!(launch(&["help", "tidy", "after"]).status.code(), Some(1));
}

#[test]
fn an_unknown_argument_names_the_usage_the_homebrew_test_looks_for() {
    assert!(stderr(&launch(&["bogus"])).contains("usage: harbour"));
}

#[test]
fn an_unknown_argument_prints_the_usage_on_stderr() {
    assert_eq!(stderr(&launch(&["bogus"])), USAGE);
}

#[test]
fn an_unknown_argument_exits_one() {
    assert_eq!(launch(&["bogus"]).status.code(), Some(1));
}

#[test]
fn an_unknown_argument_writes_nothing_on_stdout() {
    assert!(launch(&["bogus"]).stdout.is_empty());
}

#[test]
fn no_argument_prints_the_usage_on_stderr() {
    assert_eq!(stderr(&launch(&[])), USAGE);
}

#[test]
fn no_argument_exits_one() {
    assert_eq!(launch(&[]).status.code(), Some(1));
}

#[test]
fn a_second_argument_prints_the_usage_on_stderr() {
    assert_eq!(stderr(&launch(&["--version", "--help"])), USAGE);
}

#[test]
fn a_second_argument_exits_one() {
    assert_eq!(launch(&["--version", "--help"]).status.code(), Some(1));
}

#[test]
fn a_non_utf8_argument_exits_one() {
    assert_eq!(launch_with_bytes(b"\xff").status.code(), Some(1));
}

#[test]
fn a_non_utf8_argument_prints_the_usage_on_stderr() {
    assert_eq!(stderr(&launch_with_bytes(b"\xff")), USAGE);
}

#[test]
fn edit_without_a_file_prints_the_usage_on_stderr() {
    assert_eq!(stderr(&launch(&["edit"])), USAGE);
}

#[test]
fn edit_without_a_file_exits_one() {
    assert_eq!(launch(&["edit"]).status.code(), Some(1));
}

#[test]
fn edit_with_two_files_prints_the_usage_on_stderr() {
    assert_eq!(stderr(&launch(&["edit", "a.rs", "b.rs"])), USAGE);
}

#[test]
fn edit_with_two_files_exits_one() {
    assert_eq!(launch(&["edit", "a.rs", "b.rs"]).status.code(), Some(1));
}

#[test]
fn edit_takes_the_file_after_a_leading_double_dash() {
    let scratch = tempfile::tempdir().unwrap();

    let output = launch_at_home(scratch.path(), &["edit", "--", "acme-missing/main.rs"]);

    assert_eq!(
        stderr(&output),
        "harbour: acme-missing/main.rs: No such file or directory\n"
    );
}

#[test]
fn edit_takes_a_file_named_like_a_flag_after_a_double_dash() {
    let scratch = tempfile::tempdir().unwrap();

    let output = launch_at_home(scratch.path(), &["edit", "--", "--help/main.rs"]);

    assert_eq!(
        stderr(&output),
        "harbour: --help/main.rs: No such file or directory\n"
    );
}

#[test]
fn edit_with_an_empty_file_prints_the_usage_on_stderr() {
    assert_eq!(stderr(&launch(&["edit", ""])), USAGE);
}

#[test]
fn edit_with_an_empty_file_exits_one() {
    assert_eq!(launch(&["edit", ""]).status.code(), Some(1));
}

#[test]
fn edit_with_an_empty_file_after_a_double_dash_prints_the_usage_on_stderr() {
    assert_eq!(stderr(&launch(&["edit", "--", ""])), USAGE);
}

#[test]
fn edit_help_prints_the_editor_topic_on_stdout() {
    assert_eq!(stdout(&launch(&["edit", "--help"])), topic("editor"));
}

#[test]
fn edit_help_exits_zero() {
    assert_eq!(launch(&["edit", "--help"]).status.code(), Some(0));
}

#[test]
fn edit_with_the_short_help_flag_prints_the_editor_topic_on_stdout() {
    assert_eq!(stdout(&launch(&["edit", "-h"])), topic("editor"));
}

#[test]
fn edit_with_the_short_help_flag_exits_zero() {
    assert_eq!(launch(&["edit", "-h"]).status.code(), Some(0));
}

#[test]
fn edit_with_a_missing_folder_exits_two() {
    let scratch = tempfile::tempdir().unwrap();

    let output = launch_at_home(scratch.path(), &["edit", "acme-missing/main.rs"]);

    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn edit_with_no_harbour_running_exits_three() {
    let scratch = tempfile::tempdir().unwrap();
    std::fs::write(scratch.path().join("main.rs"), "").unwrap();

    let output = launch_at_home(scratch.path(), &["edit", "main.rs"]);

    assert_eq!(output.status.code(), Some(3));
}

#[test]
fn edit_with_only_a_double_dash_prints_the_usage_on_stderr() {
    let scratch = tempfile::tempdir().unwrap();

    assert_eq!(
        stderr(&launch_at_home(scratch.path(), &["edit", "--"])),
        USAGE
    );
}

#[test]
fn edit_with_a_double_dash_and_two_files_prints_the_usage_on_stderr() {
    let scratch = tempfile::tempdir().unwrap();

    let output = launch_at_home(scratch.path(), &["edit", "--", "a.rs", "b.rs"]);

    assert_eq!(stderr(&output), USAGE);
}

#[test]
fn changelog_prints_the_bundled_changelog_on_stdout() {
    assert_eq!(
        stdout(&launch(&["changelog"])),
        include_str!("../CHANGELOG.md")
    );
}

#[test]
fn changelog_exits_zero() {
    assert!(launch(&["changelog"]).status.success());
}

#[test]
fn changelog_writes_nothing_on_stderr() {
    assert!(launch(&["changelog"]).stderr.is_empty());
}

#[test]
fn log_prints_the_path_of_the_newest_log() {
    let scratch = tempfile::tempdir().unwrap();
    let logs = log_folder(scratch.path());
    write_aged(&logs.join("4100.log"), 60);
    write_aged(&logs.join("4200.log"), 10);
    write_aged(&logs.join("4300.log"), 30);

    let output = launch_at_home(scratch.path(), &["log"]);

    assert_eq!(
        stdout(&output),
        format!("{}\n", logs.join("4200.log").display())
    );
}

#[test]
fn log_with_a_log_exits_zero() {
    let scratch = tempfile::tempdir().unwrap();
    write_aged(&log_folder(scratch.path()).join("4100.log"), 10);

    assert!(launch_at_home(scratch.path(), &["log"]).status.success());
}

#[test]
fn log_leaves_out_a_newer_file_not_named_like_a_log() {
    let scratch = tempfile::tempdir().unwrap();
    let logs = log_folder(scratch.path());
    write_aged(&logs.join("4100.log"), 60);
    write_aged(&logs.join("notes.log"), 10);
    write_aged(&logs.join("4200.txt"), 10);

    let output = launch_at_home(scratch.path(), &["log"]);

    assert_eq!(
        stdout(&output),
        format!("{}\n", logs.join("4100.log").display())
    );
}

#[test]
fn log_leaves_out_a_folder_named_like_a_log() {
    let scratch = tempfile::tempdir().unwrap();
    let logs = log_folder(scratch.path());
    write_aged(&logs.join("4100.log"), 60);
    std::fs::create_dir(logs.join("4200.log")).unwrap();

    let output = launch_at_home(scratch.path(), &["log"]);

    assert_eq!(
        stdout(&output),
        format!("{}\n", logs.join("4100.log").display())
    );
}

#[test]
fn log_without_a_log_prints_nothing() {
    let scratch = tempfile::tempdir().unwrap();
    log_folder(scratch.path());

    assert!(launch_at_home(scratch.path(), &["log"]).stdout.is_empty());
}

#[test]
fn log_without_a_log_exits_one() {
    let scratch = tempfile::tempdir().unwrap();
    log_folder(scratch.path());

    assert_eq!(
        launch_at_home(scratch.path(), &["log"]).status.code(),
        Some(1)
    );
}

#[test]
fn log_without_its_folder_exits_one() {
    let scratch = tempfile::tempdir().unwrap();

    assert_eq!(
        launch_at_home(scratch.path(), &["log"]).status.code(),
        Some(1)
    );
}

#[test]
fn log_without_a_log_writes_nothing_on_stderr() {
    let scratch = tempfile::tempdir().unwrap();

    assert!(launch_at_home(scratch.path(), &["log"]).stderr.is_empty());
}

#[test]
fn codex_hook_records_a_permission_request_in_the_state_folder() {
    let scratch = tempfile::tempdir().unwrap();
    let id = "7c9e2f41-3b8a-4d6e-9f05-000000000001";
    let input = format!(r#"{{"session_id":"{id}","hook_event_name":"PermissionRequest"}}"#);

    let output = hooked(scratch.path(), input.as_bytes());

    let statuses = scratch.path().join("state/harbour/codex");
    assert!(output.status.success());
    assert!(output.stdout.is_empty());
    assert!(output.stderr.is_empty());
    assert!(hook::waiting(&statuses, id, None).is_some());
}

#[test]
fn codex_hook_given_its_shell_line_split_into_arguments_still_records_the_request() {
    let scratch = tempfile::tempdir().unwrap();
    let id = "7c9e2f41-3b8a-4d6e-9f05-000000000002";
    let input = format!(r#"{{"session_id":"{id}","hook_event_name":"PermissionRequest"}}"#);
    let split = [">/dev/null", "2>&1", "||", "cat", ">/dev/null"];

    let output = hooked_with(scratch.path(), &split, input.as_bytes());

    let statuses = scratch.path().join("state/harbour/codex");
    assert!(output.status.success());
    assert!(output.stdout.is_empty());
    assert!(output.stderr.is_empty());
    assert!(hook::waiting(&statuses, id, None).is_some());
}

#[test]
fn codex_hook_run_from_a_card_records_which_conversation_that_cards_codex_is_on() {
    let scratch = tempfile::tempdir().unwrap();
    let id = "7c9e2f41-3b8a-4d6e-9f05-000000000003";
    let card = "3d2c1b0a-9f8e-4d7c-8b6a-5f4e3d2c1b0a";
    let input = format!(r#"{{"session_id":"{id}","hook_event_name":"Stop"}}"#);

    let output = hooked_for(scratch.path(), card, input.as_bytes());

    let statuses = scratch.path().join("state/harbour/codex");
    assert!(output.status.success());
    assert!(output.stdout.is_empty());
    assert!(output.stderr.is_empty());
    assert_eq!(hook::card(&statuses, card).as_deref(), Some(id));
}

#[test]
fn codex_hook_reads_its_input_to_the_end_however_long() {
    let scratch = tempfile::tempdir().unwrap();
    let input = vec![b' '; 20 * 1024 * 1024];

    let output = hooked(scratch.path(), &input);

    assert!(output.status.success());
}

#[test]
fn codex_hook_with_input_it_cannot_read_exits_zero_and_prints_nothing() {
    let scratch = tempfile::tempdir().unwrap();

    let output = hooked(scratch.path(), b"not json");

    assert!(output.status.success());
    assert!(output.stdout.is_empty());
    assert!(output.stderr.is_empty());
}

fn topic(word: &str) -> String {
    answer(word, false).unwrap()
}

fn version_line() -> String {
    format!("harbour {}\n", env!("CARGO_PKG_VERSION"))
}

fn launch(args: &[&str]) -> Output {
    let home = tempfile::tempdir().unwrap();
    Command::new(env!("CARGO_BIN_EXE_harbour"))
        .args(args)
        .env("HOME", home.path())
        .env_remove("XDG_CONFIG_HOME")
        .output()
        .unwrap()
}

fn launch_at_home(home: &std::path::Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_harbour"))
        .args(args)
        .env("HOME", home)
        .env_remove("XDG_CONFIG_HOME")
        .env("XDG_STATE_HOME", home.join("state"))
        .current_dir(home)
        .output()
        .unwrap()
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn launch_with_bytes(arg: &[u8]) -> Output {
    let home = tempfile::tempdir().unwrap();
    Command::new(env!("CARGO_BIN_EXE_harbour"))
        .arg(OsStr::from_bytes(arg))
        .env("HOME", home.path())
        .env_remove("XDG_CONFIG_HOME")
        .output()
        .unwrap()
}

fn log_folder(home: &std::path::Path) -> std::path::PathBuf {
    let logs = home.join("state/harbour/log");
    std::fs::create_dir_all(&logs).unwrap();
    logs
}

fn write_aged(path: &std::path::Path, seconds: u64) {
    let file = std::fs::File::create(path).unwrap();
    let then = std::time::SystemTime::now() - std::time::Duration::from_secs(seconds);
    file.set_modified(then).unwrap();
}

fn hooked(home: &std::path::Path, input: &[u8]) -> Output {
    hooked_with(home, &[], input)
}

fn hooked_with(home: &std::path::Path, args: &[&str], input: &[u8]) -> Output {
    hook_run(hook_command(home, args), input)
}

fn hooked_for(home: &std::path::Path, card: &str, input: &[u8]) -> Output {
    let mut command = hook_command(home, &[]);
    command.env(hook::CARD, card);
    hook_run(command, input)
}

fn hook_command(home: &std::path::Path, args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_harbour"));
    command
        .arg("codex-hook")
        .args(args)
        .env("HOME", home)
        .env_remove("XDG_CONFIG_HOME")
        .env_remove(hook::CARD)
        .env("XDG_STATE_HOME", home.join("state"));
    command
}

fn hook_run(mut command: Command, input: &[u8]) -> Output {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    child.wait_with_output().unwrap()
}
