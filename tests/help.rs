use harbour::help::{
    KEYS, Row, TITLE, footer, found, groups, lines, matching, prefix_title, search_footer, upgrade,
    width,
};
use harbour::keymap::{Action, Keymap};
use harbour::state;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Line;
use unicode_width::UnicodeWidthStr;

const ACCENT: Color = Color::Magenta;
const TWO_COLUMNS: usize = 79;
const ONE_COLUMN: usize = 78;

#[test]
fn the_default_bindings_draw_the_groups_of_keys() {
    let groups = groups(&Keymap::default());

    assert_eq!(groups.len(), KEYS.len());
    assert_eq!(groups[0].0, KEYS[0].0);
    assert_eq!(groups[1].0, KEYS[1].0);
    assert_eq!(groups[2].0, KEYS[2].0);
    assert_eq!(groups[3].0, KEYS[3].0);
    assert_eq!(groups[4].0, KEYS[4].0);
    assert_eq!(groups[0].1.len(), KEYS[0].1.len());
    assert_eq!(groups[1].1.len(), KEYS[1].1.len());
    assert_eq!(groups[2].1.len(), KEYS[2].1.len());
    assert_eq!(groups[3].1.len(), KEYS[3].1.len());
    assert_eq!(groups[4].1.len(), KEYS[4].1.len() - 1);
}

#[test]
fn the_default_bindings_draw_the_rows_of_keys() {
    let groups = groups(&Keymap::default());

    assert_eq!(written(&groups, 0, 0), default(0, 0));
    assert_eq!(written(&groups, 0, 1), default(0, 1));
    assert_eq!(written(&groups, 0, 2), default(0, 2));
    assert_eq!(written(&groups, 0, 3), default(0, 3));
    assert_eq!(written(&groups, 0, 4), default(0, 4));
    assert_eq!(written(&groups, 1, 0), default(1, 0));
    assert_eq!(written(&groups, 1, 1), default(1, 1));
    assert_eq!(written(&groups, 1, 2), default(1, 2));
    assert_eq!(written(&groups, 1, 3), default(1, 3));
    assert_eq!(written(&groups, 1, 4), default(1, 4));
    assert_eq!(written(&groups, 1, 5), default(1, 5));
    assert_eq!(written(&groups, 2, 0), default(2, 0));
    assert_eq!(written(&groups, 2, 1), default(2, 1));
    assert_eq!(written(&groups, 2, 2), default(2, 2));
    assert_eq!(written(&groups, 2, 3), default(2, 3));
    assert_eq!(written(&groups, 3, 0), default(3, 0));
    assert_eq!(written(&groups, 3, 1), default(3, 1));
    assert_eq!(written(&groups, 3, 2), default(3, 2));
    assert_eq!(written(&groups, 4, 0), default(4, 0));
    assert_eq!(written(&groups, 4, 1), default(4, 1));
    assert_eq!(written(&groups, 4, 2), default(4, 2));
    assert_eq!(written(&groups, 4, 3), default(4, 3));
}

#[test]
fn the_groups_are_sessions_move_layout_find_and_other() {
    assert_eq!(KEYS[0].0, "SESSIONS");
    assert_eq!(KEYS[1].0, "MOVE");
    assert_eq!(KEYS[2].0, "LAYOUT");
    assert_eq!(KEYS[3].0, "FIND & EDIT");
    assert_eq!(KEYS[4].0, "OTHER");
}

#[test]
fn the_session_keys_take_a_row_each() {
    assert_eq!(keys(0, 0), ("n", "start: directory and agent"));
    assert_eq!(keys(0, 1), ("x", "end, or forget if ended"));
    assert_eq!(keys(0, 2), ("X", "end and forget"));
    assert_eq!(keys(0, 3), ("C-/ 1‥9", "jump to card (9 = last)"));
    assert_eq!(keys(0, 4), ("C-/ C-/", "previous session"));
    assert_eq!(keys(0, 5), ("C-/ m", "every session as a tile"));
}

#[test]
fn the_move_keys_pair_what_reads_as_one_action() {
    assert_eq!(keys(1, 0), ("j k", "select down / up"));
    assert_eq!(keys(1, 1), ("J K", "move card down / up"));
    assert_eq!(keys(1, 2), ("⏎  C-l", "focus or resume"));
    assert_eq!(keys(1, 3), ("C-l", "editor, from Claude Code"));
    assert_eq!(keys(1, 4), ("C-h", "back to sidebar / Claude Code"));
    assert_eq!(keys(1, 5), ("C-/ h l", "sidebar / pane"));
}

#[test]
fn the_layout_keys_name_zoom_side_swap_and_width() {
    assert_eq!(keys(2, 0), ("C-/ z", "zoom to full screen / back"));
    assert_eq!(keys(2, 1), ("C-/ \\", "side by side (120+ cols)"));
    assert_eq!(keys(2, 2), ("C-/ { }", "swap the halves"));
    assert_eq!(keys(2, 3), ("C-/ - =", "sidebar narrower / wider"));
}

#[test]
fn the_find_and_edit_keys_name_find_rename_and_editor() {
    assert_eq!(keys(3, 0), ("C-/ s", "find a session by name"));
    assert_eq!(keys(3, 1), ("C-/ r", "rename the card"));
    assert_eq!(keys(3, 2), ("C-/ e", "next editor (one per dir)"));
}

#[test]
fn the_other_keys_name_usage_changelog_send_and_quit() {
    assert_eq!(keys(4, 0), ("C-/ u", "Claude Code usage"));
    assert_eq!(keys(4, 1), ("C-/ c", "changelog"));
    assert_eq!(keys(4, 2), ("C-/ p", "send C-/ to the program"));
    assert_eq!(keys(4, 3), ("C-/ q", "quit (asks if busy)"));
    assert_eq!(keys(4, 4), ("C-/ ?", "this help"));
}

#[test]
fn the_help_key_has_no_row_in_the_box_since_its_footer_names_it() {
    let groups = groups(&Keymap::default());

    assert_eq!(groups[4].1.len(), 4);
    assert_eq!(groups[4].1[3].what, "quit (asks if busy)");
}

#[test]
fn a_key_after_the_prefix_is_written_without_it() {
    let groups = groups(&Keymap::default());

    assert_eq!(groups[2].1[0].keys, "z");
    assert!(groups[2].1[0].prefixed);
}

#[test]
fn a_key_pressed_alone_is_not_marked_as_after_the_prefix() {
    let groups = groups(&Keymap::default());

    assert_eq!(groups[0].1[0].keys, "n");
    assert!(!groups[0].1[0].prefixed);
}

#[test]
fn the_row_of_an_unbound_key_is_left_out() {
    let groups = groups(&Keymap::default().bind(Action::Zoom, None));

    assert_eq!(groups[2].1.len(), 3);
    assert_eq!(groups[2].1[0].what, "side by side (120+ cols)");
}

#[test]
fn a_rebound_key_shows_its_new_key() {
    let groups = groups(&Keymap::default().bind(Action::End, Some('d')));

    assert_eq!(groups[0].1[1].keys, "d");
    assert_eq!(groups[0].1[1].what, "end, or forget if ended");
}

#[test]
fn a_group_with_every_key_unbound_drops_its_heading() {
    let groups = groups(
        &Keymap::default()
            .bind(Action::Find, None)
            .bind(Action::Rename, None)
            .bind(Action::Editor, None),
    );

    assert_eq!(groups.len(), 4);
    assert_eq!(groups[3].0, "OTHER");
}

#[test]
fn a_pair_with_its_first_key_unbound_shows_the_second_alone() {
    let groups = groups(&Keymap::default().bind(Action::Sidebar, None));

    assert_eq!(groups[1].1[5].keys, "l");
    assert_eq!(groups[1].1[5].what, "focus the pane");
}

#[test]
fn a_pair_with_its_second_key_unbound_shows_the_first_alone() {
    let groups = groups(&Keymap::default().bind(Action::Wider, None));

    assert_eq!(groups[2].1[3].keys, "-");
    assert_eq!(groups[2].1[3].what, "sidebar narrower");
}

#[test]
fn a_pair_with_both_keys_unbound_is_left_out() {
    let groups = groups(
        &Keymap::default()
            .bind(Action::SwapLeft, None)
            .bind(Action::SwapRight, None),
    );

    assert_eq!(groups[2].1.len(), 3);
    assert_eq!(groups[2].1[2].what, "sidebar narrower / wider");
}

#[test]
fn a_pair_of_rebound_keys_stays_on_one_row() {
    let groups = groups(
        &Keymap::default()
            .bind(Action::Narrower, Some('['))
            .bind(Action::Wider, Some(']')),
    );

    assert_eq!(groups[2].1[3].keys, "[ ]");
    assert_eq!(groups[2].1[3].what, "sidebar narrower / wider");
}

#[test]
fn a_configured_prefix_names_the_previous_session_row() {
    let groups = groups(&Keymap::default().with_prefix(']'));

    assert_eq!(groups[0].1[4].keys, "C-]");
    assert!(groups[0].1[4].prefixed);
}

#[test]
fn a_configured_prefix_names_the_send_row() {
    let groups = groups(&Keymap::default().with_prefix(']'));

    assert_eq!(groups[4].1[2].what, "send C-] to the program");
}

#[test]
fn the_space_prefix_is_written_by_its_symbol() {
    let groups = groups(&Keymap::default().with_prefix(' '));

    assert_eq!(groups[0].1[4].keys, "C-\u{2423}");
    assert_eq!(groups[4].1[2].what, "send C-\u{2423} to the program");
}

#[test]
fn without_send_prefix_the_other_group_has_no_send_row() {
    let groups = groups(&Keymap::default().bind(Action::SendPrefix, None));

    assert_eq!(groups[4].1.len(), 3);
    assert_eq!(groups[4].1[2].what, "quit (asks if busy)");
}

#[test]
fn two_columns_put_sessions_beside_layout() {
    let lines = texts(&lines(&Keymap::default(), ACCENT, TWO_COLUMNS));

    assert_eq!(lines[0], format!("  SESSIONS{}LAYOUT", " ".repeat(32)));
}

#[test]
fn two_columns_put_a_key_of_each_side_on_one_line() {
    let lines = texts(&lines(&Keymap::default(), ACCENT, TWO_COLUMNS));

    assert_eq!(
        lines[1],
        format!(
            "  n      start: directory and agent{}z      zoom to full screen / back",
            " ".repeat(7)
        )
    );
}

#[test]
fn two_columns_stack_each_sides_groups_without_aligning_their_headings() {
    let lines = texts(&lines(&Keymap::default(), ACCENT, TWO_COLUMNS));

    assert_eq!(
        lines[11],
        format!("  ⏎  C-l focus or resume{}OTHER", " ".repeat(18))
    );
}

#[test]
fn two_columns_leave_no_trailing_space_where_the_right_side_is_blank() {
    let lines = texts(&lines(&Keymap::default(), ACCENT, TWO_COLUMNS));

    assert_eq!(lines[5], "  C-/    previous session");
}

#[test]
fn two_columns_end_with_a_blank_line_and_the_legend() {
    let lines = lines(&Keymap::default(), ACCENT, TWO_COLUMNS);
    let texts = texts(&lines);

    assert_eq!(texts.len(), 18);
    assert_eq!(texts[16], "");
    assert_eq!(texts[17], format!("  {}", text(&state::legend())));
}

#[test]
fn two_columns_are_drawn_whenever_their_box_fits_the_room() {
    let lines = lines(&Keymap::default(), ACCENT, TWO_COLUMNS);

    assert_eq!(width(&lines), TWO_COLUMNS);
    assert!(text(&lines[0]).ends_with("LAYOUT"));
}

#[test]
fn one_column_is_drawn_when_the_two_columns_do_not_fit() {
    let lines = texts(&lines(&Keymap::default(), ACCENT, ONE_COLUMN));

    assert_eq!(lines[0], "  SESSIONS");
}

#[test]
fn the_box_is_as_wide_as_its_widest_line_with_a_margin_and_borders() {
    let lines = lines(&Keymap::default(), ACCENT, ONE_COLUMN);

    assert_eq!(width(&lines), 74);
}

#[test]
fn one_column_stacks_every_group_in_order() {
    let lines = texts(&lines(&Keymap::default(), ACCENT, ONE_COLUMN));

    assert_eq!(lines.len(), 34);
    assert_eq!(lines[0], "  SESSIONS");
    assert_eq!(lines[1], "  n      start: directory and agent");
    assert_eq!(lines[7], "");
    assert_eq!(lines[8], "  MOVE");
    assert_eq!(lines[16], "  LAYOUT");
    assert_eq!(lines[22], "  FIND & EDIT");
    assert_eq!(lines[27], "  OTHER");
    assert_eq!(lines[31], "  q      quit (asks if busy)");
}

#[test]
fn a_key_after_the_prefix_is_bold_in_the_accent() {
    let lines = lines(&Keymap::default(), ACCENT, ONE_COLUMN);

    assert_eq!(
        styled(&lines[17], "z"),
        Style::default().fg(ACCENT).add_modifier(Modifier::BOLD)
    );
}

#[test]
fn a_key_pressed_alone_is_plain_bold() {
    let lines = lines(&Keymap::default(), ACCENT, ONE_COLUMN);

    assert_eq!(
        styled(&lines[9], "j k"),
        Style::default().add_modifier(Modifier::BOLD)
    );
}

#[test]
fn what_a_key_does_is_dim() {
    let lines = lines(&Keymap::default(), ACCENT, ONE_COLUMN);

    assert_eq!(
        styled(&lines[1], "start: directory and agent"),
        Style::default().add_modifier(Modifier::DIM)
    );
}

#[test]
fn a_heading_is_bold() {
    let lines = lines(&Keymap::default(), ACCENT, ONE_COLUMN);

    assert_eq!(
        styled(&lines[0], "SESSIONS"),
        Style::default().add_modifier(Modifier::BOLD)
    );
}

#[test]
fn a_wide_key_keeps_the_column_of_what_it_does() {
    let lines = texts(&lines(
        &Keymap::default().bind(Action::Zoom, Some('\u{30ba}')),
        ACCENT,
        ONE_COLUMN,
    ));

    assert_eq!(
        column_of(&lines, "zoom to full screen"),
        column_of(&lines, "find a session by name")
    );
}

#[test]
fn the_space_prefix_keeps_the_column_of_what_its_row_does() {
    let lines = texts(&lines(
        &Keymap::default().with_prefix(' '),
        ACCENT,
        ONE_COLUMN,
    ));

    assert_eq!(
        column_of(&lines, "previous session"),
        column_of(&lines, "start: directory and agent")
    );
}

#[test]
fn the_box_is_titled_harbour_help() {
    assert_eq!(TITLE, " harbour help ");
}

#[test]
fn two_columns_fit_an_80_column_screen() {
    let lines = lines(&Keymap::default(), ACCENT, 80);

    assert!(width(&lines) <= 80);
    assert!(text(&lines[0]).ends_with("LAYOUT"));
}

#[test]
fn the_title_names_the_prefix() {
    assert_eq!(
        text(&prefix_title(&Keymap::default(), ACCENT)),
        " C-/ is the prefix "
    );
}

#[test]
fn the_title_draws_the_prefix_in_the_accent() {
    assert_eq!(
        styled(&prefix_title(&Keymap::default(), ACCENT), "C-/"),
        Style::default().fg(ACCENT).add_modifier(Modifier::BOLD)
    );
}

#[test]
fn the_title_names_the_space_prefix_by_its_symbol() {
    assert_eq!(
        text(&prefix_title(&Keymap::default().with_prefix(' '), ACCENT)),
        " C-\u{2423} is the prefix "
    );
}

#[test]
fn the_footer_names_the_help_key_and_esc() {
    assert_eq!(text(&footer(&Keymap::default())), " ? or Esc to close ");
}

#[test]
fn the_footer_names_a_rebound_help_key() {
    assert_eq!(
        text(&footer(&Keymap::default().bind(Action::Help, Some('H')))),
        " H or Esc to close "
    );
}

#[test]
fn the_footer_without_a_help_key_names_esc_alone() {
    assert_eq!(
        text(&footer(&Keymap::default().bind(Action::Help, None))),
        " Esc to close "
    );
}

#[test]
fn a_word_finds_the_row_whose_description_holds_it() {
    let groups = matching(&Keymap::default(), "zoom");

    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].0, "LAYOUT");
    assert_eq!(groups[0].1.len(), 1);
    assert_eq!(groups[0].1[0].what, "zoom to full screen / back");
}

#[test]
fn each_word_of_the_query_is_matched_separately() {
    let groups = matching(&Keymap::default(), "side swap");
    let layout = &groups
        .iter()
        .find(|(title, _)| *title == "LAYOUT")
        .unwrap()
        .1;

    assert!(
        layout
            .iter()
            .any(|row| row.what == "side by side (120+ cols)")
    );
    assert!(layout.iter().any(|row| row.what == "swap the halves"));
}

#[test]
fn a_row_holding_no_word_of_the_query_is_left_out() {
    let groups = matching(&Keymap::default(), "side swap");
    let layout = &groups
        .iter()
        .find(|(title, _)| *title == "LAYOUT")
        .unwrap()
        .1;

    assert!(
        !layout
            .iter()
            .any(|row| row.what == "zoom to full screen / back")
    );
}

#[test]
fn the_query_ignores_case() {
    let groups = matching(&Keymap::default(), "ZOOM");

    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].1.len(), 1);
    assert_eq!(groups[0].1[0].what, "zoom to full screen / back");
}

#[test]
fn a_key_finds_its_row() {
    let keymap = Keymap::default().bind(Action::Zoom, Some('\u{30ba}'));

    let groups = matching(&keymap, "\u{30ba}");

    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].1.len(), 1);
    assert_eq!(groups[0].1[0].what, "zoom to full screen / back");
}

#[test]
fn a_query_of_spaces_alone_keeps_every_group() {
    let groups = matching(&Keymap::default(), "  ");

    assert_eq!(groups.len(), KEYS.len());
}

#[test]
fn the_rows_found_are_laid_out_without_the_legend() {
    let lines = texts(&found(&Keymap::default(), ACCENT, TWO_COLUMNS, "zoom"));

    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0], "  LAYOUT");
    assert_eq!(lines[1], "  z      zoom to full screen / back");
}

#[test]
fn a_query_that_matches_nothing_says_so() {
    let lines = texts(&found(&Keymap::default(), ACCENT, TWO_COLUMNS, "qqq"));

    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0], "  no action matches \"qqq\"");
}

#[test]
fn the_search_footer_shows_the_query_and_what_esc_does() {
    assert_eq!(
        text(&search_footer("zoom", TWO_COLUMNS)),
        " / zoom\u{258f}  Esc clear \u{b7} Esc close "
    );
}

#[test]
fn a_long_query_that_matches_nothing_keeps_within_the_room() {
    let lines = found(&Keymap::default(), ACCENT, 40, &"q".repeat(60));

    assert!(width(&lines) <= 40);
}

#[test]
fn the_search_footer_keeps_the_end_of_a_query_too_long_for_the_room() {
    let footer = text(&search_footer("abcdefghijklmnop", 12));

    assert!(footer.width() <= 12, "{footer}");
    assert!(footer.contains("nop\u{258f}"), "{footer}");
    assert!(!footer.contains("abc"), "{footer}");
}

#[test]
fn the_search_footer_drops_what_esc_does_before_cutting_the_query() {
    assert_eq!(text(&search_footer("zoom", 12)), " / zoom\u{258f} ");
}

#[test]
fn the_search_footer_draws_no_control_or_bidi_mark_of_the_query() {
    let footer = text(&search_footer("a\u{202e}b\u{85}c", TWO_COLUMNS));

    assert!(footer.contains("abc\u{258f}"), "{footer:?}");
}

#[test]
fn the_upgrade_line_says_which_release_is_out_and_how_to_get_it() {
    let lines = upgrade("0.41.2", "0.42.0", ACCENT, TWO_COLUMNS);

    assert_eq!(
        text(&lines[1]),
        "  harbour v0.41.2 \u{b7} v0.42.0 available: brew upgrade harbour"
    );
}

#[test]
fn the_upgrade_line_follows_a_blank_line() {
    let lines = upgrade("0.41.2", "0.42.0", ACCENT, TWO_COLUMNS);

    assert_eq!(lines.len(), 2);
    assert_eq!(text(&lines[0]), "");
}

#[test]
fn the_upgrade_line_names_a_dev_build_as_the_sidebar_does() {
    let lines = upgrade("0.0.0", "0.1.0", ACCENT, TWO_COLUMNS);

    assert_eq!(
        text(&lines[1]),
        "  harbour dev \u{b7} v0.1.0 available: brew upgrade harbour"
    );
}

#[test]
fn the_upgrade_line_is_in_the_accent() {
    let lines = upgrade("0.41.2", "0.42.0", ACCENT, TWO_COLUMNS);

    assert_eq!(lines[1].style.fg, Some(ACCENT));
}

#[test]
fn a_narrow_help_cuts_the_upgrade_line() {
    let lines = upgrade("0.41.2", "0.42.0", ACCENT, 30);

    assert_eq!(
        text(&lines[1]),
        "  harbour v0.41.2 \u{b7} v0.42.0 a\u{2026}"
    );
}

fn keys(group: usize, row: usize) -> (&'static str, &'static str) {
    let (_, keys, what) = &KEYS[group].1[row];
    (*keys, *what)
}

fn default(group: usize, row: usize) -> (String, String) {
    let (keys, what) = keys(group, row);
    (keys.to_string(), what.to_string())
}

fn written(groups: &[(&str, Vec<Row>)], group: usize, row: usize) -> (String, String) {
    let row = &groups[group].1[row];
    let keys = if row.prefixed {
        format!("C-/ {}", row.keys)
    } else {
        row.keys.clone()
    };
    (keys, row.what.clone())
}

fn text(line: &Line) -> String {
    line.spans
        .iter()
        .map(|span| span.content.as_ref())
        .collect()
}

fn texts(lines: &[Line]) -> Vec<String> {
    lines.iter().map(text).collect()
}

fn styled(line: &Line, content: &str) -> Style {
    line.spans
        .iter()
        .find(|span| span.content == content)
        .map(|span| span.style)
        .unwrap_or_default()
}

fn column_of(lines: &[String], text: &str) -> usize {
    let line = lines.iter().find(|line| line.contains(text)).unwrap();
    line[..line.find(text).unwrap()].width()
}
