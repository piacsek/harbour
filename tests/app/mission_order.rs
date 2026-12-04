use std::fs;
use std::path::Path;

use crossterm::event::{KeyCode, KeyModifiers};
use harbour::app::App;
use harbour::mission::{Marks, marks, title};
use harbour::state::{Counts, State};
use ratatui::style::Color;
use ratatui::text::Line;

use crate::{Screen, in_order, label, mission, needs_a_terminal, script, text, zoomed_footer};

#[test]
fn a_waiting_session_takes_the_first_tile() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = waiting_sessions(scratch.path(), 3);
    wait(scratch.path(), 3);

    mission(&mut screen);

    let shown = screen.wait_for(&label(1, State::Blocked, "acme-home 3"));
    assert!(
        in_order(
            &shown,
            &[
                &label(1, State::Blocked, "acme-home 3"),
                &label(2, State::Unknown, "acme-home 1"),
            ]
        ),
        "{shown}"
    );
    assert!(
        shown.contains(&label(3, State::Unknown, "acme-home 2")),
        "{shown}"
    );
}

#[test]
fn a_digit_selects_the_tile_shown_with_its_number() {
    needs_a_terminal();
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = waiting_sessions(scratch.path(), 3);
    wait(scratch.path(), 3);
    mission(&mut screen);
    screen.wait_for(&label(1, State::Blocked, "acme-home 3"));

    screen.press('1');
    screen.key(KeyCode::Enter, KeyModifiers::NONE);
    screen.type_text("hi\r");

    let shown = screen.wait_for("acme agent 3 got: hi");
    assert!(shown.contains("acme agent 3 got: hi"), "{shown}");
}

#[test]
fn the_selection_stays_on_its_session_when_another_starts_waiting() {
    needs_a_terminal();
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = waiting_sessions(scratch.path(), 3);
    mission(&mut screen);
    screen.press('1');

    wait(scratch.path(), 2);
    screen.wait_for(&label(1, State::Blocked, "acme-home 2"));
    screen.key(KeyCode::Enter, KeyModifiers::NONE);
    screen.type_text("hi\r");

    let shown = screen.wait_for("acme agent 1 got: hi");
    assert!(shown.contains("acme agent 1 got: hi"), "{shown}");
}

#[test]
fn s_switches_to_the_sidebars_order_and_says_so_on_the_title_row() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = waiting_sessions(scratch.path(), 3);
    wait(scratch.path(), 3);
    mission(&mut screen);
    screen.wait_for(&label(1, State::Blocked, "acme-home 3"));

    screen.press('s');

    let shown = screen.draw();
    let top = shown.lines().next().unwrap_or_default();
    assert!(top.contains(&text(&sidebar_mark())), "{shown}");
    assert!(
        shown.contains(&label(1, State::Unknown, "acme-home 1")),
        "{shown}"
    );
    assert!(
        shown.contains(&label(3, State::Blocked, "acme-home 3")),
        "{shown}"
    );
}

#[test]
fn s_again_puts_the_waiting_sessions_first() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = waiting_sessions(scratch.path(), 3);
    wait(scratch.path(), 3);
    mission(&mut screen);
    screen.wait_for(&label(1, State::Blocked, "acme-home 3"));

    screen.press('s');
    screen.press('s');

    let shown = screen.draw();
    let top = shown.lines().next().unwrap_or_default();
    assert!(!top.contains(&text(&sidebar_mark())), "{shown}");
    assert!(
        shown.contains(&label(1, State::Blocked, "acme-home 3")),
        "{shown}"
    );
}

#[test]
fn the_prefix_then_a_digit_opens_the_tile_shown_with_that_number() {
    needs_a_terminal();
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = waiting_sessions(scratch.path(), 3);
    wait(scratch.path(), 3);
    mission(&mut screen);
    screen.wait_for(&label(1, State::Blocked, "acme-home 3"));

    screen.prefixed('1');
    screen.type_text("hi\r");

    let shown = screen.wait_for("acme agent 3 got: hi");
    assert!(shown.contains("acme agent 3 got: hi"), "{shown}");
}

#[test]
fn the_prefix_then_9_opens_the_last_tile_shown() {
    needs_a_terminal();
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = waiting_sessions(scratch.path(), 3);
    wait(scratch.path(), 3);
    mission(&mut screen);
    screen.wait_for(&label(1, State::Blocked, "acme-home 3"));

    screen.prefixed('9');
    screen.type_text("hi\r");

    let shown = screen.wait_for("acme agent 2 got: hi");
    assert!(shown.contains("acme agent 2 got: hi"), "{shown}");
}

#[test]
fn mission_control_opens_on_a_selected_waiting_card_past_the_sidebars_ninth_place() {
    needs_a_terminal();
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = waiting_sessions(scratch.path(), 11);
    wait(scratch.path(), 10);
    wait(scratch.path(), 11);
    mission(&mut screen);
    screen.wait_for_all(&[
        &label(1, State::Blocked, "acme-home 10"),
        &label(2, State::Blocked, "acme-home 11"),
    ]);
    mission(&mut screen);

    mission(&mut screen);
    screen.key(KeyCode::Enter, KeyModifiers::NONE);
    screen.type_text("hi\r");

    let shown = screen.wait_for("acme agent 11 got: hi");
    assert!(shown.contains("acme agent 11 got: hi"), "{shown}");
}

#[test]
fn a_zoomed_session_pushed_to_the_next_page_stays_zoomed_with_that_pages_chips() {
    needs_a_terminal();
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = waiting_sessions(scratch.path(), 10);
    mission(&mut screen);
    screen.press('[');
    screen.press('9');
    screen.press('z');
    screen.wait_for(&zoomed_footer("acme-home 9"));

    wait(scratch.path(), 10);
    let counts = Counts {
        blocked: 1,
        unknown: 9,
        ..Counts::default()
    };
    screen.wait_for(&text(&title(false, Color::Cyan, counts, 120)));
    screen.type_text("hi\r");

    let shown = screen.wait_for("acme agent 9 got: hi");
    let strip_row = shown.lines().nth(18).unwrap_or_default();
    assert!(strip_row.contains("acme-home 9]"), "{shown}");
    assert!(!strip_row.contains("acme-home 8"), "{shown}");
    assert!(shown.contains(&zoomed_footer("acme-home 9")), "{shown}");
}

pub(crate) fn waiting_sessions(scratch: &Path, count: usize) -> Screen {
    let registry = scratch.join("registry");
    fs::create_dir(&registry).unwrap();
    let mut screen =
        Screen::of(App::new(waiting_agent(scratch, &registry)).with_registry(registry));
    for n in 1..=count {
        screen.press('n');
        screen.wait_for(&format!("acme agent {n}"));
    }
    screen
}

pub(crate) fn wait(scratch: &Path, number: usize) {
    fs::write(scratch.join(format!("wait-{number}")), "").unwrap();
}

fn waiting_agent(scratch: &Path, registry: &Path) -> Vec<String> {
    let count = scratch.join("count");
    script(&format!(
        "n=$(($(cat '{count}' 2>/dev/null || echo 0) + 1)); echo $n > '{count}'; \
         ( while [ ! -e '{scratch}/wait-'$n ]; do sleep 0.05; done; \
           printf '%s' '{{\"status\":\"waiting\"}}' > '{registry}'/$$.json ) & \
         echo \"acme agent $n\"; \
         while read -r line; do echo \"acme agent $n got: $line\"; done; exec sleep 600",
        count = count.display(),
        scratch = scratch.display(),
        registry = registry.display()
    ))
}

fn sidebar_mark() -> Line<'static> {
    let sidebar = Marks {
        sidebar: true,
        ..Marks::default()
    };
    marks(&Line::default(), &sidebar, Color::Cyan, 120)
}
