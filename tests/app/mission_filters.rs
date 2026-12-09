use std::fs;

use crossterm::event::{KeyCode, KeyModifiers};
use harbour::mission::{Marks, marks, nothing, typing};
use harbour::state::State;
use ratatui::layout::Position;
use ratatui::style::Color;
use ratatui::text::Line;

use crate::mission_order::{wait, waiting_sessions};
use crate::{
    heading, label, mission, mission_footer, needs_a_terminal, sessions, sidebar_name, text,
    zoomed_footer,
};

#[test]
fn w_shows_only_the_waiting_sessions_and_says_so_on_the_title_row() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = waiting_sessions(scratch.path(), 3);
    wait(scratch.path(), 2);
    mission(&mut screen);
    screen.wait_for(&label(1, State::Blocked, "acme-home 2"));

    screen.press('w');

    let shown = screen.draw();
    let top = shown.lines().next().unwrap_or_default();
    assert!(top.contains(&mark(waiting())), "{shown}");
    assert!(shown.contains("acme agent 2"), "{shown}");
    assert!(!shown.contains("acme agent 1"), "{shown}");
    assert!(!shown.contains("acme agent 3"), "{shown}");
}

#[test]
fn w_again_shows_every_session() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = waiting_sessions(scratch.path(), 3);
    wait(scratch.path(), 2);
    mission(&mut screen);
    screen.wait_for(&label(1, State::Blocked, "acme-home 2"));

    screen.press('w');
    screen.press('w');

    let shown = screen.wait_for_all(&["acme agent 1", "acme agent 2", "acme agent 3"]);
    let top = shown.lines().next().unwrap_or_default();
    assert!(!top.contains(&mark(waiting())), "{shown}");
}

#[test]
fn w_with_none_waiting_says_no_session_is_waiting() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 3);
    mission(&mut screen);

    screen.press('w');

    let shown = screen.draw();
    assert!(shown.contains(&text(&nothing(""))), "{shown}");
    assert!(!shown.contains("acme agent 1"), "{shown}");
    assert!(shown.starts_with(&heading()), "{shown}");
}

#[test]
fn mission_control_opens_with_w_on_and_none_waiting() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 3);
    mission(&mut screen);
    screen.press('w');
    mission(&mut screen);

    mission(&mut screen);

    let shown = screen.draw();
    assert!(shown.starts_with(&heading()), "{shown}");
    assert!(shown.contains(&text(&nothing(""))), "{shown}");
}

#[test]
fn moves_and_turns_with_nothing_shown_keep_mission_control_open() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 3);
    mission(&mut screen);
    screen.press('w');

    screen.press('j');
    screen.key(KeyCode::Left, KeyModifiers::NONE);
    screen.press(']');
    screen.press('[');

    let shown = screen.draw();
    assert!(shown.starts_with(&heading()), "{shown}");
    assert!(shown.contains(&text(&nothing(""))), "{shown}");
}

#[test]
fn typing_a_filter_after_a_failure_shows_the_typing_line() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 1);
    mission(&mut screen);
    screen.prefixed('y');

    screen.type_text("/api");

    let shown = screen.draw();
    let last = shown.lines().last().unwrap_or_default();
    assert!(last.contains(&typed_line("api")), "{shown}");
}

#[test]
fn a_failure_while_typing_the_filter_leaves_the_typing_line() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 1);
    mission(&mut screen);
    screen.type_text("/ap");

    screen.prefixed('y');

    let shown = screen.draw();
    let last = shown.lines().last().unwrap_or_default();
    assert!(last.contains(&typed_line("ap")), "{shown}");
}

#[test]
fn ctrl_h_takes_the_last_character_of_the_filter_as_backspace_does() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 3);
    mission(&mut screen);
    screen.type_text("/home 33");

    screen.key(KeyCode::Char('h'), KeyModifiers::CONTROL);

    let shown = screen.draw();
    assert!(shown.contains(&typed_line("home 3")), "{shown}");
}

#[test]
fn a_zoomed_session_that_stops_waiting_under_w_stays_zoomed_and_typed_to() {
    needs_a_terminal();
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = waiting_sessions(scratch.path(), 3);
    wait(scratch.path(), 2);
    mission(&mut screen);
    screen.wait_for(&label(1, State::Blocked, "acme-home 2"));
    screen.press('w');
    screen.press('z');
    screen.wait_for(&zoomed_footer("acme-home 2"));

    for file in fs::read_dir(scratch.path().join("registry")).unwrap() {
        fs::write(file.unwrap().path(), r#"{"status":"busy"}"#).unwrap();
    }
    screen.wait_until("acme-home 2 to stop waiting", |shown| {
        !shown.contains(&label(1, State::Blocked, "acme-home 2"))
    });
    screen.type_text("hi\r");

    let shown = screen.wait_for("acme agent 2 got: hi");
    assert!(shown.contains(&zoomed_footer("acme-home 2")), "{shown}");
}

#[test]
fn slash_filters_the_tiles_by_title_as_typed_whatever_the_case() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 3);
    mission(&mut screen);

    screen.type_text("/HOME 2");

    let shown = screen.draw();
    assert!(
        shown.contains(&label(1, State::Unknown, "acme-home 2")),
        "{shown}"
    );
    assert!(!shown.contains("acme agent 1"), "{shown}");
    assert!(!shown.contains("acme agent 3"), "{shown}");
}

#[test]
fn while_typing_the_last_row_shows_the_filter_and_grid_keys_reach_it() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 3);
    mission(&mut screen);

    screen.type_text("/ws1");

    let shown = screen.draw();
    let last = shown.lines().last().unwrap_or_default();
    assert!(last.contains(&typed_line("ws1")), "{shown}");
    assert!(!shown.contains(&mission_footer()), "{shown}");
    let top = shown.lines().next().unwrap_or_default();
    assert!(!top.contains(&mark(waiting())), "{shown}");
}

#[test]
fn backspace_takes_the_last_character_of_the_filter() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 3);
    mission(&mut screen);
    screen.type_text("/home 33");

    screen.key(KeyCode::Backspace, KeyModifiers::NONE);

    let shown = screen.draw();
    assert!(shown.contains(&typed_line("home 3")), "{shown}");
    assert!(shown.contains("acme agent 3"), "{shown}");
}

#[test]
fn a_filter_matching_nothing_says_so() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 3);
    mission(&mut screen);

    screen.type_text("/zz");

    let shown = screen.draw();
    assert!(shown.contains(&text(&nothing("zz"))), "{shown}");
    assert!(!shown.contains("acme agent"), "{shown}");
}

#[test]
fn enter_keeps_the_filter_on_the_title_row_and_gives_the_keys_back() {
    needs_a_terminal();
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 3);
    mission(&mut screen);
    screen.type_text("/home 3\r");

    let shown = screen.draw();
    let top = shown.lines().next().unwrap_or_default();
    assert!(top.contains(&mark(query("home 3"))), "{shown}");
    assert!(shown.contains(&mission_footer()), "{shown}");

    screen.press('1');
    screen.key(KeyCode::Enter, KeyModifiers::NONE);
    screen.type_text("hi\r");
    let shown = screen.wait_for("acme agent 3 got: hi");
    assert!(shown.contains(&zoomed_footer("acme-home 3")), "{shown}");
}

#[test]
fn escape_clears_the_filter_then_leaves() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 3);
    mission(&mut screen);
    screen.type_text("/home 3\r");

    screen.key(KeyCode::Esc, KeyModifiers::NONE);

    let shown = screen.draw();
    assert!(shown.contains("acme agent 1"), "{shown}");
    assert!(shown.starts_with(&heading()), "{shown}");
    let top = shown.lines().next().unwrap_or_default();
    assert!(!top.contains(&mark(query("home 3"))), "{shown}");

    screen.key(KeyCode::Esc, KeyModifiers::NONE);

    let shown = screen.draw();
    assert!(shown.contains(&sidebar_name()), "{shown}");
}

#[test]
fn escape_while_typing_clears_the_filter_and_stays() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 3);
    mission(&mut screen);
    screen.type_text("/home 3");

    screen.key(KeyCode::Esc, KeyModifiers::NONE);

    let shown = screen.draw();
    assert!(shown.contains("acme agent 1"), "{shown}");
    assert!(shown.contains(&mission_footer()), "{shown}");
}

#[test]
fn the_filter_is_cleared_when_mission_control_opens_again() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 3);
    mission(&mut screen);
    screen.type_text("/home 3\r");

    mission(&mut screen);
    mission(&mut screen);

    let shown = screen.draw();
    assert!(shown.contains("acme agent 1"), "{shown}");
    let top = shown.lines().next().unwrap_or_default();
    assert!(!top.contains(&mark(query("home 3"))), "{shown}");
}

#[test]
fn the_filter_combines_with_w() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = waiting_sessions(scratch.path(), 3);
    wait(scratch.path(), 2);
    wait(scratch.path(), 3);
    mission(&mut screen);
    screen.wait_for_all(&[
        &label(1, State::Blocked, "acme-home 2"),
        &label(2, State::Blocked, "acme-home 3"),
    ]);

    screen.press('w');
    screen.type_text("/home 3");

    let shown = screen.draw();
    assert!(
        shown.contains(&label(1, State::Blocked, "acme-home 3")),
        "{shown}"
    );
    assert!(!shown.contains("acme agent 2"), "{shown}");
}

#[test]
fn a_letter_goes_in_at_the_cursor_of_the_filter() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 3);
    mission(&mut screen);
    screen.type_text("/home3");

    screen.key(KeyCode::Left, KeyModifiers::NONE);
    screen.press(' ');

    let shown = screen.draw();
    assert!(shown.contains(&typed_line("home 3")), "{shown}");
}

#[test]
fn ctrl_w_takes_the_last_word_off_the_filter() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 3);
    mission(&mut screen);
    screen.type_text("/acme home");

    screen.key(KeyCode::Char('w'), KeyModifiers::CONTROL);

    let shown = screen.draw();
    assert!(shown.contains(&typed_line("acme ")), "{shown}");
}

#[test]
fn the_terminal_cursor_sits_after_the_filter() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 3);
    mission(&mut screen);

    screen.type_text("/home");

    let shown = screen.draw();
    assert_eq!(screen.cursor(), Some(after(&shown, "/home")));
}

#[test]
fn the_terminal_cursor_follows_left_in_the_filter() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 3);
    mission(&mut screen);
    screen.type_text("/home");

    screen.key(KeyCode::Left, KeyModifiers::NONE);

    let shown = screen.draw();
    assert_eq!(screen.cursor(), Some(after(&shown, "/hom")));
}

#[test]
fn the_terminal_cursor_sits_after_the_filter_beside_the_waiting_mark() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = waiting_sessions(scratch.path(), 3);
    wait(scratch.path(), 2);
    mission(&mut screen);
    screen.wait_for(&label(1, State::Blocked, "acme-home 2"));

    screen.type_text("/home");

    let shown = screen.draw();
    assert_eq!(screen.cursor(), Some(after(&shown, "/home")));
}

#[test]
fn enter_leaves_no_terminal_cursor_on_the_filter() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 3);
    mission(&mut screen);
    screen.type_text("/home");

    screen.key(KeyCode::Enter, KeyModifiers::NONE);

    screen.draw();
    assert_eq!(screen.cursor(), None);
}

fn mark(shown: Marks) -> String {
    text(&marks(&Line::default(), &shown, Color::Cyan, 120))
}

fn waiting() -> Marks<'static> {
    Marks {
        waiting: true,
        ..Marks::default()
    }
}

fn query(query: &str) -> Marks<'_> {
    Marks {
        query,
        ..Marks::default()
    }
}

fn typed_line(query: &str) -> String {
    text(&typing(query, usize::MAX, 0, 120).0)
}

fn after(shown: &str, typed: &str) -> Position {
    let row = shown.lines().count() - 1;
    let line = shown.lines().nth(row).unwrap();
    let x = line[..line.rfind(typed).unwrap()].chars().count() + typed.chars().count();
    Position::new(u16::try_from(x).unwrap(), u16::try_from(row).unwrap())
}
