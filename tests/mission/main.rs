use harbour::card::Ended;
use harbour::facts::Colors;
use harbour::icons::{self, BRANCH, REPOSITORY};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use harbour::keymap::{Action, Keymap};
use harbour::mission::{
    Move, border, footer, grid, label, note, order, sidebar_mark, step, strip, tiles, title,
    zoom_areas, zoom_footer,
};
use harbour::state::{Counts, State};
use harbour::zoom::Headline;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::BorderType;

mod input_box;

#[test]
fn one_or_two_sessions_sit_side_by_side() {
    assert_eq!(grid(1), (1, 1));
    assert_eq!(grid(2), (2, 1));
}

#[test]
fn three_or_four_sessions_make_two_by_two() {
    assert_eq!(grid(3), (2, 2));
    assert_eq!(grid(4), (2, 2));
}

#[test]
fn five_or_six_sessions_make_three_by_two() {
    assert_eq!(grid(5), (3, 2));
    assert_eq!(grid(6), (3, 2));
}

#[test]
fn seven_to_nine_sessions_make_three_by_three() {
    assert_eq!(grid(7), (3, 3));
    assert_eq!(grid(9), (3, 3));
}

#[test]
fn more_than_nine_sessions_keep_three_by_three() {
    assert_eq!(grid(12), (3, 3));
}

#[test]
fn tiles_fill_rows_left_to_right() {
    let shown = tiles(Rect::new(0, 1, 160, 30), 3);

    assert_eq!(shown.len(), 3);
    assert_eq!(shown[0], Rect::new(0, 1, 80, 15));
    assert_eq!(shown[1], Rect::new(80, 1, 80, 15));
    assert_eq!(shown[2], Rect::new(0, 16, 80, 15));
}

#[test]
fn the_last_column_and_row_take_the_cells_left_over() {
    let shown = tiles(Rect::new(0, 1, 20, 8), 9);

    assert_eq!(shown[0], Rect::new(0, 1, 6, 2));
    assert_eq!(shown[2], Rect::new(12, 1, 8, 2));
    assert_eq!(shown[8], Rect::new(12, 5, 8, 4));
}

#[test]
fn only_the_first_nine_sessions_get_a_tile() {
    assert_eq!(tiles(Rect::new(0, 0, 90, 30), 12).len(), 9);
}

#[test]
fn a_wide_label_holds_the_number_the_dot_and_the_title() {
    assert_eq!(
        text(&plain(1, &titled(State::Working, "api-fix"), 44)),
        " 1 ● api-fix "
    );
}

#[test]
fn the_dot_takes_its_states_colour() {
    let shown = plain(2, &titled(State::Blocked, "billing"), 44);

    assert_eq!(span(&shown, "◉").style, State::Blocked.style());
}

#[test]
fn a_long_title_is_cut_to_the_room() {
    assert_eq!(
        text(&plain(
            2,
            &titled(State::Working, "Fix the flaky retry test"),
            12
        )),
        " 2 ● Fix t… "
    );
}

#[test]
fn a_cjk_title_is_cut_between_wide_characters() {
    assert_eq!(
        text(&plain(3, &titled(State::Idle, "修复不稳定的重试测试"), 12)),
        " 3 ○ 修复… "
    );
}

#[test]
fn six_columns_hold_the_number_and_the_dot() {
    assert_eq!(
        text(&plain(4, &titled(State::Working, "api-fix"), 6)),
        " 4 ● "
    );
}

#[test]
fn five_columns_hold_the_number_and_the_dot() {
    assert_eq!(
        text(&plain(4, &titled(State::Working, "api-fix"), 5)),
        " 4 ● "
    );
}

#[test]
fn seven_columns_hold_an_ellipsis_of_the_title() {
    assert_eq!(
        text(&plain(4, &titled(State::Working, "api-fix"), 7)),
        " 4 ● … "
    );
}

#[test]
fn four_columns_hold_the_number_alone() {
    assert_eq!(
        text(&plain(5, &titled(State::Working, "api-fix"), 4)),
        " 5 "
    );
}

#[test]
fn two_columns_hold_no_label() {
    assert_eq!(text(&plain(6, &titled(State::Working, "api-fix"), 2)), "");
}

#[test]
fn a_wide_label_holds_the_place_and_the_time_after_the_title() {
    assert_eq!(
        text(&plain(1, &fixing(), 44)),
        " 1 ● api-fix  acme/api · fix-auth  4m "
    );
}

#[test]
fn a_narrow_label_cuts_the_place_first() {
    assert_eq!(text(&plain(1, &fixing(), 24)), " 1 ● api-fix  acme…  4m ");
}

#[test]
fn a_narrower_label_drops_the_place_then_cuts_the_title() {
    assert_eq!(text(&plain(1, &fixing(), 14)), " 1 ● api…  4m ");
}

#[test]
fn the_repository_and_branch_take_their_colours_and_the_time_is_dimmed() {
    let colors = Colors {
        repository: Color::Red,
        branch: Color::Green,
        pull_request: Color::Cyan,
    };

    let shown = label(1, &fixing(), 44, &colors, false);

    let repository = span(&shown, "acme/api");
    let branch = span(&shown, "fix-auth");
    let age = span(&shown, "4m");
    assert_eq!(repository.style.fg, Some(Color::Red));
    assert_eq!(branch.style.fg, Some(Color::Green));
    assert_eq!(age.style.add_modifier, Modifier::DIM);
}

#[test]
fn with_a_nerd_font_the_place_shows_its_glyphs() {
    assert_eq!(
        text(&label(1, &fixing(), 44, &Colors::default(), true)),
        format!(" 1 ● api-fix  {REPOSITORY} acme/api {BRANCH} fix-auth  4m ")
    );
}

#[test]
fn h_and_l_move_along_a_row_and_stop_at_its_ends() {
    assert_eq!(step(1, 6, Move::Left), 0);
    assert_eq!(step(0, 6, Move::Left), 0);
    assert_eq!(step(1, 6, Move::Right), 2);
    assert_eq!(step(2, 6, Move::Right), 2);
}

#[test]
fn j_and_k_move_between_rows_and_stop_at_the_edges() {
    assert_eq!(step(1, 6, Move::Down), 4);
    assert_eq!(step(4, 6, Move::Down), 4);
    assert_eq!(step(4, 6, Move::Up), 1);
    assert_eq!(step(1, 6, Move::Up), 1);
}

#[test]
fn down_into_an_empty_cell_lands_on_the_last_tile() {
    assert_eq!(step(2, 5, Move::Down), 4);
}

#[test]
fn right_past_the_last_tile_stays() {
    assert_eq!(step(4, 5, Move::Right), 4);
}

#[test]
fn the_footer_lists_the_keys_dimmed() {
    let shown = footer(80);

    assert_eq!(
        text(&shown),
        "hjkl move · 1-9 select · ⏎ zoom · Esc back · s order"
    );
    assert_eq!(shown.style.add_modifier, Modifier::DIM);
}

#[test]
fn a_narrow_footer_drops_hints_from_the_right() {
    assert_eq!(text(&footer(30)), "hjkl move · 1-9 select");
    assert_eq!(text(&footer(20)), "hjkl move");
    assert_eq!(text(&footer(8)), "");
}

#[test]
fn the_title_names_mission_control_after_the_icon_in_the_accent() {
    let shown = title(false, Color::Magenta, Counts::default(), 40);

    assert_eq!(text(&shown), " ≈ mission control ");
    assert_eq!(shown.spans[1].style.fg, Some(Color::Magenta));
}

#[test]
fn with_a_nerd_font_the_title_shows_the_anchor() {
    assert_eq!(
        text(&title(true, Color::Cyan, Counts::default(), 40)),
        format!(" {} mission control ", icons::ANCHOR)
    );
}

#[test]
fn a_narrow_title_keeps_the_icon_alone() {
    assert_eq!(
        text(&title(false, Color::Cyan, Counts::default(), 10)),
        " ≈ "
    );
}

#[test]
fn the_title_counts_the_sessions_by_dot_after_the_name() {
    assert_eq!(
        text(&title(false, Color::Cyan, waiting_two(), 40)),
        " ≈ mission control ● 1 ◉ 2 "
    );
}

#[test]
fn a_narrow_title_drops_the_name_before_the_counts() {
    assert_eq!(
        text(&title(false, Color::Cyan, waiting_two(), 12)),
        " ≈ ● 1 ◉ 2 "
    );
}

#[test]
fn a_working_tile_has_a_plain_border() {
    let (kind, style) = border(State::Working, false, Color::Cyan);
    assert_eq!(kind, BorderType::Plain);
    assert_eq!(style, Style::new());
}

#[test]
fn an_unknown_tile_has_a_plain_border() {
    let (kind, style) = border(State::Unknown, false, Color::Cyan);
    assert_eq!(kind, BorderType::Plain);
    assert_eq!(style, Style::new());
}

#[test]
fn a_waiting_tile_has_a_heavy_border_in_the_waiting_colour() {
    let (kind, style) = border(State::Blocked, false, Color::Cyan);
    assert_eq!(kind, BorderType::Thick);
    assert_eq!(style, State::Blocked.style());
}

#[test]
fn an_idle_tile_has_a_dimmed_plain_border() {
    let (kind, style) = border(State::Idle, false, Color::Cyan);
    assert_eq!(kind, BorderType::Plain);
    assert_eq!(style, Style::new().add_modifier(Modifier::DIM));
}

#[test]
fn an_exited_tile_has_a_dimmed_plain_border() {
    let (kind, style) = border(State::Exited, false, Color::Cyan);
    assert_eq!(kind, BorderType::Plain);
    assert_eq!(style, Style::new().add_modifier(Modifier::DIM));
}

#[test]
fn a_selected_tile_has_a_bold_border_in_the_accent() {
    let (kind, style) = border(State::Idle, true, Color::Magenta);
    assert_eq!(kind, BorderType::Plain);
    assert_eq!(
        style,
        Style::new().fg(Color::Magenta).add_modifier(Modifier::BOLD)
    );
}

#[test]
fn a_selected_waiting_tile_keeps_its_heavy_border_in_the_accent() {
    let (kind, style) = border(State::Blocked, true, Color::Magenta);
    assert_eq!(kind, BorderType::Thick);
    assert_eq!(
        style,
        Style::new().fg(Color::Magenta).add_modifier(Modifier::BOLD)
    );
}

#[test]
fn a_waiting_tiles_note_says_it_waits_on_you_at_the_right() {
    let shown = note(&titled(State::Blocked, "billing"), None, 40);
    assert_eq!(text(&shown), " waiting on you ");
    assert_eq!(shown.alignment, Some(Alignment::Right));
}

#[test]
fn an_idle_tiles_note_says_how_long_it_has_been_idle() {
    let mut idle = titled(State::Idle, "scratch");
    idle.age = Some("2h".to_string());
    assert_eq!(text(&note(&idle, None, 40)), " idle 2h ");
}

#[test]
fn an_idle_tiles_note_with_no_time_says_idle() {
    assert_eq!(
        text(&note(&titled(State::Idle, "scratch"), None, 40)),
        " idle "
    );
}

#[test]
fn an_exited_tiles_note_says_exited() {
    let mut exited = titled(State::Exited, "scratch");
    exited.age = Some("5m".to_string());
    assert_eq!(
        text(&note(&exited, Some(&Ended::Exited(String::new())), 40)),
        " exited "
    );
}

#[test]
fn a_tile_that_exited_with_a_code_shows_it_in_red() {
    let shown = note(
        &titled(State::Exited, "scratch"),
        Some(&Ended::Exited(" 1".to_string())),
        40,
    );
    assert_eq!(text(&shown), " exited 1 ");
    assert_eq!(span(&shown, "exited 1").style.fg, Some(Color::Red));
}

#[test]
fn a_stopped_tiles_note_says_stopped() {
    assert_eq!(
        text(&note(
            &titled(State::Exited, "scratch"),
            Some(&Ended::Stopped("Stopped.")),
            40
        )),
        " stopped "
    );
}

#[test]
fn a_working_tile_has_no_note() {
    assert_eq!(
        text(&note(&titled(State::Working, "api-fix"), None, 40)),
        ""
    );
}

#[test]
fn an_unknown_tile_has_no_note() {
    assert_eq!(
        text(&note(&titled(State::Unknown, "api-fix"), None, 40)),
        ""
    );
}

#[test]
fn a_note_wider_than_the_room_is_left_out() {
    assert_eq!(
        text(&note(&titled(State::Blocked, "billing"), None, 15)),
        ""
    );
}

#[test]
fn a_note_as_wide_as_the_room_shows_whole() {
    assert_eq!(
        text(&note(&titled(State::Blocked, "billing"), None, 16)),
        " waiting on you "
    );
}

#[test]
fn with_none_waiting_the_tiles_keep_the_sidebars_order() {
    assert_eq!(order(&[None, None, None], false), vec![0, 1, 2]);
}

#[test]
fn a_waiting_session_comes_first() {
    assert_eq!(order(&[None, None, Some(at(5))], false), vec![2, 0, 1]);
}

#[test]
fn the_longest_waiting_comes_first() {
    assert_eq!(
        order(&[Some(at(9)), None, Some(at(5))], false),
        vec![2, 0, 1]
    );
}

#[test]
fn a_waiting_session_with_no_time_comes_after_those_with_one() {
    assert_eq!(
        order(&[Some(None), Some(at(9)), None], false),
        vec![1, 0, 2]
    );
}

#[test]
fn a_waiting_session_past_the_ninth_card_gets_a_tile() {
    let mut waits = vec![None; 11];
    waits[9] = Some(at(5));

    assert_eq!(order(&waits, false), vec![9, 0, 1, 2, 3, 4, 5, 6, 7]);
}

#[test]
fn the_sidebars_order_ignores_waiting() {
    assert_eq!(order(&[None, None, Some(at(5))], true), vec![0, 1, 2]);
}

#[test]
fn the_sidebars_order_keeps_the_first_nine() {
    let mut waits = vec![None; 11];
    waits[9] = Some(at(5));

    assert_eq!(order(&waits, true), vec![0, 1, 2, 3, 4, 5, 6, 7, 8]);
}

#[test]
fn the_sidebar_mark_says_sidebar_order() {
    assert_eq!(text(&sidebar_mark(&Line::default(), 15)), " sidebar order ");
}

#[test]
fn a_sidebar_mark_wider_than_the_room_is_left_out() {
    assert_eq!(text(&sidebar_mark(&Line::default(), 14)), "");
}

#[test]
fn the_sidebar_mark_fits_beside_the_title() {
    let shown = title(false, Color::Cyan, Counts::default(), 40);

    assert_eq!(text(&sidebar_mark(&shown, 40)), " sidebar order ");
}

#[test]
fn a_sidebar_mark_that_would_cover_the_counts_is_left_out() {
    let twelve = Counts {
        working: 12,
        ..Counts::default()
    };
    let shown = title(false, Color::Cyan, twelve, 18);

    assert_eq!(text(&sidebar_mark(&shown, 18)), "");
}

#[test]
fn the_zoomed_tile_takes_the_grid_but_its_last_row_which_holds_the_strip() {
    let (tile, row) = zoom_areas(Rect::new(0, 1, 160, 30));

    assert_eq!(tile, Rect::new(0, 1, 160, 29));
    assert_eq!(row, Rect::new(0, 30, 160, 1));
}

#[test]
fn a_one_row_grid_keeps_only_the_strip() {
    let (tile, row) = zoom_areas(Rect::new(0, 1, 160, 1));

    assert_eq!(tile, Rect::new(0, 1, 160, 0));
    assert_eq!(row, Rect::new(0, 1, 160, 1));
}

#[test]
fn the_strip_shows_every_chip_with_the_zoomed_one_bracketed() {
    assert_eq!(
        text(&strip(&four(), 1, 80)),
        " 1 ● api-fix   [2 ◉ billing]   3 ● docs   4 ○ scratch"
    );
}

#[test]
fn the_zoomed_chip_is_bold_and_each_chip_takes_its_dots_style() {
    let shown = strip(&four(), 1, 80);

    let zoomed = span(&shown, "[2 ◉ billing]");
    assert_eq!(zoomed.style.fg, Some(Color::Red));
    assert!(zoomed.style.add_modifier.contains(Modifier::BOLD));
    let working = span(&shown, "1 ● api-fix");
    assert_eq!(working.style.fg, Some(Color::Yellow));
    assert!(!working.style.add_modifier.contains(Modifier::BOLD));
    let idle = span(&shown, "4 ○ scratch");
    assert!(idle.style.add_modifier.contains(Modifier::DIM));
}

#[test]
fn chips_that_do_not_fit_are_cut_from_the_farther_side_with_an_ellipsis() {
    assert_eq!(
        text(&strip(&four(), 1, 36)),
        " 1 ● api-fix   [2 ◉ billing]   …"
    );
    assert_eq!(
        text(&strip(&four(), 3, 40)),
        " …   3 ● docs   [4 ○ scratch]"
    );
}

#[test]
fn a_zoomed_chip_alone_too_wide_is_cut_inside_its_brackets() {
    assert_eq!(text(&strip(&four(), 1, 20)), " …   [2 ◉ bill…]   …");
}

#[test]
fn a_cjk_title_in_a_chip_is_never_split() {
    let chips = vec![titled(State::Working, "修复不稳定的重试测试")];

    assert_eq!(text(&strip(&chips, 0, 12)), " [1 ● 修复…]");
}

#[test]
fn the_zoomed_footer_says_where_typing_goes_and_how_to_flip_and_go_back() {
    let shown = zoom_footer("billing", &Keymap::default(), 80);

    assert_eq!(
        text(&shown),
        "typing goes to billing · C-/ h l flip · C-/ z grid"
    );
    assert_eq!(shown.style.add_modifier, Modifier::DIM);
}

#[test]
fn a_narrow_zoomed_footer_drops_hints_from_the_right() {
    let keymap = Keymap::default();

    assert_eq!(
        text(&zoom_footer("billing", &keymap, 40)),
        "typing goes to billing · C-/ h l flip"
    );
    assert_eq!(text(&zoom_footer("billing", &keymap, 12)), "typing goes…");
}

#[test]
fn the_zoomed_footer_leaves_out_a_hint_whose_key_is_unbound() {
    let keymap = Keymap::default()
        .bind(Action::Sidebar, None)
        .bind(Action::Pane, None);

    assert_eq!(
        text(&zoom_footer("billing", &keymap, 80)),
        "typing goes to billing · C-/ z grid"
    );
}

#[test]
fn the_zoomed_footer_shows_the_bound_half_of_the_flip_alone() {
    let keymap = Keymap::default().bind(Action::Pane, None);

    assert_eq!(
        text(&zoom_footer("billing", &keymap, 80)),
        "typing goes to billing · C-/ h flip · C-/ z grid"
    );
}

fn text(line: &Line) -> String {
    line.spans
        .iter()
        .map(|span| span.content.as_ref())
        .collect()
}

fn plain(number: usize, headline: &Headline, room: usize) -> Line<'static> {
    label(number, headline, room, &Colors::default(), false)
}

fn titled(state: State, title: &str) -> Headline {
    Headline {
        state,
        title: title.to_string(),
        repository: String::new(),
        branch: None,
        age: None,
    }
}

fn fixing() -> Headline {
    Headline {
        state: State::Working,
        title: "api-fix".to_string(),
        repository: "acme/api".to_string(),
        branch: Some("fix-auth".to_string()),
        age: Some("4m".to_string()),
    }
}

fn span<'a>(line: &'a Line<'static>, content: &str) -> &'a Span<'static> {
    line.spans
        .iter()
        .find(|span| span.content == content)
        .unwrap()
}

fn waiting_two() -> Counts {
    Counts {
        blocked: 2,
        working: 1,
        idle: 0,
        unknown: 0,
    }
}

fn at(seconds: u64) -> Option<SystemTime> {
    Some(UNIX_EPOCH + Duration::from_secs(seconds))
}

fn four() -> Vec<Headline> {
    vec![
        titled(State::Working, "api-fix"),
        titled(State::Blocked, "billing"),
        titled(State::Working, "docs"),
        titled(State::Idle, "scratch"),
    ]
}
