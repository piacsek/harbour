use std::path::Path;

use crossterm::event::{KeyCode, KeyModifiers};
use harbour::mission;
use harbour::state::State;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier};
use ratatui::text::Line;

use crate::remembering::{ID, Scratch, TITLE};
use crate::zoom::corners;
use crate::{Screen, needs_a_terminal, script, settled, sized_agent};

#[test]
fn the_prefix_then_m_shows_a_tile_for_every_session_in_place_of_the_sidebar() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 3);

    mission(&mut screen);

    let shown = screen.wait_for_all(&["acme agent 1", "acme agent 2", "acme agent 3"]);
    assert!(shown.starts_with(&heading()), "{shown}");
    assert!(shown.contains(&footer()), "{shown}");
    assert!(
        shown.contains(&label(1, State::Unknown, "acme-home 1")),
        "{shown}"
    );
    assert!(
        shown.contains(&label(3, State::Unknown, "acme-home 3")),
        "{shown}"
    );
}

#[test]
fn escape_goes_back_to_the_sidebar_and_the_pane() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 3);
    mission(&mut screen);

    screen.key(KeyCode::Esc, KeyModifiers::NONE);

    assert_eq!(corners(&screen.draw()), 2);
}

#[test]
fn the_prefix_then_m_again_goes_back() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 3);
    mission(&mut screen);

    mission(&mut screen);

    assert_eq!(corners(&screen.draw()), 2);
}

#[test]
fn escape_brings_back_the_zoom_it_came_from() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 3);
    screen.prefixed('z');
    mission(&mut screen);

    screen.key(KeyCode::Esc, KeyModifiers::NONE);

    let shown = screen.draw();
    assert_eq!(corners(&shown), 0, "{shown}");
    assert!(!shown.starts_with(&heading()), "{shown}");
}

#[test]
fn the_prefix_then_m_with_no_session_does_nothing() {
    let mut screen = Screen::new(script("exec sleep 600"));
    let before = screen.draw();

    mission(&mut screen);

    assert_eq!(screen.draw(), before);
}

#[test]
fn enter_opens_the_selected_tiles_session_focused() {
    needs_a_terminal();
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 3);
    mission(&mut screen);

    screen.key(KeyCode::Char('k'), KeyModifiers::NONE);
    screen.key(KeyCode::Enter, KeyModifiers::NONE);
    screen.type_text("hi\r");

    let shown = screen.wait_for("acme agent 1 got:");
    assert!(shown.contains("acme agent 1 got: hi"), "{shown}");
    assert_eq!(corners(&shown), 2, "{shown}");
}

#[test]
fn a_digit_selects_its_tile_and_an_arrow_moves_from_it() {
    needs_a_terminal();
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 3);
    mission(&mut screen);

    screen.press('1');
    screen.key(KeyCode::Right, KeyModifiers::NONE);
    screen.key(KeyCode::Enter, KeyModifiers::NONE);
    screen.type_text("hi\r");

    let shown = screen.wait_for("acme agent 2 got:");
    assert!(shown.contains("acme agent 2 got: hi"), "{shown}");
}

#[test]
fn the_selected_tile_is_bold_and_the_others_are_not() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 2);
    mission(&mut screen);

    screen.press('1');

    let shown = screen.wait_for("acme agent 2");
    let second = mission::tiles(Rect::new(0, 1, 120, 18), 2)[1].x;
    assert!(
        screen.cell(0, 1).modifier.contains(Modifier::BOLD),
        "{shown}"
    );
    assert!(
        !screen.cell(second, 1).modifier.contains(Modifier::BOLD),
        "{shown}"
    );
}

#[test]
fn keys_typed_in_mission_control_reach_no_session() {
    needs_a_terminal();
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 1);
    screen.key(KeyCode::Enter, KeyModifiers::NONE);
    mission(&mut screen);

    screen.type_text("ab");
    screen.key(KeyCode::Esc, KeyModifiers::NONE);
    screen.type_text("\r");

    let shown = screen.wait_for("acme agent 1 got:");
    assert!(!shown.contains("got: ab"), "{shown}");
}

#[test]
fn only_the_first_nine_sessions_get_a_tile() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 10);

    mission(&mut screen);

    let shown = screen.wait_for("acme agent 9");
    assert!(
        shown.contains(&label(9, State::Unknown, "acme-home 9")),
        "{shown}"
    );
    assert!(!shown.contains("acme agent 10"), "{shown}");
}

#[test]
fn no_session_is_resized_while_mission_control_shows() {
    needs_a_terminal();
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = Screen::new(sized_agent(scratch.path()));
    screen.press('n');
    screen.wait_for("acme agent 1");

    mission(&mut screen);

    let shown = settled(&mut screen, |shown| shown.contains("size:"));
    assert!(!shown.contains("size:"), "{shown}");
}

#[test]
fn an_exited_sessions_tile_shows_its_last_screen_dimmed() {
    let mut screen = Screen::new(script("echo 'acme agent done'"));
    screen.press('n');
    screen.wait_for("exited");

    mission(&mut screen);

    let shown = screen.wait_for("acme agent done");
    assert!(
        screen.cell(1, 2).modifier.contains(Modifier::DIM),
        "{shown}"
    );
}

#[test]
fn a_stopped_cards_tile_says_how_to_resume_it() {
    let scratch = Scratch::new();
    scratch.remember(ID, TITLE, 0);
    scratch.transcript(ID, r#"{"type":"user","message":{}}"#);
    let mut screen = scratch.watching(script("exec sleep 600"));
    screen.wait_for(TITLE);

    mission(&mut screen);

    let shown = screen.wait_for("Stopped.");
    assert!(shown.contains(&label(1, State::Exited, TITLE)), "{shown}");
}

#[test]
fn another_prefix_action_leaves_mission_control_and_runs() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 2);
    mission(&mut screen);

    screen.prefixed('z');

    let shown = screen.draw();
    assert_eq!(corners(&shown), 0, "{shown}");
    assert!(!shown.starts_with(&heading()), "{shown}");
}

fn mission(screen: &mut Screen) {
    screen.prefixed('m');
}

fn sessions(scratch: &Path, count: usize) -> Screen {
    let mut screen = Screen::new(lined_agent(scratch));
    for n in 1..=count {
        screen.press('n');
        screen.wait_for(&format!("acme agent {n}"));
    }
    screen
}

fn lined_agent(scratch: &Path) -> Vec<String> {
    let count = scratch.join("count");
    script(&format!(
        "n=$(($(cat '{count}' 2>/dev/null || echo 0) + 1)); echo $n > '{count}'; \
         echo \"acme agent $n\"; \
         while read -r line; do echo \"acme agent $n got: $line\"; done; exec sleep 600",
        count = count.display()
    ))
}

fn heading() -> String {
    text(&mission::title(false, Color::Cyan, 120))
}

fn footer() -> String {
    text(&mission::footer(120))
}

fn label(number: usize, state: State, title: &str) -> String {
    text(&mission::label(number, state, title, 200))
}

fn text(line: &Line) -> String {
    line.spans
        .iter()
        .map(|span| span.content.as_ref())
        .collect()
}
