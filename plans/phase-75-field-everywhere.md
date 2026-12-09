# Phase 75: the help search and the Mission Control filter edit anywhere in what you typed

Issue #325. The rename box edits like a shell prompt line since #322 (`Field`, `src/field.rs`);
the help search and Mission Control's filter still only add or delete at their end. Both move
onto `Field`: cursor and word moves, word deletes, C-u, C-k, insert at the cursor, and the
terminal cursor drawn where it is.

## Verified facts

- **`Field`** keeps the text, a grapheme cursor and a length limit in characters; `Field::key`
  takes the editing keys and ignores the rest without saying so. `src/app/rename.rs` (#324's
  builder works there now) calls it and keeps its own Esc and Enter.
- **`rename::line`** scrolls a long title with `…` at each cut end, keeps a column for the cursor
  and remembers the first grapheme shown (`Renaming::first`, a `Cell`), so the view does not jump
  while the cursor moves inside it.
- **The help query** is `App::helping: Option<String>`, at most 64 characters; `App::help_key`
  takes Esc (clear), Backspace, C-h and printable keys, the help key on an empty query closes, and
  every other key falls through to `App::dismiss`, which closes the help. The footer draws
  ` / <query>▏  Esc clear · Esc close ` in the bottom border, right aligned, with no terminal
  cursor; too narrow, ` / <end of query>▏ `.
- **Mission Control's filter** is `Filter::query: String`, at most 64 characters; while typing
  every key is taken (Esc clears and stops, Enter stops). Its bottom line, centred after the
  waiting mark, draws `/<query> · ⏎ keep · Esc clear`, hints dropped first, then the query cut
  from its start with `…`. No terminal cursor is drawn.

## Decided

- `Field::edit` does what `Field::key` did and says whether it took the key; `key` stays for the
  rename box, which this phase must not touch. Help uses the answer: a key the field takes keeps
  the help open, anything else still closes it as before.
- `Field::clear` empties the field, for Esc in both inputs.
- `rename::scrolled` becomes public and both inputs scroll with it, each keeping its first shown
  grapheme in a `Cell` as the rename box does.
- The help footer's `▏` gives way to the terminal cursor: ` / <query>  Esc clear · Esc close `,
  the cursor on the first space after the query at the end; too narrow, ` / <scrolled query> `.
  No footer, no cursor.
- Mission Control's typing line keeps its hints; when they do not fit, `/` then the scrolled
  query. The cursor follows the line's centring and the waiting mark before it.
- A paste still closes the help, and still does nothing to the filter: only the editing keys
  change.

## States

| State | What the user sees |
| --- | --- |
| Help, `zoom` typed, Left twice | footer ` / zoom  Esc clear · Esc close `, cursor on the first `o` |
| Help, then `x` typed | `zoxom`, cursor after the `x` |
| Help, C-a then C-k | query empty, the whole help back |
| Help, C-w, C-u, Alt-b, Alt-f, Home, End, Delete | the query edited as in the rename box; the help stays |
| Help, Enter or Up | the help closes, as before |
| Help, Esc with a query / without | cleared / closed, as before |
| Help, 64 characters then a key | nothing added, cursor kept |
| Help at 30 columns, long query | ` / …<view> `, the cursor inside the box's bottom border |
| Help box too narrow for ` /  ` | no footer and no cursor |
| Help, CJK query `测试修正` narrow | cut between wide characters, cursor after a whole one |
| Filter, `acme` typed, Left | `/acme · ⏎ keep · Esc clear`, cursor on the `e` |
| Filter with the waiting mark | cursor shifted by the mark |
| Filter at 10 columns, long query | `/…<view>`, cursor on screen |
| Filter at the narrowest (1 column) | `/` only or nothing, cursor clamped to the line |
| Filter, CJK query at 6 columns | `/…正`, cursor after it |
| Filter, Enter / Esc | stop typing (cursor gone) / clear and stop, as before |
| Filter not typing | no cursor, the mark on the title row as before |

## Tasks

1. `tests/field.rs`: `Field::edit` answers whether it took a key; `Field::clear`.
2. `tests/help.rs`: `help::search_footer` with a cursor and a first grapheme; then
   `tests/app/help_editing.rs`: editing keys in the help, the terminal cursor.
3. `tests/mission/filters.rs`: `mission::typing` with a cursor; then
   `tests/app/mission_filters.rs`: editing keys, the terminal cursor.
4. Screenshots rerendered; the fragment.

## Outcome

### Sweep

Phases 71 to 74, `scripts/sweep-report.sh`. No issue filed; each finding declined:

- `review-loop` (6): five are one-offs of their feature. The one repeat, keys that one input
  handled and another did not (72 round 1), is what this phase removes.
- `test-seam` `→ none` (71, 73, 74): three different seams, none seen twice. 73's is by design
  (every test build is `0.0.0`); 74's wiring in `src/tui.rs` is one line covered in process.
- `process` 74, code before its red run: caught and redone under the existing TDD rule.
- Metrics: rounds 2, 3, 1, 3 and reviewer tokens 115k to 158k per round show no drift; 74's
  longer wall time follows its size.

### What shipped

- `Field::edit` (says whether it took a key) and `Field::clear` (`tests/field.rs`);
  `rename::scrolled` public. The help query is a `HelpQuery` (`Field` and first shown grapheme);
  Mission Control's `Filter::query` a `Field`.
- `help::search_footer` and `mission::typing` take a cursor and a first grapheme and give back
  the cursor's column and the new first grapheme; the help's `▏` gave way to the terminal cursor.
  The footer tests moved to `tests/search_footer.rs`, since `tests/help.rs` sits near its cap.
- Red runs: `tests/field.rs` failed to compile (no `edit`, `clear`); `tests/search_footer.rs` and
  `tests/mission/filters.rs` failed to compile on the old signatures; `tests/app/help_editing.rs`
  12 of 13 red (Left closed the help, no cursor), `tests/app/mission_filters.rs` 5 of 6 red. Green
  on their first run, `an_empty_query_draws_no_terminal_cursor` and
  `enter_leaves_no_terminal_cursor_on_the_filter` were made red by drawing a cursor in those
  states, then restored.
- `docs/keys-search.png` rerendered (no `▏`); its shot waits for `/ zoom  Esc clear`. `kind: feat`
  fragment.
- Review round 1: with no query, every key `Field` takes (C-k, Left, C-a) kept the help open, so
  C-k no longer closed it while C-j did. With an empty query only a typed key, Backspace and C-h
  reach the field now; `ctrl_k_with_no_query_closes_the_help` and
  `left_with_no_query_closes_the_help` failed before the fix (the test that Left kept an empty
  help open was dropped). `src/AGENTS.md` now says where the cursor sits under the help and on
  the filter line. `origin/main` (#327) merged in.

## Hurdles

- `api-shape` `Field::key` returns nothing and the help must tell an editing key from one that closes it, while `src/app/rename.rs` was off limits; `edit` was added beside `key` → code
- `review-loop` Round 1 found keys `Field` takes kept the empty help open, so C-k no longer closed it while C-j did → code
