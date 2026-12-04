use std::time::Instant;

use harbour::session::{Role, Session, Transport};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use crate::wait_for;

#[test]
fn the_tail_shows_the_rows_up_to_the_last_with_text() {
    let session = piped(
        "printf 'acme 1\\nacme 2\\nacme 3\\nacme 4\\n'; sleep 5",
        10,
        20,
    );
    wait_for(&session, "acme 4");

    let rows = tail(&session, 20, 2);

    assert_eq!(rows[0], "acme 3");
    assert_eq!(rows[1], "acme 4");
}

#[test]
fn a_tail_taller_than_the_text_starts_at_the_top() {
    let session = piped("printf 'acme 1\\nacme 2\\n'; sleep 5", 10, 20);
    wait_for(&session, "acme 2");

    let rows = tail(&session, 20, 4);

    assert_eq!(rows[0], "acme 1");
    assert_eq!(rows[1], "acme 2");
    assert_eq!(rows[2], "");
}

#[test]
fn the_tail_keeps_the_left_columns() {
    let session = piped("printf 'acme 0123456789\\n'; sleep 5", 10, 20);
    wait_for(&session, "acme 0123456789");

    let rows = tail(&session, 6, 1);

    assert_eq!(rows[0], "acme 0");
}

#[test]
fn a_wide_character_cut_by_the_right_edge_is_a_space() {
    let session = piped("printf 'ab修复\\n'; sleep 5", 10, 20);
    wait_for(&session, "ab修");

    let mut buffer = Buffer::empty(Rect::new(0, 0, 3, 1));
    session.draw_tail(buffer.area, &mut buffer, Instant::now(), |_, _| None);

    assert_eq!(buffer[(0, 0)].symbol(), "a");
    assert_eq!(buffer[(1, 0)].symbol(), "b");
    assert_eq!(buffer[(2, 0)].symbol(), " ");
}

#[test]
fn a_tail_drawn_from_an_update_taller_than_the_shrunk_screen_shows_its_last_rows() {
    let mut session = piped(
        "printf '\\033[10;1Hacme bottom'; read -r line; \
         printf '\\033[?2026h\\033[1;1Hacme half'; exec sleep 600",
        10,
        20,
    );
    wait_for(&session, "acme bottom");
    let before = Instant::now();
    session.send(b"\n");
    wait_for(&session, "acme half");

    session.resize(4, 20);
    let mut buffer = Buffer::empty(Rect::new(0, 0, 20, 3));
    session.draw_tail(buffer.area, &mut buffer, before, |_, _| None);

    let last: String = (0..20).map(|x| buffer[(x, 2)].symbol()).collect();
    assert_eq!(last.trim_end(), "acme bottom");
}

#[test]
fn the_tail_ends_on_the_last_row_with_text_above_where_it_is_told_to_stop() {
    let session = piped(
        "printf 'acme 1\\nacme 2\\n\\nacme box\\nacme under\\n'; sleep 5",
        10,
        20,
    );
    wait_for(&session, "acme under");

    let rows = tail_above(&session, 20, 2, |rows, _| {
        rows.iter().position(|row| row.starts_with("acme box"))
    });

    assert_eq!(rows[0], "acme 1");
    assert_eq!(rows[1], "acme 2");
}

#[test]
fn a_tail_told_to_stop_at_the_first_row_is_empty() {
    let session = piped("printf 'acme box\\nacme under\\n'; sleep 5", 10, 20);
    wait_for(&session, "acme under");

    let rows = tail_above(&session, 20, 2, |_, _| Some(0));

    assert_eq!(rows[0], "");
    assert_eq!(rows[1], "");
}

#[test]
fn where_the_tail_stops_is_told_the_screens_width() {
    let session = piped("printf 'acme 1\\nacme box\\n'; sleep 5", 10, 24);
    wait_for(&session, "acme box");

    let rows = tail_above(&session, 20, 2, |_, width| (width == 24).then_some(1));

    assert_eq!(rows[0], "acme 1");
    assert_eq!(rows[1], "");
}

fn tail(session: &Session, width: u16, height: u16) -> Vec<String> {
    tail_above(session, width, height, |_, _| None)
}

fn tail_above(
    session: &Session,
    width: u16,
    height: u16,
    end: impl FnOnce(&[String], u16) -> Option<usize>,
) -> Vec<String> {
    let area = Rect::new(2, 1, width, height);
    let mut buffer = Buffer::empty(Rect::new(0, 0, width + 4, height + 2));
    session.draw_tail(area, &mut buffer, Instant::now(), end);
    (area.top()..area.bottom())
        .map(|y| {
            (area.left()..area.right())
                .map(|x| buffer[(x, y)].symbol())
                .collect::<String>()
                .trim_end()
                .to_string()
        })
        .collect()
}

fn piped(script: &str, rows: u16, cols: u16) -> Session {
    let command = ["/bin/sh".to_string(), "-c".into(), script.into()];
    Session::start(
        Transport::Pipes,
        Role::Agent,
        &command,
        &std::env::temp_dir(),
        rows,
        cols,
    )
    .unwrap()
}
