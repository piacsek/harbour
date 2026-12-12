# Phase 77: small Mission Control tiles show a three-line summary

Issue #311, split from #282 (phase 71, #310). A Mission Control tile under 30 columns or 6 rows
shows three lines in place of the session's screen: the title, the state with its time, and the
last tool call read from the transcript. The transcript keeps no tool call today, so this phase
adds it first, for Claude Code transcripts and Codex rollouts alike.

## Verified facts

- **`Transcript::learn`** (`src/transcript.rs`) reads a Claude Code line's title, prompt, branch,
  directory and pull request and never a tool call; `a_tool_call_is_never_read` in
  `tests/transcript/main.rs` pins that. A Codex line goes to `rollout::learn` (`src/rollout.rs`).
  Both fill one `Facts`, which a Codex card drops whole when its rollout is lost, rewritten
  shorter or replaced (`forget_rollout`).
- **A Claude Code tool call** is an `assistant` line whose `message.content` holds items of
  `type` `tool_use`, each with `name` and an `input` object; parallel calls share one line.
  Inputs seen in local transcripts: `Bash` `command`; `Read`, `Edit`, `Write` `file_path`.
- **A Codex tool call** is a `response_item` line. Codex 0.156.1, the only version in the local
  rollouts, writes a `custom_tool_call` named `exec` whose `input` is a script calling
  `tools.<name>(...)`; of 4530 calls, 3753 start `text(await tools.exec_command({cmd:"`, the
  command a JSON string. It also writes `function_call` items with a `name` and `arguments`,
  a JSON object in a string. Codex's protocol also has `function_call` `shell` or
  `exec_command` with `command` (a list of words) or `cmd`, and `custom_tool_call`
  `apply_patch` whose input names each file on a `*** Add File: `, `*** Update File: ` or
  `*** Delete File: ` line; none of these is in the local rollouts.
- **`draw_tile`** (`src/app/mission.rs`) draws a tile's body with `Session::draw_tail`, a
  stopped card's with the pane's message; the zoomed tile with `Session::draw`.
- **`tests/app` screens are 120 by 20**: 9 tiles there are 40 by 6, at the threshold, so the
  tests of a full page keep the screen.
- **`tests/transcript/rollout.rs` is 686 lines and `tests/mission/main.rs` 632**, against the
  700-line cap of `tests/source_size.rs`.

## Decided

- `Facts::tool`, the last tool call: its name and its main input when it has one, each kept to
  the first 4 KiB as the other facts, shown as the name, a space and the input; a later call
  replaces it. Main input:
  a shell call's command, a file tool's path, nothing for others.
  - Claude Code: the last `tool_use` of the line; `Bash` gives `command`; `Read`, `Edit`,
    `Write`, `MultiEdit` give `file_path`; `NotebookEdit` `notebook_path`.
  - Codex `function_call`: its `name`; `cmd`, or `command` (a string, or its words joined by
    spaces) from `arguments` is the command.
  - Codex `custom_tool_call` `exec`: the first `tools.<name>` its script calls, `exec` when none;
    for `exec_command`, the command is the JSON string after `({cmd:`, none when it is written
    another way (a template string, a variable).
  - Codex `custom_tool_call` `apply_patch`: the path on its first file line. Any other custom
    call: its name.
  - Codex's `local_shell_call` is left out: it carries no name, only an older model writes it,
    and no local rollout holds one.
- A tile is small when its outer width is under 30 or its outer height under 6 (the border
  counted), the issue's numbers; the zoomed tile is never small.
- `mission::summary`, a pure function, gives the three lines for the tile's inside width:
  1. the headline's title, cut by `fit`;
  2. the state's dot in its colour, a space, the state in the legend's words (`working`,
     `waiting on you`, `idle`, `exited` with its code in red as the card's `exited 1`,
     `stopped`, `unknown`), then a space and the time in that state dimmed; the time is dropped
     first when the line does not fit, then the word is cut;
  3. the last tool call cleaned to one line (`text::clean`), cut by `fit`, empty with none; a
     file tool's path (Claude Code's file tools, Codex's `apply_patch`) keeps the tool's name and
     is cut from its start, so its end shows (`Edit …acme-api/src/retry.rs`), since Claude Code
     writes `file_path` absolute (review round 1); with no column beside the name the whole call
     is cut by `fit`. `Facts::tool` is a `Tool` (name, input, whether the input is a path) for it.
- Only as many lines as the inside has rows are drawn; idle and exited tiles stay dimmed.
- The demo's transcripts get a tool call each, so a small tile in the demo shows the third line,
  and `scripts/screenshots.sh` shoots `docs/mission-small.png` at 80 by 12.

## States

| What is read | State | What the small tile shows |
| --- | --- | --- |
| Claude Code transcript | missing (not written yet, or its folder unreadable) | title and state; third line empty |
| Claude Code transcript | no tool call yet, or none in its last MiB on a first read | third line empty |
| Claude Code transcript | a tool call appended between reads | the newer call within the 500 ms read |
| Claude Code transcript | a tool line over a MiB, or not JSON | skipped; the last good call stays |
| Claude Code transcript | `input` missing or not an object, or the main input not a string | the name alone |
| Claude Code transcript | rewritten shorter, or moved to another project folder | read again from its tail; the last call stays until a newer one |
| Claude Code transcript | shared by two harbours | each reads it alone, both show the same call |
| Codex rollout | not found yet | third line empty |
| Codex rollout | lost, rewritten shorter or replaced by a newer one | facts dropped: third line empty until a call is read again |
| Codex rollout | `arguments` not JSON, or the script's command not a JSON string | the name alone |
| Codex rollout | taken by the wrong card in a shared directory | that rollout's call (the known limit on ties by directory and time) |
| Registry or rollout turn | no state yet | `· unknown` |
| Session | exited with a code | `○ exited 1` in red, its time since the exit |
| Card | stopped | `○ stopped`; third line empty, since a stopped card reads no transcript |
| Tile | 30 by 6 or more | the screen, as before |
| Tile | 29 columns, or 5 rows | the three lines |
| Tile | 4 rows (inside 2) | title and state |
| Tile | 3 rows (inside 1) | the title alone |
| Tile | 2 rows or 2 columns (no inside) | the border alone |
| Tile | 3 columns (inside 1) | each line cut to `…`, the dot alone on the second |
| Title | CJK, wider than the inside | cut by display columns, a wide character that does not fit left out before `…` |
| Tool call | a command with line breaks or control characters | folded to one line, cleaned |

## Tasks

1. Claude Code tool calls into `Facts::tool` (`tests/transcript/tools.rs`, replacing
   `a_tool_call_is_never_read`).
2. Codex tool calls into `Facts::tool` (`tests/transcript/tools.rs`).
3. `mission::summary` and `mission::small` (`tests/mission/summary.rs`).
4. The app draws the summary in small tiles (`tests/app/mission_small.rs`), one end-to-end test
   (`tests/e2e/mission.rs`).
5. The demo's tool calls, `docs/mission-small.png`, `src/AGENTS.md`, `tests/AGENTS.md`, the
   fragment.

## Outcome

- Claude Code transcripts and Codex rollouts keep their last tool call (`Facts::tool`): the
  tool's name, then its command or path when it has one.
- A Mission Control tile under 30 columns or 6 rows, outside the zoom, shows its title, its
  state with its time and its last tool call in place of the session's screen; a stopped card's
  third line stays empty, since a stopped card reads no transcript.
- The demo's sessions each ran a tool last; `docs/mission-small.png` shows the demo's tiles at
  80 by 17.
- Review round 1: one finding, fixed in one commit: Claude Code writes `file_path` absolute, so
  cutting the call from its end lost the file name; a path now keeps the tool's name and is cut
  from its start, and `Facts::tool` became a `Tool` holding the name, the input and whether the
  input is a path. Round 2 was clean.

## Hurdles

- `api-shape` Codex 0.156.1 writes every tool call as a script inside one `exec` custom call, not the `shell` function call of its protocol, so the name and command come from the script's first `tools.` call → code
- `review-loop` Round 1 found a file tool's absolute path cut from its end, losing the file name in a small tile; the demo's relative paths had hidden it → code
