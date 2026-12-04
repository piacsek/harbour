use std::path::{Path, PathBuf};

use harbour::agent::Agent;

#[test]
fn claude_code_runs_the_claude_program_and_is_named_claude_code() {
    assert_eq!(Agent::ClaudeCode.program(), "claude");
    assert_eq!(Agent::ClaudeCode.name(), "Claude Code");
}

#[test]
fn claude_code_runs_whatever_path_ends_in_claude() {
    assert!(Agent::ClaudeCode.runs("claude"));
    assert!(Agent::ClaudeCode.runs("/opt/acme/bin/claude"));
    assert!(!Agent::ClaudeCode.runs("/opt/acme/bin/claude-wrapper"));
    assert!(!Agent::ClaudeCode.runs(""));
}

#[test]
fn claude_code_keeps_its_files_under_the_config_dir_variable_else_home() {
    let home = Some(PathBuf::from("/home/acme"));

    assert_eq!(Agent::ClaudeCode.home_variable(), "CLAUDE_CONFIG_DIR");
    assert_eq!(
        Agent::ClaudeCode.home(Some(PathBuf::from("/cfg")), home.clone()),
        Some(PathBuf::from("/cfg"))
    );
    assert_eq!(
        Agent::ClaudeCode.home(Some(PathBuf::new()), home),
        Some(PathBuf::from("/home/acme/.claude"))
    );
    assert_eq!(Agent::ClaudeCode.home(None, None), None);
}

#[test]
fn claude_code_keeps_its_registry_and_transcripts_side_by_side() {
    let home = Path::new("/cfg");

    assert_eq!(Agent::ClaudeCode.registry(home), Path::new("/cfg/sessions"));
    assert_eq!(
        Agent::ClaudeCode.transcripts(home),
        Path::new("/cfg/projects")
    );
}

#[test]
fn a_claude_code_transcript_is_named_after_its_session_id() {
    assert_eq!(Agent::ClaudeCode.transcript_file("abc"), "abc.jsonl");
    assert_eq!(Agent::ClaudeCode.transcript_id("abc.jsonl"), Some("abc"));
    assert_eq!(Agent::ClaudeCode.transcript_id("abc.json"), None);
}

#[test]
fn a_claude_code_session_starts_named_and_resumes_by_its_id() {
    let command = vec!["claude".to_string(), "--model".to_string()];

    assert_eq!(
        Agent::ClaudeCode.start_arguments("abc"),
        ["--session-id", "abc"]
    );
    assert_eq!(
        Agent::ClaudeCode.resume(&command, "abc"),
        ["claude", "--model", "--resume", "abc"]
    );
}

#[test]
fn a_claude_code_argument_that_picks_a_conversation_is_recognised() {
    assert!(Agent::ClaudeCode.chooses_a_conversation("--continue"));
    assert!(Agent::ClaudeCode.chooses_a_conversation("--resume"));
    assert!(Agent::ClaudeCode.chooses_a_conversation("--resume=abc"));
    assert!(Agent::ClaudeCode.chooses_a_conversation("--session-id"));
    assert!(Agent::ClaudeCode.chooses_a_conversation("-c"));
    assert!(Agent::ClaudeCode.chooses_a_conversation("-r"));
    assert!(!Agent::ClaudeCode.chooses_a_conversation("--model"));
}

#[test]
fn claude_code_has_a_usage_report_tasks_and_subagents() {
    assert_eq!(
        Agent::ClaudeCode.usage("/opt/acme/bin/claude"),
        Some(vec![
            "/opt/acme/bin/claude".to_string(),
            "-p".to_string(),
            "--no-session-persistence".to_string(),
            "--setting-sources".to_string(),
            "user".to_string(),
            "/usage".to_string(),
        ])
    );
    assert_eq!(
        Agent::ClaudeCode.tasks(Path::new("/cfg/projects"), "abc"),
        Some(PathBuf::from("/cfg/tasks/abc"))
    );
    assert_eq!(
        Agent::ClaudeCode.subagents(Path::new("/cfg/projects/demo/abc.jsonl")),
        Some(PathBuf::from("/cfg/projects/demo/abc/subagents"))
    );
}
