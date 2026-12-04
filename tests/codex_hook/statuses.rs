use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::time::Duration;

use harbour::agent::codex::hook;

const ID: &str = "7c9e2f41-3b8a-4d6e-9f05-000000000001";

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

fn event(name: &str, session_id: &str) -> String {
    format!(
        r#"{{"session_id":"{session_id}","hook_event_name":"{name}","cwd":"/acme","model":"acme-1","permission_mode":"default","transcript_path":null,"turn_id":"1","tool_name":"Bash","tool_input":{{}}}}"#
    )
}

fn mode(path: &Path) -> u32 {
    fs::metadata(path).unwrap().permissions().mode() & 0o777
}
