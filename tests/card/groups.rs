use std::time::Duration;

use harbour::card::{Card, Sidebar};
use harbour::icons::BRANCH;
use harbour::registry::{Record, Status};
use harbour::repo::Place;
use harbour::transcript::Facts;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier};

use crate::{blocked, exited, idle, row, stopped, working};

#[test]
fn a_group_draws_its_repository_and_a_rule_above_its_first_card() {
    let rows = drawn(&[idle(), idle()], 1, 30, 11);

    assert!(rows[0].starts_with("  acme-api ─"));
    assert_eq!(rows[1], "  ○ acme-api 1              3m");
}

#[test]
fn a_card_alone_in_its_repository_draws_its_repository_and_a_rule_above_it() {
    let rows = drawn(&[idle()], 0, 30, 6);

    assert_eq!(rows[0], format!("  acme-api {} ○ 1", "─".repeat(15)));
    assert_eq!(rows[1], "▌ ○ acme-api 1              3m");
}

#[test]
fn a_card_alone_in_its_repository_drops_the_repository_from_its_third_line() {
    let rows = drawn(&[branched("fix-login")], 0, 30, 6);

    assert_eq!(rows[3], "▌   fix-login");
}

#[test]
fn the_cards_of_a_group_keep_a_blank_line_between_them() {
    let rows = drawn(&[idle(), idle()], 1, 30, 11);

    assert_eq!(rows[5], "");
    assert_eq!(rows[6], "▌ ○ acme-api 1              3m");
}

#[test]
fn a_lone_card_after_a_group_gets_its_own_heading_after_the_blank_line() {
    let cards = [idle(), idle(), other()];

    let rows = drawn(&cards, 2, 30, 16);

    assert_eq!(rows[10], "");
    assert!(rows[11].starts_with("  acme-web ─"));
    assert_eq!(rows[12], "▌ ○ acme-web 1              3m");
}

#[test]
fn the_header_is_dimmed() {
    let buffer = buffer(&[idle(), idle()], 1, 30, 11);

    assert!(buffer[(2, 0)].modifier.contains(Modifier::DIM));
    assert!(buffer[(12, 0)].modifier.contains(Modifier::DIM));
}

#[test]
fn the_header_is_never_drawn_as_selected() {
    let buffer = buffer(&[idle(), idle()], 0, 30, 11);

    assert_eq!(
        row(&buffer, 0, 30),
        format!("  acme-api {} ○ 2", "─".repeat(15))
    );
    assert!(!buffer[(2, 0)].modifier.contains(Modifier::BOLD));
}

#[test]
fn a_card_in_a_group_drops_the_repository_from_its_third_line() {
    let cards = [branched("fix-login"), idle()];

    let rows = drawn(&cards, 1, 30, 11);

    assert_eq!(rows[3], "    fix-login");
}

#[test]
fn a_card_in_a_group_with_no_branch_has_an_empty_third_line() {
    let rows = drawn(&[idle(), idle()], 0, 30, 11);

    assert_eq!(rows[8], "");
}

#[test]
fn with_icons_a_card_in_a_group_keeps_its_branch_glyph_and_no_repository_glyph() {
    let cards = [branched("fix-login").with_icons(), idle()];

    let rows = drawn(&cards, 1, 30, 11);

    assert_eq!(rows[3], format!("    {BRANCH} fix-login"));
}

#[test]
fn at_the_narrowest_sidebar_a_long_name_is_cut_and_shows_no_rule() {
    let cards = [named("acme-platform-api"), idle()];

    let rows = drawn(&cards, 1, 13, 11);

    assert_eq!(rows[0], "  acme-platf…");
}

#[test]
fn at_the_narrowest_sidebar_a_name_that_leaves_no_column_after_its_space_shows_no_rule() {
    let cards = [named("acme-infra"), idle()];

    let rows = drawn(&cards, 1, 13, 11);

    assert_eq!(rows[0], "  acme-infra");
}

#[test]
fn at_the_narrowest_sidebar_a_short_name_keeps_the_rule_to_the_edge() {
    let rows = drawn(&[idle(), idle()], 1, 13, 11);

    assert_eq!(rows[0], "  acme-api ──");
}

#[test]
fn a_cjk_name_at_the_narrowest_sidebar_is_cut_between_wide_characters() {
    let cards = [named("東京リポジトリ"), idle()];

    let rows = drawn(&cards, 1, 13, 11);

    assert_eq!(rows[0], "  東京リポジ…");
}

#[test]
fn a_short_cjk_name_keeps_the_rule_to_the_edge_by_columns() {
    let cards = [named("東京リポ"), idle()];

    let rows = drawn(&cards, 1, 13, 11);

    assert_eq!(rows[0], "  東京リポ ──");
}

#[test]
fn scrolling_up_to_a_groups_first_card_shows_its_header() {
    let cards = [other(), idle(), idle()];
    let mut sidebar = Sidebar::default();
    scrolled(&mut sidebar, &cards, 2, 5);

    let rows = scrolled(&mut sidebar, &cards, 1, 5);

    assert_eq!(rows[0], format!("  acme-api {} ○ 2", "─".repeat(15)));
    assert_eq!(rows[1], "▌ ○ acme-api 1              3m");
}

#[test]
fn scrolling_down_to_a_groups_first_card_shows_its_header() {
    let cards = [other(), idle(), idle()];
    let mut sidebar = Sidebar::default();
    scrolled(&mut sidebar, &cards, 0, 5);

    let rows = scrolled(&mut sidebar, &cards, 1, 5);

    assert_eq!(rows[0], format!("  acme-api {} ○ 2", "─".repeat(15)));
    assert_eq!(rows[1], "▌ ○ acme-api 1              3m");
}

#[test]
fn a_sidebar_too_short_for_the_header_keeps_the_selected_card_whole() {
    let cards = [other(), idle(), idle()];
    let mut sidebar = Sidebar::default();
    scrolled(&mut sidebar, &cards, 2, 4);

    let rows = scrolled(&mut sidebar, &cards, 1, 4);

    assert_eq!(rows[0], "▌ ○ acme-api 1              3m");
}

#[test]
fn a_header_with_no_room_for_its_first_card_below_it_is_not_drawn() {
    let cards = [other(), idle(), idle()];

    let rows = drawn(&cards, 0, 30, 7);

    assert_eq!(rows[6], "");
}

#[test]
fn a_heading_ends_with_its_groups_count_at_the_edge_when_its_sessions_share_one_state() {
    let rows = drawn(&[idle(), idle()], 1, 30, 11);

    assert_eq!(rows[0], format!("  acme-api {} ○ 2", "─".repeat(15)));
}

#[test]
fn a_heading_counts_each_state_above_zero_in_the_top_borders_order() {
    let cards = [unknown(), idle(), blocked(), working("fix it")];

    let rows = drawn(&cards, 0, 30, 6);

    assert_eq!(
        rows[0],
        format!("  acme-api {} ● 1 ◉ 1 ○ 1 · 1", "─".repeat(3))
    );
}

#[test]
fn a_heading_counts_an_exited_session_as_idle() {
    let rows = drawn(&[exited(), idle()], 1, 30, 11);

    assert_eq!(rows[0], format!("  acme-api {} ○ 2", "─".repeat(15)));
}

#[test]
fn a_heading_leaves_its_stopped_sessions_out_of_its_counts_as_the_title_does() {
    let rows = drawn(&[idle(), stopped(), stopped()], 0, 30, 6);

    assert_eq!(rows[0], format!("  acme-api {} ○ 1", "─".repeat(15)));
}

#[test]
fn a_heading_of_only_stopped_sessions_shows_no_counts() {
    let rows = drawn(&[stopped(), stopped()], 0, 30, 6);

    assert_eq!(rows[0], format!("  acme-api {}", "─".repeat(19)));
}

#[test]
fn a_heading_keeps_its_counts_with_one_column_of_rule_before_them() {
    let rows = drawn(&[idle(), idle()], 1, 16, 11);

    assert_eq!(rows[0], "  acme-api ─ ○ 2");
}

#[test]
fn a_heading_with_no_room_for_a_column_of_rule_before_its_counts_drops_the_counts_first() {
    let rows = drawn(&[idle(), idle()], 1, 15, 11);

    assert_eq!(rows[0], "  acme-api ────");
}

#[test]
fn a_cjk_heading_counts_its_rule_in_columns_before_the_counts() {
    let cards = [named("東京リポ"), named("東京リポ")];

    let rows = drawn(&cards, 1, 30, 11);

    assert_eq!(rows[0], format!("  東京リポ {} ○ 2", "─".repeat(15)));
}

#[test]
fn a_heading_counts_its_groups_cards_scrolled_out_of_view() {
    let rows = drawn(&[idle(), working("fix it")], 0, 30, 5);

    assert_eq!(rows[0], format!("  acme-api {} ● 1 ○ 1", "─".repeat(11)));
}

#[test]
fn a_headings_dots_keep_their_states_colours_undimmed() {
    let buffer = buffer(&[blocked(), working("fix it")], 0, 30, 11);

    assert_eq!(buffer[(23, 0)].symbol(), "●");
    assert_eq!(buffer[(23, 0)].fg, Color::Yellow);
    assert!(!buffer[(23, 0)].modifier.contains(Modifier::DIM));
    assert_eq!(buffer[(27, 0)].symbol(), "◉");
    assert_eq!(buffer[(27, 0)].fg, Color::Red);
}

#[test]
fn a_heading_counts_only_its_own_groups_sessions() {
    let cards = [working("fix it"), idle(), other()];

    let rows = drawn(&cards, 2, 30, 16);

    assert_eq!(rows[0], format!("  acme-api {} ● 1 ○ 1", "─".repeat(11)));
    assert_eq!(rows[11], format!("  acme-web {} ○ 1", "─".repeat(15)));
}

fn drawn(cards: &[Card], selected: usize, width: u16, height: u16) -> Vec<String> {
    let buffer = buffer(cards, selected, width, height);
    (0..height).map(|y| row(&buffer, y, width)).collect()
}

fn scrolled(sidebar: &mut Sidebar, cards: &[Card], selected: usize, height: u16) -> Vec<String> {
    let area = Rect::new(0, 0, 30, height);
    let mut buffer = Buffer::empty(area);
    sidebar.draw(cards, selected, Color::Cyan, area, &mut buffer);
    (0..height).map(|y| row(&buffer, y, 30)).collect()
}

fn buffer(cards: &[Card], selected: usize, width: u16, height: u16) -> Buffer {
    let area = Rect::new(0, 0, width, height);
    let mut buffer = Buffer::empty(area);
    Sidebar::default().draw(cards, selected, Color::Cyan, area, &mut buffer);
    buffer
}

fn other() -> Card {
    placed(
        "acme-web 1",
        &Place {
            repository: "acme-web".to_string(),
            branch: None,
        },
        &Facts::default(),
    )
}

fn named(repository: &str) -> Card {
    placed(
        "acme-api 1",
        &Place {
            repository: repository.to_string(),
            branch: None,
        },
        &Facts::default(),
    )
}

fn branched(branch: &str) -> Card {
    let facts = Facts {
        branch: Some(branch.to_string()),
        ..Facts::default()
    };
    placed(
        "acme-api 1",
        &Place {
            repository: "acme-api".to_string(),
            branch: None,
        },
        &facts,
    )
}

fn placed(name: &str, place: &Place, facts: &Facts) -> Card {
    let record = Record {
        status: Status::Idle,
        waiting_for: None,
        status_since: None,
        session_id: None,
        cwd: None,
    };
    Card::new(
        name,
        None,
        Some(&record),
        place,
        Some(Duration::from_secs(180)),
        Some(facts),
    )
}

fn unknown() -> Card {
    Card::new(
        "acme-api 1",
        None,
        None,
        &Place {
            repository: "acme-api".to_string(),
            branch: None,
        },
        Some(Duration::from_secs(180)),
        None,
    )
}
