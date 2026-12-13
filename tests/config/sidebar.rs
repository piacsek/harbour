use crate::{read_at, write_config};

const IGNORED: &str =
    "\nsidebar: ignored (the file's sidebar line); the compact sidebar is the only one\n";

#[test]
fn an_old_compact_sidebar_line_still_loads() {
    let home = tempfile::tempdir().unwrap();
    write_config(home.path(), "sidebar = \"compact\"\n");

    let config = read_at(home.path(), None);

    assert!(config.is_ok());
}

#[test]
fn an_old_cards_sidebar_line_still_loads() {
    let home = tempfile::tempdir().unwrap();
    write_config(home.path(), "sidebar = \"cards\"\n");

    let config = read_at(home.path(), None);

    assert!(config.is_ok());
}

#[test]
fn a_sidebar_line_of_any_type_is_ignored() {
    let home = tempfile::tempdir().unwrap();
    write_config(home.path(), "sidebar = true\n");

    let config = read_at(home.path(), None);

    assert!(config.is_ok());
}

#[test]
fn harbour_config_says_a_sidebar_line_is_ignored() {
    let home = tempfile::tempdir().unwrap();
    write_config(home.path(), "sidebar = \"compact\"\n");

    let report = read_at(home.path(), None).unwrap().report();

    assert!(report.contains(IGNORED), "{report}");
}

#[test]
fn harbour_config_names_no_sidebar_setting_without_the_line() {
    let home = tempfile::tempdir().unwrap();

    let report = read_at(home.path(), None).unwrap().report();

    assert!(!report.contains("\nsidebar "), "{report}");
    assert!(!report.contains("\nsidebar:"), "{report}");
}
