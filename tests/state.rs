use harbour::registry::{Record, Status};
use harbour::state::{Counts, State, counts, legend, sidebar_title, title};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::{Block, Widget};

const NARROWEST_TITLE: usize = 18;

#[test]
fn the_title_counts_unknown_sessions_on_their_own() {
    let records = [record(Status::Busy), record(Status::Idle)];
    let sessions = [
        (false, Some(&records[0])),
        (false, Some(&records[1])),
        (true, None),
        (false, None),
    ];

    let line = title(counts(sessions.into_iter()), 60);

    assert_eq!(text(&line), " sessions ● 1 ○ 2 · 1 ");
}

#[test]
fn the_narrowest_title_keeps_every_count_when_each_is_past_nine() {
    let records = [
        record(Status::Busy),
        record(Status::Waiting),
        record(Status::Idle),
    ];
    let sessions: Vec<(bool, Option<&Record>)> = (0..40)
        .map(|index| match index % 4 {
            3 => (false, None),
            kind => (false, Some(&records[kind])),
        })
        .collect();

    let line = title(counts(sessions.into_iter()), NARROWEST_TITLE);

    assert_eq!(text(&line), " ●10 ◉10 ○10 ·10 ");
    assert!(line.width() <= NARROWEST_TITLE);
}

#[test]
fn the_title_shows_working_sessions_alone() {
    let line = title(only(|counts| counts.working = 1), 60);

    assert_eq!(text(&line), " sessions ● 1 ");
}

#[test]
fn the_title_shows_blocked_sessions_alone() {
    let line = title(only(|counts| counts.blocked = 1), 60);

    assert_eq!(text(&line), " sessions ◉ 1 ");
}

#[test]
fn the_title_shows_idle_sessions_alone() {
    let line = title(only(|counts| counts.idle = 2), 60);

    assert_eq!(text(&line), " sessions ○ 2 ");
}

#[test]
fn the_title_shows_unknown_sessions_alone() {
    let line = title(only(|counts| counts.unknown = 3), 60);

    assert_eq!(text(&line), " sessions · 3 ");
}

#[test]
fn the_title_shows_all_four_counts_in_order() {
    let all = Counts {
        blocked: 2,
        working: 1,
        idle: 3,
        unknown: 4,
    };

    let line = title(all, 60);

    assert_eq!(text(&line), " sessions ● 1 ◉ 2 ○ 3 · 4 ");
}

#[test]
fn with_no_session_the_title_is_the_word_alone() {
    let line = title(Counts::default(), 60);

    assert_eq!(text(&line), " sessions ");
}

#[test]
fn the_narrow_title_leaves_out_the_zeros() {
    let counts = Counts {
        working: 1,
        idle: 2,
        ..Counts::default()
    };

    let line = title(counts, 10);

    assert_eq!(text(&line), " ●1 ○2 ");
}

#[test]
fn a_title_too_narrow_for_the_word_with_no_session_keeps_the_border_whole() {
    let mut buffer = Buffer::empty(Rect::new(0, 0, 7, 3));

    Block::bordered()
        .title(title(Counts::default(), 5))
        .render(buffer.area, &mut buffer);

    assert_eq!(row(&buffer, 0), "┌─────┐");
}

#[test]
fn the_sidebar_title_names_harbour_with_no_session() {
    let line = sidebar_title(Counts::default(), 38, false, Color::Cyan);

    assert_eq!(text(&line), " ≈ harbour ");
}

#[test]
fn the_sidebar_title_names_harbour_before_the_counts() {
    let line = sidebar_title(four(), 38, false, Color::Cyan);

    assert_eq!(text(&line), " ≈ harbour ● 1 ◉ 2 ○ 3 · 4 ");
}

#[test]
fn the_sidebar_title_draws_the_anchor_with_nerd_font_on() {
    let line = sidebar_title(only(|counts| counts.working = 1), 38, true, Color::Cyan);

    assert_eq!(text(&line), " \u{F0031} harbour ● 1 ");
}

#[test]
fn the_sidebar_titles_icon_is_in_the_accent() {
    let line = sidebar_title(Counts::default(), 38, false, Color::Magenta);

    let icon = line.spans.iter().find(|span| span.content == "≈");
    assert_eq!(icon.and_then(|span| span.style.fg), Some(Color::Magenta));
}

#[test]
fn the_narrowest_sidebar_title_with_no_session_keeps_the_name() {
    let line = sidebar_title(Counts::default(), 13, false, Color::Cyan);

    assert_eq!(text(&line), " ≈ harbour ");
}

#[test]
fn the_narrow_sidebar_title_drops_the_name_before_the_counts() {
    let line = sidebar_title(only(|counts| counts.working = 1), 13, false, Color::Cyan);

    assert_eq!(text(&line), " ≈ ● 1 ");
}

#[test]
fn the_narrow_sidebar_title_keeps_two_counts_spaced_without_the_name() {
    let counts = Counts {
        working: 1,
        blocked: 2,
        ..Counts::default()
    };

    let line = sidebar_title(counts, 13, false, Color::Cyan);

    assert_eq!(text(&line), " ≈ ● 1 ◉ 2 ");
}

#[test]
fn the_narrow_sidebar_title_packs_the_counts_after_the_icon() {
    let counts = Counts {
        working: 1,
        blocked: 2,
        idle: 3,
        ..Counts::default()
    };

    let line = sidebar_title(counts, 13, false, Color::Cyan);

    assert_eq!(text(&line), " ≈ ●1 ◉2 ○3 ");
}

#[test]
fn the_narrowest_sidebar_title_drops_the_icon_before_cutting_a_count() {
    let line = sidebar_title(four(), 13, false, Color::Cyan);

    assert_eq!(text(&line), " ●1 ◉2 ○3 ·4 ");
}

#[test]
fn a_sidebar_title_drops_the_icon_to_keep_four_counts_past_nine() {
    let line = sidebar_title(past_nine(), 17, false, Color::Cyan);

    assert_eq!(text(&line), " ●10 ◉10 ○10 ·10 ");
    assert!(line.width() <= 17);
}

#[test]
fn the_narrowest_sidebar_title_falls_back_to_four_counts_past_nine_packed_without_the_icon() {
    let line = sidebar_title(past_nine(), 13, false, Color::Cyan);

    assert_eq!(text(&line), " ●10 ◉10 ○10 ·10 ");
}

#[test]
fn a_sidebar_title_too_narrow_for_the_name_keeps_the_icon() {
    let line = sidebar_title(Counts::default(), 5, false, Color::Cyan);

    assert_eq!(text(&line), " ≈ ");
}

#[test]
fn a_sidebar_title_too_narrow_for_the_icon_keeps_the_border_whole() {
    let mut buffer = Buffer::empty(Rect::new(0, 0, 4, 3));

    Block::bordered()
        .title(sidebar_title(Counts::default(), 2, false, Color::Cyan))
        .render(buffer.area, &mut buffer);

    assert_eq!(row(&buffer, 0), "┌──┐");
}

#[test]
fn each_state_has_the_terminal_colour_code_of_its_dot() {
    assert_eq!(State::Working.sgr(), Some("33"));
    assert_eq!(State::Blocked.sgr(), Some("31"));
    assert_eq!(State::Idle.sgr(), Some("2"));
    assert_eq!(State::Exited.sgr(), Some("2"));
    assert_eq!(State::Unknown.sgr(), None);
}

#[test]
fn the_legend_is_one_line_naming_each_dot() {
    assert_eq!(
        text(&legend()),
        "● working   ◉ waiting on you   ○ idle / exited / stopped   · unknown"
    );
}

#[test]
fn the_legend_draws_each_dot_in_its_states_colour() {
    let legend = legend();

    assert_eq!(styled(&legend, "●"), State::Working.style());
    assert_eq!(styled(&legend, "◉"), State::Blocked.style());
    assert_eq!(styled(&legend, "○"), State::Idle.style());
    assert_eq!(styled(&legend, "·"), State::Unknown.style());
}

#[test]
fn the_legend_dims_what_each_dot_means() {
    assert_eq!(
        styled(&legend(), " waiting on you"),
        Style::default().add_modifier(Modifier::DIM)
    );
}

fn record(status: Status) -> Record {
    Record {
        status,
        waiting_for: None,
        status_since: None,
        session_id: None,
        cwd: None,
    }
}

fn text(line: &Line) -> String {
    line.spans
        .iter()
        .map(|span| span.content.as_ref())
        .collect()
}

fn only(set: impl FnOnce(&mut Counts)) -> Counts {
    let mut counts = Counts::default();
    set(&mut counts);
    counts
}

fn row(buffer: &Buffer, y: u16) -> String {
    (0..buffer.area.width)
        .map(|x| buffer[(x, y)].symbol())
        .collect()
}

fn styled(line: &Line, content: &str) -> Style {
    line.spans
        .iter()
        .find(|span| span.content == content)
        .map(|span| span.style)
        .unwrap_or_default()
}

fn four() -> Counts {
    Counts {
        working: 1,
        blocked: 2,
        idle: 3,
        unknown: 4,
    }
}

fn past_nine() -> Counts {
    Counts {
        working: 10,
        blocked: 10,
        idle: 10,
        unknown: 10,
    }
}
