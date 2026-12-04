use toml::{Spanned, Value};

use super::{Config, Reader, Refusal, Source};
use crate::agent::{Agent, claude};
use crate::icons::CodexIcon;

const CODEX_ICON: &str = "expected \"console\" or \"openai\"";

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

    fn applies_to(&self, agent: Agent) -> bool {
        let program = &self.session_command.value[0];
        match [Agent::ClaudeCode, Agent::Codex]
            .into_iter()
            .find(|each| each.runs(program))
        {
            Some(runs) => runs == agent,
            None => agent == Agent::ClaudeCode,
        }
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
