use crossterm::event::{KeyCode, KeyModifiers};
use harbour::app::App;
use harbour::footer;
use harbour::hints;
use harbour::keymap::{Action, Keymap};
use harbour::picker::Picker;
use ratatui::style::{Color, Modifier};
use ratatui::text::Line;

use crate::{Screen, directory, reading_agent, region, script};

const ACCENT: Color = Color::Magenta;

#[test]
fn the_focused_sidebar_shows_its_hints_on_its_last_row() {
    let mut screen = started(App::new(reading_agent()).with_accent(ACCENT));

    let shown = screen.draw();

    assert!(
        row(&region(&shown, 0, 40), 18).contains(&sidebar_hints(38)),
        "{shown}"
    );
}

#[test]
fn a_prefixed_hint_key_is_bold_in_the_accent() {
    let mut screen = started(App::new(reading_agent()).with_accent(ACCENT));

    let shown = screen.draw();

    let line = row(&shown, 18);
    let column = line.chars().take_while(|c| *c != 'C').count();
    let cell = screen.cell(u16::try_from(column).unwrap(), 18);
    assert_eq!(cell.fg, ACCENT);
    assert!(cell.modifier.contains(Modifier::BOLD));
}

#[test]
fn the_focused_pane_shows_its_hints_on_the_sidebars_last_row() {
    let mut screen = started(App::new(reading_agent()).with_accent(ACCENT));

    screen.key(KeyCode::Enter, KeyModifiers::NONE);

    let shown = screen.draw();
    assert!(
        row(&region(&shown, 0, 40), 18).contains(&pane_hints(38)),
        "{shown}"
    );
}

#[test]
fn while_the_bar_shows_the_bottom_border_keeps_only_the_version() {
    let mut screen = started(App::new(reading_agent()));

    let shown = screen.draw();

    let border = row(&region(&shown, 0, 40), 19);
    assert!(!border.contains("help"), "{shown}");
    assert!(
        border.contains(&footer::version(env!("CARGO_PKG_VERSION"))),
        "{shown}"
    );
}

#[test]
fn zoomed_no_bar_shows() {
    let mut screen = started(App::new(reading_agent()));

    screen.prefixed('z');

    let shown = screen.draw();
    assert!(!shown.contains("? help"), "{shown}");
}

#[test]
fn the_narrow_layout_shows_the_sidebar_hints_across_its_width() {
    let mut screen = started(App::new(reading_agent()));

    screen.resize(50, 20);

    let shown = screen.draw();
    assert!(row(&shown, 18).contains(&sidebar_hints(48)), "{shown}");
}

#[test]
fn with_no_session_the_sidebar_shows_only_the_new_key_and_help() {
    let mut screen = Screen::new(script("exec sleep 600"));

    let shown = screen.draw();

    assert!(
        row(&region(&shown, 0, 40), 18).contains(&empty_hints(38)),
        "{shown}"
    );
}

#[test]
fn with_no_session_the_pane_names_the_key_new_is_bound_to() {
    let keymap = Keymap::default().bind(Action::New, Some('a'));
    let app = App::new(script("exec sleep 600")).with_keymap(keymap.clone());
    let mut screen = Screen::of(app);

    let shown = screen.draw();

    assert!(
        region(&shown, 40, 80).contains(&hints::no_session(&keymap)),
        "{shown}"
    );
}

#[test]
fn with_no_session_a_hidden_bar_gives_its_row_to_the_message() {
    let app = App::new(script("exec sleep 600"))
        .with_usage_place(Some(crate::usage_states::place()))
        .with_usage(script("exec sleep 600"))
        .with_sidebar_width(10);
    let mut screen = Screen::of(app);
    screen.resize(120, 8);

    screen.prefixed('u');

    let shown = screen.draw();
    assert!(region(&shown, 0, 10).contains("one."), "{shown}");
}

#[test]
fn a_sidebar_too_short_for_a_whole_card_and_the_bar_shows_no_bar() {
    let mut screen = started(App::new(reading_agent()));

    screen.resize(120, 6);

    let shown = screen.draw();
    assert!(!region(&shown, 0, 40).contains(" n new"), "{shown}");
}

#[test]
fn without_hints_no_bar_shows() {
    let mut screen = Screen::of(App::new(script("exec sleep 600")).without_hints());

    let shown = screen.draw();

    assert!(!shown.contains(&sidebar_hints(38)), "{shown}");
}

#[test]
fn under_a_question_the_bottom_border_shows_the_way_to_the_help() {
    let mut screen = started(App::new(reading_agent()));

    screen.press('x');

    let shown = screen.wait_for("End? y/n");
    assert!(
        row(&region(&shown, 0, 40), 19).contains("? help"),
        "{shown}"
    );
}

#[test]
fn under_a_failure_the_bottom_border_shows_the_way_to_the_help() {
    let mut screen = started(App::new(reading_agent()));

    screen.prefixed('w');

    let shown = screen.wait_for("does nothing");
    assert!(
        row(&region(&shown, 0, 40), 19).contains("? help"),
        "{shown}"
    );
}

#[test]
fn the_rename_popup_hides_the_bar() {
    let mut screen = started(App::new(reading_agent()));

    screen.prefixed('r');

    let shown = screen.wait_for(" rename ");
    assert!(!row(&shown, 18).contains(" n new"), "{shown}");
}

#[test]
fn the_directory_picker_hides_the_bar() {
    let picker = script("echo 'acme picker' >&2; exec sleep 600");
    let mut screen = Screen::picking(script("exec sleep 600"), Picker::Command(picker));

    screen.press('n');

    let shown = screen.wait_for("acme picker");
    assert!(!row(&shown, 18).contains(" n new"), "{shown}");
}

#[test]
fn without_hints_the_cards_draw_on_the_sidebars_last_row() {
    let mut screen = started(App::new(reading_agent()).without_hints());

    screen.resize(120, 5);

    let shown = screen.draw();
    assert!(
        row(&region(&shown, 0, 40), 3).contains(&directory()),
        "{shown}"
    );
}

fn started(app: App) -> Screen {
    let mut screen = Screen::of(app);
    screen.press('n');
    screen.wait_for("acme");
    screen
}

fn row(shown: &str, at: usize) -> String {
    shown.lines().nth(at).unwrap_or_default().to_string()
}

fn sidebar_hints(room: usize) -> String {
    text(&hints::sidebar(&Keymap::default(), ACCENT, room))
}

fn empty_hints(room: usize) -> String {
    text(&hints::empty(&Keymap::default(), ACCENT, room))
}

fn pane_hints(room: usize) -> String {
    text(&hints::pane(&Keymap::default(), ACCENT, room))
}

fn text(line: &Line) -> String {
    line.spans
        .iter()
        .map(|span| span.content.as_ref())
        .collect()
}
