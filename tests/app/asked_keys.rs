use crossterm::event::{KeyCode, KeyModifiers};
use harbour::app::App;
use harbour::editor::Program;
use harbour::picker::Picker;

use crate::{Screen, reading_agent, script};

const XTERM: &str = "\\033[>4;2m";
const KITTY: &str = "\\033[>1u";
const XTERM_ONE: &str = "\\033[>4;1m";
const CLAUDE_CODE: &str = "\\033[<u\\033[>5u\\033[>4;2m";
const PUSHED: &str = "\\033[>5u";
const ALTERNATE: &str = "\\033[?1049h";
const MAIN: &str = "\\033[?1049l";
const CODEX: &str = "\\033[>4;0m\\033[>5u";

#[test]
fn ctrl_escape_reaches_claude_code_that_asked_for_modify_other_keys_as_ctrl_escape() {
    let mut screen = focused(XTERM, 10);

    screen.key(KeyCode::Esc, KeyModifiers::CONTROL);

    let shown = screen.wait_for("acme agent read:");
    assert!(
        shown.contains("acme agent read: 1b 5b 32 37 3b 35 3b 32 37 7e"),
        "{shown}"
    );
}

#[test]
fn ctrl_escape_reaches_claude_code_that_asked_for_the_kitty_protocol_as_ctrl_escape() {
    let mut screen = focused(KITTY, 7);

    screen.key(KeyCode::Esc, KeyModifiers::CONTROL);

    let shown = screen.wait_for("acme agent read:");
    assert!(
        shown.contains("acme agent read: 1b 5b 32 37 3b 35 75"),
        "{shown}"
    );
}

#[test]
fn ctrl_escape_reaches_claude_code_after_its_startup_request_as_ctrl_escape() {
    let mut screen = focused(CLAUDE_CODE, 7);

    screen.key(KeyCode::Esc, KeyModifiers::CONTROL);

    let shown = screen.wait_for("acme agent read:");
    assert!(
        shown.contains("acme agent read: 1b 5b 32 37 3b 35 75"),
        "{shown}"
    );
}

#[test]
fn ctrl_one_reaches_codex_after_its_startup_request_as_ctrl_one() {
    let mut screen = focused(CODEX, 7);

    screen.key(KeyCode::Char('1'), KeyModifiers::CONTROL);

    let shown = screen.wait_for("acme agent read:");
    assert!(
        shown.contains("acme agent read: 1b 5b 34 39 3b 35 75"),
        "{shown}"
    );
}

#[test]
fn ctrl_shift_p_reaches_codex_after_its_startup_request_as_ctrl_shift_p() {
    let mut screen = focused(CODEX, 8);

    screen.key(
        KeyCode::Char('P'),
        KeyModifiers::CONTROL | KeyModifiers::SHIFT,
    );

    let shown = screen.wait_for("acme agent read:");
    assert!(
        shown.contains("acme agent read: 1b 5b 31 31 32 3b 36 75"),
        "{shown}"
    );
}

#[test]
fn ctrl_opening_bracket_reaches_claude_code_that_asked_for_the_kitty_protocol_as_escape() {
    let mut screen = focused(KITTY, 2);

    screen.key(KeyCode::Char('['), KeyModifiers::CONTROL);
    screen.press('z');

    let shown = screen.wait_for("acme agent read:");
    assert!(shown.contains("acme agent read: 1b 7a"), "{shown}");
}

#[test]
fn ctrl_j_with_caps_lock_reaches_claude_code_that_pushed_its_kitty_flags_as_a_line_feed() {
    let mut screen = focused(PUSHED, 1);

    screen.key(KeyCode::Char('J'), KeyModifiers::CONTROL);

    let shown = screen.wait_for("acme agent read:");
    assert!(shown.contains("acme agent read: 0a"), "{shown}");
}

#[test]
fn ctrl_m_with_caps_lock_reaches_claude_code_that_pushed_its_kitty_flags_as_enter() {
    let mut screen = focused(PUSHED, 1);

    screen.key(KeyCode::Char('M'), KeyModifiers::CONTROL);

    let shown = screen.wait_for("acme agent read:");
    assert!(shown.contains("acme agent read: 0d"), "{shown}");
}

#[test]
fn escape_reaches_a_program_claude_code_opened_on_the_alternate_screen_as_a_bare_escape() {
    let mut screen = focused(&format!("{CLAUDE_CODE}{ALTERNATE}"), 2);

    screen.key(KeyCode::Esc, KeyModifiers::NONE);
    screen.press('z');

    let shown = screen.wait_for("acme agent read:");
    assert!(shown.contains("acme agent read: 1b 7a"), "{shown}");
}

#[test]
fn ctrl_escape_reaches_claude_code_back_from_the_alternate_screen_as_ctrl_escape() {
    let mut screen = focused(&format!("{CLAUDE_CODE}{ALTERNATE}{MAIN}"), 7);

    screen.key(KeyCode::Esc, KeyModifiers::CONTROL);

    let shown = screen.wait_for("acme agent read:");
    assert!(
        shown.contains("acme agent read: 1b 5b 32 37 3b 35 75"),
        "{shown}"
    );
}

#[test]
fn ctrl_escape_reaches_an_editor_that_pushed_its_kitty_flags_on_the_alternate_screen_as_ctrl_escape()
 {
    let mut screen = editing(&format!("{ALTERNATE}{KITTY}"), 7);

    screen.key(KeyCode::Esc, KeyModifiers::CONTROL);

    let shown = screen.wait_for("acme editor read:");
    assert!(
        shown.contains("acme editor read: 1b 5b 32 37 3b 35 75"),
        "{shown}"
    );
}

#[test]
fn ctrl_opening_bracket_reaches_claude_code_that_asked_for_modify_other_keys_as_escape() {
    let mut screen = focused(XTERM, 2);

    screen.key(KeyCode::Char('['), KeyModifiers::CONTROL);
    screen.press('z');

    let shown = screen.wait_for("acme agent read:");
    assert!(shown.contains("acme agent read: 1b 7a"), "{shown}");
}

#[test]
fn ctrl_escape_reaches_claude_code_that_asked_for_nothing_as_escape() {
    let mut screen = focused("", 2);

    screen.key(KeyCode::Esc, KeyModifiers::CONTROL);
    screen.press('z');

    let shown = screen.wait_for("acme agent read:");
    assert!(shown.contains("acme agent read: 1b 7a"), "{shown}");
}

#[test]
fn the_prefix_then_p_reaches_claude_code_that_pushed_its_kitty_flags_as_its_undo_byte() {
    let mut screen = focused(PUSHED, 1);

    screen.key(KeyCode::Char('/'), KeyModifiers::CONTROL);
    screen.press('p');

    let shown = screen.wait_for("acme agent read:");
    assert!(shown.contains("acme agent read: 1f"), "{shown}");
}

#[test]
fn ctrl_j_reaches_claude_code_that_pushed_its_kitty_flags_as_a_line_feed() {
    let mut screen = focused(PUSHED, 1);

    screen.key(KeyCode::Char('j'), KeyModifiers::CONTROL);

    let shown = screen.wait_for("acme agent read:");
    assert!(shown.contains("acme agent read: 0a"), "{shown}");
}

#[test]
fn shift_enter_reaches_claude_code_that_asked_for_modify_other_keys_as_shift_enter() {
    let mut screen = focused(XTERM, 10);

    screen.key(KeyCode::Enter, KeyModifiers::SHIFT);

    let shown = screen.wait_for("acme agent read:");
    assert!(
        shown.contains("acme agent read: 1b 5b 32 37 3b 32 3b 31 33 7e"),
        "{shown}"
    );
}

#[test]
fn shift_enter_reaches_claude_code_that_asked_for_nothing_as_a_new_line() {
    let mut screen = focused("", 2);

    screen.key(KeyCode::Enter, KeyModifiers::SHIFT);

    let shown = screen.wait_for("acme agent read:");
    assert!(shown.contains("acme agent read: 1b 0d"), "{shown}");
}

#[test]
fn shift_enter_reaches_claude_code_that_asked_for_the_kitty_protocol_as_shift_enter() {
    let mut screen = focused(KITTY, 7);

    screen.key(KeyCode::Enter, KeyModifiers::SHIFT);

    let shown = screen.wait_for("acme agent read:");
    assert!(
        shown.contains("acme agent read: 1b 5b 31 33 3b 32 75"),
        "{shown}"
    );
}

#[test]
fn ctrl_enter_reaches_claude_code_that_asked_for_the_kitty_protocol_as_ctrl_enter() {
    let mut screen = focused(KITTY, 7);

    screen.key(KeyCode::Enter, KeyModifiers::CONTROL);

    let shown = screen.wait_for("acme agent read:");
    assert!(
        shown.contains("acme agent read: 1b 5b 31 33 3b 35 75"),
        "{shown}"
    );
}

#[test]
fn ctrl_m_reaches_claude_code_that_asked_for_the_kitty_protocol_as_enter() {
    let mut screen = focused(KITTY, 1);

    screen.key(KeyCode::Char('m'), KeyModifiers::CONTROL);

    let shown = screen.wait_for("acme agent read:");
    assert!(shown.contains("acme agent read: 0d"), "{shown}");
}

#[test]
fn ctrl_i_reaches_claude_code_that_asked_for_the_kitty_protocol_as_a_tab() {
    let mut screen = focused(KITTY, 1);

    screen.key(KeyCode::Char('i'), KeyModifiers::CONTROL);

    let shown = screen.wait_for("acme agent read:");
    assert!(shown.contains("acme agent read: 09"), "{shown}");
}

#[test]
fn ctrl_h_in_claude_code_that_asked_for_modify_other_keys_gives_the_keys_back_to_the_sidebar() {
    let mut screen = focused(XTERM, 1);

    screen.key(KeyCode::Char('h'), KeyModifiers::CONTROL);
    screen.key(KeyCode::Enter, KeyModifiers::NONE);
    screen.press('z');

    let shown = screen.wait_for("acme agent read:");
    assert!(shown.contains("acme agent read: 7a"), "{shown}");
}

#[test]
fn ctrl_escape_reaches_an_editor_that_asked_for_modify_other_keys_as_ctrl_escape() {
    let mut screen = editing(XTERM, 10);

    screen.key(KeyCode::Esc, KeyModifiers::CONTROL);

    let shown = screen.wait_for("acme editor read:");
    assert!(
        shown.contains("acme editor read: 1b 5b 32 37 3b 35 3b 32 37 7e"),
        "{shown}"
    );
}

#[test]
fn shift_enter_reaches_an_editor_that_asked_for_modify_other_keys_as_shift_enter() {
    let mut screen = editing(XTERM, 10);

    screen.key(KeyCode::Enter, KeyModifiers::SHIFT);

    let shown = screen.wait_for("acme editor read:");
    assert!(
        shown.contains("acme editor read: 1b 5b 32 37 3b 32 3b 31 33 7e"),
        "{shown}"
    );
}

#[test]
fn ctrl_enter_reaches_an_editor_that_asked_for_the_kitty_protocol_as_ctrl_enter() {
    let mut screen = editing(KITTY, 7);

    screen.key(KeyCode::Enter, KeyModifiers::CONTROL);

    let shown = screen.wait_for("acme editor read:");
    assert!(
        shown.contains("acme editor read: 1b 5b 31 33 3b 35 75"),
        "{shown}"
    );
}

#[test]
fn ctrl_m_reaches_an_editor_that_asked_for_the_kitty_protocol_as_ctrl_m() {
    let mut screen = editing(KITTY, 8);

    screen.key(KeyCode::Char('m'), KeyModifiers::CONTROL);

    let shown = screen.wait_for("acme editor read:");
    assert!(
        shown.contains("acme editor read: 1b 5b 31 30 39 3b 35 75"),
        "{shown}"
    );
}

#[test]
fn ctrl_closing_bracket_reaches_an_editor_that_asked_for_the_kitty_protocol_in_the_kitty_form() {
    let mut screen = editing(KITTY, 7);

    screen.key(KeyCode::Char(']'), KeyModifiers::CONTROL);

    let shown = screen.wait_for("acme editor read:");
    assert!(
        shown.contains("acme editor read: 1b 5b 39 33 3b 35 75"),
        "{shown}"
    );
}

#[test]
fn ctrl_i_reaches_an_editor_that_asked_for_modify_other_keys_level_one_as_a_tab() {
    let mut screen = editing(XTERM_ONE, 1);

    screen.key(KeyCode::Char('i'), KeyModifiers::CONTROL);

    let shown = screen.wait_for("acme editor read:");
    assert!(shown.contains("acme editor read: 09"), "{shown}");
}

#[test]
fn ctrl_i_reaches_an_editor_that_asked_for_modify_other_keys_level_two_as_ctrl_i() {
    let mut screen = editing(XTERM, 11);

    screen.key(KeyCode::Char('i'), KeyModifiers::CONTROL);

    let shown = screen.wait_for("acme editor read:");
    assert!(
        shown.contains("acme editor read: 1b 5b 32 37 3b 35 3b 31 30 35 7e"),
        "{shown}"
    );
}

#[test]
fn ctrl_tab_reaches_an_editor_that_asked_for_the_kitty_protocol_as_ctrl_tab() {
    let mut screen = editing(KITTY, 6);

    screen.key(KeyCode::Tab, KeyModifiers::CONTROL);

    let shown = screen.wait_for("acme editor read:");
    assert!(
        shown.contains("acme editor read: 1b 5b 39 3b 35 75"),
        "{shown}"
    );
}

#[test]
fn shift_enter_reaches_a_picker_that_asked_for_modify_other_keys_as_shift_enter() {
    let mut screen = picking(XTERM, 10);

    screen.key(KeyCode::Enter, KeyModifiers::SHIFT);

    let shown = screen.wait_for("acme picker read:");
    assert!(
        shown.contains("acme picker read: 1b 5b 32 37 3b 32 3b 31 33 7e"),
        "{shown}"
    );
}

#[test]
fn shift_enter_reaches_a_picker_that_asked_for_nothing_as_enter() {
    let mut screen = picking("", 1);

    screen.key(KeyCode::Enter, KeyModifiers::SHIFT);

    let shown = screen.wait_for("acme picker read:");
    assert!(shown.contains("acme picker read: 0d"), "{shown}");
}

#[test]
fn ctrl_m_in_the_sidebar_gives_the_keys_to_the_pane() {
    let mut screen = Screen::new(asking("agent", "", 1));
    screen.press('n');
    screen.wait_for("acme agent ready");

    screen.key(KeyCode::Char('m'), KeyModifiers::CONTROL);
    screen.press('z');

    let shown = screen.wait_for("acme agent read:");
    assert!(shown.contains("acme agent read: 7a"), "{shown}");
}

#[test]
fn ctrl_shift_h_in_claude_code_gives_the_keys_back_to_the_sidebar() {
    let mut screen = focused("", 1);

    screen.key(
        KeyCode::Char('h'),
        KeyModifiers::CONTROL | KeyModifiers::SHIFT,
    );
    screen.key(KeyCode::Enter, KeyModifiers::NONE);
    screen.press('z');

    let shown = screen.wait_for("acme agent read:");
    assert!(shown.contains("acme agent read: 7a"), "{shown}");
}

#[test]
fn ctrl_shift_l_in_claude_code_opens_the_editor() {
    let editor = Program::new("acme-edit", asking("editor", "", 1));
    let mut screen = Screen::editing(reading_agent(), editor);
    screen.press('n');
    screen.wait_for("acme agent ready");
    screen.key(KeyCode::Enter, KeyModifiers::NONE);

    screen.key(
        KeyCode::Char('L'),
        KeyModifiers::CONTROL | KeyModifiers::SHIFT,
    );

    let shown = screen.wait_for("acme editor ready");
    assert!(shown.contains("acme editor ready"), "{shown}");
}

#[test]
fn ctrl_shift_l_reaches_an_editor_that_asked_for_the_kitty_protocol_as_ctrl_shift_l() {
    let mut screen = editing(KITTY, 8);

    screen.key(
        KeyCode::Char('L'),
        KeyModifiers::CONTROL | KeyModifiers::SHIFT,
    );

    let shown = screen.wait_for("acme editor read:");
    assert!(
        shown.contains("acme editor read: 1b 5b 31 30 38 3b 36 75"),
        "{shown}"
    );
}

fn asking(name: &str, request: &str, length: usize) -> Vec<String> {
    script(&format!(
        "stty raw -echo; printf '{request}' >&2; echo 'acme {name} ready' >&2; \
         dd bs=1 count={length} 2>/dev/null | od -An -tx1 | tr -s ' \\n' '  ' | \
         sed 's/^/acme {name} read:/' >&2; exec sleep 600"
    ))
}

fn focused(request: &str, length: usize) -> Screen {
    let mut screen = Screen::new(asking("agent", request, length));
    screen.press('n');
    screen.wait_for("acme agent ready");
    screen.key(KeyCode::Enter, KeyModifiers::NONE);
    screen
}

fn editing(request: &str, length: usize) -> Screen {
    let editor = Program::new("acme-edit", asking("editor", request, length));
    let mut screen = Screen::editing(reading_agent(), editor);
    screen.press('n');
    screen.wait_for("acme agent ready");
    screen.key(KeyCode::Enter, KeyModifiers::NONE);
    screen.key(KeyCode::Char('l'), KeyModifiers::CONTROL);
    screen.wait_for("acme editor ready");
    screen
}

fn picking(request: &str, length: usize) -> Screen {
    let picker = asking("picker", request, length);
    let mut screen = Screen::wide(App::new(reading_agent()).with_picker(Picker::Command(picker)));
    screen.press('n');
    screen.wait_for("acme picker ready");
    screen
}
