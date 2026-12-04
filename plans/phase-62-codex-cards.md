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
  `sessions/`, no registry (`registry` returns an `Option`), no naming argument, resumed as
  `codex resume <id>` (unused until #275), an argument that picks a conversation `resume` or
  `fork`, no usage report, tasks or subagents.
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
  the newest `rollout-*.jsonl` in the newest two day folders, created (else modified) no earlier
  than 2 s before the card started, whose first line is a `session_meta` with a `cwd` naming the
  card's directory (both canonicalized) and a `source` of `cli` or none, and not already followed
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
| `sessions/` and its day folders | the card stays `·`, searched again every 5 s | a new day folder after midnight is among the newest two | every Codex session on the machine writes there, so the search needs the directory, the start time and `source` |
| the rollout file | not written until Codex saves its first turn: `·` until then | appended: read from the offset; truncated: read again from the start; removed: lost, searched again | two Codex cards in one directory: each takes the newest rollout no other card follows, so the second card waits for its own; a `codex exec` run from elsewhere in the same directory (`source` `exec`) is skipped |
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

## Hurdles
