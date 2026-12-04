use std::fs;
use std::thread::sleep;
use std::time::{Duration, SystemTime};

use harbour::registry::Status;

use harbour::rollout;
use harbour::transcript::Transcript;

use crate::rollout::{Codex, append, event, user};

const FIRST: &str = "0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d";
const SECOND: &str = "5e6f7a8b-9c0d-4e1f-a2b3-c4d5e6f7a8b9";

#[test]
fn a_found_rollouts_session_id_is_its_session_meta_id() {
    let codex = Codex::new();
    codex.rollout("2026/12/04", SECOND, &[&codex.meta("cli", None)]);
    let mut transcript = codex.transcript();

    transcript.read_now();

    assert_eq!(transcript.session_id(), FIRST);
}

#[test]
fn a_resumed_rollout_is_followed_by_its_id_in_an_old_day_folder() {
    let codex = Codex::new();
    let old = codex.rollout(
        "2026/11/01",
        FIRST,
        &[&codex.meta("cli", None), &user("acme resumed task")],
    );
    codex.rollout("2026/12/03", SECOND, &[&codex.meta("cli", None)]);
    codex.rollout("2026/12/04", SECOND, &[&codex.meta("cli", None)]);
    let mut transcript = resumed(&codex, FIRST);

    transcript.read_now();

    assert_eq!(transcript.path(), Some(old.as_path()));
    assert_eq!(
        transcript.facts().title.as_deref(),
        Some("acme resumed task")
    );
    assert_eq!(transcript.session_id(), FIRST);
}

#[test]
fn a_resumed_rollout_not_written_yet_is_found_once_it_is() {
    let codex = Codex::new();
    let mut transcript = resumed(&codex, FIRST);
    transcript.read_now();
    assert!(!transcript.is_found());

    codex.rollout("2026/11/01", FIRST, &[&codex.meta("cli", None)]);
    transcript.read_now();

    assert!(transcript.is_found());
}

#[test]
fn a_resumed_rollout_is_looked_for_again_only_after_a_while() {
    let codex = Codex::new();
    let mut transcript = resumed(&codex, FIRST);
    transcript.read();
    codex.rollout("2026/11/01", FIRST, &[&codex.meta("cli", None)]);

    transcript.read();

    assert!(!transcript.is_found());
}

#[test]
fn a_long_resumed_rollout_keeps_its_first_message_and_branch() {
    let codex = Codex::new();
    let mut lines = vec![codex.meta("cli", Some("fix-login")), user("acme first ask")];
    lines.extend(std::iter::repeat_n(filler(), 1100));
    lines.push(user("acme latest ask"));
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    codex.rollout("2026/11/01", FIRST, &refs);
    let mut transcript = resumed(&codex, FIRST);

    transcript.read_now();

    let facts = transcript.facts();
    assert_eq!(facts.title.as_deref(), Some("acme first ask"));
    assert_eq!(facts.branch.as_deref(), Some("fix-login"));
    assert_eq!(facts.prompt.as_deref(), Some("acme latest ask"));
}

#[test]
fn a_long_rollout_without_a_late_message_shows_no_prompt() {
    let codex = Codex::new();
    let mut lines = vec![codex.meta("cli", Some("fix-login")), user("acme first ask")];
    lines.extend(std::iter::repeat_n(filler(), 1100));
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    codex.rollout("2026/11/01", FIRST, &refs);
    let mut transcript = resumed(&codex, FIRST);

    transcript.read_now();

    assert_eq!(transcript.facts().title.as_deref(), Some("acme first ask"));
    assert_eq!(transcript.facts().prompt, None);
}

#[test]
fn a_fresh_card_that_finds_its_lost_rollout_again_keeps_its_turn() {
    let codex = Codex::new();
    let lines = [codex.meta("cli", None), event("task_started")];
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    let file = codex.rollout("2026/12/04", FIRST, &refs);
    let mut transcript = codex.transcript();
    transcript.read_now();
    fs::remove_file(&file).unwrap();
    transcript.read_now();
    codex.rollout("2026/12/04", FIRST, &refs);

    transcript.read_now();

    assert_eq!(
        transcript.record().map(|record| record.status),
        Some(Status::Busy)
    );
}

#[test]
fn a_resumed_rollout_is_idle_until_a_turn_starts_after_the_resume() {
    let codex = Codex::new();
    let file = codex.rollout(
        "2026/11/01",
        FIRST,
        &[&codex.meta("cli", None), &event("task_started")],
    );
    let mut transcript = resumed(&codex, FIRST);
    transcript.read_now();
    assert_eq!(
        transcript.record().map(|record| record.status),
        Some(Status::Idle)
    );

    append(&file, &event("task_started"));
    transcript.read_now();

    assert_eq!(
        transcript.record().map(|record| record.status),
        Some(Status::Busy)
    );
}

#[test]
fn a_switch_to_a_rollout_without_an_id_leaves_no_id() {
    let codex = Codex::new();
    codex.rollout("2026/12/04", FIRST, &[&codex.meta("cli", None)]);
    let mut transcript = codex.transcript();
    transcript.read_now();
    assert_eq!(transcript.session_id(), FIRST);
    sleep(Duration::from_millis(300));
    let anonymous = codex
        .meta("cli", None)
        .replace(&format!("\"id\":\"{FIRST}\","), "");
    codex.rollout("2026/12/04", SECOND, &[&anonymous]);

    transcript.read_now();

    assert!(
        transcript
            .path()
            .is_some_and(|path| path.to_string_lossy().contains(SECOND))
    );
    assert_eq!(transcript.session_id(), "");
}

#[test]
fn a_codex_rollout_reads_no_task_list() {
    let codex = Codex::new();
    codex.rollout("2026/12/04", FIRST, &[&codex.meta("cli", None)]);
    let tasks = codex.home.path().join("tasks").join(FIRST);
    fs::create_dir_all(&tasks).unwrap();
    fs::write(tasks.join("1.json"), r#"{"id":"1","status":"pending"}"#).unwrap();
    let mut transcript = codex.transcript();
    transcript.read_now();

    transcript.read_now();

    assert_eq!(transcript.facts().tasks, None);
}

#[test]
fn a_rollout_is_located_by_the_id_its_file_name_ends_in() {
    let codex = Codex::new();
    let old = codex.rollout("2026/11/01", FIRST, &[&codex.meta("cli", None)]);
    codex.rollout("2026/12/04", SECOND, &[&codex.meta("cli", None)]);

    assert_eq!(rollout::located(&codex.sessions(), FIRST), Some(old));
    assert_eq!(rollout::located(&codex.sessions(), "0a1b2c3d"), None);
}

#[test]
fn the_existing_ids_are_those_of_every_rollout_file() {
    let codex = Codex::new();
    codex.rollout("2026/11/01", FIRST, &[&codex.meta("cli", None)]);
    codex.rollout("2026/12/04", SECOND, &[&codex.meta("cli", None)]);
    fs::write(codex.sessions().join("2026/12/04/notes.txt"), "acme").unwrap();

    let existing = rollout::existing(&codex.sessions()).unwrap();

    assert_eq!(existing.len(), 2);
    assert!(existing.contains(FIRST));
    assert!(existing.contains(SECOND));
}

#[test]
fn no_sessions_folder_has_no_existing_ids() {
    let codex = Codex::new();
    fs::remove_dir(codex.sessions()).unwrap();

    assert_eq!(rollout::existing(&codex.sessions()), None);
}

fn resumed(codex: &Codex, id: &str) -> Transcript {
    Transcript::rollout(&codex.sessions(), &codex.directory())
        .since(SystemTime::now() + Duration::from_secs(60))
        .resuming(id)
}

fn filler() -> String {
    serde_json::json!({
        "type": "event_msg",
        "payload": {"type": "token_count", "pad": "x".repeat(1024)},
    })
    .to_string()
}
