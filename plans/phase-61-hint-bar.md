# Phase 61: the sidebar shows the most-used keys at the bottom

The keys used most are only listed in the help overlay, so learning them means opening it again
and again (#267). A one-line hint bar at the foot of the sidebar lists the most-used keys for
whatever has focus, styled like the help box.

## Verified facts

- **The help box styles a key with `help::key_style`** (`src/help.rs`): bold, in the accent when
  it follows the prefix; the word beside it is `DIM`. `help::prefix` names the prefix as the box
  shows it, `C-Space` drawn `C-␣`.
- **The sidebar's bottom border is `footer::fitted`** (`src/footer.rs`): ` C-/ ? help ` on the
  left, the version on the right, the hint dropped first when both do not fit; the hint comes from
  `App::help_hint` and is left out while the help key is `none`.
- **The cards fill `sidebar_block.inner(sidebar)`** (`src/app/draw.rs`); a question or a failure
  is drawn over the bottom rows of the same area (`draw_bottom`, which clears what it covers).
- **No sidebar shows** while zoomed, side by side, or in the narrow layout (under 60 columns)
  with the pane focused (`src/app/split.rs`); the narrow layout with the sidebar focused draws it
  the whole width.
- **The sidebar is at least 15 columns** through the width keys, so 13 inside the corners;
  `sidebar_width` in the config can set fewer.
- **`nerd_font` is read from the file only**, `false` by default, listed by `harbour config`
  (`src/config.rs`, `src/config/report.rs`); `with_nerd_font` turns it on in `App`.
- `⏎` (U+23CE) and `␣` (U+2423) are one column wide for `unicode-width`.

## Decided

- The issue's: sidebar focused, ` n new  x end  ⏎ open  j/k select  C-/ s find  C-/ ? help`;
  pane focused, ` C-/ h sidebar  C-/ z zoom  C-/ e editor  C-/ ? help`. Keys bold, words dim,
  prefixed keys (the prefix and the key after it) in the accent. Two spaces between hints, one
  before the first.
- The issue's: a key bound to `none` is left out with its word; hints that do not fit are dropped
  from the right, and `? help` stays last while it fits alone.
- The issue's: `hints = false` in the config file hides the bar and gives its row back to the
  cards. Read from the file only, `true` by default, listed by `harbour config` after
  `claude_icon`; anything but `true` or `false` is refused like `nerd_font`.
- Mine: while the bar shows, the bottom border drops its own ` C-/ ? help ` and keeps the
  version: the bar ends with the same hint one row above it. With `hints = false` the border shows
  it as before.
- Mine: the prefix is written as the help box writes it (`C-␣` for `C-Space`), so the bar and the
  box agree.
- Mine: the bar hides while a question, a failure, the rename popup, the picker or finder, or the
  usage popup is open, since its keys would go to them; the bottom border shows ` C-/ ? help `
  again meanwhile, and the bar's row stays out of the cards so they do not jump.
- Mine: the bar shows only while the sidebar's inside holds a whole card and the bar
  (`card::HEIGHT` + 1, 5 rows), so a lone card is never cut; with no session it sits under the
  sidebar's "press n" line and lists only `n new` and help, since the other keys need a card.
- When even ` C-/ ? help` does not fit, the bar row stays empty.

### Drawn text

Room is the sidebar's inside width. The default keymap, `C-/` the prefix, unless the row says.
A CJK title never reaches this row: it holds only keys and fixed words.

| Room | Focus | Keymap | Drawn |
| --- | --- | --- | --- |
| 38 (120-column terminal) | sidebar | default | ` n new  x end  ⏎ open  C-/ ? help` (33; with `j/k select` 45) |
| 60 | sidebar | default | ` n new  x end  ⏎ open  j/k select  C-/ s find  C-/ ? help` (57) |
| 38 | pane | default | ` C-/ h sidebar  C-/ z zoom  C-/ ? help` (38; with `C-/ e editor` 52) |
| 24 (80-column terminal) | sidebar | default | ` n new  C-/ ? help` (18; with `x end` 25) |
| 13 (narrowest) | sidebar | default | ` C-/ ? help` (11) |
| 13 | pane | default | ` C-/ ? help` |
| 10 | sidebar | default | empty: ` C-/ ? help` is 11 |
| 60 | sidebar | prefix `C-Space` | ` n new  x end  ⏎ open  j/k select  C-␣ s find  C-␣ ? help` |
| 60 | sidebar | `new = "none"` | ` x end  ⏎ open  j/k select  C-/ s find  C-/ ? help` |
| 60 | sidebar | `help = "none"` | ` n new  x end  ⏎ open  j/k select  C-/ s find` |
| 60 | pane | `zoom = "none"` | ` C-/ h sidebar  C-/ e editor  C-/ ? help` |
| 60 | sidebar | `end = "e"` | ` n new  e end  ⏎ open  j/k select  C-/ s find  C-/ ? help` |

### Where it shows

| Layout | Bar |
| --- | --- |
| sidebar beside the pane, sidebar focused | sidebar hints on the sidebar's last inside row |
| sidebar beside the pane, pane focused | pane hints there |
| narrow (under 60 columns), sidebar focused | sidebar hints across the whole width |
| narrow, pane focused | none: no sidebar shows |
| zoomed | none |
| side by side | none |
| no session yet | ` n new  C-/ ? help` under the "press n" line, which gets the bar's row while the bar hides |
| a question or a failure on the sidebar | hidden; the border shows ` C-/ ? help ` |
| the rename popup, the picker or finder, the usage popup | hidden; the border shows ` C-/ ? help ` |
| sidebar inside under 5 rows high | none |
| `hints = false` | none; the row goes to the cards and the border shows ` C-/ ? help ` again |

## Tasks

1. The plan, its index and metrics rows, phase 58's ready, merged and released; the drawn-text
   table in `tests/hints.rs` (red), then `src/hints.rs`.
2. The sidebar draws the bar on its last row, per focus, the border dropping its hint (red in
   `tests/app/`).
3. `hints = false` read from the file, listed by `harbour config`, named in the usage, and the
   app giving the row back (red in `tests/config/` and `tests/app/`); screenshots rerendered;
   the fragment.

## Outcome

- The bar is `src/hints.rs` (`sidebar`, `pane`), its table in `tests/hints.rs`; the sidebar draws
  it on its last inside row (`src/app/draw.rs`), checked in `tests/app/hints.rs`; `hints` is read
  in `src/config.rs`, listed by `harbour config` after `claude_icon`, named in `harbour --help`,
  and proven end to end on and off in `tests/e2e/config.rs`.
- The border's own ` C-/ ? help ` is dropped while the bar shows, since the bar ends with the
  same hint one row above it; the version stays. With `hints = false` the border hint is back,
  so the three tests of it in `tests/app/marks.rs` now run with the bar off.
- The bar needs the sidebar's inside to hold a whole card and itself (5 rows): at fewer,
  `cards::a_terminal_too_short_for_one_card_shows_the_top_of_the_selected_one` and review round 2
  showed the only card cut by the bar.
- Review round 1: the bar hides under a question, a failure and every popup that takes the keys,
  and the border's hint comes back meanwhile; the border tests of `tests/app/marks.rs` all run
  with the bar off, and a test proves `hints = false` gives the row back to the cards.
- Review round 2: the bar needs 5 rows, the border's fallback hint writes the prefix as the bar
  does (`C-␣`), and with no session the bar lists only `n new` and help and the message gets the
  bar's row while the bar hides.
- `help::prefix` and `help::key_style` became `pub` so the bar writes and styles keys as the box
  does (`C-␣` for `C-Space`).
- Every screenshot showing the sidebar was rerendered, and `docs/help.png` for the usage line.
- Review stopped at the 3-round limit with only minor findings left, listed in the PR body.

## Hurdles

- `process` with only the touched test targets run locally, `cards::the_demo_shows_the_version_on_the_sidebars_bottom_border` in `tests/e2e/`, which read `help` on the bottom border, failed only in CI's first run; it now reads the version under the bar → none
