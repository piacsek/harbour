use std::path::Path;

use ratatui::style::{Color, Stylize};
use ratatui::text::{Line, Span};

use crate::agent::Agent;
use crate::text::{columns, fit, fit_end};

pub const TITLE: &str = " ✦ new session ";
const NERD_TITLE: &str = " \u{F075C} new session ";
pub const FOOTER: &str = " j k move · ⏎ start · Esc cancel ";
pub const FOLDER: &str = "\u{F024B}";
const BAR: &str = "▌";
const CHOSEN: &str = "●";
const UNCHOSEN: &str = "○";
const PLAIN_FOLDER: &str = "▸";
const DIRECTORY: &str = " directory   ";
const AGENT: &str = " agent      ";
const EDGE: usize = 3;
const PICK: &str = "l pick ›";
const NO_DIRECTORY: &str = "l pick a directory";
const SWITCH: &str = "h l switch";
const MARGIN: usize = 2;
const GAP: usize = 2;
const NARROWEST_PATH: usize = 12;

#[derive(Clone, Debug, PartialEq)]
pub enum Checkout {
    Unknown,
    Clean(String),
    Changed(String),
    NotRepository,
    Unreadable,
}

pub struct Form<'a> {
    pub directory: Option<&'a str>,
    pub checkout: &'a Checkout,
    pub agents: &'a [(Agent, &'a str)],
    pub chosen: usize,
    pub on_agents: bool,
    pub folder: &'a str,
}

pub fn checkout(success: bool, stdout: &str, stderr: &str) -> Checkout {
    if !success && stderr.contains("not a git repository") {
        return Checkout::NotRepository;
    }
    if !success {
        return Checkout::Unreadable;
    }
    let mut lines = stdout.lines();
    let Some(head) = lines.next().and_then(|line| line.strip_prefix("## ")) else {
        return Checkout::Unreadable;
    };
    let head = head.strip_prefix("No commits yet on ").unwrap_or(head);
    let branch = if head.starts_with("HEAD (no branch)") {
        "detached"
    } else {
        head.split("...").next().unwrap_or(head)
    };
    if lines.any(|line| !line.is_empty()) {
        Checkout::Changed(branch.to_string())
    } else {
        Checkout::Clean(branch.to_string())
    }
}

pub fn label(directory: &Path, home: Option<&Path>) -> String {
    match home.and_then(|home| directory.strip_prefix(home).ok()) {
        Some(below) if below.as_os_str().is_empty() => "~".to_string(),
        Some(below) => format!("~/{}", below.display()),
        None => directory.display().to_string(),
    }
}

pub fn glyph(agent: Agent, icon: Option<&str>) -> &str {
    icon.unwrap_or(match agent {
        Agent::ClaudeCode => "✻",
        Agent::Codex => ">_",
    })
}

pub fn title(nerd_font: bool) -> &'static str {
    if nerd_font { NERD_TITLE } else { TITLE }
}

pub fn folder(nerd_font: bool) -> &'static str {
    if nerd_font { FOLDER } else { PLAIN_FOLDER }
}

pub fn lines(form: &Form, width: usize, accent: Color) -> Vec<Line<'static>> {
    vec![
        Line::default(),
        directory_row(form, width, accent),
        checkout_row(form, width, accent),
        Line::default(),
        agent_row(form, width, accent),
        Line::default(),
        Line::default(),
        Line::default(),
    ]
}

fn directory_row(form: &Form, width: usize, accent: Color) -> Line<'static> {
    let focused = !form.on_agents;
    let label = if labelled(form, width) {
        DIRECTORY
    } else {
        " "
    };
    let lead = EDGE + columns(label) + 2;
    let mut spans = edge(focused, accent);
    spans.push(Span::raw(format!("{label}{} ", form.folder)));
    let Some(directory) = form.directory else {
        spans.push(Span::raw(NO_DIRECTORY).dim());
        return shown(focused, spans);
    };
    let hinted = focused && width >= lead + NARROWEST_PATH + columns(PICK) + MARGIN + GAP;
    let room = if hinted {
        width - lead - columns(PICK) - MARGIN - GAP
    } else {
        width.saturating_sub(lead + MARGIN)
    };
    let path = fit_end(directory, room);
    let used = lead + columns(&path);
    spans.push(Span::raw(path));
    if hinted {
        let padding = width - MARGIN - columns(PICK) - used;
        spans.push(Span::raw(" ".repeat(padding)));
        spans.push(Span::raw(PICK).dim());
        spans.push(Span::raw(" ".repeat(MARGIN)));
    }
    shown(focused, spans)
}

fn checkout_row(form: &Form, width: usize, accent: Color) -> Line<'static> {
    if form.directory.is_none() {
        return Line::default();
    }
    let said = match form.checkout {
        Checkout::Unknown => "…".to_string(),
        Checkout::Clean(branch) => format!("{branch} · clean"),
        Checkout::Changed(branch) => format!("{branch} · changed"),
        Checkout::NotRepository => "not a git repository".to_string(),
        Checkout::Unreadable => return Line::default(),
    };
    let focused = !form.on_agents;
    let label = if labelled(form, width) {
        DIRECTORY
    } else {
        " "
    };
    let indent = columns(label) + 2;
    let mut spans = edge(focused, accent);
    let room = width.saturating_sub(EDGE + indent + MARGIN);
    spans.push(Span::raw(format!(
        "{}{}",
        " ".repeat(indent),
        fit(&said, room)
    )));
    shown(focused, spans)
}

fn agent_row(form: &Form, width: usize, accent: Color) -> Line<'static> {
    let focused = form.on_agents;
    let label = if labelled(form, width) { AGENT } else { "" };
    let mut spans = edge(focused, accent);
    spans.push(Span::raw(label));
    let mut used = EDGE + columns(label);
    let all = cells(form);
    let fitting = used + spread(&all) <= width;
    let shown_cells = all
        .into_iter()
        .enumerate()
        .filter(|(index, _)| fitting || *index == form.chosen);
    for (place, (index, cell)) in shown_cells.enumerate() {
        if place > 0 {
            spans.push(Span::raw(" "));
            used += 1;
        }
        used += columns(&cell);
        spans.push(if focused && index == form.chosen {
            Span::raw(cell).reversed()
        } else {
            Span::raw(cell)
        });
    }
    if focused && width >= used + GAP + columns(SWITCH) + MARGIN {
        spans.push(Span::raw(
            " ".repeat(width - MARGIN - columns(SWITCH) - used),
        ));
        spans.push(Span::raw(SWITCH).dim());
        spans.push(Span::raw(" ".repeat(MARGIN)));
    }
    shown(focused, spans)
}

fn cells(form: &Form) -> Vec<String> {
    form.agents
        .iter()
        .enumerate()
        .map(|(index, (agent, glyph))| {
            let mark = if index == form.chosen {
                CHOSEN
            } else {
                UNCHOSEN
            };
            format!(" {mark} {glyph} {} ", agent.program())
        })
        .collect()
}

fn spread(cells: &[String]) -> usize {
    cells.iter().map(|cell| columns(cell)).sum::<usize>() + cells.len().saturating_sub(1)
}

fn labelled(form: &Form, width: usize) -> bool {
    EDGE + columns(AGENT) + spread(&cells(form)) <= width
}

fn edge(focused: bool, accent: Color) -> Vec<Span<'static>> {
    let bar = if focused {
        Span::styled(BAR, accent)
    } else {
        Span::raw(" ")
    };
    vec![Span::raw("  "), bar]
}

fn shown(focused: bool, spans: Vec<Span<'static>>) -> Line<'static> {
    if focused {
        Line::from(spans)
    } else {
        Line::from(spans.into_iter().map(Stylize::dim).collect::<Vec<_>>())
    }
}
