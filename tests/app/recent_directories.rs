use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Instant;

use crossterm::event::{KeyCode, KeyModifiers};
use harbour::new_session;

use crate::new_session::{both, line_with, mode, started};
use crate::{deadline, directory, home, in_order, settled};

#[test]
fn the_recent_directories_show_under_the_directory_most_recent_first() {
    let scratch = tempfile::tempdir().unwrap();
    let web = made(scratch.path(), "acme-web");
    let docs = made(scratch.path(), "acme-docs");
    let place = recent(scratch.path(), &[&web, &docs]);
    let mut screen = started(both().with_agent_place(Some(place)));

    screen.press('n');

    let shown = screen.wait_for(new_session::TITLE);
    assert!(
        in_order(&shown, &["l pick ›", "acme-web", "acme-docs", "claude"]),
        "{shown}"
    );
}

#[test]
fn a_recent_directory_that_no_longer_exists_is_left_out() {
    let scratch = tempfile::tempdir().unwrap();
    let web = made(scratch.path(), "acme-web");
    let gone = scratch.path().join("acme-gone");
    let place = recent(scratch.path(), &[&gone, &web]);
    let mut screen = started(both().with_agent_place(Some(place)));

    screen.press('n');

    let shown = screen.wait_for("acme-web");
    assert!(!shown.contains("acme-gone"), "{shown}");
}

#[test]
fn the_windows_own_directory_is_not_repeated_among_the_recent() {
    let scratch = tempfile::tempdir().unwrap();
    let web = made(scratch.path(), "acme-web");
    let place = recent(scratch.path(), &[&home(), &web]);
    let mut screen = started(both().with_agent_place(Some(place)));

    screen.press('n');

    let shown = screen.wait_for("acme-web");
    let rows = shown
        .lines()
        .filter(|line| line.contains("▸") && line.contains(&directory()))
        .count();
    assert_eq!(rows, 1, "{shown}");
}

#[test]
fn a_garbled_directories_file_means_none() {
    let scratch = tempfile::tempdir().unwrap();
    let web = made(scratch.path(), "acme-web");
    let place = scratch.path().join("agent");
    fs::write(
        scratch.path().join("directories"),
        format!("acme\n{}\n", web.display()),
    )
    .unwrap();
    let mut screen = started(both().with_agent_place(Some(place)));

    screen.press('n');

    let shown = screen.wait_for(new_session::TITLE);
    assert!(!shown.contains("acme-web"), "{shown}");
}

#[test]
fn j_and_k_move_through_the_recent_rows_between_the_directory_and_the_agents() {
    let scratch = tempfile::tempdir().unwrap();
    let web = made(scratch.path(), "acme-web");
    let place = recent(scratch.path(), &[&web]);
    let mut screen = started(both().with_agent_place(Some(place)));
    screen.press('n');
    screen.wait_for(new_session::TITLE);

    screen.press('j');
    let on_recent = screen.wait_until("the recent row focused", |shown| {
        line_with(shown, "acme-web").contains('❯')
    });
    screen.key(KeyCode::Down, KeyModifiers::NONE);
    let on_agents = screen.wait_for("h l");
    screen.key(KeyCode::BackTab, KeyModifiers::NONE);
    let back = screen.wait_until("the recent row focused again", |shown| {
        line_with(shown, "acme-web").contains('❯')
    });
    screen.press('k');
    let on_directory = screen.wait_for("l pick ›");

    assert!(!on_recent.contains("l pick ›"), "{on_recent}");
    assert!(
        !line_with(&on_agents, "acme-web").contains('❯'),
        "{on_agents}"
    );
    assert!(!back.contains("h l"), "{back}");
    assert!(
        !line_with(&on_directory, "acme-web").contains('❯'),
        "{on_directory}"
    );
}

#[test]
fn enter_on_a_recent_row_starts_the_chosen_agent_there() {
    let scratch = tempfile::tempdir().unwrap();
    let web = made(scratch.path(), "acme-web");
    let place = recent(scratch.path(), &[&web]);
    let mut screen = started(both().with_agent_place(Some(place)));
    screen.press('n');
    screen.wait_for(new_session::TITLE);
    screen.press('j');
    screen.wait_until("the recent row focused", |shown| {
        line_with(shown, "acme-web").contains('❯')
    });

    screen.key(KeyCode::Enter, KeyModifiers::NONE);

    let shown = screen.wait_for("acme-web 2");
    assert!(!shown.contains(new_session::TITLE), "{shown}");
}

#[test]
fn l_on_a_recent_row_does_nothing() {
    let scratch = tempfile::tempdir().unwrap();
    let web = made(scratch.path(), "acme-web");
    let place = recent(scratch.path(), &[&web]);
    let mut screen = started(both().with_agent_place(Some(place)));
    screen.press('n');
    screen.wait_for(new_session::TITLE);
    screen.press('j');
    screen.wait_until("the recent row focused", |shown| {
        line_with(shown, "acme-web").contains('❯')
    });

    screen.press('l');

    let shown = settled(&mut screen, |shown| !shown.contains(new_session::TITLE));
    assert!(shown.contains(new_session::TITLE), "{shown}");
    assert!(!shown.contains(&format!("{} 2", directory())), "{shown}");
}

#[test]
fn a_start_puts_its_directory_first_in_the_file_and_keeps_three() {
    let scratch = tempfile::tempdir().unwrap();
    let web = made(scratch.path(), "acme-web");
    let docs = made(scratch.path(), "acme-docs");
    let infra = made(scratch.path(), "acme-infra");
    let place = recent(scratch.path(), &[&web, &docs, &infra]);

    let _screen = started(both().with_agent_place(Some(place)));

    assert_eq!(
        fs::read_to_string(scratch.path().join("directories")).unwrap(),
        format!(
            "{}\n{}\n{}\n",
            home().display(),
            web.display(),
            docs.display()
        )
    );
}

#[test]
fn a_start_in_a_recent_directory_moves_it_first_without_repeating_it() {
    let scratch = tempfile::tempdir().unwrap();
    let web = made(scratch.path(), "acme-web");
    let place = recent(scratch.path(), &[&web, &home()]);

    let _screen = started(both().with_agent_place(Some(place)));

    assert_eq!(
        fs::read_to_string(scratch.path().join("directories")).unwrap(),
        format!("{}\n{}\n", home().display(), web.display())
    );
}

#[test]
fn the_first_start_writes_the_directories_file_in_a_private_folder() {
    let state = tempfile::tempdir().unwrap();
    let place = state.path().join("harbour/agent");

    let _screen = started(both().with_agent_place(Some(place.clone())));

    assert_eq!(
        fs::read_to_string(place.with_file_name("directories")).unwrap(),
        format!("{}\n", home().display())
    );
    assert_eq!(mode(place.parent().unwrap()), 0o700);
}

#[test]
fn a_screen_too_short_for_every_recent_row_shows_fewer() {
    let scratch = tempfile::tempdir().unwrap();
    let web = made(scratch.path(), "acme-web");
    let docs = made(scratch.path(), "acme-docs");
    let place = recent(scratch.path(), &[&web, &docs]);
    let mut screen = started(both().with_agent_place(Some(place)));
    screen.resize(120, 11);

    screen.press('n');

    let shown = screen.wait_for("acme-web");
    assert!(!shown.contains("acme-docs"), "{shown}");
}

#[test]
fn a_focused_recent_row_hidden_by_a_resize_leaves_enter_on_the_directory() {
    let scratch = tempfile::tempdir().unwrap();
    let web = made(scratch.path(), "acme-web");
    let docs = made(scratch.path(), "acme-docs");
    let place = recent(scratch.path(), &[&web, &docs]);
    let mut screen = started(both().with_agent_place(Some(place)));
    screen.press('n');
    screen.wait_for(new_session::TITLE);
    screen.press('j');
    screen.press('j');
    screen.wait_until("the second recent row focused", |shown| {
        line_with(shown, "acme-docs").contains('❯')
    });
    screen.resize(120, 11);

    screen.key(KeyCode::Enter, KeyModifiers::NONE);

    let shown = screen.wait_for(&format!("{} 2", directory()));
    assert!(!shown.contains("acme-docs 1"), "{shown}");
}

#[test]
fn a_slow_directory_check_does_not_hold_the_window_up() {
    let scratch = tempfile::tempdir().unwrap();
    let web = made(scratch.path(), "acme-web");
    let place = recent(scratch.path(), &[&web]);
    let mut screen = started(both().with_agent_place(Some(place)).with_directory_check(
        |directory: &Path| {
            thread::sleep(5 * deadline());
            directory.is_dir()
        },
    ));
    let before = Instant::now();

    screen.press('n');
    let shown = screen.wait_for(new_session::TITLE);

    assert!(before.elapsed() < deadline(), "{shown}");
    assert!(!shown.contains("acme-web"), "{shown}");
}

#[test]
fn a_focused_recent_row_hidden_by_a_resize_stays_unfocused_when_it_comes_back() {
    let scratch = tempfile::tempdir().unwrap();
    let web = made(scratch.path(), "acme-web");
    let docs = made(scratch.path(), "acme-docs");
    let place = recent(scratch.path(), &[&web, &docs]);
    let mut screen = started(both().with_agent_place(Some(place)));
    screen.press('n');
    screen.wait_for(new_session::TITLE);
    screen.press('j');
    screen.press('j');
    screen.wait_until("the second recent row focused", |shown| {
        line_with(shown, "acme-docs").contains('❯')
    });
    screen.resize(120, 11);
    screen.resize(120, 20);

    screen.key(KeyCode::Enter, KeyModifiers::NONE);

    let shown = screen.wait_for(&format!("{} 2", directory()));
    assert!(!shown.contains("acme-docs 1"), "{shown}");
}

fn made(parent: &Path, name: &str) -> PathBuf {
    let directory = parent.join(name);
    fs::create_dir(&directory).unwrap();
    directory
}

fn recent(state: &Path, directories: &[&Path]) -> PathBuf {
    let text: String = directories
        .iter()
        .map(|directory| format!("{}\n", directory.display()))
        .collect();
    fs::write(state.join("directories"), text).unwrap();
    state.join("agent")
}
