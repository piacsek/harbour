use std::ffi::OsString;

use harbour::config::Source;

use crate::{read_at, read_with, words, write_config};

const FILE: &str = "editor = [\"nvim\", \"--clean\"]\npicker = [\"/opt/acme/pick\", \"--dirs\"]\nsession_command = [\"claude\", \"--model\", \"acme\"]\n";

#[test]
fn the_editor_variable_outranks_the_file() {
    let home = tempfile::tempdir().unwrap();
    write_config(home.path(), FILE);

    let config = read_with(home.path(), &[("HARBOUR_EDITOR", "/opt/acme/vim")]);

    assert_eq!(config.editor().value, vec![OsString::from("/opt/acme/vim")]);
    assert_eq!(config.editor().source, Source::Variable("HARBOUR_EDITOR"));
}

#[test]
fn the_picker_variable_outranks_the_file() {
    let home = tempfile::tempdir().unwrap();
    write_config(home.path(), FILE);

    let config = read_with(home.path(), &[("HARBOUR_DIR_PICKER", "acme-pick")]);

    assert_eq!(config.picker().value, words(&["acme-pick"]));
    assert_eq!(
        config.picker().source,
        Source::Variable("HARBOUR_DIR_PICKER")
    );
}

#[test]
fn the_session_command_variable_outranks_the_file() {
    let home = tempfile::tempdir().unwrap();
    write_config(home.path(), FILE);

    let config = read_with(home.path(), &[("HARBOUR_SESSION_COMMAND", "acme-agent")]);

    assert_eq!(config.session_command().value, words(&["acme-agent"]));
    assert_eq!(
        config.session_command().source,
        Source::Variable("HARBOUR_SESSION_COMMAND")
    );
}

#[test]
fn a_variable_outranks_the_default() {
    let home = tempfile::tempdir().unwrap();

    let config = read_with(home.path(), &[("HARBOUR_EDITOR", "acme-vim")]);

    assert_eq!(config.editor().value, vec![OsString::from("acme-vim")]);
    assert_eq!(config.editor().source, Source::Variable("HARBOUR_EDITOR"));
}

#[test]
fn a_variable_keeps_a_relative_path_as_it_did() {
    let home = tempfile::tempdir().unwrap();

    let config = read_with(home.path(), &[("HARBOUR_DIR_PICKER", "bin/acme-pick")]);

    assert_eq!(config.picker().value, words(&["bin/acme-pick"]));
}

#[test]
fn an_empty_variable_falls_through_to_the_file() {
    let home = tempfile::tempdir().unwrap();
    write_config(home.path(), FILE);

    let config = read_with(
        home.path(),
        &[
            ("HARBOUR_EDITOR", ""),
            ("HARBOUR_DIR_PICKER", ""),
            ("HARBOUR_SESSION_COMMAND", ""),
        ],
    );

    assert_eq!(config.editor().source, Source::File);
    assert_eq!(config.picker().source, Source::File);
    assert_eq!(config.session_command().source, Source::File);
}

#[test]
fn an_empty_session_command_variable_runs_claude() {
    let home = tempfile::tempdir().unwrap();

    let config = read_with(home.path(), &[("HARBOUR_SESSION_COMMAND", "")]);

    assert_eq!(config.session_command().value, words(&["claude"]));
    assert_eq!(config.session_command().source, Source::Default);
}

#[test]
fn a_variable_does_not_hide_a_bad_file() {
    let home = tempfile::tempdir().unwrap();
    write_config(home.path(), "editor = \"nvim\"\n");

    let refused = harbour::config::Config::read(|name| match name {
        "HOME" => Some(home.path().as_os_str().to_owned()),
        "HARBOUR_EDITOR" => Some(OsString::from("acme-vim")),
        _ => None,
    });

    assert!(refused.is_err());
}

#[test]
fn the_log_is_on_by_default() {
    let home = tempfile::tempdir().unwrap();

    let config = read_at(home.path(), None).unwrap();

    assert!(config.log().value);
    assert_eq!(config.log().source, Source::Default);
}

#[test]
fn an_empty_log_variable_leaves_the_log_on_by_default() {
    let home = tempfile::tempdir().unwrap();

    let config = read_with(home.path(), &[("HARBOUR_LOG", "")]);

    assert!(config.log().value);
    assert_eq!(config.log().source, Source::Default);
}

#[test]
fn the_log_variable_set_to_off_turns_the_log_off() {
    let home = tempfile::tempdir().unwrap();

    let config = read_with(home.path(), &[("HARBOUR_LOG", "off")]);

    assert!(!config.log().value);
    assert_eq!(config.log().source, Source::Variable("HARBOUR_LOG"));
}

#[test]
fn the_log_variable_set_to_0_turns_the_log_off() {
    let home = tempfile::tempdir().unwrap();

    let config = read_with(home.path(), &[("HARBOUR_LOG", "0")]);

    assert!(!config.log().value);
}

#[test]
fn the_log_variable_reads_off_in_any_case() {
    let home = tempfile::tempdir().unwrap();

    let config = read_with(home.path(), &[("HARBOUR_LOG", "OFF")]);

    assert!(!config.log().value);
}

#[test]
fn the_log_variable_set_to_anything_else_keeps_the_log_on() {
    let home = tempfile::tempdir().unwrap();

    let config = read_with(home.path(), &[("HARBOUR_LOG", "1")]);

    assert!(config.log().value);
    assert_eq!(config.log().source, Source::Variable("HARBOUR_LOG"));
}

#[test]
fn the_report_says_the_log_is_on_by_default() {
    let home = tempfile::tempdir().unwrap();

    let report = read_at(home.path(), None).unwrap().report();

    assert!(report.contains("\nlog = on  (default)\n"), "{report}");
}

#[test]
fn the_report_says_the_variable_turned_the_log_off() {
    let home = tempfile::tempdir().unwrap();

    let report = read_with(home.path(), &[("HARBOUR_LOG", "off")]).report();

    assert!(
        report.contains("\nlog = off  (variable HARBOUR_LOG)\n"),
        "{report}"
    );
}
