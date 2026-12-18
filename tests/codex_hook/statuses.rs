use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, SystemTime};

use harbour::agent::codex::hook;
use nix::sys::stat::Mode;
use nix::unistd::mkfifo;

use crate::timing::deadline;

const ID: &str = "7c9e2f41-3b8a-4d6e-9f05-000000000001";
const CARD: &str = "3d2c1b0a-9f8e-4d7c-8b6a-5f4e3d2c1b0a";

#[test]
fn a_permission_request_marks_its_session_waiting() {
    let state = tempfile::tempdir().unwrap();

    hook::record(state.path(), event("PermissionRequest", ID).as_bytes());

    assert!(hook::waiting(state.path(), ID, None).is_some());
}

#[test]
fn a_session_waits_for_a_permission_prompt() {
    assert_eq!(hook::WAITING_FOR, "permission prompt");
}

#[test]
fn a_permission_request_waits_five_seconds_before_it_shows() {
    assert_eq!(hook::GRACE, Duration::from_secs(5));
}

#[test]
fn a_finished_tool_ends_the_wait() {
    let state = tempfile::tempdir().unwrap();
    hook::record(state.path(), event("PermissionRequest", ID).as_bytes());

    hook::record(state.path(), event("PostToolUse", ID).as_bytes());

    assert_eq!(hook::waiting(state.path(), ID, None), None);
}

#[test]
fn a_stop_or_an_interrupt_ends_the_wait() {
    let state = tempfile::tempdir().unwrap();
    hook::record(state.path(), event("PermissionRequest", ID).as_bytes());
    hook::record(state.path(), event("Stop", ID).as_bytes());
    assert_eq!(hook::waiting(state.path(), ID, None), None);

    hook::record(state.path(), event("PermissionRequest", ID).as_bytes());
    hook::record(state.path(), event("Interrupt", ID).as_bytes());
    assert_eq!(hook::waiting(state.path(), ID, None), None);
}

#[test]
fn another_sessions_wait_is_not_this_ones() {
    let state = tempfile::tempdir().unwrap();

    hook::record(state.path(), event("PermissionRequest", ID).as_bytes());

    assert_eq!(
        hook::waiting(state.path(), "7c9e2f41-3b8a-4d6e-9f05-000000000002", None),
        None
    );
}

#[test]
fn codex_moving_on_after_the_request_ends_the_wait() {
    let state = tempfile::tempdir().unwrap();
    hook::record(state.path(), event("PermissionRequest", ID).as_bytes());
    let asked = hook::waiting(state.path(), ID, None).unwrap();

    let later = asked + Duration::from_millis(1);
    let earlier = asked - Duration::from_millis(1);

    assert_eq!(hook::waiting(state.path(), ID, Some(later)), None);
    assert_eq!(hook::waiting(state.path(), ID, Some(earlier)), Some(asked));
    assert_eq!(hook::waiting(state.path(), ID, Some(asked)), Some(asked));
}

#[test]
fn a_status_file_with_a_coarse_clock_still_times_the_wait_by_its_request() {
    let state = tempfile::tempdir().unwrap();
    let before = SystemTime::now();
    hook::record(state.path(), event("PermissionRequest", ID).as_bytes());
    let asked = hook::waiting(state.path(), ID, None).unwrap();

    fs::File::options()
        .write(true)
        .open(state.path().join(format!("{ID}.json")))
        .unwrap()
        .set_modified(before - Duration::from_secs(1))
        .unwrap();

    assert_eq!(hook::waiting(state.path(), ID, None), Some(asked));
    assert_eq!(
        hook::waiting(state.path(), ID, Some(before - Duration::from_millis(500))),
        Some(asked)
    );
}

#[test]
fn a_status_file_without_its_time_is_timed_by_its_modification() {
    let state = tempfile::tempdir().unwrap();
    let file = state.path().join(format!("{ID}.json"));
    fs::write(&file, r#"{"event":"PermissionRequest"}"#).unwrap();
    let modified = fs::metadata(&file).unwrap().modified().unwrap();

    assert_eq!(hook::waiting(state.path(), ID, None), Some(modified));
}

#[test]
fn a_fifo_in_place_of_a_status_file_is_not_opened() {
    let state = tempfile::tempdir().unwrap();
    mkfifo(&state.path().join(format!("{ID}.json")), Mode::S_IRWXU).unwrap();
    let statuses = state.path().to_path_buf();
    let (sent, answer) = mpsc::channel();

    thread::spawn(move || sent.send(hook::waiting(&statuses, ID, None)));

    assert_eq!(answer.recv_timeout(5 * deadline()), Ok(None));
}

#[test]
fn a_status_untouched_for_a_month_is_swept_at_the_next_record() {
    let state = tempfile::tempdir().unwrap();
    let old = state
        .path()
        .join("5e6f7a8b-9c0d-4e1f-a2b3-c4d5e6f7a8b9.json");
    fs::write(&old, r#"{"event":"Stop"}"#).unwrap();
    fs::File::options()
        .write(true)
        .open(&old)
        .unwrap()
        .set_modified(SystemTime::now() - Duration::from_secs(31 * 24 * 60 * 60))
        .unwrap();

    hook::record(state.path(), event("PermissionRequest", ID).as_bytes());

    assert!(!old.exists());
    assert!(hook::waiting(state.path(), ID, None).is_some());
}

#[test]
fn a_recent_status_of_another_session_stays() {
    let state = tempfile::tempdir().unwrap();
    let other = "5e6f7a8b-9c0d-4e1f-a2b3-c4d5e6f7a8b9";
    hook::record(state.path(), event("PermissionRequest", other).as_bytes());

    hook::record(state.path(), event("PermissionRequest", ID).as_bytes());

    assert!(hook::waiting(state.path(), other, None).is_some());
}

#[test]
fn forgetting_a_session_drops_its_wait() {
    let state = tempfile::tempdir().unwrap();
    hook::record(state.path(), event("PermissionRequest", ID).as_bytes());

    hook::forget(state.path(), ID);

    assert_eq!(hook::waiting(state.path(), ID, None), None);
    assert!(!state.path().join(format!("{ID}.json")).exists());
}

#[test]
fn a_session_id_that_is_not_a_plain_name_writes_nothing() {
    let state = tempfile::tempdir().unwrap();
    let folder = state.path().join("codex");

    hook::record(&folder, event("PermissionRequest", "../escaped").as_bytes());
    hook::record(&folder, event("PermissionRequest", "").as_bytes());

    assert!(!folder.exists());
    assert!(!state.path().join("escaped.json").exists());
}

#[test]
fn input_that_is_not_a_hooks_writes_nothing() {
    let state = tempfile::tempdir().unwrap();
    let folder = state.path().join("codex");

    hook::record(&folder, b"not json");
    hook::record(&folder, br#"{"session_id":"7c9e2f41"}"#);

    assert!(!folder.exists());
}

#[test]
fn the_status_folder_is_private() {
    let state = tempfile::tempdir().unwrap();
    let folder = state.path().join("codex");

    hook::record(&folder, event("Stop", ID).as_bytes());

    assert_eq!(mode(&folder), 0o700);
    assert_eq!(mode(&folder.join(format!("{ID}.json"))), 0o600);
}

#[test]
fn the_status_folder_sits_beside_harbours_other_state() {
    assert_eq!(
        hook::statuses(Path::new("/acme/state/harbour/status")),
        Path::new("/acme/state/harbour/codex")
    );
}

#[test]
fn a_status_that_cannot_be_written_leaves_no_staged_file() {
    let state = tempfile::tempdir().unwrap();
    let taken = state.path().join(format!("{ID}.json"));
    fs::create_dir(&taken).unwrap();
    fs::write(taken.join("acme"), "").unwrap();

    hook::record(state.path(), event("PermissionRequest", ID).as_bytes());

    assert_eq!(fs::read_dir(state.path()).unwrap().count(), 1);
}

#[test]
fn a_card_is_named_to_its_codex_in_harbour_card() {
    assert_eq!(hook::CARD, "HARBOUR_CARD");
}

#[test]
fn a_hook_run_for_a_card_records_the_conversation_its_codex_is_on() {
    let state = tempfile::tempdir().unwrap();

    hook::record_card(state.path(), CARD, event("Stop", ID).as_bytes());

    assert_eq!(hook::card(state.path(), CARD).as_deref(), Some(ID));
}

#[test]
fn the_latest_hook_run_for_a_card_names_its_conversation() {
    let state = tempfile::tempdir().unwrap();
    let other = "5e6f7a8b-9c0d-4e1f-a2b3-c4d5e6f7a8b9";
    hook::record_card(state.path(), CARD, event("Stop", ID).as_bytes());

    hook::record_card(state.path(), CARD, event("PostToolUse", other).as_bytes());

    assert_eq!(hook::card(state.path(), CARD).as_deref(), Some(other));
}

#[test]
fn another_cards_conversation_is_not_this_ones() {
    let state = tempfile::tempdir().unwrap();

    hook::record_card(state.path(), CARD, event("Stop", ID).as_bytes());

    assert_eq!(
        hook::card(state.path(), "9f8e7d6c-5b4a-4321-8fed-cba987654321"),
        None
    );
}

#[test]
fn a_card_that_is_not_a_plain_name_records_nothing() {
    let state = tempfile::tempdir().unwrap();
    let folder = state.path().join("codex");

    hook::record_card(&folder, "../escaped", event("Stop", ID).as_bytes());
    hook::record_card(&folder, "", event("Stop", ID).as_bytes());

    assert!(!folder.exists());
}

#[test]
fn a_cards_record_without_a_plain_session_id_records_nothing() {
    let state = tempfile::tempdir().unwrap();
    let folder = state.path().join("codex");

    hook::record_card(&folder, CARD, event("Stop", "../escaped").as_bytes());
    hook::record_card(&folder, CARD, b"not json");

    assert!(!folder.exists());
}

#[test]
fn a_cards_record_is_private() {
    let state = tempfile::tempdir().unwrap();
    let folder = state.path().join("codex");

    hook::record_card(&folder, CARD, event("Stop", ID).as_bytes());

    assert_eq!(mode(&folder), 0o700);
    assert_eq!(mode(&folder.join(format!("card-{CARD}.json"))), 0o600);
}

fn event(name: &str, session_id: &str) -> String {
    format!(
        r#"{{"session_id":"{session_id}","hook_event_name":"{name}","cwd":"/acme","model":"acme-1","permission_mode":"default","transcript_path":null,"turn_id":"1","tool_name":"Bash","tool_input":{{}}}}"#
    )
}

fn mode(path: &Path) -> u32 {
    fs::metadata(path).unwrap().permissions().mode() & 0o777
}
