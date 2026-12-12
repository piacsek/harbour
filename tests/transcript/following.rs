use std::fs;
use std::io::Write;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::sleep;
use std::time::{Duration, SystemTime};

use harbour::registry::Status;
use harbour::transcript::Transcript;

use crate::rollout::{Codex, append, event, user};

const FIRST: &str = "0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d";
const SECOND: &str = "5e6f7a8b-9c0d-4e1f-a2b3-c4d5e6f7a8b9";
const THIRD: &str = "9d8c7b6a-5f4e-4d3c-b2a1-0f9e8d7c6b5a";

#[test]
fn a_card_that_lost_its_rollout_looks_for_it_only_by_its_id() {
    let codex = Codex::new();
    let mine = codex.rollout("2026/12/04", FIRST, &[&meta(&codex, FIRST), &user("mine")]);
    let mut transcript = codex.transcript();
    transcript.read_now();
    fs::remove_file(&mine).unwrap();
    transcript.read_now();
    codex.rollout(
        "2026/12/04",
        SECOND,
        &[&meta(&codex, SECOND), &user("another terminal's")],
    );

    transcript.read_now();

    assert!(!transcript.is_found());
}

#[test]
fn a_card_that_lost_a_rollout_without_an_id_never_takes_one_it_left() {
    let codex = Codex::new();
    codex.rollout(
        "2026/12/04",
        FIRST,
        &[&anonymous(&codex), &user("before new")],
    );
    let mut transcript = codex.transcript();
    transcript.read_now();
    sleep(Duration::from_millis(300));
    let newer = codex.rollout(
        "2026/12/04",
        SECOND,
        &[&anonymous(&codex), &user("after new")],
    );
    transcript.read_now();
    fs::remove_file(&newer).unwrap();
    transcript.read_now();

    transcript.read_now();

    assert!(!transcript.is_found());
}

#[test]
fn a_resumed_conversation_written_after_the_followed_rollout_is_followed() {
    let codex = Codex::new();
    let old = codex.rollout(
        "2026/11/01",
        THIRD,
        &[&meta(&codex, THIRD), &user("acme old task")],
    );
    fs::create_dir_all(codex.sessions().join("2026/12/03")).unwrap();
    sleep(Duration::from_millis(300));
    let mut transcript =
        Transcript::rollout(&codex.sessions(), &codex.directory()).since(SystemTime::now());
    codex.rollout(
        "2026/12/04",
        FIRST,
        &[&meta(&codex, FIRST), &user("acme new task")],
    );
    transcript.read_now();
    sleep(Duration::from_millis(300));
    append(&old, &event("task_started"));

    transcript.read_now();

    assert_eq!(transcript.path(), Some(old.as_path()));
    assert_eq!(transcript.facts().title.as_deref(), Some("acme old task"));
    assert_eq!(transcript.session_id(), THIRD);
}

#[test]
fn a_resumed_conversation_is_left_for_no_rollout_born_before_it_was_written() {
    let codex = Codex::new();
    let old = codex.rollout(
        "2026/11/01",
        THIRD,
        &[&meta(&codex, THIRD), &user("acme old task")],
    );
    sleep(Duration::from_millis(300));
    let mut transcript =
        Transcript::rollout(&codex.sessions(), &codex.directory()).since(SystemTime::now());
    codex.rollout(
        "2026/12/04",
        FIRST,
        &[&meta(&codex, FIRST), &user("acme new task")],
    );
    transcript.read_now();
    sleep(Duration::from_millis(300));
    append(&old, &event("task_started"));
    transcript.read_now();

    transcript.read_now();

    assert_eq!(transcript.path(), Some(old.as_path()));
}

#[test]
fn a_resumed_conversation_is_looked_for_only_after_a_while() {
    let codex = Codex::new();
    let old = codex.rollout(
        "2026/11/01",
        THIRD,
        &[&meta(&codex, THIRD), &user("acme old task")],
    );
    sleep(Duration::from_millis(300));
    let mut transcript =
        Transcript::rollout(&codex.sessions(), &codex.directory()).since(SystemTime::now());
    let mine = codex.rollout(
        "2026/12/04",
        FIRST,
        &[&meta(&codex, FIRST), &user("acme new task")],
    );
    transcript.read_now();
    sleep(Duration::from_millis(300));
    append(&old, &event("task_started"));

    transcript.read();

    assert_eq!(transcript.path(), Some(mine.as_path()));
}

#[test]
fn a_card_whose_command_resumes_a_conversation_follows_it_once_written() {
    let codex = Codex::new();
    let old = codex.rollout(
        "2026/11/01",
        THIRD,
        &[&meta(&codex, THIRD), &user("acme old task")],
    );
    sleep(Duration::from_millis(300));
    let mut transcript =
        Transcript::rollout(&codex.sessions(), &codex.directory()).since(SystemTime::now());
    transcript.read_now();
    sleep(Duration::from_millis(300));
    append(&old, &event("task_started"));

    transcript.read_now();

    assert_eq!(transcript.path(), Some(old.as_path()));
}

#[test]
fn a_rollout_written_after_the_followed_one_is_left_while_the_card_shares_its_directory() {
    let codex = Codex::new();
    let old = codex.rollout(
        "2026/11/01",
        THIRD,
        &[&meta(&codex, THIRD), &user("acme old task")],
    );
    sleep(Duration::from_millis(300));
    let mut transcript =
        Transcript::rollout(&codex.sessions(), &codex.directory()).since(SystemTime::now());
    let mine = codex.rollout(
        "2026/12/04",
        FIRST,
        &[&meta(&codex, FIRST), &user("acme new task")],
    );
    transcript.read_now();
    sleep(Duration::from_millis(300));
    append(&old, &event("task_started"));
    transcript.alone(false);

    transcript.read_now();

    assert_eq!(transcript.path(), Some(mine.as_path()));
}

#[test]
fn a_card_resumed_back_to_a_conversation_it_left_follows_it_again() {
    let codex = Codex::new();
    let old = codex.rollout(
        "2026/11/01",
        THIRD,
        &[&meta(&codex, THIRD), &user("acme old task")],
    );
    sleep(Duration::from_millis(300));
    let mut transcript =
        Transcript::rollout(&codex.sessions(), &codex.directory()).since(SystemTime::now());
    let mine = codex.rollout(
        "2026/12/04",
        FIRST,
        &[&meta(&codex, FIRST), &user("acme new task")],
    );
    transcript.read_now();
    sleep(Duration::from_millis(300));
    append(&old, &event("task_started"));
    transcript.read_now();
    sleep(Duration::from_millis(300));
    append(&mine, &event("task_started"));

    transcript.read_now();

    assert_eq!(transcript.path(), Some(mine.as_path()));
}

#[test]
fn a_card_whose_rollout_grows_while_it_looks_keeps_its_turn() {
    let codex = Codex::new();
    let mine = codex.rollout(
        "2026/12/04",
        FIRST,
        &[&meta(&codex, FIRST), &event("task_started")],
    );
    let mut transcript = codex.transcript();
    transcript.read_now();
    let since = transcript.record().and_then(|record| record.status_since);
    let writing = Arc::new(AtomicBool::new(true));
    let writer = {
        let writing = Arc::clone(&writing);
        let mine = mine.clone();
        std::thread::spawn(move || {
            let mut file = fs::OpenOptions::new().append(true).open(mine).unwrap();
            while writing.load(Ordering::Relaxed) {
                writeln!(file, "{}", event("token_count")).unwrap();
            }
        })
    };

    for _ in 0..300 {
        transcript.read_now();
    }
    writing.store(false, Ordering::Relaxed);
    writer.join().unwrap();

    assert_eq!(
        transcript.record().and_then(|record| record.status_since),
        since
    );
}

#[test]
fn a_conversation_born_after_the_followed_one_and_before_the_resume_is_left() {
    let codex = Codex::new();
    let old = codex.rollout(
        "2026/11/01",
        THIRD,
        &[&meta(&codex, THIRD), &user("acme old task")],
    );
    sleep(Duration::from_millis(300));
    let other = codex.rollout(
        "2026/12/04",
        SECOND,
        &[&meta(&codex, SECOND), &user("another terminal's")],
    );
    sleep(Duration::from_millis(300));
    let mut transcript = Transcript::rollout(&codex.sessions(), &codex.directory())
        .since(SystemTime::now())
        .resuming(THIRD);
    transcript.read_now();
    sleep(Duration::from_millis(300));
    append(&other, &event("task_started"));

    transcript.read_now();

    assert_eq!(transcript.path(), Some(old.as_path()));
}

#[test]
fn a_resumed_conversation_past_the_newest_thirty_days_is_not_followed() {
    let codex = Codex::new();
    codex.rollout(
        "2026/11/01",
        THIRD,
        &[&meta(&codex, THIRD), &user("acme old task")],
    );
    let old = codex
        .sessions()
        .join("2026/11/01")
        .join(format!("rollout-2026-12-04T09-15-00-{THIRD}.jsonl"));
    for day in 1..30 {
        fs::create_dir_all(codex.sessions().join(format!("2026/12/{day:02}"))).unwrap();
    }
    sleep(Duration::from_millis(300));
    let mut transcript =
        Transcript::rollout(&codex.sessions(), &codex.directory()).since(SystemTime::now());
    let mine = codex.rollout(
        "2026/12/30",
        FIRST,
        &[&meta(&codex, FIRST), &user("acme new task")],
    );
    transcript.read_now();
    sleep(Duration::from_millis(300));
    append(&old, &event("task_started"));

    transcript.read_now();

    assert_eq!(transcript.path(), Some(mine.as_path()));
}

#[test]
fn a_resumed_card_keeps_a_turn_started_while_its_rollout_was_unreadable() {
    let codex = Codex::new();
    let lines = [meta(&codex, FIRST), user("acme resumed task")];
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    let file = codex.rollout("2026/11/01", FIRST, &refs);
    let mut transcript = resumed(&codex, FIRST);
    transcript.read_now();
    fs::remove_file(&file).unwrap();
    transcript.read_now();
    codex.rollout("2026/11/01", FIRST, &refs);
    append(&file, &event("task_started"));

    transcript.read_now();

    assert_eq!(
        transcript.record().map(|record| record.status),
        Some(Status::Busy)
    );
}

#[test]
fn a_resumed_rollout_rewritten_shorter_reads_its_turn_afresh() {
    let codex = Codex::new();
    let file = codex.rollout(
        "2026/11/01",
        FIRST,
        &[
            &meta(&codex, FIRST),
            &user("a long first message of the resumed conversation"),
            &event("task_complete"),
        ],
    );
    let mut transcript = resumed(&codex, FIRST);
    transcript.read_now();
    fs::write(
        &file,
        format!("{}\n{}\n", meta(&codex, FIRST), event("task_started")),
    )
    .unwrap();

    transcript.read_now();

    assert_eq!(
        transcript.record().map(|record| record.status),
        Some(Status::Busy)
    );
}

fn meta(codex: &Codex, id: &str) -> String {
    codex.meta("cli", None).replace(FIRST, id)
}

fn anonymous(codex: &Codex) -> String {
    codex
        .meta("cli", None)
        .replace(&format!("\"id\":\"{FIRST}\","), "")
}

fn resumed(codex: &Codex, id: &str) -> Transcript {
    Transcript::rollout(&codex.sessions(), &codex.directory())
        .since(SystemTime::now() + Duration::from_secs(60))
        .resuming(id)
}
