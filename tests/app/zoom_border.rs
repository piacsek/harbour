use std::fs;
use std::path::{Path, PathBuf};

use crossterm::event::{KeyCode, KeyModifiers};
use harbour::app::App;
use harbour::editor::Program;
use harbour::facts::Colors;
use harbour::icons::{BRANCH, REPOSITORY};
use harbour::state::State;
use harbour::update::Update;
use ratatui::style::Color;

use crate::{Screen, column_of, in_order, script};

const ID: &str = "4c3b2a19-0f8e-4d7c-9b6a-5f4e3d2c1b0a";

#[test]
fn the_zoomed_top_row_shows_the_session_and_the_counts() {
    let claude = Claude::new("Fix the login");
    let mut screen = Screen::of(claude.app());
    started(&mut screen);

    zoom(&mut screen);

    let top = top(&screen.draw());
    assert!(
        top.starts_with(" ● Fix the login  acme-api · main  3m   "),
        "{top}"
    );
    assert!(top.ends_with("   sessions ● 1 "), "{top}");
}

#[test]
fn the_zoomed_session_fills_every_row_below_the_top_one_edge_to_edge() {
    let claude = Claude::new("Fix the login");
    let mut screen = Screen::of(claude.app());
    started(&mut screen);

    zoom(&mut screen);

    let shown = screen.draw();
    let second = shown.lines().nth(1).unwrap_or_default();
    assert!(second.starts_with("acme agent"), "{shown}");
}

#[test]
fn the_zoomed_top_row_keeps_the_names_after_the_session() {
    let claude = Claude::new("Fix the login");
    let editor = Program::new("acme-edit", script("exec sleep 600"));
    let mut screen = Screen::of(claude.app().with_editor(editor));
    started(&mut screen);

    zoom(&mut screen);

    let top = top(&screen.draw());
    assert!(
        top.starts_with(" ● Fix the login  acme-api · main  3m  claude "),
        "{top}"
    );
    assert!(in_order(&top, &[" claude ", " acme-edit   "]), "{top}");
    assert!(top.ends_with("   sessions ● 1 "), "{top}");
}

#[test]
fn a_long_editor_directory_leaves_the_session_its_dot_and_title() {
    let claude = Claude::in_repository("Fix the login", "acme-workspace/acme-services/acme-api");
    let editor = Program::new("acme-edit", script("exec sleep 600"));
    let mut screen = Screen::of(claude.app().with_editor(editor));
    screen.resize(78, 20);
    started(&mut screen);
    zoom(&mut screen);

    screen.key(KeyCode::Char('l'), KeyModifiers::CONTROL);

    let top = top(&screen.wait_for("acme-edit: "));
    assert!(
        top.starts_with(" ● Fix the login  acme-api…  3m  claude "),
        "{top}"
    );
    assert!(in_order(&top, &[" claude ", " acme-edit: …"]), "{top}");
    assert!(top.ends_with("  sessions ● 1 "), "{top}");
}

#[test]
fn a_narrow_zoomed_top_row_cuts_the_session_and_keeps_the_counts() {
    let claude = Claude::new("Fix the login");
    let mut screen = Screen::of(claude.app());
    started(&mut screen);
    zoom(&mut screen);

    screen.resize(33, 20);

    let top = top(&screen.draw());
    assert_eq!(top, " ● Fix the lo…  3m  sessions ● 1 ");
}

#[test]
fn the_narrowest_zoomed_top_row_keeps_the_counts_and_the_dot_with_a_column_of_title() {
    let claude = Claude::new("Fix the login");
    let mut screen = Screen::of(claude.app());
    started(&mut screen);
    zoom(&mut screen);

    screen.resize(9, 20);

    let top = top(&screen.draw());
    assert_eq!(top, " ● …  ●1 ");
}

#[test]
fn the_waiting_prefix_on_a_narrow_zoomed_top_row_makes_room_for_itself() {
    let claude = Claude::new("Fix the login");
    let mut screen = Screen::of(claude.app());
    started(&mut screen);
    zoom(&mut screen);
    screen.resize(16, 20);

    screen.key(KeyCode::Char('/'), KeyModifiers::CONTROL);

    let top = top(&screen.draw());
    assert!(top.starts_with(" ●"), "{top}");
    assert!(top.ends_with(" C-/ ●1 "), "{top}");
}

#[test]
fn a_newer_release_shows_an_arrow_just_before_the_zoomed_counts() {
    let claude = Claude::new("Fix the login");
    let app = claude.app().with_update(Update::ready("0.42.0"));
    let mut screen = Screen::of(app.with_accent(Color::Magenta));
    started(&mut screen);

    zoom(&mut screen);

    let shown = screen.draw();
    let top = top(&shown);
    assert!(top.ends_with(" \u{2191} sessions ● 1 "), "{top}");
    let arrow = screen.cell(column_of(&shown, 0, "\u{2191}"), 0);
    assert_eq!(arrow.fg, Color::Magenta, "{shown}");
}

#[test]
fn the_arrow_sits_between_the_waiting_prefix_and_the_counts() {
    let claude = Claude::new("Fix the login");
    let mut screen = Screen::of(claude.app().with_update(Update::ready("0.42.0")));
    started(&mut screen);
    zoom(&mut screen);

    screen.key(KeyCode::Char('/'), KeyModifiers::CONTROL);

    let top = top(&screen.draw());
    assert!(top.ends_with(" C-/ \u{2191} sessions ● 1 "), "{top}");
}

#[test]
fn the_arrow_never_packs_the_zoomed_counts() {
    let claude = Claude::new("Fix the login");
    let mut screen = Screen::of(claude.app().with_update(Update::ready("0.42.0")));
    started(&mut screen);
    zoom(&mut screen);

    screen.resize(15, 20);

    let top = top(&screen.draw());
    assert!(top.ends_with(" sessions ● 1 "), "{top}");
    assert!(!top.contains('\u{2191}'), "{top}");
}

#[test]
fn a_zoomed_top_row_too_narrow_for_the_arrow_leaves_it_out() {
    let claude = Claude::new("Fix the login");
    let mut screen = Screen::of(claude.app().with_update(Update::ready("0.42.0")));
    started(&mut screen);
    zoom(&mut screen);

    screen.resize(1, 20);

    let top = top(&screen.draw());
    assert!(!top.contains('\u{2191}'), "{top}");
}

#[test]
fn a_cjk_title_on_the_zoomed_top_row_is_cut_by_display_width() {
    let claude = Claude::new("修正ログイン");
    let mut screen = Screen::of(claude.app());
    started(&mut screen);
    zoom(&mut screen);

    screen.resize(28, 20);

    let top = top(&screen.draw());
    assert!(top.starts_with(" ● 修"), "{top}");
    assert!(top.contains("…  3m   sessions ● 1 "), "{top}");
}

#[test]
fn a_one_row_terminal_shows_the_zoomed_top_row_alone() {
    let claude = Claude::new("Fix the login");
    let mut screen = Screen::of(claude.app());
    started(&mut screen);
    zoom(&mut screen);

    screen.resize(60, 1);

    let shown = screen.draw();
    assert!(
        shown.starts_with(" ● Fix the login  acme-api · main  3m "),
        "{shown}"
    );
    assert!(!shown.contains("acme agent"), "{shown}");
}

#[test]
fn leaving_zoom_takes_the_session_off_the_top_row() {
    let claude = Claude::new("Fix the login");
    let mut screen = Screen::of(claude.app());
    started(&mut screen);
    zoom(&mut screen);

    zoom(&mut screen);

    let top = top(&screen.draw());
    assert!(!top.contains("acme-api · main"), "{top}");
}

#[test]
fn the_zoomed_top_row_draws_the_names_in_the_accent() {
    let claude = Claude::new("Fix the login");
    let editor = Program::new("acme-edit", script("exec sleep 600"));
    let mut screen = Screen::of(claude.app().with_editor(editor).with_accent(Color::Magenta));
    started(&mut screen);

    zoom(&mut screen);

    let shown = screen.draw();
    let name = screen.cell(column_of(&shown, 0, " claude ") + 1, 0);
    assert_eq!(name.fg, Color::Magenta, "{shown}");
}

#[test]
fn the_zoomed_top_row_keeps_the_state_dot_in_its_own_colour() {
    let claude = Claude::new("Fix the login");
    let mut screen = Screen::of(claude.app().with_accent(Color::Magenta));
    started(&mut screen);

    zoom(&mut screen);

    let shown = screen.draw();
    let dot = screen.cell(column_of(&shown, 0, "●"), 0);
    assert_eq!(Some(dot.fg), State::Working.style().fg, "{shown}");
}

#[test]
fn the_zoomed_top_row_draws_the_repository_and_branch_in_their_configured_colours() {
    let claude = Claude::new("Fix the login");
    let colors = Colors {
        repository: Color::Green,
        branch: Color::Yellow,
        ..Colors::default()
    };
    let app = claude.app().with_colors(colors).with_nerd_font();
    let mut screen = Screen::of(app);
    started(&mut screen);

    zoom(&mut screen);

    let shown = screen.draw();
    let top = top(&shown);
    assert!(
        in_order(&top, &[REPOSITORY, "acme-api", BRANCH, "main"]),
        "{top}"
    );
    let repository = screen.cell(column_of(&shown, 0, REPOSITORY), 0);
    assert_eq!(repository.fg, Color::Green, "{shown}");
    let branch = screen.cell(column_of(&shown, 0, BRANCH), 0);
    assert_eq!(branch.fg, Color::Yellow, "{shown}");
}

fn zoom(screen: &mut Screen) {
    screen.prefixed('z');
}

pub(crate) fn started(screen: &mut Screen) {
    screen.press('n');
    screen.wait_for_all(&["acme-api", "main", "3m"]);
}

pub(crate) fn top(shown: &str) -> String {
    shown.lines().next().unwrap_or_default().to_string()
}

pub(crate) struct Claude {
    config: tempfile::TempDir,
}

impl Claude {
    pub(crate) fn new(title: &str) -> Claude {
        Claude::in_repository(title, "acme-api")
    }

    fn in_repository(title: &str, path: &str) -> Claude {
        let config = tempfile::tempdir().unwrap();
        let projects = config.path().join("projects/-home-acme");
        fs::create_dir_all(config.path().join("sessions")).unwrap();
        fs::create_dir_all(&projects).unwrap();
        let repository = repository(config.path(), path, "main");
        fs::write(
            projects.join(format!("{ID}.jsonl")),
            format!(
                "{{\"type\":\"ai-title\",\"aiTitle\":\"{title}\"}}\n\
                 {{\"type\":\"user\",\"cwd\":\"{}\",\"message\":{{}}}}\n",
                repository.display()
            ),
        )
        .unwrap();
        Claude { config }
    }

    pub(crate) fn retitle(&self, title: &str) {
        self.append(&format!(
            "{{\"type\":\"ai-title\",\"aiTitle\":\"{title}\"}}"
        ));
    }

    pub(crate) fn append(&self, line: &str) {
        let transcript = self
            .config
            .path()
            .join(format!("projects/-home-acme/{ID}.jsonl"));
        let mut text = fs::read_to_string(&transcript).unwrap();
        text.push_str(line);
        text.push('\n');
        fs::write(&transcript, text).unwrap();
    }

    fn sessions(&self) -> PathBuf {
        self.config.path().join("sessions")
    }

    pub(crate) fn app(&self) -> App {
        App::new(script(&format!(
            "printf '%s' '{{\"status\":\"busy\",\"sessionId\":\"{ID}\",\"statusUpdatedAt\":'$(( ($(date +%s) - 180) * 1000 ))'}}' > '{}'/$$.json; \
             echo 'acme agent'; exec sleep 600",
            self.sessions().display()
        )))
        .with_registry(self.sessions())
        .with_transcripts(self.config.path().join("projects"))
    }
}

fn repository(root: &Path, name: &str, branch: &str) -> PathBuf {
    let repository = root.join(name);
    fs::create_dir_all(repository.join(".git")).unwrap();
    fs::write(
        repository.join(".git/HEAD"),
        format!("ref: refs/heads/{branch}\n"),
    )
    .unwrap();
    repository
}
