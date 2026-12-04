# Phase 72: typing in the help screen narrows it to matching actions

Issue #268. With the help open (the prefix then `?`), a printable key starts a search: the query
shows in the help's bottom border, and the help shows only the rows whose description or key
holds a word of the query, under their group headings.

## Verified facts

- **The help's rows come from `help::groups`** (`src/help.rs`), laid out by `help::lines` in two
  columns where they fit, with a blank line and `state::legend` last; `App::draw_help`
  (`src/app/draw.rs`) sizes the box to those lines and puts `help::footer` in its bottom border.
- **While the help is open, every key closes it and does nothing else** (`App::dismiss`, called
  from `App::key_handled` in `src/app/key.rs`), except the prefix, which closes it and waits
  for the next key (`prefix_closes_view`). A click and a paste close it too.
- **`docs/help.png` is `harbour --help`**; the overlay's shot is `docs/keys.png` (shot `keys` in
  `scripts/screenshots.sh`), as phase 58 decided. The issue's "`docs/help.png` is unchanged"
  means the overlay shot.
- **No end-to-end test opens the help overlay** today (`tests/e2e/`).
- **`src/app/mod.rs` is 694 lines**, against the 700-line cap of `tests/source_size.rs`.

## Decided

- The new shot is `docs/keys-search.png` (shot `keys-search`), beside `docs/keys.png`, the
  help with `zoom` typed.
- Words are matched separately, and a row shows when any word is in its description or its key,
  case ignored: "side swap" shows both the side by side and the swap rows, so the words cannot
  all be required. A query of spaces alone filters nothing.
- The key matched is the key as the row draws it, without the prefix.
- The box keeps the width of the whole help while a query narrows it, so it does not jump as
  you type; its height follows the rows shown. The filtered rows are laid out as the whole help
  is, with no blank line or legend after them.
- The footer with a query reads ` / <query>▏  Esc clear · Esc close `, as in the issue's
  mock-up; a query too long for the box keeps its end and the caret (review round 1), and only
  a box too narrow for the footer's fixed words leaves it out.
- The query holds at most 64 characters, as Mission Control's filter does (review round 1).
- The help key closes an empty search as the keymap matches it (`action_on`, its case fallback
  included), so the key that opened the help closes it; that key is logged as any key, and only
  the keys that edit the query are kept out of the log (review round 2).
- On a screen narrower than the whole help, `found` is given the screen's width: the rows found
  take two columns only when those fit it, and the no-match line is cut to it with `…` inside
  the clipped box; the rows themselves are clipped at the box's edge, as the whole help's are
  (review rounds 2 and 3).
- The search footer draws the query without its control characters and bidi marks, and on a box
  too narrow for it whole drops `Esc clear · Esc close` before cutting the query from its start,
  as Mission Control's filter drops its hints first (review round 3).
- The help key (`?` by default) closes the help only with an empty query; otherwise it is
  typed. Esc clears a query, and closes the help when there is none. Backspace and C-h (what
  C-Backspace and some terminals' Backspace arrive as) remove the last character, and do
  nothing on an empty query. A key with any modifier but Shift types nothing; such a key, and
  any other key that types nothing (Enter, an arrow), still closes the help as before.
- No hint about typing to search is added: the issue keeps the empty help as it is, and
  `harbour --help` (whose shot is `docs/help.png`) stays unchanged too.
- `helping: bool` becomes `helping: Option<String>`, the query, so opening the help always
  starts with an empty one and `src/app/mod.rs` stays under its cap.

## States

| State | What the user sees |
| --- | --- |
| Help open, nothing typed | the help as before, footer ` ? or Esc to close ` |
| `zoom` typed | `LAYOUT` and its `z  zoom to full screen / back` row, no legend, footer ` / zoom▏  Esc clear · Esc close ` |
| `side swap` typed | `LAYOUT` with the side by side and the swap rows |
| `ZOOM` typed | the same as `zoom` |
| `z` typed | every row whose key or description holds a `z` |
| `qqq` typed | one line `no action matches "qqq"` |
| Only spaces typed | every row, no legend, the footer showing the spaces |
| Backspace | the last character gone; on an empty query nothing happens |
| Esc with a query | the query cleared, the whole help back |
| Esc with no query | the help closed |
| `?` with a query | `?` added to the query |
| `?` with no query | the help closed |
| A rebound help key (`help = "H"`) | `H` closes on an empty query, is typed otherwise |
| The prefix | the help closed, the prefix waiting, as before |
| A narrow screen (40 columns) | the box clipped to the screen as before; the footer left out when wider than the box |
| A CJK key (`zoom = "ズ"`) | typing `ズ` finds its row |

## Tasks

1. `tests/help_search.rs`: `help::matching` keeps the rows holding any word, by description or
   key, case ignored; `help::found` lays them out without the legend, or the no-match line;
   `help::search_footer`. Then `src/help.rs`.
2. `tests/app/help.rs`: typing filters the box, Backspace, Esc, `?`, the box keeps its width.
   Then `App::help_key` and `App::draw_help`.
3. `tests/e2e/help.rs`: the demo's help narrowed by typing, through the real binary.
4. `scripts/screenshots.sh` shot `keys-search`, `docs/keys-search.png`, the fragment.

## Outcome

- Typing in the help narrows it: `help::matching` keeps the rows holding any word of the query
  (substrings, case ignored), `help::found` lays them out without the legend, or says
  `no action matches "<query>"`, and `help::search_footer` puts the query in the bottom border.
  `App::help_key` takes printable keys, Backspace, Esc and the help key before any other key
  closes the help.
- Because words are substrings, `side swap` also finds the sidebar rows (`back to sidebar`,
  `sidebar / pane`, `sidebar narrower / wider`) besides the two rows the issue names.
- `docs/keys.png` is unchanged; `docs/keys-search.png` (shot `keys-search`) shows the help after
  `zoom` is typed. `harbour --help` is unchanged.
- The first end-to-end test of the help overlay, `tests/e2e/help.rs`, opens it in the demo and
  types `zoom`.
- Phase 71 (#310) merged into main during the build and was merged in, with its metrics row and
  `PLAN.md` release link backfilled as the orchestrator gave them.

## Hurdles

- `review-loop` Round 1 found the box widening while typing on screens too narrow for two columns: `found` was given the screen's width as its room, not the whole help's → code
- `review-loop` Round 1 found C-h closing the help and typed keys written to the log, both handled for Mission Control's filter in phase 71 but not carried over → code
- `review-loop` Round 2 found the `keys-search` shot waiting for text the first typed key already shows, so it could be captured before the query was whole → code
