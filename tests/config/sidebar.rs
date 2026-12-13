use std::path::Path;

use harbour::card::Layout;
use harbour::config::Source;

use crate::{read_at, write_config};

const SIDEBAR: &str = "expected \"cards\" or \"compact\"";

#[test]
fn the_sidebar_draws_full_cards_by_default() {
    let home = tempfile::tempdir().unwrap();

    let config = read_at(home.path(), None).unwrap();

    assert_eq!(config.sidebar().value, Layout::Cards);
    assert_eq!(config.sidebar().source, Source::Default);
}

#[test]
fn the_file_makes_the_sidebar_compact() {
    let home = tempfile::tempdir().unwrap();
    write_config(home.path(), "sidebar = \"compact\"\n");

    let config = read_at(home.path(), None).unwrap();

    assert_eq!(config.sidebar().value, Layout::Compact);
    assert_eq!(config.sidebar().source, Source::File);
}

#[test]
fn the_file_can_name_full_cards() {
    let home = tempfile::tempdir().unwrap();
    write_config(home.path(), "sidebar = \"cards\"\n");

    let config = read_at(home.path(), None).unwrap();

    assert_eq!(config.sidebar().value, Layout::Cards);
    assert_eq!(config.sidebar().source, Source::File);
}

#[test]
fn a_sidebar_harbour_does_not_know_is_refused() {
    let home = tempfile::tempdir().unwrap();
    let path = write_config(home.path(), "hints = true\nsidebar = \"Compact\"\n");

    assert_eq!(
        refusal(home.path()),
        format!("{}:2: sidebar: {SIDEBAR}", path.display())
    );
}

#[test]
fn a_sidebar_given_as_a_boolean_is_refused() {
    let home = tempfile::tempdir().unwrap();
    let path = write_config(home.path(), "sidebar = true\n");

    assert_eq!(
        refusal(home.path()),
        format!("{}:1: sidebar: {SIDEBAR}", path.display())
    );
}

fn refusal(home: &Path) -> String {
    match read_at(home, None) {
        Ok(_) => "read without a refusal".to_string(),
        Err(refusal) => refusal.to_string(),
    }
}
