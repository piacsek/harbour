use harbour::agent::Agent;
use harbour::config::Source;
use harbour::icons::CodexIcon;

use crate::{read_at, read_with, words, write_config};

#[test]
fn without_a_session_command_each_agent_runs_its_own_program() {
    let home = tempfile::tempdir().unwrap();

    let config = read_at(home.path(), None).unwrap();

    assert_eq!(config.command_for(Agent::ClaudeCode), words(&["claude"]));
    assert_eq!(config.command_for(Agent::Codex), words(&["codex"]));
    assert!(config.names_sessions());
}

#[test]
fn a_session_command_running_codex_is_codexs_and_claude_code_runs_claude() {
    let home = tempfile::tempdir().unwrap();
    write_config(
        home.path(),
        "session_command = [\"/opt/acme/bin/codex\", \"--model\", \"acme\"]\n",
    );

    let config = read_at(home.path(), None).unwrap();

    assert_eq!(
        config.command_for(Agent::Codex),
        words(&["/opt/acme/bin/codex", "--model", "acme"])
    );
    assert_eq!(config.command_for(Agent::ClaudeCode), words(&["claude"]));
    assert!(config.names_sessions());
}

#[test]
fn a_session_command_running_claude_is_claude_codes_and_codex_runs_codex() {
    let home = tempfile::tempdir().unwrap();
    write_config(
        home.path(),
        "session_command = [\"/opt/acme/bin/claude\", \"--model\", \"opus\"]\n",
    );

    let config = read_at(home.path(), None).unwrap();

    assert_eq!(
        config.command_for(Agent::ClaudeCode),
        words(&["/opt/acme/bin/claude", "--model", "opus"])
    );
    assert_eq!(config.command_for(Agent::Codex), words(&["codex"]));
}

#[test]
fn a_wrapper_running_codex_is_codexs() {
    let home = tempfile::tempdir().unwrap();
    write_config(
        home.path(),
        "session_command = [\"npx\", \"codex\", \"--model\", \"acme\"]\n",
    );

    let config = read_at(home.path(), None).unwrap();

    assert_eq!(
        config.command_for(Agent::Codex),
        words(&["npx", "codex", "--model", "acme"])
    );
    assert_eq!(config.command_for(Agent::ClaudeCode), words(&["claude"]));
}

#[test]
fn the_first_agent_program_a_wrapper_runs_decides() {
    let home = tempfile::tempdir().unwrap();
    write_config(
        home.path(),
        "session_command = [\"env\", \"ACME=1\", \"claude\", \"--append-system-prompt\", \"codex\"]\n",
    );

    let config = read_at(home.path(), None).unwrap();

    assert_eq!(
        config.command_for(Agent::ClaudeCode),
        words(&["env", "ACME=1", "claude", "--append-system-prompt", "codex"])
    );
    assert_eq!(config.command_for(Agent::Codex), words(&["codex"]));
}

#[test]
fn a_variable_or_an_option_naming_an_agents_path_is_not_its_program() {
    let home = tempfile::tempdir().unwrap();
    write_config(
        home.path(),
        "session_command = [\"env\", \"ACME_HOME=/opt/codex\", \"acme-wrap\", \"--config=/etc/codex\", \"claude\"]\n",
    );

    let config = read_at(home.path(), None).unwrap();

    assert_eq!(config.command_for(Agent::Codex), words(&["codex"]));
}

#[test]
fn a_wrapper_running_neither_program_is_claude_codes() {
    let home = tempfile::tempdir().unwrap();
    write_config(
        home.path(),
        "session_command = [\"acme-wrap\", \"--fast\"]\n",
    );

    let config = read_at(home.path(), None).unwrap();

    assert_eq!(
        config.command_for(Agent::ClaudeCode),
        words(&["acme-wrap", "--fast"])
    );
    assert_eq!(config.command_for(Agent::Codex), words(&["codex"]));
    assert!(!config.names_sessions());
}

#[test]
fn a_session_command_variable_running_codex_is_codexs() {
    let home = tempfile::tempdir().unwrap();

    let config = read_with(home.path(), &[("HARBOUR_SESSION_COMMAND", "codex")]);

    assert_eq!(config.command_for(Agent::Codex), words(&["codex"]));
    assert_eq!(config.command_for(Agent::ClaudeCode), words(&["claude"]));
    assert!(config.names_sessions());
}

#[test]
fn an_agent_line_left_from_an_older_harbour_is_ignored() {
    let home = tempfile::tempdir().unwrap();
    write_config(home.path(), "nerd_font = true\nagent = \"codex\"\n");

    let config = read_at(home.path(), None).unwrap();

    assert_eq!(config.command_for(Agent::ClaudeCode), words(&["claude"]));
    assert_eq!(config.command_for(Agent::Codex), words(&["codex"]));
}

#[test]
fn harbour_config_says_an_agent_line_alone_is_ignored() {
    let home = tempfile::tempdir().unwrap();
    write_config(home.path(), "agent = \"codex\"\n");

    let report = read_at(home.path(), None).unwrap().report();

    assert!(
        report.contains("\nagent: ignored (the file's agent line); n picks the agent, and session_command runs for the agent its words name, else Claude Code\n"),
        "{report}"
    );
}

#[test]
fn an_agent_line_of_any_type_is_ignored() {
    let home = tempfile::tempdir().unwrap();
    write_config(home.path(), "agent = 3\n");

    let config = read_at(home.path(), None);

    assert!(config.is_ok());
}

#[test]
fn the_agent_variable_is_not_read() {
    let home = tempfile::tempdir().unwrap();

    let config = read_with(home.path(), &[("HARBOUR_AGENT", "acme")]);

    assert_eq!(config.command_for(Agent::ClaudeCode), words(&["claude"]));
}

#[test]
fn the_codex_icon_is_the_console_by_default_and_openai_from_the_file() {
    let home = tempfile::tempdir().unwrap();
    let before = read_at(home.path(), None).unwrap();
    write_config(home.path(), "codex_icon = \"openai\"\n");

    let after = read_at(home.path(), None).unwrap();

    assert_eq!(before.codex_icon().value, CodexIcon::Console);
    assert_eq!(before.codex_icon().source, Source::Default);
    assert_eq!(after.codex_icon().value, CodexIcon::Openai);
    assert_eq!(after.codex_icon().source, Source::File);
}

#[test]
fn a_codex_icon_harbour_does_not_know_is_refused() {
    let home = tempfile::tempdir().unwrap();
    let path = write_config(home.path(), "codex_icon = \"OpenAI\"\n");

    let refused = read_at(home.path(), None).err().unwrap().to_string();

    assert_eq!(
        refused,
        format!(
            "{}:1: codex_icon: expected \"console\" or \"openai\"",
            path.display()
        )
    );
}
