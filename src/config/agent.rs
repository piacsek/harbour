use toml::{Spanned, Value};

use super::{Reader, Refusal, Setting, Source, default, from_file};
use crate::agent::Agent;
use crate::icons::CodexIcon;

pub(super) const AGENT_VARIABLE: &str = "HARBOUR_AGENT";
const AGENTS: &str = "expected \"claude\" or \"codex\"";
const CODEX_ICON: &str = "expected \"console\" or \"openai\"";

pub(super) fn parse_agent(name: &str) -> Result<Agent, String> {
    [Agent::ClaudeCode, Agent::Codex]
        .into_iter()
        .find(|agent| agent.program() == name)
        .ok_or_else(|| format!("{name:?} is not an agent; {AGENTS}"))
}

pub(super) fn chosen(
    variable: Option<Setting<Vec<String>>>,
    written: Option<Agent>,
    command: Option<&Setting<Vec<String>>>,
) -> Result<Setting<Agent>, Refusal> {
    match variable {
        Some(setting) => Ok(Setting {
            value: parse_agent(&setting.value[0])
                .map_err(|what| Refusal(format!("{AGENT_VARIABLE}: {what}")))?,
            source: setting.source,
        }),
        None => Ok(written.map_or_else(|| default(inferred(command)), from_file)),
    }
}

fn inferred(command: Option<&Setting<Vec<String>>>) -> Agent {
    let program = command
        .and_then(|command| command.value.first())
        .map_or("", String::as_str);
    if Agent::Codex.runs(program) {
        Agent::Codex
    } else {
        Agent::ClaudeCode
    }
}

pub(super) fn command(
    given: Option<Setting<Vec<String>>>,
    agent: &Setting<Agent>,
) -> Result<Setting<Vec<String>>, Refusal> {
    let command = given.unwrap_or_else(|| default(vec![agent.value.program().to_string()]));
    fits(agent, &command)?;
    Ok(command)
}

fn fits(agent: &Setting<Agent>, command: &Setting<Vec<String>>) -> Result<(), Refusal> {
    let program = command.value.first().map_or("", String::as_str);
    let Some(other) = [Agent::ClaudeCode, Agent::Codex]
        .into_iter()
        .find(|other| *other != agent.value && other.runs(program))
    else {
        return Ok(());
    };
    Err(Refusal(format!(
        "{} runs {:?} but {} is {:?}",
        named(&command.source, "session_command"),
        other.program(),
        named(&agent.source, "agent"),
        agent.value.program()
    )))
}

fn named(source: &Source, key: &'static str) -> &'static str {
    match source {
        Source::Variable(name) => name,
        _ => key,
    }
}

impl Reader<'_> {
    pub(super) fn agent(&self, value: Option<Spanned<Value>>) -> Result<Option<Agent>, Refusal> {
        let Some(value) = value else {
            return Ok(None);
        };
        let parsed = match value.get_ref() {
            Value::String(name) => parse_agent(name),
            _ => Err(AGENTS.to_string()),
        };
        parsed
            .map(Some)
            .map_err(|what| self.refusal(&value.span(), "agent", &what))
    }

    pub(super) fn codex_icon(
        &self,
        value: Option<Spanned<Value>>,
    ) -> Result<Option<CodexIcon>, Refusal> {
        let Some(value) = value else {
            return Ok(None);
        };
        match value.get_ref() {
            Value::String(name) if name == "console" => Ok(Some(CodexIcon::Console)),
            Value::String(name) if name == "openai" => Ok(Some(CodexIcon::Openai)),
            _ => Err(self.refusal(&value.span(), "codex_icon", CODEX_ICON)),
        }
    }
}
