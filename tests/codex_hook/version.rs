use std::time::Instant;

use harbour::agent::codex::hook;

use crate::timing::deadline;
use crate::{CODEX_SH, words};

#[test]
fn the_codex_version_the_hook_was_checked_against_is_supported() {
    assert!(hook::supports("codex-cli 0.156.1"));
}

#[test]
fn a_newer_codex_is_supported() {
    assert!(hook::supports("codex-cli 0.157.0"));
    assert!(hook::supports("codex-cli 0.156.2\n"));
    assert!(hook::supports("codex-cli 1.0.0"));
}

#[test]
fn an_older_codex_is_not_supported() {
    assert!(!hook::supports("codex-cli 0.156.0"));
    assert!(!hook::supports("codex-cli 0.99.9"));
}

#[test]
fn a_version_that_does_not_parse_is_not_supported() {
    assert!(!hook::supports(""));
    assert!(!hook::supports("codex-cli"));
    assert!(!hook::supports("codex-cli 0.156"));
    assert!(!hook::supports("codex-cli acme"));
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
    assert!(hook::supports("codex-cli 0.157.0-alpha.2"));
    assert!(hook::supports("codex-cli 0.156.1+acme"));
    assert!(!hook::supports("codex-cli 0.156.0-rc.1"));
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
