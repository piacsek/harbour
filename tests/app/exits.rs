use crossterm::event::{KeyCode, KeyModifiers};
use ratatui::style::{Color, Modifier};

use crate::{
    Screen, below, directory, focused, needs_a_terminal, pane_corner, region, script, sidebar_name,
    unfocused,
};

#[test]
fn a_session_that_exited_with_zero_shows_a_hollow_dot_and_exited() {
    let mut screen = Screen::new(script("echo 'acme agent done'; exit 0"));
    screen.press('n');

    let shown = screen.wait_for("exited");

    assert_eq!(below(&shown, &format!("○ {} 1", directory())), "exited");
}

#[test]
fn a_session_that_exited_with_a_code_shows_the_code() {
    let mut screen = Screen::new(script("exit 3"));
    screen.press('n');

    let shown = screen.wait_for("exited 3");

    assert_eq!(below(&shown, &format!("○ {} 1", directory())), "exited 3");
}

#[test]
fn a_session_killed_by_a_signal_shows_the_signal() {
    let mut screen = Screen::new(script("kill -9 $$"));
    screen.press('n');

    let shown = screen.wait_for("Killed");

    assert!(shown.contains("exited (Killed"), "{shown}");
}

#[test]
fn an_exited_session_keeps_its_last_screen_dimmed() {
    let mut screen = Screen::new(script("echo 'acme agent done'; exit 0"));
    screen.press('n');
    let shown = screen.wait_for_all(&["exited", "acme agent done"]);

    assert!(shown.contains("acme agent done"), "{shown}");
    let cell = &screen.terminal.backend().buffer()[(pane_corner(&shown) + 1, 1)];
    assert_eq!(cell.symbol(), "a");
    assert!(cell.modifier.contains(Modifier::DIM));
}

#[test]
fn a_session_that_exits_while_its_pane_has_focus_gives_the_focus_to_the_sidebar() {
    needs_a_terminal();
    let mut screen = Screen::new(script("read -r line; exit 0"));
    screen.press('n');
    screen.key(KeyCode::Enter, KeyModifiers::NONE);

    screen.type_text("bye\r");
    let shown = screen.wait_for("exited");

    let pane = pane_corner(&shown);
    assert!(focused(screen.cell(0, 0).symbol()));
    assert_eq!(screen.cell(0, 0).fg, Color::Cyan);
    assert!(unfocused(screen.cell(pane, 0).symbol()));
}

#[test]
fn a_command_that_cannot_start_adds_no_row_and_names_the_command() {
    let mut screen = Screen::new(vec!["acme-agent-missing".to_string()]);
    screen.press('n');

    let shown = screen.draw();

    assert!(
        shown.contains("Could not start acme-agent-missing"),
        "{shown}"
    );
    assert!(!shown.contains(&format!("{} 1", directory())), "{shown}");
}

#[test]
fn a_command_that_cannot_start_is_named_while_other_sessions_run() {
    let scratch = tempfile::tempdir().unwrap();
    let agent = scratch.path().join("acme-agent");
    std::os::unix::fs::symlink("/bin/sh", &agent).unwrap();
    let mut screen = Screen::new(vec![agent.to_string_lossy().into_owned()]);
    screen.press('n');
    screen.wait_for(&format!("{} 1", directory()));
    std::fs::remove_file(&agent).unwrap();

    screen.press('n');

    let shown = screen.draw();
    assert!(shown.contains("Could not start"), "{shown}");
}

#[test]
fn a_command_that_cannot_start_is_named_on_a_narrow_terminal() {
    let mut screen = Screen::new(vec!["acme-agent-missing".to_string()]);
    screen.resize(50, 20);

    screen.press('n');

    let shown = screen.draw();
    assert!(shown.contains("Could not start"), "{shown}");
}

#[test]
fn a_start_that_works_clears_the_failure() {
    let scratch = tempfile::tempdir().unwrap();
    let agent = scratch.path().join("acme-agent");
    let mut screen = Screen::new(vec![agent.to_string_lossy().into_owned()]);
    screen.press('n');
    std::os::unix::fs::symlink("/bin/sh", &agent).unwrap();

    screen.press('n');

    let shown = screen.wait_for(&format!("{} 1", directory()));
    assert!(!shown.contains("Could not start"), "{shown}");
}

#[test]
fn a_long_command_that_cannot_start_is_named_in_full_in_the_pane() {
    let command = format!("/acme/{}acme-agent-tail", "deep/".repeat(20));
    let mut screen = Screen::new(vec![command]);

    screen.press('n');

    let pane = region(&screen.draw(), 41, 78).replace('\n', "");
    assert!(pane.contains("acme-agent-tail"), "{pane}");
}

#[test]
fn a_command_of_wide_characters_that_cannot_start_is_named_in_full_in_the_sidebar() {
    let command = format!("/acme/{}-tail", "東京大阪".repeat(15));
    let mut screen = Screen::new(vec![command.clone()]);

    screen.press('n');

    let sidebar: String = region(&screen.draw(), 1, 38)
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    assert!(sidebar.contains(&command), "{sidebar}");
}

#[test]
fn a_command_that_cannot_start_names_the_cause() {
    needs_a_terminal();
    let scratch = tempfile::tempdir().unwrap();
    let agent = scratch.path().join("acme-agent");
    std::fs::write(&agent, "not a program").unwrap();
    let mut screen = Screen::new(vec![agent.to_string_lossy().into_owned()]);
    screen.resize(400, 20);

    screen.press('n');

    let shown = screen.draw();
    assert!(shown.contains("not executable"), "{shown}");
    assert!(!shown.contains("PATH"), "{shown}");
}

#[test]
fn the_next_key_after_the_focused_session_exits_reaches_the_sidebar() {
    needs_a_terminal();
    let mut screen = Screen::new(script("read -r line; exit 0"));
    screen.press('n');
    screen.key(KeyCode::Enter, KeyModifiers::NONE);
    screen.type_text("bye\r");
    screen.wait_for("exited");

    screen.press('n');

    let row = format!("{} 2", directory());
    let shown = screen.wait_for(&row);
    assert!(shown.contains(&row), "{shown}");
    assert!(shown.contains(&format!("○ {} 1", directory())), "{shown}");
}

#[test]
fn enter_on_an_exited_session_with_nothing_to_resume_leaves_the_keys_on_the_sidebar() {
    let mut screen = Screen::new(script("exit 0"));
    screen.press('n');
    screen.wait_for("exited");

    screen.key(KeyCode::Enter, KeyModifiers::NONE);
    screen.draw();
    screen.press('n');

    let row = format!("{} 2", directory());
    let shown = screen.wait_for(&row);
    assert!(shown.contains(&row), "{shown}");
}

#[test]
fn a_session_that_exits_in_the_background_leaves_the_keys_with_the_focused_one() {
    needs_a_terminal();
    let scratch = tempfile::tempdir().unwrap();
    let stop = scratch.path().join("stop");
    let count = scratch.path().join("count");
    let mut screen = Screen::new(script(&format!(
        "if [ ! -e '{count}' ]; then : > '{count}'; echo 'acme agent 1'; \
         while [ ! -e '{stop}' ]; do sleep 0.05; done; exit 0; fi; \
         echo 'acme agent 2'; while read -r line; do echo \"acme agent 2 got: $line\"; done",
        count = count.display(),
        stop = stop.display()
    )));
    screen.press('n');
    screen.wait_for("acme agent 1");
    screen.press('n');
    screen.wait_for("acme agent 2");
    screen.key(KeyCode::Enter, KeyModifiers::NONE);

    std::fs::write(&stop, "").unwrap();
    screen.wait_for(&format!("○ {} 1", directory()));
    screen.type_text("hi\r");

    let shown = screen.wait_for("acme agent 2 got: hi");
    assert!(shown.contains("acme agent 2 got: hi"), "{shown}");
}

#[test]
fn a_session_that_exits_with_zero_on_a_narrow_terminal_shows_the_sidebar() {
    needs_a_terminal();
    let mut screen = Screen::new(script("echo 'acme agent up'; read -r line; exit 0"));
    screen.resize(50, 20);
    screen.press('n');
    screen.key(KeyCode::Enter, KeyModifiers::NONE);
    screen.wait_for("acme agent up");

    screen.type_text("bye\r");

    let shown = screen.wait_for("exited");
    assert!(shown.contains(&sidebar_name()), "{shown}");
    assert!(!shown.contains("acme agent up"), "{shown}");
}

#[test]
fn a_session_that_fails_on_a_narrow_terminal_keeps_its_last_screen_until_the_next_key() {
    needs_a_terminal();
    let mut screen = Screen::new(script(
        "echo 'acme agent up'; read -r line; echo 'acme agent failed'; exit 3",
    ));
    screen.resize(50, 20);
    screen.press('n');
    screen.key(KeyCode::Enter, KeyModifiers::NONE);
    screen.wait_for("acme agent up");

    screen.type_text("bye\r");

    screen.wait_for("acme agent failed");
    let shown = screen.wait_for_stable();
    assert!(shown.contains("acme agent failed"), "{shown}");
    screen.press('j');
    let back = screen.wait_for("exited 3");
    assert!(back.contains(&sidebar_name()), "{back}");
}

#[test]
fn enter_on_a_narrow_terminal_shows_the_last_screen_of_an_exited_session() {
    let mut screen = Screen::new(script("echo 'acme agent failed'; exit 3"));
    screen.resize(50, 20);
    screen.press('n');
    screen.wait_for("exited 3");

    screen.key(KeyCode::Enter, KeyModifiers::NONE);

    let shown = screen.wait_for("acme agent failed");
    assert!(shown.contains("acme agent failed"), "{shown}");
    screen.key(KeyCode::Char('h'), KeyModifiers::CONTROL);
    let back = screen.wait_for("exited 3");
    assert!(back.contains("exited 3"), "{back}");
}

#[test]
fn a_key_over_the_last_screen_of_an_exited_session_on_a_narrow_terminal_acts_on_the_sidebar() {
    let mut screen = Screen::new(script("echo 'acme agent failed'; exit 3"));
    screen.resize(50, 20);
    screen.press('n');
    screen.wait_for("exited 3");
    screen.key(KeyCode::Enter, KeyModifiers::NONE);
    screen.wait_for("acme agent failed");

    screen.press('x');

    let shown = screen.wait_for("No session yet");
    assert!(shown.contains("No session yet"), "{shown}");
}
