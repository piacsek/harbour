# Phase 63: Mission Control, every session as a live tile on one screen

With several sessions running, the sidebar shows one pane at a time, so seeing which session
needs you means walking the cards (#280). `C-/ m` (the `mission` action) replaces the sidebar and
the pane with a grid of up to 9 tiles, each a session's screen, live.

## Verified facts

- **A session draws as a widget from its screen's top row** (`Session::draw`, `src/session.rs`,
  tui-term's `PseudoTerminal`), into whatever area it is given; the screen keeps the size of its
  last `resize`, which every frame sets to the pane's inside (`src/app/draw.rs`).
- **The demo's sessions print a few lines at the top and wait**, so a screen's last rows are
  blank; Claude Code draws inline, so a short conversation also leaves blank rows at the bottom.
- **`title_of`** (`src/app/rename.rs`) picks the given title, else the transcript's, else the
  name; `State::of` (`src/state.rs`) gives the dot and its colour, `○` for an ended card.
- **Zoom and side by side are flags the frame settles** (`settle_zoom`, `settle_side`), and the
  layout reads them in `App::areas` (`src/app/split.rs`).
- **`m` is free** in `ACTIONS` (`src/keymap.rs`); every action gets a `[keys]` entry and a help
  row through `KEYS` (`src/help.rs`), which the README table mirrors (`tests/readme.rs`) and the
  `adversarial-review` skill's `keys=(` list must hold (`tests/skills.rs`).
- **The help box fits 79 columns and a 120x20 terminal** with the default keymap
  (`tests/app/help.rs`): its two columns are 16 rows, the right one (layout, find & edit, other)
  the taller, so a row added on the right makes it 17 and the box 21 rows.
- `󰀱` in the issue's sketch is `icons::ANCHOR`, the sidebar title's icon (`≈` without
  `nerd_font`).

## Decided

- The issue's: `C-/ m` from the sidebar or a pane shows Mission Control; `C-/ m` again or Esc
  goes back to the view it came from (selection, focus, zoom and side by side untouched).
- The issue's: layout by count, 1 to 2 side by side, 3 to 4 as 2x2, 5 to 6 as 3x2, 7 to 9 as
  3x3; more than 9 shows the first 9 in the sidebar's order. Rows split the height between the
  title row and the footer row, columns the width, any extra cell to the last row and column.
- The issue's: a tile's top border holds its number, dot and title; the body the session's
  last rows, cropped to the tile's inside, never resized. While Mission Control shows, no
  session is resized: each keeps the size its pane last gave it.
- Mine: "last rows" means the rows up to the last row holding text, so a session whose screen is
  mostly blank below still shows what it printed; the left columns are kept, the right ones
  cropped, and a wide character cut by the tile's right edge is drawn as a space so the border
  stays whole.
- Mine: Enter leaves Mission Control and jumps to the selected tile's session, as the prefix
  then its number does (focus its pane, or resume a stopped card). Doing nothing until #281
  would leave the most natural key dead; #281 can change it to zoom in place.
- Mine: `1` to `9` select the tile with that number (nothing beyond the last tile) and stay in
  Mission Control; `hjkl` and the arrows move one tile, clamped at the grid's edges, a move down
  into an empty cell of the last row landing on the last tile. The selection starts on the
  selected card's tile, else the first.
- Mine: the help lists `C-/ m every session as a tile` under SESSIONS, after `C-/ C-/`: under
  LAYOUT it made the box one row taller than a 120x20 terminal.
- Mine: the selected tile's border and title are bold; the rest plain. No accent: border styles
  are #284's.
- Mine: the top row reads ` 󰀱 mission control` (`≈` without `nerd_font`), the icon in the
  accent; the bottom row, centred and dimmed, `hjkl move · 1-9 select · ⏎ open · Esc back`, its
  hints dropped from the right until it fits.
- Mine: with no session, `C-/ m` does nothing; when the last card goes while Mission Control
  shows, the frame drops it.
- Mine: any other prefix action, a jump included, leaves Mission Control first and then runs as
  it would from the view underneath. Every other key, paste and mouse event is swallowed: no
  session is focused while the grid shows.
- Not in this slice (the issue's list): repository, branch and time on the border (#283); waiting,
  idle and selected border styles and labels (#284); waiting sessions first, `s` (#285);
  cropping above Claude Code's input box (#286); zoom and typing (#281); filters, `w`, pages past
  9 (#282).

### States

| Sessions | What shows on `C-/ m` |
| --- | --- |
| none | nothing: the empty view stays |
| one running | one tile filling the grid, its screen's last rows, live |
| an exited session | its tile with `○` and the screen it ended on, dimmed |
| a stopped card | its tile with `○` and the pane's message (`Stopped. Enter resumes it, x forgets it.`) |
| 10 or more | the first 9 in the sidebar's order; the rest are not reachable from the grid (#282) |
| the last card removed while shown | the frame drops Mission Control, the empty view shows |
| zoomed or side by side before | the grid; Esc brings the zoom or the halves back |
| cards regrouped or tidied while shown | the selection stays on its card; a card gone hands it to the first tile |
| the prefix pressed | its name before the footer on the last row |
| a failure (a key after the prefix that does nothing) | the message in place of the footer |
| `harbour edit` opens a file | Mission Control closes and the editor shows, as over the help |
| a width key after the prefix | Mission Control closes and the sidebar changes width |
| a config binding `m` to another action | that action keeps `m`; `mission` is unbound, `yields to <action>` |
| a session's update held open in synchronized output after a shrink | the tile reads the held, taller screen's last rows |

### Drawn text

The label is the tile's top-border title; room is the tile's width less its two corners.

| Room | Title | Label |
| --- | --- | --- |
| 44 | `api-fix` | ` 1 ● api-fix ` |
| 12 | `Fix the flaky retry test` | ` 2 ● Fix t… ` cut by `text::fit` to 6 columns |
| 12 | `修复不稳定的重试测试` (CJK) | ` 3 ● 修复… ` (a wide character never split) |
| 6 | any | ` 4 ● ` |
| 4 | any | ` 5 ` |
| 2 | any | nothing |

| Terminal | Shows |
| --- | --- |
| 160x32, 6 sessions | 3x2 tiles of 53 or 54 columns, 15 rows |
| 20x10 (narrowest checked), 9 sessions | 3x3 tiles of 6 or 8 columns, labels ` 1 ` or ` 3 ● `, the footer cut to `hjkl move` |
| a CJK screen line wider than the tile | cut at the tile's right edge, a split wide character a space |

## Tasks

1. `mission` in `ACTIONS` on `m`.
2. `src/mission.rs`, pure: the grid by count, the tile areas, the label, a move, the footer.
3. `Session::draw_tail`: the last rows up to the last with text, cropped.
4. The app: `C-/ m` in and out, the grid drawn, the keys, nothing resized.
5. The help row, the README table, the skill's key list.
6. One end-to-end test through `--demo`; `docs/mission-control.png`.

## Outcome

- `C-/ m` shows Mission Control as decided above, in `--demo` too (#293); `docs/mission-control.png`
  shows the demo's six cards as 3x2 tiles.
- The help row went under SESSIONS, not LAYOUT, to keep the box inside a 120x20 terminal.
- Review round 1 found seven: a label at 5 columns underflowed; a tile drawn from a held,
  taller synchronized frame indexed past its buffer; width keys did nothing from Mission Control;
  `harbour edit` opened an editor under the grid; the waiting prefix and failures did not show;
  the selection was an index, so a regroup moved it to another card; and `C-/ m` with no session
  swallowed the next key until a frame. All fixed: the selection is now the card's identity, as
  the previous card of the prefix twice is.
- Review round 2: a config that already wrote `m` for another action would have been refused,
  so `mission` yields its default to a written key (`yields to <action>`), as `rename` and
  `send_prefix` do; an Esc typed fast before the prefix leaves Mission Control instead of
  reaching the hidden session; a card regrouped past the ninth tile hands the selection to the
  first.
- Review stopped at the 3-round limit with no must left; round 3's one should (a config with another
  action on `M` loses `C-/ m` to Mission Control) became #294, and the minor findings are listed in the PR body.

## Hurdles

- `design` the help row placed under LAYOUT made the help box 21 rows, one more than the 120x20 terminal `tests/app/help.rs` pins → code
- `test-seam` the review skill's key list may not send `l` bare, since `C-/ h l` names it, so Mission Control is moved through with `Right` there → none
