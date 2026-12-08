use harbour::rename::line;

#[test]
fn a_title_that_fits_shows_whole_after_the_label() {
    assert_eq!(
        line("acme login fix", 14, 30),
        ("Title: ", "acme login fix".to_string(), 21)
    );
}

#[test]
fn a_title_one_column_short_of_the_room_shows_whole() {
    assert_eq!(
        line("acme login", 10, 18),
        ("Title: ", "acme login".to_string(), 17)
    );
}

#[test]
fn a_title_filling_the_room_keeps_its_end_and_a_column_for_the_cursor() {
    assert_eq!(
        line("acme login f", 12, 18),
        ("Title: ", "…e login f".to_string(), 17)
    );
}

#[test]
fn a_long_title_keeps_its_end() {
    assert_eq!(
        line("Fix the flaky login test in acme-api", 36, 24),
        ("Title: ", "…est in acme-api".to_string(), 23)
    );
}

#[test]
fn under_seventeen_columns_the_label_goes() {
    assert_eq!(
        line("acme login fix", 14, 16),
        ("", "acme login fix".to_string(), 14)
    );
}

#[test]
fn at_seventeen_columns_the_label_stays() {
    assert_eq!(line("acme", 4, 17), ("Title: ", "acme".to_string(), 11));
}

#[test]
fn at_the_narrowest_sidebar_the_text_has_the_whole_line() {
    assert_eq!(
        line("acme login fix", 14, 13),
        ("", "…e login fix".to_string(), 12)
    );
}

#[test]
fn a_cjk_title_is_cut_at_a_whole_character() {
    assert_eq!(
        line("東京の会議の準備", 8, 14),
        ("", "…の会議の準備".to_string(), 13)
    );
}

#[test]
fn a_cjk_title_leaves_a_column_rather_than_half_a_character() {
    assert_eq!(
        line("東京の会議の準備", 8, 13),
        ("", "…会議の準備".to_string(), 11)
    );
}

#[test]
fn an_empty_title_shows_the_label_alone() {
    assert_eq!(line("", 0, 30), ("Title: ", String::new(), 7));
}

#[test]
fn one_column_holds_only_the_cursor() {
    assert_eq!(line("acme", 4, 1), ("", String::new(), 0));
}

#[test]
fn no_column_holds_nothing() {
    assert_eq!(line("acme", 4, 0), ("", String::new(), 0));
}

#[test]
fn the_cursor_inside_a_title_that_fits_sits_on_its_character() {
    assert_eq!(
        line("acme login fix", 5, 30),
        ("Title: ", "acme login fix".to_string(), 12)
    );
}

#[test]
fn a_cursor_at_the_start_of_a_long_title_shows_its_start() {
    assert_eq!(
        line("Fix the flaky login test in acme-api", 0, 24),
        ("Title: ", "Fix the flaky lo…".to_string(), 7)
    );
}

#[test]
fn a_cursor_on_the_last_character_before_the_cut_shows_the_start() {
    assert_eq!(
        line("Fix the flaky login test in acme-api", 15, 24),
        ("Title: ", "Fix the flaky lo…".to_string(), 22)
    );
}

#[test]
fn a_cursor_past_the_start_window_centres_it_with_a_cut_on_either_side() {
    assert_eq!(
        line("Fix the flaky login test in acme-api", 19, 24),
        ("Title: ", "…y login test in…".to_string(), 15)
    );
}

#[test]
fn a_cursor_on_the_first_character_of_the_end_window_shows_the_end() {
    assert_eq!(
        line("Fix the flaky login test in acme-api", 21, 24),
        ("Title: ", "…est in acme-api".to_string(), 8)
    );
}

#[test]
fn a_cjk_title_centres_its_cursor_by_display_width() {
    assert_eq!(
        line("東京の会議の準備と予定の確認", 7, 17),
        ("Title: ", "…準備と予…".to_string(), 10)
    );
}

#[test]
fn a_title_holding_an_ellipsis_keeps_it_inside_the_end_window() {
    assert_eq!(line("xy…ab", 2, 5), ("", "……ab".to_string(), 1));
}
