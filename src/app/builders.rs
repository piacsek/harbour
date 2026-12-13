use std::path::PathBuf;
use std::time::Duration;

use ratatui::style::Color;

use super::App;
use crate::agent::Agent;
use crate::card::{Layout, Sidebar};
use crate::demo;
use crate::editor::{EditorDir, Program};
use crate::facts::Colors;
use crate::follow::{Follow, Mover};
use crate::handoff::Listener;
use crate::icons::{ClaudeIcon, CodexIcon};
use crate::keymap::Keymap;
use crate::picker::Picker;
use crate::session::Transport;
use crate::summary::Summary;
use crate::tmux::Tmux;

impl App {
    pub fn with_hangup_grace(mut self, grace: Duration) -> App {
        self.hangup_grace = grace;
        self
    }

    pub fn with_transport(mut self, transport: Transport) -> App {
        self.transport = transport;
        self
    }

    pub fn with_home(mut self, home: PathBuf) -> App {
        self.home = home;
        self
    }

    pub fn with_picker(mut self, picker: Picker) -> App {
        self.picker = Some(picker);
        self
    }

    pub fn with_keymap(mut self, keymap: Keymap) -> App {
        self.keymap = keymap;
        self
    }

    pub fn with_accent(mut self, accent: Color) -> App {
        self.accent = accent;
        self
    }

    pub fn with_colors(mut self, colors: Colors) -> App {
        self.cards = Sidebar::with_colors(colors);
        self.colors = colors;
        self
    }

    pub fn with_layout(mut self, layout: Layout) -> App {
        self.layout = layout;
        self
    }

    pub fn with_nerd_font(mut self) -> App {
        self.nerd_font = true;
        self
    }

    pub fn without_hints(mut self) -> App {
        self.hints = false;
        self
    }

    pub fn with_claude_icon(mut self, icon: ClaudeIcon) -> App {
        self.claude_icon = icon;
        self
    }

    pub fn with_codex_icon(mut self, icon: CodexIcon) -> App {
        self.codex_icon = icon;
        self
    }

    pub fn with_editor_dir(mut self, editor_dir: EditorDir) -> App {
        self.editor_dir = editor_dir;
        self
    }

    pub fn with_sidebar_width(mut self, width: u16) -> App {
        self.sidebar_width = Some(width);
        self
    }

    pub fn with_editor(mut self, editor: Program) -> App {
        self.editor = Some(editor);
        self
    }

    pub fn with_registry(mut self, dir: PathBuf) -> App {
        self.registry = Some(dir);
        self
    }

    pub fn with_transcripts(mut self, projects: PathBuf) -> App {
        self.transcripts = Some(projects);
        self
    }

    pub fn naming_sessions(mut self) -> App {
        self.naming = true;
        self
    }

    pub fn with_summary(mut self, summary: Summary) -> App {
        self.summary = Some(summary);
        self
    }

    pub fn with_handoff(mut self, listener: Listener) -> App {
        self.handoff = Some(listener);
        self
    }

    pub fn with_tmux(mut self, tmux: Tmux) -> App {
        self.tmux = Some(tmux);
        self
    }

    pub fn with_mover(mut self, mover: Mover) -> App {
        self.follow = Some(Follow::new(mover));
        self
    }

    pub fn demo(registry: PathBuf) -> App {
        let mut app = App::new(demo::fresh())
            .with_home(demo::checkout(&registry, "acme-api", "main"))
            .with_registry(registry.clone())
            .with_transcripts(Agent::ClaudeCode.transcripts(&registry))
            .with_rollouts(demo::rollouts(&registry))
            .with_picker(demo::picker())
            .with_editor(demo::editor())
            .with_usage(demo::usage())
            .with_usage_place(Some(registry.join("usage")))
            .with_memory(demo::stopped(&registry))
            .with_agents(vec![
                (Agent::ClaudeCode, demo::fresh()),
                (Agent::Codex, demo::fresh()),
            ])
            .with_git(demo::git());
        app.start_with(&demo::working(&registry));
        app.start_with(&demo::blocked(&registry));
        app.start_with(&demo::idle(&registry));
        app.start_in(
            &demo::failed(),
            &demo::checkout(&registry, "acme-web", "main"),
        );
        app.start_in(
            &demo::unknown(),
            &demo::checkout(&registry, "acme-infra", "tidy-dns"),
        );
        app.start_as(
            Agent::Codex,
            &demo::codex(&registry),
            &demo::checkout(&registry, "acme-cli", "json-output"),
        );
        app.selected = 0;
        app
    }
}
