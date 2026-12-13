use std::ffi::OsStr;
use std::io::Write;
use std::os::unix::ffi::OsStrExt;
use std::process::{Command, Output, Stdio};

use harbour::agent::codex::hook;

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
fn help_prints_the_usage_on_stdout() {
    assert_eq!(stdout(&launch(&["--help"])), USAGE);
}

#[test]
fn help_exits_zero() {
    assert!(launch(&["--help"]).status.success());
}

#[test]
fn the_short_help_flag_prints_the_usage() {
    assert_eq!(stdout(&launch(&["-h"])), USAGE);
}

#[test]
fn the_short_help_flag_exits_zero() {
    assert!(launch(&["-h"]).status.success());
}

#[test]
fn the_help_word_prints_the_usage() {
    assert_eq!(stdout(&launch(&["help"])), USAGE);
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
fn edit_help_prints_the_usage_on_stdout() {
    assert_eq!(stdout(&launch(&["edit", "--help"])), USAGE);
}

#[test]
fn edit_help_exits_zero() {
    assert_eq!(launch(&["edit", "--help"]).status.code(), Some(0));
}

#[test]
fn edit_with_the_short_help_flag_prints_the_usage_on_stdout() {
    assert_eq!(stdout(&launch(&["edit", "-h"])), USAGE);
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

const USAGE: &str = "harbour: Harbour: where shipping begins

usage: harbour [--demo | --help | --version | changelog | status | log | config | edit [--] <file>]

With no argument on a terminal, harbour opens a sidebar of Claude Code sessions
beside a live pane. --demo opens the same with made-up sessions: no claude needed.
C-/ is harbour's prefix: press it, then a key, from the sidebar or any pane.
C-/ ? shows the keys and what the dots mean, C-/ c the changelog. C-/ C-/
switches to the session selected before, and again back; C-/ p sends C-/ to the
program. Most terminals send C-/ as C-_, the same key.
Settings come from $XDG_CONFIG_HOME/harbour/config.toml, else
~/.config/harbour/config.toml, read at start: editor, picker and
session_command (each a list: the program, then its arguments), editor_dir
(\"root\", \"exact\" or \"mirror\", see C-l), sidebar_width (columns), sidebar
(\"cards\", the default, or \"compact\": one row while idle or ended, two
while working, three while waiting on you), accent (a colour name or #rrggbb),
nerd_font (true draws Nerd Font icons), hints (false hides the most-used keys
under the cards), check_updates (false stops harbour asking GitHub, at most
once a day, whether a newer release is out; one shows as v<version> with an
arrow on the sidebar) and claude_icon (the glyph before claude with nerd_font
on: \"sparkle\", the default, or \"clawd\", U+100000, which only a font of your
own draws; in Ghostty, map it with font-codepoint-map = U+100000=<font family>).
session_command runs for the first agent among its words, claude or codex, so
a wrapper such as npx codex runs Codex; one naming neither runs for Claude
Code, and the other agent runs its own program. codex_icon is the glyph
before codex: \"console\", the default, or \"openai\", U+100001, mapped the
same way. HARBOUR_EDITOR, HARBOUR_DIR_PICKER, HARBOUR_SESSION_COMMAND and
HARBOUR_PREFIX outrank the file's editor, picker, session_command and prefix;
the other settings are read from the file only. prefix names another prefix
(C-] or C-Space, for one), and a [keys] table moves an action to another key,
or to none, as zoom = \"f\" or usage = \"none\". A [colors] table sets the
colour of repository (in the zoomed headline and Mission Control), branch and
pull_request (each a colour name or #rrggbb; blue, magenta and cyan by
default). config prints each setting and where it comes from.
With claude and codex both on PATH, n opens a new session window: the
directory (the selected card's) and the agent (the last one started), j k
between them, l picks another directory, h l the agent, Enter starts.
The picker runs fzf over the directory harbour was opened in, zoxide's list, the
directories Claude Code ran in, newest first, and the subdirectories, or over
what picker_list prints in place of all but the first (a list: the program,
then its arguments; read from the file only). In fzf, ctrl-o opens the typed
text as a path, as its header says: ~/ is the home directory, a relative path
starts where harbour was opened. HARBOUR_DIR_PICKER names another picker.
x ends a running session after asking and keeps its card, marked exited; X
ends it the same way and removes the card. On a card that ended, both remove it.
A card that has not run for tidy_after (\"6h\" by default, or \"off\";
HARBOUR_TIDY_AFTER outranks the file) is removed the same way.
C-c in the sidebar quits as C-/ q does, asking while a session runs, and C-c
again says yes when nothing is unsaved; in a pane, C-c goes to the program.
C-z is never sent to a session's programs, so none can suspend itself.
C-/ s lists every session in fzf and Enter jumps to the one picked; with a
picker other than fzf it says so.
C-/ r renames the selected card: type a title in the popup that opens, Enter
saves it, Esc cancels, and an empty title brings back Claude Code's.
C-l opens nvim at Claude Code's repository root, or with editor_dir = \"exact\"
in the folder the session started in; with \"mirror\" there too, unless Claude
Code is in another checkout of the same repository (a git worktree, say): then
in that folder of it, or at its root when it lacks the folder, and at Claude
Code's repository root once that folder is gone. HARBOUR_EDITOR names another.
C-Backspace acts as C-h. In Neovim, C-h goes back only from the leftmost window,
in normal mode.
With vim-tmux-navigator, add harbour to the processes it sends C-h, C-j, C-k
and C-l to. When tmux binds C-j and C-k itself, as that plugin does, C-j and
C-k from the sidebar and Claude Code move to the pane below or above harbour,
when there is one.
Under tmux, a newline is Shift-Enter with extended-keys on, else Alt-Enter.
C-/ 1 to C-/ 8 jump to that card, C-/ 9 to the last.
Ctrl may stay held for the key after the prefix: C-/ C-z acts as C-/ z;
a digit with Ctrl held needs a terminal that reports extended keys.
Cards of one repository sit together under its name. J and K move a card
within its group; on a group's first card they move the whole group.
A terminal tmux does not know (Ghostty for one) also needs this line in
tmux.conf for Shift-Enter, with its TERM outside tmux before
the colon; then tmux source-file ~/.tmux.conf, detach and attach again:
  set -as terminal-features 'xterm-ghostty:extkeys'
A C-; prefix needs a terminal that reports extended keys (xterm's
modifyOtherKeys), else C-; arrives as a plain ; and the prefix never opens.
Under tmux, it also needs extended-keys on, and the extkeys line above for a
terminal tmux does not know.
C-/ z zooms the selected session to the whole screen, and back.
C-/ - and C-/ = make the sidebar 2 columns narrower or wider, from 15 columns to
half the terminal, until harbour quits.
C-/ \\ shows Claude Code on the left and its editor on the right, each in half the
terminal, and back; C-l and C-h move between the halves. It needs 120 columns;
narrower, the focused half fills the screen until the terminal widens. C-/ {
and C-/ } put Claude Code in the left or the right half. Swapped, Neovim gives
up C-l only from its rightmost window.
status prints how many sessions of every running harbour are blocked, working,
idle or unknown. For tmux, put #(harbour status) in your status-right, for example
  set -g status-right '#(harbour status) %H:%M'
and raise status-right-length if the counts are cut off.
With HARBOUR_LOG set to anything but empty, harbour keeps a private log of what
it saw and decided, never what was typed, pasted or printed: one file a run
under its state folder, removed after 7 days. log prints the newest one's path:
  tail -f \"$(harbour log)\"
edit <file> opens the file in the Neovim editor of the harbour session whose
repository or worktree holds it (with editor_dir = \"exact\" or \"mirror\",
the folder C-l opens in), selects that session and shows the editor.
It exits 0 when harbour took the file, 3 when no harbour runs or answers, no
session holds the file or the Neovim harbour started did not answer in time or
exited (open it yourself), 2 when harbour or Neovim refused it or harbour went
silent once it had the file (it may still open it), and 1 on a usage error.
In tmux, splits and popups opened at #{pane_current_path} follow the selected
session when harbour is typed at a shell prompt, or when a pane command or a
wrapper script ends with exec harbour.
";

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
