# Phase 66: Mission Control puts the sessions waiting on you first

Mission Control laid its tiles out in the sidebar's order (phase 63), so a session waiting on you
could sit on any tile, or on none past the ninth (#285).

## Verified facts

- **`State::of`** (`src/state.rs`) gives `Blocked` for a session waiting on you, from its exit and
  its registry record; a stopped card is never `Blocked`.
- **`Record::status_since`** (`src/registry.rs`) is when the status last changed
  (`statusUpdatedAt`), `None` when the file does not say.
- **The selection is kept as its card** (`previous::Card`, phase 63), so it already follows its
  session when the tiles move; only the tile index derived from it read the sidebar's order.
- **Mission Control takes every plain key itself** (`src/app/key.rs`): an action of
  `src/keymap.rs` runs only after the prefix, so a plain `s` (the `find` action's default after
  the prefix) reaches no action while it shows and was swallowed. No clash to yield.
- **The help overlay lists only `C-/ m`** for Mission Control; its own keys are listed on its
  footer (`mission::footer`).

## Decided

- The issue's: waiting sessions first, the longest waiting first, the rest in the sidebar's
  order; `s` switches to the sidebar's order alone and back, with ` sidebar order ` on the title
  row while it is on; the selection stays on its session when the order changes; the tile
  numbers and `1`-`9` follow the shown order.
- Mine: the nine tiles are the first nine of the shown order, so a waiting session past the
  sidebar's ninth card gets a tile.
- Mine: waiting sessions with no `statusUpdatedAt` come after those with one, in the sidebar's
  order.
- Mine: ` sidebar order ` sits at the right end of the title row, left out whole when it does not
  fit beside the title as drawn, so it never covers the counts.
- Mine: the footer gains `s order`, last, so it is the first hint dropped.
- Mine: the order `s` picks lasts while harbour runs, across leaving and opening Mission Control;
  it is not a setting.
- Mine: Mission Control opens on the selected card's tile when it has one, else on the first.
- Not in this slice (the issue's list): smart crop, zoom, filters.

### States

| Sessions | Order on | Tiles, in order |
| --- | --- | --- |
| none waiting | waiting first | the sidebar's order |
| one waiting, third in the sidebar | waiting first | 3, 1, 2 |
| two waiting, the later since first | waiting first | the earlier since, then the later, then the rest |
| a waiting one with no since | waiting first | after the waiting ones with a since |
| eleven cards, the tenth waiting | waiting first | 10, 1 to 8 |
| any | sidebar order | the sidebar's order, the first nine |
| the selected session starts or stops waiting | either | the selection stays on its session; on the first tile once it is past the ninth |

Narrow title row: ` sidebar order ` needs 15 columns beside the drawn title; without them it is
left out and the title takes the row as before. A CJK title only appears in tile labels, which this phase leaves as they
are.

## Tasks

1. `mission::order`: the sidebar indexes in tile order, waiting first or the sidebar's order.
2. Mission Control draws, numbers, selects and opens tiles in that order.
3. `s` toggles the sidebar's order; ` sidebar order ` on the title row (`mission::sidebar_mark`).
4. `s order` on the footer.
5. `docs/mission-control.png` rerendered: the demo's waiting session moves to tile 1.

## Outcome

### What shipped

- Built as decided (#298): `mission::order` picks the tiles, waiting first, and Mission Control
  draws, numbers, selects and opens them in that order; `s` switches to the sidebar's order and
  back, with ` sidebar order ` (`mission::sidebar_mark`) on the title row; the footer ends with
  `s order`; `docs/mission-control.png` shows the demo's waiting session on tile 1.
- A plain `s` reached no action in Mission Control before (actions need the prefix), so nothing
  had to yield.
- Red runs: `tests/mission.rs` (`order`, `sidebar_mark`, the footer) first failed against a
  stub; the three `order` tests and the narrow `sidebar_mark` test green on the stub went red
  once the code they cover was broken. `tests/app/mission_order.rs` went red before each wiring:
  the waiting tile first, a digit by its shown number, the selection kept, `s` and its mark;
  `s` pressed twice went red with the toggle broken to switch on only.
- Review round 1 found one should, fixed: on 15 to about 25 columns the mark covered the counts
  (` ●1 sidebar order ` at 18 columns with 12 working); it now shows only beside the title as
  drawn (`tests/mission.rs` red first). Its two nits were fixed: the live tile numbers became a
  known limit, and the `tests/AGENTS.md` entry names the order and the mark.
- Review round 2 found one should, fixed: the prefix then a digit still jumped in the sidebar's
  order from Mission Control; it now opens the tile shown with that number, 9 the last
  (`tests/app/mission_order.rs` red first). Its nit was fixed: two tests now wait for the whole
  line they assert. Enter, `hjkl`, the footer and leaving were checked and count in the shown
  order or need no tile number.
- Review round 3, the last allowed, found no must or should; its nits became tests (the prefix
  then `9`, opening on a waiting card past the ninth place, an e2e of the demo's order and `s`),
  each seen red with its code broken, and two minor findings left in the PR body.

## Hurdles

- none recorded
