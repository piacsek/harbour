use harbour::card::{Card, Sidebar};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Color;

use crate::{idle, row};

#[test]
fn cards_of_unequal_heights_land_one_below_another_and_the_selected_one_scrolls_in_whole() {
    let cards = [
        sized("one", 2),
        sized("two", 4),
        sized("three", 1),
        sized("four", 3),
    ];
    let mut sidebar = Sidebar::default();

    let first = scrolled(&mut sidebar, &cards, 0);

    assert_eq!(first[0], format!("  acme-api {} ○ 4", "─".repeat(15)));
    assert_eq!(first[1], format!("▌ ○ one{}3m", " ".repeat(21)));
    assert_eq!(first[2], "▌");
    assert_eq!(first[3], format!("2 ○ two{}3m", " ".repeat(21)));
    assert_eq!(first[4], "");

    let last = scrolled(&mut sidebar, &cards, 3);

    assert_eq!(last[0], format!("3 ○ three{}3m", " ".repeat(19)));
    assert_eq!(last[1], format!("▌ ○ four{}3m", " ".repeat(20)));
    assert_eq!(last[2], "▌");
    assert_eq!(last[3], "▌");
    assert_eq!(last[4], "");

    let back = scrolled(&mut sidebar, &cards, 1);

    assert_eq!(back[0], format!("▌ ○ two{}3m", " ".repeat(21)));
    assert_eq!(back[1], "▌");
    assert_eq!(back[2], "▌");
    assert_eq!(back[3], "▌");
    assert_eq!(back[4], format!("3 ○ three{}3m", " ".repeat(19)));
}

fn sized(title: &str, rows: usize) -> Card {
    idle().renamed(Some(title)).with_rows(rows)
}

fn scrolled(sidebar: &mut Sidebar, cards: &[Card], selected: usize) -> Vec<String> {
    let area = Rect::new(0, 0, 30, 5);
    let mut buffer = Buffer::empty(area);
    sidebar.draw(cards, selected, Color::Cyan, area, &mut buffer);
    (0..5).map(|y| row(&buffer, y, 30)).collect()
}
