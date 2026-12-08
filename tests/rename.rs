use harbour::rename::line;

const LONG: &str = "Fix the flaky login test in acme-api";

#[test]
fn a_title_that_fits_shows_whole_after_the_label() {
    let (label, shown, at, first) = line("acme login fix", 14, 0, 30);
    assert_eq!(label, "Title: ");
    assert_eq!(shown, "acme login fix");
    assert_eq!(at, 21);
    assert_eq!(first, 0);
}

#[test]
fn a_title_one_column_short_of_the_room_shows_whole() {
    let (label, shown, at, first) = line("acme login", 10, 0, 18);
    assert_eq!(label, "Title: ");
    assert_eq!(shown, "acme login");
    assert_eq!(at, 17);
    assert_eq!(first, 0);
}

#[test]
fn a_title_filling_the_room_keeps_its_end_and_a_column_for_the_cursor() {
    let (label, shown, at, first) = line("acme login f", 12, 0, 18);
    assert_eq!(label, "Title: ");
    assert_eq!(shown, "…e login f");
    assert_eq!(at, 17);
    assert_eq!(first, 3);
}

#[test]
fn a_long_title_opened_at_its_end_shows_its_end() {
    let (label, shown, at, first) = line(LONG, 36, 0, 24);
    assert_eq!(label, "Title: ");
    assert_eq!(shown, "…est in acme-api");
    assert_eq!(at, 23);
    assert_eq!(first, 21);
}

#[test]
fn under_seventeen_columns_the_label_goes() {
    let (label, shown, at, first) = line("acme login fix", 14, 0, 16);
    assert_eq!(label, "");
    assert_eq!(shown, "acme login fix");
    assert_eq!(at, 14);
    assert_eq!(first, 0);
}

#[test]
fn at_seventeen_columns_the_label_stays() {
    let (label, shown, at, first) = line("acme", 4, 0, 17);
    assert_eq!(label, "Title: ");
    assert_eq!(shown, "acme");
    assert_eq!(at, 11);
    assert_eq!(first, 0);
}

#[test]
fn at_the_narrowest_sidebar_the_text_has_the_whole_line() {
    let (label, shown, at, first) = line("acme login fix", 14, 0, 13);
    assert_eq!(label, "");
    assert_eq!(shown, "…e login fix");
    assert_eq!(at, 12);
    assert_eq!(first, 3);
}

#[test]
fn a_cjk_title_is_cut_at_a_whole_character() {
    let (label, shown, at, first) = line("東京の会議の準備", 8, 0, 14);
    assert_eq!(label, "");
    assert_eq!(shown, "…の会議の準備");
    assert_eq!(at, 13);
    assert_eq!(first, 2);
}

#[test]
fn a_cjk_title_leaves_a_column_rather_than_half_a_character() {
    let (label, shown, at, first) = line("東京の会議の準備", 8, 0, 13);
    assert_eq!(label, "");
    assert_eq!(shown, "…会議の準備");
    assert_eq!(at, 11);
    assert_eq!(first, 3);
}

#[test]
fn an_empty_title_shows_the_label_alone() {
    let (label, shown, at, first) = line("", 0, 0, 30);
    assert_eq!(label, "Title: ");
    assert_eq!(shown, "");
    assert_eq!(at, 7);
    assert_eq!(first, 0);
}

#[test]
fn one_column_holds_only_the_cursor() {
    let (label, shown, at, first) = line("acme", 4, 0, 1);
    assert_eq!(label, "");
    assert_eq!(shown, "");
    assert_eq!(at, 0);
    assert_eq!(first, 0);
}

#[test]
fn no_column_holds_nothing() {
    let (label, shown, at, first) = line("acme", 4, 0, 0);
    assert_eq!(label, "");
    assert_eq!(shown, "");
    assert_eq!(at, 0);
    assert_eq!(first, 0);
}

#[test]
fn the_cursor_inside_a_title_that_fits_sits_on_its_character() {
    let (label, shown, at, first) = line("acme login fix", 5, 0, 30);
    assert_eq!(label, "Title: ");
    assert_eq!(shown, "acme login fix");
    assert_eq!(at, 12);
    assert_eq!(first, 0);
}

#[test]
fn a_cursor_at_the_start_of_a_long_title_shows_its_start() {
    let (label, shown, at, first) = line(LONG, 0, 0, 24);
    assert_eq!(label, "Title: ");
    assert_eq!(shown, "Fix the flaky lo…");
    assert_eq!(at, 7);
    assert_eq!(first, 0);
}

#[test]
fn a_cursor_on_the_last_character_before_the_cut_keeps_the_view() {
    let (label, shown, at, first) = line(LONG, 15, 0, 24);
    assert_eq!(label, "Title: ");
    assert_eq!(shown, "Fix the flaky lo…");
    assert_eq!(at, 22);
    assert_eq!(first, 0);
}

#[test]
fn a_cursor_one_past_the_right_edge_shifts_the_view_by_the_least() {
    let (label, shown, at, first) = line(LONG, 16, 0, 24);
    assert_eq!(label, "Title: ");
    assert_eq!(shown, "…x the flaky log…");
    assert_eq!(at, 22);
    assert_eq!(first, 2);
}

#[test]
fn a_cursor_moving_left_inside_the_view_keeps_it() {
    let (label, shown, at, first) = line(LONG, 10, 2, 24);
    assert_eq!(label, "Title: ");
    assert_eq!(shown, "…x the flaky log…");
    assert_eq!(at, 16);
    assert_eq!(first, 2);
}

#[test]
fn a_cursor_left_of_the_view_starts_it_at_the_cursor() {
    let (label, shown, at, first) = line(LONG, 1, 2, 24);
    assert_eq!(label, "Title: ");
    assert_eq!(shown, "…ix the flaky lo…");
    assert_eq!(at, 8);
    assert_eq!(first, 1);
}

#[test]
fn a_view_past_what_is_left_fills_the_room_from_the_end() {
    let (label, shown, at, first) = line(LONG, 36, 30, 24);
    assert_eq!(label, "Title: ");
    assert_eq!(shown, "…est in acme-api");
    assert_eq!(at, 23);
    assert_eq!(first, 21);
}

#[test]
fn a_cjk_cursor_one_past_the_right_edge_shifts_by_whole_characters() {
    let (label, shown, at, first) = line("東京の会議の準備と予定の確認", 0, 0, 17);
    assert_eq!(label, "Title: ");
    assert_eq!(shown, "東京の会…");
    assert_eq!(at, 7);
    assert_eq!(first, 0);
    let (label, shown, at, first) = line("東京の会議の準備と予定の確認", 4, 0, 17);
    assert_eq!(label, "Title: ");
    assert_eq!(shown, "…京の会議…");
    assert_eq!(at, 14);
    assert_eq!(first, 1);
}

#[test]
fn a_title_holding_an_ellipsis_keeps_it_inside_the_view() {
    let (label, shown, at, first) = line("xy…ab", 5, 0, 5);
    assert_eq!(label, "");
    assert_eq!(shown, "……ab");
    assert_eq!(at, 4);
    assert_eq!(first, 2);
}
