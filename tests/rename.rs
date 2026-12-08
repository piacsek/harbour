use harbour::rename::line;

const LONG: &str = "Fix the flaky login test in acme-api";

#[test]
fn a_title_that_fits_shows_whole_after_the_label() {
    assert_eq!(
        line("acme login fix", 14, 0, 30),
        ("Title: ", "acme login fix".to_string(), 21, 0)
    );
}

#[test]
fn a_title_one_column_short_of_the_room_shows_whole() {
    assert_eq!(
        line("acme login", 10, 0, 18),
        ("Title: ", "acme login".to_string(), 17, 0)
    );
}

#[test]
fn a_title_filling_the_room_keeps_its_end_and_a_column_for_the_cursor() {
    assert_eq!(
        line("acme login f", 12, 0, 18),
        ("Title: ", "…e login f".to_string(), 17, 3)
    );
}

#[test]
fn a_long_title_opened_at_its_end_shows_its_end() {
    assert_eq!(
        line(LONG, 36, 0, 24),
        ("Title: ", "…est in acme-api".to_string(), 23, 21)
    );
}

#[test]
fn under_seventeen_columns_the_label_goes() {
    assert_eq!(
        line("acme login fix", 14, 0, 16),
        ("", "acme login fix".to_string(), 14, 0)
    );
}

#[test]
fn at_seventeen_columns_the_label_stays() {
    assert_eq!(
        line("acme", 4, 0, 17),
        ("Title: ", "acme".to_string(), 11, 0)
    );
}

#[test]
fn at_the_narrowest_sidebar_the_text_has_the_whole_line() {
    assert_eq!(
        line("acme login fix", 14, 0, 13),
        ("", "…e login fix".to_string(), 12, 3)
    );
}

#[test]
fn a_cjk_title_is_cut_at_a_whole_character() {
    assert_eq!(
        line("東京の会議の準備", 8, 0, 14),
        ("", "…の会議の準備".to_string(), 13, 2)
    );
}

#[test]
fn a_cjk_title_leaves_a_column_rather_than_half_a_character() {
    assert_eq!(
        line("東京の会議の準備", 8, 0, 13),
        ("", "…会議の準備".to_string(), 11, 3)
    );
}

#[test]
fn an_empty_title_shows_the_label_alone() {
    assert_eq!(line("", 0, 0, 30), ("Title: ", String::new(), 7, 0));
}

#[test]
fn one_column_holds_only_the_cursor() {
    assert_eq!(line("acme", 4, 0, 1), ("", String::new(), 0, 0));
}

#[test]
fn no_column_holds_nothing() {
    assert_eq!(line("acme", 4, 0, 0), ("", String::new(), 0, 0));
}

#[test]
fn the_cursor_inside_a_title_that_fits_sits_on_its_character() {
    assert_eq!(
        line("acme login fix", 5, 0, 30),
        ("Title: ", "acme login fix".to_string(), 12, 0)
    );
}

#[test]
fn a_cursor_at_the_start_of_a_long_title_shows_its_start() {
    assert_eq!(
        line(LONG, 0, 0, 24),
        ("Title: ", "Fix the flaky lo…".to_string(), 7, 0)
    );
}

#[test]
fn a_cursor_on_the_last_character_before_the_cut_keeps_the_view() {
    assert_eq!(
        line(LONG, 15, 0, 24),
        ("Title: ", "Fix the flaky lo…".to_string(), 22, 0)
    );
}

#[test]
fn a_cursor_one_past_the_right_edge_shifts_the_view_by_the_least() {
    assert_eq!(
        line(LONG, 16, 0, 24),
        ("Title: ", "…x the flaky log…".to_string(), 22, 2)
    );
}

#[test]
fn a_cursor_moving_left_inside_the_view_keeps_it() {
    assert_eq!(
        line(LONG, 10, 2, 24),
        ("Title: ", "…x the flaky log…".to_string(), 16, 2)
    );
}

#[test]
fn a_cursor_left_of_the_view_starts_it_at_the_cursor() {
    assert_eq!(
        line(LONG, 1, 2, 24),
        ("Title: ", "…ix the flaky lo…".to_string(), 8, 1)
    );
}

#[test]
fn a_view_past_what_is_left_fills_the_room_from_the_end() {
    assert_eq!(
        line(LONG, 36, 30, 24),
        ("Title: ", "…est in acme-api".to_string(), 23, 21)
    );
}

#[test]
fn a_cjk_cursor_one_past_the_right_edge_shifts_by_whole_characters() {
    assert_eq!(
        line("東京の会議の準備と予定の確認", 0, 0, 17),
        ("Title: ", "東京の会…".to_string(), 7, 0)
    );
    assert_eq!(
        line("東京の会議の準備と予定の確認", 4, 0, 17),
        ("Title: ", "…京の会議…".to_string(), 14, 1)
    );
}

#[test]
fn a_title_holding_an_ellipsis_keeps_it_inside_the_view() {
    assert_eq!(line("xy…ab", 5, 0, 5), ("", "……ab".to_string(), 4, 2));
}
