use unicode_segmentation::UnicodeSegmentation;

use crate::text::columns;

const LABEL: &str = "Title: ";
const LABELLED: usize = 17;
const ELLIPSIS: &str = "…";

pub fn line(text: &str, cursor: usize, width: usize) -> (&'static str, String, usize) {
    let label = if width >= LABELLED { LABEL } else { "" };
    let room = width.saturating_sub(columns(label));
    let (shown, at) = scrolled(text, cursor, room);
    (label, shown, columns(label) + at)
}

fn scrolled(text: &str, cursor: usize, room: usize) -> (String, usize) {
    let graphemes: Vec<&str> = text.graphemes(true).collect();
    let cursor = cursor.min(graphemes.len());
    let before = |at: usize| columns(&graphemes[..at].concat());
    if columns(text) < room {
        return (text.to_string(), before(cursor));
    }
    if room < 2 {
        return (String::new(), 0);
    }
    let end_start = fitted_back(&graphemes, room - 2);
    if cursor >= end_start {
        let shown = format!("{ELLIPSIS}{}", graphemes[end_start..].concat());
        return (
            shown,
            columns(ELLIPSIS) + before(cursor) - before(end_start),
        );
    }
    let start = fitted_from(&graphemes, 0, room - 1);
    if cursor < start {
        return (
            format!("{}{ELLIPSIS}", graphemes[..start].concat()),
            before(cursor),
        );
    }
    centred(&graphemes, cursor, room - 2)
}

fn centred(graphemes: &[&str], cursor: usize, budget: usize) -> (String, usize) {
    let own = columns(graphemes[cursor]);
    if own > budget {
        return (String::new(), 0);
    }
    let mut first = cursor;
    let mut used = own;
    while first > 0 && used + columns(graphemes[first - 1]) <= own + (budget - own) / 2 {
        first -= 1;
        used += columns(graphemes[first]);
    }
    let last = fitted_from(graphemes, cursor + 1, budget - used);
    let left = graphemes[first..cursor].concat();
    let shown = format!(
        "{ELLIPSIS}{left}{}{ELLIPSIS}",
        graphemes[cursor..last].concat()
    );
    (shown, columns(ELLIPSIS) + columns(&left))
}

fn fitted_from(graphemes: &[&str], from: usize, budget: usize) -> usize {
    let mut used = 0;
    let mut at = from;
    while at < graphemes.len() && used + columns(graphemes[at]) <= budget {
        used += columns(graphemes[at]);
        at += 1;
    }
    at
}

fn fitted_back(graphemes: &[&str], budget: usize) -> usize {
    let mut used = 0;
    let mut at = graphemes.len();
    while at > 0 && used + columns(graphemes[at - 1]) <= budget {
        at -= 1;
        used += columns(graphemes[at]);
    }
    at
}
