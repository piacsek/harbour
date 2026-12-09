use std::path::Path;

use ratatui::style::{Color, Modifier, Style, Stylize};
use ratatui::text::{Line, Span};

use crate::agent::Agent;
use crate::text::{columns, fit, fit_end};

pub const TITLE: &str = " ✦ new session ";
pub const FOOTER: &str = " j k move · ⏎ start · Esc cancel ";
pub const FOLDER: &str = "\u{F024B}";
const MARKER: &str = "❯";
const PLAIN_FOLDER: &str = "▸";
const INDENT: &str = "      ";
const PICK: &str = "l pick ›";
const NO_DIRECTORY: &str = "l pick a directory";
const SWITCH: &str = "h l";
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

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Row {
    Directory,
    Recent(usize),
    Agents,
}

pub struct Form<'a> {
    pub directory: Option<&'a str>,
    pub checkout: &'a Checkout,
    pub recent: &'a [String],
    pub agents: &'a [(Agent, &'a str)],
    pub chosen: usize,
    pub focused: Row,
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

pub fn folder(nerd_font: bool) -> &'static str {
    if nerd_font { FOLDER } else { PLAIN_FOLDER }
}

pub fn lines(form: &Form, width: usize, accent: Color) -> Vec<Line<'static>> {
    let [top, tabs, bottom] = agent_rows(form, width, accent);
    let mut lines = vec![
        Line::default(),
        directory_row(form, width, accent),
        checkout_row(form, width),
    ];
    lines.extend(form.recent.iter().enumerate().map(|(index, path)| {
        recent_row(
            form,
            path,
            form.focused == Row::Recent(index),
            width,
            accent,
        )
    }));
    lines.extend([Line::default(), top, tabs, bottom, Line::default()]);
    lines
}

fn recent_row(
    form: &Form,
    path: &str,
    focused: bool,
    width: usize,
    accent: Color,
) -> Line<'static> {
    let marker = if focused { MARKER } else { " " };
    let room = width.saturating_sub(INDENT.len() + MARGIN);
    Line::from(vec![
        Span::raw("  "),
        Span::styled(marker, accent),
        Span::raw(format!(" {} {}", form.folder, fit_end(path, room))),
    ])
}

fn directory_row(form: &Form, width: usize, accent: Color) -> Line<'static> {
    let focused = form.focused == Row::Directory;
    let marker = if focused { MARKER } else { " " };
    let mut spans = vec![
        Span::raw("  "),
        Span::styled(marker, accent),
        Span::raw(format!(" {} ", form.folder)),
    ];
    let lead = INDENT.len();
    let Some(directory) = form.directory else {
        spans.push(Span::raw(NO_DIRECTORY).dim());
        return Line::from(spans);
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
    Line::from(spans)
}

fn checkout_row(form: &Form, width: usize) -> Line<'static> {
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
    let room = width.saturating_sub(INDENT.len() + MARGIN);
    Line::from(Span::raw(format!("{INDENT}{}", fit(&said, room))).dim())
}

fn agent_rows(form: &Form, width: usize, accent: Color) -> [Line<'static>; 3] {
    let mut top = vec![Span::raw(INDENT)];
    let on_agents = form.focused == Row::Agents;
    let mut tabs = if on_agents {
        vec![
            Span::raw("  "),
            Span::styled(MARKER, accent),
            Span::raw("   "),
        ]
    } else {
        vec![Span::raw(INDENT)]
    };
    let mut bottom = vec![Span::raw(INDENT)];
    let mut used = INDENT.len();
    for (index, (agent, glyph)) in form.agents.iter().enumerate() {
        let name = format!("{glyph} {}", agent.program());
        let inner = columns(&name) + 2;
        if index == form.chosen {
            let rule = "─".repeat(inner);
            top.push(Span::styled(format!("╭{rule}╮"), accent));
            bottom.push(Span::styled(format!("╰{rule}╯"), accent));
            tabs.push(Span::styled("│ ", accent));
            tabs.push(Span::styled(
                name,
                Style::new().add_modifier(Modifier::BOLD),
            ));
            tabs.push(Span::styled(" │", accent));
        } else {
            let blank = " ".repeat(inner + 2);
            top.push(Span::raw(blank.clone()));
            bottom.push(Span::raw(blank));
            tabs.push(Span::raw("  "));
            tabs.push(Span::raw(name).dim());
            tabs.push(Span::raw("  "));
        }
        used += inner + 2;
    }
    if on_agents && width >= used + GAP + columns(SWITCH) + MARGIN {
        tabs.push(Span::raw(
            " ".repeat(width - MARGIN - columns(SWITCH) - used),
        ));
        tabs.push(Span::raw(SWITCH).dim());
        tabs.push(Span::raw(" ".repeat(MARGIN)));
    }
    [trimmed(top), Line::from(tabs), trimmed(bottom)]
}

fn trimmed(mut spans: Vec<Span<'static>>) -> Line<'static> {
    while spans
        .last()
        .is_some_and(|span| span.content.trim().is_empty())
    {
        spans.pop();
    }
    Line::from(spans)
}
