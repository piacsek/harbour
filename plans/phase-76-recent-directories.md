# Phase 76: the new session window offers the directories you used recently

Issue #329, built on #328 (the `❯` marker, #331). Under the directory row and its checkout, the
`new session` window lists up to 3 directories sessions recently started in, most recent first,
kept in `directories` beside `agent` in the state folder. `j`/`k` move through them, Enter on one
starts the chosen agent there.

## Verified facts

- **`App::started_in`** (`src/app/new_session.rs`) is called on every successful start
  (`src/app/start.rs`), from `n`, the picker, the window and the demo alike; it kept only the
  last directory of this run.
- **`App::with_agent_place`** gets `agent` in the state folder from `src/tui.rs`; the demo and
  most in-process tests give it none.
- **The window is 62 by 10** (`WIDEST`, `TALLEST`), its inside the 8 rows of
  `new_session::lines`; `Form` carried `on_agents` for the focus.
- **`tests/app/new_session.rs` is 501 lines**, against the 700-line cap of `tests/source_size.rs`.

## Decided

- `Form` carries `recent` (the labels shown) and `focused`, a `Row` (`Directory`,
  `Recent(index)`, `Agents`), in place of `on_agents`.
- A recent row is drawn as the directory row draws its path, with the folder mark and `❯` when
  focused, never a hint; the path cut from its start by display width.
- The file holds one absolute path a line, most recent first, at most 3. Missing, unreadable,
  or any of its first 3 lines not an absolute path: none. Lines past the third are ignored.
- Only an absolute UTF-8 path without a line break is remembered, so the file always reads
  back; a start in a listed directory moves it first without repeating it.
- The list lives in memory too, so the demo (no state folder) shows its own recent directories
  in `docs/new-session.png`.
- Which recent directories show is fixed when the window opens: the window's own directory and
  any that is no longer a directory are left out. The check runs on a thread of its own, as the
  git read does, and the rows appear once it answers (review round 1). How many show follows the screen: the box
  grows by one row per recent directory while the screen's height beyond 10 holds it.
- A focused recent row that a resize hides moves the focus to the directory row, where it stays
  when the row comes back (review round 1).
- Enter on the agent row starts in the directory row's directory, as before.
- The recent-directory tests are their own file, `tests/app/recent_directories.rs`, reusing the
  helpers of `tests/app/new_session.rs`, to stay under the 700-line cap.

## Tasks

1. The drawn rows: `Row`, `Form::recent`, the recent rows in `lines` (`tests/new_session.rs`).
2. The file, the keys and Enter in the app (`tests/app/recent_directories.rs`), one end-to-end
   test starting a session from a recent row (`tests/e2e/cards.rs`).
3. `src/AGENTS.md`, `tests/AGENTS.md`, the screenshots, the fragment.

## Outcome

- The window lists the recent directories under the checkout; `j`/`k` walk the directory row,
  each recent row and the agent row; Enter on a recent row starts the chosen agent there; `l` on
  one does nothing.
- `directories` in the state folder keeps the last 3 start directories across restarts.
- `docs/new-session.png` shows the demo's recent directories.
- Review round 1: one must (the existence check ran on the UI thread, so a hung mount could
  freeze harbour; now off-thread behind `App::with_directory_check`) and two nits (the fragment
  promised 3 rows where 2 usually show; a resize that hid the focused row kept it for when the
  row came back), all fixed in one commit. Declined: two instances overwriting each other's
  `directories` file, as with `agent`, and pruning deleted directories from the file on read.

## Hurdles

- `tooling` The new in-process tests pushed `tests/app/new_session.rs` past the 700-line cap; they moved to `tests/app/recent_directories.rs` → code
- `review-loop` Round 1 found the recent directories' existence check on the UI thread, where a hung mount would freeze harbour → code
