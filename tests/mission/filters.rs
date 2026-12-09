use harbour::mission::{Marks, marks, matches, nothing, title, typing};
use harbour::state::{Counts, State};
use harbour::zoom::Headline;
use ratatui::style::{Color, Modifier};
use ratatui::text::Line;

use crate::text;

#[test]
fn a_filter_matches_the_title_whatever_its_case() {
    assert!(matches("RETRY", &placed("Fix the retry test", "acme-api")));
}

#[test]
fn a_filter_matches_the_repository() {
    assert!(matches("acme-w", &placed("Bump the client", "acme-web")));
}

#[test]
fn a_filter_held_by_neither_does_not_match() {
    assert!(!matches("docs", &placed("Fix the retry test", "acme-api")));
}

#[test]
fn an_empty_filter_matches_every_session() {
    assert!(matches("", &placed("Fix the retry test", "acme-api")));
}

#[test]
fn a_cjk_filter_matches_its_title() {
    assert!(matches("修正", &placed("测试修正", "acme-api")));
}

#[test]
fn waiting_only_shows_in_the_accent() {
    let shown = marks(&Line::default(), &waiting(), Color::Magenta, 40);

    assert_eq!(text(&shown), " waiting only ");
    assert_eq!(shown.spans[0].style.fg, Some(Color::Magenta));
}

#[test]
fn a_kept_filter_shows_with_its_slash() {
    let shown = marks(&Line::default(), &query("acme"), Color::Cyan, 40);

    assert_eq!(text(&shown), " /acme ");
}

#[test]
fn the_sidebar_mark_says_sidebar_order() {
    assert_eq!(
        text(&marks(&Line::default(), &sidebar(), Color::Cyan, 15)),
        " sidebar order "
    );
}

#[test]
fn every_mark_shows_in_order() {
    let all = Marks {
        waiting: true,
        query: "acme",
        sidebar: true,
    };

    assert_eq!(
        text(&marks(&Line::default(), &all, Color::Cyan, 60)),
        " waiting only  /acme  sidebar order "
    );
}

#[test]
fn a_mark_wider_than_the_room_left_is_left_out() {
    let all = Marks {
        waiting: true,
        query: "acme",
        sidebar: true,
    };

    assert_eq!(
        text(&marks(&Line::default(), &all, Color::Cyan, 34)),
        " waiting only  /…e  sidebar order "
    );
    assert_eq!(
        text(&marks(&Line::default(), &all, Color::Cyan, 32)),
        " waiting only  sidebar order "
    );
    assert_eq!(
        text(&marks(&Line::default(), &all, Color::Cyan, 20)),
        " waiting only "
    );
}

#[test]
fn a_long_filter_mark_is_cut_from_its_start_so_the_marks_after_it_fit() {
    let all = Marks {
        waiting: true,
        query: "acme-infrastructure",
        sidebar: true,
    };

    assert_eq!(
        text(&marks(&Line::default(), &all, Color::Cyan, 50)),
        " waiting only  /…me-infrastructure  sidebar order "
    );
}

#[test]
fn a_sidebar_mark_wider_than_the_room_is_left_out() {
    assert_eq!(
        text(&marks(&Line::default(), &sidebar(), Color::Cyan, 14)),
        ""
    );
}

#[test]
fn the_sidebar_mark_fits_beside_the_title() {
    let shown = title(false, Color::Cyan, Counts::default(), 40);

    assert_eq!(
        text(&marks(&shown, &sidebar(), Color::Cyan, 40)),
        " sidebar order "
    );
}

#[test]
fn a_sidebar_mark_that_would_cover_the_counts_is_left_out() {
    let twelve = Counts {
        working: 12,
        ..Counts::default()
    };
    let shown = title(false, Color::Cyan, twelve, 18);

    assert_eq!(text(&marks(&shown, &sidebar(), Color::Cyan, 18)), "");
}

#[test]
fn no_mark_shows_nothing() {
    assert_eq!(
        text(&marks(&Line::default(), &Marks::default(), Color::Cyan, 40)),
        ""
    );
}

#[test]
fn typing_shows_the_filter_then_its_keys_dimmed() {
    let (shown, at, first) = typing("acme", 4, 0, 40);

    assert_eq!(text(&shown), "/acme · ⏎ keep · Esc clear");
    assert_eq!(shown.spans[0].style.add_modifier, Modifier::empty());
    assert_eq!(shown.spans[1].style.add_modifier, Modifier::DIM);
    assert_eq!(at, 5);
    assert_eq!(first, 0);
}

#[test]
fn the_cursor_inside_the_filter_sits_on_its_character() {
    let (_, at, _) = typing("acme", 2, 0, 40);

    assert_eq!(at, 3);
}

#[test]
fn narrow_typing_drops_the_keys_first() {
    let (shown, _, _) = typing("acme", 4, 0, 20);

    assert_eq!(text(&shown), "/acme · ⏎ keep");
}

#[test]
fn without_room_for_a_key_the_whole_filter_shows_with_the_cursor_after_it() {
    let (shown, at, _) = typing("acme", 4, 0, 10);

    assert_eq!(text(&shown), "/acme");
    assert_eq!(at, 5);
}

#[test]
fn a_filter_wider_than_the_room_keeps_its_end_and_a_column_for_the_cursor() {
    let (shown, at, first) = typing("acme-infrastructure", 19, 0, 10);

    assert_eq!(text(&shown), "/…ructure");
    assert_eq!(at, 9);
    assert_eq!(first, 12);
}

#[test]
fn a_cut_filter_keeps_its_view_while_the_cursor_moves_inside_it() {
    let (shown, at, first) = typing("acme-infrastructure", 14, 12, 10);

    assert_eq!(text(&shown), "/…ructure");
    assert_eq!(at, 4);
    assert_eq!(first, 12);
}

#[test]
fn a_cjk_filter_is_cut_between_wide_characters() {
    let (shown, at, first) = typing("测试修正", 4, 0, 6);

    assert_eq!(text(&shown), "/…正");
    assert_eq!(at, 4);
    assert_eq!(first, 3);
}

#[test]
fn at_one_column_the_cursor_stays_on_the_line() {
    let (shown, at, _) = typing("acme", 4, 0, 1);

    assert_eq!(text(&shown), "/");
    assert_eq!(at, 0);
}

#[test]
fn no_match_names_the_filter() {
    let shown = nothing("acme");

    assert_eq!(text(&shown), "no session matches \"acme\"");
    assert_eq!(shown.style.add_modifier, Modifier::DIM);
}

#[test]
fn no_waiting_session_says_so_without_a_filter() {
    assert_eq!(text(&nothing("")), "no session is waiting");
}

fn placed(title: &str, repository: &str) -> Headline {
    Headline {
        state: State::Working,
        title: title.to_string(),
        repository: repository.to_string(),
        branch: None,
        age: None,
    }
}

fn waiting() -> Marks<'static> {
    Marks {
        waiting: true,
        ..Marks::default()
    }
}

fn query(query: &str) -> Marks<'_> {
    Marks {
        query,
        ..Marks::default()
    }
}

fn sidebar() -> Marks<'static> {
    Marks {
        sidebar: true,
        ..Marks::default()
    }
}
