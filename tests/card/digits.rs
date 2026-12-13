use harbour::card::{Card, Sidebar};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier};

use crate::{exited, idle, row, sidebar};

#[test]
fn an_unselected_card_shows_its_digit_before_its_dot() {
    let (rows, _) = sidebar(&[idle(), idle()], 1, 40);

    assert_eq!(rows[1], "1 ○ acme-api 1                        3m");
}

#[test]
fn the_digit_is_dimmed_in_the_default_colour() {
    let (_, buffer) = sidebar(&[idle(), idle()], 1, 40);

    assert_eq!(buffer[(0, 1)].fg, Color::Reset);
    assert!(buffer[(0, 1)].modifier.contains(Modifier::DIM));
}

#[test]
fn only_a_cards_title_row_shows_its_digit() {
    let (_, buffer) = sidebar(&[idle(), idle()], 1, 40);

    assert_eq!(buffer[(0, 2)].symbol(), " ");
    assert_eq!(buffer[(0, 3)].symbol(), " ");
    assert_eq!(buffer[(0, 4)].symbol(), " ");
}

#[test]
fn of_twelve_cards_the_first_eight_show_their_position_and_the_last_shows_nine() {
    let shown = digits(titled(12), 8);

    assert_eq!(shown[0], "1");
    assert_eq!(shown[7], "8");
    assert_eq!(shown[11], "9");
}

#[test]
fn of_twelve_cards_the_ninth_to_the_eleventh_show_no_digit() {
    let shown = digits(titled(12), 0);

    assert_eq!(shown[8], "");
    assert_eq!(shown[9], "");
    assert_eq!(shown[10], "");
}

#[test]
fn the_ninth_of_nine_cards_shows_nine() {
    let shown = digits(titled(9), 0);

    assert_eq!(shown[8], "9");
}

#[test]
fn the_last_of_three_cards_shows_its_own_position_though_nine_reaches_it_too() {
    let shown = digits(titled(3), 0);

    assert_eq!(shown[2], "3");
}

#[test]
fn the_selected_card_shows_the_bar_and_no_digit() {
    let shown = digits(titled(3), 1);

    assert_eq!(shown[0], "1");
    assert_eq!(shown[1], "▌");
    assert_eq!(shown[2], "3");
}

#[test]
fn an_ended_card_shows_its_digit() {
    let (rows, _) = sidebar(&[idle(), exited()], 0, 40);

    assert!(rows[6].starts_with("2 ○"));
}

#[test]
fn compact_cards_show_the_same_digits() {
    let compact = titled(12)
        .into_iter()
        .enumerate()
        .map(|(index, card)| card.compact(index == 8))
        .collect();

    let shown = digits(compact, 8);

    assert_eq!(shown[0], "1");
    assert_eq!(shown[7], "8");
    assert_eq!(shown[8], "▌");
    assert_eq!(shown[9], "");
    assert_eq!(shown[11], "9");
}

fn digits(cards: Vec<Card>, selected: usize) -> Vec<String> {
    let area = Rect::new(0, 0, 40, 70);
    let mut buffer = Buffer::empty(area);
    Sidebar::default().draw(&cards, selected, Color::Cyan, area, &mut buffer);
    (1..=cards.len())
        .map(|n| {
            let y = (0..70)
                .find(|y| row(&buffer, *y, 40).contains(&title(n)))
                .unwrap();
            buffer[(0, y)].symbol().trim().to_string()
        })
        .collect()
}

fn titled(count: usize) -> Vec<Card> {
    (1..=count)
        .map(|n| idle().renamed(Some(&title(n))))
        .collect()
}

fn title(n: usize) -> String {
    format!("acme task {n:02}")
}
