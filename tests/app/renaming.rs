use crossterm::event::{KeyCode, KeyModifiers, MouseButton, MouseEventKind};
use harbour::app::App;
use harbour::keymap::{Action, Keymap};
use harbour::rename::line;
use ratatui::layout::Position;

use crate::finding::three_sessions;
use crate::logging::{count, logged, read};
use crate::zoom::corners;
use crate::zoom_border::{Claude, started as started_titled, top};
use crate::{Screen, in_order, needs_a_terminal, reading_agent};

#[test]
fn the_prefix_then_r_opens_a_popup_in_the_middle_of_the_screen_holding_the_title() {
    let mut screen = started(App::new(reading_agent()));

    screen.prefixed('r');

    let shown = screen.draw();
    let rows: Vec<&str> = shown.lines().collect();
    let top: String = rows[9].chars().skip(30).take(60).collect();
    let inside: String = rows[10].chars().skip(31).take(58).collect();
    assert!(top.contains(" rename "), "{shown}");
    assert!(inside.starts_with("Title: acme-home 1 "), "{shown}");
}

#[test]
fn the_cursor_sits_after_the_title_in_the_popup() {
    let mut screen = started(App::new(reading_agent()));

    screen.prefixed('r');

    assert_eq!(screen.cursor(), Some(Position::new(49, 10)));
}

#[test]
fn a_narrow_screen_keeps_two_columns_either_side_of_the_popup() {
    let mut screen = started(App::new(reading_agent()));
    screen.resize(30, 20);

    screen.prefixed('r');

    let shown = screen.draw();
    let inside: String = shown
        .lines()
        .nth(10)
        .unwrap_or_default()
        .chars()
        .skip(3)
        .take(24)
        .collect();
    assert!(inside.starts_with("Title: acme-home 1"), "{shown}");
}

#[test]
fn zoomed_the_popup_shows_over_the_session() {
    let mut screen = started(App::new(reading_agent()));
    screen.prefixed('z');

    screen.prefixed('r');

    let shown = screen.draw();
    assert!(shown.contains(" rename "), "{shown}");
    assert!(shown.contains("Title: acme-home 1 "), "{shown}");
}

#[test]
fn a_screen_too_short_for_the_popup_shows_the_line_on_its_last_row() {
    let mut screen = started(App::new(reading_agent()));
    screen.prefixed('r');

    screen.resize(120, 2);

    let shown = screen.draw();
    let last = shown.lines().nth(1).unwrap_or_default();
    assert!(last.starts_with("Title: acme-home 1 "), "{shown}");
    assert_eq!(screen.cursor(), Some(Position::new(18, 1)));
}

#[test]
fn a_typed_title_replaces_the_cards_on_enter() {
    let mut screen = started(App::new(reading_agent()));

    rename(&mut screen, "acme login fix");

    let shown = screen.draw();
    assert!(shown.contains(" acme login fix "), "{shown}");
    assert!(!shown.contains("acme-home 1"), "{shown}");
    assert!(!shown.contains("Title:"), "{shown}");
}

#[test]
fn escape_closes_the_line_and_keeps_the_title() {
    let mut screen = started(App::new(reading_agent()));
    screen.prefixed('r');
    screen.press('z');

    screen.key(KeyCode::Esc, KeyModifiers::NONE);

    let shown = screen.draw();
    assert!(shown.contains(" acme-home 1 "), "{shown}");
    assert!(!shown.contains("acme-home 1z"), "{shown}");
    assert!(!shown.contains("Title:"), "{shown}");
}

#[test]
fn an_empty_title_brings_the_first_one_back() {
    let mut screen = started(App::new(reading_agent()));
    rename(&mut screen, "acme login fix");

    rename(&mut screen, "");

    let shown = screen.draw();
    assert!(shown.contains(" acme-home 1 "), "{shown}");
    assert!(!shown.contains("acme login fix"), "{shown}");
}

#[test]
fn a_saved_title_is_cleaned() {
    let mut screen = started(App::new(reading_agent()));

    rename(&mut screen, "  acme   login ");

    let shown = screen.draw();
    assert!(shown.contains(" acme login "), "{shown}");
}

#[test]
fn backspace_takes_a_whole_character_away() {
    let mut screen = started(App::new(reading_agent()));
    screen.prefixed('r');
    screen.type_text("東");

    screen.key(KeyCode::Backspace, KeyModifiers::NONE);

    let shown = screen.draw();
    assert!(shown.contains("Title: acme-home 1 "), "{shown}");
}

#[test]
fn from_a_pane_the_typed_keys_never_reach_the_program() {
    needs_a_terminal();
    let mut screen = started(App::new(reading_agent()));
    screen.key(KeyCode::Enter, KeyModifiers::NONE);
    screen.prefixed('r');
    screen.type_text("jk");
    screen.key(KeyCode::Esc, KeyModifiers::NONE);

    screen.type_text("ok\r");

    let shown = screen.wait_for("acme agent got: ok");
    assert!(!shown.contains("jk"), "{shown}");
}

#[test]
fn the_prefix_while_the_line_is_open_types_nothing_and_does_nothing() {
    let mut screen = started(App::new(reading_agent()));
    screen.prefixed('r');

    screen.prefixed('z');

    let shown = screen.draw();
    assert!(shown.contains("Title: acme-home 1z"), "{shown}");
    assert!(corners(&shown) > 0, "{shown}");
}

#[test]
fn a_prefix_the_line_edits_with_leaves_the_title_and_the_cursor_as_they_were() {
    let mut screen =
        started(App::new(reading_agent()).with_keymap(Keymap::default().with_prefix('u')));
    screen.key(KeyCode::Char('u'), KeyModifiers::CONTROL);
    screen.press('r');
    screen.type_text(" fix");
    screen.key(KeyCode::Left, KeyModifiers::NONE);
    screen.key(KeyCode::Left, KeyModifiers::NONE);

    screen.key(KeyCode::Char('u'), KeyModifiers::CONTROL);
    screen.press('-');

    let shown = screen.draw();
    assert!(shown.contains("Title: acme-home 1 f-ix"), "{shown}");
}

#[test]
fn the_prefix_with_alt_held_leaves_the_title_and_the_cursor_as_they_were() {
    let mut screen =
        started(App::new(reading_agent()).with_keymap(Keymap::default().with_prefix('u')));
    screen.key(KeyCode::Char('u'), KeyModifiers::CONTROL);
    screen.press('r');
    screen.type_text(" fix");
    screen.key(KeyCode::Left, KeyModifiers::NONE);
    screen.key(KeyCode::Left, KeyModifiers::NONE);

    screen.key(
        KeyCode::Char('u'),
        KeyModifiers::CONTROL | KeyModifiers::ALT,
    );
    screen.press('-');

    let shown = screen.draw();
    assert!(shown.contains("Title: acme-home 1 f-ix"), "{shown}");
}

#[test]
fn a_paste_is_added_folded_to_one_line() {
    let mut screen = started(App::new(reading_agent()));
    screen.prefixed('r');

    screen.app.paste(" to\nacme\u{7}");
    let shown = screen.draw();

    assert!(shown.contains("Title: acme-home 1 to acme "), "{shown}");
}

#[test]
fn a_mouse_press_leaves_the_line_open() {
    let mut screen = started(App::new(reading_agent()));
    screen.prefixed('r');

    screen.mouse(MouseEventKind::Down(MouseButton::Left), 60, 5);

    let shown = screen.draw();
    assert!(shown.contains("Title: acme-home 1"), "{shown}");
}

#[test]
fn the_rename_key_moves_with_the_keys_table() {
    let keymap = Keymap::default().bind(Action::Rename, Some('t'));
    let mut screen = started(App::new(reading_agent()).with_keymap(keymap));

    screen.prefixed('t');

    let shown = screen.draw();
    assert!(shown.contains("Title: acme-home 1"), "{shown}");
}

#[test]
fn renaming_logs_the_key_and_never_the_text() {
    let (app, lines) = logged(App::new(reading_agent()));
    let mut screen = started(app);
    read(&lines);

    rename(&mut screen, "jky");

    let logged = read(&lines);
    assert_eq!(count(&logged, "prefix key=rename"), 1, "{logged:#?}");
    assert_eq!(count(&logged, "key name="), 0, "{logged:#?}");
}

#[test]
fn a_given_title_wins_over_claude_codes_on_the_card() {
    let claude = Claude::new("Fix the login");
    let mut screen = Screen::of(claude.app());
    titled(&mut screen);

    rename(&mut screen, "acme login fix");

    let shown = screen.draw();
    assert!(shown.contains(" acme login fix "), "{shown}");
    assert!(!shown.contains("Fix the login"), "{shown}");
}

#[test]
fn a_given_title_leads_the_zoomed_top_row() {
    let claude = Claude::new("Fix the login");
    let mut screen = Screen::of(claude.app());
    titled(&mut screen);
    rename(&mut screen, "acme login fix");

    screen.prefixed('z');

    let top = top(&screen.draw());
    assert!(
        in_order(&top, &["acme login fix", "acme-api · main"]),
        "{top}"
    );
    assert!(!top.contains("Fix the login"), "{top}");
}

#[test]
fn enter_on_the_title_unchanged_keeps_following_claude_codes() {
    let claude = Claude::new("Fix the login");
    let mut screen = Screen::of(claude.app());
    titled(&mut screen);
    screen.prefixed('r');
    screen.key(KeyCode::Enter, KeyModifiers::NONE);

    claude.retitle("Fix the logout");

    screen.wait_for(" Fix the logout ");
}

#[test]
fn the_session_finder_lists_a_given_title() {
    needs_a_terminal();
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = three_sessions(scratch.path());
    rename(&mut screen, "acme deploy");

    screen.prefixed('s');

    let shown = screen.wait_for("acme fzf ready");
    assert!(shown.contains("2|·|acme deploy |acme-home |"), "{shown}");
}

fn titled(screen: &mut Screen) {
    started_titled(screen);
    screen.wait_for("Fix the login");
}

#[test]
fn shift_with_a_letter_types_its_capital() {
    let mut screen = started(App::new(reading_agent()));
    screen.prefixed('r');

    screen.key(KeyCode::Char('a'), KeyModifiers::SHIFT);

    let shown = screen.draw();
    assert!(shown.contains("Title: acme-home 1A "), "{shown}");
}

#[test]
fn the_text_stops_at_the_512_characters_a_title_keeps() {
    let mut screen = started(App::new(reading_agent()));
    screen.prefixed('r');
    screen.app.paste(&"a".repeat(600));

    screen.press('b');

    let shown = screen.draw();
    assert!(!shown.contains("ab"), "{shown}");
}

#[test]
fn a_key_typed_after_left_goes_in_before_the_last_character() {
    let mut screen = started(App::new(reading_agent()));
    screen.prefixed('r');
    screen.key(KeyCode::Left, KeyModifiers::NONE);

    screen.type_text("x\r");

    let shown = screen.draw();
    assert!(shown.contains(" acme-home x1 "), "{shown}");
}

#[test]
fn alt_backspace_takes_the_last_word() {
    let mut screen = started(App::new(reading_agent()));
    screen.prefixed('r');
    screen.type_text(" fix");

    screen.key(KeyCode::Backspace, KeyModifiers::ALT);

    let shown = screen.draw();
    assert!(shown.contains("Title: acme-home 1 "), "{shown}");
    assert!(!shown.contains("acme-home 1 fi"), "{shown}");
}

#[test]
fn home_puts_the_cursor_on_the_first_character() {
    let mut screen = started(App::new(reading_agent()));
    screen.prefixed('r');

    screen.key(KeyCode::Home, KeyModifiers::NONE);

    assert_eq!(screen.cursor(), Some(Position::new(38, 10)));
}

#[test]
fn a_paste_goes_in_at_the_cursor() {
    let mut screen = started(App::new(reading_agent()));
    screen.prefixed('r');
    screen.key(KeyCode::Home, KeyModifiers::NONE);

    screen.app.paste("acme-");
    let shown = screen.draw();

    assert!(shown.contains("Title: acme-acme-home 1 "), "{shown}");
}

#[test]
fn a_paste_into_the_middle_keeps_its_edge_spaces() {
    let mut screen = started(App::new(reading_agent()));
    screen.prefixed('r');
    screen.key(KeyCode::Char('u'), KeyModifiers::CONTROL);
    screen.type_text("acme fix");
    for _ in 0..3 {
        screen.key(KeyCode::Left, KeyModifiers::NONE);
    }

    screen.app.paste(" login ");
    screen.key(KeyCode::Enter, KeyModifiers::NONE);

    let shown = screen.draw();
    assert!(shown.contains(" acme login fix "), "{shown}");
}

#[test]
fn moving_back_left_inside_a_scrolled_title_keeps_the_view() {
    let mut screen = started(App::new(reading_agent()));
    screen.resize(30, 20);
    screen.prefixed('r');
    screen.key(KeyCode::Char('u'), KeyModifiers::CONTROL);
    screen.type_text("Fix the flaky login test in acme-api");
    screen.key(KeyCode::Home, KeyModifiers::NONE);
    for _ in 0..16 {
        screen.key(KeyCode::Right, KeyModifiers::NONE);
    }

    for _ in 0..6 {
        screen.key(KeyCode::Left, KeyModifiers::NONE);
    }

    let shown = screen.draw();
    let (_, expected, at, _) = line("Fix the flaky login test in acme-api", 10, 2, 24);
    assert!(shown.contains(&format!("Title: {expected}")), "{shown}");
    assert_eq!(
        screen.cursor(),
        Some(Position::new(3 + u16::try_from(at).unwrap(), 10))
    );
}

#[test]
fn a_pasted_line_break_at_either_end_adds_no_space() {
    let mut screen = started(App::new(reading_agent()));
    screen.prefixed('r');
    screen.key(KeyCode::Char('u'), KeyModifiers::CONTROL);
    screen.type_text("foobar");
    for _ in 0..3 {
        screen.key(KeyCode::Left, KeyModifiers::NONE);
    }

    screen.app.paste("\nacme\r\n");
    let shown = screen.draw();

    assert!(shown.contains("Title: fooacmebar "), "{shown}");
}

fn started(app: App) -> Screen {
    let mut screen = Screen::of(app);
    screen.press('n');
    screen.wait_for("acme agent ready");
    screen
}

pub(crate) fn rename(screen: &mut Screen, title: &str) {
    screen.prefixed('r');
    for _ in 0..40 {
        screen.key(KeyCode::Backspace, KeyModifiers::NONE);
    }
    screen.type_text(title);
    screen.key(KeyCode::Enter, KeyModifiers::NONE);
}
