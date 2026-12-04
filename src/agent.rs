use std::path::{Path, PathBuf};

pub mod claude;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Agent {
    ClaudeCode,
    Codex,
}

impl Agent {
    pub const fn program(self) -> &'static str {
        match self {
            Agent::ClaudeCode => "claude",
            Agent::Codex => "codex",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Agent::ClaudeCode => "Claude Code",
            Agent::Codex => "Codex",
        }
    }

    pub fn runs(self, program: &str) -> bool {
        Path::new(program).file_name() == Some(self.program().as_ref())
    }

    pub fn home_variable(self) -> &'static str {
        match self {
            Agent::ClaudeCode => "CLAUDE_CONFIG_DIR",
            Agent::Codex => "CODEX_HOME",
        }
    }

    pub fn home(self, variable: Option<PathBuf>, home: Option<PathBuf>) -> Option<PathBuf> {
        let folder = match self {
            Agent::ClaudeCode => ".claude",
            Agent::Codex => ".codex",
        };
        variable
            .filter(|dir| !dir.as_os_str().is_empty())
            .or_else(|| home.map(|home| home.join(folder)))
    }

    pub fn transcripts(self, home: &Path) -> PathBuf {
        match self {
            Agent::ClaudeCode => home.join("projects"),
            Agent::Codex => home.join("sessions"),
        }
    }

    pub fn names_sessions(self) -> bool {
        match self {
            Agent::ClaudeCode => true,
            Agent::Codex => false,
        }
    }

    pub fn resume(self, command: &[String], session_id: &str) -> Vec<String> {
        match self {
            Agent::ClaudeCode => claude::resume(command, session_id),
            Agent::Codex => {
                let mut resumed = command.to_vec();
                resumed.extend(["resume".to_string(), session_id.to_string()]);
                resumed
            }
        }
    }

    pub fn usage(self, program: &str) -> Option<Vec<String>> {
        match self {
            Agent::ClaudeCode => Some(
                [
                    program,
                    "-p",
                    "--no-session-persistence",
                    "--setting-sources",
                    "user",
                    "/usage",
                ]
                .map(String::from)
                .to_vec(),
            ),
            Agent::Codex => None,
        }
    }

    pub fn subagents(self, transcript: &Path) -> Option<PathBuf> {
        match self {
            Agent::ClaudeCode => Some(transcript.with_extension("").join("subagents")),
            Agent::Codex => None,
        }
    }
}
