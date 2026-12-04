pub const ANCHOR: &str = "\u{F0031}";
pub const NEOVIM: &str = "\u{E6AE}";
pub const REPOSITORY: &str = "\u{F401}";
pub const BRANCH: &str = "\u{F418}";
pub const PULL_REQUEST: &str = "\u{F407}";
pub const SUBAGENTS: &str = "\u{F160E}";
pub const TASKS_OPEN: &str = "\u{F08A8}";
pub const TASKS_DONE: &str = "\u{F014E}";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ClaudeIcon {
    Sparkle,
    Clawd,
}

impl ClaudeIcon {
    pub fn name(self) -> &'static str {
        match self {
            ClaudeIcon::Sparkle => "sparkle",
            ClaudeIcon::Clawd => "clawd",
        }
    }

    pub fn glyph(self) -> &'static str {
        match self {
            ClaudeIcon::Sparkle => "\u{F0674}",
            ClaudeIcon::Clawd => "\u{100000} ",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CodexIcon {
    Console,
    Openai,
}

impl CodexIcon {
    pub fn name(self) -> &'static str {
        match self {
            CodexIcon::Console => "console",
            CodexIcon::Openai => "openai",
        }
    }

    pub fn glyph(self) -> &'static str {
        match self {
            CodexIcon::Console => "\u{F07B7}",
            CodexIcon::Openai => "\u{100001} ",
        }
    }
}
