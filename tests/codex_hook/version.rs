use std::time::Instant;

use harbour::agent::codex::hook;

use crate::timing::deadline;
use crate::{CODEX_SH, words};

#[test]
fn the_codex_version_the_hook_was_checked_against_is_supported() {
    assert_eq!(hook::supports("codex-cli 0.156.1"), Some(true));
}

#[test]
fn a_newer_codex_is_supported() {
    assert_eq!(hook::supports("codex-cli 0.157.0"), Some(true));
    assert_eq!(hook::supports("codex-cli 0.156.2\n"), Some(true));
    assert_eq!(hook::supports("codex-cli 1.0.0"), Some(true));
}

#[test]
fn an_older_codex_is_not_supported() {
    assert_eq!(hook::supports("codex-cli 0.156.0"), Some(false));
    assert_eq!(hook::supports("codex-cli 0.99.9"), Some(false));
}

#[test]
fn a_version_that_does_not_parse_is_unknown() {
    assert_eq!(hook::supports(""), None);
    assert_eq!(hook::supports("codex-cli"), None);
    assert_eq!(hook::supports("codex-cli 0.156"), None);
    assert_eq!(hook::supports("codex-cli acme"), None);
}

#[test]
fn the_first_version_shaped_word_is_the_version() {
    assert_eq!(
        hook::supports("codex-cli 0.157.0\nacme 0.1.0\n"),
        Some(true)
    );
    assert_eq!(
        hook::supports("codex-cli 0.150.0 (acme 1.0.0)"),
        Some(false)
    );
    assert_eq!(
        hook::supports("acme notice\ncodex-cli 0.157.0\n"),
        Some(true)
    );
}

#[test]
fn a_codex_that_prints_no_version_is_asked_again_later() {
    let command = words(&["/usr/bin/env", "ACME_CODEX_VERSION=acme", CODEX_SH]);

    assert_eq!(hook::version_known(&command), None);
}

#[test]
fn a_version_after_bytes_that_are_not_utf8_is_read() {
    let command = words(&["/usr/bin/env", "ACME_VERSION_NOT_UTF8=1", CODEX_SH]);

    assert_eq!(hook::version_known(&command), Some(true));
}

#[test]
fn the_version_is_asked_of_the_codex_the_card_runs() {
    let command = words(&[
        "env",
        "ACME=1",
        "/opt/acme/bin/codex",
        "--model",
        "acme-1",
        "fix it",
    ]);

    assert_eq!(
        hook::version_command(&command),
        Some(words(&[
            "env",
            "ACME=1",
            "/opt/acme/bin/codex",
            "--version"
        ]))
    );
}

#[test]
fn the_version_is_asked_past_a_variable_whose_path_ends_in_codex() {
    let command = words(&["env", "CODEX_HOME=/work/codex", "codex", "--search"]);

    assert_eq!(
        hook::version_command(&command),
        Some(words(&[
            "env",
            "CODEX_HOME=/work/codex",
            "codex",
            "--version"
        ]))
    );
}

#[test]
fn a_command_without_codex_has_no_version_to_ask() {
    assert_eq!(
        hook::version_command(&words(&["/bin/sh", "-c", "acme"])),
        None
    );
}

#[test]
fn a_supported_codex_is_found_by_running_it() {
    assert_eq!(
        hook::version_known(&words(&[CODEX_SH, "-c", "acme"])),
        Some(true)
    );
}

#[test]
fn a_codex_that_cannot_run_is_asked_again_later() {
    assert_eq!(hook::version_known(&words(&["/acme/missing/codex"])), None);
}

#[test]
fn a_pre_release_counts_as_its_release() {
    assert_eq!(hook::supports("codex-cli 0.157.0-alpha.2"), Some(true));
    assert_eq!(hook::supports("codex-cli 0.156.1+acme"), Some(true));
    assert_eq!(hook::supports("codex-cli 0.156.0-rc.1"), Some(false));
}

#[test]
fn an_older_codex_is_known_to_be_older_by_running_it() {
    let command = words(&["/usr/bin/env", "ACME_CODEX_VERSION=0.150.0", CODEX_SH]);

    assert_eq!(hook::version_known(&command), Some(false));
}

#[test]
fn a_command_without_codex_is_known_not_to_be_codex() {
    assert_eq!(
        hook::version_known(&words(&["/bin/sh", "-c", "acme"])),
        Some(false)
    );
}

#[test]
fn a_codex_that_does_not_answer_in_time_is_asked_again_later() {
    let scratch = tempfile::tempdir().unwrap();
    let marker = scratch.path().join("hung");
    let command = words(&[
        "/usr/bin/env",
        &format!("ACME_VERSION_HANG_ONCE={}", marker.display()),
        CODEX_SH,
    ]);
    let began = Instant::now();

    let known = hook::version_known(&command);

    assert_eq!(known, None);
    assert!(began.elapsed() < 2 * deadline());
}
