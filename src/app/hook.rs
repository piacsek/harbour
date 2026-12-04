use std::path::{Path, PathBuf};

use super::App;
use crate::agent::Agent;
use crate::agent::codex::hook;
use crate::registry::{Record, Status};
use crate::transcript::Transcript;

pub(super) struct CodexHooks {
    config: PathBuf,
    statuses: PathBuf,
    supported: Option<bool>,
    told: bool,
}

impl App {
    pub fn with_rollouts(mut self, sessions: PathBuf) -> App {
        self.rollouts = Some(sessions);
        self
    }

    pub fn with_codex_hooks(mut self, config: PathBuf, statuses: PathBuf) -> App {
        self.codex_hooks = Some(CodexHooks {
            config,
            statuses,
            supported: None,
            told: false,
        });
        self
    }

    pub(super) fn install_codex_hook(&mut self, agent: Agent) -> Option<String> {
        let command = &self.command;
        let hooks = self
            .codex_hooks
            .as_mut()
            .filter(|_| agent == Agent::Codex)?;
        if !*hooks
            .supported
            .get_or_insert_with(|| hook::supported(command))
        {
            return None;
        }
        let failure = hook::install(&hooks.config).err()?;
        if std::mem::replace(&mut hooks.told, true) {
            return None;
        }
        Some(hook::not_installed(&failure))
    }

    pub(super) fn forget_codex_wait(&self, agent: Agent, id: &str) {
        if let Some(hooks) = self.codex_hooks.as_ref().filter(|_| agent == Agent::Codex) {
            hook::forget(&hooks.statuses, id);
        }
    }

    pub(super) fn codex_statuses(&self) -> Option<PathBuf> {
        self.codex_hooks
            .as_ref()
            .map(|hooks| hooks.statuses.clone())
    }
}

pub(super) fn waited(record: &mut Record, transcript: &Transcript, statuses: &Path) {
    if let Some(at) = hook::waiting(statuses, transcript.session_id(), transcript.moved_on()) {
        record.status = Status::Waiting;
        record.waiting_for = Some(hook::WAITING_FOR.to_string());
        record.status_since = Some(at);
    }
}
