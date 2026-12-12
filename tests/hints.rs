use harbour::hints::{empty, no_session, pane, sidebar};
use harbour::keymap::{Action, Keymap};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Line;

const ACCENT: Color = Color::Magenta;

#[test]
fn the_empty_pane_says_to_press_the_new_key() {
    assert_eq!(
        no_session(&Keymap::default()),
        "No session yet: press n to start one."
    );
}

#[test]
fn the_empty_pane_says_the_key_new_is_bound_to() {
    let keymap = Keymap::default().bind(Action::New, Some('a'));

    assert_eq!(no_session(&keymap), "No session yet: press a to start one.");
}

#[test]
fn the_empty_pane_names_no_key_while_new_is_unbound() {
    let keymap = Keymap::default().bind(Action::New, None);

    assert_eq!(no_session(&keymap), "No session yet.");
}

#[test]
fn a_wide_sidebar_shows_every_sidebar_hint() {
    let line = sidebar(&Keymap::default(), ACCENT, 60);

    assert_eq!(
        text(&line),
        " n new  x end  ⏎ open  j/k select  C-/ s find  C-/ ? help"
    );
}

#[test]
fn a_wide_sidebar_shows_every_pane_hint() {
    let line = pane(&Keymap::default(), ACCENT, 60);

    assert_eq!(
        text(&line),
        " C-/ h sidebar  C-/ z zoom  C-/ e editor  C-/ ? help"
    );
}

#[test]
fn a_third_of_120_columns_drops_sidebar_hints_from_the_right_before_help() {
    let line = sidebar(&Keymap::default(), ACCENT, 38);

    assert_eq!(text(&line), " n new  x end  ⏎ open  C-/ ? help");
}

#[test]
fn a_third_of_120_columns_drops_the_editor_hint_of_the_pane() {
    let line = pane(&Keymap::default(), ACCENT, 38);

    assert_eq!(text(&line), " C-/ h sidebar  C-/ z zoom  C-/ ? help");
}

#[test]
fn a_third_of_80_columns_keeps_the_first_sidebar_hint_and_help() {
    let line = sidebar(&Keymap::default(), ACCENT, 24);

    assert_eq!(text(&line), " n new  C-/ ? help");
}

#[test]
fn the_narrowest_sidebar_keeps_only_help() {
    let line = sidebar(&Keymap::default(), ACCENT, 13);

    assert_eq!(text(&line), " C-/ ? help");
}

#[test]
fn the_narrowest_sidebar_keeps_only_help_for_the_pane_too() {
    let line = pane(&Keymap::default(), ACCENT, 13);

    assert_eq!(text(&line), " C-/ ? help");
}

#[test]
fn a_room_narrower_than_help_shows_nothing() {
    let line = sidebar(&Keymap::default(), ACCENT, 10);

    assert_eq!(text(&line), "");
}

#[test]
fn a_space_prefix_is_written_as_the_help_box_writes_it() {
    let keymap = Keymap::default().with_prefix(' ');

    let line = sidebar(&keymap, ACCENT, 60);

    assert_eq!(
        text(&line),
        " n new  x end  ⏎ open  j/k select  C-␣ s find  C-␣ ? help"
    );
}

#[test]
fn an_unbound_new_key_is_left_out() {
    let keymap = Keymap::default().bind(Action::New, None);

    let line = sidebar(&keymap, ACCENT, 60);

    assert_eq!(
        text(&line),
        " x end  ⏎ open  j/k select  C-/ s find  C-/ ? help"
    );
}

#[test]
fn an_unbound_help_key_is_left_out() {
    let keymap = Keymap::default().bind(Action::Help, None);

    let line = sidebar(&keymap, ACCENT, 60);

    assert_eq!(text(&line), " n new  x end  ⏎ open  j/k select  C-/ s find");
}

#[test]
fn an_unbound_zoom_key_is_left_out_of_the_pane_hints() {
    let keymap = Keymap::default().bind(Action::Zoom, None);

    let line = pane(&keymap, ACCENT, 60);

    assert_eq!(text(&line), " C-/ h sidebar  C-/ e editor  C-/ ? help");
}

#[test]
fn a_moved_key_shows_where_it_moved() {
    let keymap = Keymap::default().bind(Action::End, Some('e'));

    let line = sidebar(&keymap, ACCENT, 60);

    assert_eq!(
        text(&line),
        " n new  e end  ⏎ open  j/k select  C-/ s find  C-/ ? help"
    );
}

#[test]
fn an_empty_sidebar_shows_only_the_new_key_and_help() {
    let line = empty(&Keymap::default(), ACCENT, 60);

    assert_eq!(text(&line), " n new  C-/ ? help");
}

#[test]
fn an_empty_sidebar_with_new_unbound_shows_only_help() {
    let keymap = Keymap::default().bind(Action::New, None);

    let line = empty(&keymap, ACCENT, 60);

    assert_eq!(text(&line), " C-/ ? help");
}

#[test]
fn a_plain_key_is_bold() {
    let line = sidebar(&Keymap::default(), ACCENT, 60);

    assert_eq!(
        style_of(&line, "n"),
        Style::default().add_modifier(Modifier::BOLD)
    );
}

#[test]
fn a_prefixed_key_is_bold_in_the_accent() {
    let line = sidebar(&Keymap::default(), ACCENT, 60);

    assert_eq!(
        style_of(&line, "C-/ s"),
        Style::default().add_modifier(Modifier::BOLD).fg(ACCENT)
    );
}

#[test]
fn a_word_is_dim() {
    let line = sidebar(&Keymap::default(), ACCENT, 60);

    assert_eq!(
        style_of(&line, "new"),
        Style::default().add_modifier(Modifier::DIM)
    );
}

fn text(line: &Line) -> String {
    line.spans
        .iter()
        .map(|span| span.content.as_ref())
        .collect()
}

fn style_of(line: &Line, content: &str) -> Style {
    line.spans
        .iter()
        .find(|span| span.content.trim() == content)
        .map(|span| span.style)
        .unwrap_or_else(|| panic!("no span {content:?} in {line:?}"))
}
