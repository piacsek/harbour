use std::fs;
use std::thread::sleep;
use std::time::{Duration, SystemTime};

use harbour::registry::Status;
use harbour::transcript::Transcript;

use crate::rollout::{Codex, append, event, user};

const FIRST: &str = "0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d";
const SECOND: &str = "5e6f7a8b-9c0d-4e1f-a2b3-c4d5e6f7a8b9";
const THIRD: &str = "9a8b7c6d-5e4f-4a3b-9c2d-1e0f9a8b7c6d";

#[test]
fn a_codex_tui_reporting_vscode_is_working_before_the_first_hook() {
    let codex = Codex::new();
    let meta = codex
        .meta("vscode", None)
        .replace(r#""originator":"acme""#, r#""originator":"codex-tui""#);
    codex.rollout("2026/12/04", FIRST, &[&meta, &event("task_started")]);
    let mut transcript = codex.transcript();

    transcript.read_now();

    assert_eq!(
        transcript.record().map(|record| record.status),
        Some(Status::Busy)
    );
}

#[test]
fn an_editor_rollout_is_ignored_without_a_hook() {
    let codex = Codex::new();
    codex.rollout("2026/12/04", FIRST, &[&codex.meta("vscode", None)]);
    let mut transcript = codex.transcript();

    transcript.read_now();

    assert!(!transcript.is_found());
}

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

#[test]
fn a_card_follows_the_conversation_codex_says_it_is_on() {
    let codex = Codex::new();
    codex.rollout("2026/12/04", FIRST, &[&meta(&codex, FIRST), &user("mine")]);
    let mut transcript = resumed(&codex, FIRST);
    transcript.read_now();
    codex.rollout(
        "2026/11/01",
        SECOND,
        &[&meta(&codex, SECOND), &user("resumed")],
    );

    transcript.heard(SECOND);
    transcript.read_now();

    assert_eq!(transcript.session_id(), SECOND);
    assert_eq!(transcript.facts().title.as_deref(), Some("resumed"));
}

#[test]
fn a_card_that_found_no_rollout_follows_the_conversation_codex_names() {
    let codex = Codex::new();
    codex.rollout(
        "2026/11/01",
        SECOND,
        &[&meta(&codex, SECOND), &user("resumed")],
    );
    let mut transcript = Transcript::rollout(&codex.sessions(), &codex.directory())
        .since(SystemTime::now() + Duration::from_secs(60));
    transcript.read_now();
    assert!(!transcript.is_found());

    transcript.heard(SECOND);
    transcript.read_now();

    assert_eq!(transcript.facts().title.as_deref(), Some("resumed"));
}

#[test]
fn a_card_told_of_a_conversation_not_started_in_a_terminal_keeps_its_own() {
    let codex = Codex::new();
    codex.rollout("2026/12/04", FIRST, &[&meta(&codex, FIRST), &user("mine")]);
    let mut transcript = codex.transcript();
    transcript.read_now();
    let exec = codex.meta("exec", None).replace(FIRST, SECOND);
    codex.rollout("2026/11/01", SECOND, &[&exec, &user("a nested run")]);

    transcript.heard(SECOND);
    transcript.read_now();

    assert_eq!(transcript.session_id(), FIRST);
    assert_eq!(transcript.facts().title.as_deref(), Some("mine"));
}

#[test]
fn a_card_told_of_a_conversation_it_cannot_find_keeps_its_own() {
    let codex = Codex::new();
    codex.rollout("2026/12/04", FIRST, &[&meta(&codex, FIRST), &user("mine")]);
    let mut transcript = codex.transcript();
    transcript.read_now();

    transcript.heard(SECOND);
    transcript.read_now();

    assert_eq!(transcript.session_id(), FIRST);
    assert_eq!(transcript.facts().title.as_deref(), Some("mine"));
}

#[test]
fn a_card_whose_conversation_codex_named_moves_to_no_newer_rollout_of_its_directory() {
    let codex = Codex::new();
    codex.rollout("2026/12/04", FIRST, &[&meta(&codex, FIRST), &user("mine")]);
    let mut transcript = codex.transcript();
    transcript.read_now();
    transcript.heard(FIRST);
    sleep(Duration::from_millis(300));
    codex.rollout(
        "2026/12/04",
        SECOND,
        &[&meta(&codex, SECOND), &user("another terminal's")],
    );

    transcript.read_now();

    assert_eq!(transcript.session_id(), FIRST);
    assert_eq!(transcript.facts().title.as_deref(), Some("mine"));
}

#[test]
fn a_card_follows_a_named_conversation_whose_rollout_appears_later() {
    let codex = Codex::new();
    codex.rollout("2026/12/04", FIRST, &[&meta(&codex, FIRST), &user("mine")]);
    let mut transcript = resumed(&codex, FIRST);
    transcript.read_now();
    transcript.heard(SECOND);
    transcript.read_now();
    transcript.read_now();
    assert_eq!(transcript.session_id(), FIRST);

    codex.rollout(
        "2026/11/01",
        SECOND,
        &[&meta(&codex, SECOND), &user("resumed")],
    );
    transcript.heard(SECOND);
    transcript.read_now();

    assert_eq!(transcript.session_id(), SECOND);
    assert_eq!(transcript.facts().title.as_deref(), Some("resumed"));
}

#[test]
fn a_card_follows_a_named_conversation_once_its_first_line_is_whole() {
    let codex = Codex::new();
    codex.rollout("2026/12/04", FIRST, &[&meta(&codex, FIRST), &user("mine")]);
    let mut transcript = resumed(&codex, FIRST);
    transcript.read_now();
    let file = codex.rollout("2026/11/01", SECOND, &[]);
    let line = meta(&codex, SECOND);
    fs::write(&file, &line[..line.len() / 2]).unwrap();
    transcript.heard(SECOND);
    transcript.read_now();
    assert_eq!(transcript.session_id(), FIRST);

    fs::write(&file, format!("{line}\n{}\n", user("resumed"))).unwrap();
    transcript.heard(SECOND);
    transcript.read_now();

    assert_eq!(transcript.session_id(), SECOND);
}

#[test]
fn a_named_conversation_not_found_is_looked_for_again_only_after_a_while() {
    let codex = Codex::new();
    codex.rollout("2026/12/04", FIRST, &[&meta(&codex, FIRST), &user("mine")]);
    let mut transcript = resumed(&codex, FIRST);
    transcript.read_now();
    transcript.heard(SECOND);
    transcript.read();
    codex.rollout(
        "2026/11/01",
        SECOND,
        &[&meta(&codex, SECOND), &user("resumed")],
    );

    transcript.heard(SECOND);
    transcript.read();

    assert_eq!(transcript.session_id(), FIRST);
}

#[test]
fn a_card_follows_a_named_conversation_started_in_vs_code() {
    let codex = Codex::new();
    codex.rollout("2026/12/04", FIRST, &[&meta(&codex, FIRST), &user("mine")]);
    let mut transcript = resumed(&codex, FIRST);
    transcript.read_now();
    let vscode = codex.meta("vscode", None).replace(FIRST, SECOND);
    codex.rollout("2026/11/01", SECOND, &[&vscode, &user("from the editor")]);

    transcript.heard(SECOND);
    transcript.read_now();

    assert_eq!(transcript.session_id(), SECOND);
    assert_eq!(transcript.facts().title.as_deref(), Some("from the editor"));
}

#[test]
fn a_card_told_only_of_a_refused_conversation_still_moves_to_a_newer_rollout() {
    let codex = Codex::new();
    codex.rollout("2026/12/04", FIRST, &[&meta(&codex, FIRST), &user("mine")]);
    let mut transcript = codex.transcript();
    transcript.read_now();
    let exec = codex.meta("exec", None).replace(FIRST, SECOND);
    codex.rollout("2026/11/01", SECOND, &[&exec, &user("a nested run")]);
    transcript.heard(SECOND);
    transcript.read_now();
    sleep(Duration::from_millis(300));

    codex.rollout(
        "2026/12/04",
        THIRD,
        &[&meta(&codex, THIRD), &user("after new")],
    );
    transcript.read_now();

    assert_eq!(transcript.session_id(), THIRD);
    assert_eq!(transcript.facts().title.as_deref(), Some("after new"));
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
