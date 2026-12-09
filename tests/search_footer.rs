use harbour::help::search_footer;
use ratatui::text::Line;
use unicode_width::UnicodeWidthStr;

const WIDE: usize = 79;

#[test]
fn the_search_footer_shows_the_query_and_what_esc_does() {
    let (footer, _, _) = search_footer("zoom", 4, 0, WIDE);

    assert_eq!(text(&footer), " / zoom  Esc clear \u{b7} Esc close ");
}

#[test]
fn the_cursor_at_the_end_sits_on_the_space_after_the_query() {
    let (_, at, first) = search_footer("zoom", 4, 0, WIDE);

    assert_eq!(at, 7);
    assert_eq!(first, 0);
}

#[test]
fn the_cursor_inside_the_query_sits_on_its_character() {
    let (_, at, _) = search_footer("zoom", 2, 0, WIDE);

    assert_eq!(at, 5);
}

#[test]
fn the_search_footer_drops_what_esc_does_before_cutting_the_query() {
    let (footer, at, _) = search_footer("zoom", 4, 0, 12);

    assert_eq!(text(&footer), " / zoom ");
    assert_eq!(at, 7);
}

#[test]
fn a_query_too_long_for_the_room_keeps_its_end_and_a_column_for_the_cursor() {
    let (footer, at, first) = search_footer("abcdefghijklmnop", 16, 0, 12);

    assert_eq!(text(&footer), " / \u{2026}klmnop ");
    assert_eq!(at, 10);
    assert_eq!(first, 10);
}

#[test]
fn a_cut_query_keeps_its_view_while_the_cursor_moves_inside_it() {
    let (footer, at, first) = search_footer("abcdefghijklmnop", 12, 10, 12);

    assert_eq!(text(&footer), " / \u{2026}klmnop ");
    assert_eq!(at, 6);
    assert_eq!(first, 10);
}

#[test]
fn a_cut_query_never_draws_wider_than_its_room() {
    let (footer, _, _) = search_footer("abcdefghijklmnop", 3, 0, 12);

    assert!(text(&footer).width() <= 12, "{}", text(&footer));
}

#[test]
fn a_cjk_query_is_cut_between_wide_characters() {
    let (footer, at, first) = search_footer("\u{6d4b}\u{8bd5}\u{4fee}\u{6b63}", 4, 0, 10);

    assert_eq!(text(&footer), " / \u{2026}\u{4fee}\u{6b63} ");
    assert_eq!(at, 8);
    assert_eq!(first, 2);
}

#[test]
fn at_four_columns_only_the_slash_and_the_cursor_show() {
    let (footer, at, _) = search_footer("zoom", 4, 0, 4);

    assert_eq!(text(&footer), " /  ");
    assert_eq!(at, 3);
}

#[test]
fn the_search_footer_draws_no_control_or_bidi_mark_of_the_query() {
    let (footer, at, _) = search_footer("a\u{202e}b\u{85}c", 5, 0, WIDE);

    assert!(text(&footer).starts_with(" / abc  "), "{:?}", text(&footer));
    assert_eq!(at, 6);
}

#[test]
fn the_cursor_after_a_dropped_mark_sits_on_the_next_character() {
    let (_, at, _) = search_footer("a\u{202e}b", 2, 0, WIDE);

    assert_eq!(at, 4);
}

fn text(line: &Line) -> String {
    line.spans
        .iter()
        .map(|span| span.content.as_ref())
        .collect()
}
