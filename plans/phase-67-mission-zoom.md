# Phase 67: Mission Control zooms one session large and types to it

Mission Control showed every session as a small tile, but answering one meant leaving it
(Enter left and focused the session, phase 63). `z` or Enter on a tile now zooms it in place,
and every key goes to the zoomed session (#281).

## Verified facts

- **Mission Control resizes nothing** (phase 63): every session keeps the size of the pane
  underneath, `App::pane`, which the normal frame gives every session; `Session::resize` to the
  size a session already has does nothing unless the program asked for a repaint.
- **The prefix runs before Mission Control's keys** (`src/app/key.rs`), and any action but
  `mission` leaves it first (`src/app/prefix.rs`), so `C-/ h`, `C-/ l` and `C-/ z` need a
  zoomed branch before that.
- **`App::forward`** sends a key to the focused pane's program as `keys::encode` writes it;
  Claude Code always gets the legacy bytes.
- **`Session::draw`** returns the cursor cell and shape the pane's frame uses.
- **The tile's label and border** (`mission::label`, `mission::border`, `mission::note`) fit
  any width, so the zoomed tile reuses them.

## Decided

- The issue's: `z` or Enter on a tile zooms it: the session fills the grid less one row,
  resized to it, the other tiles become a strip of chips on that row, every key and paste goes
  to the zoomed session, Esc included; the terminal's cursor goes where its cursor is.
- The issue's: `C-/ h` and `C-/ l` (the keys of `sidebar` and `pane`) zoom the previous or
  next chip; `C-/ z` goes back to the grid with that tile selected; `C-/ m` leaves from either
  level. The prefix then a digit still opens that tile's session and leaves.
- The issue's: chips in the tiles' shown order, ` 1 ● api-fix   [2 ◉ billing]   3 ● docs`, each
  in its dot's colour, the zoomed one bracketed and bold; chips that do not fit are cut from
  the side farther from the zoomed one, with `…` on that side.
- Mine: the strip's chips are the tiles' (at most 9), in their shown order, numbered as the
  tiles are.
- Mine: a whole chip takes its dot's style (yellow working, red waiting, dimmed idle or exited).
- Mine: when the two sides are as far from the zoomed chip, the right is cut first; the zoomed
  chip alone too wide is cut by `text::fit` inside its brackets.
- Mine: `C-/ h` on the first chip and `C-/ l` on the last do nothing (no wrap), as `hjkl` stop at
  the grid's edges.
- Mine: the zoomed footer reads `typing goes to <title> · <prefix> h l flip · <prefix> z grid`,
  centred and dimmed, hints dropped from the right until it fits, a hint whose key is unbound
  left out; the waiting prefix and a failure show as on the grid's footer.
- Mine: the zoomed tile keeps the tile's border, label and note (selected, so in the accent) and
  its dimming while idle or exited.
- Mine: a stopped card zooms to its message; Enter then leaves and resumes it, as Enter on the
  sidebar does, and every other key is swallowed, since nothing runs to receive it.
- Mine: a session leaving the zoom (a flip, `C-/ z`) is resized back to the pane's size
  underneath, read from the layout of that frame; leaving Mission Control resizes every session
  as before. A session that exits while zoomed keeps the zoomed size, as phase 27 decided an
  exited session keeps its size (`docs/known-limits.md`).
- Mine: the zoom stays on its card while the card exists, even past the ninth tile; its chip
  then follows the nine, numbered 10, the strip cut around it as usual. A removed card drops
  back to the grid on the first tile.
- Mine: a prefix action that leaves Mission Control from the zoom selects the zoomed card first,
  so `x`, `r`, `e`, `\`, the prefix twice and the rest act on (or from) the zoomed session.
- Mine: in the grid, `C-/ z`, `C-/ h` and `C-/ l` keep leaving Mission Control and running, as
  in phase 63; only zoomed do they flip and go back.
- Mine: Esc typed fast before the prefix while zoomed sends the zoomed session Esc and stays,
  as a focused pane does.
- Mine: the mouse stays swallowed while zoomed.
- Mine: the grid's footer reads `⏎ zoom` in place of `⏎ open`.

### States

| Zoomed card | What shows | Keys |
| --- | --- | --- |
| running | its screen, resized to the tile, cursor drawn | every key and paste to it |
| waiting | as running, heavy accent border, ` waiting on you ` | as running |
| exited | its last screen dimmed, ` exited `, no cursor | sent, nothing reads them |
| stopped card | the pane's message, ` stopped ` | Enter leaves and resumes it; the rest swallowed |
| removed while zoomed | the grid, the first tile selected | the grid's keys |
| moved past the ninth tile | still zoomed, its chip after the nine, numbered 10 | still to it |
| terminal resized | the tile and session follow | |
| the prefix pressed | its name before the footer | |
| a failure | the message in place of the footer | |

### Drawn text

| Room | Strip, zoomed 2 of 4 |
| --- | --- |
| 80 | ` 1 ● api-fix   [2 ◉ billing]   3 ● docs   4 ○ scratch` |
| 36 | ` 1 ● api-fix   [2 ◉ billing]   …` |
| 20 | ` …   [2 ◉ bill…]   …` |

A CJK title is measured by `text::columns`, so a chip never splits a wide character; the
narrowest sidebar does not apply (no sidebar shows).

## Tasks

1. `mission::zoom_areas`, `mission::strip`, `mission::zoom_footer`, pure.
2. `z` and Enter zoom; the zoomed tile and the strip drawn; the session resized and back.
3. Keys and paste to the zoomed session; its cursor.
4. `C-/ z`, `C-/ h`, `C-/ l` while zoomed; Esc before the prefix.
5. The grid's footer, tests that said Enter opens, the review skill's keys, the e2e.
6. `docs/mission-control.png` rerendered, `docs/mission-zoom.png` added.

## Outcome

- Built as decided, the whole issue in one pull request (#299): the zoom, the strip, typing,
  `C-/ z`, the flips of `C-/ h` and `C-/ l` and the chip cutting; nothing went to a follow-up.
- Red runs: `tests/mission.rs` (`zoom_areas`, `strip`, `zoom_footer`, `⏎ zoom`) failed against
  stubs; `tests/app/mission_zoom.rs` failed before each wiring (the zoom by Enter and `z`, the
  resize, the cursor, `C-/ z`, `C-/ h` and `C-/ l`, Esc before the prefix). Tests green on their
  first run went red with their code broken, then were restored: typing, Esc, paste and a
  stopped card's Enter with `zoomed_key` and the paste made to send nothing; the size given
  back with the restore removed.
- Tests that said Enter opens a session now zoom and type to it, or read the zoomed footer.
- `docs/mission-control.png` rerendered for `⏎ zoom`; `docs/mission-zoom.png` added.
- Review round 1 found two should findings, fixed: `C-/ p` while zoomed went to the pane
  underneath, and now sends the prefix to the zoomed session; a zoomed card removed or pushed
  past the ninth tile moved the zoom to the first tile, often a waiting prompt, so the next key
  answered the wrong session, and now drops back to the grid. Its three nits were fixed: input to
  the zoomed session is logged under it, the shared test helpers moved to `tests/app/main.rs`,
  and the size test waits for the pane's exact size. Each fix to `src/` went red first.
- Review round 2 found two should findings, fixed: a prefix action that left Mission Control
  from the zoom acted on the sidebar's selected card (`C-/ x` asked to end another session), and
  now selects the zoomed card first; round 1's drop to the grid for a card pushed past the ninth
  tile sent the next keys to the grid mid-typing, so the zoom now stays on its card while it
  exists, its chip after the nine, and only a removed card drops to the grid. Its nits: the
  restore reads the pane's size from the current frame's layout, not one from before a terminal
  resize; the footer shows `C-/ h flip` or `C-/ l flip` when only one is bound; the States
  table matches; an exited zoomed session keeping the zoomed size was declined as phase 27's
  decided limit and written into `docs/known-limits.md`.
- Review round 3, the last allowed, found no must; its should (zooming a session that already
  exited cuts its last rows) became #304, and the minor findings are listed in the PR body.
- The review skill's key list zooms, types, flips and goes back to the grid; it ran at every
  size with no panic.

## Hurdles

- `test-seam` a new session in the demo and the app's tests selects itself, so Mission Control opens on the last tile and a test meaning the first presses `1` first → none
