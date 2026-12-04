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
    let shown = typing("acme", 40);

    assert_eq!(text(&shown), "/acme · ⏎ keep · Esc clear");
    assert_eq!(shown.spans[0].style.add_modifier, Modifier::empty());
    assert_eq!(shown.spans[1].style.add_modifier, Modifier::DIM);
}

#[test]
fn narrow_typing_drops_the_keys_first() {
    assert_eq!(text(&typing("acme", 20)), "/acme · ⏎ keep");
    assert_eq!(text(&typing("acme", 10)), "/acme");
}

#[test]
fn a_filter_wider_than_the_room_is_cut_from_its_start() {
    assert_eq!(text(&typing("acme-infrastructure", 10)), "/…tructure");
}

#[test]
fn a_cjk_filter_is_cut_between_wide_characters() {
    assert_eq!(text(&typing("测试修正", 6)), "/…修正");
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
