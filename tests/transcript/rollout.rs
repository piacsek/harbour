use std::fs;
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::{Duration, SystemTime};

use harbour::registry::Status;
use harbour::transcript::Transcript;

const FIRST: &str = "0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d";
const SECOND: &str = "5e6f7a8b-9c0d-4e1f-a2b3-c4d5e6f7a8b9";

#[test]
fn no_rollout_yet_knows_nothing() {
    let codex = Codex::new();
    let mut transcript = codex.transcript();

    transcript.read_now();

    assert!(!transcript.is_found());
    assert_eq!(transcript.record(), None);
    assert_eq!(transcript.facts().title, None);
}

#[test]
fn the_rollout_of_the_cards_directory_gives_its_title_directory_and_branch() {
    let codex = Codex::new();
    codex.rollout(
        "2026/12/04",
        FIRST,
        &[
            &codex.meta("cli", Some("fix-login")),
            &user("fix the flaky login test"),
            &user("now run the whole suite"),
        ],
    );
    let mut transcript = codex.transcript();

    transcript.read_now();

    let facts = transcript.facts();
    assert_eq!(facts.title.as_deref(), Some("fix the flaky login test"));
    assert_eq!(facts.prompt.as_deref(), Some("now run the whole suite"));
    assert_eq!(facts.branch.as_deref(), Some("fix-login"));
    assert_eq!(
        facts.directory.as_deref(),
        Some(codex.canonical().as_path())
    );
    assert_eq!(
        transcript.record().map(|record| record.status),
        Some(Status::Idle)
    );
}

#[test]
fn a_rollout_written_after_a_search_is_found_at_the_next_read() {
    let codex = Codex::new();
    let mut transcript = codex.transcript();
    transcript.read();
    codex.rollout("2026/12/04", FIRST, &[&codex.meta("cli", None)]);

    transcript.read();

    assert!(transcript.is_found());
}

#[test]
fn a_rollout_outside_a_repository_has_no_branch() {
    let codex = Codex::new();
    codex.rollout("2026/12/04", FIRST, &[&codex.meta("cli", None)]);
    let mut transcript = codex.transcript();

    transcript.read_now();

    assert_eq!(transcript.facts().branch, None);
    assert!(transcript.is_found());
}

#[test]
fn a_started_task_is_working_until_it_completes_or_is_aborted() {
    let codex = Codex::new();
    let file = codex.rollout("2026/12/04", FIRST, &[&codex.meta("cli", None)]);
    let mut transcript = codex.transcript();
    append(&file, &event("task_started"));
    transcript.read_now();
    let working = transcript.record().map(|record| record.status);
    append(&file, &event("task_complete"));
    transcript.read_now();
    let completed = transcript.record().map(|record| record.status);
    append(&file, &event("task_started"));
    append(&file, &event("turn_aborted"));
    transcript.read_now();
    let aborted = transcript.record().map(|record| record.status);

    assert_eq!(working, Some(Status::Busy));
    assert_eq!(completed, Some(Status::Idle));
    assert_eq!(aborted, Some(Status::Idle));
}

#[test]
fn a_turn_moves_the_directory() {
    let codex = Codex::new();
    let file = codex.rollout("2026/12/04", FIRST, &[&codex.meta("cli", None)]);
    append(
        &file,
        r#"{"type":"turn_context","payload":{"cwd":"/home/acme/api/crates"}}"#,
    );
    let mut transcript = codex.transcript();

    transcript.read_now();

    assert_eq!(
        transcript.facts().directory,
        Some(PathBuf::from("/home/acme/api/crates"))
    );
}

#[test]
fn a_rollout_of_another_directory_is_never_read() {
    let codex = Codex::new();
    let meta = codex
        .meta("cli", None)
        .replace(&codex.canonical().display().to_string(), "/home/acme/web");
    codex.rollout("2026/12/04", FIRST, &[&meta, &user("bump the web client")]);
    let mut transcript = codex.transcript();

    transcript.read_now();

    assert!(!transcript.is_found());
}

#[test]
fn a_rollout_created_before_the_card_started_is_never_read() {
    let codex = Codex::new();
    codex.rollout("2026/12/04", FIRST, &[&codex.meta("cli", None)]);
    let mut transcript = Transcript::rollout(&codex.sessions(), &codex.directory())
        .since(SystemTime::now() + Duration::from_secs(60));

    transcript.read_now();

    assert!(!transcript.is_found());
}

#[test]
fn a_rollout_of_a_run_that_is_not_the_interactive_codex_is_never_read() {
    let codex = Codex::new();
    codex.rollout("2026/12/04", FIRST, &[&codex.meta("exec", None)]);
    let mut transcript = codex.transcript();

    transcript.read_now();

    assert!(!transcript.is_found());
}

#[test]
fn a_file_whose_first_line_is_not_its_session_is_never_read() {
    let codex = Codex::new();
    codex.rollout(
        "2026/12/04",
        FIRST,
        &[&event("task_started"), &codex.meta("cli", None)],
    );
    let mut transcript = codex.transcript();

    transcript.read_now();

    assert!(!transcript.is_found());
}

#[test]
fn the_oldest_fresh_rollout_of_the_directory_wins() {
    let codex = Codex::new();
    codex.rollout(
        "2026/12/04",
        SECOND,
        &[&codex.meta("cli", None), &user("older")],
    );
    codex.rollout(
        "2026/12/03",
        FIRST,
        &[&codex.meta("cli", None), &user("newer")],
    );
    let mut transcript = codex.transcript();

    transcript.read_now();

    assert_eq!(transcript.facts().title.as_deref(), Some("older"));
}

#[test]
fn a_rollout_written_before_a_later_card_started_stays_with_the_earlier_card() {
    let codex = Codex::new();
    let mut earlier = codex.transcript();
    let first = codex.rollout(
        "2026/12/04",
        FIRST,
        &[&codex.meta("cli", None), &user("earlier card")],
    );
    sleep(Duration::from_millis(300));
    let mut later =
        Transcript::rollout(&codex.sessions(), &codex.directory()).since(SystemTime::now());
    let second = codex.rollout(
        "2026/12/04",
        SECOND,
        &[&codex.meta("cli", None), &user("later card")],
    );

    earlier.read_now();
    later.read_now();

    assert_eq!(earlier.path(), Some(first.as_path()));
    assert_eq!(later.path(), Some(second.as_path()));
}

#[test]
fn a_rollout_created_a_moment_before_the_card_started_is_never_read() {
    let codex = Codex::new();
    codex.rollout("2026/12/04", FIRST, &[&codex.meta("cli", None)]);
    let mut transcript = Transcript::rollout(&codex.sessions(), &codex.directory())
        .since(SystemTime::now() + Duration::from_secs(1));

    transcript.read_now();

    assert!(!transcript.is_found());
}

#[test]
fn a_rollout_stamped_by_a_coarse_file_clock_just_before_the_card_started_is_read() {
    let codex = Codex::new();
    let file = codex.rollout("2026/12/04", FIRST, &[&codex.meta("cli", None)]);
    let stamped = fs::metadata(&file).unwrap();
    let stamped = stamped.created().or_else(|_| stamped.modified()).unwrap();
    let mut transcript = Transcript::rollout(&codex.sessions(), &codex.directory())
        .since(stamped + Duration::from_millis(10));

    transcript.read_now();

    assert!(transcript.is_found());
}

#[test]
fn a_rollout_whose_source_is_not_a_plain_name_is_never_read() {
    let codex = Codex::new();
    let meta = codex
        .meta("cli", None)
        .replace(r#""source":"cli""#, r#""source":{"subagent":"review"}"#);
    codex.rollout("2026/12/04", FIRST, &[&meta]);
    let mut transcript = codex.transcript();

    transcript.read_now();

    assert!(!transcript.is_found());
}

#[test]
fn a_rollout_found_again_after_it_was_lost_starts_its_facts_afresh() {
    let codex = Codex::new();
    let lost = codex.rollout(
        "2026/12/04",
        FIRST,
        &[
            &codex.meta("cli", None),
            &user("lost card"),
            &event("task_started"),
        ],
    );
    let mut transcript = codex.transcript();
    transcript.read_now();
    fs::remove_file(&lost).unwrap();
    transcript.read_now();
    let gone = transcript.facts().title.clone();
    codex.rollout(
        "2026/12/04",
        SECOND,
        &[&codex.meta("cli", None), &user("found card")],
    );

    transcript.read_now();

    assert_eq!(gone, None);
    assert_eq!(transcript.facts().title.as_deref(), Some("found card"));
    assert_eq!(
        transcript.record().map(|record| record.status),
        Some(Status::Idle)
    );
}

#[test]
fn a_rollout_rewritten_shorter_starts_its_facts_afresh() {
    let codex = Codex::new();
    let file = codex.rollout(
        "2026/12/04",
        FIRST,
        &[
            &codex.meta("cli", None),
            &user("the first long message of the card"),
            &event("task_started"),
        ],
    );
    let mut transcript = codex.transcript();
    transcript.read_now();
    fs::write(
        &file,
        format!("{}\n{}\n", codex.meta("cli", None), user("short")),
    )
    .unwrap();

    transcript.read_now();

    assert_eq!(transcript.facts().title.as_deref(), Some("short"));
    assert_eq!(
        transcript.record().map(|record| record.status),
        Some(Status::Idle)
    );
}

#[test]
fn a_rejected_rollout_is_not_read_again_until_it_changes() {
    let codex = Codex::new();
    let right = codex.meta("cli", None);
    let path = codex.canonical().display().to_string();
    let elsewhere = format!("{}x", &path[..path.len() - 1]);
    let wrong = right.replace(&path, &elsewhere);
    let file = codex.rollout("2026/12/04", FIRST, &[&wrong]);
    let written = fs::metadata(&file).unwrap().modified().unwrap();
    let mut transcript = codex.transcript();
    transcript.read_now();
    fs::write(&file, format!("{right}\n")).unwrap();
    touch(&file, written);
    transcript.read_now();
    let unchanged = transcript.is_found();
    touch(&file, written + Duration::from_secs(1));

    transcript.read_now();

    assert!(!unchanged);
    assert!(transcript.is_found());
}

#[test]
fn a_rollout_another_card_follows_is_left_to_it() {
    let codex = Codex::new();
    let older = codex.rollout(
        "2026/12/04",
        FIRST,
        &[&codex.meta("cli", None), &user("first")],
    );
    let newer = codex.rollout(
        "2026/12/04",
        SECOND,
        &[&codex.meta("cli", None), &user("second")],
    );
    let mut transcript = codex.transcript();
    transcript.skip(vec![older]);

    transcript.read_now();

    assert_eq!(transcript.path(), Some(newer.as_path()));
    assert_eq!(transcript.facts().title.as_deref(), Some("second"));
}

#[test]
fn a_cjk_first_message_is_the_title_whole() {
    let codex = Codex::new();
    codex.rollout(
        "2026/12/04",
        FIRST,
        &[&codex.meta("cli", None), &user("日本語のテストを直す")],
    );
    let mut transcript = codex.transcript();

    transcript.read_now();

    assert_eq!(
        transcript.facts().title.as_deref(),
        Some("日本語のテストを直す")
    );
}

struct Codex {
    home: tempfile::TempDir,
}

impl Codex {
    fn new() -> Codex {
        let home = tempfile::tempdir().unwrap();
        fs::create_dir_all(home.path().join("acme-api")).unwrap();
        fs::create_dir_all(home.path().join("sessions")).unwrap();
        Codex { home }
    }

    fn sessions(&self) -> PathBuf {
        self.home.path().join("sessions")
    }

    fn directory(&self) -> PathBuf {
        self.home.path().join("acme-api")
    }

    fn canonical(&self) -> PathBuf {
        fs::canonicalize(self.directory()).unwrap()
    }

    fn transcript(&self) -> Transcript {
        Transcript::rollout(&self.sessions(), &self.directory())
            .since(SystemTime::now() - Duration::from_secs(10))
    }

    fn meta(&self, source: &str, branch: Option<&str>) -> String {
        let git = branch.map_or(serde_json::Value::Null, |branch| {
            serde_json::json!({"branch": branch, "commit_hash": "abc123", "repository_url": "https://example.com/acme/api.git"})
        });
        serde_json::json!({
            "type": "session_meta",
            "payload": {
                "id": FIRST,
                "cwd": self.canonical().display().to_string(),
                "source": source,
                "originator": "acme",
                "git": git,
            },
        })
        .to_string()
    }

    fn rollout(&self, day: &str, id: &str, lines: &[&str]) -> PathBuf {
        let folder = self.sessions().join(day);
        fs::create_dir_all(&folder).unwrap();
        let file = folder.join(format!("rollout-2026-12-04T09-15-00-{id}.jsonl"));
        let text: String = lines.iter().map(|line| format!("{line}\n")).collect();
        fs::write(&file, text).unwrap();
        file
    }
}

fn user(text: &str) -> String {
    serde_json::json!({
        "type": "event_msg",
        "payload": {
            "type": "item_completed",
            "item": {"type": "UserMessage", "id": "u1", "content": [{"type": "text", "text": text}]},
        },
    })
    .to_string()
}

fn event(kind: &str) -> String {
    serde_json::json!({"type": "event_msg", "payload": {"type": kind}}).to_string()
}

fn append(file: &Path, line: &str) {
    let mut text = fs::read_to_string(file).unwrap();
    text.push_str(line);
    text.push('\n');
    fs::write(file, text).unwrap();
}

fn touch(file: &Path, at: SystemTime) {
    fs::File::options()
        .write(true)
        .open(file)
        .unwrap()
        .set_modified(at)
        .unwrap();
}
