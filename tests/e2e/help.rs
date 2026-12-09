use harbour::{demo, footer, help};

use crate::Server;

#[test]
#[ignore]
fn typing_in_the_demos_help_narrows_it_to_the_matching_actions() {
    let home = tempfile::tempdir().unwrap();
    let server = Server::start("help-search", 160, 34);
    server.run(home.path(), &[], &["--demo"]);
    server.wait_for_screen("permission prompt");
    server.send_keys(&["C-/", "?"]);
    server.wait_for_screen(help::TITLE.trim());

    server.send_keys(&["z", "o", "o", "m"]);

    let footer = text(&help::search_footer("zoom", 4, 0, 160).0);
    let zoom = help::KEYS[2].1[0].2;
    let started = help::KEYS[0].1[0].2;
    let screen = server.wait_for_screen_showing_without(footer.trim(), started);
    assert!(screen.contains(footer.trim()), "{screen}");
    assert!(screen.contains(zoom), "{screen}");
    assert!(!screen.contains(started), "{screen}");
}

#[test]
#[ignore]
fn the_demo_offers_a_newer_release_on_the_sidebar_and_in_the_help() {
    let home = tempfile::tempdir().unwrap();
    let server = Server::start("update-notice", 160, 34);
    server.run(home.path(), &[], &["--demo"]);
    let newer = demo::update(env!("CARGO_PKG_VERSION"));
    let arrowed = format!("{} \u{2191}", footer::version(&newer));
    server.wait_for_screen(&arrowed);

    server.send_keys(&["C-/", "?"]);

    let upgrade = help::upgrade(
        env!("CARGO_PKG_VERSION"),
        &newer,
        ratatui::style::Color::Cyan,
        160,
    );
    let screen = server.wait_for_screen(text(&upgrade[1]).trim());
    assert!(screen.contains(text(&upgrade[1]).trim()), "{screen}");
}

fn text(line: &ratatui::text::Line) -> String {
    line.spans
        .iter()
        .map(|span| span.content.as_ref())
        .collect()
}
