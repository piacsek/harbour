use harbour::config::Config;
use harbour::keymap::ACTIONS;
use harbour::topics::{USAGE, answer, first_page};
use unicode_width::UnicodeWidthStr;

const FIRST_PAGE: &str = "harbour: where shipping begins

usage: harbour [command]

  (no command)     on a terminal, the sidebar of sessions beside a live pane
  --demo           the same with made-up sessions, no agent needed
  status           one line of session counts, for the tmux status line
  log              print the newest log file's path
  config           print each setting and where it comes from
  edit <file>      open a file in the editor of the session that holds it
  changelog        print what each release changed
  help [word]      this page, a topic, or every entry mentioning a word
  --version        print the version

inside harbour     C-/ is the prefix; C-/ ? lists every key

topics             harbour help <topic>, or harbour help all
  keys             every key, as C-/ ? shows them
  config           the settings file and each setting
  sessions         starting, ending and tidying sessions, and their cards
  editor           the editor beside a session, and harbour edit
  tmux             the status line, pane keys and Shift-Enter
  terminal         what the prefix and modified keys need from a terminal
";

const TOPICS: [&str; 6] = ["keys", "config", "sessions", "editor", "tmux", "terminal"];

#[test]
fn the_first_page_names_every_command_and_topic() {
    assert_eq!(first_page(false), FIRST_PAGE);
}

#[test]
fn the_first_page_fits_a_screen_of_24_rows() {
    assert!(first_page(false).lines().count() < 24);
}

#[test]
fn a_usage_error_prints_the_usage_line_and_where_to_read_more() {
    assert_eq!(USAGE, "usage: harbour [command]\nharbour --help for more\n");
}

#[test]
fn styled_the_first_page_bolds_its_headings() {
    assert!(first_page(true).contains("\x1b[1mtopics\x1b[0m"));
}

#[test]
fn styled_a_topic_bolds_its_name() {
    assert!(topic("config", true).starts_with("\x1b[1mconfig\x1b[0m "));
}

#[test]
fn styled_the_keys_topic_draws_its_keys_in_the_accent() {
    assert!(topic("keys", true).contains("\n  \x1b[36mC-/ z\x1b[0m "));
}

#[test]
fn plain_the_keys_topic_holds_no_escape() {
    assert!(!topic("keys", false).contains('\x1b'));
}

#[test]
fn a_topic_starts_with_its_heading_and_a_blank_line() {
    assert!(
        topic("config", false)
            .starts_with("config             ~/.config/harbour/config.toml, read at start\n\n")
    );
}

#[test]
fn the_config_topic_heads_its_columns() {
    assert!(
        topic("config", false)
            .contains("\n  setting              value                default     environment\n")
    );
}

#[test]
fn the_config_topic_lays_out_a_setting_in_its_columns() {
    assert!(topic("config", false).contains(
        "\n  tidy_after           <n>h, off            \"6h\"        HARBOUR_TIDY_AFTER\n"
    ));
}

#[test]
fn a_setting_with_notes_puts_them_below_its_columns() {
    assert!(topic("config", false).contains(
        "\n  editor_dir           root, exact, mirror  \"root\"\n                       where C-l opens the editor: see harbour help editor\n"
    ));
}

#[test]
fn an_entry_whose_note_is_too_long_wraps_it_under_its_notes() {
    assert!(topic("keys", false).contains(
        "\n  C-c              in the sidebar, quits as C-/ q does, asking while a session\n                   runs, and C-c again says yes when nothing is unsaved; in a\n                   pane, C-c goes to the program\n"
    ));
}

#[test]
fn every_setting_harbour_config_reports_has_an_entry() {
    assert_eq!(missing_settings(), Vec::<String>::new());
}

#[test]
fn the_log_entry_says_it_is_on_by_default() {
    assert!(
        topic("config", false)
            .contains("\n  log                  on, off, 0           on          HARBOUR_LOG\n")
    );
}

#[test]
fn the_log_entry_says_how_to_turn_it_off() {
    assert!(
        answer("HARBOUR_LOG", false)
            .unwrap()
            .contains("off or 0 turns it off")
    );
}

#[test]
fn every_action_has_an_entry_in_the_keys_topic() {
    assert_eq!(missing_actions(), Vec::<&str>::new());
}

#[test]
fn a_topic_name_ignores_case() {
    assert_eq!(answer("CONFIG", false), answer("config", false));
}

#[test]
fn a_word_prints_the_entries_that_mention_it_under_their_topics_heading() {
    let found = answer("tidy", false).unwrap();

    assert!(found.starts_with("config "));
    assert!(found.contains("\n  tidy_after "));
    assert!(found.contains("\nsessions "));
    assert!(!found.contains("\n  editor "));
    assert!(!found.contains("\nkeys "));
}

#[test]
fn a_word_found_in_a_topic_with_columns_keeps_their_heads() {
    let found = answer("tidy", false).unwrap();

    assert!(found.contains("\n  setting "));
}

#[test]
fn the_search_reads_an_entrys_notes() {
    assert!(answer("zoxide", false).unwrap().contains("\n  picker "));
}

#[test]
fn the_search_reads_an_entrys_columns() {
    assert!(
        answer("HARBOUR_SESSION_COMMAND", false)
            .unwrap()
            .contains("\n  session_command ")
    );
}

#[test]
fn a_search_finds_a_command_of_the_first_page_under_a_commands_heading() {
    let found = answer("demo", false).unwrap_or_default();

    assert!(found.starts_with("commands "));
    assert!(found.contains("\n  --demo "));
}

#[test]
fn every_command_the_first_page_names_is_found_by_its_own_word_or_is_a_topic() {
    assert_eq!(unsearchable_commands(), Vec::<String>::new());
}

#[test]
fn the_search_ignores_case() {
    assert_eq!(answer("TIDY", false), answer("tidy", false));
}

#[test]
fn a_word_that_matches_nothing_says_so_and_lists_the_topics() {
    assert_eq!(
        answer("frobnicate", false),
        Err(format!(
            "no help mentions frobnicate\n\n{}",
            topics_section()
        ))
    );
}

#[test]
fn a_word_that_matches_nothing_is_echoed_with_its_control_characters_escaped() {
    assert!(
        answer("acme\u{1b}[2J", false)
            .unwrap_err()
            .starts_with("no help mentions acme\\u{1b}[2J\n")
    );
}

#[test]
fn all_prints_every_topic_with_a_blank_line_between_them() {
    let every = TOPICS.map(|name| topic(name, false)).join("\n");

    assert_eq!(answer("all", false).unwrap(), every);
}

#[test]
fn no_line_of_the_first_page_is_wider_than_80_columns() {
    assert_eq!(wider_than_80(&first_page(false)), Vec::<String>::new());
}

#[test]
fn no_line_of_any_topic_is_wider_than_80_columns() {
    assert_eq!(
        wider_than_80(&answer("all", false).unwrap()),
        Vec::<String>::new()
    );
}

fn topic(name: &str, styled: bool) -> String {
    answer(name, styled).unwrap()
}

fn topics_section() -> &'static str {
    &FIRST_PAGE[FIRST_PAGE.find("topics ").unwrap()..]
}

fn wider_than_80(text: &str) -> Vec<String> {
    text.lines()
        .filter(|line| line.width() > 80)
        .map(String::from)
        .collect()
}

fn missing_settings() -> Vec<String> {
    let home = tempfile::tempdir().unwrap();
    let config = Config::read(|name| (name == "HOME").then(|| home.path().into())).unwrap();
    let topic = topic("config", false);
    config
        .report()
        .lines()
        .filter_map(|line| line.split_once(" = "))
        .map(|(name, _)| name.to_string())
        .filter(|name| !topic.contains(&format!("\n  {name} ")))
        .collect()
}

fn missing_actions() -> Vec<&'static str> {
    let topic = topic("keys", false);
    let names: Vec<Vec<&str>> = topic
        .lines()
        .filter(|line| line.starts_with("  ") && !line.starts_with("   "))
        .map(|line| {
            line.trim_start()
                .split("  ")
                .next()
                .unwrap()
                .split(' ')
                .collect()
        })
        .collect();
    ACTIONS
        .iter()
        .filter(|(_, _, key)| {
            !names
                .iter()
                .any(|words| words.contains(&key.to_string().as_str()))
        })
        .map(|(_, name, _)| *name)
        .collect()
}

fn unsearchable_commands() -> Vec<String> {
    let page = first_page(false);
    let commands = &page[page.find("usage:").unwrap()..page.find("inside harbour").unwrap()];
    commands
        .lines()
        .filter(|line| line.starts_with("  "))
        .map(|line| line.trim_start().split("  ").next().unwrap().to_string())
        .filter(|name| {
            let found = answer(name, false).unwrap_or_default();
            !found.contains(&format!("\n  {name} ")) && !found.starts_with(&format!("{name} "))
        })
        .collect()
}
