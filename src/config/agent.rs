use toml::{Spanned, Value};

use super::{Config, Reader, Refusal, Source};
use crate::agent::{Agent, claude};
use crate::icons::CodexIcon;

const CODEX_ICON: &str = "expected \"console\" or \"openai\"";
pub(super) const VARIABLE: &str = "HARBOUR_AGENT";
const LEFT: &str =
    "n picks the agent, and session_command runs for the agent its words name, else Claude Code";

pub(super) fn left(in_file: bool, in_variable: bool) -> Vec<&'static str> {
    [(in_file, "the file's agent line"), (in_variable, VARIABLE)]
        .into_iter()
        .filter_map(|(set, name)| set.then_some(name))
        .collect()
}

impl Config {
    pub fn command_for(&self, agent: Agent) -> Vec<String> {
        if self.applies_to(agent) {
            self.session_command.value.clone()
        } else {
            vec![agent.program().to_string()]
        }
    }

    pub fn names_sessions(&self) -> bool {
        let command = &self.session_command;
        !self.applies_to(Agent::ClaudeCode)
            || !matches!(command.source, Source::Variable(_))
                && Agent::ClaudeCode.runs(&command.value[0])
                && !command.value[1..]
                    .iter()
                    .any(|word| claude::chooses_a_conversation(word))
    }

    pub(super) fn agent_note(&self) -> Option<String> {
        (!self.left_agent.is_empty())
            .then(|| format!("agent: ignored ({}); {LEFT}", self.left_agent.join(", ")))
    }

    fn applies_to(&self, agent: Agent) -> bool {
        let runs = self
            .session_command
            .value
            .iter()
            .filter(|word| !word.starts_with('-') && !word.contains('='))
            .find_map(|word| {
                [Agent::ClaudeCode, Agent::Codex]
                    .into_iter()
                    .find(|each| each.runs(word))
            });
        runs.unwrap_or(Agent::ClaudeCode) == agent
    }
}

impl Reader<'_> {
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
