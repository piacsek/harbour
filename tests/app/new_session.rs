use std::fs;
use std::path::{Path, PathBuf};

use crossterm::event::{KeyCode, KeyModifiers, MouseButton, MouseEventKind};
use harbour::agent::Agent;
use harbour::app::App;
use harbour::new_session;
use harbour::picker::Picker;

use crate::{Screen, directory, in_order, script, settled};

#[test]
fn with_one_agent_n_starts_it_without_the_window() {
    let mut screen = Screen::of(App::new(claude()).with_agents(vec![(Agent::Codex, codex())]));

    screen.press('n');

    let shown = screen.wait_for("acme codex ready");
    assert!(!shown.contains(new_session::TITLE), "{shown}");
}

#[test]
fn with_both_agents_n_opens_the_window_naming_both() {
    let mut screen = Screen::of(both());

    screen.press('n');

    let shown = screen.wait_for(new_session::TITLE);
    assert!(in_order(&shown, &["claude", "codex"]), "{shown}");
}

#[test]
fn with_nerd_fonts_the_window_title_has_its_glyph() {
    let mut screen = Screen::of(both().with_nerd_font());

    screen.press('n');

    let shown = screen.wait_for(new_session::title(true));
    assert!(!shown.contains(new_session::TITLE), "{shown}");
}

#[test]
fn with_no_card_the_window_asks_for_a_directory_and_enter_does_nothing() {
    let mut screen = Screen::of(both());
    screen.press('n');
    screen.wait_for("l pick a directory");

    screen.key(KeyCode::Enter, KeyModifiers::NONE);

    let shown = settled(&mut screen, |shown| shown.contains("acme claude ready"));
    assert!(shown.contains(new_session::TITLE), "{shown}");
    assert!(!shown.contains("acme claude ready"), "{shown}");
}

#[test]
fn l_without_a_picker_starts_the_chosen_agent_in_harbours_directory() {
    let mut screen = Screen::of(both());
    screen.press('n');
    screen.wait_for(new_session::TITLE);

    screen.press('l');

    let shown = screen.wait_for("acme claude ready");
    assert!(shown.contains(&format!("{} 1", directory())), "{shown}");
    assert!(!shown.contains(new_session::TITLE), "{shown}");
}

#[test]
fn the_window_is_filled_with_the_selected_cards_directory() {
    let mut screen = started(both());

    screen.press('n');

    let shown = screen.wait_for(new_session::TITLE);
    let row = line_with(&shown, "l pick ›");
    assert!(row.contains(&directory()), "{shown}");
}

#[test]
fn enter_starts_the_chosen_agent_in_that_directory() {
    let mut screen = started(both());
    screen.press('n');
    screen.wait_for(new_session::TITLE);

    screen.key(KeyCode::Enter, KeyModifiers::NONE);

    let shown = screen.wait_for(&format!("{} 2", directory()));
    assert!(!shown.contains(new_session::TITLE), "{shown}");
}

#[test]
fn j_then_l_chooses_codex_and_enter_starts_it() {
    let mut screen = started(both());
    screen.press('n');
    screen.wait_for(new_session::TITLE);

    screen.press('j');
    screen.press('l');
    let chosen = screen.wait_for("h l");
    screen.key(KeyCode::Enter, KeyModifiers::NONE);

    assert!(line_with(&chosen, "h l").contains("● >_ codex"), "{chosen}");
    let shown = screen.wait_for("acme codex ready");
    assert!(shown.contains("acme codex ready"), "{shown}");
}

#[test]
fn h_stops_at_the_first_agent_and_l_at_the_last() {
    let mut screen = started(both());
    screen.press('n');
    screen.wait_for(new_session::TITLE);
    screen.key(KeyCode::Down, KeyModifiers::NONE);

    screen.press('h');
    let first = screen.wait_for("h l");
    screen.key(KeyCode::Right, KeyModifiers::NONE);
    screen.key(KeyCode::Right, KeyModifiers::NONE);
    let last = screen.wait_for("● >_ codex");

    assert!(line_with(&first, "h l").contains("● ✻ claude"), "{first}");
    assert!(line_with(&last, "h l").contains("● >_ codex"), "{last}");
}

#[test]
fn k_brings_the_focus_back_to_the_directory() {
    let mut screen = started(both());
    screen.press('n');
    screen.wait_for(new_session::TITLE);
    screen.key(KeyCode::Tab, KeyModifiers::NONE);
    screen.wait_for("h l");

    screen.press('k');

    let shown = screen.wait_for("l pick ›");
    assert!(!shown.contains("h l"), "{shown}");
}

#[test]
fn esc_closes_the_window_and_starts_nothing() {
    let mut screen = started(both());
    screen.press('n');
    screen.wait_for(new_session::TITLE);

    screen.key(KeyCode::Esc, KeyModifiers::NONE);

    let shown = screen.wait_until("the window closed", |shown| {
        !shown.contains(new_session::TITLE)
    });
    assert!(!shown.contains(&format!("{} 2", directory())), "{shown}");
}

#[test]
fn the_window_takes_every_key() {
    let mut screen = started(both());
    screen.press('n');
    screen.wait_for(new_session::TITLE);

    screen.press('x');

    let shown = settled(&mut screen, |shown| shown.contains("End? y/n"));
    assert!(!shown.contains("End? y/n"), "{shown}");
    assert!(shown.contains(new_session::TITLE), "{shown}");
}

#[test]
fn esc_in_the_picker_comes_back_to_the_window_unchanged() {
    let picker = script("echo 'acme picker' >&2; dd bs=1 count=1 >/dev/null 2>&1; exit 130");
    let mut screen = Screen::of(both().with_picker(Picker::Command(picker)));
    screen.press('n');
    screen.wait_for(new_session::TITLE);
    screen.press('j');
    screen.press('l');
    screen.press('k');
    screen.wait_for("▌ directory   ▸ l pick a directory");

    screen.press('l');
    screen.wait_for("acme picker");
    screen.key(KeyCode::Esc, KeyModifiers::NONE);

    let shown = screen.wait_for(new_session::TITLE);
    assert!(
        line_with(&shown, ">_ codex").contains("● >_ codex"),
        "{shown}"
    );
    assert!(
        shown.contains("▌ directory   ▸ l pick a directory"),
        "{shown}"
    );
}

#[test]
fn a_picked_directory_starts_the_chosen_agent_there_at_once() {
    let scratch = tempfile::tempdir().unwrap();
    let web = scratch.path().join("acme-web");
    fs::create_dir(&web).unwrap();
    let picker = script(&format!("printf '%s\\n' '{}'", web.display()));
    let mut screen = Screen::of(both().with_picker(Picker::Command(picker)));
    screen.press('n');
    screen.wait_for(new_session::TITLE);
    screen.press('j');
    screen.press('l');
    screen.press('k');
    screen.wait_for("▌ directory   ▸ l pick a directory");

    screen.press('l');

    let shown = screen.wait_for_all(&["acme-web 1", "acme codex ready"]);
    assert!(shown.contains("acme-web 1"), "{shown}");
}

#[test]
fn the_checkout_shows_an_ellipsis_until_git_answers() {
    let mut screen = started(both().with_git(script("exec sleep 600")));

    screen.press('n');

    let shown = screen.wait_for(new_session::TITLE);
    assert!(below_path(&shown).contains('…'), "{shown}");
}

#[test]
fn the_checkout_shows_the_branch_git_reads() {
    let mut screen = started(both().with_git(script("printf '## acme-fix\\n M a.rs\\n'")));

    screen.press('n');

    let shown = screen.wait_for("acme-fix · changed");
    assert!(shown.contains("acme-fix · changed"), "{shown}");
}

#[test]
fn git_runs_in_the_directory_shown() {
    let mut screen = started(both().with_git(script("printf '## %s\\n' \"${PWD##*/}\"")));

    screen.press('n');

    let shown = screen.wait_for(&format!("{} · clean", directory()));
    assert!(shown.contains("· clean"), "{shown}");
}

#[test]
fn a_directory_outside_a_repository_says_so() {
    let mut screen =
        started(both().with_git(script("echo 'fatal: not a git repository' >&2; exit 128")));

    screen.press('n');

    let shown = screen.wait_for("not a git repository");
    assert!(shown.contains("not a git repository"), "{shown}");
}

#[test]
fn the_window_starts_on_the_agent_last_started_with() {
    let state = tempfile::tempdir().unwrap();
    fs::write(state.path().join("agent"), "codex\n").unwrap();
    let mut screen = started(both().with_agent_place(Some(state.path().join("agent"))));

    screen.press('n');

    let shown = screen.wait_for(new_session::TITLE);
    assert!(
        line_with(&shown, ">_ codex").contains("● >_ codex"),
        "{shown}"
    );
}

#[test]
fn a_garbled_last_agent_means_claude_code() {
    let state = tempfile::tempdir().unwrap();
    fs::write(state.path().join("agent"), "acme\n").unwrap();
    let mut screen = started(both().with_agent_place(Some(state.path().join("agent"))));

    screen.press('n');

    let shown = screen.wait_for(new_session::TITLE);
    assert!(
        line_with(&shown, "✻ claude").contains("● ✻ claude"),
        "{shown}"
    );
}

#[test]
fn starting_with_codex_writes_it_as_the_last_agent() {
    let state = tempfile::tempdir().unwrap();
    let place = state.path().join("harbour/agent");
    let mut screen = started(both().with_agent_place(Some(place.clone())));
    screen.press('n');
    screen.wait_for(new_session::TITLE);
    screen.press('j');
    screen.press('l');
    screen.wait_for("● >_ codex");

    screen.key(KeyCode::Enter, KeyModifiers::NONE);

    screen.wait_for("acme codex ready");
    assert_eq!(fs::read_to_string(&place).unwrap(), "codex\n");
    assert_eq!(mode(place.parent().unwrap()), 0o700);
}

#[test]
fn the_demo_offers_both_agents_and_a_clean_checkout_whatever_is_on_path() {
    let scratch = tempfile::tempdir().unwrap();
    let registry = harbour::demo::Registry::create_in(scratch.path()).unwrap();
    let mut screen = Screen::wide(App::demo(registry.path().to_path_buf()));

    screen.press('n');

    let shown = screen.wait_for("· clean");
    assert!(in_order(&shown, &["claude", "codex"]), "{shown}");
}

#[test]
fn enter_gives_the_new_session_the_focus() {
    crate::needs_a_terminal();
    let app = App::new(crate::reading_agent())
        .with_agents(vec![
            (Agent::ClaudeCode, crate::reading_agent()),
            (Agent::Codex, codex()),
        ])
        .with_git(script("exec sleep 600"));
    let mut screen = Screen::of(app);
    screen.press('n');
    screen.wait_for(new_session::TITLE);
    screen.press('l');
    screen.wait_for(&format!("{} 1", directory()));
    screen.key(KeyCode::Char('h'), KeyModifiers::CONTROL);
    screen.press('n');
    screen.wait_for(new_session::TITLE);
    screen.key(KeyCode::Enter, KeyModifiers::NONE);
    screen.wait_for(&format!("{} 2", directory()));

    screen.type_text("hello\r");

    let shown = screen.wait_for("acme agent got: hello");
    assert!(shown.contains("acme agent got: hello"), "{shown}");
}

#[test]
fn opening_the_window_again_while_git_still_reads_starts_no_second_git() {
    let scratch = tempfile::tempdir().unwrap();
    let count = scratch.path().join("count");
    let git = script(&format!(
        "echo read >> '{}'; exec sleep 600",
        count.display()
    ));
    let mut screen = started(both().with_git(git));
    screen.press('n');
    screen.wait_for(new_session::TITLE);
    screen.wait_until("git read once", |_| reads(&count) == 1);
    screen.key(KeyCode::Esc, KeyModifiers::NONE);
    screen.wait_until("the window closed", |shown| {
        !shown.contains(new_session::TITLE)
    });

    screen.press('n');
    screen.wait_for(new_session::TITLE);

    settled(&mut screen, |_| reads(&count) > 1);
    assert_eq!(reads(&count), 1);
}

#[test]
fn a_paste_reaches_the_picker_opened_from_the_window() {
    crate::needs_a_terminal();
    let scratch = tempfile::tempdir().unwrap();
    let web = scratch.path().join("acme-web");
    fs::create_dir(&web).unwrap();
    let picker = script("echo 'acme picker' >&2; read -r line; printf '%s\\n' \"$line\"");
    let mut screen = Screen::of(both().with_picker(Picker::Command(picker)));
    screen.press('n');
    screen.wait_for(new_session::TITLE);
    screen.press('l');
    screen.wait_for("acme picker");

    screen.app.paste(&web.display().to_string());
    screen.type_text("\r");

    let shown = screen.wait_for("acme-web 1");
    assert!(shown.contains("acme-web 1"), "{shown}");
}

#[test]
fn a_click_reaches_the_picker_opened_from_the_window() {
    let picker = script(
        "stty raw -echo; printf '\\033[?1000h\\033[?1006h' >&2; echo 'acme picker' >&2; \
         got=$(dd bs=1 count=5 2>/dev/null | tr '\\033' E); \
         printf 'acme picker got %s\\r\\n' \"$got\" >&2; exec sleep 600",
    );
    let mut screen = Screen::of(both().with_picker(Picker::Command(picker)));
    screen.press('n');
    screen.wait_for(new_session::TITLE);
    screen.press('l');
    screen.wait_for("acme picker");

    screen.mouse(MouseEventKind::Down(MouseButton::Left), 20, 6);

    let shown = screen.wait_for("acme picker got E[<0;");
    assert!(shown.contains("acme picker got E[<0;"), "{shown}");
}

#[test]
fn a_screen_too_narrow_for_the_box_opens_no_window() {
    let mut screen = started(both());
    screen.resize(6, 20);

    screen.press('n');
    screen.resize(120, 20);

    let shown = screen.draw();
    assert!(!shown.contains(new_session::TITLE), "{shown}");
}

#[test]
fn a_screen_shrunk_too_narrow_for_the_box_closes_the_window() {
    let mut screen = started(both());
    screen.press('n');
    screen.wait_for(new_session::TITLE);

    screen.resize(6, 20);
    screen.resize(120, 20);

    let shown = screen.draw();
    assert!(!shown.contains(new_session::TITLE), "{shown}");
}

#[test]
fn l_without_a_picker_gives_the_new_session_the_focus() {
    crate::needs_a_terminal();
    let app = App::new(crate::reading_agent())
        .with_agents(vec![
            (Agent::ClaudeCode, crate::reading_agent()),
            (Agent::Codex, codex()),
        ])
        .with_git(script("exec sleep 600"));
    let mut screen = Screen::of(app);
    screen.press('n');
    screen.wait_for(new_session::TITLE);
    screen.press('l');
    screen.wait_for(&format!("{} 1", directory()));

    screen.type_text("hello\r");

    let shown = screen.wait_for("acme agent got: hello");
    assert!(shown.contains("acme agent got: hello"), "{shown}");
}

#[test]
fn a_key_with_ctrl_held_does_nothing_in_the_window() {
    let mut screen = Screen::of(both());
    screen.press('n');
    screen.wait_for(new_session::TITLE);

    screen.key(KeyCode::Char('j'), KeyModifiers::CONTROL);

    let shown = settled(&mut screen, |shown| shown.contains("h l"));
    assert!(!shown.contains("h l"), "{shown}");
    assert!(shown.contains(new_session::TITLE), "{shown}");
}

#[test]
fn a_directories_file_adds_no_row_to_the_window() {
    let state = tempfile::tempdir().unwrap();
    let mut screen = started(both().with_agent_place(Some(with_directories(state.path()))));

    screen.press('n');

    let shown = settled(&mut screen, |shown| shown.contains("acme-web"));
    assert!(!shown.contains("acme-web"), "{shown}");
}

#[test]
fn j_from_the_directory_lands_on_the_agents_whatever_the_directories_file_holds() {
    let state = tempfile::tempdir().unwrap();
    let mut screen = started(both().with_agent_place(Some(with_directories(state.path()))));
    screen.press('n');
    settled(&mut screen, |shown| shown.contains("acme-web"));

    screen.press('j');

    let shown = settled(&mut screen, |shown| shown.contains("h l"));
    assert!(shown.contains("h l"), "{shown}");
}

#[test]
fn the_window_is_ten_rows_tall_on_a_tall_screen() {
    let state = tempfile::tempdir().unwrap();
    let mut screen = started(both().with_agent_place(Some(with_directories(state.path()))));
    screen.resize(120, 40);

    screen.press('n');

    let shown = settled(&mut screen, |shown| window_height(shown) != 10);
    assert_eq!(window_height(&shown), 10, "{shown}");
}

#[test]
fn a_start_writes_no_directories_file() {
    let state = tempfile::tempdir().unwrap();

    let _screen = started(both().with_agent_place(Some(state.path().join("agent"))));

    assert!(!state.path().join("directories").exists());
}

fn both() -> App {
    App::new(claude())
        .with_agents(vec![(Agent::ClaudeCode, claude()), (Agent::Codex, codex())])
        .with_git(script("exec sleep 600"))
}

fn started(app: App) -> Screen {
    let mut screen = Screen::of(app);
    screen.press('n');
    screen.wait_for(new_session::TITLE);
    screen.press('l');
    screen.wait_for(&format!("{} 1", directory()));
    screen.key(KeyCode::Char('h'), KeyModifiers::CONTROL);
    screen
}

fn claude() -> Vec<String> {
    script("echo 'acme claude ready'; exec sleep 600")
}

fn codex() -> Vec<String> {
    script("echo 'acme codex ready'; exec sleep 600")
}

fn line_with(shown: &str, text: &str) -> String {
    shown
        .lines()
        .find(|line| line.contains(text))
        .unwrap_or_default()
        .to_string()
}

fn below_path(shown: &str) -> String {
    let lines: Vec<&str> = shown.lines().collect();
    let at = lines
        .iter()
        .position(|line| line.contains("l pick ›"))
        .unwrap();
    lines[at + 1].to_string()
}

fn mode(folder: &Path) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    fs::metadata(folder).unwrap().permissions().mode() & 0o777
}

fn reads(count: &Path) -> usize {
    fs::read_to_string(count)
        .unwrap_or_default()
        .lines()
        .count()
}

fn with_directories(state: &Path) -> PathBuf {
    let web = state.join("acme-web");
    fs::create_dir(&web).unwrap();
    fs::write(state.join("directories"), format!("{}\n", web.display())).unwrap();
    state.join("agent")
}

fn window_height(shown: &str) -> usize {
    let lines: Vec<&str> = shown.lines().collect();
    let top = lines
        .iter()
        .position(|line| line.contains(new_session::TITLE))
        .unwrap_or_default();
    let bottom = lines
        .iter()
        .position(|line| line.contains(new_session::FOOTER))
        .unwrap_or_default();
    bottom.saturating_sub(top) + 1
}
