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
  trimmed, starting with `╭` or made only of `─`) with a prompt row right under it (its text,
  trimmed and without a leading `│`, starting with `>` or `❯`). The tile then shows the rows
  above that border, up to the last holding text, as phase 63 decided for the whole screen.
- Mine: a box cut by the screen's top (its top border scrolled off) is not found, so the tile
  falls back to the last rows; cropping above it would leave the tile empty.
- Mine: a box found on the screen's first rows leaves the tile empty: nothing was drawn above it.

### States

| Session | Screen | Tile body |
| --- | --- | --- |
| Claude Code | work, then the input box and its status lines | the rows above the box, up to the last with text |
| Claude Code | no input box (a permission prompt, a crash) | the last rows, as before |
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
- Red runs: the `input_box` table (now `tests/input_box.rs`, since `tests/mission.rs` passed the
  700-line limit) failed against a stub returning none;
  `tests/session/tail.rs` failed while `draw_tail` ignored where to stop;
  `tests/app/mission.rs` failed on the Claude Code tile before the app passed `input_box`. The
  Codex and zoomed tiles' tests and the e2e were green on their first run: the Codex and zoomed
  ones went red with the crop applied to every agent and to the zoom, the e2e with the crop
  given to Codex instead of Claude Code; each was restored.
- `docs/known-limits.md` names the layout this reads; the demo draws no input box, so
  `docs/mission-control.png` is unchanged.

## Hurdles

- `tooling` the `input_box` table pushed `tests/mission.rs` past the 700-line limit of `tests/source_size.rs`, so it moved to `tests/input_box.rs` → code
