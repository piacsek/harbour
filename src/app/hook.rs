use std::path::{Path, PathBuf};
use std::time::SystemTime;

use super::App;
use crate::agent::Agent;
use crate::agent::codex::hook;
use crate::registry::{Record, Status};
use crate::transcript::Transcript;

pub(super) struct CodexHooks {
    config: PathBuf,
    statuses: PathBuf,
}

impl App {
    pub fn with_codex_hooks(mut self, config: PathBuf, statuses: PathBuf) -> App {
        self.codex_hooks = Some(CodexHooks { config, statuses });
        self
    }

    pub(super) fn install_codex_hook(&self, agent: Agent) -> Option<String> {
        let hooks = self
            .codex_hooks
            .as_ref()
            .filter(|_| agent == Agent::Codex)?;
        hook::install(&hooks.config)
            .err()
            .map(|failure| hook::not_installed(&failure))
    }

    pub(super) fn codex_statuses(&self) -> Option<PathBuf> {
        self.codex_hooks
            .as_ref()
            .map(|hooks| hooks.statuses.clone())
    }
}

pub(super) fn waited(
    record: &mut Record,
    transcript: &Transcript,
    statuses: &Path,
    since: SystemTime,
) {
    if let Some(at) = hook::waiting(statuses, transcript.session_id(), since) {
        record.status = Status::Waiting;
        record.waiting_for = Some(hook::WAITING_FOR.to_string());
        record.status_since = Some(at);
    }
}
