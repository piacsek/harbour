pub(super) const COMMANDS: &[(&str, &str)] = &[
    (
        "(no command)",
        "on a terminal, the sidebar of sessions beside a live pane",
    ),
    ("--demo", "the same with made-up sessions, no agent needed"),
    (
        "status",
        "one line of session counts, for the tmux status line",
    ),
    ("log", "print the newest log file's path"),
    ("config", "print each setting and where it comes from"),
    (
        "edit <file>",
        "open a file in the editor of the session that holds it",
    ),
    ("changelog", "print what each release changed"),
    (
        "help [word]",
        "this page, a topic, or every entry mentioning a word",
    ),
    ("--version", "print the version"),
];

pub(super) const KEY_NOTES: &[(&str, &str)] = &[
    ("C-/ C-/", "pressed again, back to where it started"),
    (
        "J K",
        "within its repository's group; on a group's first card, the whole group",
    ),
    (
        "C-h",
        "C-Backspace acts as C-h; in Neovim, C-h goes back only from the leftmost \
         window, in normal mode",
    ),
    (
        "C-/ \\",
        "Claude Code on the left and its editor on the right, each in half the \
         terminal, and back; C-l and C-h move between the halves; narrower than 120 \
         columns, the focused half fills the screen until the terminal widens",
    ),
    (
        "C-/ { }",
        "put Claude Code in the left or the right half; swapped, Neovim gives up C-l \
         only from its rightmost window",
    ),
    (
        "C-/ - =",
        "2 columns at a time, from 15 columns to half the terminal, until harbour quits",
    ),
    (
        "C-/ s",
        "lists every session in fzf, and Enter jumps to the one picked; with a picker \
         other than fzf it says so",
    ),
    (
        "C-/ r",
        "type a title in the popup, Enter saves it, Esc cancels, and an empty title \
         brings back Claude Code's",
    ),
    ("C-/ ?", "the keys, and what the dots mean"),
    (
        "C-c",
        "in the sidebar, quits as C-/ q does, asking while a session runs, and C-c \
         again says yes when nothing is unsaved; in a pane, C-c goes to the program",
    ),
    (
        "C-z",
        "never sent to a session's programs: none can suspend itself",
    ),
];

pub(super) type Setting = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static [&'static str],
);

pub(super) const PROGRAM: &str = "[program, args]";
pub(super) const COLOUR: &str = "colour, #rrggbb";
pub(super) const BOOLEAN: &str = "true, false";

pub(super) const SETTINGS: &[Setting] = &[
    (
        "editor",
        PROGRAM,
        "[\"nvim\"]",
        "HARBOUR_EDITOR",
        &["the program, then its arguments: the editor C-l opens"],
    ),
    (
        "editor_dir",
        "root, exact, mirror",
        "\"root\"",
        "",
        &["where C-l opens the editor: see harbour help editor"],
    ),
    (
        "picker",
        PROGRAM,
        "[\"fzf\"]",
        "HARBOUR_DIR_PICKER",
        &["the directory picker of n: see harbour help sessions"],
    ),
    (
        "picker_list",
        PROGRAM,
        "built in",
        "",
        &[
            "prints the directories the picker lists after the one harbour was \
           opened in",
        ],
    ),
    (
        "session_command",
        PROGRAM,
        "[\"claude\"]",
        "HARBOUR_SESSION_COMMAND",
        &[
            "runs for the first agent among its words, claude or codex, so a wrapper \
           such as npx codex runs Codex; one naming neither runs for Claude Code, \
           and the other agent runs its own program",
        ],
    ),
    ("sidebar_width", "columns", "a third", "", &[]),
    ("accent", COLOUR, "\"cyan\"", "", &[]),
    (
        "nerd_font",
        BOOLEAN,
        "false",
        "",
        &["true draws Nerd Font icons"],
    ),
    (
        "claude_icon",
        "sparkle, clawd",
        "\"sparkle\"",
        "",
        &[
            "the glyph before claude with nerd_font on; \"clawd\" is U+100000, which \
             only a font of your own draws; in Ghostty, map it with",
            "font-codepoint-map = U+100000=<font family>",
        ],
    ),
    (
        "codex_icon",
        "console, openai",
        "\"console\"",
        "",
        &[
            "the glyph before codex with nerd_font on; \"openai\" is U+100001, mapped \
           the same way",
        ],
    ),
    (
        "hints",
        BOOLEAN,
        "true",
        "",
        &["false hides the most-used keys under the cards"],
    ),
    (
        "check_updates",
        BOOLEAN,
        "true",
        "",
        &[
            "false stops harbour asking GitHub, at most once a day, whether a newer \
           release is out; one shows as v<version> with an arrow on the sidebar",
        ],
    ),
    (
        "prefix",
        "C-<key>, C-Space",
        "\"C-/\"",
        "HARBOUR_PREFIX",
        &[
            "C-] or C-Space, for one; a C-; prefix needs what harbour help terminal \
           says",
        ],
    ),
    (
        "tidy_after",
        "<n>h, off",
        "\"6h\"",
        "HARBOUR_TIDY_AFTER",
        &["a card that has not run this long is removed: see harbour help sessions"],
    ),
    (
        "colors",
        "",
        "",
        "",
        &["a [colors] table: each fact's colour on the cards"],
    ),
    (
        "colors.repository",
        COLOUR,
        "\"blue\"",
        "",
        &["in the zoomed headline and Mission Control"],
    ),
    ("colors.branch", COLOUR, "\"magenta\"", "", &[]),
    ("colors.pull_request", COLOUR, "\"cyan\"", "", &[]),
    (
        "keys",
        "",
        "",
        "",
        &[
            "a [keys] table moves an action to another key, or to none, as zoom = \"f\" \
           or usage = \"none\"",
        ],
    ),
];

pub(super) const LOG: Setting = (
    "log",
    "on, off, 0",
    "on",
    "HARBOUR_LOG",
    &[
        "from the environment only, where off or 0 turns it off: a private log of \
         what harbour saw and decided, never what was typed, pasted or printed; one \
         file a run under its state folder, removed after 7 days; harbour log prints \
         the newest one's path:",
        "tail -f \"$(harbour log)\"",
    ],
);

pub(super) const FILE: &[&str] = &[
    "$XDG_CONFIG_HOME/harbour/config.toml when set, else ~/.config/harbour/config.toml; \
     harbour config prints each setting and where it comes from",
    "a variable in the environment column outranks the file's line; the other settings \
     are read from the file only",
];

pub(super) type Note = (&'static str, &'static [&'static str]);

pub(super) const SESSIONS: &[Note] = &[
    (
        "n",
        &[
            "with claude and codex both on PATH, a new session window: the directory \
           (the selected card's) and the agent (the last one started); j and k move \
           between the rows, l picks another directory, h and l switch the agent, \
           Enter starts",
        ],
    ),
    (
        "picker",
        &[
            "fzf over the directory harbour was opened in, zoxide's list, the \
             directories Claude Code ran in, newest first, and the subdirectories, or \
             over what picker_list prints in place of all but the first",
            "in fzf, ctrl-o opens the typed text as a path, as its header says: ~/ is \
             the home directory, a relative path starts where harbour was opened",
            "HARBOUR_DIR_PICKER names another picker",
        ],
    ),
    (
        "x",
        &[
            "ends a running session after asking and keeps its card, marked exited; on \
           a card that ended, removes it",
        ],
    ),
    (
        "X",
        &[
            "ends a running session the same way and removes its card; on a card that \
           ended, removes it",
        ],
    ),
    (
        "tidy_after",
        &[
            "a card that has not run for tidy_after (\"6h\" by default, or \"off\"; \
           HARBOUR_TIDY_AFTER outranks the file) is removed the same way",
        ],
    ),
    (
        "cards",
        &[
            "the cards of one repository sit together under its name; J and K move a \
           card within its group, and on a group's first card the whole group",
        ],
    ),
];

pub(super) const EDITOR: &[Note] = &[
    (
        "C-l",
        &[
            "opens nvim at Claude Code's repository root, or with editor_dir = \
             \"exact\" in the folder the session started in; with \"mirror\" there \
             too, unless Claude Code is in another checkout of the same repository \
             (a git worktree, say): then in that folder of it, or at its root when it \
             lacks the folder, and at Claude Code's repository root once that folder \
             is gone",
            "HARBOUR_EDITOR names another editor",
        ],
    ),
    (
        "edit <file>",
        &[
            "opens the file in the Neovim editor of the harbour session whose \
           repository or worktree holds it (with editor_dir = \"exact\" or \
           \"mirror\", the folder C-l opens in), selects that session and shows the \
           editor",
        ],
    ),
    (
        "edit -- <file>",
        &["the same, for a file whose name starts with -"],
    ),
    ("exits 0", &["harbour took the file"]),
    (
        "exits 3",
        &[
            "no harbour runs or answers, no session holds the file, or the Neovim \
           harbour started did not answer in time or exited: open it yourself",
        ],
    ),
    (
        "exits 2",
        &[
            "harbour or Neovim refused it, or harbour went silent once it had the file \
           (it may still open it)",
        ],
    ),
    ("exits 1", &["a usage error"]),
];

pub(super) const TMUX: &[Note] = &[
    (
        "status",
        &[
            "harbour status prints how many sessions of every running harbour are \
             blocked, working, idle or unknown; put #(harbour status) in tmux's \
             status-right, for example",
            "set -g status-right '#(harbour status) %H:%M'",
            "and raise status-right-length if the counts are cut off",
        ],
    ),
    (
        "Shift-Enter",
        &[
            "a newline under tmux with extended-keys on, else Alt-Enter",
            "a terminal tmux does not know (Ghostty for one) also needs this line in \
             tmux.conf, with its TERM outside tmux before the colon; then tmux \
             source-file ~/.tmux.conf, detach and attach again:",
            "set -as terminal-features 'xterm-ghostty:extkeys'",
        ],
    ),
    (
        "navigator",
        &[
            "with vim-tmux-navigator, add harbour to the processes it sends C-h, C-j, \
           C-k and C-l to",
        ],
    ),
    (
        "C-j C-k",
        &[
            "when tmux binds C-j and C-k itself, as vim-tmux-navigator does, C-j and \
           C-k from the sidebar and Claude Code move to the pane below or above \
           harbour, when there is one",
        ],
    ),
    (
        "splits",
        &[
            "splits and popups opened at #{pane_current_path} follow the selected \
           session when harbour is typed at a shell prompt, or when a pane command \
           or a wrapper script ends with exec harbour",
        ],
    ),
];

pub(super) const TERMINAL: &[Note] = &[
    ("C-/", &["most terminals send C-/ as C-_, the same key"]),
    (
        "C-;",
        &[
            "a C-; prefix needs a terminal that reports extended keys (xterm's \
           modifyOtherKeys), else C-; arrives as a plain ; and the prefix never \
           opens; under tmux, it also needs extended-keys on, and the extkeys line \
           of harbour help tmux for a terminal tmux does not know",
        ],
    ),
    (
        "C-/ C-z",
        &[
            "Ctrl may stay held for the key after the prefix: C-/ C-z acts as C-/ z; a \
           digit with Ctrl held needs a terminal that reports extended keys",
        ],
    ),
];
