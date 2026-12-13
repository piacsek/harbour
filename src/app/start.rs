use std::path::Path;
use std::time::SystemTime;

use super::{App, Entry, folder_name, hook, refusal, remember, user_home};
use crate::agent::{Agent, claude};
use crate::repo;
use crate::session::{Role, Session};
use crate::transcript::{self, Transcript};

impl App {
    pub(super) fn start_with(&mut self, command: &[String]) {
        self.start_in(command, &self.home.clone());
    }

    pub(super) fn start_in(&mut self, command: &[String], directory: &Path) {
        self.start_as(Agent::ClaudeCode, command, directory);
    }

    pub(super) fn start_as(&mut self, agent: Agent, command: &[String], directory: &Path) {
        let started_at = SystemTime::now();
        let transcript = self
            .transcripts
            .as_deref()
            .filter(|_| self.naming && agent.names_sessions())
            .and_then(|projects| {
                let id = transcript::new_session_id().ok()?;
                Some(Transcript::new(projects, &id).since(started_at))
            });
        let mut command = command.to_vec();
        if let Some(transcript) = &transcript {
            command.extend(claude::start_arguments(transcript.session_id()));
        }
        let hook_failure = self.install_codex_hook(agent);
        let card = hook::new_card(agent);
        match Session::start(
            self.transport,
            card.as_deref().map_or(Role::Agent, Role::Card),
            &command,
            directory,
            self.pane.height,
            self.pane.width,
        ) {
            Ok(session) => {
                self.failed = self.told_codex(hook_failure);
                self.started += 1;
                self.named += 1;
                self.sessions.push(Entry {
                    id: self.started,
                    agent,
                    name: format!("{} {}", folder_name(directory), self.named),
                    given: None,
                    session: Some(session),
                    started_at,
                    used_at: started_at,
                    record: None,
                    place: repo::place(directory, user_home().as_deref()),
                    exited_at: None,
                    exited_wall: None,
                    transcript,
                    editors: Vec::new(),
                    editor: None,
                    on_editor: false,
                    seen: directory.to_path_buf(),
                    followed: false,
                    directory: directory.to_path_buf(),
                    remembered: None,
                    left: Vec::new(),
                    kept: None,
                    why: remember::STOPPED,
                    reservation: None,
                    card,
                });
                self.selected = self.sessions.len() - 1;
                self.started_in(directory);
                self.regroup();
            }
            Err(error) => {
                self.failed = Some(refusal(command.first().map_or("", String::as_str), &error))
            }
        }
    }
}
