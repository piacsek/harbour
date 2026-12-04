use std::path::{Path, PathBuf};

pub fn registry(home: &Path) -> PathBuf {
    home.join("sessions")
}

pub fn transcript_file(session_id: &str) -> String {
    format!("{session_id}.jsonl")
}

pub fn transcript_id(file: &str) -> Option<&str> {
    file.strip_suffix(".jsonl")
}

pub fn start_arguments(session_id: &str) -> Vec<String> {
    vec!["--session-id".to_string(), session_id.to_string()]
}

pub fn resume(command: &[String], session_id: &str) -> Vec<String> {
    let mut resumed = command.to_vec();
    resumed.extend(["--resume".to_string(), session_id.to_string()]);
    resumed
}

pub fn chooses_a_conversation(word: &str) -> bool {
    let flag = word.split_once('=').map_or(word, |(flag, _)| flag);
    matches!(flag, "--continue" | "--resume" | "--session-id") || matches!(word, "-c" | "-r")
}

pub fn tasks(transcripts: &Path, session_id: &str) -> Option<PathBuf> {
    Some(transcripts.parent()?.join("tasks").join(session_id))
}
