use harbour::app::App;
use harbour::help;
use harbour::state;
use harbour::update::Update;
use ratatui::style::Color;
use ratatui::text::Line;

use crate::{Screen, in_order, reading_agent};

#[test]
fn a_newer_release_shows_under_the_legend_of_the_help() {
    let mut screen = Screen::of(App::new(reading_agent()).with_update(Update::ready("0.42.0")));

    screen.resize(120, 30);

    screen.prefixed('?');

    let shown = screen.draw();
    assert!(
        in_order(&shown, &[&text(&state::legend()), &upgrade()]),
        "{shown}"
    );
}

#[test]
fn the_upgrade_line_is_drawn_in_the_accent() {
    let app = App::new(reading_agent()).with_accent(Color::Magenta);
    let mut screen = Screen::of(app.with_update(Update::ready("0.42.0")));
    screen.resize(120, 30);

    screen.prefixed('?');

    let shown = screen.draw();
    let (y, line) = shown
        .lines()
        .enumerate()
        .find(|(_, line)| line.contains(&upgrade()))
        .unwrap();
    let x = line[..line.find(&upgrade()).unwrap()].chars().count();
    let cell = screen.cell(u16::try_from(x).unwrap(), u16::try_from(y).unwrap());
    assert_eq!(cell.fg, Color::Magenta, "{shown}");
}

#[test]
fn without_a_newer_release_the_help_names_no_upgrade() {
    let mut screen = Screen::new(reading_agent());

    screen.prefixed('?');

    let shown = screen.draw();
    assert!(!shown.contains("brew upgrade"), "{shown}");
}

#[test]
fn a_search_leaves_the_upgrade_line_out() {
    let mut screen = Screen::of(App::new(reading_agent()).with_update(Update::ready("0.42.0")));
    screen.prefixed('?');

    screen.press('z');

    let shown = screen.draw();
    assert!(!shown.contains("brew upgrade"), "{shown}");
}

#[test]
fn a_screen_narrower_than_the_help_cuts_the_upgrade_line_with_an_ellipsis() {
    let mut screen = Screen::of(App::new(reading_agent()).with_update(Update::ready("0.42.0")));
    screen.resize(50, 40);

    screen.prefixed('?');

    let shown = screen.draw();
    let line = shown
        .lines()
        .find(|line| line.contains("harbour") && line.contains('\u{b7}'))
        .unwrap();
    assert!(line.contains('\u{2026}'), "{shown}");
}

fn upgrade() -> String {
    let lines = help::upgrade(env!("CARGO_PKG_VERSION"), "0.42.0", Color::Cyan, 200);
    text(&lines[1]).trim().to_string()
}

fn text(line: &Line) -> String {
    line.spans
        .iter()
        .map(|span| span.content.as_ref())
        .collect()
}
