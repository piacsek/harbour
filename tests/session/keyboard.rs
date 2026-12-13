use std::thread::sleep;
use std::time::{Duration, Instant};

use harbour::keys::Keyboard;
use harbour::session::{Role, Session};

use crate::{COLS, ROWS, deadline, opened_as, replied, start, wait_for};

const CLAUDE_CODE: &str = "\\033[<u\\033[>5u\\033[>4;2m";
const ALTERNATE: &str = "\\033[?1049h";
const MAIN: &str = "\\033[?1049l";
const CODEX: &str = "\\033[>4;0m\\033[>5u";

#[test]
fn a_session_whose_program_asked_for_nothing_gets_legacy_keys() {
    let session = listening("echo ready; sleep 5");
    wait_for(&session, "ready");
    assert_eq!(session.keyboard(), Keyboard::Legacy);
}

#[test]
fn a_session_whose_program_asked_for_modify_other_keys_gets_the_xterm_form() {
    let session = listening("printf '\\033[>4;2m'; echo ready; sleep 5");
    assert_eq!(keyboard_once(&session, "ready"), Keyboard::XtermTwo);
}

#[test]
fn a_session_whose_program_asked_for_modify_other_keys_level_one_gets_the_xterm_level_one_form() {
    let session = listening("printf '\\033[>4;1m'; echo ready; sleep 5");
    assert_eq!(keyboard_once(&session, "ready"), Keyboard::XtermOne);
}

#[test]
fn a_session_whose_program_reset_modify_other_keys_gets_legacy_keys() {
    let session = listening("printf '\\033[>4;2m\\033[>4m'; echo ready; sleep 5");
    assert_eq!(keyboard_once(&session, "ready"), Keyboard::Legacy);
}

#[test]
fn a_session_whose_program_disabled_modify_other_keys_gets_legacy_keys() {
    let session = listening("printf '\\033[>4;2m\\033[>4n'; echo ready; sleep 5");
    assert_eq!(keyboard_once(&session, "ready"), Keyboard::Legacy);
}

#[test]
fn a_session_whose_program_disabled_modify_function_keys_keeps_the_xterm_form() {
    let session = listening("printf '\\033[>4;2m\\033[>n\\033[>2n'; echo ready; sleep 5");
    assert_eq!(keyboard_once(&session, "ready"), Keyboard::XtermTwo);
}

#[test]
fn a_session_whose_program_set_modify_other_keys_to_zero_gets_legacy_keys() {
    let session = listening("printf '\\033[>4;2m\\033[>4;0m'; echo ready; sleep 5");
    assert_eq!(keyboard_once(&session, "ready"), Keyboard::Legacy);
}

#[test]
fn a_session_whose_program_pushed_kitty_disambiguation_gets_the_kitty_form() {
    let session = listening("printf '\\033[>1u'; echo ready; sleep 5");
    assert_eq!(keyboard_once(&session, "ready"), Keyboard::Kitty);
}

#[test]
fn a_session_whose_program_pushed_neovims_kitty_flags_gets_the_kitty_form() {
    let session = listening("printf '\\033[>3u'; echo ready; sleep 5");
    assert_eq!(keyboard_once(&session, "ready"), Keyboard::Kitty);
}

#[test]
fn a_session_whose_program_pushed_kitty_flags_without_disambiguation_gets_legacy_keys() {
    let session = listening("printf '\\033[>8u'; echo ready; sleep 5");
    assert_eq!(keyboard_once(&session, "ready"), Keyboard::Legacy);
}

#[test]
fn a_session_whose_program_popped_its_kitty_flags_gets_legacy_keys() {
    let session = listening("printf '\\033[>1u\\033[<u'; echo ready; sleep 5");
    assert_eq!(keyboard_once(&session, "ready"), Keyboard::Legacy);
}

#[test]
fn a_session_whose_program_popped_one_of_two_kitty_pushes_keeps_the_kitty_form() {
    let session = listening("printf '\\033[>1u\\033[>1u\\033[<1u'; echo ready; sleep 5");
    assert_eq!(keyboard_once(&session, "ready"), Keyboard::Kitty);
}

#[test]
fn a_session_whose_program_set_kitty_disambiguation_gets_the_kitty_form() {
    let session = listening("printf '\\033[=1;1u'; echo ready; sleep 5");
    assert_eq!(keyboard_once(&session, "ready"), Keyboard::Kitty);
}

#[test]
fn a_session_whose_program_cleared_kitty_disambiguation_gets_legacy_keys() {
    let session = listening("printf '\\033[=1u\\033[=1;3u'; echo ready; sleep 5");
    assert_eq!(keyboard_once(&session, "ready"), Keyboard::Legacy);
}

#[test]
fn a_session_whose_program_asked_for_both_forms_gets_the_kitty_form() {
    let session = listening("printf '\\033[>4;2m\\033[>1u'; echo ready; sleep 5");
    assert_eq!(keyboard_once(&session, "ready"), Keyboard::Kitty);
}

#[test]
fn a_kitty_keyboard_query_is_answered_with_no_flags_before_a_push() {
    let session = listening(&replied("\\033[?u", 5));
    let expected = "reply:[?0u";
    let screen = wait_for(&session, expected);
    assert!(screen.contains(expected), "{screen}");
}

#[test]
fn a_kitty_keyboard_query_is_answered_with_the_disambiguation_it_pushed() {
    let session = listening(&replied("\\033[>3u\\033[?u", 5));
    let expected = "reply:[?1u";
    let screen = wait_for(&session, expected);
    assert!(screen.contains(expected), "{screen}");
}

#[test]
fn a_terminal_reset_forgets_what_the_program_asked_for() {
    let session = listening("printf '\\033[>4;2m\\033[>1u'; printf '\\033c'; echo ready; sleep 5");
    assert_eq!(keyboard_once(&session, "ready"), Keyboard::Legacy);
}

#[test]
fn a_request_after_a_terminal_reset_is_kept() {
    let session = listening("printf '\\033c\\033[>4;2m'; echo ready; sleep 5");
    assert_eq!(keyboard_once(&session, "ready"), Keyboard::XtermTwo);
}

#[test]
fn a_session_whose_program_exited_forgets_what_it_asked_for() {
    let mut session = listening("printf '\\033[>4;2m'; echo ready; sleep 0.3");
    wait_for(&session, "ready");
    let deadline = Instant::now() + 5 * deadline();
    while session.exit().is_none() && Instant::now() < deadline {
        sleep(Duration::from_millis(20));
    }
    assert_eq!(settled(&session, Keyboard::Legacy), Keyboard::Legacy);
}

#[test]
fn a_session_whose_screen_was_reset_keeps_the_keys_its_program_asked_for() {
    let mut session = opened_as(
        Role::Picker,
        &asking_wide_at_the_edge(),
        &std::env::temp_dir(),
        ROWS,
        160,
    )
    .unwrap();
    wait_for(&session, "ready");
    session.resize(ROWS, 159);
    session.send(b"x");
    sleep(Duration::from_millis(300));

    session.resize(ROWS, 159);

    assert!(session.take_panics() > 0);
    assert_eq!(session.keyboard(), Keyboard::XtermTwo);
}

#[test]
fn claude_code_asking_for_modify_other_keys_gets_the_xterm_form() {
    let session = start("printf '\\033[>4;2m'; echo ready; sleep 5");
    assert_eq!(keyboard_once(&session, "ready"), Keyboard::XtermTwo);
}

#[test]
fn claude_code_pushing_kitty_disambiguation_gets_the_kitty_form() {
    let session = start("printf '\\033[>1u'; echo ready; sleep 5");
    assert_eq!(keyboard_once(&session, "ready"), Keyboard::Kitty);
}

#[test]
fn claude_codes_startup_request_gets_the_kitty_form_over_modify_other_keys() {
    let session = start(&format!("printf '{CLAUDE_CODE}'; echo ready; sleep 5"));
    assert_eq!(keyboard_once(&session, "ready"), Keyboard::Kitty);
}

#[test]
fn claude_code_popping_the_flags_it_pushed_at_startup_gets_the_xterm_form_it_asked_for() {
    let session = start(&format!(
        "printf '{CLAUDE_CODE}\\033[<u'; echo ready; sleep 5"
    ));
    assert_eq!(keyboard_once(&session, "ready"), Keyboard::XtermTwo);
}

#[test]
fn a_pop_before_any_push_leaves_no_flags_for_claude_codes_query() {
    let session = start(&replied("\\033[<u\\033[?u", 5));
    let expected = "reply:[?0u";
    let screen = wait_for(&session, expected);
    assert!(screen.contains(expected), "{screen}");
}

#[test]
fn claude_codes_query_after_its_startup_request_is_answered_with_disambiguation() {
    let session = start(&replied(&format!("{CLAUDE_CODE}%1200s\\033[?u"), 5));
    let expected = "reply:[?1u";
    let screen = wait_for(&session, expected);
    assert!(screen.contains(expected), "{screen}");
}

#[test]
fn a_kitty_keyboard_query_from_claude_code_is_answered_before_its_device_attributes() {
    let session = start(&replied("\\033[?u\\033[c", 14));
    let expected = "reply:[?0u[?62;22c";
    let screen = wait_for(&session, expected);
    assert!(screen.contains(expected), "{screen}");
}

#[test]
fn a_program_claude_code_opened_on_the_alternate_screen_gets_only_the_xterm_form_it_asked_for() {
    let session = start(&format!(
        "printf '{CLAUDE_CODE}{ALTERNATE}'; echo ready; sleep 5"
    ));
    assert_eq!(keyboard_once(&session, "ready"), Keyboard::XtermTwo);
}

#[test]
fn claude_code_back_from_the_alternate_screen_gets_its_kitty_flags_again() {
    let session = start(&format!(
        "printf '{CLAUDE_CODE}{ALTERNATE}\\033[>1u\\033[<u{MAIN}'; echo ready; sleep 5"
    ));
    assert_eq!(keyboard_once(&session, "ready"), Keyboard::Kitty);
}

#[test]
fn a_kitty_query_on_the_alternate_screen_is_answered_with_its_own_flags() {
    let session = start(&replied(&format!("{CLAUDE_CODE}{ALTERNATE}\\033[?u"), 5));
    let expected = "reply:[?0u";
    let screen = wait_for(&session, expected);
    assert!(screen.contains(expected), "{screen}");
}

#[test]
fn a_program_pushing_on_the_alternate_screen_gets_the_kitty_form_there() {
    let session = listening(&format!(
        "printf '{ALTERNATE}\\033[>1u'; echo ready; sleep 5"
    ));
    assert_eq!(keyboard_once(&session, "ready"), Keyboard::Kitty);
}

#[test]
fn flags_pushed_on_the_alternate_screen_do_not_reach_the_main_screen() {
    let session = listening(&format!(
        "printf '{ALTERNATE}\\033[>1u{MAIN}'; echo ready; sleep 5"
    ));
    assert_eq!(keyboard_once(&session, "ready"), Keyboard::Legacy);
}

#[test]
fn flags_left_on_the_alternate_screen_are_there_again_when_it_is_reentered() {
    let session = listening(&format!(
        "printf '{ALTERNATE}\\033[>1u{MAIN}{ALTERNATE}'; echo ready; sleep 5"
    ));
    assert_eq!(keyboard_once(&session, "ready"), Keyboard::Kitty);
}

#[test]
fn a_terminal_reset_forgets_the_alternate_screens_flags_too() {
    let session = listening(&format!(
        "printf '{ALTERNATE}\\033[>1u\\033c{ALTERNATE}'; echo ready; sleep 5"
    ));
    assert_eq!(keyboard_once(&session, "ready"), Keyboard::Legacy);
}

#[test]
fn codexs_startup_request_gets_the_kitty_form() {
    let session = start(&format!("printf '{CODEX}'; echo ready; sleep 5"));
    assert_eq!(keyboard_once(&session, "ready"), Keyboard::Kitty);
}

#[test]
fn codexs_query_after_its_startup_request_is_answered_with_disambiguation() {
    let session = start(&replied(&format!("{CODEX}\\033[?u"), 5));
    let expected = "reply:[?1u";
    let screen = wait_for(&session, expected);
    assert!(screen.contains(expected), "{screen}");
}

#[test]
fn an_editor_asking_for_modify_other_keys_gets_the_xterm_form() {
    let command = [
        "/bin/sh".to_string(),
        "-c".into(),
        "printf '\\033[>4;2m'; echo ready; sleep 5".into(),
    ];
    let session = opened_as(Role::Editor, &command, &std::env::temp_dir(), ROWS, COLS).unwrap();
    assert_eq!(keyboard_once(&session, "ready"), Keyboard::XtermTwo);
}

fn keyboard_once(session: &Session, text: &str) -> Keyboard {
    wait_for(session, text);
    session.keyboard()
}

fn settled(session: &Session, expected: Keyboard) -> Keyboard {
    let deadline = Instant::now() + 5 * deadline();
    while session.keyboard() != expected && Instant::now() < deadline {
        sleep(Duration::from_millis(20));
    }
    session.keyboard()
}

fn asking_wide_at_the_edge() -> [String; 3] {
    let script = "printf '\\033[>4;2m'; \
                  trap 'printf \"\\033[1;1H%*s\" \"$(stty size | cut -d\" \" -f2)\" \"\"' WINCH; \
                  cols=$(stty size | cut -d' ' -f2); \
                  printf '\\033[1;%dH\\343\\201\\202' $((cols-1)); \
                  printf '\\033[3;1Hready\\033[5;1H'; \
                  stty raw -echo; \
                  while :; do dd bs=1 count=1 2>/dev/null; done";
    ["/bin/sh".to_string(), "-c".into(), script.into()]
}

fn listening(script: &str) -> Session {
    let command = ["/bin/sh".to_string(), "-c".into(), script.into()];
    opened_as(Role::Picker, &command, &std::env::temp_dir(), ROWS, COLS).unwrap()
}
