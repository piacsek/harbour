use harbour::transcript::{Tool, Transcript};

use crate::rollout::Codex;
use crate::{ID, append, transcript_file};

const ROLLOUT: &str = "7c2d9e41-5a8b-4f3c-9d6e-1b0a2c3d4e5f";

#[test]
fn a_shell_call_shows_its_name_and_command() {
    let tool = last_tool(&[&call(
        "Bash",
        r#"{"description":"Run the tests","command":"cargo test"}"#,
    )]);

    assert_eq!(tool.as_deref(), Some("Bash cargo test"));
}

#[test]
fn a_file_tool_shows_its_name_and_path() {
    let read = last_tool(&[&call(
        "Read",
        r#"{"file_path":"/home/acme/api/src/retry.rs"}"#,
    )]);
    let edit = last_tool(&[&call(
        "Edit",
        r#"{"file_path":"src/retry.rs","old_string":"a","new_string":"b"}"#,
    )]);
    let write = last_tool(&[&call(
        "Write",
        r#"{"file_path":"src/clock.rs","content":"x"}"#,
    )]);
    let edits = last_tool(&[&call(
        "MultiEdit",
        r#"{"file_path":"src/lib.rs","edits":[]}"#,
    )]);
    let notebook = last_tool(&[&call(
        "NotebookEdit",
        r#"{"notebook_path":"acme.ipynb","new_source":"x"}"#,
    )]);

    assert_eq!(read.as_deref(), Some("Read /home/acme/api/src/retry.rs"));
    assert_eq!(edit.as_deref(), Some("Edit src/retry.rs"));
    assert_eq!(write.as_deref(), Some("Write src/clock.rs"));
    assert_eq!(edits.as_deref(), Some("MultiEdit src/lib.rs"));
    assert_eq!(notebook.as_deref(), Some("NotebookEdit acme.ipynb"));
}

#[test]
fn only_a_file_tools_main_input_is_a_path() {
    let read = last_call(&[&call("Read", r#"{"file_path":"src/retry.rs"}"#)]);
    let notebook = last_call(&[&call("NotebookEdit", r#"{"notebook_path":"acme.ipynb"}"#)]);
    let bash = last_call(&[&call("Bash", r#"{"command":"cargo test"}"#)]);
    let patch = codex_call(&[&custom(
        "apply_patch",
        "*** Begin Patch\n*** Update File: src/retry.rs\n*** End Patch",
    )]);
    let shell = codex_call(&[&function("exec_command", r#"{"cmd":"cargo test"}"#)]);

    assert!(read.is_some_and(|tool| tool.path));
    assert!(notebook.is_some_and(|tool| tool.path));
    assert!(bash.is_some_and(|tool| !tool.path));
    assert!(patch.is_some_and(|tool| tool.path));
    assert!(shell.is_some_and(|tool| !tool.path));
}

#[test]
fn any_other_tool_shows_its_name_alone() {
    let tool = last_tool(&[&call("Grep", r#"{"pattern":"retry","path":"src"}"#)]);

    assert_eq!(tool.as_deref(), Some("Grep"));
}

#[test]
fn a_main_input_that_is_not_text_shows_the_name_alone() {
    let numbered = last_tool(&[&call("Bash", r#"{"command":42}"#)]);
    let unshaped = last_tool(&[&call("Read", r#""src/retry.rs""#)]);

    assert_eq!(numbered.as_deref(), Some("Bash"));
    assert_eq!(unshaped.as_deref(), Some("Read"));
}

#[test]
fn the_last_of_several_calls_on_one_line_wins() {
    let line = r#"{"type":"assistant","message":{"content":[{"type":"text","text":"acme"},{"type":"tool_use","name":"Read","input":{"file_path":"src/a.rs"}},{"type":"tool_use","name":"Read","input":{"file_path":"src/b.rs"}}]}}"#;

    let tool = last_tool(&[line]);

    assert_eq!(tool.as_deref(), Some("Read src/b.rs"));
}

#[test]
fn a_later_call_replaces_the_last_and_other_lines_keep_it() {
    let tool = last_tool(&[
        &call("Bash", r#"{"command":"cargo build"}"#),
        &call("Bash", r#"{"command":"cargo test"}"#),
        r#"{"type":"user","message":{"content":[{"type":"tool_result","content":"ok"}]}}"#,
        r#"{"type":"ai-title","aiTitle":"Fix the retry"}"#,
    ]);

    assert_eq!(tool.as_deref(), Some("Bash cargo test"));
}

#[test]
fn a_call_without_a_name_keeps_the_last() {
    let tool = last_tool(&[
        &call("Bash", r#"{"command":"cargo test"}"#),
        r#"{"type":"assistant","message":{"content":[{"type":"tool_use","name":"","input":{}}]}}"#,
        r#"{"type":"assistant","message":{"content":[{"type":"tool_use","input":{}}]}}"#,
    ]);

    assert_eq!(tool.as_deref(), Some("Bash cargo test"));
}

#[test]
fn no_call_yet_is_no_tool() {
    let tool = last_tool(&[r#"{"type":"ai-title","aiTitle":"Fix the retry"}"#]);

    assert_eq!(tool, None);
}

#[test]
fn a_codex_shell_call_shows_its_name_and_command() {
    let words = codex_tool(&[&function(
        "shell",
        r#"{"command":["bash","-lc","cargo test"],"workdir":"/home/acme/api"}"#,
    )]);
    let line = codex_tool(&[&function("exec_command", r#"{"cmd":"git status"}"#)]);
    let string = codex_tool(&[&function("shell", r#"{"command":"cargo build"}"#)]);

    assert_eq!(words.as_deref(), Some("shell bash -lc cargo test"));
    assert_eq!(line.as_deref(), Some("exec_command git status"));
    assert_eq!(string.as_deref(), Some("shell cargo build"));
}

#[test]
fn a_codex_call_with_no_command_shows_its_name_alone() {
    let other = codex_tool(&[&function(
        "request_user_input_async",
        r#"{"prompt":"acme?"}"#,
    )]);
    let unparsed = codex_tool(&[&function("shell", "not json")]);

    assert_eq!(other.as_deref(), Some("request_user_input_async"));
    assert_eq!(unparsed.as_deref(), Some("shell"));
}

#[test]
fn a_codex_script_shows_the_first_tool_it_calls_and_its_command() {
    let command = codex_tool(&[&custom(
        "exec",
        r#"text(await tools.exec_command({cmd:"git log -3", yield_time_ms:1000}))"#,
    )]);
    let templated = codex_tool(&[&custom(
        "exec",
        "text(await tools.exec_command({cmd:`git log`}))",
    )]);
    let clock = codex_tool(&[&custom("exec", "text(await tools.clock__curr_time({}))")]);
    let bare = codex_tool(&[&custom("exec", "text(1 + 1)")]);

    assert_eq!(command.as_deref(), Some("exec_command git log -3"));
    assert_eq!(templated.as_deref(), Some("exec_command"));
    assert_eq!(clock.as_deref(), Some("clock__curr_time"));
    assert_eq!(bare.as_deref(), Some("exec"));
}

#[test]
fn a_codex_patch_shows_the_first_file_it_touches() {
    let patch = "*** Begin Patch\n*** Update File: src/retry.rs\n@@\n-a\n+b\n*** Add File: src/clock.rs\n+x\n*** End Patch";

    let tool = codex_tool(&[&custom("apply_patch", patch)]);

    assert_eq!(tool.as_deref(), Some("apply_patch src/retry.rs"));
}

#[test]
fn any_other_codex_custom_call_shows_its_name_alone() {
    let tool = codex_tool(&[&custom("acme_lookup", "retry")]);

    assert_eq!(tool.as_deref(), Some("acme_lookup"));
}

#[test]
fn a_later_codex_call_replaces_the_last_and_its_output_keeps_it() {
    let tool = codex_tool(&[
        &function("exec_command", r#"{"cmd":"cargo build"}"#),
        &function("exec_command", r#"{"cmd":"cargo test"}"#),
        r#"{"type":"response_item","payload":{"type":"function_call_output","call_id":"acme-1","output":"ok"}}"#,
    ]);

    assert_eq!(tool.as_deref(), Some("exec_command cargo test"));
}

#[test]
fn a_codex_rollout_rewritten_shorter_forgets_its_last_call() {
    let codex = Codex::new();
    let file = codex.rollout(
        "2026/12/04",
        ROLLOUT,
        &[
            &codex.meta("cli", None),
            &function("exec_command", r#"{"cmd":"cargo test"}"#),
        ],
    );
    let mut transcript = codex.transcript();
    transcript.read_now();
    std::fs::write(&file, format!("{}\n", codex.meta("cli", None))).unwrap();

    transcript.read_now();

    assert_eq!(transcript.facts().tool, None);
}

fn last_tool(lines: &[&str]) -> Option<String> {
    last_call(lines).map(|tool| tool.to_string())
}

fn last_call(lines: &[&str]) -> Option<Tool> {
    let projects = tempfile::tempdir().unwrap();
    let file = transcript_file(projects.path(), "-home-acme-api");
    for line in lines {
        append(&file, line);
    }
    let mut transcript = Transcript::new(projects.path(), ID);
    transcript.read();
    transcript.facts().tool.clone()
}

fn call(name: &str, input: &str) -> String {
    format!(
        r#"{{"type":"assistant","message":{{"content":[{{"type":"tool_use","id":"acme-1","name":"{name}","input":{input}}}]}}}}"#
    )
}

fn codex_tool(lines: &[&str]) -> Option<String> {
    codex_call(lines).map(|tool| tool.to_string())
}

fn codex_call(lines: &[&str]) -> Option<Tool> {
    let codex = Codex::new();
    let meta = codex.meta("cli", None);
    let mut all = vec![meta.as_str()];
    all.extend_from_slice(lines);
    codex.rollout("2026/12/04", ROLLOUT, &all);
    let mut transcript = codex.transcript();
    transcript.read_now();
    transcript.facts().tool.clone()
}

fn function(name: &str, arguments: &str) -> String {
    serde_json::json!({
        "type": "response_item",
        "payload": {"type": "function_call", "name": name, "arguments": arguments, "call_id": "acme-1"},
    })
    .to_string()
}

fn custom(name: &str, input: &str) -> String {
    serde_json::json!({
        "type": "response_item",
        "payload": {"type": "custom_tool_call", "name": name, "input": input, "call_id": "acme-1", "status": "completed"},
    })
    .to_string()
}
