use unicode_segmentation::UnicodeSegmentation;

use crate::text::columns;

const LABEL: &str = "Title: ";
const LABELLED: usize = 17;
const ELLIPSIS: &str = "…";

pub fn line(
    text: &str,
    cursor: usize,
    offset: usize,
    width: usize,
) -> (&'static str, String, usize, usize) {
    let label = if width >= LABELLED { LABEL } else { "" };
    let room = width.saturating_sub(columns(label));
    let (shown, at, offset) = scrolled(text, cursor, offset, room);
    (label, shown, columns(label) + at, offset)
}

pub fn scrolled(text: &str, cursor: usize, offset: usize, room: usize) -> (String, usize, usize) {
    let graphemes: Vec<&str> = text.graphemes(true).collect();
    let cursor = cursor.min(graphemes.len());
    let before = |at: usize| columns(&graphemes[..at].concat());
    if columns(text) < room {
        return (text.to_string(), before(cursor), 0);
    }
    let view = View {
        graphemes: &graphemes,
        room,
    };
    let Some(first) = view.first(cursor, offset.min(cursor)) else {
        return (String::new(), 0, 0);
    };
    let (end, whole) = view.end(first);
    let mut shown = String::new();
    if first > 0 {
        shown.push_str(ELLIPSIS);
    }
    shown.push_str(&graphemes[first..end].concat());
    if !whole {
        shown.push_str(ELLIPSIS);
    }
    let at = columns(if first > 0 { ELLIPSIS } else { "" }) + before(cursor) - before(first);
    (shown, at, first)
}

struct View<'a> {
    graphemes: &'a [&'a str],
    room: usize,
}

impl View<'_> {
    fn first(&self, cursor: usize, offset: usize) -> Option<usize> {
        if self.shows(offset, cursor) {
            let mut first = offset;
            while first > 0 && self.end(first).1 && self.end(first - 1).1 {
                first -= 1;
            }
            return Some(first);
        }
        let mut first = cursor;
        if !self.shows(first, cursor) {
            return None;
        }
        while first > 0 && self.shows(first - 1, cursor) {
            first -= 1;
        }
        Some(first)
    }

    fn shows(&self, first: usize, cursor: usize) -> bool {
        let (end, whole) = self.end(first);
        cursor < end || whole
    }

    fn end(&self, first: usize) -> (usize, bool) {
        let marked = if first > 0 { columns(ELLIPSIS) } else { 0 };
        let Some(budget) = self.room.checked_sub(marked) else {
            return (first, false);
        };
        let rest = columns(&self.graphemes[first..].concat());
        if rest < budget {
            return (self.graphemes.len(), true);
        }
        let budget = budget.saturating_sub(columns(ELLIPSIS));
        let mut used = 0;
        let mut end = first;
        while end < self.graphemes.len() && used + columns(self.graphemes[end]) <= budget {
            used += columns(self.graphemes[end]);
            end += 1;
        }
        (end, false)
    }
}
