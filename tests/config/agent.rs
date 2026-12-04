use std::ffi::OsString;
use std::path::Path;

use harbour::agent::Agent;
use harbour::agent::codex::hook;
use harbour::config::{Config, Source};
use harbour::icons::CodexIcon;

use crate::{read_at, read_with, words, write_config};

const CODEX_SH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/codex-sh/codex");

#[test]
fn without_a_setting_the_agent_is_claude_code() {
    let home = tempfile::tempdir().unwrap();

    let config = read_at(home.path(), None).unwrap();

    assert_eq!(config.agent().value, Agent::ClaudeCode);
    assert_eq!(config.agent().source, Source::Default);
}

#[test]
fn the_file_chooses_codex_and_its_program_becomes_the_default_command() {
    let home = tempfile::tempdir().unwrap();
    write_config(home.path(), "agent = \"codex\"\n");

    let config = read_at(home.path(), None).unwrap();

    assert_eq!(config.agent().value, Agent::Codex);
    assert_eq!(config.agent().source, Source::File);
    assert_eq!(config.session_command().value, words(&["codex"]));
    assert!(!config.names_sessions());
}

#[test]
fn the_agent_variable_outranks_the_file() {
    let home = tempfile::tempdir().unwrap();
    write_config(home.path(), "agent = \"claude\"\n");

    let config = read_with(home.path(), &[("HARBOUR_AGENT", "codex")]);

    assert_eq!(config.agent().value, Agent::Codex);
    assert_eq!(config.agent().source, Source::Variable("HARBOUR_AGENT"));
}

#[test]
fn an_empty_agent_variable_counts_as_unset() {
    let home = tempfile::tempdir().unwrap();
    write_config(home.path(), "agent = \"codex\"\n");

    let config = read_with(home.path(), &[("HARBOUR_AGENT", "")]);

    assert_eq!(config.agent().value, Agent::Codex);
    assert_eq!(config.agent().source, Source::File);
}

#[test]
fn an_agent_variable_harbour_does_not_know_is_refused_naming_it() {
    let home = tempfile::tempdir().unwrap();

    let refused = refused_with(home.path(), "acme");

    assert_eq!(
        refused,
        "HARBOUR_AGENT: \"acme\" is not an agent; expected \"claude\" or \"codex\""
    );
}

#[test]
fn an_agent_in_the_file_harbour_does_not_know_is_refused_naming_it() {
    let home = tempfile::tempdir().unwrap();
    let path = write_config(home.path(), "nerd_font = true\nagent = \"Codex\"\n");

    let refused = read_at(home.path(), None).err().unwrap().to_string();

    assert_eq!(
        refused,
        format!(
            "{}:2: agent: \"Codex\" is not an agent; expected \"claude\" or \"codex\"",
            path.display()
        )
    );
}

#[test]
fn an_agent_that_is_not_a_string_is_refused() {
    let home = tempfile::tempdir().unwrap();
    let path = write_config(home.path(), "agent = 1\n");

    let refused = read_at(home.path(), None).err().unwrap().to_string();

    assert_eq!(
        refused,
        format!(
            "{}:1: agent: expected \"claude\" or \"codex\"",
            path.display()
        )
    );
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
fn a_session_command_running_claude_under_codex_is_refused_naming_both() {
    let home = tempfile::tempdir().unwrap();
    write_config(
        home.path(),
        "agent = \"codex\"\nsession_command = [\"/opt/acme/bin/claude\", \"--model\", \"opus\"]\n",
    );

    let refused = read_at(home.path(), None).err().unwrap().to_string();

    assert_eq!(
        refused,
        "session_command runs \"claude\" but agent is \"codex\""
    );
}

#[test]
fn without_an_agent_a_session_command_running_codex_makes_the_agent_codex() {
    let home = tempfile::tempdir().unwrap();
    write_config(home.path(), "session_command = [\"/opt/acme/bin/codex\"]\n");

    let config = read_at(home.path(), None).unwrap();

    assert_eq!(config.agent().value, Agent::Codex);
    assert_eq!(config.agent().source, Source::Default);
    assert_eq!(
        config.session_command().value,
        words(&["/opt/acme/bin/codex"])
    );
    assert!(!config.names_sessions());
}

#[test]
fn without_an_agent_a_session_command_variable_running_codex_makes_the_agent_codex() {
    let home = tempfile::tempdir().unwrap();

    let config = read_with(home.path(), &[("HARBOUR_SESSION_COMMAND", "codex")]);

    assert_eq!(config.agent().value, Agent::Codex);
    assert_eq!(config.agent().source, Source::Default);
}

#[test]
fn without_an_agent_a_session_command_running_another_program_keeps_claude_code() {
    let home = tempfile::tempdir().unwrap();
    write_config(
        home.path(),
        "session_command = [\"acme-wrap\", \"codex\"]\n",
    );

    let config = read_at(home.path(), None).unwrap();

    assert_eq!(config.agent().value, Agent::ClaudeCode);
    assert_eq!(config.agent().source, Source::Default);
}

#[test]
fn a_session_command_running_codex_under_a_written_claude_agent_is_refused() {
    let home = tempfile::tempdir().unwrap();
    write_config(
        home.path(),
        "agent = \"claude\"\nsession_command = [\"codex\"]\n",
    );

    let refused = read_at(home.path(), None).err().unwrap().to_string();

    assert_eq!(
        refused,
        "session_command runs \"codex\" but agent is \"claude\""
    );
}

#[test]
fn a_session_command_variable_running_the_other_agent_is_refused_naming_the_variables() {
    let home = tempfile::tempdir().unwrap();
    let variables = [
        ("HOME", home.path().as_os_str().to_owned()),
        ("HARBOUR_AGENT", OsString::from("codex")),
        ("HARBOUR_SESSION_COMMAND", OsString::from("claude")),
    ];

    let refused = Config::read(|name| {
        variables
            .iter()
            .find(|(variable, _)| *variable == name)
            .map(|(_, value)| value.clone())
    })
    .err()
    .unwrap()
    .to_string();

    assert_eq!(
        refused,
        "HARBOUR_SESSION_COMMAND runs \"claude\" but HARBOUR_AGENT is \"codex\""
    );
}

#[test]
fn a_wrapper_with_another_name_may_run_either_agent() {
    let home = tempfile::tempdir().unwrap();
    write_config(
        home.path(),
        "agent = \"codex\"\nsession_command = [\"acme-wrap\", \"claude\"]\n",
    );

    let config = read_at(home.path(), None).unwrap();

    assert_eq!(
        config.session_command().value,
        words(&["acme-wrap", "claude"])
    );
}

#[test]
fn harbour_config_under_codex_says_when_its_hook_cannot_be_installed() {
    let home = tempfile::tempdir().unwrap();
    let codex = home.path().join("acme-codex");
    std::fs::create_dir(&codex).unwrap();
    let file = hook::config_file(&codex);
    std::fs::write(&file, "hooks = 1\n").unwrap();

    let output = config_with_codex(home.path(), &codex, "codex");

    let line = hook::not_installed(&hook::check(&file).unwrap_err());
    let printed = String::from_utf8_lossy(&output.stdout).into_owned();
    assert_eq!(printed.lines().last(), Some(line.as_str()), "{printed}");
    assert!(output.status.success());
}

#[test]
fn harbour_config_under_claude_code_leaves_codexs_hook_out() {
    let home = tempfile::tempdir().unwrap();
    let codex = home.path().join("acme-codex");
    std::fs::create_dir(&codex).unwrap();
    std::fs::write(hook::config_file(&codex), "hooks = 1\n").unwrap();

    let output = config_running(home.path(), &codex, "claude", &["/bin/sh"]);

    let printed = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(!printed.contains(&not_installed()), "{printed}");
}

#[test]
fn harbour_config_under_codex_says_nothing_of_a_hook_it_can_install() {
    let home = tempfile::tempdir().unwrap();
    let codex = home.path().join("acme-codex");

    let output = config_with_codex(home.path(), &codex, "codex");

    let printed = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(!printed.contains(&not_installed()), "{printed}");
    assert!(!codex.exists());
}

#[test]
fn harbour_config_under_an_older_codex_says_it_adds_no_hook_to_it() {
    let home = tempfile::tempdir().unwrap();
    let codex = home.path().join("acme-codex");
    std::fs::create_dir(&codex).unwrap();
    std::fs::write(hook::config_file(&codex), "hooks = 1\n").unwrap();
    let session = ["/usr/bin/env", "ACME_CODEX_VERSION=0.150.0", CODEX_SH];

    let output = config_running(home.path(), &codex, "codex", &session);

    let printed = String::from_utf8_lossy(&output.stdout).into_owned();
    assert_eq!(
        printed.lines().last(),
        Some(hook::NOT_SUPPORTED),
        "{printed}"
    );
    assert!(output.status.success());
}

#[test]
fn harbour_config_under_a_codex_that_does_not_say_its_version_says_so() {
    let home = tempfile::tempdir().unwrap();
    let codex = home.path().join("acme-codex");
    std::fs::create_dir(&codex).unwrap();
    std::fs::write(hook::config_file(&codex), "hooks = 1\n").unwrap();
    let session = ["/usr/bin/env", "ACME_CODEX_VERSION=acme", CODEX_SH];

    let output = config_running(home.path(), &codex, "codex", &session);

    let printed = String::from_utf8_lossy(&output.stdout).into_owned();
    assert_eq!(
        printed.lines().last(),
        Some(hook::VERSION_UNKNOWN),
        "{printed}"
    );
    assert!(output.status.success());
}

#[test]
fn harbour_config_under_codex_with_a_relative_home_says_why_no_hook_is_installed() {
    let home = tempfile::tempdir().unwrap();

    let output = config_running(home.path(), Path::new("acme-codex"), "codex", &[CODEX_SH]);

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

fn refused_with(home: &Path, agent: &str) -> String {
    let home = home.as_os_str().to_owned();
    let agent = OsString::from(agent);
    match Config::read(move |name| match name {
        "HOME" => Some(home.clone()),
        "HARBOUR_AGENT" => Some(agent.clone()),
        _ => None,
    }) {
        Ok(_) => "read without a refusal".to_string(),
        Err(refusal) => refusal.to_string(),
    }
}

fn config_with_codex(home: &Path, codex: &Path, agent: &str) -> std::process::Output {
    config_running(home, codex, agent, &[CODEX_SH])
}

fn config_running(
    home: &Path,
    codex: &Path,
    agent: &str,
    session: &[&str],
) -> std::process::Output {
    write_config(home, &format!("session_command = {session:?}\n"));
    std::process::Command::new(env!("CARGO_BIN_EXE_harbour"))
        .arg("config")
        .env("HOME", home)
        .env_remove("XDG_CONFIG_HOME")
        .env_remove("HARBOUR_EDITOR")
        .env_remove("HARBOUR_DIR_PICKER")
        .env_remove("HARBOUR_SESSION_COMMAND")
        .env("HARBOUR_AGENT", agent)
        .env("CODEX_HOME", codex)
        .output()
        .unwrap()
}
