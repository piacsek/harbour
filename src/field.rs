use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use unicode_segmentation::UnicodeSegmentation;

use crate::keymap::typed;

pub struct Field {
    text: String,
    cursor: usize,
    longest: usize,
}

impl Field {
    pub fn new(text: &str, longest: usize) -> Self {
        let mut field = Self {
            text: String::new(),
            cursor: 0,
            longest,
        };
        field.insert(text);
        field
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    pub fn insert(&mut self, text: &str) {
        let mut room = self.longest.saturating_sub(self.text.chars().count());
        let kept: String = text
            .graphemes(true)
            .take_while(|grapheme| {
                let length = grapheme.chars().count();
                let fits = length <= room;
                room = room.saturating_sub(length);
                fits
            })
            .collect();
        let at = self.byte_at(self.cursor);
        self.text.insert_str(at, &kept);
        self.cursor = self.text[..at + kept.len()].graphemes(true).count();
    }

    pub fn clear(&mut self) {
        self.text.clear();
        self.cursor = 0;
    }

    pub fn key(&mut self, key: KeyEvent) {
        self.edit(key);
    }

    pub fn edit(&mut self, key: KeyEvent) -> bool {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        let code = match key.code {
            KeyCode::Char(c) if ctrl || alt => KeyCode::Char(c.to_ascii_lowercase()),
            code => code,
        };
        match code {
            KeyCode::Left if ctrl || alt => self.cursor = self.word_before(alphanumeric),
            KeyCode::Right if ctrl || alt => self.cursor = self.word_after(),
            KeyCode::Char('b') if alt => self.cursor = self.word_before(alphanumeric),
            KeyCode::Char('f') if alt => self.cursor = self.word_after(),
            KeyCode::Backspace if alt => self.remove(self.word_before(alphanumeric), self.cursor),
            KeyCode::Char('w') if ctrl => self.remove(self.word_before(not_space), self.cursor),
            KeyCode::Left => self.cursor = self.cursor.saturating_sub(1),
            KeyCode::Right => self.cursor = (self.cursor + 1).min(self.len()),
            KeyCode::Home => self.cursor = 0,
            KeyCode::End => self.cursor = self.len(),
            KeyCode::Char('a') if ctrl => self.cursor = 0,
            KeyCode::Char('e') if ctrl => self.cursor = self.len(),
            KeyCode::Backspace => self.remove(self.cursor.saturating_sub(1), self.cursor),
            KeyCode::Char('h') if ctrl => self.remove(self.cursor.saturating_sub(1), self.cursor),
            KeyCode::Delete => self.remove(self.cursor, self.cursor + 1),
            KeyCode::Char('u') if ctrl => self.remove(0, self.cursor),
            KeyCode::Char('k') if ctrl => self.remove(self.cursor, self.len()),
            KeyCode::Char(c) if (key.modifiers - KeyModifiers::SHIFT).is_empty() => {
                self.insert(typed(key, c).encode_utf8(&mut [0; 4]));
            }
            _ => return false,
        }
        true
    }

    fn remove(&mut self, from: usize, to: usize) {
        let (start, end) = (self.byte_at(from), self.byte_at(to));
        self.text.replace_range(start..end, "");
        self.cursor = from;
    }

    fn word_before(&self, in_word: fn(&str) -> bool) -> usize {
        let graphemes: Vec<&str> = self.text.graphemes(true).take(self.cursor).collect();
        let mut at = graphemes.len();
        while at > 0 && !in_word(graphemes[at - 1]) {
            at -= 1;
        }
        while at > 0 && in_word(graphemes[at - 1]) {
            at -= 1;
        }
        at
    }

    fn word_after(&self) -> usize {
        let mut rest = self.text.graphemes(true).skip(self.cursor).peekable();
        let mut at = self.cursor;
        while rest.next_if(|grapheme| !alphanumeric(grapheme)).is_some() {
            at += 1;
        }
        while rest.next_if(|grapheme| alphanumeric(grapheme)).is_some() {
            at += 1;
        }
        at
    }

    fn len(&self) -> usize {
        self.text.graphemes(true).count()
    }

    fn byte_at(&self, grapheme: usize) -> usize {
        self.text
            .grapheme_indices(true)
            .nth(grapheme)
            .map_or(self.text.len(), |(at, _)| at)
    }
}

fn alphanumeric(grapheme: &str) -> bool {
    grapheme.chars().next().is_some_and(char::is_alphanumeric)
}

fn not_space(grapheme: &str) -> bool {
    !grapheme.chars().all(char::is_whitespace)
}
