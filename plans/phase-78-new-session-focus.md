# Phase 78: the new session window shows plainly whether the keys act on the directory or the agent

Issue #359. The new session window marks its focused row with `❯` and the chosen agent with a
rounded box that is always drawn, so with focus on the directory the eye still lands on the
agent. Focus becomes the only loud mark: each row gets a label, the focused row an accent bar
on each of its lines, the other row is dimmed whole, and the chosen agent a radio mark that
never changes shape, shown as a reverse-video chip only while the agent row has focus.

## Verified facts

- **`new_session::lines`** (`src/new_session.rs`) draws the window's 8 inside rows: blank, the
  directory row, its checkout, blank, the box's top, the agent tabs, the box's bottom, blank.
  `src/app/new_session.rs` draws them in a 62 by 10 box, or the screen less 4 columns, with no
  other knowledge of their content.
- **The marks today**: `❯` in the accent at column 2 of the focused row; the folder glyph at 4,
  the path at 6 (`INDENT`); `l pick ›` and `h l` dimmed, right-aligned 2 columns from the edge,
  dropped when they do not fit; the checkout dimmed under the path; unchosen agents dimmed, the
  chosen one bold in an accent box.
- **No reverse video** is used anywhere in `src/` yet; `Modifier::REVERSED` is ratatui's.
- **`tests/app/new_session.rs`** waits for `│ >_ codex │`, `❯ ▸ l pick a directory` and `h l`;
  `docs/new-session.png` is shot by `scripts/screenshots.sh` from `--demo` after `n`.
- **`tests/new_session.rs` is 362 lines**, under the 700-line cap.

## Decided

- Columns: 2 spaces, the bar `▌` in the accent where `❯` was (a space when unfocused), a space,
  the label column of 12 (`directory` and 3 spaces, `agent` padded alike), then the folder glyph,
  a space and the path at column 18; the checkout under the path, at 18.
- The agent row: each agent drawn as ` ● ✻ claude ` (a space, `●` chosen or `○` not, a space,
  the glyph, a space, the name, a space), one space between agents; its first space sits in the
  label column's last, so `●` lines up with the folder glyph and the agent glyph with the path.
  While the agent row has focus the chosen agent's cells are reverse video; the shape is the
  same in both states.
- The agent row is row 4 of the 8, one blank under the checkout as the issue draws it; rows 5 to
  7 are blank, so the window keeps its height.
- Focused row: the bar on each of its lines, its text in the normal style, its hint dimmed as
  today (the checkout line too is drawn bright while its row has focus). Unfocused row: every
  span dimmed, the bar a space, no hint.
- The agent hint reads `h l switch`, as the issue draws and names it; `l pick ›` unchanged.
- No directory: `l pick a directory` dimmed after the label and the folder glyph.
- Review round 1: an inside narrower than the label column and every agent (40 columns with
  both agents) drops both labels, so the folder glyph sits at column 4 and the path at 6 as
  before, and the agents follow the bar; narrower than the agents alone (28 columns), only the
  chosen agent shows, so a narrow window never hides which agent Enter starts.
- Hints dropped when the row leaves no room, as today; the path's room shrinks by the label
  column (12) and is still cut from its start by display width.
- Added by the owner during the build: with `nerd_font` the title reads ` 󰝜 new session `
  (nf-md-tab_plus, U+F075C), through `new_session::title`, the way `folder` picks its glyph;
  without it ` ✦ new session ` as before. U+F075C is East Asian width ambiguous, one column to
  `unicode-width`, which both `text::columns` and ratatui's border use, like the folder glyph.

## States

| State | What the user sees |
| --- | --- |
| Window opens, focus on the directory | `▌ directory   ▸ ~/projects/acme … l pick ›`, `▌` before the checkout, the agent row dimmed with `● ✻ claude  ○ >_ codex` |
| Focus on the agent row | the directory rows dimmed without the bar or hint; `▌ agent`, the chosen agent reverse video, `h l switch` at the right |
| Codex chosen | `○ ✻ claude  ● >_ codex`, the chip on codex while focused |
| No directory | `▌ directory   ▸ l pick a directory`, the hint dimmed; no checkout line |
| Checkout unknown, changed, not a repository, unreadable | as today, under the path at column 18 |
| Window 60 wide (62-column box) | the path gets 30 columns beside `l pick ›` |
| Narrow window (path under 12 columns beside the hint) | the hint dropped, the path cut from its start |
| Inside under 40 columns | no labels; the folder glyph at column 4, the agents after the bar |
| Inside under 28 columns | no labels, only the chosen agent on the agent row |
| Narrowest window (a few columns) | the rows cut at the right edge by the paragraph |
| Short terminal | rows cut at the bottom; the agent row shows from 7 rows |
| CJK directory name | measured by display width, cut from its start at a whole character |
| `nerd_font` on | the configured glyphs and the folder glyph in place of `✻`, `>_`, `▸`; `󰝜 new session` as the title |

## Tasks

1. `lines` draws the labels, the bar, the radio marks and the chip, the unfocused row dimmed
   whole (`tests/new_session.rs` red first); the `wait_for` strings of
   `tests/app/new_session.rs` follow.
2. `docs/new-session.png` rerendered, `src/AGENTS.md`, the fragment.

## Outcome

- The new session window labels its rows `directory` and `agent`; the focused row carries the
  accent bar `▌` on each of its lines and its hint (`l pick ›`, `h l switch`), the other row is
  dimmed whole; each agent has a radio mark, and the chosen one is a reverse-video chip only
  while the agent row has focus. No key, width or height changed.
- With `nerd_font` the window's title reads ` 󰝜 new session ` (U+F075C, one column to
  `unicode-width`), added by the owner during the build; without it the title is unchanged.
- Review round 1: one must, fixed in one commit: on a screen about 27 to 35 columns wide the
  label column pushed the chosen agent past the right edge, so Enter could start an agent the
  window did not show; the labels now go first, then the unchosen agents. Round 2 was clean.
- `docs/new-session.png` rerendered; `docs/details.png` does not show the window and is
  unchanged.

## Hurdles

- `tooling` BSD sed read `\|` literally, and the `git checkout` meant to undo that edit threw away the uncommitted test edits, which were written again from the same script → none
