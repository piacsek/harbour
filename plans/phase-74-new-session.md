# Phase 74: starting a session asks where and with which agent in one small window

Issue #278. With Claude Code and Codex both on `PATH`, `n` opens a small `new session` popup:
the directory row (filled in, its branch and `clean` or `changed` read in the background under
it) and the agent row (segmented tabs, the last agent started with chosen). Enter starts the
session; `l` on the directory row opens the directory picker harbour has today. With one agent
on `PATH`, `n` opens the picker as before. The `agent` setting and `HARBOUR_AGENT` go.

## Verified facts

- **`n`** is `App::pick_or_start` (`src/app/key.rs`, and `Action::New` after the prefix in
  `src/app/prefix.rs`): the picker's popup, or a start at once in harbour's directory without a
  picker or when the default fzf is missing; a pick ends in `App::finish_pick`
  (`src/app/mod.rs`), which starts the app's agent there.
- **The agent** is `Config::agent` (`src/config/agent.rs`), from `HARBOUR_AGENT`, the file's
  `agent`, else inferred from the session command (#315); `src/tui.rs` hands it to
  `App::with_agent`, and the remembered sessions of that agent alone (`remembered(agent)`).
- **The session command** is `HARBOUR_SESSION_COMMAND`, the file's `session_command`, else the
  agent's program; `Config::names_sessions` gives it `--session-id` only for Claude Code.
- **`Agent::runs`** compares a program's file name with `claude` or `codex`;
  `tmux::located` finds a bare program on `PATH`, `picker::executable` checks a path.
- **The state folder** is `summary::directory_from_env()`'s parent: `usage/` and `update` sit
  beside `status/`, the folder made 0700 when missing (`src/update.rs`).
- **`src/app/mod.rs` is 699 lines and `src/config.rs` 680**, against the 700-line cap.
- **`src/app/rename.rs`** is the pattern for a popup that takes every key, with its pure drawing
  in `src/rename.rs`.

## Decided

- `session_command` is used only for the agent whose program is the first agent program among
  its words (`Agent::runs`, the way `agent::codex::resume` finds its `codex` word), so a wrapper
  such as `npx codex` or `env ACME=1 claude` runs that agent (review round 1); a `NAME=value`
  word or an option starting with `-` never counts, so `ACME_HOME=/opt/codex` does not (round
  2); a command naming
  neither applies to Claude Code, as today. Otherwise harbour starts the picked agent's own
  program (`claude` or `codex`). A wrapper counts as on `PATH` when its own program resolves.
  `harbour --help` and its pinned copy in `tests/cli.rs` say so.
- `agent` and `HARBOUR_AGENT` are removed. Review round 1 overrode the issue's "refused as an
  unknown key": `agent` in the file, of any type, is accepted and ignored, so a file from an older
  release still opens (as #314 fixed for another key); `harbour config` lists neither and
  `HARBOUR_AGENT` is not read. Round 2: while either is set, `harbour config` prints `agent:
  ignored (the file's agent line, HARBOUR_AGENT); n picks the agent, and session_command runs
  for the agent its words name, else Claude Code`, so a wrapper naming no agent that an old
  `agent = "codex"` pointed at Codex is not silently run as Claude Code unexplained. The inference of #315 goes with them.
- An agent is on `PATH` when the program of the command harbour would run for it resolves: a
  bare name found on `PATH` (`tmux::located`), a path that is an executable file. So a
  `session_command` naming `/opt/acme/bin/claude` counts for Claude Code. Read once at start.
- With no agent on `PATH`, `n` acts as with one: Claude Code, which then fails to start as today.
- The last agent started with is `agent` in the state folder (`~/.local/state/harbour/agent`):
  `claude` or `codex` and a newline, written on each start through `n`, the folder made 0700
  as the others are. Missing, garbled, or naming an agent not on `PATH`: Claude Code when it is
  on `PATH`, else the first agent that is. Read once at start.
- The directory row: the selected card's start directory, else the last directory a session was
  started in during this run, else empty. A path under `HOME` reads `~/...`. Cut from its start
  with `…` when long.
- The git line runs `git --no-optional-locks status --porcelain --branch` in that directory
  (`git` found on `PATH` by the process), on a thread of its own: `…` until it answers, then
  `<branch> · clean` or `<branch> · changed` (any line after the `##` one), `not a git
  repository` when git fails, `detached` as the branch on a detached `HEAD`, nothing when git
  cannot start. Started once per popup opened, except that a read still running for the same
  directory is reused rather than another git started (review round 1: the smallest way to keep
  opening and closing from piling up git processes); nothing waits on it.
- Keys in the popup: `j`, Down, Tab to the agent row; `k`, Up, Shift-Tab to the directory row,
  stopping at the ends. `l` or Right on the directory row opens the picker; on the agent row
  moves the box right; `h` or Left moves it left (nothing on the directory row). Enter starts
  from either row; with no directory it does nothing. Esc closes. Every other key, paste and
  mouse event is swallowed, the prefix too, as in the rename popup.
- The picker opened from the popup starts the chosen agent in the picked directory at once; Esc
  in it comes back to the popup unchanged; a picker that cannot start closes the popup with its
  refusal on the message line; the default fzf missing starts at once in harbour's directory.
- Without `nerd_font`: `✻ claude`, `>_ codex`, and `▸` for the folder, so the focused directory
  row reads `▸ ▸ ~/...`, as the issue lists. With it, the configured `claude_icon` and
  `codex_icon` glyphs and `md-folder` (U+F024B).
- The box: 62 columns by 10 rows, or the screen less 4 columns when narrower; rows that do not
  fit are cut at the bottom. ` ✦ new session ` in its top border, `j k move · ⏎ start · Esc cancel`
  centred in its bottom border, dropped when it does not fit. Hints right-aligned, 2 columns from
  the right, dropped when they do not fit beside the path or the tabs.
- `u` reports Claude Code's usage, run from Claude Code's command; with Codex alone on `PATH` it
  says `Codex has no usage report` (review round 1).
- Enter in the window focuses the new session's pane, as a pick from the picker does (round 1).
- Round 3: a resize that leaves no room closes the window; `l` from the window with no picker
  (or the default fzf missing) focuses the new pane, while `n` with one agent keeps main's
  behaviour of leaving the focus on the sidebar; positions are not saved while Codex's memory
  holds conversations but Codex is not on `PATH`; `not a git repository` shows only when git's
  stderr says so (git run with `LC_ALL=C`), other failures leave the line blank; the `agent`
  note shows once on the message line at start; an option value naming an agent's path is a
  known limit, no option parser.
- After merging #308 (Codex's hook): the hook is asked about and installed only while Codex is
  on `PATH`, with Codex's own command (`command_for`), and `harbour config` prints its hook line
  under the same condition, in place of "under the Codex agent".
- Round 2: paste and mouse reach the picker opened from the window; a key with a modifier other
  than Shift does nothing in the window; on a screen too small for the box (under 3 by 3), `n`
  opens no window rather than one that takes keys unseen; Codex's remembered sessions come back
  only while Codex is on `PATH`, since resuming one needs it.
- Remembered cards of both agents are sorted together by saved position before the cap of 100,
  so a mixed order survives a restart (round 1).
- With no card, the pane border's agent falls back to Claude Code: round 1 asked for the first
  agent on `PATH`, but `shown_agent` is only read side by side, which needs a running card, so
  the fallback is never drawn and was left as it is.
- Remembered sessions: both agents' come back, each from its own folder of the state folder (the
  memory of #303 kept per agent), so removing `agent` loses no Codex conversation.
- The help's `n` row reads `start: directory and agent`; the README key table follows it.
- `--demo` fakes both agents (the demo's fresh session for each) and git (a script printing the
  checkout's branch, always clean), so it never reads the real `PATH` for them.

## States

| State | What the user sees |
| --- | --- |
| Both agents on `PATH` | `n` opens the popup |
| One agent on `PATH` | `n` opens the directory picker, the session runs that agent |
| No agent on `PATH` | as one: the picker, then `Could not start claude: ...` |
| A selected card | its start directory on the directory row |
| No card, a session started earlier in this run | the last start directory |
| No card, nothing started yet | `l pick a directory` dimmed, Enter does nothing |
| The directory is gone | its path; git cannot run there: no git line; Enter refuses `Not a directory` |
| Picker open from the popup | the picker's popup alone |
| Picker cancelled (Esc) | the popup again, rows, focus and agent unchanged |
| Picker picked a directory | the session starts there at once with the chosen agent |
| Picker could not start | the popup closes, the refusal on the message line |
| Default fzf missing | the session starts in harbour's directory with the chosen agent |
| Git info unknown | `…` under the path |
| Git clean | `main · clean` dimmed |
| Git changed | `main · changed` dimmed |
| Not a git repository | `not a git repository` dimmed |
| `git` not on `PATH` | no git line |
| A detached `HEAD` | `detached · clean` |
| Last agent file missing or garbled | Claude Code chosen |
| Last agent not on `PATH` now | the first agent on `PATH` chosen |
| No state folder, or not writable | Claude Code chosen at each start; nothing written |
| Narrow terminal (under 66 columns) | the box the screen less 4 wide, the path cut from its start, hints dropped, the footer dropped when it does not fit |
| Short terminal (under 10 rows) | the box cut at the bottom |
| No `nerd_font` | `✻ claude`, `>_ codex`, `▸` for the folder |
| `nerd_font` on | the configured glyphs and the folder glyph |
| A CJK directory name | measured by display width and cut from its start like any path |

## Outcome

- `n` with Claude Code and Codex both on `PATH` opens the `new session` window
  (`src/new_session.rs` draws it, `src/app/new_session.rs` runs it); with one agent it opens the
  picker as before. The last agent started with is kept in `~/.local/state/harbour/agent`.
- `agent` and `HARBOUR_AGENT` are gone; `Config::command_for` gives each agent its command, and
  both agents' remembered sessions come back, each memory its own.
- `docs/new-session.png` is new; `docs/keys.png` and the rest were rerendered. The accent, icons
  and usage-loading shots now run on a `PATH` of `/usr/bin:/bin`, so a machine with both agents
  installed still shoots them as before.

## Hurdles

- `process` The app module was written before its red run; it was moved aside, a no-op stub showed 37 red tests, then it was restored → none
- `test-seam` Three end-to-end demo tests sent `n` expecting the picker or a start; they now press `l` or Enter in the window → code
- `tooling` The screenshot script ran its non-demo shots on the user's `PATH`, where both agents may be installed, so `n` would open the window there → code
- `review-loop` Round 1 found that a wrapper such as `npx codex` could no longer run Codex and that an old `agent` line would stop harbour from opening, the same upgrade trap #314 fixed → code
- `review-loop` Round 1 found that recalled cards were capped and ordered per agent, losing a mixed order across a restart → code
- `review-loop` Round 2 found the window still swallowing paste and clicks meant for the picker opened from it, and an old `agent` line on a wrapper naming no agent switching to Claude Code without a word → code
- `process` Merging #308 after its review met the removed `agent` setting in its hook's checks, its `harbour config` line, its tests and its guide entries, all moved to "Codex on `PATH`" → code
- `test-seam` The positions left unsaved while Codex's memory is left out are tested in process (`with_a_memory_left_out`); the wiring in `src/tui.rs` that decides it has no test of its own → none
