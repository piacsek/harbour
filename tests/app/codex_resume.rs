use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use crossterm::event::{KeyCode, KeyModifiers};
use harbour::agent::Agent;
use harbour::agent::codex::hook;
use harbour::app::App;
use harbour::editor::Program;
use harbour::memory::{Memory, Remembered};
use harbour::state::State;
use tempfile::TempDir;

use crate::codex_waits::installed;
use crate::keeping::remembered_after_a_while;
use crate::side::{agent, editor, side};
use crate::{Screen, below, home, in_order, needs_a_terminal, pane_corner, region, script};

const ID: &str = "0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d";
const TITLE: &str = "acme fix the login test";
const OLD_DAY: &str = "2026/11/01";
const OTHER_ID: &str = "5e6f7a8b-9c0d-4e1f-a2b3-c4d5e6f7a8b9";
const CODEX_SH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/codex-sh/codex");
const HOUR: Duration = Duration::from_secs(60 * 60);

#[test]
fn a_remembered_codex_session_comes_back_as_a_stopped_card() {
    let codex = Codex::new();
    codex.rollout(OLD_DAY, ID, TITLE);
    codex.remember(ID, TITLE, 0);
    let mut screen = Screen::of(codex.app(script("exec sleep 600")));

    let shown = screen.wait_for(TITLE);

    assert_eq!(below(&shown, TITLE), "stopped");
}

#[test]
fn claude_codes_and_codexs_remembered_sessions_come_back_in_their_saved_order() {
    let codex = Codex::new();
    codex.rollout(OLD_DAY, ID, TITLE);
    codex.remember(ID, TITLE, 1);
    let claude = Memory::new(&codex.dir.path().join("state/harbour/claude"));
    claude
        .keep(&Remembered {
            session_id: OTHER_ID.to_string(),
            directory: home(),
            title: "acme claude conversation".to_string(),
            given_title: None,
            position: 0,
        })
        .unwrap();
    let mut screen = Screen::of(codex.app(script("exec sleep 600")).with_memory(claude));

    let shown = screen.wait_for_all(&[TITLE, "acme claude conversation"]);

    assert!(
        in_order(&shown, &["acme claude conversation", TITLE]),
        "{shown}"
    );
    assert_eq!(below(&shown, TITLE), "stopped");
    assert_eq!(below(&shown, "acme claude conversation"), "stopped");
}

#[test]
fn a_remembered_codex_session_whose_rollout_is_gone_stays_away() {
    let codex = Codex::new();
    codex.rollout(OLD_DAY, OTHER_ID, "acme other");
    codex.remember(ID, TITLE, 0);
    let mut screen = Screen::of(codex.app(script("exec sleep 600")));

    let shown = screen.wait_for("press n to start one");

    assert!(!shown.contains(TITLE), "{shown}");
}

#[test]
fn enter_resumes_a_stopped_codex_card_with_its_id_in_its_directory() {
    let codex = Codex::new();
    codex.rollout(OLD_DAY, ID, TITLE);
    codex.remember(ID, TITLE, 0);
    let mut screen = Screen::of(codex.app(script(
        "echo \"acme codex $0 $1 in $(basename \"$PWD\")\"; exec sleep 600",
    )));
    screen.wait_for(TITLE);

    screen.key(KeyCode::Enter, KeyModifiers::NONE);

    let resumed = format!("acme codex resume {ID} in acme-home");
    let shown = screen.wait_for(&resumed);
    assert!(shown.contains(&resumed), "{shown}");
}

#[test]
fn resuming_a_stopped_codex_card_installs_harbours_hook() {
    let codex = Codex::new();
    codex.rollout(OLD_DAY, ID, TITLE);
    codex.remember(ID, TITLE, 0);
    let config = hook::config_file(&codex.dir.path().join("codex"));
    let app = codex
        .hooked_app(script("echo 'acme codex resumed'; exec sleep 600"))
        .with_codex_hooks(config.clone(), codex.dir.path().join("state/harbour/codex"));
    let mut screen = Screen::of(app);
    screen.wait_for(TITLE);

    screen.key(KeyCode::Enter, KeyModifiers::NONE);

    screen.wait_for("acme codex resumed");
    let written = installed(&mut screen, &config);
    assert!(written.contains(hook::COMMAND), "{written}");
}

#[test]
fn resuming_a_codex_card_forgets_a_wait_left_from_before() {
    let codex = Codex::new();
    codex.rollout(OLD_DAY, ID, TITLE);
    codex.remember(ID, TITLE, 0);
    let statuses = codex.dir.path().join("state/harbour/codex");
    let input = serde_json::json!({"session_id": ID, "hook_event_name": "PermissionRequest"});
    hook::record(&statuses, input.to_string().as_bytes());
    let config = hook::config_file(&codex.dir.path().join("codex"));
    let app = codex
        .hooked_app(script("echo 'acme codex resumed'; exec sleep 600"))
        .with_codex_hooks(config, statuses.clone());
    let mut screen = Screen::of(app);
    screen.wait_for(TITLE);

    screen.key(KeyCode::Enter, KeyModifiers::NONE);

    screen.wait_for("acme codex resumed");
    assert_eq!(hook::waiting(&statuses, ID, None), None);
}

#[test]
fn a_resume_whose_hook_cannot_be_installed_focuses_the_pane_and_says_why() {
    needs_a_terminal();
    let codex = Codex::new();
    codex.rollout(OLD_DAY, ID, TITLE);
    codex.remember(ID, TITLE, 0);
    let config = codex.broken_config();
    let app = codex
        .hooked_app(script(
            "echo 'acme codex resumed'; read -r line; echo \"acme codex got: $line\"; exec sleep 600",
        ))
        .with_codex_hooks(config.clone(), codex.dir.path().join("state/harbour/codex"))
        .with_sidebar_width(100);
    let mut screen = Screen::wide(app);
    screen.wait_for(TITLE);

    screen.key(KeyCode::Enter, KeyModifiers::NONE);

    let message = not_installed(&config);
    let words: Vec<&str> = message.split(' ').collect();
    let shown = screen.wait_until(&message, |shown| {
        shown.contains("acme codex resumed") && in_order(shown, &words)
    });
    assert!(in_order(&shown, &words), "{shown}");
    screen.type_text("hi\r");
    let typed = screen.wait_for("acme codex got: hi");
    assert!(typed.contains("acme codex got: hi"), "{typed}");
}

#[test]
fn a_jump_side_by_side_to_a_stopped_codex_card_whose_hook_fails_resumes_it_beside_its_editor() {
    needs_a_terminal();
    let codex = Codex::new();
    codex.rollout(OLD_DAY, ID, TITLE);
    codex.remember(ID, TITLE, 0);
    let config = hook::config_file(&codex.dir.path().join("codex"));
    let app = codex
        .hooked_app(agent(codex.dir.path()))
        .with_codex_hooks(config.clone(), codex.dir.path().join("state/harbour/codex"))
        .with_editor(Program::new("acme-edit", editor()));
    let mut screen = Screen::of(app);
    screen.wait_for(TITLE);
    screen.press('n');
    screen.wait_for("acme agent 1");
    side(&mut screen);
    screen.wait_until("the live session side by side", |shown| {
        region(shown, 0, 60).contains("acme agent 1")
            && region(shown, 60, 60).contains("acme editor ready")
    });
    codex.broken_config();

    screen.prefixed('1');

    let message = not_installed(&config);
    let words: Vec<&str> = message
        .split(' ')
        .filter(|word| !word.contains('/'))
        .collect();
    let shown = screen.wait_until("the resumed session beside its editor", |shown| {
        region(shown, 0, 60).contains("acme agent 2")
            && region(shown, 60, 60).contains("acme editor ready")
            && in_order(shown, &words)
    });
    assert!(in_order(&shown, &words), "{shown}");
    assert_eq!(pane_corner(&shown), 60, "{shown}");
    assert!(screen.cursor().unwrap().x < 60, "{shown}");
}

#[test]
fn a_jump_side_by_side_whose_hook_and_editor_both_fail_says_both() {
    let codex = Codex::new();
    codex.rollout(OLD_DAY, ID, TITLE);
    codex.remember(ID, TITLE, 0);
    let config = hook::config_file(&codex.dir.path().join("codex"));
    let shell = codex.dir.path().join("acme-shell");
    std::os::unix::fs::symlink("/bin/sh", &shell).unwrap();
    let editor = vec![
        shell.display().to_string(),
        "-c".to_string(),
        "echo 'acme editor ready'; exec sleep 600".to_string(),
    ];
    let app = codex
        .hooked_app(agent(codex.dir.path()))
        .with_codex_hooks(config.clone(), codex.dir.path().join("state/harbour/codex"))
        .with_editor(Program::new("acme-edit", editor));
    let mut screen = Screen::of(app);
    screen.wait_for(TITLE);
    screen.press('n');
    screen.wait_for("acme agent 1");
    side(&mut screen);
    screen.wait_for("acme editor ready");
    fs::remove_file(&shell).unwrap();
    codex.broken_config();

    screen.prefixed('1');

    let message = not_installed(&config);
    let hook_words = words_of(&message);
    let shown = screen.wait_until("both failures", |shown| {
        shown.contains("acme agent 2")
            && in_order(shown, &["Could", "not", "start", "acme-edit:"])
            && in_order(shown, &hook_words)
    });
    assert!(
        in_order(&shown, &["Could", "not", "start", "acme-edit:"]),
        "{shown}"
    );
    assert!(in_order(&shown, &hook_words), "{shown}");
}

#[test]
fn a_hook_warning_lost_with_a_refused_resume_is_said_at_the_next_start() {
    let codex = Codex::new();
    let gone = codex.dir.path().join("acme-gone");
    fs::create_dir(&gone).unwrap();
    codex.rollout(OLD_DAY, ID, TITLE);
    codex.remember_in(&gone, ID, TITLE, 0);
    let config = codex.broken_config();
    let app = codex
        .hooked_app(script("echo 'acme codex ready'; exec sleep 600"))
        .with_codex_hooks(config.clone(), codex.dir.path().join("state/harbour/codex"))
        .with_sidebar_width(100);
    let mut screen = Screen::wide(app);
    screen.wait_for(TITLE);
    crate::settled(&mut screen, |_| false);
    fs::remove_dir(&gone).unwrap();
    screen.key(KeyCode::Enter, KeyModifiers::NONE);
    screen.wait_for("Not a directory");

    screen.press('n');

    let message = not_installed(&config);
    let words = words_of(&message);
    let shown = screen.wait_until(&message, |shown| in_order(shown, &words));
    assert!(in_order(&shown, &words), "{shown}");
}

#[test]
fn a_resumed_codex_card_follows_its_own_rollout_in_an_old_day_folder() {
    let codex = Codex::new();
    let rollout = codex.rollout(OLD_DAY, ID, TITLE);
    codex.remember(ID, TITLE, 0);
    fs::create_dir_all(codex.sessions().join("2026/12/03")).unwrap();
    fs::create_dir_all(codex.sessions().join("2026/12/04")).unwrap();
    let started = r#"{"type":"event_msg","payload":{"type":"task_started"}}"#;
    let mut screen = Screen::of(codex.app(script(&format!(
        "echo '{started}' >> '{}'; echo 'acme codex resumed'; exec sleep 600",
        rollout.display()
    ))));
    screen.wait_for(TITLE);

    screen.key(KeyCode::Enter, KeyModifiers::NONE);

    let working = format!("{} {TITLE}", State::Working.glyph());
    let shown = screen.wait_for_all(&["acme codex resumed", &working]);
    assert!(shown.contains(&working), "{shown}");
}

#[test]
fn enter_on_a_codex_card_whose_rollout_is_gone_drops_it() {
    let codex = Codex::new();
    let rollout = codex.rollout(OLD_DAY, ID, TITLE);
    codex.remember(ID, TITLE, 0);
    let mut screen = Screen::of(codex.app(script("echo 'acme codex resumed'; exec sleep 600")));
    screen.wait_for(TITLE);
    fs::remove_file(rollout).unwrap();

    screen.key(KeyCode::Enter, KeyModifiers::NONE);

    let shown = screen.wait_for("This conversation is gone: Codex no longer has it.");
    assert!(!shown.contains(TITLE), "{shown}");
    assert!(!shown.contains("acme codex resumed"), "{shown}");
}

#[test]
fn a_codex_session_is_remembered_by_its_rollouts_id_once_found() {
    let codex = Codex::new();
    let mut screen = Screen::of(codex.app(script("echo 'acme codex ready'; exec sleep 600")));
    screen.press('n');
    screen.wait_for("acme codex ready");

    codex.rollout("2026/12/04", ID, TITLE);
    screen.wait_for(TITLE);

    let remembered = remembered_after_a_while(&mut screen, &codex.memory());
    assert_eq!(remembered.len(), 1);
    let remembered = &remembered[0];
    assert_eq!(remembered.session_id, ID);
    assert_eq!(remembered.title, TITLE);
    assert_eq!(remembered.directory, home());
}

#[test]
fn a_codex_card_that_moves_to_a_newer_rollout_keeps_the_first_remembered() {
    let codex = Codex::new();
    let mut screen = Screen::of(codex.app(script("echo 'acme codex ready'; exec sleep 600")));
    screen.press('n');
    screen.wait_for("acme codex ready");
    codex.rollout("2026/12/04", ID, TITLE);
    screen.wait_for(TITLE);
    let first = remembered_after_a_while(&mut screen, &codex.memory());
    assert_eq!(first.len(), 1);
    std::thread::sleep(Duration::from_millis(300));

    codex.rollout("2026/12/04", OTHER_ID, "acme newer task");
    screen.wait_until("the newer task alone", |shown| {
        shown.contains("acme newer task") && !shown.contains(TITLE)
    });

    let kept = remembered_when(&mut screen, &codex.memory(), |kept| {
        kept.iter()
            .any(|remembered| remembered.session_id == OTHER_ID)
    });
    assert!(kept.iter().any(|remembered| remembered.session_id == ID));
    assert!(
        kept.iter()
            .any(|remembered| remembered.session_id == OTHER_ID)
    );
}

#[test]
fn a_codex_card_follows_a_conversation_resumed_inside_it_once_codexs_hook_names_it() {
    let codex = Codex::new();
    codex.rollout(OLD_DAY, OTHER_ID, "acme earlier task");
    let card = codex.dir.path().join("card");
    let mut screen = Screen::of(codex.carded_app(script(&format!(
        "echo \"${}\" > '{}'; echo 'acme codex ready'; exec sleep 600",
        hook::CARD,
        card.display()
    ))));
    screen.press('n');
    screen.wait_for("acme codex ready");
    codex.rollout("2026/12/04", ID, TITLE);
    screen.wait_for(TITLE);

    let card = fs::read_to_string(&card).unwrap();
    let stop = serde_json::json!({"session_id": OTHER_ID, "hook_event_name": "Stop"});
    hook::record_card(&codex.statuses(), card.trim(), stop.to_string().as_bytes());

    let shown = screen.wait_until("the resumed conversation alone", |shown| {
        shown.contains("acme earlier task") && !shown.contains(TITLE)
    });
    assert!(shown.contains("acme earlier task"), "{shown}");
    assert!(!shown.contains(TITLE), "{shown}");
}

#[test]
fn a_resumed_codex_card_follows_another_conversation_once_codexs_hook_names_it() {
    let codex = Codex::new();
    codex.rollout(OLD_DAY, ID, TITLE);
    codex.remember(ID, TITLE, 0);
    codex.rollout(OLD_DAY, OTHER_ID, "acme earlier task");
    let card = codex.dir.path().join("card");
    let mut screen = Screen::of(codex.carded_app(script(&format!(
        "echo \"${}\" > '{}'; echo 'acme codex resumed'; exec sleep 600",
        hook::CARD,
        card.display()
    ))));
    screen.wait_for(TITLE);
    screen.key(KeyCode::Enter, KeyModifiers::NONE);
    screen.wait_for("acme codex resumed");

    let card = fs::read_to_string(&card).unwrap();
    let stop = serde_json::json!({"session_id": OTHER_ID, "hook_event_name": "Stop"});
    hook::record_card(&codex.statuses(), card.trim(), stop.to_string().as_bytes());

    let shown = screen.wait_for("acme earlier task");
    assert!(shown.contains("acme earlier task"), "{shown}");
}

#[test]
fn closing_a_codex_card_forgets_the_conversation_it_left_too() {
    let codex = Codex::new();
    let mut screen = Screen::of(codex.app(script("echo 'acme codex ready'; exec sleep 600")));
    screen.press('n');
    screen.wait_for("acme codex ready");
    codex.rollout("2026/12/04", ID, TITLE);
    screen.wait_for(TITLE);
    remembered_after_a_while(&mut screen, &codex.memory());
    std::thread::sleep(Duration::from_millis(300));
    codex.rollout("2026/12/04", OTHER_ID, "acme newer task");
    remembered_when(&mut screen, &codex.memory(), |kept| kept.len() == 2);

    screen.press('X');
    screen.wait_for("End and remove");
    screen.press('y');

    screen.wait_for("press n to start one");
    assert_eq!(codex.memory().recall(), Vec::new());
}

#[test]
fn x_forgets_a_stopped_codex_card() {
    let codex = Codex::new();
    codex.rollout(OLD_DAY, ID, TITLE);
    codex.remember(ID, TITLE, 0);
    let mut screen = Screen::of(codex.app(script("exec sleep 600")));
    screen.wait_for(TITLE);

    screen.press('x');

    let shown = screen.draw();
    assert!(!shown.contains(TITLE), "{shown}");
    assert_eq!(codex.memory().recall(), Vec::new());
}

#[test]
fn a_stopped_codex_card_whose_rollout_has_not_changed_for_the_setting_is_tidied() {
    let codex = Codex::new();
    codex.rollout(OLD_DAY, ID, TITLE);
    codex.remember(ID, TITLE, 0);
    let old = codex.rollout(OLD_DAY, OTHER_ID, "acme old task");
    codex.remember(OTHER_ID, "acme old task", 1);
    fs::File::options()
        .write(true)
        .open(&old)
        .unwrap()
        .set_modified(SystemTime::now() - 2 * HOUR)
        .unwrap();
    let mut screen = Screen::of(codex.app(script("exec sleep 600")).with_tidy_after(HOUR));

    let shown = screen.wait_until("the old card tidied", |shown| {
        shown.contains(TITLE) && !shown.contains("acme old task")
    });

    assert!(shown.contains(TITLE), "{shown}");
    assert!(!shown.contains("acme old task"), "{shown}");
}

struct Codex {
    dir: TempDir,
}

impl Codex {
    fn new() -> Codex {
        Codex {
            dir: tempfile::tempdir().unwrap(),
        }
    }

    fn sessions(&self) -> PathBuf {
        self.dir.path().join("codex/sessions")
    }

    fn memory(&self) -> Memory {
        Memory::new(&self.dir.path().join("state/harbour/sessions"))
    }

    fn hooked_app(&self, mut command: Vec<String>) -> App {
        command[0] = CODEX_SH.to_string();
        self.app(command)
    }

    fn app(&self, command: Vec<String>) -> App {
        App::new(script("exec sleep 600"))
            .with_agents(vec![(Agent::Codex, command)])
            .with_rollouts(self.sessions())
            .with_memory_of(Agent::Codex, self.memory())
    }

    fn carded_app(&self, command: Vec<String>) -> App {
        let config = hook::config_file(&self.dir.path().join("codex"));
        self.app(command).with_codex_hooks(config, self.statuses())
    }

    fn statuses(&self) -> PathBuf {
        self.dir.path().join("state/harbour/codex")
    }

    fn remember(&self, id: &str, title: &str, position: usize) {
        self.remember_in(&home(), id, title, position);
    }

    fn remember_in(&self, directory: &Path, id: &str, title: &str, position: usize) {
        self.memory()
            .keep(&Remembered {
                session_id: id.to_string(),
                directory: directory.to_path_buf(),
                title: title.to_string(),
                given_title: None,
                position,
            })
            .unwrap();
    }

    fn rollout(&self, day: &str, id: &str, title: &str) -> PathBuf {
        rollout_in(&self.sessions().join(day), id, title)
    }

    fn broken_config(&self) -> PathBuf {
        let config = hook::config_file(&self.dir.path().join("codex"));
        fs::create_dir_all(config.parent().unwrap()).unwrap();
        fs::write(&config, "hooks = 1\n").unwrap();
        config
    }
}

fn words_of(message: &str) -> Vec<&str> {
    message
        .split(' ')
        .filter(|word| !word.contains('/'))
        .collect()
}

fn not_installed(config: &Path) -> String {
    hook::not_installed(&hook::check(config).unwrap_err())
}

fn rollout_in(day: &Path, id: &str, title: &str) -> PathBuf {
    fs::create_dir_all(day).unwrap();
    let cwd = fs::canonicalize(home()).unwrap();
    let meta = serde_json::json!({
        "type": "session_meta",
        "payload": {"id": id, "cwd": cwd.display().to_string(), "source": "cli"},
    });
    let user = serde_json::json!({
        "type": "event_msg",
        "payload": {
            "type": "item_completed",
            "item": {"type": "UserMessage", "content": [{"type": "text", "text": title}]},
        },
    });
    let file = day.join(format!("rollout-2026-11-01T09-15-00-{id}.jsonl"));
    fs::write(&file, format!("{meta}\n{user}\n")).unwrap();
    file
}

fn remembered_when(
    screen: &mut Screen,
    memory: &Memory,
    done: impl Fn(&[Remembered]) -> bool,
) -> Vec<Remembered> {
    let deadline = std::time::Instant::now() + 5 * crate::timing::deadline();
    loop {
        screen.draw();
        let kept = memory.recall();
        if done(&kept) {
            return kept;
        }
        assert!(std::time::Instant::now() < deadline, "remembered {kept:?}");
        std::thread::sleep(Duration::from_millis(20));
    }
}
