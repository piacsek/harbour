# Phase 71: Mission Control shows only waiting sessions, filters by name and pages past nine

Mission Control showed at most nine tiles (phase 63), and finding one session in a busy grid
meant reading every label (#282). `w` now shows only the sessions waiting on you, `/` filters by
title or repository, and more than nine tiles turn in pages of nine with `[` and `]`.

## Verified facts

- **Mission Control takes every plain key itself** (`src/app/key.rs`, after the prefix): an
  action of `src/keymap.rs` runs only after the prefix, so a plain `w`, `/`, `[` or `]` reaches
  no action while it shows; the only plain keys it used were `hjkl`, the arrows, `1`-`9`, `s`,
  `z`, Enter and Esc. No clash with a `[keys]` binding, which only ever follows the prefix.
- **The prefix runs before Mission Control's keys**, so `C-/ m` and every prefix action keep
  working whatever Mission Control does with a plain key.
- **Esc in the grid leaves Mission Control** (`mission_key`); zoomed, it goes to the session;
  Alt with the prefix (Esc typed fast before it) leaves from the grid (`src/app/prefix.rs`).
- **The selection is a card** (`previous::Card`), and the tile, its number and the zoom's
  strip are derived from it and `App::shown` every frame.
- **`mission::order` cut the tiles to the first nine**; `tiles`, `step` and `grid` take at most
  nine.
- **`Headline`** (`src/zoom.rs`) holds the title `title_of` picks and the repository, cleaned.
- **The demo's `n` starts a session at once without fzf**, as in the end-to-end `PATH`, so an
  end-to-end test reaches ten cards by pressing `n`.
- **The transcript keeps no tool call** (`src/transcript.rs`: "never a tool call"), and
  `src/transcript.rs` belongs to phase 70's builder.

## Decided

- The issue's: `w` shows only the waiting sessions and `w` again all, ` waiting only ` in the
  accent on the title row; `/` filters by title or repository as typed, case ignored, combined
  with `w`; Esc clears it; more than nine tiles make pages of nine, `[` and `]` turn them, dots on
  the last row (`● ○ ○`); `1`-`9` select on the current page; no match shows one centred line,
  `no session matches "<query>"`.
- Split: the three-line view of tiles under 30 columns or 6 rows (title, state and time, the
  last tool call) goes to a follow-up, #311. It needs the last tool call read from the transcript,
  which `src/transcript.rs` skips today and phase 70's builder is changing.
- Mine: the shown set is the order (waiting first or the sidebar's) with `w` and the filter
  applied; every rule that read "the first nine" now reads that set and its pages.
- Mine: the page is the selected tile's page, never a state of its own: `[` and `]` select the
  first tile of the page before or after (nothing on the first or last page), and the selection
  following its card (a regroup, a session that starts waiting) takes the page with it. So a card
  pushed past the ninth tile keeps the selection on the second page, where phase 63 handed it to
  the first tile.
- Mine: tile numbers run 1 to 9 on each page; `1`-`9`, `hjkl` and the prefix then a digit (9 the
  page's last tile) act on the current page.
- Mine: zoomed, the strip holds the chips of the zoomed card's page, numbered as its tiles;
  `C-/ h` and `C-/ l` stop at that page's ends. A zoomed card that leaves the shown set (it stops
  waiting under `w`) stays zoomed, as phase 67 kept one past the ninth tile: its chip follows the
  first page's chips, numbered after them.
- Mine: a card that leaves the shown set while not zoomed hands the selection to the first tile;
  with nothing shown the selection stays where it was, so Mission Control stays open on the no
  match line and Enter, `z`, digits and moves do nothing.
- Mine: `/` starts typing: every printable key goes to the filter (`w`, `s`, digits and `hjkl`
  included), Backspace takes the last character away, Enter keeps the filter and gives the keys
  back to the grid, Esc clears it; any other key is swallowed. The filter applies as typed. The
  prefix still runs first, so `C-/ m` leaves while typing.
- Mine: Esc clears a filter first, typing or not; with none, Esc leaves as before. `w` and `s`
  are not cleared by Esc: each says so on the title row.
- Mine: the filter is cleared whenever Mission Control opens, so leaving with `C-/ m` drops it;
  `w`, like `s`, lasts while harbour runs.
- Mine: Mission Control opens with `w` on and nothing waiting on the no match line; it needs a
  card, as before.
- Mine: while typing, the last row shows `/<query>`, then ` · ⏎ keep · Esc clear` dimmed, the
  hints dropped first, then the query cut from its start with `…`. Once kept, the title row shows
  ` /<query> ` between ` waiting only ` and ` sidebar order `.
- Mine: the title row's marks, in order ` waiting only `, ` /<query> `, ` sidebar order `, each
  shown while it fits beside the drawn title and the marks before it, else left out whole.
- Mine: the page dots, the current page `●` and the others `○`, a space between, sit at the
  right of the last row with more than one page; the footer or the failure is centred in the
  room left of them. One page shows no dots.
- Mine: no match with a filter reads `no session matches "<query>"`, with `w` alone
  `no session is waiting`, dimmed, centred in the grid.
- Mine: the footer gains `/ filter`, `w waiting` and `[ ] page` after `s order`, so they are
  dropped first: `hjkl move · 1-9 select · ⏎ zoom · Esc back · s order · / filter · w waiting ·
  [ ] page`.
- Mine: a paste while typing stays swallowed, as every paste in the grid.

### States

| Sessions | Keys | What shows |
| --- | --- | --- |
| 3, one waiting | `w` | that tile alone, ` waiting only ` on the title row |
| 3, none waiting | `w` | `no session is waiting` |
| 3 | `/acme-w` | the tiles whose title or repository holds `acme-w`, any case |
| 3 | `/zz` | `no session matches "zz"` |
| filter set | Esc | the filter cleared, every tile back |
| no filter | Esc | Mission Control leaves |
| typing | `w`, `s`, `1`, `j` | added to the filter |
| typing | Enter | the filter kept, ` /<query> ` on the title row |
| 12 | none | tiles 1-9, `● ○` at the right of the last row |
| 12 | `]` | tiles 10-12 numbered 1-3, `○ ●`, the first selected |
| 12, second page | `[` | the first page, its first tile selected |
| 12, second page | `2` | the eleventh card selected |
| 12, a card on page 2 starts waiting | none | it moves to tile 1, the selection stays on its card |
| zoomed on page 2 | `C-/ h`, `C-/ l` | the page's chips only |
| zoomed, `w` on, its session stops waiting | none | still zoomed, its chip after the first page's |
| the selected card filtered out | none | the first tile selected |

Narrow terminals: the marks are left out whole, the typing line cuts its hints then its query,
the dots are kept and the footer takes what they leave. A CJK query is measured by
`text::columns`, so the cut never splits a wide character.

## Tasks

1. Pure parts: `order` keeps every card, `turn`, `dots`, `matches`, `marks`, `typing`,
   `nothing`, the footer's hints.
2. Pages: the tiles of the selected page, their numbers, digits, moves, `[` and `]`, the dots,
   the prefix then a digit, the strip.
3. `w`: the shown set, the mark, the no match line.
4. `/`: typing, Enter, Esc, the mark, the no match line.
5. End-to-end tests of `w`, `/`, `[` and `]` through `--demo`; `docs/mission-control.png`
   rerendered for the footer.

## Outcome

- Built as decided: `w`, `/` and the pages in one pull request. The three-line view of small
  tiles went to a follow-up, as the issue allowed: it needs the last tool call from the
  transcript, which `src/transcript.rs` does not keep and phase 70's builder is changing.
- Red runs: the tables of `tests/mission/` (`page`, `turn`, `dots`, `matches`, `marks`, `typing`,
  `nothing`, the footer and `order` keeping every card) failed against stubs; the eight that
  were green on the stubs went red with their code broken. `tests/app/mission_pages.rs` and
  `tests/app/mission_filters.rs` failed before the wiring; of the tests green on their first run,
  the regroup past the ninth tile went red with `order` cut to nine again, the filter cleared on
  opening and `w` twice with the clear removed and `w` made to switch on only, and the opening
  with `w` on and none waiting with its fallback removed. The end-to-end tests of `w`, `/` and the
  pages went red with the three keys turned off.
- Tests that relied on the first nine changed: a card regrouped past the ninth tile now keeps the
  selection on its page, and a zoomed card pushed to the next page shows that page's chips; tests
  that pick tile 9 turn to the first page first, since a new session selects itself.
- `docs/mission-control.png` rerendered for the footer's new hints.
- Review round 1 found three should findings, fixed in one commit, each red first: with nothing
  shown, a move or a turn closed Mission Control (it now does nothing); a zoomed card tidied away
  while nothing else was shown left the zoom on with no card, so every key was lost (the zoom is
  now dropped before the empty set returns); a failure on the last row hid the filter being
  typed (`/` now clears it).
- Review round 2 found no must or should; its three nits were fixed in one commit, each red
  first: a failure arriving while typing no longer hides the typing line, a long kept filter mark
  is cut from its start so ` sidebar order ` keeps its room, and Ctrl+h (0x08, how harbour reads
  a terminal's Backspace sent as ^H) deletes like Backspace while typing.

## Hurdles

- `test-seam` the demo's new sessions join the `acme-api` group in the sidebar, so the end-to-end test of the pages opens on the first page, not the new card's → none
