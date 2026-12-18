use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;
use std::time::SystemTime;

use super::App;
use crate::agent::Agent;
use crate::agent::codex::hook;
use crate::registry::{Record, Status};
use crate::transcript::Transcript;

pub(super) struct CodexHooks {
    config: PathBuf,
    statuses: PathBuf,
    version: Version,
    waiting_install: bool,
    told: bool,
}

enum Version {
    Unasked,
    Asking(Receiver<Option<bool>>),
    Unknown,
    Known(bool),
}

impl CodexHooks {
    fn ask(&mut self, command: &[String]) {
        let (sent, answer) = mpsc::channel();
        let command = command.to_vec();
        thread::spawn(move || sent.send(hook::version_known(&command)));
        self.version = Version::Asking(answer);
    }

    fn hear(&mut self) -> bool {
        let Version::Asking(answer) = &self.version else {
            return false;
        };
        self.version = match answer.try_recv() {
            Ok(Some(known)) => Version::Known(known),
            Ok(None) | Err(TryRecvError::Disconnected) => Version::Unknown,
            Err(TryRecvError::Empty) => return false,
        };
        true
    }

    fn installed(&mut self) -> Option<String> {
        let failure = hook::install(&self.config).err()?;
        (!self.told).then(|| hook::not_installed(&failure))
    }
}

impl App {
    pub fn with_rollouts(mut self, sessions: PathBuf) -> App {
        self.rollouts = Some(sessions);
        self
    }

    pub fn with_codex_clock(mut self, clock: Box<dyn Fn() -> SystemTime>) -> App {
        self.codex_clock = clock.into();
        self
    }

    pub fn with_codex_hooks(mut self, config: PathBuf, statuses: PathBuf) -> App {
        self.codex_hooks = Some(CodexHooks {
            config,
            statuses,
            version: Version::Unasked,
            waiting_install: false,
            told: false,
        });
        self
    }

    pub(super) fn install_codex_hook(&mut self, agent: Agent) -> Option<String> {
        let command = self.command_of(Agent::Codex);
        let hooks = self
            .codex_hooks
            .as_mut()
            .filter(|_| agent == Agent::Codex)?;
        hooks.hear();
        match hooks.version {
            Version::Known(true) => {
                hooks.waiting_install = false;
                hooks.installed()
            }
            Version::Known(false) => None,
            Version::Asking(_) => {
                hooks.waiting_install = true;
                None
            }
            Version::Unasked | Version::Unknown => {
                hooks.ask(&command);
                hooks.waiting_install = true;
                None
            }
        }
    }

    pub(super) fn told_codex(&mut self, warning: Option<String>) -> Option<String> {
        if warning.is_some()
            && let Some(hooks) = &mut self.codex_hooks
        {
            hooks.told = true;
        }
        warning
    }

    pub(super) fn hear_codex_version(&mut self) {
        let command = self.command_of(Agent::Codex);
        let codex = self.runs_agent(Agent::Codex);
        let Some(hooks) = self.codex_hooks.as_mut().filter(|_| codex) else {
            return;
        };
        if matches!(hooks.version, Version::Unasked) {
            hooks.ask(&command);
        }
        if !hooks.hear() || !std::mem::take(&mut hooks.waiting_install) {
            return;
        }
        if !matches!(hooks.version, Version::Known(true)) {
            return;
        }
        let warning = hooks.installed();
        if self.failed.is_none() && warning.is_some() {
            self.failed = self.told_codex(warning);
        }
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

pub(super) fn new_card(agent: Agent) -> Option<String> {
    (agent == Agent::Codex)
        .then(crate::transcript::new_session_id)
        .and_then(Result::ok)
}

pub(super) fn heard(transcript: &mut Transcript, card: &str, statuses: &Path) {
    if let Some(id) = hook::card(statuses, card) {
        transcript.heard(&id);
    }
}

pub(super) fn waited(
    record: &mut Record,
    transcript: &Transcript,
    statuses: &Path,
    clock: &dyn Fn() -> SystemTime,
) {
    let asked = hook::waiting(statuses, transcript.session_id(), transcript.moved_on());
    let now = clock();
    if let Some(at) = asked.filter(|at| {
        now.duration_since(*at)
            .ok()
            .is_none_or(|waited| waited >= hook::GRACE)
    }) {
        record.status = Status::Waiting;
        record.waiting_for = Some(hook::WAITING_FOR.to_string());
        record.status_since = Some(at);
    }
}
