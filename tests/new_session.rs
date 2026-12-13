use std::path::Path;

use harbour::agent::Agent;
use harbour::new_session::{self, Checkout, Form};
use ratatui::style::{Color, Modifier};
use ratatui::text::{Line, Span};

#[test]
fn a_clean_checkout_reads_its_branch() {
    assert_eq!(
        new_session::checkout(true, "## main...origin/main\n", ""),
        Checkout::Clean("main".to_string())
    );
}

#[test]
fn a_checkout_with_any_line_after_the_branch_is_changed() {
    assert_eq!(
        new_session::checkout(true, "## fix-retry\n M src/lib.rs\n", ""),
        Checkout::Changed("fix-retry".to_string())
    );
}

#[test]
fn an_untracked_file_counts_as_changed() {
    assert_eq!(
        new_session::checkout(true, "## main\n?? notes.md\n", ""),
        Checkout::Changed("main".to_string())
    );
}

#[test]
fn a_repository_without_commits_reads_its_branch() {
    assert_eq!(
        new_session::checkout(true, "## No commits yet on main\n", ""),
        Checkout::Clean("main".to_string())
    );
}

#[test]
fn a_detached_head_reads_detached() {
    assert_eq!(
        new_session::checkout(true, "## HEAD (no branch)\n", ""),
        Checkout::Clean("detached".to_string())
    );
}

#[test]
fn git_saying_it_is_not_a_repository_means_not_a_repository() {
    assert_eq!(
        new_session::checkout(
            false,
            "",
            "fatal: not a git repository (or any of the parent directories): .git\n"
        ),
        Checkout::NotRepository
    );
}

#[test]
fn git_failing_for_another_reason_is_unreadable() {
    assert_eq!(
        new_session::checkout(
            false,
            "",
            "fatal: detected dubious ownership in repository\n"
        ),
        Checkout::Unreadable
    );
}

#[test]
fn an_answer_without_a_branch_line_is_unreadable() {
    assert_eq!(new_session::checkout(true, "", ""), Checkout::Unreadable);
}

#[test]
fn a_directory_under_home_starts_with_a_tilde() {
    assert_eq!(
        new_session::label(
            Path::new("/home/acme/projects/api"),
            Some(Path::new("/home/acme"))
        ),
        "~/projects/api"
    );
}

#[test]
fn home_itself_is_a_tilde() {
    assert_eq!(
        new_session::label(Path::new("/home/acme"), Some(Path::new("/home/acme"))),
        "~"
    );
}

#[test]
fn a_directory_outside_home_stays_whole() {
    assert_eq!(
        new_session::label(Path::new("/srv/acme"), Some(Path::new("/home/acme"))),
        "/srv/acme"
    );
}

#[test]
fn the_focused_directory_row_has_the_bar_the_label_the_path_and_the_pick_hint() {
    let lines = drawn(&form(Some("~/projects/acme"), &clean(), false), 60);

    assert_eq!(
        lines[1],
        "  ▌ directory   ▸ ~/projects/acme                 l pick ›  "
    );
}

#[test]
fn the_unfocused_directory_row_has_its_label_but_neither_bar_nor_hint() {
    let lines = drawn(&form(Some("~/projects/acme"), &clean(), true), 60);

    assert_eq!(lines[1], "    directory   ▸ ~/projects/acme");
}

#[test]
fn the_checkout_line_sits_under_the_path_with_the_bar() {
    let lines = drawn(&form(Some("~/acme"), &clean(), false), 60);

    assert_eq!(lines[2], "  ▌               main · clean");
}

#[test]
fn the_unfocused_checkout_line_has_no_bar() {
    let lines = drawn(&form(Some("~/acme"), &clean(), true), 60);

    assert_eq!(lines[2], "                  main · clean");
}

#[test]
fn a_changed_checkout_says_changed() {
    let changed = Checkout::Changed("fix-retry".to_string());

    let lines = drawn(&form(Some("~/acme"), &changed, false), 60);

    assert_eq!(lines[2], "  ▌               fix-retry · changed");
}

#[test]
fn an_unknown_checkout_is_an_ellipsis() {
    let lines = drawn(&form(Some("~/acme"), &Checkout::Unknown, false), 60);

    assert_eq!(lines[2], "  ▌               …");
}

#[test]
fn a_directory_outside_a_repository_says_so() {
    let lines = drawn(&form(Some("/tmp"), &Checkout::NotRepository, false), 60);

    assert_eq!(lines[2], "  ▌               not a git repository");
}

#[test]
fn an_unreadable_checkout_leaves_its_line_empty() {
    let lines = drawn(&form(Some("/tmp"), &Checkout::Unreadable, false), 60);

    assert_eq!(lines[2], "");
}

#[test]
fn without_a_directory_the_row_asks_to_pick_one_after_its_label() {
    let lines = drawn(&form(None, &Checkout::Unknown, false), 60);

    assert_eq!(lines[1], "  ▌ directory   ▸ l pick a directory");
    assert_eq!(lines[2], "");
}

#[test]
fn the_unfocused_agent_row_has_its_label_and_a_radio_mark_on_each_agent() {
    let lines = drawn(&form(Some("~/acme"), &clean(), false), 60);

    assert_eq!(lines[4], "    agent       ● ✻ claude   ○ >_ codex ");
}

#[test]
fn the_radio_mark_moves_to_the_second_agent() {
    let checkout = clean();
    let mut chosen = form(Some("~/acme"), &checkout, false);
    chosen.chosen = 1;

    let lines = drawn(&chosen, 60);

    assert_eq!(lines[4], "    agent       ○ ✻ claude   ● >_ codex ");
}

#[test]
fn the_focused_agent_row_has_the_bar_and_its_hint() {
    let lines = drawn(&form(Some("~/acme"), &clean(), true), 60);

    assert_eq!(
        lines[4],
        "  ▌ agent       ● ✻ claude   ○ >_ codex         h l switch  "
    );
}

#[test]
fn while_the_agent_row_has_focus_the_chosen_agent_is_a_reverse_video_chip() {
    let checkout = clean();
    let mut chosen = form(Some("~/acme"), &checkout, true);
    chosen.chosen = 1;

    let rendered = new_session::lines(&chosen, 60, Color::Cyan);

    assert!(
        rendered[4]
            .spans
            .iter()
            .any(|span| span.content == " ● >_ codex "
                && span.style.add_modifier.contains(Modifier::REVERSED))
    );
    assert!(
        !rendered[4]
            .spans
            .iter()
            .any(|span| span.content.contains("claude")
                && span.style.add_modifier.contains(Modifier::REVERSED))
    );
}

#[test]
fn while_the_directory_row_has_focus_no_agent_is_reverse_video() {
    let rendered = new_session::lines(&form(Some("~/acme"), &clean(), false), 60, Color::Cyan);

    assert!(
        !rendered[4]
            .spans
            .iter()
            .any(|span| span.style.add_modifier.contains(Modifier::REVERSED))
    );
}

#[test]
fn the_unfocused_directory_row_is_dimmed_whole() {
    let rendered = new_session::lines(&form(Some("~/acme"), &clean(), true), 60, Color::Cyan);

    assert!(rendered[1].spans.iter().all(is_dim));
    assert!(rendered[2].spans.iter().all(is_dim));
}

#[test]
fn the_unfocused_agent_row_is_dimmed_whole() {
    let rendered = new_session::lines(&form(Some("~/acme"), &clean(), false), 60, Color::Cyan);

    assert!(rendered[4].spans.iter().all(is_dim));
}

#[test]
fn the_focused_row_is_bright_but_for_its_hint() {
    let rendered = new_session::lines(&form(Some("~/acme"), &clean(), false), 60, Color::Cyan);

    assert!(
        rendered[1]
            .spans
            .iter()
            .any(|span| span.content == "~/acme" && !is_dim(span))
    );
    assert!(
        rendered[1]
            .spans
            .iter()
            .any(|span| span.content == "l pick ›" && is_dim(span))
    );
    assert!(
        rendered[2]
            .spans
            .iter()
            .any(|span| span.content.contains("main · clean") && !is_dim(span))
    );
}

#[test]
fn only_the_focused_row_carries_the_bar_in_the_accent() {
    let rendered = new_session::lines(&form(Some("~/acme"), &clean(), true), 40, Color::Red);
    let lines = drawn(&form(Some("~/acme"), &clean(), true), 40);

    assert!(!lines[1].contains('▌'));
    assert!(!lines[2].contains('▌'));
    assert!(lines[4].starts_with("  ▌ agent"));
    assert!(
        rendered[4]
            .spans
            .iter()
            .any(|span| span.content == "▌" && span.style.fg == Some(Color::Red))
    );
}

#[test]
fn the_bar_shows_on_each_line_of_the_focused_directory_row() {
    let rendered = new_session::lines(&form(Some("~/acme"), &clean(), false), 60, Color::Red);
    let lines = drawn(&form(Some("~/acme"), &clean(), false), 60);

    assert!(lines[1].starts_with("  ▌ directory"));
    assert!(lines[2].starts_with("  ▌ "));
    assert!(!lines[4].contains('▌'));
    assert!(
        rendered[2]
            .spans
            .iter()
            .any(|span| span.content == "▌" && span.style.fg == Some(Color::Red))
    );
}

#[test]
fn the_rows_around_the_two_are_blank_and_there_are_eight() {
    let lines = drawn(&form(Some("~/acme"), &clean(), false), 60);

    assert_eq!(lines.len(), 8);
    assert_eq!(lines[0], "");
    assert_eq!(lines[3], "");
    assert_eq!(lines[5], "");
    assert_eq!(lines[6], "");
    assert_eq!(lines[7], "");
}

#[test]
fn a_long_path_loses_its_start_and_keeps_the_hint() {
    let lines = drawn(
        &form(
            Some("~/projects/acme/services/billing-api"),
            &clean(),
            false,
        ),
        52,
    );

    assert_eq!(
        lines[1],
        "  ▌ directory   ▸ …/services/billing-api  l pick ›  "
    );
}

#[test]
fn a_narrow_row_drops_the_hint_before_the_path() {
    let lines = drawn(&form(Some("~/projects/acme"), &clean(), false), 40);

    assert_eq!(lines[1], "  ▌ directory   ▸ ~/projects/acme");
}

#[test]
fn a_cjk_path_is_cut_at_a_whole_character() {
    let lines = drawn(&form(Some("~/東京/会議の準備/資料"), &clean(), false), 40);

    assert_eq!(lines[1], "  ▌ directory   ▸ …京/会議の準備/資料");
}

#[test]
fn the_agent_hint_goes_when_the_agents_leave_no_room() {
    let lines = drawn(&form(Some("~/acme"), &clean(), true), 50);

    assert_eq!(lines[4], "  ▌ agent       ● ✻ claude   ○ >_ codex ");
}

#[test]
fn a_window_too_narrow_for_the_labels_drops_them_from_both_rows() {
    let checkout = clean();
    let mut chosen = form(Some("~/acme"), &checkout, false);
    chosen.chosen = 1;

    let lines = drawn(&chosen, 28);

    assert_eq!(lines[1], "  ▌ ▸ ~/acme");
    assert_eq!(lines[2], "  ▌   main · clean");
    assert_eq!(lines[4], "    ○ ✻ claude   ● >_ codex ");
}

#[test]
fn a_window_too_narrow_for_every_agent_shows_the_chosen_one() {
    let checkout = clean();
    let mut chosen = form(Some("~/acme"), &checkout, true);
    chosen.chosen = 1;

    let lines = drawn(&chosen, 20);

    assert_eq!(lines[4], "  ▌ ● >_ codex ");
}

#[test]
fn with_icons_the_glyphs_given_show() {
    let glyphs = [(Agent::ClaudeCode, "C"), (Agent::Codex, "X")];
    let iconed = Form {
        directory: Some("~/acme"),
        checkout: &Checkout::Unknown,
        agents: &glyphs,
        chosen: 0,
        on_agents: false,
        folder: "F",
    };

    let lines = drawn(&iconed, 60);

    assert!(lines[1].starts_with("  ▌ directory   F ~/acme"));
    assert_eq!(lines[4], "    agent       ● C claude   ○ X codex ");
}

#[test]
fn without_icons_each_agent_and_the_folder_have_their_own_mark() {
    assert_eq!(new_session::glyph(Agent::ClaudeCode, None), "✻");
    assert_eq!(new_session::glyph(Agent::Codex, None), ">_");
    assert_eq!(new_session::glyph(Agent::Codex, Some("X")), "X");
    assert_eq!(new_session::folder(false), "▸");
    assert_eq!(new_session::folder(true), "\u{F024B}");
}

#[test]
fn with_nerd_fonts_the_title_has_the_tab_plus_glyph() {
    assert_eq!(new_session::title(true), " \u{F075C} new session ");
}

#[test]
fn without_nerd_fonts_the_title_keeps_its_star() {
    assert_eq!(new_session::title(false), " ✦ new session ");
}

#[test]
fn the_title_and_the_footer() {
    assert_eq!(new_session::TITLE, " ✦ new session ");
    assert_eq!(new_session::FOOTER, " j k move · ⏎ start · Esc cancel ");
}

const PLAIN: [(Agent, &str); 2] = [(Agent::ClaudeCode, "✻"), (Agent::Codex, ">_")];

fn form<'a>(directory: Option<&'a str>, checkout: &'a Checkout, on_agents: bool) -> Form<'a> {
    Form {
        directory,
        checkout,
        agents: &PLAIN,
        chosen: 0,
        on_agents,
        folder: "▸",
    }
}

fn clean() -> Checkout {
    Checkout::Clean("main".to_string())
}

fn drawn(form: &Form, width: usize) -> Vec<String> {
    new_session::lines(form, width, Color::Cyan)
        .iter()
        .map(text)
        .collect()
}

fn is_dim(span: &Span) -> bool {
    span.style.add_modifier.contains(Modifier::DIM)
}

fn text(line: &Line) -> String {
    line.spans
        .iter()
        .map(|span| span.content.as_ref())
        .collect()
}
