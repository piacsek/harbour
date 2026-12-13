use crossterm::event::{KeyCode, KeyModifiers};
use harbour::mission::{strip, zoom_areas};
use harbour::state::State;
use harbour::zoom::Headline;
use ratatui::layout::{Position, Rect};
use ratatui::widgets::Block;

use harbour::app::App;

use crate::logging::{count, logged, read};
use crate::remembering::{ID, Scratch, TITLE};
use crate::{
    Screen, heading, label, mission, mission_footer, needs_a_terminal, pane_corner, raw_reader,
    reading_agent, script, sessions, settled, sized_agent, text, zoomed_footer,
};

#[test]
fn enter_zooms_the_selected_tile_with_the_strip_and_its_footer_below() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 3);
    mission(&mut screen);
    screen.press('2');

    screen.key(KeyCode::Enter, KeyModifiers::NONE);

    let shown = screen.draw();
    let rows: Vec<&str> = shown.lines().collect();
    assert!(
        rows[1].contains(&label(2, State::Unknown, "acme-home 2")),
        "{shown}"
    );
    assert!(rows[18].starts_with(&chips(3, 1)), "{shown}");
    assert!(rows[19].contains(&zoomed_footer("acme-home 2")), "{shown}");
    assert!(!rows[1].contains("acme-home 1"), "{shown}");
}

#[test]
fn z_zooms_the_selected_tile_too() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 2);
    mission(&mut screen);

    screen.press('z');

    let shown = screen.draw();
    let strip_row = shown.lines().nth(18).unwrap_or_default();
    assert!(strip_row.starts_with(&chips(2, 1)), "{shown}");
}

#[test]
fn the_zoomed_session_is_resized_to_the_tiles_inside() {
    needs_a_terminal();
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = Screen::new(sized_agent(scratch.path()));
    screen.press('n');
    screen.wait_for("acme agent 1");
    mission(&mut screen);

    screen.press('z');

    let inside = inside();
    let size = format!("size:{} {}", inside.height, inside.width);
    let shown = screen.wait_for(&size);
    assert!(shown.contains(&size), "{shown}");
}

#[test]
fn the_terminal_cursor_sits_on_the_zoomed_sessions_cursor_cell() {
    let mut screen = Screen::new(script(
        "printf '\\033[3;5Hacme agent placed'; exec sleep 600",
    ));
    screen.press('n');
    screen.wait_for("acme agent placed");
    mission(&mut screen);

    screen.press('z');
    screen.wait_for("acme agent placed");

    let inside = inside();
    assert_eq!(
        screen.cursor(),
        Some(Position::new(inside.x + 21, inside.y + 2))
    );
}

#[test]
fn no_session_but_the_zoomed_one_is_resized() {
    needs_a_terminal();
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = Screen::new(sized_agent(scratch.path()));
    screen.press('n');
    screen.wait_for("acme agent 1");
    screen.press('n');
    screen.wait_for("acme agent 2");
    mission(&mut screen);
    screen.press('1');

    screen.press('z');

    let inside = inside();
    let size = format!("size:{} {}", inside.height, inside.width);
    screen.wait_for(&size);
    let shown = settled(&mut screen, |shown| shown.matches("size:").count() > 1);
    assert_eq!(shown.matches("size:").count(), 1, "{shown}");
}

#[test]
fn escape_goes_to_the_zoomed_session() {
    let mut screen = Screen::new(raw_reader(1));
    screen.press('n');
    screen.wait_for("acme agent ready");
    mission(&mut screen);
    screen.press('z');

    screen.key(KeyCode::Esc, KeyModifiers::NONE);

    let shown = screen.wait_for("acme agent read: 1b");
    assert!(shown.contains("acme agent read: 1b"), "{shown}");
    assert!(shown.starts_with(&heading()), "{shown}");
}

#[test]
fn ctrl_escape_reaches_a_zoomed_session_that_asked_for_the_kitty_protocol_as_ctrl_escape() {
    let mut screen = Screen::new(kitty_reader(7));
    screen.press('n');
    screen.wait_for("acme agent ready");
    mission(&mut screen);
    screen.press('z');

    screen.key(KeyCode::Esc, KeyModifiers::CONTROL);

    let shown = screen.wait_for("acme agent read:");
    assert!(
        shown.contains("acme agent read: 1b 5b 32 37 3b 35 75"),
        "{shown}"
    );
}

#[test]
fn ctrl_backspace_reaches_a_zoomed_session_that_asked_for_the_kitty_protocol_as_ctrl_h() {
    let mut screen = Screen::new(kitty_reader(1));
    screen.press('n');
    screen.wait_for("acme agent ready");
    mission(&mut screen);
    screen.press('z');

    screen.key(KeyCode::Backspace, KeyModifiers::CONTROL);

    let shown = screen.wait_for("acme agent read:");
    assert!(shown.contains("acme agent read: 08"), "{shown}");
}

#[test]
fn a_paste_goes_to_the_zoomed_session() {
    let mut screen = Screen::new(raw_reader(2));
    screen.press('n');
    screen.wait_for("acme agent ready");
    mission(&mut screen);
    screen.press('z');

    screen.app.paste("ab");

    let shown = screen.wait_for("acme agent read: 61 62");
    assert!(shown.contains("acme agent read: 61 62"), "{shown}");
}

#[test]
fn enter_on_a_zoomed_stopped_card_leaves_and_resumes_it() {
    let scratch = Scratch::new();
    scratch.remember(ID, TITLE, 0);
    scratch.transcript(ID, r#"{"type":"user","message":{}}"#);
    let mut screen = scratch.watching(script("echo \"acme agent resumed\"; exec sleep 600"));
    screen.wait_for(TITLE);
    mission(&mut screen);
    screen.press('z');
    screen.wait_for("Stopped.");

    screen.key(KeyCode::Enter, KeyModifiers::NONE);

    let shown = screen.wait_for("acme agent resumed");
    assert!(!shown.starts_with(&heading()), "{shown}");
}

#[test]
fn a_zoomed_exited_session_shows_its_last_lines() {
    let mut screen = Screen::new(script(
        "n=0; while [ $n -lt 40 ]; do n=$((n+1)); echo \"acme line $n\"; done; \
         echo 'acme agent done'",
    ));
    screen.press('n');
    screen.wait_for_all(&["exited", "acme agent done"]);
    mission(&mut screen);

    screen.press('z');

    let shown = screen.wait_for("acme agent done");
    assert!(shown.contains("acme agent done"), "{shown}");
}

#[test]
fn the_prefix_then_z_goes_back_to_the_grid_with_the_zoomed_tile_selected() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 3);
    mission(&mut screen);
    screen.press('2');
    screen.press('z');

    screen.prefixed('z');

    let shown = screen.draw();
    let last = shown.lines().last().unwrap_or_default();
    assert!(last.contains(&mission_footer()), "{shown}");
    assert!(
        shown.contains(&label(1, State::Unknown, "acme-home 1")),
        "{shown}"
    );
    screen.press('z');
    let shown = screen.draw();
    let last = shown.lines().last().unwrap_or_default();
    assert!(last.contains(&zoomed_footer("acme-home 2")), "{shown}");
}

#[test]
fn the_prefix_then_z_gives_the_session_back_the_size_it_had() {
    needs_a_terminal();
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = Screen::new(sized_agent(scratch.path()));
    screen.press('n');
    let shown = screen.wait_for("acme agent 1");
    let corner = pane_corner(&shown);
    let pane = format!("size:{} {}", 20 - 2, 120 - corner - 2);
    mission(&mut screen);
    screen.press('z');
    let inside = inside();
    screen.wait_for(&format!("size:{} {}", inside.height, inside.width));

    screen.prefixed('z');

    let shown = screen.wait_for(&pane);
    assert!(shown.contains(&pane), "{shown}");
}

#[test]
fn the_prefix_then_l_zooms_the_next_chip_and_h_the_previous() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 3);
    mission(&mut screen);
    screen.press('1');
    screen.press('z');

    screen.prefixed('l');
    assert!(bottom(&mut screen).contains(&zoomed_footer("acme-home 2")));
    screen.prefixed('l');
    screen.prefixed('l');
    assert!(bottom(&mut screen).contains(&zoomed_footer("acme-home 3")));
    screen.prefixed('h');

    let shown = screen.draw();
    let strip_row = shown.lines().nth(18).unwrap_or_default();
    assert!(strip_row.starts_with(&chips(3, 1)), "{shown}");
    assert!(
        bottom(&mut screen).contains(&zoomed_footer("acme-home 2")),
        "{shown}"
    );
}

#[test]
fn the_prefix_then_h_on_the_first_chip_stays_zoomed_on_it() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 2);
    mission(&mut screen);
    screen.press('1');
    screen.press('z');

    screen.prefixed('h');

    let shown = screen.draw();
    assert!(shown.starts_with(&heading()), "{shown}");
    assert!(
        bottom(&mut screen).contains(&zoomed_footer("acme-home 1")),
        "{shown}"
    );
}

#[test]
fn an_escape_typed_fast_before_the_prefix_reaches_the_zoomed_session() {
    let mut screen = Screen::new(raw_reader(1));
    screen.press('n');
    screen.wait_for("acme agent ready");
    mission(&mut screen);
    screen.press('z');

    screen.key(
        KeyCode::Char('/'),
        KeyModifiers::CONTROL | KeyModifiers::ALT,
    );
    screen.key(KeyCode::Esc, KeyModifiers::NONE);

    let shown = screen.wait_for("acme agent read: 1b");
    assert!(shown.contains("acme agent read: 1b"), "{shown}");
    assert!(shown.starts_with(&heading()), "{shown}");
}

#[test]
fn the_prefix_then_p_sends_the_prefix_to_the_zoomed_session() {
    let mut screen = Screen::new(raw_reader(1));
    screen.press('n');
    screen.wait_for("acme agent ready");
    mission(&mut screen);
    screen.press('z');

    screen.prefixed('p');

    let shown = screen.wait_for("acme agent read: 1f");
    assert!(shown.contains("acme agent read: 1f"), "{shown}");
    assert!(shown.starts_with(&heading()), "{shown}");
}

#[test]
fn keys_typed_to_the_zoomed_session_are_logged_under_it() {
    let (app, lines) = logged(App::new(reading_agent()));
    let mut screen = Screen::of(app);
    screen.press('n');
    screen.press('n');
    mission(&mut screen);
    screen.press('1');
    screen.press('z');

    screen.press('a');

    let lines = read(&lines);
    assert_eq!(count(&lines, " input to=session session=1 bytes=1"), 1);
    assert_eq!(count(&lines, " input to=session session=2 "), 0);
}

#[test]
fn a_paste_to_the_zoomed_session_is_logged_under_it() {
    let (app, lines) = logged(App::new(reading_agent()));
    let mut screen = Screen::of(app);
    screen.press('n');
    screen.press('n');
    mission(&mut screen);
    screen.press('1');
    screen.press('z');

    screen.app.paste("ab");
    screen.draw();

    let lines = read(&lines);
    assert_eq!(count(&lines, " input to=session session=1 bytes=2"), 1);
    assert_eq!(count(&lines, " input to=session session=2 "), 0);
}

#[test]
fn a_prefix_action_from_the_zoom_acts_on_the_zoomed_card() {
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = sessions(scratch.path(), 3);
    screen.prefixed('1');
    mission(&mut screen);
    screen.press('3');
    screen.press('z');

    screen.prefixed('x');

    let shown = screen.draw();
    assert!(shown.contains("▌ · acme-home 3"), "{shown}");
    assert!(!shown.contains("▌ · acme-home 1"), "{shown}");
}

#[test]
fn a_session_leaving_the_zoom_after_the_terminal_narrowed_takes_the_new_panes_size() {
    needs_a_terminal();
    let scratch = tempfile::tempdir().unwrap();
    let mut screen = Screen::new(sized_agent(scratch.path()));
    screen.press('n');
    screen.wait_for("acme agent 1");
    screen.resize(100, 20);
    let corner = pane_corner(&screen.draw());
    let pane = format!("size:{} {}", 20 - 2, 100 - corner - 2);
    screen.resize(120, 20);
    mission(&mut screen);
    screen.press('z');
    screen.resize(100, 20);

    screen.prefixed('z');

    let shown = screen.wait_for(&pane);
    assert!(shown.contains(&pane), "{shown}");
}

fn inside() -> Rect {
    let (tile, _) = zoom_areas(Rect::new(0, 1, 120, 18));
    Block::bordered().inner(tile)
}

fn chips(count: usize, zoomed: usize) -> String {
    let headlines: Vec<Headline> = (1..=count)
        .map(|n| Headline {
            state: State::Unknown,
            title: format!("acme-home {n}"),
            repository: String::new(),
            branch: None,
            age: None,
        })
        .collect();
    text(&strip(&headlines, zoomed, 120))
}

fn bottom(screen: &mut Screen) -> String {
    screen.draw().lines().last().unwrap_or_default().to_string()
}

fn kitty_reader(length: usize) -> Vec<String> {
    script(&format!(
        "stty raw -echo; printf '\\033[>1u' >&2; echo 'acme agent ready' >&2; \
         dd bs=1 count={length} 2>/dev/null | od -An -tx1 | tr -s ' \\n' '  ' | \
         sed 's/^/acme agent read:/' >&2; exec sleep 600"
    ))
}
