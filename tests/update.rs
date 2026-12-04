use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use harbour::update::{LATEST, Update, check, checks, latest, newer};

#[path = "support/timing.rs"]
mod timing;

use timing::deadline;

const ANSWER: &str = r#"{"url":"https://api.github.com/repos/acme/harbour/releases/1","tag_name":"v0.42.0","name":"v0.42.0"}"#;
const DAY: Duration = Duration::from_secs(24 * 60 * 60);

#[test]
fn a_greater_patch_is_newer() {
    assert_eq!(newer("0.41.2", "v0.41.3"), Some("0.41.3".to_string()));
}

#[test]
fn a_greater_minor_is_newer() {
    assert_eq!(newer("0.41.2", "v0.42.0"), Some("0.42.0".to_string()));
}

#[test]
fn a_greater_major_is_newer() {
    assert_eq!(newer("0.41.2", "v1.0.0"), Some("1.0.0".to_string()));
}

#[test]
fn a_tag_without_a_v_is_read_too() {
    assert_eq!(newer("0.41.2", "0.42.0"), Some("0.42.0".to_string()));
}

#[test]
fn versions_compare_by_number_not_text() {
    assert_eq!(newer("0.9.0", "v0.10.0"), Some("0.10.0".to_string()));
}

#[test]
fn the_same_version_is_not_newer() {
    assert_eq!(newer("0.41.2", "v0.41.2"), None);
}

#[test]
fn an_older_version_is_not_newer() {
    assert_eq!(newer("0.41.2", "v0.40.9"), None);
}

#[test]
fn a_pre_release_is_not_a_version() {
    assert_eq!(newer("0.41.2", "v0.42.0-rc.1"), None);
}

#[test]
fn a_tag_of_two_parts_is_not_a_version() {
    assert_eq!(newer("0.41.2", "v0.42"), None);
}

#[test]
fn a_tag_of_four_parts_is_not_a_version() {
    assert_eq!(newer("0.41.2", "v0.42.0.1"), None);
}

#[test]
fn a_tag_with_an_empty_part_is_not_a_version() {
    assert_eq!(newer("0.41.2", "v0..1"), None);
}

#[test]
fn a_tag_with_a_sign_is_not_a_version() {
    assert_eq!(newer("0.41.2", "v0.+42.0"), None);
}

#[test]
fn a_word_is_not_a_version() {
    assert_eq!(newer("0.41.2", "latest"), None);
}

#[test]
fn a_running_version_that_does_not_parse_sees_nothing_newer() {
    assert_eq!(newer("dev", "v0.42.0"), None);
}

#[test]
fn the_request_gives_the_answers_tag() {
    let scratch = tempfile::tempdir().unwrap();

    let tag = latest(
        &answering(ANSWER),
        Some(&scratch.path().join("update")),
        now(),
    );

    assert_eq!(tag, Some("v0.42.0".to_string()));
}

#[test]
fn the_request_asks_github_for_the_latest_release_within_five_seconds_ignoring_curlrc() {
    let scratch = tempfile::tempdir().unwrap();
    let asked = scratch.path().join("asked");

    latest(
        &recording(&asked),
        Some(&scratch.path().join("update")),
        now(),
    );

    assert_eq!(
        fs::read_to_string(&asked).unwrap(),
        format!("-q -fsS --max-time 5 {LATEST}\n")
    );
}

#[test]
fn the_url_names_harbours_own_releases() {
    assert_eq!(
        LATEST,
        "https://api.github.com/repos/piacsek/harbour/releases/latest"
    );
}

#[test]
fn the_answer_and_its_time_are_cached() {
    let scratch = tempfile::tempdir().unwrap();
    let cache = scratch.path().join("update");

    latest(&answering(ANSWER), Some(&cache), now());

    assert_eq!(
        fs::read_to_string(&cache).unwrap(),
        format!("v0.42.0\n{}\n", seconds(now()))
    );
}

#[test]
fn a_missing_state_folder_is_made_private() {
    let scratch = tempfile::tempdir().unwrap();
    let folder = scratch.path().join("state/harbour");

    latest(&answering(ANSWER), Some(&folder.join("update")), now());

    assert_eq!(
        fs::metadata(&folder).unwrap().permissions().mode() & 0o777,
        0o700
    );
}

#[test]
fn a_cache_younger_than_a_day_is_used_without_a_request() {
    let scratch = tempfile::tempdir().unwrap();
    let cache = scratch.path().join("update");
    let asked = scratch.path().join("asked");
    cached(&cache, "v0.43.0", now() - DAY + Duration::from_secs(60));

    let tag = latest(&recording(&asked), Some(&cache), now());

    assert_eq!(tag, Some("v0.43.0".to_string()));
    assert!(!asked.exists());
}

#[test]
fn a_cache_a_day_old_is_asked_again() {
    let scratch = tempfile::tempdir().unwrap();
    let cache = scratch.path().join("update");
    cached(&cache, "v0.43.0", now() - DAY);

    let tag = latest(&answering(ANSWER), Some(&cache), now());

    assert_eq!(tag, Some("v0.42.0".to_string()));
}

#[test]
fn a_cache_from_the_future_is_asked_again() {
    let scratch = tempfile::tempdir().unwrap();
    let cache = scratch.path().join("update");
    cached(&cache, "v0.43.0", now() + Duration::from_secs(60));

    let tag = latest(&answering(ANSWER), Some(&cache), now());

    assert_eq!(tag, Some("v0.42.0".to_string()));
}

#[test]
fn a_malformed_cache_is_asked_again() {
    let scratch = tempfile::tempdir().unwrap();
    let cache = scratch.path().join("update");
    fs::write(&cache, "v0.43.0\nyesterday\n").unwrap();

    let tag = latest(&answering(ANSWER), Some(&cache), now());

    assert_eq!(tag, Some("v0.42.0".to_string()));
}

#[test]
fn a_failed_request_gives_nothing() {
    let scratch = tempfile::tempdir().unwrap();

    let tag = latest(&failing(), Some(&scratch.path().join("update")), now());

    assert_eq!(tag, None);
}

#[test]
fn a_failed_request_is_cached_without_a_tag() {
    let scratch = tempfile::tempdir().unwrap();
    let cache = scratch.path().join("update");

    latest(&failing(), Some(&cache), now());

    assert_eq!(
        fs::read_to_string(&cache).unwrap(),
        format!("\n{}\n", seconds(now()))
    );
}

#[test]
fn a_failure_cached_less_than_a_day_ago_is_not_asked_again() {
    let scratch = tempfile::tempdir().unwrap();
    let cache = scratch.path().join("update");
    let asked = scratch.path().join("asked");
    cached(&cache, "", now() - Duration::from_secs(60));

    let tag = latest(&recording(&asked), Some(&cache), now());

    assert_eq!(tag, None);
    assert!(!asked.exists());
}

#[test]
fn a_missing_program_gives_nothing() {
    let scratch = tempfile::tempdir().unwrap();
    let missing = vec![OsString::from(scratch.path().join("no-curl"))];

    let tag = latest(&missing, Some(&scratch.path().join("update")), now());

    assert_eq!(tag, None);
}

#[test]
fn an_answer_that_is_not_json_gives_nothing() {
    let scratch = tempfile::tempdir().unwrap();

    let tag = latest(
        &answering("<html>"),
        Some(&scratch.path().join("update")),
        now(),
    );

    assert_eq!(tag, None);
}

#[test]
fn an_answer_without_a_tag_gives_nothing() {
    let scratch = tempfile::tempdir().unwrap();

    let tag = latest(
        &answering(r#"{"message":"Not Found"}"#),
        Some(&scratch.path().join("update")),
        now(),
    );

    assert_eq!(tag, None);
}

#[test]
fn a_tag_spanning_lines_gives_nothing_and_caches_no_tag() {
    let scratch = tempfile::tempdir().unwrap();
    let cache = scratch.path().join("update");

    let tag = latest(
        &answering(r#"{"tag_name":"v0.42.0\n1"}"#),
        Some(&cache),
        now(),
    );

    assert_eq!(tag, None);
    assert_eq!(
        fs::read_to_string(&cache).unwrap(),
        format!("\n{}\n", seconds(now()))
    );
}

#[test]
fn without_a_state_folder_the_request_still_answers() {
    let tag = latest(&answering(ANSWER), None, now());

    assert_eq!(tag, Some("v0.42.0".to_string()));
}

#[test]
fn a_released_build_checks() {
    assert!(checks("0.41.2", true));
}

#[test]
fn a_dev_build_never_checks() {
    assert!(!checks("0.0.0", true));
}

#[test]
fn a_check_turned_off_never_checks() {
    assert!(!checks("0.41.2", false));
}

#[test]
fn the_check_finds_a_newer_release_in_the_background() {
    let scratch = tempfile::tempdir().unwrap();

    let update = check(
        answering(ANSWER),
        Some(scratch.path().join("update")),
        "0.41.2",
    );

    assert_eq!(ready(&update), "0.42.0");
}

#[test]
fn the_check_returns_before_the_request_answers() {
    let scratch = tempfile::tempdir().unwrap();
    let stall = (10 * deadline()).as_secs();
    let slow = shell(&format!("sleep {stall}; printf '%s' '{ANSWER}'"));
    let start = Instant::now();

    let update = check(slow, Some(scratch.path().join("update")), "0.41.2");

    assert!(start.elapsed() < deadline());
    assert_eq!(update.available(), None);
}

fn ready(update: &Update) -> String {
    let start = Instant::now();
    loop {
        if let Some(version) = update.available() {
            return version.to_string();
        }
        assert!(
            start.elapsed() < 5 * deadline(),
            "no update became available"
        );
        sleep(Duration::from_millis(10));
    }
}

fn answering(answer: &str) -> Vec<OsString> {
    shell(&format!("printf '%s' '{answer}'"))
}

fn recording(asked: &Path) -> Vec<OsString> {
    shell(&format!(
        "echo \"$*\" > '{}'; printf '%s' '{ANSWER}'",
        asked.display()
    ))
}

fn failing() -> Vec<OsString> {
    shell("exit 22")
}

fn shell(script: &str) -> Vec<OsString> {
    ["/bin/sh", "-c", script, "curl"]
        .into_iter()
        .map(OsString::from)
        .collect()
}

fn cached(cache: &Path, tag: &str, at: SystemTime) {
    fs::write(cache, format!("{tag}\n{}\n", seconds(at))).unwrap();
}

fn now() -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(1_796_400_000)
}

fn seconds(at: SystemTime) -> u64 {
    at.duration_since(UNIX_EPOCH).unwrap().as_secs()
}
