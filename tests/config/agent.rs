use std::path::Path;

use harbour::agent::Agent;
use harbour::agent::codex::hook;
use harbour::config::Source;
use harbour::icons::CodexIcon;

use crate::{read_at, read_with, words, write_config};

const CODEX_SH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/codex-sh/codex");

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

#[test]
fn harbour_config_with_codex_on_path_says_when_its_hook_cannot_be_installed() {
    let home = tempfile::tempdir().unwrap();
    let codex = home.path().join("acme-codex");
    std::fs::create_dir(&codex).unwrap();
    let file = hook::config_file(&codex);
    std::fs::write(&file, "hooks = 1\n").unwrap();

    let output = config_with_codex(home.path(), &codex);

    let line = hook::not_installed(&hook::check(&file).unwrap_err());
    let printed = String::from_utf8_lossy(&output.stdout).into_owned();
    assert_eq!(printed.lines().last(), Some(line.as_str()), "{printed}");
    assert!(output.status.success());
}

#[test]
fn harbour_config_without_codex_on_path_leaves_its_hook_out() {
    let home = tempfile::tempdir().unwrap();
    let codex = home.path().join("acme-codex");
    std::fs::create_dir(&codex).unwrap();
    std::fs::write(hook::config_file(&codex), "hooks = 1\n").unwrap();

    let output = config_running(home.path(), &codex, &["/bin/sh"]);

    let printed = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(!printed.contains(&not_installed()), "{printed}");
}

#[test]
fn harbour_config_with_codex_on_path_says_nothing_of_a_hook_it_can_install() {
    let home = tempfile::tempdir().unwrap();
    let codex = home.path().join("acme-codex");

    let output = config_with_codex(home.path(), &codex);

    let printed = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(!printed.contains(&not_installed()), "{printed}");
    assert!(!codex.exists());
}

#[test]
fn harbour_config_with_an_older_codex_says_it_adds_no_hook_to_it() {
    let home = tempfile::tempdir().unwrap();
    let codex = home.path().join("acme-codex");
    std::fs::create_dir(&codex).unwrap();
    std::fs::write(hook::config_file(&codex), "hooks = 1\n").unwrap();
    let session = ["/usr/bin/env", "ACME_CODEX_VERSION=0.150.0", CODEX_SH];

    let output = config_running(home.path(), &codex, &session);

    let printed = String::from_utf8_lossy(&output.stdout).into_owned();
    assert_eq!(
        printed.lines().last(),
        Some(hook::NOT_SUPPORTED),
        "{printed}"
    );
    assert!(output.status.success());
}

#[test]
fn harbour_config_with_a_codex_that_does_not_say_its_version_says_so() {
    let home = tempfile::tempdir().unwrap();
    let codex = home.path().join("acme-codex");
    std::fs::create_dir(&codex).unwrap();
    std::fs::write(hook::config_file(&codex), "hooks = 1\n").unwrap();
    let session = ["/usr/bin/env", "ACME_CODEX_VERSION=acme", CODEX_SH];

    let output = config_running(home.path(), &codex, &session);

    let printed = String::from_utf8_lossy(&output.stdout).into_owned();
    assert_eq!(
        printed.lines().last(),
        Some(hook::VERSION_UNKNOWN),
        "{printed}"
    );
    assert!(output.status.success());
}

#[test]
fn harbour_config_with_codex_on_path_with_a_relative_home_says_why_no_hook_is_installed() {
    let home = tempfile::tempdir().unwrap();

    let output = config_running(home.path(), Path::new("acme-codex"), &[CODEX_SH]);

    let printed = String::from_utf8_lossy(&output.stdout).into_owned();
    assert_eq!(
        printed.lines().last(),
        Some(hook::RELATIVE_HOME),
        "{printed}"
    );
    assert!(output.status.success());
}

fn not_installed() -> String {
    let line = hook::not_installed("");
    line.split(':').next().unwrap_or_default().to_string()
}

fn config_with_codex(home: &Path, codex: &Path) -> std::process::Output {
    config_running(home, codex, &[CODEX_SH])
}

fn config_running(home: &Path, codex: &Path, session: &[&str]) -> std::process::Output {
    write_config(home, &format!("session_command = {session:?}\n"));
    std::process::Command::new(env!("CARGO_BIN_EXE_harbour"))
        .arg("config")
        .env("HOME", home)
        .env_remove("XDG_CONFIG_HOME")
        .env_remove("HARBOUR_EDITOR")
        .env_remove("HARBOUR_DIR_PICKER")
        .env_remove("HARBOUR_SESSION_COMMAND")
        .env_remove("HARBOUR_AGENT")
        .env("PATH", "/usr/bin:/bin")
        .env("CODEX_HOME", codex)
        .output()
        .unwrap()
}
