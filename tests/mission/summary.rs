use harbour::card::Ended;
use harbour::mission::{small, summary};
use harbour::state::State;
use harbour::transcript::Tool;
use harbour::zoom::Headline;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier};
use ratatui::text::Line;

use crate::{span, text, titled};

#[test]
fn a_tile_under_thirty_columns_or_six_rows_is_small() {
    assert!(small(Rect::new(0, 0, 29, 20)));
    assert!(small(Rect::new(0, 0, 120, 5)));
    assert!(!small(Rect::new(0, 0, 30, 6)));
}

#[test]
fn the_summary_is_the_title_the_state_with_its_time_and_the_last_tool_call() {
    let lines = summary(
        &aged(State::Working, "4m"),
        None,
        Some(&bash("cargo test")),
        28,
    );

    assert_eq!(lines.len(), 3);
    assert_eq!(text(&lines[0]), "Fix the login");
    assert_eq!(text(&lines[1]), "● working 4m");
    assert_eq!(text(&lines[2]), "Bash cargo test");
}

#[test]
fn the_dot_takes_its_states_colour_and_the_time_is_dimmed() {
    let lines = summary(&aged(State::Blocked, "2m"), None, None, 28);

    assert_eq!(span(&lines[1], "◉").style.fg, Some(Color::Red));
    assert!(
        span(&lines[1], "2m")
            .style
            .add_modifier
            .contains(Modifier::DIM)
    );
}

#[test]
fn each_state_says_what_the_legend_calls_it() {
    let waiting = summary(&titled(State::Blocked, "billing"), None, None, 28);
    let idle = summary(&aged(State::Idle, "12m"), None, None, 28);
    let exited = summary(&titled(State::Exited, "scratch"), None, None, 28);
    let unknown = summary(&titled(State::Unknown, "api"), None, None, 28);

    assert_eq!(text(&waiting[1]), "◉ waiting on you");
    assert_eq!(text(&idle[1]), "○ idle 12m");
    assert_eq!(text(&exited[1]), "○ exited");
    assert_eq!(text(&unknown[1]), "· unknown");
}

#[test]
fn an_ended_card_says_it_exited_with_its_code_in_red_or_stopped() {
    let code = Ended::Exited(" 1".to_string());
    let exited = summary(&aged(State::Exited, "3m"), Some(&code), None, 28);
    let stopped = summary(
        &titled(State::Exited, "scratch"),
        Some(&Ended::Stopped("Stopped.")),
        None,
        28,
    );

    assert_eq!(text(&exited[1]), "○ exited 1 3m");
    assert_eq!(span(&exited[1], "exited 1").style.fg, Some(Color::Red));
    assert_eq!(text(&stopped[1]), "○ stopped");
}

#[test]
fn with_no_tool_call_yet_the_third_line_is_empty() {
    let lines = summary(&aged(State::Working, "4m"), None, None, 28);

    assert_eq!(text(&lines[2]), "");
}

#[test]
fn a_narrow_state_drops_its_time_then_cuts_the_word() {
    let headline = aged(State::Blocked, "2m");

    let timed = summary(&headline, None, None, 19);
    let untimed = summary(&headline, None, None, 18);
    let cut = summary(&headline, None, None, 10);

    assert_eq!(text(&timed[1]), "◉ waiting on you 2m");
    assert_eq!(text(&untimed[1]), "◉ waiting on you");
    assert_eq!(text(&cut[1]), "◉ waiting…");
}

#[test]
fn the_title_and_the_tool_call_are_cut_to_the_room() {
    let lines = summary(
        &aged(State::Working, "4m"),
        None,
        Some(&bash("cargo test --workspace")),
        11,
    );

    assert_eq!(text(&lines[0]), "Fix the lo…");
    assert_eq!(text(&lines[2]), "Bash cargo…");
}

#[test]
fn a_cjk_title_is_cut_between_wide_characters() {
    let lines = summary(
        &titled(State::Working, "日本語のテストを直す"),
        None,
        None,
        8,
    );

    assert_eq!(text(&lines[0]), "日本語…");
}

#[test]
fn a_tool_call_on_several_lines_shows_on_one() {
    let lines = summary(
        &aged(State::Working, "4m"),
        None,
        Some(&bash("cargo test \\\n  --workspace\t\u{1b}[31m")),
        40,
    );

    assert_eq!(text(&lines[2]), "Bash cargo test \\ --workspace [31m");
}

#[test]
fn one_column_holds_an_ellipsis_and_the_dot() {
    let lines = summary(
        &aged(State::Working, "4m"),
        None,
        Some(&bash("cargo test")),
        1,
    );

    assert_eq!(text(&lines[0]), "…");
    assert_eq!(text(&lines[1]), "●");
    assert_eq!(text(&lines[2]), "…");
}

#[test]
fn no_column_holds_nothing() {
    let lines = summary(
        &aged(State::Working, "4m"),
        None,
        Some(&bash("cargo test")),
        0,
    );

    assert_eq!(
        lines,
        vec![Line::default(), Line::default(), Line::default()]
    );
}

#[test]
fn a_file_tools_path_keeps_its_end_when_cut() {
    let edit = Tool {
        name: "Edit".to_string(),
        input: Some("/Users/acme/projects/acme-api/src/retry.rs".to_string()),
        path: true,
    };

    let lines = summary(&aged(State::Working, "4m"), None, Some(&edit), 27);

    assert_eq!(text(&lines[2]), "Edit …acme-api/src/retry.rs");
}

#[test]
fn a_path_with_no_room_beside_the_name_cuts_the_whole_call() {
    let edit = Tool {
        name: "Edit".to_string(),
        input: Some("src/retry.rs".to_string()),
        path: true,
    };

    let lines = summary(&aged(State::Working, "4m"), None, Some(&edit), 4);

    assert_eq!(text(&lines[2]), "Edi…");
}

fn aged(state: State, age: &str) -> Headline {
    Headline {
        age: Some(age.to_string()),
        ..titled(state, "Fix the login")
    }
}

fn bash(command: &str) -> Tool {
    Tool {
        name: "Bash".to_string(),
        input: Some(command.to_string()),
        path: false,
    }
}
