use crossterm::event::{KeyCode, KeyModifiers};
use harbour::help;
use ratatui::layout::Position;

use crate::{Screen, reading_agent};

const WIDE: usize = 200;

#[test]
fn a_letter_goes_in_at_the_cursor() {
    let mut screen = opened("zoom");
    screen.key(KeyCode::Left, KeyModifiers::NONE);
    screen.key(KeyCode::Left, KeyModifiers::NONE);

    screen.press('x');

    let shown = screen.draw();
    assert!(shown.contains(&footer("zoxom")), "{shown}");
}

#[test]
fn left_keeps_the_help_open() {
    let mut screen = opened("zoom");

    screen.key(KeyCode::Left, KeyModifiers::NONE);

    let shown = screen.draw();
    assert!(shown.contains(help::TITLE), "{shown}");
}

#[test]
fn ctrl_w_takes_the_last_word_off_the_query() {
    let mut screen = opened("side swap");

    screen.key(KeyCode::Char('w'), KeyModifiers::CONTROL);

    let shown = screen.draw();
    assert!(shown.contains(&footer("side ")), "{shown}");
}

#[test]
fn ctrl_a_then_ctrl_k_empties_the_query_and_shows_the_whole_help() {
    let mut screen = opened("zoom");

    screen.key(KeyCode::Char('a'), KeyModifiers::CONTROL);
    screen.key(KeyCode::Char('k'), KeyModifiers::CONTROL);

    let shown = screen.draw();
    assert!(
        shown.contains(help::footer(&Default::default()).to_string().trim()),
        "{shown}"
    );
}

#[test]
fn ctrl_u_takes_what_is_before_the_cursor() {
    let mut screen = opened("zoom");
    screen.key(KeyCode::Left, KeyModifiers::NONE);

    screen.key(KeyCode::Char('u'), KeyModifiers::CONTROL);

    let shown = screen.draw();
    assert!(shown.contains(&footer("m")), "{shown}");
}

#[test]
fn delete_takes_the_character_under_the_cursor() {
    let mut screen = opened("zoom");
    screen.key(KeyCode::Home, KeyModifiers::NONE);

    screen.key(KeyCode::Delete, KeyModifiers::NONE);

    let shown = screen.draw();
    assert!(shown.contains(&footer("oom")), "{shown}");
}

#[test]
fn esc_clears_a_query_edited_in_its_middle() {
    let mut screen = opened("zoom");
    screen.key(KeyCode::Left, KeyModifiers::NONE);

    screen.key(KeyCode::Esc, KeyModifiers::NONE);
    screen.press('n');

    let shown = screen.draw();
    assert!(shown.contains(&footer("n")), "{shown}");
}

#[test]
fn the_terminal_cursor_sits_after_the_query_in_the_bottom_border() {
    let mut screen = opened("zoom");

    let shown = screen.draw();

    assert_eq!(screen.cursor(), Some(after(&shown, " / zoom")));
}

#[test]
fn the_terminal_cursor_follows_left() {
    let mut screen = opened("zoom");
    screen.key(KeyCode::Left, KeyModifiers::NONE);

    let shown = screen.draw();

    assert_eq!(screen.cursor(), Some(after(&shown, " / zoo")));
}

#[test]
fn an_empty_query_draws_no_terminal_cursor() {
    let mut screen = opened("");

    screen.draw();

    assert_eq!(screen.cursor(), None);
}

#[test]
fn a_long_query_on_a_narrow_screen_keeps_the_cursor_inside_the_box() {
    let mut screen = Screen::new(reading_agent());
    screen.resize(30, 40);
    screen.prefixed('?');
    typed(&mut screen, "zoomzoomzoomzoomzoomzoomzoom");

    let shown = screen.draw();

    let bottom = bottom_row(&shown);
    let line = shown.lines().nth(bottom).unwrap();
    let corner = line.chars().position(|c| c == '\u{256f}').unwrap();
    let at = screen.cursor().unwrap();
    assert_eq!(usize::from(at.y), bottom);
    assert!(usize::from(at.x) < corner, "{shown}");
    assert_eq!(line.chars().nth(usize::from(at.x)), Some(' '), "{shown}");
}

#[test]
fn a_cjk_query_puts_the_cursor_after_its_last_character() {
    let mut screen = opened("\u{6d4b}\u{8bd5}");

    let shown = screen.draw();
    let row = bottom_row(&shown);
    let line = shown.lines().nth(row).unwrap();
    let slash = line.chars().position(|c| c == '/').unwrap();

    assert_eq!(
        screen.cursor(),
        Some(Position::new(
            u16::try_from(slash + 6).unwrap(),
            u16::try_from(row).unwrap()
        ))
    );
}

#[test]
fn ctrl_k_with_no_query_closes_the_help() {
    let mut screen = opened("");

    screen.key(KeyCode::Char('k'), KeyModifiers::CONTROL);

    let shown = screen.draw();
    assert!(!shown.contains(help::TITLE), "{shown}");
}

#[test]
fn left_with_no_query_closes_the_help() {
    let mut screen = opened("");

    screen.key(KeyCode::Left, KeyModifiers::NONE);

    let shown = screen.draw();
    assert!(!shown.contains(help::TITLE), "{shown}");
}

fn opened(query: &str) -> Screen {
    let mut screen = Screen::new(reading_agent());
    screen.prefixed('?');
    typed(&mut screen, query);
    screen
}

fn typed(screen: &mut Screen, query: &str) {
    for c in query.chars() {
        screen.press(c);
    }
}

fn footer(query: &str) -> String {
    let line = help::search_footer(query, usize::MAX, 0, WIDE).0;
    line.spans
        .iter()
        .map(|span| span.content.as_ref())
        .collect::<String>()
        .trim()
        .to_string()
}

fn bottom_row(shown: &str) -> usize {
    shown
        .lines()
        .position(|line| line.contains('\u{2570}'))
        .unwrap()
}

fn after(shown: &str, text: &str) -> Position {
    let row = bottom_row(shown);
    let line = shown.lines().nth(row).unwrap();
    let x = line[..line.find(text).unwrap()].chars().count() + text.chars().count();
    Position::new(u16::try_from(x).unwrap(), u16::try_from(row).unwrap())
}
