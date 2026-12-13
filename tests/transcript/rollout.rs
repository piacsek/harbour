use std::fs;
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::{Duration, SystemTime};

use harbour::registry::Status;
use harbour::rollout;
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
fn a_token_count_does_not_move_codex_on() {
    let codex = Codex::new();
    let file = codex.rollout("2026/12/04", FIRST, &[&codex.meta("cli", None)]);
    let mut transcript = codex.transcript();
    transcript.read_now();

    append(&file, &event("token_count"));
    transcript.read_now();

    assert_eq!(transcript.moved_on(), None);
}

#[test]
fn a_tool_output_moves_codex_on_at_its_timestamp() {
    let codex = Codex::new();
    let file = codex.rollout("2026/12/04", FIRST, &[&codex.meta("cli", None)]);
    let mut transcript = codex.transcript();
    transcript.read_now();
    let stamp = "2026-12-04T09:20:00.000Z";

    append(
        &file,
        &serde_json::json!({
            "timestamp": stamp,
            "type": "response_item",
            "payload": {"type": "function_call_output", "call_id": "acme-1"},
        })
        .to_string(),
    );
    transcript.read_now();

    assert_eq!(transcript.moved_on(), rollout::born(None, &meta_at(stamp)));
}

#[test]
fn a_freeform_tool_output_moves_codex_on() {
    let codex = Codex::new();
    let file = codex.rollout("2026/12/04", FIRST, &[&codex.meta("cli", None)]);
    let mut transcript = codex.transcript();
    transcript.read_now();

    append(&file, &item("custom_tool_call_output"));
    transcript.read_now();

    assert!(transcript.moved_on().is_some());
}

#[test]
fn an_mcp_tool_output_moves_codex_on() {
    let codex = Codex::new();
    let file = codex.rollout("2026/12/04", FIRST, &[&codex.meta("cli", None)]);
    let mut transcript = codex.transcript();
    transcript.read_now();

    append(&file, &item("mcp_tool_call_output"));
    transcript.read_now();

    assert!(transcript.moved_on().is_some());
}

#[test]
fn a_finished_or_aborted_turn_moves_codex_on_when_read() {
    let codex = Codex::new();
    let file = codex.rollout("2026/12/04", FIRST, &[&codex.meta("cli", None)]);
    let mut transcript = codex.transcript();
    transcript.read_now();
    let before = SystemTime::now();

    append(&file, &event("task_complete"));
    transcript.read_now();
    let completed = transcript.moved_on().unwrap();
    append(&file, &event("turn_aborted"));
    transcript.read_now();
    let aborted = transcript.moved_on().unwrap();

    assert!(completed >= before);
    assert!(aborted >= completed);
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
        FIRST,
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
fn a_rollout_whose_whole_first_line_fails_is_never_read_again() {
    let codex = Codex::new();
    let right = codex.meta("cli", None);
    let wrong = right.replace(r#""source":"cli""#, r#""source":"exec""#);
    let file = codex.rollout("2026/12/04", FIRST, &[&wrong]);
    let written = fs::metadata(&file).unwrap().modified().unwrap();
    let mut transcript = codex.transcript();
    transcript.read_now();
    fs::write(&file, format!("{right}\n")).unwrap();
    touch(&file, written + Duration::from_secs(1));

    transcript.read_now();

    assert!(!transcript.is_found());
}

#[test]
fn a_rollout_whose_first_line_is_unfinished_is_read_once_it_is_finished() {
    let codex = Codex::new();
    let meta = codex.meta("cli", None);
    let (head, tail) = meta.split_at(meta.len() / 2);
    let file = codex.rollout("2026/12/04", FIRST, &[]);
    fs::write(&file, head).unwrap();
    let mut transcript = codex.transcript();
    transcript.read_now();
    let unfinished = transcript.is_found();
    fs::write(&file, format!("{head}{tail}\n")).unwrap();

    transcript.read_now();

    assert!(!unfinished);
    assert!(transcript.is_found());
}

#[test]
fn a_newer_rollout_of_the_directory_replaces_the_one_followed() {
    let codex = Codex::new();
    codex.rollout(
        "2026/12/04",
        FIRST,
        &[
            &codex.meta("cli", None),
            &user("before new"),
            &event("task_started"),
        ],
    );
    let mut transcript = codex.transcript();
    transcript.read_now();
    sleep(Duration::from_millis(300));
    let newer = codex.rollout(
        "2026/12/04",
        SECOND,
        &[&codex.meta("cli", None), &user("after new")],
    );

    transcript.read_now();

    assert_eq!(transcript.path(), Some(newer.as_path()));
    assert_eq!(transcript.facts().title.as_deref(), Some("after new"));
    assert_eq!(
        transcript.record().map(|record| record.status),
        Some(Status::Idle)
    );
}

#[test]
fn a_newer_rollout_another_card_follows_leaves_the_one_followed() {
    let codex = Codex::new();
    let first = codex.rollout(
        "2026/12/04",
        FIRST,
        &[&codex.meta("cli", None), &user("mine")],
    );
    let mut transcript = codex.transcript();
    transcript.read_now();
    sleep(Duration::from_millis(300));
    let theirs = codex.rollout(
        "2026/12/04",
        SECOND,
        &[&codex.meta("cli", None), &user("theirs")],
    );
    transcript.skip(vec![theirs]);

    transcript.read_now();

    assert_eq!(transcript.path(), Some(first.as_path()));
    assert_eq!(transcript.facts().title.as_deref(), Some("mine"));
}

#[test]
fn a_card_sharing_its_directory_keeps_its_rollout_when_a_newer_one_appears() {
    let codex = Codex::new();
    let first = codex.rollout(
        "2026/12/04",
        FIRST,
        &[&codex.meta("cli", None), &user("mine")],
    );
    let mut transcript = codex.transcript();
    transcript.read_now();
    sleep(Duration::from_millis(300));
    codex.rollout(
        "2026/12/04",
        SECOND,
        &[&codex.meta("cli", None), &user("a neighbour's")],
    );
    transcript.alone(false);

    transcript.read_now();

    assert_eq!(transcript.path(), Some(first.as_path()));
    assert_eq!(transcript.facts().title.as_deref(), Some("mine"));
}

#[test]
fn a_rollout_is_born_when_its_file_was_created() {
    let created = SystemTime::UNIX_EPOCH + Duration::from_secs(1_796_375_000);

    let born = rollout::born(Some(created), &meta_at("2026-12-04T09:15:00.250Z"));

    assert_eq!(born, Some(created));
}

#[test]
fn without_a_creation_time_a_rollout_is_born_at_its_session_timestamp() {
    let born = rollout::born(None, &meta_at("2026-12-04T09:15:00.250Z"));

    assert_eq!(
        born,
        Some(SystemTime::UNIX_EPOCH + Duration::from_millis(1_796_375_700_250))
    );
}

#[test]
fn a_session_timestamp_without_a_fraction_is_read_to_the_second() {
    let born = rollout::born(None, &meta_at("2026-12-04T09:15:00Z"));

    assert_eq!(
        born,
        Some(SystemTime::UNIX_EPOCH + Duration::from_secs(1_796_375_700))
    );
}

#[test]
fn without_a_creation_time_or_a_readable_timestamp_a_rollout_has_no_birth() {
    assert_eq!(rollout::born(None, &meta_at("yesterday")), None);
    assert_eq!(
        rollout::born(None, &serde_json::json!({"type": "session_meta"})),
        None
    );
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

pub(crate) struct Codex {
    pub(crate) home: tempfile::TempDir,
}

impl Codex {
    pub(crate) fn new() -> Codex {
        let home = tempfile::tempdir().unwrap();
        fs::create_dir_all(home.path().join("acme-api")).unwrap();
        fs::create_dir_all(home.path().join("sessions")).unwrap();
        Codex { home }
    }

    pub(crate) fn sessions(&self) -> PathBuf {
        self.home.path().join("sessions")
    }

    pub(crate) fn directory(&self) -> PathBuf {
        self.home.path().join("acme-api")
    }

    fn canonical(&self) -> PathBuf {
        fs::canonicalize(self.directory()).unwrap()
    }

    pub(crate) fn transcript(&self) -> Transcript {
        Transcript::rollout(&self.sessions(), &self.directory())
            .since(SystemTime::now() - Duration::from_secs(10))
    }

    pub(crate) fn meta(&self, source: &str, branch: Option<&str>) -> String {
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

    pub(crate) fn rollout(&self, day: &str, id: &str, lines: &[&str]) -> PathBuf {
        let folder = self.sessions().join(day);
        fs::create_dir_all(&folder).unwrap();
        let file = folder.join(format!("rollout-2026-12-04T09-15-00-{id}.jsonl"));
        let text: String = lines.iter().map(|line| format!("{line}\n")).collect();
        fs::write(&file, text).unwrap();
        file
    }
}

pub(crate) fn user(text: &str) -> String {
    serde_json::json!({
        "type": "event_msg",
        "payload": {
            "type": "item_completed",
            "item": {"type": "UserMessage", "id": "u1", "content": [{"type": "text", "text": text}]},
        },
    })
    .to_string()
}

pub(crate) fn event(kind: &str) -> String {
    serde_json::json!({"type": "event_msg", "payload": {"type": kind}}).to_string()
}

fn item(kind: &str) -> String {
    serde_json::json!({"type": "response_item", "payload": {"type": kind, "call_id": "acme-1"}})
        .to_string()
}

pub(crate) fn append(file: &Path, line: &str) {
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

fn meta_at(timestamp: &str) -> serde_json::Value {
    serde_json::json!({
        "type": "session_meta",
        "payload": {"id": FIRST, "timestamp": timestamp, "cwd": "/home/acme/api", "source": "cli"},
    })
}
