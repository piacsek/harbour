use crossterm::event::{KeyCode, KeyModifiers};
use harbour::card::Ended;
use harbour::mission::summary;
use harbour::state::State;
use harbour::zoom::Headline;

use crate::remembering::{ID, Scratch, TITLE};
use crate::zoom_border::{Claude, started};
use crate::{Screen, in_order, mission, script, text};

const COMMAND: &str = "cargo test";
const TOOL: &str = "Bash cargo test";
const SCREEN: &str = "acme agent";

#[test]
fn a_small_tile_shows_the_title_the_state_and_the_last_tool_call_in_place_of_the_screen() {
    let claude = Claude::new("Fix the login");
    let mut screen = Screen::of(claude.app());
    started(&mut screen);
    claude.append(&call(COMMAND));
    mission(&mut screen);

    screen.resize(28, 12);

    let state = state_line(State::Working, None, 26);
    let shown = screen.wait_for_all(&["Fix the login", &state, TOOL]);
    assert!(
        in_order(&shown, &["Fix the login", &state, TOOL]),
        "{shown}"
    );
    assert!(!shown.contains(SCREEN), "{shown}");
}

#[test]
fn a_tile_of_thirty_by_six_keeps_the_screen() {
    let claude = Claude::new("Fix the login");
    let mut screen = Screen::of(claude.app());
    started(&mut screen);
    claude.append(&call(COMMAND));
    mission(&mut screen);

    screen.resize(30, 8);

    let shown = screen.wait_for(SCREEN);
    assert!(!shown.contains(TOOL), "{shown}");
}

#[test]
fn a_zoomed_small_tile_shows_the_screen() {
    let claude = Claude::new("Fix the login");
    let mut screen = Screen::of(claude.app());
    started(&mut screen);
    claude.append(&call(COMMAND));
    mission(&mut screen);
    screen.resize(28, 12);
    screen.wait_for(TOOL);

    screen.key(KeyCode::Enter, KeyModifiers::NONE);

    let shown = screen.wait_for(SCREEN);
    assert!(!shown.contains(TOOL), "{shown}");
}

#[test]
fn a_small_stopped_tile_says_stopped_in_place_of_how_to_resume() {
    let scratch = Scratch::new();
    scratch.remember(ID, TITLE, 0);
    scratch.transcript(ID, r#"{"type":"user","message":{}}"#);
    let mut screen = scratch.watching(script("exec sleep 600"));
    screen.wait_for(TITLE);
    mission(&mut screen);

    screen.resize(28, 12);

    let stopped = state_line(State::Exited, Some(&Ended::Stopped("Stopped.")), 26);
    let shown = screen.wait_for(&stopped);
    assert!(!shown.contains("Stopped."), "{shown}");
}

fn state_line(state: State, ended: Option<&Ended>, room: usize) -> String {
    let headline = Headline {
        state,
        title: String::new(),
        repository: String::new(),
        branch: None,
        age: (state == State::Working).then(|| "3m".to_string()),
    };
    text(&summary(&headline, ended, None, room)[1])
}

fn call(command: &str) -> String {
    format!(
        r#"{{"type":"assistant","message":{{"content":[{{"type":"tool_use","id":"acme-1","name":"Bash","input":{{"command":"{command}"}}}}]}}}}"#
    )
}
