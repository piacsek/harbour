use harbour::transcript::Transcript;

use crate::{ID, append, transcript_file};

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

fn last_tool(lines: &[&str]) -> Option<String> {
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
