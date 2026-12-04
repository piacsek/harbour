use std::path::{Path, PathBuf};

const ROLLOUT_ID: usize = 36;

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

    pub fn registry(self, home: &Path) -> Option<PathBuf> {
        match self {
            Agent::ClaudeCode => Some(home.join("sessions")),
            Agent::Codex => None,
        }
    }

    pub fn transcripts(self, home: &Path) -> PathBuf {
        match self {
            Agent::ClaudeCode => home.join("projects"),
            Agent::Codex => home.join("sessions"),
        }
    }

    pub fn transcript_file(self, session_id: &str) -> Option<String> {
        match self {
            Agent::ClaudeCode => Some(format!("{session_id}.jsonl")),
            Agent::Codex => None,
        }
    }

    pub fn transcript_id(self, file: &str) -> Option<&str> {
        match self {
            Agent::ClaudeCode => file.strip_suffix(".jsonl"),
            Agent::Codex => {
                let stem = file.strip_prefix("rollout-")?.strip_suffix(".jsonl")?;
                stem.get(stem.len().checked_sub(ROLLOUT_ID + 1)?..)?
                    .strip_prefix('-')
            }
        }
    }

    pub fn names_sessions(self) -> bool {
        match self {
            Agent::ClaudeCode => true,
            Agent::Codex => false,
        }
    }

    pub fn start_arguments(self, session_id: &str) -> Vec<String> {
        match self {
            Agent::ClaudeCode => vec!["--session-id".to_string(), session_id.to_string()],
            Agent::Codex => Vec::new(),
        }
    }

    pub fn resume(self, command: &[String], session_id: &str) -> Vec<String> {
        let mut resumed = command.to_vec();
        let flag = match self {
            Agent::ClaudeCode => "--resume",
            Agent::Codex => "resume",
        };
        resumed.extend([flag.to_string(), session_id.to_string()]);
        resumed
    }

    pub fn chooses_a_conversation(self, word: &str) -> bool {
        let flag = word.split_once('=').map_or(word, |(flag, _)| flag);
        match self {
            Agent::ClaudeCode => {
                matches!(flag, "--continue" | "--resume" | "--session-id")
                    || matches!(word, "-c" | "-r")
            }
            Agent::Codex => matches!(word, "resume" | "fork"),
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

    pub fn tasks(self, transcripts: &Path, session_id: &str) -> Option<PathBuf> {
        match self {
            Agent::ClaudeCode => Some(transcripts.parent()?.join("tasks").join(session_id)),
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
