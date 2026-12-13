# Phase 81: an optional compact sidebar gives each session only the rows its state needs

Issue #366, part of the sidebar series under #368, built on #362 (every repository has a
heading, #371) and #365 (cards report their own height, #370). Today every card takes 4 rows
and a blank one whatever its state. A setting, `sidebar = "compact"`, gives each card only the
rows its state needs; the default, `"cards"`, is today's sidebar, untouched.

## Verified facts

- **`Card`** (`src/card.rs`) carries `rows`, 4 by default, set by the `with_rows` seam; the
  sidebar's `items` lays out one item per heading and card from each card's `rows`, a blank
  row after every card, and `scroll` keeps the selected card whole whatever the heights.
  `card::needed` gives the selected card's rows to `src/app/draw.rs` for the hint bar.
- **`State`** (`src/state.rs`) has `Working`, `Blocked`, `Idle`, `Exited` and `Unknown`; a
  stopped card is `Exited` too (`State::of(ended.is_some(), ..)`).
- **A blocked card's second line** is what it waits for in `State::Blocked`'s style (red), the
  only coloured sentence a card draws.
- **`facts::fitted`** draws a list of facts in their colours with ` · ` between them, or glyphs
  with icons, cut with `…` in the colour of the fact it cuts.
- **`src/app/draw.rs`** builds the cards each frame, the selected index known.
- **`src/config.rs`** reads file-only string choices (`editor_dir`, `claude_icon`) with a
  `Reader` method refusing anything else with `<path>:<line>: <key>: expected ...`;
  `harbour config` prints each setting with its source (`src/config/report.rs`).
- **`--demo`** never reads the config file, so it keeps the default layout.

## Decided

- `sidebar` is read from the file only, as `editor_dir` and `hints` are: `"cards"` (default)
  or `"compact"`, anything else refused.
- The compact layout is `Card::compact`, a second way to draw a card beside `lines`; the
  default layout's lines and tests are not edited. The selected card is drawn by `lines`, its
  4 rows as today.
- Row counts follow the state only, never what is known: idle, ended and unknown 1 row,
  working 2 (the facts row blank while none is known), waiting 3 (the middle row blank with no
  reason given). So a card's height changes only when its state or the selection does.
- The facts row joins line 3's facts (branch, pull request) and line 4's (subagents, tasks)
  with ` · `, through `facts::joined`; with icons, the glyphs as on lines 3 and 4.
- In the compact layout, a blank row goes before each repository's heading but the first, not
  after each card.
- No jump digits: they belong to #364.

## States

| Case | What the compact sidebar shows |
| --- | --- |
| Idle, ended (exited or stopped), unknown, not selected | one row: dot, title, time |
| Working, not selected | the title row, then `main · #12 · tasks 0/1` (blank with no fact) |
| Waiting, not selected | the title row, what it waits for in red, then the facts row |
| Waiting with no reason given | the middle row blank |
| Selected, any state | today's 4 rows, with the bar |
| Two cards of one repository | one under the other, no blank between them |
| Two repositories | a blank row, then the second heading |
| A card starts waiting above the selected one | it grows; the selected card stays whole |
| The selection moves | the old card shrinks, the new one grows to 4; the new one is whole |
| Narrowest sidebar (13 columns), long facts | the facts row cut with `…` in the colour of the fact it cuts |
| Narrowest sidebar, a CJK reason | cut between wide characters |
| With icons | the facts row with glyphs, no dots |
| `sidebar = "cards"`, no setting, `--demo` | today's sidebar |
| `sidebar = "Compact"`, `sidebar = true` | refused: `<path>:<line>: sidebar: expected "cards" or "compact"` |

## Tasks

1. `facts::joined` and `Card::compact` draw each state's rows (`tests/card/compact.rs`, red
   first); the sidebar puts the blank row between repositories in the compact layout and keeps
   the selected card whole as heights change.
2. The `sidebar` setting (`tests/config/`): read, refused, reported by `harbour config`,
   listed in `harbour --help`; the app draws compact cards with it (`App::with_compact_sidebar`).
3. One end-to-end test that starts with the setting and sees a card grow when it starts
   waiting; `src/AGENTS.md`, `tests/AGENTS.md`, the fragment.

## Outcome

- `sidebar = "compact"` in the config file draws each unselected card in the rows its state
  needs: idle, ended or unknown 1, working 2 (its facts joined on one line), waiting 3 (what it
  waits for in red between the title and the facts). The selected card keeps today's 4 rows, and
  a blank row separates repositories, not cards. `"cards"`, the default, `--demo` and
  `docs/details.png` are unchanged.
- `Card::compact` is the second way to draw a card, beside `lines`; `facts::joined` builds the
  facts row; the sidebar's `items` puts the blank row before a heading in the compact layout.
  The scroll needed no change: it already keeps the selected card whole whatever the heights.
- `card::Layout` carries the setting from `src/config/sidebar.rs` to `App::with_layout`;
  `harbour config` reports it and `harbour --help` lists it, so `docs/help.png` is rerendered.
- Small choices the issue left open: rows follow the state alone (a working card with no fact
  keeps a blank facts row, a waiting card with no reason a blank middle row), the facts row uses
  ` · ` as lines 3 and 4 do (the issue's drawing shows two spaces between branch and pull
  request), an unknown state takes 1 row, and no jump digits (#364).
- Review round 1 was clean: 29 min 35 s from build start (18:40:10Z) to the end of the clean
  round (19:09:45Z). Phase 80 (#363, #375) was built beside this one.

## Hurdles

- `test-seam` The first expectations of the joined facts row were written at 40 columns, where that line is cut; those two tests draw at 48 → none
- `process` The brief expected no screenshot change, but `harbour --help` names the new setting, so `docs/help.png` was rerendered, twice once the paragraph was reflowed → none
