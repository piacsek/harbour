use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Agent {
    ClaudeCode,
}

impl Agent {
    pub const fn program(self) -> &'static str {
        match self {
            Agent::ClaudeCode => "claude",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Agent::ClaudeCode => "Claude Code",
        }
    }

    pub fn runs(self, program: &str) -> bool {
        Path::new(program).file_name() == Some(self.program().as_ref())
    }

    pub fn home_variable(self) -> &'static str {
        match self {
            Agent::ClaudeCode => "CLAUDE_CONFIG_DIR",
        }
    }

    pub fn home(self, variable: Option<PathBuf>, home: Option<PathBuf>) -> Option<PathBuf> {
        let folder = match self {
            Agent::ClaudeCode => ".claude",
        };
        variable
            .filter(|dir| !dir.as_os_str().is_empty())
            .or_else(|| home.map(|home| home.join(folder)))
    }

    pub fn registry(self, home: &Path) -> PathBuf {
        match self {
            Agent::ClaudeCode => home.join("sessions"),
        }
    }

    pub fn transcripts(self, home: &Path) -> PathBuf {
        match self {
            Agent::ClaudeCode => home.join("projects"),
        }
    }

    pub fn transcript_file(self, session_id: &str) -> String {
        match self {
            Agent::ClaudeCode => format!("{session_id}.jsonl"),
        }
    }

    pub fn transcript_id(self, file: &str) -> Option<&str> {
        match self {
            Agent::ClaudeCode => file.strip_suffix(".jsonl"),
        }
    }

    pub fn start_arguments(self, session_id: &str) -> Vec<String> {
        match self {
            Agent::ClaudeCode => vec!["--session-id".to_string(), session_id.to_string()],
        }
    }

    pub fn resume(self, command: &[String], session_id: &str) -> Vec<String> {
        let mut resumed = command.to_vec();
        match self {
            Agent::ClaudeCode => resumed.extend(["--resume".to_string(), session_id.to_string()]),
        }
        resumed
    }

    pub fn chooses_a_conversation(self, word: &str) -> bool {
        let flag = word.split_once('=').map_or(word, |(flag, _)| flag);
        match self {
            Agent::ClaudeCode => {
                matches!(flag, "--continue" | "--resume" | "--session-id")
                    || matches!(word, "-c" | "-r")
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
        }
    }

    pub fn tasks(self, transcripts: &Path, session_id: &str) -> Option<PathBuf> {
        match self {
            Agent::ClaudeCode => Some(transcripts.parent()?.join("tasks").join(session_id)),
        }
    }

    pub fn subagents(self, transcript: &Path) -> Option<PathBuf> {
        match self {
            Agent::ClaudeCode => Some(transcript.with_extension("").join("subagents")),
        }
    }
}
