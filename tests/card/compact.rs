use std::time::Duration;

use harbour::card::{Card, Ended, Sidebar};
use harbour::icons::{BRANCH, PULL_REQUEST, SUBAGENTS, TASKS_OPEN};
use harbour::registry::{Record, Status};
use harbour::repo::Place;
use harbour::transcript::{Facts, Tasks};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier};

use crate::{at, blocked, card, exited, idle, place, row, stopped};

#[test]
fn an_idle_card_takes_one_row_and_the_next_card_follows_with_no_blank() {
    let rows = compact(vec![named("chosen"), named("quiet"), named("next")], 0, 40);

    assert_eq!(rows[5], format!("2 ○ quiet{}3m", " ".repeat(29)));
    assert_eq!(rows[6], format!("3 ○ next{}3m", " ".repeat(30)));
}

#[test]
fn an_exited_card_takes_one_row() {
    let rows = compact(vec![named("chosen"), exited(), named("next")], 0, 40);

    assert_eq!(rows[5], format!("2 ○ acme-api 1{}3m", " ".repeat(24)));
    assert_eq!(rows[6], format!("3 ○ next{}3m", " ".repeat(30)));
}

#[test]
fn a_stopped_card_takes_one_row_without_a_time() {
    let rows = compact(vec![named("chosen"), stopped(), named("next")], 0, 40);

    assert_eq!(rows[5], "2 ○ acme-api 1");
    assert_eq!(rows[6], format!("3 ○ next{}3m", " ".repeat(30)));
}

#[test]
fn a_working_card_takes_two_rows_with_every_fact_joined_on_the_second() {
    let rows = compact(vec![named("chosen"), working(), named("next")], 0, 48);

    assert_eq!(rows[5], format!("2 ● acme-api 1{}3m", " ".repeat(32)));
    assert_eq!(rows[6], "    fix-retry · #40 · 1 subagent · tasks 0/1");
    assert_eq!(rows[7], format!("3 ○ next{}3m", " ".repeat(38)));
}

#[test]
fn a_working_card_with_no_fact_keeps_its_second_row_blank() {
    let busy = card(Status::Busy, None, &Facts::default());

    let rows = compact(vec![named("chosen"), busy, named("next")], 0, 40);

    assert_eq!(rows[6], "");
    assert_eq!(rows[7], format!("3 ○ next{}3m", " ".repeat(30)));
}

#[test]
fn a_waiting_card_takes_three_rows_with_what_it_waits_for_between() {
    let rows = compact(vec![named("chosen"), waiting(), named("next")], 0, 48);

    assert_eq!(rows[5], format!("2 ◉ acme-api 1{}3m", " ".repeat(32)));
    assert_eq!(rows[6], "    allow `cargo nextest run`?");
    assert_eq!(rows[7], "    fix-retry · #40 · 1 subagent · tasks 0/1");
    assert_eq!(rows[8], format!("3 ○ next{}3m", " ".repeat(38)));
}

#[test]
fn what_a_waiting_card_waits_for_is_drawn_in_its_states_colour() {
    let buffer = drawn(vec![named("chosen"), waiting()], 0, 40);

    assert_eq!(at(&buffer, 6, "allow").fg, Color::Red);
}

#[test]
fn the_facts_row_keeps_each_facts_colour() {
    let buffer = drawn(vec![named("chosen"), working()], 0, 40);

    assert_eq!(at(&buffer, 6, "fix-retry").fg, Color::Magenta);
    assert_eq!(at(&buffer, 6, "#40").fg, Color::Cyan);
}

#[test]
fn a_waiting_card_with_no_reason_keeps_its_middle_row_blank() {
    let rows = compact(
        vec![named("chosen"), blocked_silently(), named("next")],
        0,
        40,
    );

    assert_eq!(rows[6], "");
    assert_eq!(rows[8], format!("3 ○ next{}3m", " ".repeat(30)));
}

#[test]
fn the_selected_card_keeps_its_four_rows() {
    let rows = compact(vec![named("above"), blocked(), named("below")], 1, 40);

    assert_eq!(rows[2], format!("▌ ◉ acme-api 1{}3m", " ".repeat(24)));
    assert_eq!(rows[3], "▌   permission prompt");
    assert_eq!(rows[4], "▌");
    assert_eq!(rows[5], "▌");
    assert_eq!(rows[6], format!("3 ○ below{}3m", " ".repeat(29)));
}

#[test]
fn a_blank_row_separates_repositories_not_cards() {
    let other = Place {
        repository: "acme-web".to_string(),
        branch: None,
    };
    let web = Card::new(
        "acme-web 1",
        None,
        Some(&record(Status::Idle, None)),
        &other,
        Some(Duration::from_secs(180)),
        None,
    );

    let rows = compact(vec![named("one"), named("two"), web, named("three")], 3, 40);

    assert_eq!(rows[0], format!("  acme-api {} ○ 2", "─".repeat(25)));
    assert_eq!(rows[1], format!("1 ○ one{}3m", " ".repeat(31)));
    assert_eq!(rows[2], format!("2 ○ two{}3m", " ".repeat(31)));
    assert_eq!(rows[3], "");
    assert_eq!(rows[4], format!("  acme-web {} ○ 1", "─".repeat(25)));
    assert_eq!(rows[5], format!("3 ○ acme-web 1{}3m", " ".repeat(24)));
    assert_eq!(rows[6], "");
    assert_eq!(rows[7], format!("  acme-api {} ○ 1", "─".repeat(25)));
    assert_eq!(rows[8], format!("▌ ○ three{}3m", " ".repeat(29)));
}

#[test]
fn at_the_narrowest_sidebar_the_facts_row_is_cut() {
    let rows = compact(vec![named("chosen"), working()], 0, 13);

    assert_eq!(rows[6], "    fix-retr…");
}

#[test]
fn at_the_narrowest_sidebar_a_cjk_reason_is_cut_between_wide_characters() {
    let reason = card(
        Status::Waiting,
        Some("東京の テストを 許可"),
        &Facts::default(),
    );

    let rows = compact(vec![named("chosen"), reason], 0, 13);

    assert_eq!(rows[6], "    東京の …");
}

#[test]
fn with_icons_the_facts_row_shows_their_glyphs() {
    let rows = compact(vec![named("chosen"), working().with_icons()], 0, 40);

    assert_eq!(
        rows[6],
        format!("    {BRANCH} fix-retry {PULL_REQUEST} #40 {SUBAGENTS} 1 {TASKS_OPEN} 0/1")
    );
}

#[test]
fn the_selected_card_stays_whole_as_a_card_above_it_starts_waiting() {
    let mut sidebar = Sidebar::default();
    let quiet = vec![named("one"), named("two"), named("chosen")];
    let before = scrolled(&mut sidebar, quiet, 2, 6);

    assert_eq!(before[2], format!("▌ ○ chosen{}3m", " ".repeat(18)));
    assert_eq!(before[5], "▌");

    let grown = vec![named("one"), waiting(), named("chosen")];
    let after = scrolled(&mut sidebar, grown, 2, 6);

    assert_eq!(after[0], format!("▌ ○ chosen{}3m", " ".repeat(18)));
    assert_eq!(after[3], "▌");
}

#[test]
fn the_newly_selected_card_grows_whole_as_the_old_one_shrinks() {
    let mut sidebar = Sidebar::default();
    let cards = || vec![named("one"), named("two"), named("three")];
    scrolled(&mut sidebar, cards(), 2, 6);

    let back = scrolled(&mut sidebar, cards(), 0, 6);

    assert_eq!(back[0], format!("  acme-api {} ○ 3", "─".repeat(15)));
    assert_eq!(back[1], format!("▌ ○ one{}3m", " ".repeat(21)));
    assert_eq!(back[4], "▌");
    assert_eq!(back[5], format!("2 ○ two{}3m", " ".repeat(21)));
}

#[test]
fn a_working_card_with_a_last_prompt_takes_three_rows_with_the_prompt_under_its_title() {
    let rows = compact(
        vec![named("chosen"), prompted(Status::Busy), named("next")],
        0,
        48,
    );

    assert_eq!(rows[5], format!("2 ● acme-api 1{}3m", " ".repeat(32)));
    assert_eq!(rows[6], "    fix the flaky retry test");
    assert_eq!(rows[7], "    fix-retry · #40 · 1 subagent · tasks 0/1");
    assert_eq!(rows[8], format!("3 ○ next{}3m", " ".repeat(38)));
}

#[test]
fn an_idle_card_with_a_last_prompt_takes_two_rows_with_the_prompt_under_its_title() {
    let rows = compact(
        vec![named("chosen"), prompted(Status::Idle), named("next")],
        0,
        48,
    );

    assert_eq!(rows[5], format!("2 ○ acme-api 1{}3m", " ".repeat(32)));
    assert_eq!(rows[6], "    fix the flaky retry test");
    assert_eq!(rows[7], format!("3 ○ next{}3m", " ".repeat(38)));
}

#[test]
fn the_last_prompt_is_dimmed() {
    let buffer = drawn(vec![named("chosen"), prompted(Status::Busy)], 0, 40);

    assert!(at(&buffer, 6, "fix the").modifier.contains(Modifier::DIM));
}

#[test]
fn a_working_card_whose_last_prompt_is_empty_once_cleaned_keeps_two_rows() {
    let busy = card(Status::Busy, None, &with_prompt(" \u{7}\t "));

    let rows = compact(vec![named("chosen"), busy, named("next")], 0, 48);

    assert_eq!(rows[6], "    fix-retry · #40 · 1 subagent · tasks 0/1");
    assert_eq!(rows[7], format!("3 ○ next{}3m", " ".repeat(38)));
}

#[test]
fn an_idle_card_whose_last_prompt_is_empty_once_cleaned_keeps_one_row() {
    let quiet = card(Status::Idle, None, &with_prompt(" \u{7}\t "));

    let rows = compact(vec![named("chosen"), quiet, named("next")], 0, 40);

    assert_eq!(rows[6], format!("3 ○ next{}3m", " ".repeat(30)));
}

#[test]
fn a_waiting_card_shows_what_it_waits_for_and_not_its_last_prompt() {
    let asking = card(
        Status::Waiting,
        Some("allow `cargo nextest run`?"),
        &with_prompt("fix the flaky retry test"),
    );

    let rows = compact(vec![named("chosen"), asking, named("next")], 0, 48);

    assert_eq!(rows[6], "    allow `cargo nextest run`?");
    assert_eq!(rows[8], format!("3 ○ next{}3m", " ".repeat(38)));
}

#[test]
fn an_exited_card_with_a_last_prompt_keeps_one_row() {
    let facts = with_prompt("fix the flaky retry test");
    let ended = Card::new(
        "acme-api 1",
        Some(Ended::Exited(" 1".to_string())),
        None,
        &place(),
        Some(Duration::from_secs(180)),
        Some(&facts),
    );

    let rows = compact(vec![named("chosen"), ended, named("next")], 0, 40);

    assert_eq!(rows[6], format!("3 ○ next{}3m", " ".repeat(30)));
}

#[test]
fn a_card_of_unknown_state_with_a_last_prompt_keeps_one_row() {
    let facts = with_prompt("fix the flaky retry test");
    let unknown = Card::new(
        "acme-api 1",
        None,
        None,
        &place(),
        Some(Duration::from_secs(180)),
        Some(&facts),
    );

    let rows = compact(vec![named("chosen"), unknown, named("next")], 0, 40);

    assert_eq!(rows[6], format!("3 ○ next{}3m", " ".repeat(30)));
}

#[test]
fn at_the_narrowest_sidebar_the_last_prompt_is_cut_to_one_line() {
    let rows = compact(vec![named("chosen"), prompted(Status::Idle)], 0, 13);

    assert_eq!(rows[6], "    fix the …");
    assert_eq!(rows[7], "");
}

#[test]
fn at_the_narrowest_sidebar_a_cjk_last_prompt_is_cut_between_wide_characters() {
    let quiet = card(Status::Idle, None, &with_prompt("東京の テストを 直す"));

    let rows = compact(vec![named("chosen"), quiet], 0, 13);

    assert_eq!(rows[6], "    東京の …");
}

#[test]
fn the_selected_card_shows_no_last_prompt_while_working() {
    let rows = compact(vec![prompted(Status::Busy), named("next")], 0, 48);

    assert_eq!(rows[2], "▌");
    assert_eq!(rows[5], format!("2 ○ next{}3m", " ".repeat(38)));
}

#[test]
fn a_working_card_whose_last_prompt_is_its_title_keeps_two_rows() {
    let rows = compact(
        vec![named("chosen"), titled(Status::Busy), named("next")],
        0,
        48,
    );

    assert_eq!(
        rows[5],
        format!("2 ● fix the flaky retry test{}3m", " ".repeat(18))
    );
    assert_eq!(rows[6], "    fix-retry · #40 · 1 subagent · tasks 0/1");
    assert_eq!(rows[7], format!("3 ○ next{}3m", " ".repeat(38)));
}

#[test]
fn an_idle_card_whose_last_prompt_is_its_title_keeps_one_row() {
    let rows = compact(
        vec![named("chosen"), titled(Status::Idle), named("next")],
        0,
        48,
    );

    assert_eq!(
        rows[5],
        format!("2 ○ fix the flaky retry test{}3m", " ".repeat(18))
    );
    assert_eq!(rows[6], format!("3 ○ next{}3m", " ".repeat(38)));
}

#[test]
fn a_renamed_card_shows_the_last_prompt_its_old_title_repeated() {
    let renamed = titled(Status::Idle).renamed(Some("acme retry"));

    let rows = compact(vec![named("chosen"), renamed, named("next")], 0, 48);

    assert_eq!(rows[5], format!("2 ○ acme retry{}3m", " ".repeat(32)));
    assert_eq!(rows[6], "    fix the flaky retry test");
    assert_eq!(rows[7], format!("3 ○ next{}3m", " ".repeat(38)));
}

fn compact(cards: Vec<Card>, selected: usize, width: u16) -> Vec<String> {
    let buffer = drawn(cards, selected, width);
    (0..12).map(|y| row(&buffer, y, width)).collect()
}

fn drawn(cards: Vec<Card>, selected: usize, width: u16) -> Buffer {
    let area = Rect::new(0, 0, width, 12);
    let mut buffer = Buffer::empty(area);
    Sidebar::default().draw(&cards, selected, Color::Cyan, area, &mut buffer);
    buffer
}

fn scrolled(sidebar: &mut Sidebar, cards: Vec<Card>, selected: usize, height: u16) -> Vec<String> {
    let area = Rect::new(0, 0, 30, height);
    let mut buffer = Buffer::empty(area);
    sidebar.draw(&cards, selected, Color::Cyan, area, &mut buffer);
    (0..height).map(|y| row(&buffer, y, 30)).collect()
}

fn named(title: &str) -> Card {
    idle().renamed(Some(title))
}

fn every_fact() -> Facts {
    Facts {
        branch: Some("fix-retry".to_string()),
        pull_request: Some(40),
        subagents: 1,
        tasks: Some(Tasks { done: 0, total: 1 }),
        ..Facts::default()
    }
}

fn with_prompt(prompt: &str) -> Facts {
    Facts {
        prompt: Some(prompt.to_string()),
        ..every_fact()
    }
}

fn prompted(status: Status) -> Card {
    card(status, None, &with_prompt("fix the flaky retry test"))
}

fn titled(status: Status) -> Card {
    let facts = Facts {
        title: Some("fix the flaky retry test".to_string()),
        ..with_prompt("fix the flaky retry test")
    };
    card(status, None, &facts)
}

fn working() -> Card {
    card(Status::Busy, None, &every_fact())
}

fn waiting() -> Card {
    card(
        Status::Waiting,
        Some("allow `cargo nextest run`?"),
        &every_fact(),
    )
}

fn blocked_silently() -> Card {
    card(Status::Waiting, None, &every_fact())
}

fn record(status: Status, waiting_for: Option<&str>) -> Record {
    Record {
        status,
        waiting_for: waiting_for.map(str::to_string),
        status_since: None,
        session_id: None,
        cwd: None,
    }
}
