use std::fs;
use std::time::{Duration, SystemTime};

use harbour::rollout;
use harbour::transcript::Transcript;

use crate::rollout::{Codex, user};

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
    transcript.read();

    assert!(transcript.is_found());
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
