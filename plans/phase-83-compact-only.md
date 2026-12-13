# Phase 83: the compact sidebar becomes the only sidebar

Issue #367, the last of the sidebar series under #368, built on #364 (jump digits, #376) and
#366 (the opt-in compact layout, #374). The compact layout becomes the sidebar; the four-row
layout of an unselected card and the `sidebar` setting are deleted in the same change.

## Verified facts

- **`Card`** (`src/card.rs`) draws an unselected card in four rows with `lines` and a blank row
  after it, unless `Card::compact` marked it, which sets its rows by its state and draws it with
  `compact_lines`; the selected card is drawn by `lines` in both layouts, 4 rows with the bar.
- **The last prompt** shows only on line 2 of an unselected working or idle card in the four-row
  layout: the selected card hides it and the compact layout never draws it. Mission Control and
  the zoomed headline do not show it.
- **`card::Layout`** carries `sidebar` from `src/config/sidebar.rs` through `Config::sidebar`,
  `harbour config` and `src/tui.rs` to `App::with_layout`, which `src/app/draw.rs` reads to call
  `Card::compact`. `--demo` never reads the config, so it draws the four-row layout today.
- **The config file refuses an unknown key**: `Written` is `deny_unknown_fields`, and a refusal
  stops the interface and `harbour config` with one line. `agent`, a setting of older releases,
  is kept as `Option<IgnoredAny>`: accepted with any value, ignored, and named by
  `harbour config` on an `agent: ignored (...)` line.

## Decided

- A card's rows follow its state alone (idle, ended, unknown 1, working 2, waiting 3) unless it
  is selected (4) or `with_rows` (the seam) sets them; the sidebar asks the card with the
  selection, so nothing marks a card compact any more. `Card::compact`, its flag, `Layout`,
  `App::with_layout` and `src/config/sidebar.rs` go.
- The selected card keeps the 4 rows it had; what drew an unselected card in four rows
  goes, with the prompt on line 2 (shown nowhere else), and so does the blank after every card.
- **An old `sidebar = ...` line is accepted with any value and ignored**, following the `agent`
  precedent, so a file that has it still starts harbour. `harbour config` prints
  `sidebar: ignored (the file's sidebar line); the compact sidebar is the only one`; the
  interface says nothing, since both values now get the one sidebar.
- The transcript still reads the last prompt; no card shows it. Whether to show it again or
  stop reading it is a backlog line, not this change.
- An unselected exited or stopped card shows its title row alone, as `sidebar = "compact"`
  drew it; its `exited 1` or why it cannot resume shows once it is selected.

## States

| Case | What the user sees |
| --- | --- |
| No `sidebar` line, `--demo` | the compact sidebar |
| `sidebar = "compact"` or `"cards"` | harbour starts, the compact sidebar; `harbour config` prints the ignored line |
| `sidebar = true` or any other value | the same: accepted and ignored |
| An unselected card | its state's rows, as `sidebar = "compact"` drew them |
| The selected card | 4 rows with the bar, as before |
| Two cards of one repository | one under the other, no blank row |
| Two repositories | a blank row, then the second heading |
| Narrowest sidebar (13 columns), a CJK reason | as the compact layout: cut with `…`, between wide characters |

## Tasks

1. Red first: an unselected card drawn without any setting takes its state's rows
   (`tests/card/`); the app with no setting draws compact cards (`tests/app/`). Cards size
   themselves from state and selection; the four-row drawing of an unselected card, its prompt
   and the blank after each card go; the old-layout card tests follow or go.
2. Red first: a file with `sidebar = "compact"` or `"cards"` still loads, and `harbour config`
   prints the ignored line (`tests/config/`). `Layout`, `App::with_layout`,
   `src/config/sidebar.rs` and the `--help` paragraph go.
3. App and end-to-end tests that pinned the four-row layout follow; the end-to-end test of the
   compact sidebar starts over an old `sidebar = "cards"` line. `scripts/screenshots.sh`, `src/AGENTS.md`,
   `tests/AGENTS.md`, the fragment.

## Outcome

- With nothing set, every unselected card takes the rows its state needs (idle, ended or unknown
  1, working 2, waiting 3) and the selected card keeps its 4 rows; a blank row separates
  repositories, not cards. `--demo`, `docs/details.png` and the other demo shots show it.
- A card asks its own rows with the selection (`rows`), so `Card::compact`, its flag,
  `card::Layout`, `App::with_layout`, `Config::sidebar` and `src/config/sidebar.rs` are gone;
  `lines` draws an unselected card and `selected_lines` the selected one. The last prompt, which
  only the four-row layout drew, is no longer drawn; the transcript still reads it.
- An old `sidebar = ...` line, any value, is accepted and ignored, as `agent` is: `Written`
  keeps it as `Option<IgnoredAny>`, `harbour config` prints `sidebar: ignored (the file's
  sidebar line); the compact sidebar is the only one`, and the interface says nothing.
  `harbour --help` no longer names `sidebar`, so `docs/help.png` is rerendered.
- Red runs: the compact tests drawn without `Card::compact` (12 failed, for example
  `left: ""`, `right: "2 ● acme-api 1 ... 3m"`) and the app with no setting
  (`with_no_setting_an_unselected_card_takes_one_row_and_the_next_follows_it`, its row 3 held
  no second card); `tests/config/sidebar.rs` (3 failed: `sidebar = true` refused, no ignored
  line, `sidebar = "cards"  (default)` reported); the two tests that an old line still loads,
  green before the change, made red by dropping the `IgnoredAny` field, then restored;
  `tests/cli.rs` (4 failed on the help paragraph) before the help changed.
- Tests: 18 deleted (13 that pinned only the four-row layout, among them the last prompt on
  an unselected card, its exit and stop lines and the blank after every card, and the 5 tests
  of the `sidebar` setting, replaced by 5 of the ignored line); the rest follow the compact
  rows or read lines 3 and 4 from the selected card, and the app's scroll tests shrink the
  terminal so six cards still overflow it.

## Hurdles

- `process` The brief expected an old `sidebar` line to fall to the config reader's handling of unknown keys, but the reader refuses them (`deny_unknown_fields`), so removing the key would have stopped harbour from starting; the build stopped and asked, and the line is kept as `IgnoredAny` like `agent` → none
- `test-seam` Waits for `exited` and `stopped`, which an unselected card no longer draws, timed out or passed at once; they wait for the dot, the title's counts or the jump digits instead → code
- `test-seam` Six cards no longer overflowed the app tests' screen once they shrank to one row each, so four scroll tests passed without scrolling; they shrink the terminal first → code
