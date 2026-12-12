use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

use crate::transcript::{Tool, called};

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

pub fn tool(line: &Map<String, Value>) -> Option<Tool> {
    let content = line.get("message")?.get("content")?.as_array()?;
    let (name, input) = content
        .iter()
        .rev()
        .filter(|item| item.get("type").and_then(Value::as_str) == Some("tool_use"))
        .find_map(|item| {
            let name = item.get("name")?.as_str()?;
            (!name.trim().is_empty()).then_some((name, item.get("input")))
        })?;
    let key = match name {
        "Bash" => "command",
        "Read" | "Edit" | "Write" | "MultiEdit" => "file_path",
        "NotebookEdit" => "notebook_path",
        _ => return Some(called(name, None, false)),
    };
    let main = input
        .and_then(|input| input.get(key))
        .and_then(Value::as_str);
    Some(called(name, main, key != "command"))
}
