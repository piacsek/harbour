# Phase 62: Codex sessions show in the sidebar with their title, directory and state

Harbour runs Claude Code only. With `HARBOUR_AGENT=codex` (or `agent = "codex"` in the file), `n`
starts Codex instead, and its card shows a title, a directory, a branch and a dot read from the
session's rollout file (#273). Phase 60 put everything Claude-specific behind `Agent`; this phase
adds `Agent::Codex` and the reader of its rollouts.

## Verified facts

- **Codex writes one rollout per session** under `$CODEX_HOME` (else `~/.codex`)
  `sessions/YYYY/MM/DD/rollout-<local date>T<hh-mm-ss>-<uuid>.jsonl`: the folders and the name
  carry the local time (seen in local rollouts' structure: a name's hour differs from its
  `session_meta` timestamp's UTC hour by the local offset), so harbour never computes the date: it
  lists the newest two day folders by name.
- **Field names confirmed**, by reading only the `type` names and the key names of local
  rollouts (`jq` over `keys`, no value printed), never their content:
  - each line is an object with `type`, `timestamp` and `payload`;
  - the first line's `type` is `session_meta`; its `payload` has `cwd` (a string), `id`,
    `source` (`cli` for the interactive TUI), `originator` and `git` (`branch`,
    `commit_hash`, `repository_url`), `git` a JSON `null` outside a repository;
  - `turn_context` lines have a `payload.cwd`;
  - `event_msg` lines have `payload.type`: `task_started`, `task_complete`, `turn_aborted`,
    `item_completed`, `token_count`, `thread_settings_applied`;
  - the user's message is an `event_msg` `item_completed` whose `payload.item.type` is
    `UserMessage` and whose `payload.item.content` is an array of objects with `type` `text` and
    a `text` string. The `response_item` lines with `role` `user` also carry the instructions
    Codex injects, so they are not read.
  - Not seen locally, so not read: an `event_msg` `user_message` (older Codex versions), and any
    approval request event (so no Codex card is ever blocked, `◉`).
- **A rollout's first line is about 22 KiB** (its `session_meta` carries Codex's instructions;
  measured with `head -1 | wc -c` over local rollouts), so the search reads up to 256 KiB of it.
- **Codex has no flag to name a session** (`codex --help`), so harbour cannot point it at a
  file; it finds the file instead, by the directory the session started in.
- **The cards read every 500 ms** (`READ_EVERY`), a transcript is looked for again every 5 s
  until found (`SEARCH_EVERY`), and `Transcript` already reads a JSON-lines file incrementally
  from an offset, so the rollout reuses it with its own search and its own fields.
- **The pane border is the only place `claude` is drawn** (`src/tabs.rs`, through
  `src/app/draw.rs` and `src/app/side.rs`); a card shows no agent name, so only the borders
  change.

## Decided

- `Agent::Codex`: program `codex`, name `Codex`, home `CODEX_HOME`, else `~/.codex`, transcripts
  `sessions/`, no usage report or subagents. What only Claude Code has (registry, file names,
  naming, resuming, tasks) moved to `agent::claude` in review: Codex arms nothing reached were
  dead code until #275 needs them.
- `Agent::names_sessions`: Claude Code yes, Codex no; `Config::names_sessions` asks the
  configured agent.
- The configured agent: `HARBOUR_AGENT` when set and not empty, else the file's `agent`, else
  `claude`; `claude` or `codex`, anything else refused naming the value, as
  `HARBOUR_AGENT: "acme" is not an agent; expected "claude" or "codex"` or
  `<file>:<line>: agent: ...`. The default `session_command` is the agent's program.
- `codex_icon`: `"console"` (U+F07B7, the default) or `"openai"` (U+100001 and a space, as
  `"clawd"` draws U+100000 and a space), from the file only. `harbour config` lists `agent`
  (after `session_command`, with its source) and `codex_icon` (after `claude_icon`).
- **One agent a card.** Each card keeps the agent it started with (`Entry.agent`), the app the
  configured one for `n`; the demo shows a Codex card beside Claude Code's, and the pane border
  names the selected card's agent with its glyph.
- **A Codex card reads its rollout through `Transcript`**: `Transcript::rollout` searches for
  the oldest `rollout-*.jsonl` in the newest two day folders, created (else modified) no earlier
  than 50 ms before the card started, whose first line is a `session_meta` with a `cwd` naming the
  card's directory (both canonicalized) and a `source` of `"cli"` or none, and not already followed
  by another card. Once found it is read like a transcript: the first user message is the title,
  the latest the prompt (line 2, as for Claude Code), `cwd` the directory (the session's, then
  each turn's), `git.branch` the branch.
- **The dot**: unknown (`·`) until the rollout is found, then idle, working after
  `task_started`, idle again after `task_complete` or `turn_aborted`, exited when the program
  exits. Its time counts from when harbour saw the change.
- **No memory under Codex**: the remembered sessions are Claude Code's, so `tui` hands the app
  its memory only when the agent is Claude Code; Codex cards are never remembered (#275 resumes
  them).
- **Usage**: an agent with no usage report refuses `u` with `Codex has no usage report`.

## States of what harbour reads

| Read | Missing | Changed in between | Shared |
| --- | --- | --- | --- |
| `HARBOUR_AGENT` | the file's `agent`, else `claude` | read once at start; a change shows at the next start | the variable wins over the file, as `HARBOUR_EDITOR` |
| `agent`, `codex_icon` in the file | the defaults, `claude` and `console` | read once at start | n/a |
| `CODEX_HOME`, `HOME` | neither: no rollout is ever found, the Codex card stays `·` with its folder's name | read once at start | an empty `CODEX_HOME` is ignored, as an empty `CLAUDE_CONFIG_DIR` |
| `sessions/` and its day folders | the card stays `·`, searched again at each read (500 ms) | a new day folder after midnight is among the newest two | every Codex session on the machine writes there, so the search needs the directory, the start time and `source` |
| the rollout file | not written until Codex saves its first turn: `·` until then | appended: read from the offset; truncated: read again from the start; removed: lost, searched again | two Codex cards in one directory: cards are read in start order and each takes the oldest rollout created after it started that no other card follows; a `codex exec` run from elsewhere in the same directory (`source` `exec`) is skipped |
| `session_meta` line | a first line of another type, or not JSON: the file is skipped | written once | n/a |
| `cwd` in it | the file is skipped | `turn_context` updates the directory, which moves the editor and the place as for Claude Code | a symlinked or `/private` path matches by its canonical path |
| `git.branch` | `null` outside a repository: no branch, the place from the folder | read once, from the first line | n/a |
| `UserMessage` items | no title: the card keeps its folder's name | the first stays the title, the latest is the prompt | n/a |
| `task_started`, `task_complete`, `turn_aborted` | idle once found | each line moves the dot; the latest line read wins | n/a |
| a rollout longer than 1 MiB when first read | read from its last MiB, so the title may be missing | n/a | n/a |

## Drawn text

| Case | Pane border |
| --- | --- |
| Codex, `nerd_font` off | `codex \| nvim: <dir>` |
| Codex, `nerd_font` on, `console` | `󰞷 codex \|  nvim: <dir>` |
| Codex, `nerd_font` on, `openai` | U+100001, two spaces, `codex`, as `clawd` |
| the narrowest sidebar (15 columns), the pane beside it | the border fits as for `claude`: the directory goes first, then both glyphs, never a glyph without its name |
| a CJK title (`日本語のテスト`) from the first user message | the card cuts it by display width as any title (`src/text.rs`) |
| a CJK directory | cut from its start by display width, `codex` kept whole |

## Outcome

### What shipped

- `Agent::Codex` (`tests/agent.rs`); `agent`, `HARBOUR_AGENT` and `codex_icon` in the config and
  in `harbour config` (`tests/config/agent.rs`, `tests/config/command.rs`); `src/rollout.rs` and
  `Transcript::rollout` (`tests/transcript/rollout.rs`); the app reading Codex cards, `codex` on
  the borders, the usage refusal and the demo's Codex card (`tests/app/codex.rs`, `tests/tabs.rs`,
  `tests/demo.rs`); the wiring in `src/tui.rs` and the demo end to end (`tests/e2e/cards.rs`,
  `tests/e2e/config.rs`); `--help` names `agent`, `HARBOUR_AGENT` and `codex_icon`
  (`tests/cli.rs`). `docs/details.png` rerendered with the demo's Codex card.
- Red runs: each new test target first failed to compile (no `Agent::Codex`, `Config::agent`,
  `Transcript::rollout`, `tabs::named`); a Codex app test, the usage refusal and the help text
  failed on their assertions. Tests green on their first run were made red by breaking the code
  they cover, then restored: the `source` filter and the skipped rollouts (`tests/transcript`),
  the unknown dot and the border's agent (`tests/app/codex.rs`), the followed rollouts of two
  cards, the demo's rollouts folder and its `task_started` line, the `codex_icon` and memory
  wiring in `src/tui.rs` (`tests/e2e`).
- `kind: feat` fragment.

### Decided while building

- Each card keeps its agent, so the demo shows a Codex card beside Claude Code's; the border names
  the selected card's agent.
- A card shows no agent name today, so only the pane border and the side-by-side borders change.
- The latest user message is the card's prompt (line 2), as `last-prompt` is for Claude Code.
- A found rollout with no turn yet is idle; `turn_aborted` (Esc in Codex) ends a turn as
  `task_complete` does.
- A rollout is looked for at every read (500 ms) until found, not every 5 s as a transcript is:
  at 5 s the demo's Codex card was still `·` when the screenshot was taken, and a new Codex card
  would sit unknown that long. The search lists two day folders and opens only files newer than
  the card.
- The demo's and the test fixture's rollouts go in a fixed day folder (`2026/12/04`): the folder
  only has to be the newest, and the end-to-end `PATH` has no `date`.
- Recalled cards take the app's agent; the memory is handed over only under Claude Code, so a
  Codex harbour shows no stopped card (#275 remembers Codex sessions).

- Review round 1: no `codex` flag, variable or `session_meta` field (checked in `codex --help`
  and the `session_meta` keys) lets harbour name a session, so cards are read in start order and
  each takes the oldest fresh rollout, with 50 ms of slack for Linux's coarse file clock instead of 2 s; what stays ambiguous is in
  [known limits](../docs/known-limits.md). A non-string `source` (a sub-agent or review run) is
  skipped. A `session_command` running the other agent's program is refused naming both
  settings. A lost or shortened rollout drops its facts and turn. A file that fails the match is
  not read again until its size or modification time changes.

- Review round 2: a card alone in its directory moves to a newer rollout there (`/new`, a
  resume inside it); two cards sharing a directory keep theirs, since harbour cannot tell whose
  new rollout it is. Without a file creation time a rollout is born at its `session_meta`
  `timestamp` (UTC), never at its modification time. A whole first line that fails the match is
  rejected for good. `--help` lists `HARBOUR_AGENT` among the variables that outrank the file.
- Review round 3, the last allowed, found no must; its three should findings became #300 (a
  removed card's or an old conversation's rollout taken), #301 (a switch to a rollout over
  1 MiB loses its title, branch and folder) and #302 (a resume that writes no new rollout is
  not followed).

## Hurdles

- `test-seam` the end-to-end `PATH` holds only a few tools, so a fixture calling `date` wrote
  nothing and the demo's Codex card stayed unknown → code
- `test-seam` two fake Codex sessions numbered themselves from one file and raced to the same
  number; `mkdir` made the numbering atomic → none
- `ci` with no slack, Linux CI never found a rollout written right after its card started:
  the file clock is coarse and stamps it a few ms before the card's start; a 50 ms slack fixed
  it, and the in-process test spaces its two rollouts past a tick → code
- `test-seam` three demo end-to-end tests still counted the demo before its Codex card and
  passed on macOS only by reading the screen before the card was found → code
- `review-loop` following newer rollouts first let the earlier of two cards in one directory
  take the later card's rollout; switching is now only for a card alone in its directory → code
