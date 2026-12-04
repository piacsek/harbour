# Phase 69: Mission Control tiles show the agent's work instead of Claude Code's input box

A tile showed a session's last rows (phase 63), and on a Claude Code session those are its own
input box and status line, so every tile ended on the same empty prompt. A Claude Code tile now
ends on the rows just above that box (#286).

## Verified facts

- **A tile's body is `Session::draw_tail`** (`src/session.rs`): the shown screen's rows up to
  the last holding text, as many as the tile holds counted from there, read under the session's
  lock from the screen `shown` gives (a held synchronized frame included).
- **A zoomed tile draws with `Session::draw`** (phase 67), the whole screen, never through
  `draw_tail`.
- **Each card knows its agent** (`Entry::agent`, `Agent::ClaudeCode` or `Agent::Codex`).
- **Claude Code draws its input box inline, under the conversation**: a bordered row whose
  text starts with its prompt (`>`, or `❯`), the border above it either a rounded box's top
  (`╭───╮`) or a full rule (`────`), then the box's bottom border and its status lines under it.
- **The demo's Claude Code fixtures draw no input box** (`src/demo.rs`), so the demo's tiles and
  `docs/mission-control.png` do not change.
- `src/agent*` is another builder's (#303), so the box's shape lives with Mission Control's pure
  parts, `src/mission.rs`.

## Decided

- The issue's: on a Claude Code session, the tile ends on the rows just above the input box;
  with no box found, or any other agent, the screen's last rows as before; a zoomed session is
  never cropped.
- Mine: the box is found from the bottom up: the lowest row that is a top border (its text,
  trimmed, `╭` then `─` then `╮`, or made only of `─`) with a prompt row right under it (its
  text, trimmed and without a leading `│`, starting with `>`, `❯`, `!` for bash mode or `#` for
  memory mode). The tile then shows the rows above that border, up to the last holding text, as
  phase 63 decided for the whole screen.
- Mine, after review round 1: a waiting Claude Code replaces the box with its permission prompt,
  and an older rule above a `>` line of tool output looked like a box. A pair counts only when
  the top border spans at least 3/4 of the screen's width, a bottom border as wide (`╰` then
  `─` then `╯`, or `─` alone) follows below the prompt, and at most 4 rows holding text sit
  under that bottom border (Claude Code's status lines).
- Mine, after review round 2: the bottom border is the first rule or blank row after the prompt,
  so a later dialog's rule never closes a `>` line of tool output; a typed blank line in a ruled
  box makes the tile fall back to the last rows.
- Mine: a box cut by the screen's top (its top border scrolled off) is not found, so the tile
  falls back to the last rows; cropping above it would leave the tile empty.
- Mine: a box found on the screen's first rows leaves the tile empty: nothing was drawn above it.

### States

| Session | Screen | Tile body |
| --- | --- | --- |
| Claude Code | work, then the input box and its status lines | the rows above the box, up to the last with text |
| Claude Code | no input box (a permission prompt, a crash) | the last rows, as before |
| Claude Code | a rule and a `>` line in tool output above a permission prompt | the last rows, as before |
| Claude Code | a narrow rule, no bottom border, or over 4 rows under the box | the last rows, as before |
| Claude Code | the box cut by the screen's top | the last rows, as before |
| Claude Code | the box on the first rows | empty |
| Codex or another agent | anything, a box too | the last rows, as before |
| any, zoomed | anything | the whole screen, as before |
| stopped card | no session | the pane's message, as before |

What it reads is the session's own screen, in memory: nothing outside harbour. The crop is by
rows only: columns, wide characters (a CJK title in the box included) and the narrowest layout
are drawn as phase 63 draws them; no sidebar shows in Mission Control.

## Tasks

1. `mission::input_box`, pure: the first row of Claude Code's input box, or none.
2. `Session::draw_tail` takes where to stop: the rows above it, up to the last with text.
3. The app crops a Claude Code tile above its box, never another agent's or a zoomed one.
4. The e2e through the real binary, `docs/known-limits.md`, the fragment.

## Outcome

- Built as decided, the whole issue in one pull request; nothing went to a follow-up.
- Red runs: the `input_box` table (now `tests/mission/input_box.rs`, since `tests/mission.rs`
  passed the 700-line limit) failed against a stub returning none;
  `tests/session/tail.rs` failed while `draw_tail` ignored where to stop;
  `tests/app/mission.rs` failed on the Claude Code tile before the app passed `input_box`. The
  Codex and zoomed tiles' tests and the e2e were green on their first run: the Codex and zoomed
  ones went red with the crop applied to every agent and to the zoom, the e2e with the crop
  given to Codex instead of Claude Code; each was restored.
- Review round 1 found one should and four nits. Fixed: a waiting tile's permission prompt was
  cropped away when an older rule and a `>` line of tool output above it looked like a box (now
  the width, bottom border and status rows checks above); the app tests' box printed a stray
  backslash (they now run `tests/fixtures/boxed-agent.sh`, a box as wide as the terminal);
  bash and memory mode prompts were never cropped; the known-limits entry lacked the file's
  format. Each fix to `src/` went red first: the `input_box` table against the old matching, a
  new `tests/session/tail.rs` test with the width passed as 0, the app tests and the e2e with
  the crop given to Codex.
- Review round 2 found no must or should; its four nits were fixed in one commit: the bottom
  border is the first rule or blank row after the prompt (red first in
  `tests/mission/input_box.rs`), the known limit names a multi-line status line, the table moved
  under `tests/mission/`, and the zoomed test waits for the status row too.
- `docs/known-limits.md` names the layout this reads; the demo draws no input box, so
  `docs/mission-control.png` is unchanged.

## Hurdles

- `tooling` the `input_box` table pushed `tests/mission.rs` past the 700-line limit of `tests/source_size.rs`, so `tests/mission.rs` became `tests/mission/main.rs` and the table `tests/mission/input_box.rs` → code
- `test-seam` the e2e `PATH` has no `sed` or `cut`, and macOS `sh` mangles a multibyte character appended to a variable, so the box fixture draws its rule with a `printf` loop → code
