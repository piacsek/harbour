use crate::text::{columns, fit_end};

const LABEL: &str = "Title: ";
const LABELLED: usize = 17;

pub fn line(text: &str, width: usize) -> (&'static str, String) {
    let label = if width >= LABELLED { LABEL } else { "" };
    let room = width.saturating_sub(columns(label) + 1);
    (label, fit_end(text, room))
}
