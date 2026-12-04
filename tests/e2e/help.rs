use harbour::help;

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

    let footer = text(&help::search_footer("zoom", 160));
    let zoom = help::KEYS[2].1[0].2;
    let started = help::KEYS[0].1[0].2;
    let screen = server.wait_for_screen_showing_without(footer.trim(), started);
    assert!(screen.contains(footer.trim()), "{screen}");
    assert!(screen.contains(zoom), "{screen}");
    assert!(!screen.contains(started), "{screen}");
}

fn text(line: &ratatui::text::Line) -> String {
    line.spans
        .iter()
        .map(|span| span.content.as_ref())
        .collect()
}
