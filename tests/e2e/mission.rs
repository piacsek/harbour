use harbour::keymap::Keymap;
use harbour::mission;
use harbour::state::{Counts, State};
use harbour::tui::SESSION_COMMAND;
use harbour::zoom::Headline;
use ratatui::style::Color;
use ratatui::text::Line;

use crate::{Server, in_order, sidebar_name};

const BOXED_AGENT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/boxed-agent.sh");

#[test]
#[ignore]
fn the_prefix_then_m_in_the_demo_shows_every_session_as_a_tile() {
    let home = tempfile::tempdir().unwrap();
    let server = Server::start("mission", 160, 34);
    server.run(home.path(), &[], &["--demo"]);
    server.wait_for_screen("permission prompt");

    server.send_keys(&["C-/", "m"]);

    let heading = text(&mission::title(false, Color::Cyan, Counts::default(), 160));
    let footer = text(&mission::footer(160));
    let screen = server.wait_for_screen_all(&[
        &heading,
        &footer,
        "Fix the flaky retry test",
        "Do you want to proceed?",
    ]);
    assert!(screen.contains(&heading), "{screen}");
    assert!(screen.contains(&footer), "{screen}");
    assert!(screen.contains("Do you want to proceed?"), "{screen}");
    assert!(!screen.contains(&sidebar_name()), "{screen}");
}

#[test]
#[ignore]
fn the_demos_waiting_session_comes_first_and_s_switches_to_the_sidebars_order() {
    let home = tempfile::tempdir().unwrap();
    let server = Server::start("mission-order", 160, 34);
    server.run(home.path(), &[], &["--demo"]);
    server.wait_for_screen("permission prompt");

    server.send_keys(&["C-/", "m"]);
    let screen =
        server.wait_for_screen_all(&["Publish the acme-api crate", "Fix the flaky retry test"]);
    assert!(
        in_order(
            &screen,
            &["Publish the acme-api crate", "Fix the flaky retry test"]
        ),
        "{screen}"
    );

    server.send_keys(&["s"]);

    let sidebar = mission::Marks {
        sidebar: true,
        ..mission::Marks::default()
    };
    let mark = text(&mission::marks(
        &Line::default(),
        &sidebar,
        Color::Cyan,
        160,
    ));
    let screen = server.wait_for_screen(mark.trim_end());
    assert!(screen.contains(mark.trim_end()), "{screen}");
}

#[test]
#[ignore]
fn enter_zooms_the_demos_waiting_session_types_to_it_flips_and_goes_back() {
    let home = tempfile::tempdir().unwrap();
    let server = Server::start("mission-zoom", 160, 34);
    server.run(home.path(), &[], &["--demo"]);
    server.wait_for_screen("permission prompt");
    server.send_keys(&["C-/", "m"]);
    server.wait_for_screen("Publish the acme-api crate");

    server.send_keys(&["1", "Enter"]);
    let zoomed = zoomed_footer("Publish the acme-api crate");
    server.wait_for_screen(&zoomed);
    server.send_keys(&["acmetyped"]);
    server.wait_for_screen("acmetyped");
    server.send_keys(&["C-/", "l"]);
    server.wait_for_screen_showing_without("typing goes to", &zoomed);
    server.send_keys(&["C-/", "h"]);
    server.wait_for_screen(&zoomed);
    server.send_keys(&["C-/", "z"]);
    let grid = text(&mission::footer(160));
    server.wait_for_screen(&grid);
    server.send_keys(&["z"]);

    let screen = server.wait_for_screen_all(&[&zoomed, "acmetyped"]);
    assert!(screen.contains(&zoomed), "{screen}");
    assert!(screen.contains("acmetyped"), "{screen}");
    assert!(!screen.contains(&grid), "{screen}");
}

#[test]
#[ignore]
fn a_claude_code_tile_ends_above_its_input_box() {
    let home = tempfile::tempdir().unwrap();
    let server = Server::start("mission-crop", 160, 34);
    server.run(home.path(), &[(SESSION_COMMAND, BOXED_AGENT)], &[]);
    server.wait_for_screen("press n to start one");
    server.send_keys(&["n"]);
    server.wait_for_screen_all(&["acme answer", "acme prompt"]);

    server.send_keys(&["C-/", "m"]);

    let footer = text(&mission::footer(160));
    let screen = server.wait_for_screen_all(&[&footer, "acme answer"]);
    assert!(screen.contains("acme answer"), "{screen}");
    assert!(!screen.contains("acme prompt"), "{screen}");
}

#[test]
#[ignore]
fn w_in_the_demo_shows_only_the_waiting_session() {
    let home = tempfile::tempdir().unwrap();
    let server = Server::start("mission-waiting", 160, 34);
    server.run(home.path(), &[], &["--demo"]);
    server.wait_for_screen("permission prompt");
    server.send_keys(&["C-/", "m"]);
    server.wait_for_screen_all(&["Publish the acme-api crate", "Fix the flaky retry test"]);

    server.send_keys(&["w"]);

    let waiting = mission::Marks {
        waiting: true,
        ..mission::Marks::default()
    };
    let mark = text(&mission::marks(
        &Line::default(),
        &waiting,
        Color::Cyan,
        160,
    ));
    let screen =
        server.wait_for_screen_showing_without(mark.trim_end(), "Fix the flaky retry test");
    assert!(screen.contains("Publish the acme-api crate"), "{screen}");
}

#[test]
#[ignore]
fn slash_in_the_demo_filters_the_tiles_and_escape_clears_it() {
    let home = tempfile::tempdir().unwrap();
    let server = Server::start("mission-filter", 160, 34);
    server.run(home.path(), &[], &["--demo"]);
    server.wait_for_screen("permission prompt");
    server.send_keys(&["C-/", "m"]);
    server.wait_for_screen_all(&["Publish the acme-api crate", "Fix the flaky retry test"]);

    server.send_keys(&["/", "RETRY"]);
    let typed = text(&mission::typing("RETRY", 5, 0, 160).0);
    let screen = server.wait_for_screen_showing_without(&typed, "Publish the acme-api crate");
    assert!(screen.contains("Fix the flaky retry test"), "{screen}");

    server.send_keys(&["Escape"]);

    let screen =
        server.wait_for_screen_all(&["Publish the acme-api crate", "Fix the flaky retry test"]);
    assert!(!screen.contains(&typed), "{screen}");
}

#[test]
#[ignore]
fn brackets_in_the_demo_turn_the_pages_past_nine() {
    let home = tempfile::tempdir().unwrap();
    let server = Server::start("mission-pages", 160, 34);
    server.run(home.path(), &[], &["--demo"]);
    server.wait_for_screen("permission prompt");
    server.send_keys(&["C-/", "n", "Enter"]);
    server.send_keys(&["C-/", "n", "Enter"]);
    server.send_keys(&["C-/", "n", "Enter"]);
    server.send_keys(&["C-/", "m"]);
    let first = text(&mission::dots(0, 10));
    server.wait_for_screen_all(&[&first, "Publish the acme-api crate"]);

    server.send_keys(&["]"]);
    let second = text(&mission::dots(9, 10));
    server.wait_for_screen_showing_without(&second, "Publish the acme-api crate");

    server.send_keys(&["["]);

    let screen = server.wait_for_screen_all(&[&first, "Publish the acme-api crate"]);
    assert!(!screen.contains(&second), "{screen}");
}

#[test]
#[ignore]
fn small_tiles_in_the_demo_show_a_summary_in_place_of_the_screen() {
    let home = tempfile::tempdir().unwrap();
    let server = Server::start("mission-small", 80, 17);
    server.run(home.path(), &[], &["--demo"]);
    server.wait_for_screen("permission prompt");

    server.send_keys(&["C-/", "m"]);

    let waiting = Headline {
        state: State::Blocked,
        title: "Publish the acme-api crate".to_string(),
        repository: String::new(),
        branch: None,
        age: None,
    };
    let lines = mission::summary(&waiting, None, None, 24);
    let (title, state) = (text(&lines[0]), text(&lines[1]));
    let screen = server.wait_for_screen_all(&[&title, &state]);
    assert!(in_order(&screen, &[&title, &state]), "{screen}");
    assert!(!screen.contains("Do you want to proceed?"), "{screen}");
}

fn zoomed_footer(title: &str) -> String {
    text(&mission::zoom_footer(title, &Keymap::default(), 160))
}

fn text(line: &Line) -> String {
    line.spans
        .iter()
        .map(|span| span.content.as_ref())
        .collect()
}
