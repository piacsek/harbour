use std::fs;
use std::panic;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::Duration;

use harbour::agent::Agent;
use harbour::demo::{self, Registry};
use harbour::registry::Status;
use harbour::transcript::{Tasks, Transcript};

#[test]
fn the_demo_registry_is_created_in_its_parent_and_removed_when_dropped() {
    let scratch = tempfile::tempdir().unwrap();

    let registry = Registry::create_in(scratch.path()).unwrap();
    let path = registry.path().to_path_buf();
    std::fs::write(path.join("1.json"), "{}").unwrap();
    assert!(path.is_dir());
    assert_eq!(path.parent(), Some(scratch.path()));
    drop(registry);

    assert!(!path.exists());
}

#[test]
fn two_demo_registries_in_one_parent_never_share_a_directory() {
    let scratch = tempfile::tempdir().unwrap();

    let first = Registry::create_in(scratch.path()).unwrap();
    let second = Registry::create_in(scratch.path()).unwrap();

    assert_ne!(first.path(), second.path());
}

#[test]
fn the_demo_registry_is_removed_when_a_panic_unwinds() {
    let scratch = tempfile::tempdir().unwrap();
    let parent = scratch.path().to_path_buf();

    let unwound = panic::catch_unwind(|| {
        let _registry = Registry::create_in(&parent).unwrap();
        panic!("acme demo failed");
    });

    assert!(unwound.is_err());
    assert_eq!(std::fs::read_dir(scratch.path()).unwrap().count(), 0);
}

#[test]
fn every_demo_transcript_names_a_checkout_inside_the_demo() {
    let scratch = tempfile::tempdir().unwrap();
    let registry = Registry::create_in(scratch.path()).unwrap();
    let root = registry.path();

    let idle = transcript_cwd(
        root,
        &demo::idle(root),
        "1d9f4c62-8e07-4a3b-b5c1-f2a6e8d03c97",
    );
    let working = transcript_cwd(
        root,
        &demo::working(root),
        "6f0c2a9e-31d4-4b7a-9e58-0d2c7f41a3b6",
    );
    let blocked = transcript_cwd(
        root,
        &demo::blocked(root),
        "b83e5d17-c0a2-4f69-8d14-7e9a2b6c05f1",
    );

    assert_eq!(idle, root.join("acme-web"));
    assert_eq!(working, root.join("acme-api"));
    assert_eq!(blocked, root.join("acme-api"));
    assert!(root.join("acme-web/.git/HEAD").is_file());
    assert!(root.join("acme-api/.git/HEAD").is_file());
}

#[test]
fn the_demos_stopped_session_has_a_title_of_its_own() {
    let scratch = tempfile::tempdir().unwrap();
    let registry = Registry::create_in(scratch.path()).unwrap();

    let recalled = demo::stopped(registry.path()).recall();

    assert_eq!(
        recalled[0].given_title.as_deref(),
        Some("acme-docs cleanup")
    );
}

#[test]
fn the_demo_shows_a_session_with_open_tasks_and_one_with_every_task_done() {
    let scratch = tempfile::tempdir().unwrap();
    let registry = Registry::create_in(scratch.path()).unwrap();
    let root = registry.path();

    let working = tasks_of(
        root,
        &demo::working(root),
        "6f0c2a9e-31d4-4b7a-9e58-0d2c7f41a3b6",
    );
    let idle = tasks_of(
        root,
        &demo::idle(root),
        "1d9f4c62-8e07-4a3b-b5c1-f2a6e8d03c97",
    );

    assert_eq!(working, Some(Tasks { done: 3, total: 7 }));
    assert_eq!(idle, Some(Tasks { done: 4, total: 4 }));
}

#[test]
fn each_demo_session_shows_the_tool_it_ran_last() {
    let scratch = tempfile::tempdir().unwrap();
    let registry = Registry::create_in(scratch.path()).unwrap();
    let root = registry.path();

    let working = tool_of(
        root,
        &demo::working(root),
        "6f0c2a9e-31d4-4b7a-9e58-0d2c7f41a3b6",
    );
    let blocked = tool_of(
        root,
        &demo::blocked(root),
        "b83e5d17-c0a2-4f69-8d14-7e9a2b6c05f1",
    );
    let idle = tool_of(
        root,
        &demo::idle(root),
        "1d9f4c62-8e07-4a3b-b5c1-f2a6e8d03c97",
    );

    assert_eq!(working.as_deref(), Some("Bash cargo test retry"));
    assert_eq!(blocked.as_deref(), Some("Bash cargo publish -p acme-api"));
    assert_eq!(idle.as_deref(), Some("Edit src/api/client.ts"));
}

#[test]
fn the_demos_working_session_runs_two_subagents() {
    let scratch = tempfile::tempdir().unwrap();
    let registry = Registry::create_in(scratch.path()).unwrap();
    let root = registry.path();

    let subagents = subagents_of(
        root,
        &demo::working(root),
        "6f0c2a9e-31d4-4b7a-9e58-0d2c7f41a3b6",
    );

    assert_eq!(subagents, 2);
}

#[test]
fn the_demos_codex_session_writes_a_working_rollout_of_its_checkout() {
    let scratch = tempfile::tempdir().unwrap();
    let registry = Registry::create_in(scratch.path()).unwrap();
    let root = registry.path();
    let checkout = demo::checkout(root, "acme-cli", "json-output");
    let command = demo::codex(root);
    let mut transcript = Transcript::rollout(&demo::rollouts(root), &checkout);
    let mut child = Command::new(&command[0])
        .args(&command[1..])
        .current_dir(&checkout)
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    for _ in 0..100 {
        transcript.read_now();
        if transcript.facts().title.is_some() {
            break;
        }
        sleep(Duration::from_millis(50));
    }
    child.kill().unwrap();
    child.wait().unwrap();

    assert_eq!(
        transcript.facts().title.as_deref(),
        Some("Add a --json flag to acme-cli")
    );
    assert_eq!(
        transcript
            .facts()
            .tool
            .as_ref()
            .map(ToString::to_string)
            .as_deref(),
        Some("exec_command cargo test -p acme-cli")
    );
    assert_eq!(
        transcript.record().map(|record| record.status),
        Some(Status::Busy)
    );
}

#[test]
fn the_demos_update_is_one_minor_release_above_the_running_one() {
    assert_eq!(demo::update("0.59.2"), "0.60.0");
}

#[test]
fn a_dev_builds_demo_update_is_the_first_minor_release() {
    assert_eq!(demo::update("0.0.0"), "0.1.0");
}

fn subagents_of(registry: &Path, command: &[String], id: &str) -> usize {
    let mut transcript = Transcript::new(&Agent::ClaudeCode.transcripts(registry), id);
    let mut child = Command::new(&command[0])
        .args(&command[1..])
        .current_dir(registry)
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    for _ in 0..100 {
        transcript.read_now();
        if transcript.facts().subagents == 2 {
            break;
        }
        sleep(Duration::from_millis(50));
    }
    child.kill().unwrap();
    child.wait().unwrap();
    transcript.facts().subagents
}

fn tool_of(registry: &Path, command: &[String], id: &str) -> Option<String> {
    transcript_cwd(registry, command, id);
    let mut transcript = Transcript::new(&Agent::ClaudeCode.transcripts(registry), id);
    transcript.read();
    transcript.facts().tool.as_ref().map(ToString::to_string)
}

fn tasks_of(registry: &Path, command: &[String], id: &str) -> Option<Tasks> {
    transcript_cwd(registry, command, id);
    let mut transcript = Transcript::new(&Agent::ClaudeCode.transcripts(registry), id);
    transcript.read();
    transcript.facts().tasks
}

fn transcript_cwd(registry: &Path, command: &[String], id: &str) -> PathBuf {
    let file = registry.join(format!("projects/demo/{id}.jsonl"));
    let mut child = Command::new(&command[0])
        .args(&command[1..])
        .current_dir(registry)
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    for _ in 0..100 {
        if fs::read_to_string(&file).is_ok_and(|text| text.ends_with('\n')) {
            break;
        }
        sleep(Duration::from_millis(50));
    }
    child.kill().unwrap();
    child.wait().unwrap();
    fs::read_to_string(&file)
        .unwrap()
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .find_map(|fields| fields.get("cwd")?.as_str().map(PathBuf::from))
        .unwrap()
}
