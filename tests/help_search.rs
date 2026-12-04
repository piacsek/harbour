use harbour::help::{KEYS, found, matching, search_footer};
use harbour::keymap::{Action, Keymap};
use ratatui::style::Color;
use ratatui::text::Line;

const ACCENT: Color = Color::Magenta;
const TWO_COLUMNS: usize = 79;

#[test]
fn a_word_finds_the_row_whose_description_holds_it() {
    let groups = matching(&Keymap::default(), "zoom");

    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].0, "LAYOUT");
    assert_eq!(groups[0].1.len(), 1);
    assert_eq!(groups[0].1[0].what, "zoom to full screen / back");
}

#[test]
fn each_word_of_the_query_is_matched_separately() {
    let groups = matching(&Keymap::default(), "side swap");
    let layout = &groups
        .iter()
        .find(|(title, _)| *title == "LAYOUT")
        .unwrap()
        .1;

    assert!(
        layout
            .iter()
            .any(|row| row.what == "side by side (120+ cols)")
    );
    assert!(layout.iter().any(|row| row.what == "swap the halves"));
}

#[test]
fn a_row_holding_no_word_of_the_query_is_left_out() {
    let groups = matching(&Keymap::default(), "side swap");
    let layout = &groups
        .iter()
        .find(|(title, _)| *title == "LAYOUT")
        .unwrap()
        .1;

    assert!(
        !layout
            .iter()
            .any(|row| row.what == "zoom to full screen / back")
    );
}

#[test]
fn the_query_ignores_case() {
    let groups = matching(&Keymap::default(), "ZOOM");

    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].1.len(), 1);
    assert_eq!(groups[0].1[0].what, "zoom to full screen / back");
}

#[test]
fn a_key_finds_its_row() {
    let keymap = Keymap::default().bind(Action::Zoom, Some('\u{30ba}'));

    let groups = matching(&keymap, "\u{30ba}");

    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].1.len(), 1);
    assert_eq!(groups[0].1[0].what, "zoom to full screen / back");
}

#[test]
fn a_query_of_spaces_alone_keeps_every_group() {
    let groups = matching(&Keymap::default(), "  ");

    assert_eq!(groups.len(), KEYS.len());
}

#[test]
fn the_rows_found_are_laid_out_without_the_legend() {
    let lines = texts(&found(&Keymap::default(), ACCENT, TWO_COLUMNS, "zoom"));

    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0], "  LAYOUT");
    assert_eq!(lines[1], "  z      zoom to full screen / back");
}

#[test]
fn a_query_that_matches_nothing_says_so() {
    let lines = texts(&found(&Keymap::default(), ACCENT, TWO_COLUMNS, "qqq"));

    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0], "  no action matches \"qqq\"");
}

#[test]
fn the_search_footer_shows_the_query_and_what_esc_does() {
    assert_eq!(
        text(&search_footer("zoom")),
        " / zoom\u{258f}  Esc clear \u{b7} Esc close "
    );
}

fn text(line: &Line) -> String {
    line.spans
        .iter()
        .map(|span| span.content.as_ref())
        .collect()
}

fn texts(lines: &[Line]) -> Vec<String> {
    lines.iter().map(text).collect()
}
