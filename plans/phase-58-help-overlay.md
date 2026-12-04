# Phase 58: the help screen is grouped, coloured and easy to scan

Issue #266. The help (the prefix then `?`) packs several keys into one row, repeats the prefix
on almost every row, has no groups and no colour, sits in the top-left corner of an otherwise
empty screen and mixes the status legend in with the keys. It becomes a centred box sized to its
content: one key per row, grouped by what the key is for, the prefix named once in the title,
the keys bold (the ones after the prefix in the accent colour), the descriptions dim, and the
status legend one line at the bottom.

## Verified facts

- **The rows come from `help::rows`** (`src/help.rs`), drawn by `App::draw_help`
  (`src/app/draw.rs`) into `Block::bordered().title(" help ")` over the whole screen, after
  `Clear` of the whole screen, followed by the four lines of `state::legend`.
- **`help::KEYS` has three readers besides `rows`:** `tests/help.rs` (the default bindings draw
  `KEYS`), `tests/readme.rs` (the README key table mirrors `KEYS`) and `tests/skills.rs` (the
  adversarial-review skill sends every key of `KEYS`, the prefixed ones after the prefix).
- **The prefix is named by `Keymap::prefix_name`** (`C-/`, `C-]`, `C-Space`); `help::rows`
  writes `C-Space` as `C-␣`. `n`, `x` and `X` work alone from the sidebar and after the prefix
  from anywhere; `j`, `k`, `J`, `K`, Enter, C-l and C-h are pressed alone; the digits, the
  prefix twice and every other action follow the prefix.
- **The sidebar's dot colours are `State::style`** (`src/state.rs`): working yellow, blocked
  red, idle and exited dim, unknown the default style.
- **The app's accent is `App::accent`**, `Color::Cyan` unless the config's `accent` sets
  another.
- **The in-process test screen is 120 by 20** (`tests/app/main.rs`).
- **`⏎` (U+23CE) and `‥` (U+2025) are one column wide** for `unicode-width`.

## Decided

- The orchestrator's: the overlay's screenshot is `docs/keys.png` (shot `keys`);
  `docs/help.png` stays the output of `harbour --help`.
- The orchestrator's: a box taller or wider than the screen is clipped to it, no scrolling.
- The orchestrator's: the README key table and the tests that mirror `KEYS` follow the new rows.
- The orchestrator's: glyphs as in the issue's mock-up, the dots in `State::style`, the prefix
  in the title from the keymap (`C-␣` for C-Space).
- `KEYS` holds the groups in the order the single column stacks them (sessions, move, layout,
  find and edit, other); each row carries what binds it, so a custom keymap changes its keys.
  Two columns split the groups where the taller column is shortest, which puts sessions and move
  on the left as the mock-up does.

## States

What the user sees in the help, for each state of the keymap and the screen.

| State | What the user sees |
| --- | --- |
| Default keymap, the screen at least as wide as the two-column box (79 columns) | a box of two columns, sessions and move on the left, layout, find and edit and other on the right, centred, the legend on its last line |
| A screen narrower than the two-column box | the same groups in one column, centred |
| The box taller than the screen (one column on 70 by 24) | the box as tall as the screen, its borders whole, the rows past its bottom not shown |
| The box wider than the screen (narrowest terminal) | the box as wide as the screen, each row cut at its right border; the prefix title left out when both titles do not fit, the footer when it does not |
| A key unbound (`zoom = "none"`) | its row gone |
| Every key of a group unbound (`find`, `rename`, `editor` all `none`) | the group's heading gone too |
| One side of a pair unbound (`sidebar = "none"`) | the other key alone on its row, with its own description |
| `send_prefix` unbound | no `send ... to the program` row |
| `help` unbound | the footer says `Esc to close` (the help cannot open then anyway) |
| A custom prefix (`prefix = "C-]"`) | the title says `C-] is the prefix`, the prefix twice row reads `C-]`, the send row `send C-] to the program` |
| The prefix C-Space | written `C-␣` in the title and the rows, three columns like `C-/` |
| A key bound to a wide (CJK) character (`zoom = "ズ"`) | its row's description starts in the same column as every other row |
| The accent set in the config | the prefixed keys and the title's prefix in that colour |

## Tasks

1. `tests/state.rs`: the legend is one line, each dot in its state's colour. Then
   `state::legend`, drawn as the help's last line.
2. `tests/help.rs`: the groups of the default keymap equal `KEYS`; unbound keys, pairs, empty
   groups, a custom prefix; the lines of two columns and of one, their styles, a wide key, the
   title and the footer. `tests/app/help.rs`: the box is centred, titled, two columns where they fit and
   one at 119, clipped when taller than the screen, the accent on a prefixed key. Then
   `src/help.rs` and `App::draw_help`, the README key table, `tests/readme.rs`,
   `tests/skills.rs`, `docs/keys.png`, the guides and the fragment. One task, since the new
   `KEYS` breaks the old drawing, the README table and the skill test at once.

Both tasks went out in one ship: the one-line legend broke the old help's tests on its own, so
shipping task 1 alone would have meant rewriting tests that task 2 deleted anyway.

## Outcome

- The help is a rounded box titled ` harbour help `, ` C-/ is the prefix ` at the top right
  (the prefix in the accent, bold) and ` ? or Esc to close ` at the bottom right, centred over
  the screen, the interface left showing around it. With the default keymap it is 79 by 20 in
  two columns and 74 by 35 in one, as `tests/help.rs` pins and the `keys` shot shows.
- Review round 2 (the orchestrator's redesign, the second round on how the box fits): the
  two-column box fits 80 columns, so 80 by 24 shows the whole help as the old help did. The
  margins went from 3 to 2, the gap between the columns from 6 to 4, the keys column from at
  least 8 to at least 6, and quit reads `quit (asks if busy)`. One column shows only below
  that width; there it is clipped, an accepted limit now in `docs/known-limits.md`. When the
  box is too narrow for both titles the prefix title goes, and the footer goes when it does
  not fit. No test had to be deleted: the clipped-box test moved from 80 by 24 to 70 by 24 and
  the one-column test from 89 to 78 columns, each still testing what its name says.
- Review round 1 (the orchestrator's decision): two columns show wherever their box fits the
  screen's width, one column only below that; the fixed 120-column threshold is gone. A 100 by
  30 screen used to get the one-column box clipped, losing the send and quit rows and the
  legend.
- Review round 1: the legend says `idle / exited / stopped`, since a remembered card shows `○`
  too; C-h reads `back to sidebar / Claude Code` (from an editor it goes to Claude Code), and a
  row `C-l  editor, from Claude Code` keeps that hint. `KEYS` holds a `C-/ ?  this help` row
  that the box leaves out (its footer names the key), so the README table and the review
  skill's test still name the help key.
- Small choices, each the smallest that matches the mock-up:
  - Each column's groups stack without lining up across the columns, and there is no blank row
    under the top border, so the two-column box is 20 rows and fits the 20-row screens the old
    help fit. The mock-up lines up `MOVE` with `FIND & EDIT`, which takes 23 rows.
  - One column stacks the groups in the order of `KEYS`: sessions, move, layout, find and edit,
    other. Two columns split them where the taller column is shortest, which puts sessions and
    move on the left as in the mock-up.
  - `n`, `x` and `X` are drawn plain bold, as keys pressed alone, since they work from the
    sidebar without the prefix. The old row's ", C-/ too" is gone, as in the mock-up.
  - `?` has no row of its own: the footer names it.
  - Titles sit next to the corners as ratatui places them (`╭ harbour help`), not one `─` in as
    in the mock-up; the margins are 2 columns; `side by side (120+ cols)` takes one space.
  - The headings are bold, and the legend's words dimmed like the descriptions.
  - A single key of a pair gets its own words: `focus the sidebar`, `focus the pane`,
    `sidebar narrower`, `sidebar wider`, and `swap the halves` for either swap.
  - Below 80 columns the one-column help is clipped at the bottom on 24 rows, so the end of
    `OTHER` and the legend do not show there (the orchestrator's decision: clip, no scrolling).
- Review stopped at the 3-round limit with no must or should left; the minor findings left are listed in the pull request body.
- The phase number is 58, not 57: phase 57 (the directory picker) was already merged, so the
  branch was renamed `phase-58-help-overlay` before its first push.

## Hurdles

- `process` The phase number handed over was already taken by a merged phase → none
