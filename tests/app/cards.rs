use std::fs;
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::Duration;

use crossterm::event::{KeyCode, KeyModifiers};
use harbour::app::App;
use harbour::facts::Colors;
use harbour::picker::Picker;
use ratatui::style::{Color, Modifier};

use crate::{Screen, below, column_of, directory, numbered_agent, script};

#[test]
fn the_selected_card_has_the_cyan_bar_on_all_four_lines() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = Screen::new(numbered_agent(scratch.path()));
    screen.press('n');
    screen.wait_for("acme agent 1");
    screen.press('n');
    screen.wait_for("acme agent 2");

    screen.press('k');
    screen.wait_for("acme agent 1");

    assert_eq!(screen.cell(1, 2).symbol(), "▌");
    assert_eq!(screen.cell(1, 3).symbol(), "▌");
    assert_eq!(screen.cell(1, 4).symbol(), "▌");
    assert_eq!(screen.cell(1, 5).symbol(), "▌");
    assert_eq!(screen.cell(1, 5).fg, Color::Cyan);
    assert_ne!(screen.cell(1, 6).symbol(), "▌");
}

#[test]
fn with_no_setting_an_unselected_card_takes_one_row_and_the_next_follows_it() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = Screen::new(numbered_agent(scratch.path()));
    screen.press('n');
    screen.wait_for("acme agent 1");
    screen.press('n');

    let shown = screen.wait_for(&format!("· {} 2", directory()));

    let lines: Vec<&str> = shown.lines().collect();
    assert!(
        lines[2].contains(&format!("· {} 1", directory())),
        "{shown}"
    );
    assert!(
        lines[3].contains(&format!("· {} 2", directory())),
        "{shown}"
    );
}

#[test]
fn the_selected_card_is_bold_on_every_line() {
    let mut screen = Screen::new(script("exit 3"));
    screen.press('n');

    screen.wait_for("exited 3");

    assert!(screen.cell(5, 2).modifier.contains(Modifier::BOLD));
    assert!(screen.cell(5, 3).modifier.contains(Modifier::BOLD));
}

#[test]
fn an_exited_session_says_so_on_the_second_line() {
    let mut screen = Screen::new(script("exit 3"));
    screen.press('n');

    let shown = screen.wait_for("exited 3");

    let name = format!("○ {} 1", directory());
    assert!(shown.contains(&name), "{shown}");
    assert_eq!(below(&shown, &name), "exited 3");
}

#[test]
fn more_cards_than_fit_scroll_to_keep_the_selected_one_whole() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = Screen::new(numbered_agent(scratch.path()));
    for started in 1..=6 {
        screen.press('n');
        screen.wait_for(&format!("acme agent {started}"));
    }
    screen.resize(80, 11);

    let shown = screen.draw();

    let last = format!("· {} 6", directory());
    let line = shown.lines().position(|line| line.contains(&last));
    assert!(line.is_some_and(|line| line + 3 <= 8), "{shown}");
    assert!(!shown.contains(&format!("· {} 1", directory())), "{shown}");
}

#[test]
fn the_sidebar_scrolls_back_when_the_selection_moves_up() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = Screen::new(numbered_agent(scratch.path()));
    for started in 1..=6 {
        screen.press('n');
        screen.wait_for(&format!("acme agent {started}"));
    }
    screen.resize(80, 11);

    for _ in 0..5 {
        screen.press('k');
    }

    let shown = screen.wait_for("acme agent 1");
    let lines: Vec<&str> = shown.lines().collect();
    assert!(
        lines[2].contains(&format!("▌ · {} 1", directory())),
        "{shown}"
    );
}

#[test]
fn the_sidebar_moves_only_when_the_selection_would_leave_it() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = Screen::new(numbered_agent(scratch.path()));
    for started in 1..=6 {
        screen.press('n');
        screen.wait_for(&format!("acme agent {started}"));
    }
    screen.resize(80, 11);
    let before = screen.draw();

    screen.press('k');

    let after = screen.wait_for("acme agent 5");
    assert_eq!(top_card(&after), top_card(&before));
}

#[test]
fn a_taller_terminal_shows_the_cards_scrolled_away_again() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = Screen::new(numbered_agent(scratch.path()));
    for started in 1..=6 {
        screen.press('n');
        screen.wait_for(&format!("acme agent {started}"));
    }
    screen.resize(80, 11);
    let width = screen.terminal.backend().buffer().area.width;

    screen.resize(width, 33);

    let shown = screen.draw();
    assert!(
        crate::inside(shown.lines().nth(2).unwrap()).contains(&format!("· {} 1", directory())),
        "{shown}"
    );
}

#[test]
fn the_narrow_sidebar_comes_back_scrolled_where_it_was() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = Screen::new(numbered_agent(scratch.path()));
    screen.resize(50, 14);
    for started in 1..=12 {
        screen.press('n');
        screen.wait_for(&format!("acme-home {started} "));
    }
    for _ in 0..9 {
        screen.press('k');
    }
    screen.press('j');
    screen.press('j');
    let before = screen.draw();

    screen.key(KeyCode::Enter, KeyModifiers::NONE);
    screen.key(KeyCode::Char('h'), KeyModifiers::CONTROL);

    let shown = screen.draw();
    assert_eq!(top_card(&shown), top_card(&before));
}

#[test]
fn a_terminal_too_short_for_one_card_shows_the_top_of_the_selected_one() {
    let mut screen = Screen::new(script("exit 3"));
    screen.press('n');
    screen.press('n');
    screen.wait_for(&format!("○ {} 2", directory()));

    screen.resize(120, 4);
    let shown = screen.draw();

    assert!(shown.contains(&format!("▌ ○ {} 2", directory())), "{shown}");
    assert!(shown.contains("exited 3"), "{shown}");
    assert!(!shown.contains(&format!("○ {} 1", directory())), "{shown}");
}

#[test]
fn the_narrow_layout_shows_the_same_cards_across_the_whole_width() {
    let mut screen = Screen::new(script("exit 3"));
    screen.press('n');
    screen.wait_for("exited 3");

    screen.resize(50, 20);
    let shown = screen.draw();

    let name = format!("○ {}", directory());
    assert!(shown.contains(&name), "{shown}");
    assert_eq!(below(&shown, &name), "exited 3");
}

#[test]
fn the_third_line_shows_the_branch_the_session_started_in() {
    let scratch = tempfile::tempdir().unwrap();
    let repository = repository(scratch.path(), "acme-api", "main");
    let mut screen = picked_in(&repository, "sleep 600");

    let shown = wait_for_third_line(&mut screen, "main");

    assert_eq!(third_line(&shown, "acme-api 1"), "main");
}

#[test]
fn a_lone_session_has_its_repositorys_heading_above_it() {
    let scratch = tempfile::tempdir().unwrap();
    let repository = repository(scratch.path(), "acme-api", "main");
    let mut screen = picked_in(&repository, "sleep 600");

    let shown = wait_for_third_line(&mut screen, "main");

    assert!(
        heading(&shown, "acme-api 1").starts_with("acme-api ─"),
        "{shown}"
    );
}

#[test]
fn a_session_outside_a_repository_has_its_folders_name_as_its_heading() {
    let scratch = tempfile::tempdir().unwrap();
    let folder = scratch.path().join("acme-notes");
    fs::create_dir_all(&folder).unwrap();
    let mut screen = picked_in(&folder, "sleep 600");

    let shown = screen.wait_until("the folder's heading", |shown| {
        heading(shown, "acme-notes 1").starts_with("acme-notes ─")
    });

    assert!(
        heading(&shown, "acme-notes 1").starts_with("acme-notes ─"),
        "{shown}"
    );
}

#[test]
fn the_third_line_follows_a_branch_switch() {
    let scratch = tempfile::tempdir().unwrap();
    let repository = repository(scratch.path(), "acme-api", "main");
    let mut screen = picked_in(&repository, "sleep 600");
    let before = wait_for_third_line(&mut screen, "main");
    assert_eq!(third_line(&before, "acme-api 1"), "main");

    fs::write(repository.join(".git/HEAD"), "ref: refs/heads/fix-login\n").unwrap();

    let shown = wait_for_third_line(&mut screen, "fix-login");
    assert_eq!(third_line(&shown, "acme-api 1"), "fix-login");
}

#[test]
fn an_exited_session_keeps_the_place_it_last_ran_in() {
    let scratch = tempfile::tempdir().unwrap();
    let repository = repository(scratch.path(), "acme-api", "main");
    let mut screen = picked_in(&repository, "exit 3");
    let before = screen.wait_until("the exit and the branch", |shown| {
        shown.contains("exited 3") && third_line(shown, "acme-api 1") == "main"
    });
    assert!(before.contains("exited 3"), "{before}");
    assert_eq!(third_line(&before, "acme-api 1"), "main");

    fs::write(repository.join(".git/HEAD"), "ref: refs/heads/fix-login\n").unwrap();
    sleep(Duration::from_millis(700));

    let shown = screen.draw();
    assert_eq!(third_line(&shown, "acme-api 1"), "main");
}

#[test]
fn the_third_line_draws_in_the_colours_the_app_was_given() {
    let scratch = tempfile::tempdir().unwrap();
    let repository = repository(scratch.path(), "acme-api", "main");
    let picker = script(&format!("printf '%s\\n' '{}'", repository.display()));
    let colors = Colors {
        repository: Color::Green,
        branch: Color::Yellow,
        pull_request: Color::Red,
    };
    let app = App::new(script("sleep 600"))
        .with_picker(Picker::Command(picker))
        .with_colors(colors);
    let mut screen = Screen::of(app);
    screen.press('n');

    let shown = wait_for_third_line(&mut screen, "main");

    let branch = column_of(&shown, 4, "main");
    assert_eq!(screen.cell(branch, 4).fg, Color::Yellow);
}

fn picked_in(directory: &Path, agent: &str) -> Screen {
    let picker = script(&format!("printf '%s\\n' '{}'", directory.display()));
    let mut screen = Screen::picking(script(agent), Picker::Command(picker));
    screen.press('n');
    screen
}

fn repository(parent: &Path, name: &str, branch: &str) -> PathBuf {
    let repository = parent.join(name);
    fs::create_dir_all(repository.join(".git")).unwrap();
    fs::write(
        repository.join(".git/HEAD"),
        format!("ref: refs/heads/{branch}\n"),
    )
    .unwrap();
    repository
}

fn wait_for_third_line(screen: &mut Screen, line: &str) -> String {
    screen.wait_until(line, |shown| third_line(shown, "acme-api 1") == line)
}

fn heading(shown: &str, title: &str) -> String {
    let lines: Vec<&str> = shown.lines().collect();
    lines
        .iter()
        .position(|line| line.contains(title))
        .and_then(|at| at.checked_sub(1))
        .map(|above| crate::inside(lines[above]).trim().to_string())
        .unwrap_or_default()
}

fn third_line(shown: &str, title: &str) -> String {
    let mut lines = shown.lines();
    lines.find(|line| line.contains(title));
    lines.next();
    crate::inside(lines.next().unwrap_or_default())
        .trim_end()
        .to_string()
}

fn top_card(shown: &str) -> String {
    crate::inside(shown.lines().nth(1).unwrap())
}
