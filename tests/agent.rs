use std::path::{Path, PathBuf};

use harbour::agent::{Agent, claude};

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

    assert_eq!(claude::registry(home), PathBuf::from("/cfg/sessions"));
    assert_eq!(
        Agent::ClaudeCode.transcripts(home),
        Path::new("/cfg/projects")
    );
}

#[test]
fn a_claude_code_transcript_is_named_after_its_session_id() {
    assert_eq!(claude::transcript_file("abc"), "abc.jsonl");
    assert_eq!(claude::transcript_id("abc.jsonl"), Some("abc"));
    assert_eq!(claude::transcript_id("abc.json"), None);
}

#[test]
fn a_claude_code_session_starts_named_and_resumes_by_its_id() {
    let command = vec!["claude".to_string(), "--model".to_string()];

    assert_eq!(claude::start_arguments("abc"), ["--session-id", "abc"]);
    assert_eq!(
        claude::resume(&command, "abc"),
        ["claude", "--model", "--resume", "abc"]
    );
}

#[test]
fn a_claude_code_argument_that_picks_a_conversation_is_recognised() {
    assert!(claude::chooses_a_conversation("--continue"));
    assert!(claude::chooses_a_conversation("--resume"));
    assert!(claude::chooses_a_conversation("--resume=abc"));
    assert!(claude::chooses_a_conversation("--session-id"));
    assert!(claude::chooses_a_conversation("-c"));
    assert!(claude::chooses_a_conversation("-r"));
    assert!(!claude::chooses_a_conversation("--model"));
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
        claude::tasks(Path::new("/cfg/projects"), "abc"),
        Some(PathBuf::from("/cfg/tasks/abc"))
    );
    assert_eq!(
        Agent::ClaudeCode.subagents(Path::new("/cfg/projects/demo/abc.jsonl")),
        Some(PathBuf::from("/cfg/projects/demo/abc/subagents"))
    );
}

#[test]
fn codex_runs_the_codex_program_and_is_named_codex() {
    assert_eq!(Agent::Codex.program(), "codex");
    assert_eq!(Agent::Codex.name(), "Codex");
    assert!(Agent::Codex.runs("/opt/acme/bin/codex"));
    assert!(!Agent::Codex.runs("/opt/acme/bin/claude"));
}

#[test]
fn codex_keeps_its_rollouts_under_codex_home_else_home() {
    let home = Some(PathBuf::from("/home/acme"));

    assert_eq!(Agent::Codex.home_variable(), "CODEX_HOME");
    assert_eq!(
        Agent::Codex.home(Some(PathBuf::from("/cx")), home.clone()),
        Some(PathBuf::from("/cx"))
    );
    assert_eq!(
        Agent::Codex.home(None, home),
        Some(PathBuf::from("/home/acme/.codex"))
    );
    assert_eq!(
        Agent::Codex.transcripts(Path::new("/cx")),
        Path::new("/cx/sessions")
    );
}

#[test]
fn only_claude_code_sessions_are_named_by_harbour() {
    assert!(!Agent::Codex.names_sessions());
    assert!(Agent::ClaudeCode.names_sessions());
}

#[test]
fn codex_has_no_usage_report_or_subagents() {
    assert_eq!(Agent::Codex.usage("codex"), None);
    assert_eq!(
        Agent::Codex.subagents(Path::new("/cx/sessions/2026/12/04/rollout.jsonl")),
        None
    );
}

#[test]
fn codex_resumes_a_conversation_with_its_resume_subcommand() {
    let command = vec!["codex".to_string(), "--search".to_string()];

    assert_eq!(
        Agent::Codex.resume(&command, "abc"),
        ["codex", "--search", "resume", "abc"]
    );
    assert_eq!(
        Agent::ClaudeCode.resume(&command, "abc"),
        claude::resume(&command, "abc")
    );
}

#[test]
fn codex_resumes_with_only_the_options_of_a_command_that_picks_a_conversation() {
    let words = |text: &str| text.split(' ').map(String::from).collect::<Vec<_>>();

    assert_eq!(
        Agent::Codex.resume(&words("codex -m o3 resume --last"), "abc"),
        ["codex", "-m", "o3", "resume", "abc"]
    );
    assert_eq!(
        Agent::Codex.resume(&words("codex --search fix-the-login"), "abc"),
        ["codex", "--search", "resume", "abc"]
    );
    assert_eq!(
        Agent::Codex.resume(&words("codex --model=o3 -c model=o3 --oss"), "abc"),
        [
            "codex",
            "--model=o3",
            "-c",
            "model=o3",
            "--oss",
            "resume",
            "abc"
        ]
    );
}

#[test]
fn codex_behind_a_wrapper_resumes_after_the_wrapper() {
    let words = |text: &str| text.split(' ').map(String::from).collect::<Vec<_>>();

    assert_eq!(
        Agent::Codex.resume(&words("env ACME=1 /opt/acme/codex -m o3 fix-it"), "abc"),
        [
            "env",
            "ACME=1",
            "/opt/acme/codex",
            "-m",
            "o3",
            "resume",
            "abc"
        ]
    );
    assert_eq!(
        Agent::Codex.resume(&words("npx @openai/codex --search"), "abc"),
        ["npx", "@openai/codex", "--search", "resume", "abc"]
    );
    assert_eq!(
        Agent::Codex.resume(&words("acme-agent --fast"), "abc"),
        ["acme-agent", "--fast", "resume", "abc"]
    );
}

#[test]
fn codex_resumes_without_the_images_of_the_first_ask() {
    let words = |text: &str| text.split(' ').map(String::from).collect::<Vec<_>>();

    assert_eq!(
        Agent::Codex.resume(&words("codex -i a.png b.png --search"), "abc"),
        ["codex", "--search", "resume", "abc"]
    );
    assert_eq!(
        Agent::Codex.resume(&words("codex --image=a.png --oss"), "abc"),
        ["codex", "--oss", "resume", "abc"]
    );
}

#[test]
fn codex_resumes_past_a_variable_whose_path_ends_in_codex() {
    let words = |text: &str| text.split(' ').map(String::from).collect::<Vec<_>>();

    assert_eq!(
        Agent::Codex.resume(&words("env CODEX_HOME=/work/codex codex --search"), "abc"),
        [
            "env",
            "CODEX_HOME=/work/codex",
            "codex",
            "--search",
            "resume",
            "abc"
        ]
    );
}

#[test]
fn codex_resumes_with_the_options_before_a_double_dash() {
    let words = |text: &str| text.split(' ').map(String::from).collect::<Vec<_>>();

    assert_eq!(
        Agent::Codex.resume(&words("codex --search -- --fix-it"), "abc"),
        ["codex", "--search", "resume", "abc"]
    );
}
