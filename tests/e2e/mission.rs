use harbour::keymap::Keymap;
use harbour::mission;
use harbour::state::Counts;
use ratatui::style::Color;
use ratatui::text::Line;

use crate::{Server, in_order, sidebar_name};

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

    let mark = text(&mission::sidebar_mark(&Line::default(), 160));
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

fn zoomed_footer(title: &str) -> String {
    text(&mission::zoom_footer(title, &Keymap::default(), 160))
}

fn text(line: &Line) -> String {
    line.spans
        .iter()
        .map(|span| span.content.as_ref())
        .collect()
}
