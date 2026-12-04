use std::fs;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use harbour::agent::Agent;
use harbour::app::App;
use harbour::card::Ended;
use harbour::handoff::Verb;
use harbour::mission as control;
use harbour::state::{Counts, State};
use harbour::zoom::Headline;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier};
use ratatui::widgets::BorderType;

use crate::directory::{cwd, recording_agent, repository, write_transcript};
use crate::grouping::cycling;
use crate::handing::answering;
use crate::handoff::{file, harbour, soon, start_in};
use crate::remembering::{ID, Scratch, TITLE};
use crate::status::{showing, watching, written};
use crate::zoom::corners;
use crate::zoom_border::{Claude, started};
use crate::{
    Screen, heading, in_order, label, mission, mission_footer, needs_a_terminal, pane_corner,
    raw_reader, script, sessions, settled, sized_agent, text, zoomed_footer,
};

const ANSWER: &str = "acme answer: the retry waits on its clock";
const BOX_PROMPT: &str = "> acme prompt";
const BOX_STATUS: &str = "? for acme shortcuts";
const BOXED: &str = "printf '\\n\\n╭───────────────────╮\\n│ > acme prompt     │\\n\\
                     ╰───────────────────╯\\n  ? for acme shortcuts\\033[1;1H\\
                     acme answer: the retry waits on its clock'; exec sleep 600";

#[test]
fn a_claude_code_tile_ends_above_its_input_box() {
    let mut screen = Screen::new(script(BOXED));
    screen.press('n');
    screen.wait_for(BOX_PROMPT);

    mission(&mut screen);

    let shown = screen.wait_for_all(&[&mission_footer(), ANSWER]);
    assert!(shown.contains(ANSWER), "{shown}");
    assert!(!shown.contains(BOX_PROMPT), "{shown}");
    assert!(!shown.contains(BOX_STATUS), "{shown}");
}

#[test]
fn a_codex_tile_keeps_the_screens_last_rows_whatever_they_draw() {
    let codex = tempfile::tempdir().unwrap();
    let app = App::new(script(BOXED))
        .with_agent(Agent::Codex)
        .with_rollouts(codex.path().join("sessions"));
    let mut screen = Screen::of(app);
    screen.press('n');
    screen.wait_for(BOX_PROMPT);

    mission(&mut screen);

    let shown = screen.wait_for_all(&[&mission_footer(), ANSWER, BOX_PROMPT, BOX_STATUS]);
    assert!(shown.contains(BOX_PROMPT), "{shown}");
    assert!(shown.contains(BOX_STATUS), "{shown}");
}

#[test]
fn a_zoomed_claude_code_tile_shows_its_input_box() {
    let mut screen = Screen::new(script(BOXED));
    screen.press('n');
    screen.wait_for(BOX_PROMPT);
    mission(&mut screen);
    screen.wait_for(ANSWER);

    screen.key(KeyCode::Enter, KeyModifiers::NONE);

    let shown = screen.wait_for_all(&[&zoomed_footer("acme-home 1"), ANSWER, BOX_PROMPT]);
    assert!(shown.contains(BOX_PROMPT), "{shown}");
    assert!(shown.contains(BOX_STATUS), "{shown}");
}

#[test]
fn the_prefix_then_m_shows_a_tile_for_every_session_in_place_of_the_sidebar() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 3);

    mission(&mut screen);

    let shown = screen.wait_for_all(&["acme agent 1", "acme agent 2", "acme agent 3"]);
    assert!(shown.starts_with(&heading()), "{shown}");
    assert!(shown.contains(&mission_footer()), "{shown}");
    assert!(
        shown.contains(&label(1, State::Unknown, "acme-home 1")),
        "{shown}"
    );
    assert!(
        shown.contains(&label(3, State::Unknown, "acme-home 3")),
        "{shown}"
    );
}

#[test]
fn a_tiles_top_border_shows_its_repository_branch_and_time_after_the_title() {
    let claude = Claude::new("Fix the login");
    let mut screen = Screen::of(claude.app());
    started(&mut screen);

    mission(&mut screen);

    let shown = screen.draw();
    let border = shown.lines().nth(1).unwrap_or_default();
    assert!(
        in_order(
            border,
            &[
                &label(1, State::Working, "Fix the login"),
                "acme-api",
                "main",
                "3m"
            ]
        ),
        "{shown}"
    );
}

#[test]
fn escape_goes_back_to_the_sidebar_and_the_pane() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 3);
    mission(&mut screen);

    screen.key(KeyCode::Esc, KeyModifiers::NONE);

    assert_eq!(corners(&screen.draw()), 2);
}

#[test]
fn the_prefix_then_m_again_goes_back() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 3);
    mission(&mut screen);

    mission(&mut screen);

    assert_eq!(corners(&screen.draw()), 2);
}

#[test]
fn escape_brings_back_the_zoom_it_came_from() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 3);
    screen.prefixed('z');
    mission(&mut screen);

    screen.key(KeyCode::Esc, KeyModifiers::NONE);

    let shown = screen.draw();
    assert_eq!(corners(&shown), 0, "{shown}");
    assert!(!shown.starts_with(&heading()), "{shown}");
}

#[test]
fn the_prefix_then_m_with_no_session_does_nothing() {
    let mut screen = Screen::new(script("exec sleep 600"));
    let before = screen.draw();

    mission(&mut screen);

    assert_eq!(screen.draw(), before);
}

#[test]
fn enter_zooms_the_selected_tile_and_typing_reaches_its_session() {
    needs_a_terminal();
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 3);
    mission(&mut screen);

    screen.key(KeyCode::Char('k'), KeyModifiers::NONE);
    screen.key(KeyCode::Enter, KeyModifiers::NONE);
    screen.type_text("hi\r");

    let shown = screen.wait_for("acme agent 1 got: hi");
    assert!(shown.contains("acme agent 1 got: hi"), "{shown}");
    assert!(shown.starts_with(&heading()), "{shown}");
}

#[test]
fn a_digit_selects_its_tile_and_an_arrow_moves_from_it() {
    needs_a_terminal();
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 3);
    mission(&mut screen);

    screen.press('1');
    screen.key(KeyCode::Right, KeyModifiers::NONE);
    screen.key(KeyCode::Enter, KeyModifiers::NONE);
    screen.type_text("hi\r");

    let shown = screen.wait_for("acme agent 2 got:");
    assert!(shown.contains("acme agent 2 got: hi"), "{shown}");
}

#[test]
fn the_selected_tile_is_bold_and_the_others_are_not() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 2);
    mission(&mut screen);

    screen.press('1');

    let shown = screen.wait_for("acme agent 2");
    let second = control::tiles(Rect::new(0, 1, 120, 18), 2)[1].x;
    assert!(
        screen.cell(0, 1).modifier.contains(Modifier::BOLD),
        "{shown}"
    );
    assert!(
        !screen.cell(second, 1).modifier.contains(Modifier::BOLD),
        "{shown}"
    );
}

#[test]
fn keys_typed_in_mission_control_reach_no_session() {
    needs_a_terminal();
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 1);
    screen.key(KeyCode::Enter, KeyModifiers::NONE);
    mission(&mut screen);

    screen.type_text("ab");
    screen.key(KeyCode::Esc, KeyModifiers::NONE);
    screen.type_text("\r");

    let shown = screen.wait_for("acme agent 1 got:");
    assert!(!shown.contains("got: ab"), "{shown}");
}

#[test]
fn only_the_first_nine_sessions_get_a_tile() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 10);

    mission(&mut screen);

    let shown = screen.wait_for("acme agent 9");
    assert!(
        shown.contains(&label(9, State::Unknown, "acme-home 9")),
        "{shown}"
    );
    assert!(!shown.contains("acme agent 10"), "{shown}");
}

#[test]
fn no_session_is_resized_while_mission_control_shows() {
    needs_a_terminal();
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = Screen::new(sized_agent(scratch.path()));
    screen.press('n');
    screen.wait_for("acme agent 1");

    mission(&mut screen);

    let shown = settled(&mut screen, |shown| shown.contains("size:"));
    assert!(!shown.contains("size:"), "{shown}");
}

#[test]
fn an_exited_sessions_tile_shows_its_last_screen_dimmed() {
    let mut screen = Screen::new(script("echo 'acme agent done'"));
    screen.press('n');
    screen.wait_for("exited");

    mission(&mut screen);

    let shown = screen.wait_for("acme agent done");
    assert!(
        screen.cell(1, 2).modifier.contains(Modifier::DIM),
        "{shown}"
    );
}

#[test]
fn a_stopped_cards_tile_says_how_to_resume_it() {
    let scratch = Scratch::new();
    scratch.remember(ID, TITLE, 0);
    scratch.transcript(ID, r#"{"type":"user","message":{}}"#);
    let mut screen = scratch.watching(script("exec sleep 600"));
    screen.wait_for(TITLE);

    mission(&mut screen);

    let shown = screen.wait_for("Stopped.");
    assert!(shown.contains(&label(1, State::Exited, TITLE)), "{shown}");
}

#[test]
fn another_prefix_action_leaves_mission_control_and_runs() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 2);
    mission(&mut screen);

    screen.prefixed('z');

    let shown = screen.draw();
    assert_eq!(corners(&shown), 0, "{shown}");
    assert!(!shown.starts_with(&heading()), "{shown}");
}

#[test]
fn the_width_keys_from_mission_control_leave_it_and_narrow_the_sidebar() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 2);
    let before = pane_corner(&screen.draw());
    mission(&mut screen);

    screen.prefixed('-');

    assert_eq!(pane_corner(&screen.draw()), before - 2);
}

#[test]
fn harbour_edit_while_mission_control_shows_leaves_it_for_the_editor() {
    let scratch = tempfile::tempdir().unwrap();
    let _asked = answering(scratch.path());
    let mut screen = harbour(scratch.path());
    start_in(&mut screen, scratch.path(), "acme-api", 1);
    mission(&mut screen);

    screen
        .app
        .hand(Verb::Open, &file(scratch.path(), "acme-api"), soon());

    let shown = screen.wait_for("acme nvim ready");
    assert!(!shown.starts_with(&heading()), "{shown}");
}

#[test]
fn the_prefix_waiting_shows_on_the_footer_row() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 1);
    mission(&mut screen);

    screen.key(KeyCode::Char('/'), KeyModifiers::CONTROL);

    let shown = screen.draw();
    let last = shown.lines().last().unwrap_or_default();
    assert!(in_order(last, &["C-/", &mission_footer()]), "{shown}");
}

#[test]
fn a_failure_shows_in_place_of_the_footer() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 1);
    mission(&mut screen);

    screen.prefixed('w');

    let shown = screen.draw();
    let last = shown.lines().last().unwrap_or_default();
    assert!(last.contains("C-/ w does nothing"), "{shown}");
    assert!(!last.contains(&mission_footer()), "{shown}");
}

#[test]
fn the_selected_tile_follows_its_card_through_a_regroup() {
    let scratch = tempfile::tempdir().unwrap();
    let one = repository(scratch.path(), "acme-one");
    let two = repository(scratch.path(), "acme-two");
    let three = repository(scratch.path(), "acme-three");
    let mut screen = Screen::of(
        App::new(recording_agent(scratch.path()))
            .with_picker(cycling(scratch.path(), &[&one, &two, &three]))
            .with_transcripts(scratch.path().join("projects"))
            .naming_sessions(),
    );
    let args = scratch.path().join("args");
    for n in 1..=3 {
        let _ = fs::remove_file(&args);
        screen.press('n');
        screen.wait_for(&format!("acme-{} {n}", ["one", "two", "three"][n - 1]));
        screen.wait_until("the agent's arguments", |_| args.exists());
        screen.key(KeyCode::Char('h'), KeyModifiers::CONTROL);
    }
    mission(&mut screen);
    screen.press('3');

    write_transcript(scratch.path(), &[&cwd(&one)]);
    screen.wait_until("acme-three 3 to join acme-one", |shown| {
        in_order(shown, &["acme-one 1", "acme-three 3", "acme-two 2"])
    });
    screen.key(KeyCode::Enter, KeyModifiers::NONE);

    let shown = screen.draw();
    let last = shown.lines().last().unwrap_or_default();
    assert!(last.contains(&zoomed_footer("acme-three 3")), "{shown}");
}

#[test]
fn the_prefix_then_m_with_no_session_lets_the_next_key_start_one() {
    let mut screen = Screen::new(script("echo 'acme agent ready'; exec sleep 600"));

    screen
        .app
        .key(KeyEvent::new(KeyCode::Char('/'), KeyModifiers::CONTROL));
    screen
        .app
        .key(KeyEvent::new(KeyCode::Char('m'), KeyModifiers::NONE));
    screen
        .app
        .key(KeyEvent::new(KeyCode::Char('n'), KeyModifiers::NONE));

    let shown = screen.wait_for("acme agent ready");
    assert!(shown.contains("acme agent ready"), "{shown}");
}

#[test]
fn an_escape_typed_fast_before_the_prefix_leaves_mission_control_and_reaches_no_session() {
    let mut screen = Screen::new(raw_reader(1));
    screen.press('n');
    screen.wait_for("acme agent ready");
    screen.key(KeyCode::Enter, KeyModifiers::NONE);
    mission(&mut screen);

    screen.key(
        KeyCode::Char('/'),
        KeyModifiers::CONTROL | KeyModifiers::ALT,
    );
    screen.key(KeyCode::Esc, KeyModifiers::NONE);
    screen.press('a');

    let shown = screen.wait_for("acme agent read:");
    assert!(shown.contains("acme agent read: 61"), "{shown}");
    assert!(!shown.starts_with(&heading()), "{shown}");
}

#[test]
fn a_selected_card_regrouped_past_the_ninth_tile_hands_the_selection_to_the_first() {
    let scratch = tempfile::tempdir().unwrap();
    let one = repository(scratch.path(), "acme-one");
    let two = repository(scratch.path(), "acme-two");
    let three = repository(scratch.path(), "acme-three");
    let mut places = vec![one.as_path()];
    places.extend(std::iter::repeat_n(two.as_path(), 9));
    places.push(three.as_path());
    let mut screen = Screen::of(
        App::new(recording_agent(scratch.path()))
            .with_picker(cycling(scratch.path(), &places))
            .with_transcripts(scratch.path().join("projects"))
            .naming_sessions(),
    );
    let args = scratch.path().join("args");
    for _ in 1..=11 {
        let _ = fs::remove_file(&args);
        screen.press('n');
        screen.wait_until("the agent's arguments", |_| args.exists());
        screen.key(KeyCode::Char('h'), KeyModifiers::CONTROL);
    }
    mission(&mut screen);
    screen.press('9');

    write_transcript(scratch.path(), &[&cwd(&one)]);
    screen.wait_until("acme-three 11 to join acme-one", |shown| {
        in_order(shown, &["acme-one 1", "acme-three 11", "acme-two 2"])
    });
    screen.key(KeyCode::Enter, KeyModifiers::NONE);

    let shown = screen.draw();
    let last = shown.lines().last().unwrap_or_default();
    assert!(last.contains(&zoomed_footer("acme-one 1")), "{shown}");
}

#[test]
fn a_waiting_tile_has_a_heavy_border_in_the_waiting_colour_and_the_selected_one_in_the_accent() {
    let registry = tempfile::tempdir().unwrap();
    let accent = Color::Magenta;
    let mut screen = showing(
        App::new(written(registry.path(), r#"{"status":"waiting"}"#))
            .with_registry(registry.path().to_path_buf())
            .with_accent(accent),
    );
    screen.press('n');
    screen.wait_for("acme agent registered");
    screen.press('n');
    mission(&mut screen);
    let both = Counts {
        blocked: 2,
        ..Counts::default()
    };
    screen.wait_for(&text(&control::title(false, accent, both, 120)));

    screen.press('2');

    let shown = screen.draw();
    let heavy = BorderType::Thick.to_border_set().top_left;
    let second = control::tiles(Rect::new(0, 1, 120, 18), 2)[1].x;
    assert_eq!(screen.cell(0, 1).symbol(), heavy, "{shown}");
    assert_eq!(
        Some(screen.cell(0, 1).fg),
        State::Blocked.style().fg,
        "{shown}"
    );
    assert_eq!(screen.cell(second, 1).symbol(), heavy, "{shown}");
    assert_eq!(screen.cell(second, 1).fg, accent, "{shown}");
}

#[test]
fn a_waiting_tiles_bottom_border_says_it_waits_on_you() {
    let registry = tempfile::tempdir().unwrap();
    let mut screen = watching(
        registry.path(),
        written(registry.path(), r#"{"status":"waiting"}"#),
    );
    screen.press('n');
    screen.wait_for("◉ ");
    mission(&mut screen);

    let waiting = Headline {
        state: State::Blocked,
        title: String::new(),
        repository: String::new(),
        branch: None,
        age: None,
    };
    let note = text(&control::note(&waiting, None, 200));
    let shown = screen.wait_for(&note);
    let bottom = shown.lines().nth(18).unwrap_or_default();
    assert!(bottom.contains(&note), "{shown}");
}

#[test]
fn an_idle_sessions_tile_shows_its_last_screen_dimmed() {
    let registry = tempfile::tempdir().unwrap();
    let mut screen = watching(
        registry.path(),
        written(registry.path(), r#"{"status":"idle"}"#),
    );
    screen.press('n');
    screen.wait_for("○ ");
    mission(&mut screen);

    let shown = screen.wait_for("acme agent registered");
    assert!(
        screen.cell(1, 2).modifier.contains(Modifier::DIM),
        "{shown}"
    );
}

#[test]
fn a_stopped_cards_tile_is_dimmed() {
    let scratch = Scratch::new();
    scratch.remember(ID, TITLE, 0);
    scratch.transcript(ID, r#"{"type":"user","message":{}}"#);
    let mut screen = scratch.watching(script("exec sleep 600"));
    screen.wait_for(TITLE);

    mission(&mut screen);

    let shown = screen.wait_for("Stopped.");
    assert!(
        screen.cell(1, 2).modifier.contains(Modifier::DIM),
        "{shown}"
    );
}

#[test]
fn the_title_bar_counts_the_sessions_by_dot() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 3);

    mission(&mut screen);

    let unknown = Counts {
        unknown: 3,
        ..Counts::default()
    };
    let counted = text(&control::title(false, Color::Cyan, unknown, 120));
    let shown = screen.wait_for(&heading());
    assert!(shown.starts_with(&counted), "{shown}");
}

#[test]
fn a_tile_that_exited_with_a_code_shows_it_on_its_bottom_border() {
    let mut screen = Screen::new(script("echo 'acme agent failed'; exit 1"));
    screen.press('n');
    screen.wait_for("exited 1");

    mission(&mut screen);

    let exited = Headline {
        state: State::Exited,
        title: String::new(),
        repository: String::new(),
        branch: None,
        age: None,
    };
    let note = text(&control::note(
        &exited,
        Some(&Ended::Exited(" 1".to_string())),
        200,
    ));
    let shown = screen.wait_for(&note);
    let bottom = shown.lines().nth(18).unwrap_or_default();
    assert!(bottom.contains(&note), "{shown}");
}

#[test]
fn a_one_row_tile_leaves_its_note_out() {
    let registry = tempfile::tempdir().unwrap();
    let mut screen = watching(
        registry.path(),
        written(registry.path(), r#"{"status":"waiting"}"#),
    );
    screen.press('n');
    screen.wait_for("◉ ");
    mission(&mut screen);

    screen.resize(120, 3);

    let waiting = Headline {
        state: State::Blocked,
        title: String::new(),
        repository: String::new(),
        branch: None,
        age: None,
    };
    let note = text(&control::note(&waiting, None, 200));
    let shown = screen.draw();
    let row = shown.lines().nth(1).unwrap_or_default();
    assert!(
        row.contains(&label(1, State::Blocked, "acme-home 1")),
        "{shown}"
    );
    assert!(!row.contains(&note), "{shown}");
}
