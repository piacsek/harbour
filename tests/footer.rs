use harbour::footer::{fitted, version};
use ratatui::layout::HorizontalAlignment;
use ratatui::style::{Color, Modifier};
use ratatui::text::Line;

const HINT: &str = "C-/ ? help";
const ACCENT: Color = Color::Yellow;

#[test]
fn a_build_of_version_zero_shows_dev() {
    assert_eq!(version("0.0.0"), "dev");
}

#[test]
fn a_released_version_shows_with_a_v() {
    assert_eq!(version("0.41.2"), "v0.41.2");
}

#[test]
fn a_long_version_shows_whole() {
    assert_eq!(version("10.100.1000"), "v10.100.1000");
}

#[test]
fn a_wide_sidebar_shows_the_hint_on_the_left() {
    let lines = fitted(Some(HINT.into()), "dev".into(), false, ACCENT, 38);

    assert_eq!(text(&lines[0]), " C-/ ? help ");
    assert_eq!(lines[0].alignment, Some(HorizontalAlignment::Left));
}

#[test]
fn a_wide_sidebar_shows_the_version_on_the_right() {
    let lines = fitted(Some(HINT.into()), "v0.41.2".into(), false, ACCENT, 38);

    assert_eq!(text(&lines[1]), " v0.41.2 ");
    assert_eq!(lines[1].alignment, Some(HorizontalAlignment::Right));
}

#[test]
fn a_wide_sidebar_shows_a_long_version_beside_the_hint() {
    let lines = fitted(Some(HINT.into()), "v10.100.1000".into(), false, ACCENT, 38);

    assert_eq!(lines.len(), 2);
    assert_eq!(text(&lines[1]), " v10.100.1000 ");
}

#[test]
fn the_hint_and_the_version_are_dimmed() {
    let lines = fitted(Some(HINT.into()), "dev".into(), false, ACCENT, 38);

    assert!(lines[0].style.add_modifier.contains(Modifier::DIM));
    assert!(lines[1].style.add_modifier.contains(Modifier::DIM));
}

#[test]
fn both_show_when_they_fill_the_room_exactly() {
    let lines = fitted(Some(HINT.into()), "v0.41.2".into(), false, ACCENT, 21);

    assert_eq!(lines.len(), 2);
}

#[test]
fn the_hint_goes_first_when_both_do_not_fit() {
    let lines = fitted(Some(HINT.into()), "v0.41.2".into(), false, ACCENT, 20);

    assert_eq!(lines.len(), 1);
    assert_eq!(text(&lines[0]), " v0.41.2 ");
    assert_eq!(lines[0].alignment, Some(HorizontalAlignment::Right));
}

#[test]
fn the_narrowest_sidebar_shows_dev_alone() {
    let lines = fitted(Some(HINT.into()), "dev".into(), false, ACCENT, 13);

    assert_eq!(lines.len(), 1);
    assert_eq!(text(&lines[0]), " dev ");
}

#[test]
fn the_narrowest_sidebar_leaves_out_a_version_it_cannot_hold_whole() {
    let lines = fitted(Some(HINT.into()), "v10.100.1000".into(), false, ACCENT, 13);

    assert!(lines.is_empty());
}

#[test]
fn without_a_help_key_the_version_shows_alone() {
    let lines = fitted(None, "v0.41.2".into(), false, ACCENT, 38);

    assert_eq!(lines.len(), 1);
    assert_eq!(text(&lines[0]), " v0.41.2 ");
}

#[test]
fn a_room_too_narrow_for_dev_shows_nothing() {
    let lines = fitted(Some(HINT.into()), "dev".into(), false, ACCENT, 4);

    assert!(lines.is_empty());
}

#[test]
fn a_newer_release_shows_its_version_with_an_arrow() {
    let lines = fitted(Some(HINT.into()), "v0.42.0".into(), true, ACCENT, 38);

    assert_eq!(text(&lines[1]), " v0.42.0 \u{2191} ");
    assert_eq!(lines[1].alignment, Some(HorizontalAlignment::Right));
}

#[test]
fn a_newer_release_shows_in_the_accent_not_dimmed() {
    let lines = fitted(Some(HINT.into()), "v0.42.0".into(), true, ACCENT, 38);

    assert_eq!(lines[1].style.fg, Some(ACCENT));
    assert!(!lines[1].style.add_modifier.contains(Modifier::DIM));
}

#[test]
fn a_newer_release_shows_beside_the_hint_when_both_fill_the_room() {
    let lines = fitted(Some(HINT.into()), "v0.42.0".into(), true, ACCENT, 23);

    assert_eq!(lines.len(), 2);
}

#[test]
fn the_hint_goes_before_a_newer_release() {
    let lines = fitted(Some(HINT.into()), "v0.42.0".into(), true, ACCENT, 22);

    assert_eq!(lines.len(), 1);
    assert_eq!(text(&lines[0]), " v0.42.0 \u{2191} ");
}

#[test]
fn the_version_goes_before_the_arrow() {
    let lines = fitted(Some(HINT.into()), "v0.42.0".into(), true, ACCENT, 10);

    assert_eq!(lines.len(), 1);
    assert_eq!(text(&lines[0]), " \u{2191} ");
    assert_eq!(lines[0].style.fg, Some(ACCENT));
}

#[test]
fn the_narrowest_sidebar_shows_a_long_newer_release_as_the_arrow() {
    let lines = fitted(Some(HINT.into()), "v10.100.1000".into(), true, ACCENT, 13);

    assert_eq!(text(&lines[0]), " \u{2191} ");
}

#[test]
fn the_arrow_goes_last() {
    let lines = fitted(Some(HINT.into()), "v0.42.0".into(), true, ACCENT, 2);

    assert!(lines.is_empty());
}

fn text(line: &Line) -> String {
    line.spans
        .iter()
        .map(|span| span.content.as_ref())
        .collect()
}
