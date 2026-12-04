use harbour::mission::{dots, page, turn};
use ratatui::style::Modifier;

use crate::text;

#[test]
fn nine_tiles_or_fewer_make_one_page() {
    assert_eq!(page(4, 9), 0..9);
    assert_eq!(page(0, 3), 0..3);
}

#[test]
fn a_tile_past_the_ninth_is_on_the_next_page() {
    assert_eq!(page(9, 12), 9..12);
    assert_eq!(page(8, 12), 0..9);
}

#[test]
fn a_full_second_page_holds_nine() {
    assert_eq!(page(17, 20), 9..18);
}

#[test]
fn no_tile_makes_an_empty_page() {
    assert_eq!(page(0, 0), 0..0);
}

#[test]
fn turning_forward_selects_the_next_pages_first_tile() {
    assert_eq!(turn(4, 12, true), 9);
}

#[test]
fn turning_back_selects_the_previous_pages_first_tile() {
    assert_eq!(turn(11, 12, false), 0);
}

#[test]
fn turning_past_the_last_page_stays() {
    assert_eq!(turn(10, 12, true), 10);
    assert_eq!(turn(4, 9, true), 4);
}

#[test]
fn turning_back_from_the_first_page_stays() {
    assert_eq!(turn(4, 12, false), 4);
}

#[test]
fn the_dots_mark_the_current_page() {
    assert_eq!(text(&dots(4, 20)), "● ○ ○");
    assert_eq!(text(&dots(10, 20)), "○ ● ○");
    assert_eq!(text(&dots(18, 20)), "○ ○ ●");
}

#[test]
fn the_other_pages_dots_are_dimmed() {
    let shown = dots(10, 12);

    assert_eq!(shown.spans[0].style.add_modifier, Modifier::DIM);
    assert_eq!(shown.spans[2].style.add_modifier, Modifier::empty());
}

#[test]
fn one_page_shows_no_dots() {
    assert_eq!(text(&dots(4, 9)), "");
}
