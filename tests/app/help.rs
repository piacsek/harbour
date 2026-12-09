use crossterm::event::{KeyCode, KeyModifiers, MouseButton, MouseEventKind};
use harbour::app::App;
use harbour::help;
use harbour::keymap::{Action, Keymap};
use harbour::state::{self, State};
use ratatui::style::Color;

const WIDE: usize = 200;

use crate::{Screen, directory, raw_agent, reading_agent, shows_titled, sidebar_name};

#[test]
fn question_mark_shows_the_help_box_titled_harbour_help() {
    let mut screen = Screen::new(reading_agent());

    screen.prefixed('?');

    let shown = screen.draw();
    assert!(shows_titled(&shown, help::TITLE.trim()), "{shown}");
}

#[test]
fn the_help_box_draws_rounded_corners() {
    let mut screen = Screen::new(reading_agent());

    screen.prefixed('?');

    let shown = screen.draw();
    assert!(shown.contains(&format!("╭{}", help::TITLE)), "{shown}");
}

#[test]
fn the_help_box_names_the_prefix_and_how_to_close_it() {
    let mut screen = Screen::new(reading_agent());

    screen.prefixed('?');

    let shown = screen.draw();
    assert!(
        shown.contains(&text(&help::prefix_title(&Keymap::default(), Color::Cyan))),
        "{shown}"
    );
    assert!(
        shown.contains(&text(&help::footer(&Keymap::default()))),
        "{shown}"
    );
}

#[test]
fn the_help_box_is_centred_on_the_screen() {
    let mut screen = Screen::new(reading_agent());

    screen.prefixed('?');

    let shown = screen.draw();
    let (left, right) = box_columns(&shown);
    assert!(left.abs_diff(119 - right) <= 1, "{shown}");
}

#[test]
fn the_help_box_leaves_the_sidebar_showing_beside_it() {
    let mut screen = Screen::new(reading_agent());

    screen.prefixed('?');

    let shown = screen.draw();
    assert!(shows_titled(&shown, sidebar_name().trim()), "{shown}");
}

#[test]
fn the_whole_help_fits_a_120_by_20_terminal() {
    let mut screen = Screen::new(reading_agent());

    screen.prefixed('?');

    let shown = screen.draw();
    assert!(shown.contains(help::KEYS[0].0), "{shown}");
    assert!(shown.contains(&last()), "{shown}");
    assert!(shown.lines().last().unwrap().contains('╰'), "{shown}");
}

#[test]
fn the_groups_sit_in_two_columns_wherever_those_fit_the_screen() {
    let mut screen = Screen::new(reading_agent());
    screen.resize(100, 30);

    screen.prefixed('?');

    let shown = screen.draw();
    let (x, y) = glyph_at(&shown, help::KEYS[0].0);
    assert_eq!(glyph_at(&shown, help::KEYS[2].0).1, y, "{shown}");
    assert!(glyph_at(&shown, help::KEYS[2].0).0 > x, "{shown}");
    assert!(shown.contains(&last()), "{shown}");
}

#[test]
fn the_groups_stack_in_one_column_where_two_do_not_fit() {
    let mut screen = Screen::new(reading_agent());
    screen.resize(78, 40);

    screen.prefixed('?');

    let shown = screen.draw();
    let (x, y) = glyph_at(&shown, help::KEYS[0].0);
    assert_eq!(glyph_at(&shown, help::KEYS[2].0).0, x, "{shown}");
    assert!(glyph_at(&shown, help::KEYS[2].0).1 > y, "{shown}");
    assert!(shown.contains(&last()), "{shown}");
}

#[test]
fn question_mark_says_how_to_resume_and_forget_a_stopped_session() {
    let mut screen = Screen::new(reading_agent());

    screen.prefixed('?');

    let shown = screen.draw();
    assert!(shown.contains(described(1, 2)), "{shown}");
    assert!(shown.contains(described(0, 1)), "{shown}");
    assert!(shown.contains(&last()), "{shown}");
}

#[test]
fn the_whole_help_shows_on_an_80_by_24_terminal() {
    let mut screen = Screen::new(reading_agent());
    screen.resize(80, 24);

    screen.prefixed('?');

    let shown = screen.draw();
    assert!(shown.contains(help::KEYS[0].0), "{shown}");
    assert!(shown.contains(help::KEYS[3].0), "{shown}");
    assert!(shown.contains(described(4, 3)), "{shown}");
    assert!(shown.contains(&last()), "{shown}");
    assert!(shown.contains('╰'), "{shown}");
}

#[test]
fn a_box_too_narrow_for_both_titles_keeps_only_harbour_help() {
    let mut screen = Screen::new(reading_agent());
    screen.resize(30, 40);

    screen.prefixed('?');

    let shown = screen.draw();
    let top = shown
        .lines()
        .find(|line| line.contains(help::TITLE))
        .unwrap();
    let after = &top[top.find(help::TITLE).unwrap() + help::TITLE.len()..];
    assert!(
        after.trim_end_matches('╮').chars().all(|c| c == '─'),
        "{shown}"
    );
}

#[test]
fn a_box_too_narrow_for_the_footer_leaves_its_bottom_border_bare() {
    let mut screen = Screen::new(reading_agent());
    screen.resize(16, 40);

    screen.prefixed('?');

    let shown = screen.draw();
    let bottom = shown.lines().find(|line| line.contains('╰')).unwrap();
    assert!(
        bottom.chars().all(|c| matches!(c, '╰' | '─' | '╯')),
        "{shown}"
    );
}

#[test]
fn a_help_taller_than_the_screen_is_clipped_with_its_borders_whole() {
    let mut screen = Screen::new(reading_agent());
    screen.resize(70, 24);

    screen.prefixed('?');

    let shown = screen.draw();
    assert!(shown.lines().next().unwrap().contains('╭'), "{shown}");
    assert!(shown.lines().last().unwrap().contains('╰'), "{shown}");
    assert!(shown.contains(help::KEYS[0].0), "{shown}");
    assert!(!shown.contains(&last()), "{shown}");
}

#[test]
fn a_help_wider_than_the_screen_is_clipped_to_its_width() {
    let mut screen = Screen::new(reading_agent());
    screen.resize(40, 40);

    screen.prefixed('?');

    let shown = screen.draw();
    let top = shown
        .lines()
        .find(|line| line.contains("╭ harbour help "))
        .unwrap();
    assert!(top.starts_with('╭'), "{shown}");
    assert!(top.ends_with('╮'), "{shown}");
}

#[test]
fn a_key_after_the_prefix_is_drawn_in_the_accent() {
    let mut screen = Screen::of(App::new(reading_agent()).with_accent(Color::Magenta));

    screen.prefixed('?');

    let shown = screen.draw();
    let (x, y) = key_at(&shown, described(2, 0));
    assert_eq!(screen.cell(x, y).fg, Color::Magenta);
}

#[test]
fn the_title_draws_the_prefix_in_the_accent() {
    let mut screen = Screen::of(App::new(reading_agent()).with_accent(Color::Magenta));

    screen.prefixed('?');

    let shown = screen.draw();
    let title = text(&help::prefix_title(&Keymap::default(), Color::Magenta));
    let (x, y) = glyph_at(&shown, title.trim());
    assert_eq!(screen.cell(x, y).fg, Color::Magenta);
}

#[test]
fn a_key_pressed_alone_is_drawn_without_the_accent() {
    let mut screen = Screen::new(reading_agent());

    screen.prefixed('?');

    let shown = screen.draw();
    let (x, y) = key_at(&shown, described(1, 4));
    assert_eq!(screen.cell(x, y).fg, Color::Reset);
}

#[test]
fn question_mark_explains_the_dots() {
    let mut screen = Screen::new(reading_agent());

    screen.prefixed('?');

    let shown = screen.draw();
    assert!(shown.contains(&last()), "{shown}");
    let (x, y) = glyph_at(&shown, State::Blocked.glyph());
    assert_eq!(screen.cell(x, y).fg, Color::Red);
}

#[test]
fn the_help_names_a_configured_prefix_in_its_title() {
    let keymap = Keymap::default().with_prefix(']');
    let mut screen = Screen::of(App::new(reading_agent()).with_keymap(keymap.clone()));

    screen.key(KeyCode::Char(']'), KeyModifiers::CONTROL);
    screen.press('?');

    let shown = screen.draw();
    assert!(
        shown.contains(&text(&help::prefix_title(&keymap, Color::Cyan))),
        "{shown}"
    );
}

#[test]
fn no_note_shows_in_the_help() {
    let mut screen = Screen::new(reading_agent());
    screen.resize(80, 24);

    screen.prefixed('?');

    let shown = screen.draw();
    assert!(!shown.contains("HARBOUR_DIR_PICKER"), "{shown}");
    assert!(!shown.contains("HARBOUR_EDITOR"), "{shown}");
    assert!(!shown.contains("HARBOUR_LOG"), "{shown}");
    assert!(!shown.contains("C-Backspace"), "{shown}");
    assert!(!shown.contains("vim-tmux-navigator"), "{shown}");
    assert!(!shown.contains("Alt-Enter"), "{shown}");
}

#[test]
fn a_key_that_types_nothing_hides_the_help_and_does_nothing_else() {
    let mut screen = Screen::new(reading_agent());
    screen.prefixed('?');

    screen.key(KeyCode::Enter, KeyModifiers::NONE);

    let shown = screen.draw();
    assert!(!shown.contains(&last()), "{shown}");
    assert!(!shown.contains(&format!("{} 1", directory())), "{shown}");
}

#[test]
fn a_click_in_the_pane_hides_the_help_and_does_not_focus_the_pane() {
    let mut screen = Screen::new(raw_agent("", 1));
    screen.press('n');
    screen.wait_for("acme agent ready");
    screen.prefixed('?');

    screen.mouse(MouseEventKind::Down(MouseButton::Left), 45, 3);
    screen.press('z');
    screen.key(KeyCode::Enter, KeyModifiers::NONE);
    screen.press('w');

    let shown = screen.wait_for("acme agent read:w");
    assert!(shown.contains("acme agent read:w"), "{shown}");
    assert!(!shown.contains(&last()), "{shown}");
}

#[test]
fn a_paste_hides_the_help() {
    let mut screen = Screen::new(reading_agent());
    screen.prefixed('?');

    screen.app.paste("acme");

    let shown = screen.draw();
    assert!(!shown.contains(&last()), "{shown}");
}

#[test]
fn typing_in_the_help_narrows_it_to_the_matching_actions() {
    let mut screen = Screen::new(reading_agent());
    screen.prefixed('?');

    typed(&mut screen, "zoom");

    let shown = screen.draw();
    assert!(shown.contains(described(2, 0)), "{shown}");
    assert!(!shown.contains(described(0, 0)), "{shown}");
    assert!(!shown.contains(&last()), "{shown}");
}

#[test]
fn the_query_shows_in_the_bottom_border() {
    let mut screen = Screen::new(reading_agent());
    screen.prefixed('?');

    typed(&mut screen, "zoom");

    let shown = screen.draw();
    let bottom = shown.lines().find(|line| line.contains('╰')).unwrap();
    assert!(
        bottom.contains(&text(&search_footer("zoom", WIDE))),
        "{shown}"
    );
}

#[test]
fn a_letter_typed_in_the_help_starts_no_session() {
    let mut screen = Screen::new(reading_agent());
    screen.prefixed('?');

    screen.press('n');

    let shown = screen.draw();
    assert!(shown.contains(&text(&search_footer("n", WIDE))), "{shown}");
    assert!(!shown.contains(&format!("{} 1", directory())), "{shown}");
}

#[test]
fn a_query_that_matches_nothing_says_so_in_the_box() {
    let mut screen = Screen::new(reading_agent());
    screen.prefixed('?');

    typed(&mut screen, "qqq");

    let shown = screen.draw();
    let said = text(&help::found(&Keymap::default(), Color::Cyan, 120, "qqq")[0]);
    assert!(shown.contains(said.trim()), "{shown}");
}

#[test]
fn backspace_takes_the_last_character_off_the_query() {
    let mut screen = Screen::new(reading_agent());
    screen.prefixed('?');
    typed(&mut screen, "zoomx");

    screen.key(KeyCode::Backspace, KeyModifiers::NONE);

    let shown = screen.draw();
    assert!(
        shown.contains(&text(&search_footer("zoom", WIDE))),
        "{shown}"
    );
}

#[test]
fn backspace_on_an_empty_query_keeps_the_help_open() {
    let mut screen = Screen::new(reading_agent());
    screen.prefixed('?');

    screen.key(KeyCode::Backspace, KeyModifiers::NONE);

    let shown = screen.draw();
    assert!(shown.contains(&last()), "{shown}");
}

#[test]
fn esc_clears_the_query_and_shows_the_whole_help() {
    let mut screen = Screen::new(reading_agent());
    screen.prefixed('?');
    typed(&mut screen, "zoom");

    screen.key(KeyCode::Esc, KeyModifiers::NONE);

    let shown = screen.draw();
    assert!(shown.contains(described(0, 0)), "{shown}");
    assert!(shown.contains(&last()), "{shown}");
}

#[test]
fn esc_with_an_empty_query_closes_the_help() {
    let mut screen = Screen::new(reading_agent());
    screen.prefixed('?');
    typed(&mut screen, "zoom");
    screen.key(KeyCode::Esc, KeyModifiers::NONE);

    screen.key(KeyCode::Esc, KeyModifiers::NONE);

    let shown = screen.draw();
    assert!(!shown.contains(help::TITLE), "{shown}");
}

#[test]
fn question_mark_with_a_query_is_typed() {
    let mut screen = Screen::new(reading_agent());
    screen.prefixed('?');
    typed(&mut screen, "zoom");

    screen.press('?');

    let shown = screen.draw();
    assert!(
        shown.contains(&text(&search_footer("zoom?", WIDE))),
        "{shown}"
    );
}

#[test]
fn question_mark_with_an_empty_query_closes_the_help() {
    let mut screen = Screen::new(reading_agent());
    screen.prefixed('?');

    screen.press('?');

    let shown = screen.draw();
    assert!(!shown.contains(help::TITLE), "{shown}");
}

#[test]
fn a_rebound_help_key_is_typed_once_a_query_is_there() {
    let keymap = Keymap::default().bind(Action::Help, Some('H'));
    let mut screen = Screen::of(App::new(reading_agent()).with_keymap(keymap));
    screen.prefixed('H');
    typed(&mut screen, "zoom");

    screen.press('H');

    let shown = screen.draw();
    assert!(
        shown.contains(&text(&search_footer("zoomH", WIDE))),
        "{shown}"
    );
}

#[test]
fn reopening_the_help_starts_with_an_empty_query() {
    let mut screen = Screen::new(reading_agent());
    screen.prefixed('?');
    typed(&mut screen, "zoom");
    screen.key(KeyCode::Enter, KeyModifiers::NONE);

    screen.prefixed('?');

    let shown = screen.draw();
    assert!(shown.contains(&last()), "{shown}");
}

#[test]
fn the_box_keeps_its_width_while_a_query_narrows_it() {
    let mut screen = Screen::new(reading_agent());
    screen.prefixed('?');
    let before = box_columns(&screen.draw());

    typed(&mut screen, "zoom");

    let shown = screen.draw();
    let (left, right) = top_columns(&shown);
    assert_eq!(left, before.0, "{shown}");
    assert_eq!(right, before.1, "{shown}");
}

#[test]
fn ctrl_h_takes_the_last_character_off_the_query() {
    let mut screen = Screen::new(reading_agent());
    screen.prefixed('?');
    typed(&mut screen, "zoomx");

    screen.key(KeyCode::Char('h'), KeyModifiers::CONTROL);

    let shown = screen.draw();
    assert!(
        shown.contains(&text(&search_footer("zoom", WIDE))),
        "{shown}"
    );
}

#[test]
fn a_key_with_meta_closes_the_help() {
    let mut screen = Screen::new(reading_agent());
    screen.prefixed('?');

    screen.key(KeyCode::Char('z'), KeyModifiers::META);

    let shown = screen.draw();
    assert!(!shown.contains(help::TITLE), "{shown}");
}

#[test]
fn the_box_keeps_its_width_where_the_whole_help_takes_one_column() {
    let mut screen = Screen::new(reading_agent());
    screen.resize(78, 40);
    screen.prefixed('?');
    let before = top_columns(&screen.draw());

    typed(&mut screen, "side");

    let shown = screen.draw();
    let (left, right) = top_columns(&shown);
    assert_eq!(left, before.0, "{shown}");
    assert_eq!(right, before.1, "{shown}");
}

#[test]
fn a_long_query_that_matches_nothing_keeps_the_box_width() {
    let mut screen = Screen::new(reading_agent());
    screen.resize(78, 40);
    screen.prefixed('?');
    let before = top_columns(&screen.draw());

    typed(&mut screen, &"q".repeat(60));

    let shown = screen.draw();
    let (left, right) = top_columns(&shown);
    assert_eq!(left, before.0, "{shown}");
    assert_eq!(right, before.1, "{shown}");
}

#[test]
fn the_footer_keeps_the_end_of_a_query_too_long_for_the_box() {
    let mut screen = Screen::new(reading_agent());
    screen.resize(40, 40);
    screen.prefixed('?');

    typed(&mut screen, "zoomzoomzoom");

    let shown = screen.draw();
    let bottom = shown.lines().find(|line| line.contains('╰')).unwrap();
    let footer = text(&search_footer("zoomzoomzoom", inside(&shown)));
    assert!(bottom.contains(footer.trim()), "{shown}");
}

#[test]
fn the_query_stops_growing_at_64_characters() {
    let mut screen = Screen::new(reading_agent());
    screen.prefixed('?');
    typed(&mut screen, &"a".repeat(64));

    screen.press('b');

    let shown = screen.draw();
    let footer = text(&search_footer(&"a".repeat(64), inside(&shown)));
    assert!(shown.contains(footer.trim()), "{shown}");
}

#[test]
fn a_no_match_line_cut_by_a_narrow_screen_ends_in_an_ellipsis() {
    let mut screen = Screen::new(reading_agent());
    screen.resize(30, 40);
    screen.prefixed('?');

    typed(&mut screen, &"q".repeat(20));

    let shown = screen.draw();
    let row = shown
        .lines()
        .find(|line| line.contains("no action matches"))
        .unwrap();
    assert!(
        row.trim_end()
            .trim_end_matches('│')
            .trim_end()
            .ends_with('\u{2026}'),
        "{shown}"
    );
}

#[test]
fn the_help_key_closes_the_help_in_the_case_that_opened_it() {
    let keymap = Keymap::default().bind(Action::Help, Some('G'));
    let mut screen = Screen::of(App::new(reading_agent()).with_keymap(keymap));
    screen.prefixed('g');
    assert!(screen.draw().contains(help::TITLE), "{}", screen.draw());

    screen.press('g');

    let shown = screen.draw();
    assert!(!shown.contains(help::TITLE), "{shown}");
}

fn inside(shown: &str) -> usize {
    let (left, right) = top_columns(shown);
    right - left - 1
}

fn top_columns(shown: &str) -> (usize, usize) {
    let top = shown.lines().find(|line| line.contains('╭')).unwrap();
    let left = top.chars().position(|c| c == '╭').unwrap();
    let right = top.chars().position(|c| c == '╮').unwrap();
    (left, right)
}

fn typed(screen: &mut Screen, query: &str) {
    for c in query.chars() {
        screen.press(c);
    }
}

fn described(group: usize, row: usize) -> &'static str {
    help::KEYS[group].1[row].2
}

fn key_at(shown: &str, what: &str) -> (u16, u16) {
    let (y, line) = shown
        .lines()
        .enumerate()
        .find(|(_, line)| line.contains(what))
        .unwrap();
    let before = line[..line.find(what).unwrap()].trim_end();
    let start = before.rfind(' ').map_or(0, |at| at + 1);
    let x = before[..start].chars().count();
    (u16::try_from(x).unwrap(), u16::try_from(y).unwrap())
}

fn last() -> String {
    text(&state::legend())
}

fn text(line: &ratatui::text::Line) -> String {
    line.spans
        .iter()
        .map(|span| span.content.as_ref())
        .collect()
}

fn box_columns(shown: &str) -> (usize, usize) {
    let top = shown.lines().next().unwrap();
    let left = top.chars().position(|c| c == '╭').unwrap();
    let right = top.chars().position(|c| c == '╮').unwrap();
    (left, right)
}

fn glyph_at(shown: &str, text: &str) -> (u16, u16) {
    let (y, line) = shown
        .lines()
        .enumerate()
        .find(|(_, line)| line.contains(text))
        .unwrap();
    let x = line[..line.find(text).unwrap()].chars().count();
    (u16::try_from(x).unwrap(), u16::try_from(y).unwrap())
}

fn search_footer(query: &str, room: usize) -> ratatui::text::Line<'static> {
    help::search_footer(query, usize::MAX, 0, room).0
}
