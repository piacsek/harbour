use crossterm::event::{KeyCode, KeyModifiers};
use harbour::mission::dots;
use harbour::state::State;

use crate::{in_order, label, mission, needs_a_terminal, sessions, text, zoomed_footer};

#[test]
fn mission_control_opens_on_the_selected_cards_page_with_its_dots() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 12);

    mission(&mut screen);

    let shown = screen.wait_for_all(&["acme agent 12", &label(3, State::Unknown, "acme-home 12")]);
    assert!(!shown.contains("acme agent 9"), "{shown}");
    let last = shown.lines().last().unwrap_or_default();
    assert!(last.ends_with(&text(&dots(11, 12))), "{shown}");
}

#[test]
fn the_left_bracket_turns_to_the_page_before() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 12);
    mission(&mut screen);
    screen.wait_for("acme agent 12");

    screen.press('[');

    let shown = screen.wait_for_all(&["acme agent 9", &label(9, State::Unknown, "acme-home 9")]);
    assert!(!shown.contains("acme agent 12"), "{shown}");
    let last = shown.lines().last().unwrap_or_default();
    assert!(last.ends_with(&text(&dots(0, 12))), "{shown}");
}

#[test]
fn the_right_bracket_turns_to_the_page_after() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 12);
    mission(&mut screen);
    screen.press('[');
    screen.wait_for("acme agent 9");

    screen.press(']');

    let shown = screen.wait_for_all(&["acme agent 12", &label(1, State::Unknown, "acme-home 10")]);
    assert!(!shown.contains("acme agent 9"), "{shown}");
}

#[test]
fn the_footer_sits_in_the_room_the_dots_leave() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 12);

    mission(&mut screen);

    let shown = screen.wait_for("acme agent 12");
    let last = shown.lines().last().unwrap_or_default();
    assert!(
        in_order(last, &["hjkl move", &text(&dots(11, 12))]),
        "{shown}"
    );
}

#[test]
fn a_digit_selects_its_tile_on_the_current_page() {
    needs_a_terminal();
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 12);
    mission(&mut screen);

    screen.press('2');
    screen.key(KeyCode::Enter, KeyModifiers::NONE);
    screen.type_text("hi\r");

    let shown = screen.wait_for("acme agent 11 got: hi");
    assert!(shown.contains("acme agent 11 got: hi"), "{shown}");
}

#[test]
fn a_move_stays_on_the_current_page() {
    needs_a_terminal();
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 12);
    mission(&mut screen);

    screen.press('1');
    screen.press('k');
    screen.press('h');
    screen.key(KeyCode::Enter, KeyModifiers::NONE);
    screen.type_text("hi\r");

    let shown = screen.wait_for("acme agent 10 got: hi");
    assert!(shown.contains("acme agent 10 got: hi"), "{shown}");
}

#[test]
fn the_prefix_then_a_digit_opens_that_tile_on_the_current_page() {
    needs_a_terminal();
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 12);
    mission(&mut screen);

    screen.prefixed('1');
    screen.type_text("hi\r");

    let shown = screen.wait_for("acme agent 10 got: hi");
    assert!(shown.contains("acme agent 10 got: hi"), "{shown}");
}

#[test]
fn the_prefix_then_9_opens_the_last_tile_of_the_current_page() {
    needs_a_terminal();
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 12);
    mission(&mut screen);
    screen.press('[');

    screen.prefixed('9');
    screen.type_text("hi\r");

    let shown = screen.wait_for("acme agent 9 got: hi");
    assert!(shown.contains("acme agent 9 got: hi"), "{shown}");
}

#[test]
fn a_zoomed_tiles_strip_holds_its_pages_chips() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 12);
    mission(&mut screen);

    screen.press('z');

    let shown = screen.wait_for(&zoomed_footer("acme-home 12"));
    let strip_row = shown.lines().nth(18).unwrap_or_default();
    assert!(
        in_order(strip_row, &["1 ", "acme-home 10", "[3 ", "acme-home 12]"]),
        "{shown}"
    );
    assert!(!strip_row.contains("acme-home 9"), "{shown}");
}
