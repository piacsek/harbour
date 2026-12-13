use crate::help;
use crate::keymap::{ACTIONS, Keymap};
use crate::text;

mod notes;

use notes::{
    COMMANDS, EDITOR, FILE, KEY_NOTES, LOG, Note, SESSIONS, SETTINGS, Setting, TERMINAL, TMUX,
};

pub const USAGE: &str = "usage: harbour [command]\nharbour --help for more\n";

const WIDTH: usize = 80;
const NAMES: usize = 17;
const GAP: usize = 2;
const INDENT: &str = "  ";
const BOLD: &str = "1";
const ACCENT: &str = "36";
const TITLE: &str = "harbour: where shipping begins";

#[derive(Clone)]
struct Entry {
    name: String,
    columns: Vec<String>,
    notes: Vec<String>,
}

struct Topic {
    name: &'static str,
    about: &'static str,
    heading: &'static str,
    head: &'static [&'static str],
    accent: bool,
    entries: Vec<Entry>,
}

#[derive(Clone, Copy)]
struct Paint(bool);

impl Paint {
    fn on(self, code: &str, text: &str) -> String {
        if self.0 && !text.is_empty() {
            format!("\x1b[{code}m{text}\x1b[0m")
        } else {
            text.to_string()
        }
    }
}

impl Entry {
    fn new(name: &str, columns: &[&str], notes: &[&str]) -> Entry {
        Entry {
            name: name.to_string(),
            columns: columns.iter().map(|column| column.to_string()).collect(),
            notes: notes.iter().map(|note| note.to_string()).collect(),
        }
    }

    fn mentions(&self, word: &str) -> bool {
        std::iter::once(&self.name)
            .chain(&self.columns)
            .chain(&self.notes)
            .any(|text| text.to_lowercase().contains(word))
    }
}

pub fn first_page(styled: bool) -> String {
    let paint = Paint(styled);
    let mut page = format!("{}\n\nusage: harbour [command]\n\n", paint.on(BOLD, TITLE));
    for (name, what) in COMMANDS {
        page.push_str(&format!("{INDENT}{}{what}\n", padded(name, NAMES)));
    }
    page.push('\n');
    page.push_str(&labelled(
        paint,
        "inside harbour",
        "C-/ is the prefix; C-/ ? lists every key",
    ));
    page.push('\n');
    page.push_str(&listed(paint));
    page
}

pub fn answer(word: &str, styled: bool) -> Result<String, String> {
    let paint = Paint(styled);
    let topics = topics();
    if word.eq_ignore_ascii_case("all") {
        let every: Vec<String> = topics.iter().map(|topic| shown(topic, paint)).collect();
        return Ok(every.join("\n"));
    }
    if let Some(topic) = topics
        .iter()
        .find(|topic| topic.name.eq_ignore_ascii_case(word))
    {
        return Ok(shown(topic, paint));
    }
    let lowered = word.to_lowercase();
    let found: Vec<String> = std::iter::once(commands())
        .chain(topics)
        .filter_map(|mut topic| {
            topic.entries.retain(|entry| entry.mentions(&lowered));
            (!topic.entries.is_empty()).then(|| shown(&topic, paint))
        })
        .collect();
    if found.is_empty() {
        Err(format!(
            "no help mentions {}\n\n{}",
            escaped(word),
            listed(Paint(false))
        ))
    } else {
        Ok(found.join("\n"))
    }
}

fn topics() -> Vec<Topic> {
    vec![
        Topic {
            name: "keys",
            about: "every key, as C-/ ? shows them",
            heading: "C-/ is the prefix: then a key, from the sidebar or any pane",
            head: &[],
            accent: true,
            entries: keys(),
        },
        Topic {
            name: "config",
            about: "the settings file and each setting",
            heading: "~/.config/harbour/config.toml, read at start",
            head: &["setting", "value", "default", "environment"],
            accent: false,
            entries: settings(),
        },
        noted(
            "sessions",
            "starting, ending and tidying sessions, and their cards",
            SESSIONS,
        ),
        noted(
            "editor",
            "the editor beside a session, and harbour edit",
            EDITOR,
        ),
        noted("tmux", "the status line, pane keys and Shift-Enter", TMUX),
        noted(
            "terminal",
            "what the prefix and modified keys need from a terminal",
            TERMINAL,
        ),
    ]
}

fn commands() -> Topic {
    Topic {
        name: "commands",
        about: "",
        heading: "usage: harbour [command]",
        head: &[],
        accent: false,
        entries: COMMANDS
            .iter()
            .map(|(name, what)| Entry::new(name, &[], &[what]))
            .collect(),
    }
}

fn noted(name: &'static str, about: &'static str, notes: &[Note]) -> Topic {
    Topic {
        name,
        about,
        heading: about,
        head: &[],
        accent: false,
        entries: notes
            .iter()
            .map(|(entry, notes)| Entry::new(entry, &[], notes))
            .collect(),
    }
}

fn keys() -> Vec<Entry> {
    let keymap = Keymap::default();
    let prefix = help::prefix(&keymap);
    let mut entries: Vec<Entry> = help::every(&keymap)
        .into_iter()
        .flat_map(|(_, rows)| rows)
        .map(|row| {
            let name = if row.prefixed {
                format!("{prefix} {}", row.keys)
            } else {
                row.keys
            };
            let notes = std::iter::once(row.what)
                .chain(
                    KEY_NOTES
                        .iter()
                        .filter(|(key, _)| *key == name)
                        .map(|(_, note)| note.to_string()),
                )
                .collect();
            Entry {
                name,
                columns: Vec::new(),
                notes,
            }
        })
        .collect();
    let rest: Vec<Entry> = KEY_NOTES
        .iter()
        .filter(|(key, _)| !entries.iter().any(|entry| entry.name == *key))
        .map(|(key, note)| Entry::new(key, &[], &[note]))
        .collect();
    entries.extend(rest);
    entries
}

fn settings() -> Vec<Entry> {
    let row = |(name, value, default, variable, notes): &Setting| {
        let columns: &[&str] = if value.is_empty() {
            &[]
        } else {
            &[value, default, variable]
        };
        Entry::new(name, columns, notes)
    };
    let bindings = ACTIONS.iter().map(|(_, name, key)| Entry {
        name: format!("keys.{name}"),
        columns: vec![
            "a key, none".to_string(),
            format!("{:?}", key.to_string()),
            String::new(),
        ],
        notes: Vec::new(),
    });
    std::iter::once(Entry::new("file", &[], FILE))
        .chain(SETTINGS.iter().map(row))
        .chain(bindings)
        .chain(std::iter::once(row(&LOG)))
        .collect()
}

fn shown(topic: &Topic, paint: Paint) -> String {
    let names = topic
        .entries
        .iter()
        .map(|entry| text::columns(&entry.name) + GAP)
        .chain(topic.head.first().map(|name| text::columns(name) + GAP))
        .max()
        .unwrap_or_default()
        .max(NAMES);
    let widths: Vec<usize> = (0..topic.head.len().saturating_sub(1))
        .map(|at| {
            topic
                .entries
                .iter()
                .filter_map(|entry| entry.columns.get(at))
                .chain(topic.head.get(at + 1).map(|head| head.to_string()).as_ref())
                .map(|column| text::columns(column) + GAP)
                .max()
                .unwrap_or_default()
        })
        .collect();
    let notes_at = INDENT.len() + names;
    let mut lines = vec![
        format!(
            "{}{}",
            padded_with(
                &paint.on(BOLD, topic.name),
                topic.name,
                NAMES + INDENT.len()
            ),
            topic.heading
        ),
        String::new(),
    ];
    if let Some((name, columns)) = topic.head.split_first() {
        let columns: Vec<String> = columns.iter().map(|column| column.to_string()).collect();
        lines.push(row(name, name, &columns, &widths, names));
    }
    for entry in &topic.entries {
        let name = if topic.accent {
            paint.on(ACCENT, &entry.name)
        } else {
            entry.name.clone()
        };
        let mut notes = entry
            .notes
            .iter()
            .flat_map(|note| text::wrap(note, WIDTH - notes_at));
        if entry.columns.is_empty() {
            let first = notes.next().unwrap_or_default();
            lines.push(format!(
                "{INDENT}{}{first}",
                padded_with(&name, &entry.name, names)
            ));
        } else {
            lines.push(row(&name, &entry.name, &entry.columns, &widths, names));
        }
        lines.extend(notes.map(|note| format!("{}{note}", " ".repeat(notes_at))));
    }
    lines
        .iter()
        .map(|line| format!("{}\n", line.trim_end()))
        .collect()
}

fn row(painted: &str, name: &str, columns: &[String], widths: &[usize], names: usize) -> String {
    let mut line = format!("{INDENT}{}", padded_with(painted, name, names));
    for (column, width) in columns.iter().zip(widths) {
        line.push_str(&padded(column, *width));
    }
    line
}

fn labelled(paint: Paint, label: &str, what: &str) -> String {
    format!(
        "{}{what}\n",
        padded_with(&paint.on(BOLD, label), label, NAMES + INDENT.len())
    )
}

fn listed(paint: Paint) -> String {
    let mut list = labelled(paint, "topics", "harbour help <topic>, or harbour help all");
    for topic in topics() {
        list.push_str(&format!(
            "{INDENT}{}{}\n",
            padded(topic.name, NAMES),
            topic.about
        ));
    }
    list
}

fn padded(text: &str, width: usize) -> String {
    padded_with(text, text, width)
}

fn padded_with(painted: &str, plain: &str, width: usize) -> String {
    let room = width.saturating_sub(text::columns(plain));
    format!("{painted}{}", " ".repeat(room))
}

fn escaped(word: &str) -> String {
    word.chars()
        .map(|character| match character {
            control if control.is_control() => control.escape_default().to_string(),
            plain => plain.to_string(),
        })
        .collect()
}
