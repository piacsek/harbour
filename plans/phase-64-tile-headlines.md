# Phase 64: Mission Control tiles show each session's repository, branch and time

A tile's top border held only its number, dot and title (phase 63), so telling two sessions on
the same title apart, or seeing how long one has waited, meant leaving Mission Control (#283).

## Verified facts

- **`zoom::info`** (`src/zoom.rs`) already draws the dot, title, repository and branch (in their
  `[colors]`, glyphs with `nerd_font`) and the time dimmed, fitted to a room: the place cut
  first, then the title, the time kept while the title has a column, the dot alone at 3 columns.
- **`App::headline_of`** (`src/app/zoom.rs`) builds that headline for any card, the title the one
  `title_of` picks.
- **`mission::label`** fitted ` <n> <dot> <title> ` itself, with the same thresholds `info` has
  once the number's two columns are taken off.

## Decided

- The issue's: the border shows the repository and branch in their `[colors]`, glyphs with
  `nerd_font`, then the time dimmed; `info` does the fitting, so the place goes first, then the
  title, and the dot stays.
- Mine: the label is ` <n>` followed by `info` as drawn on the zoomed top row, all on the left:
  ` 1 ● api-fix  acme/api · fix-auth  4m `. The issue's sketch puts the place and time at the
  right end of the border; drawing `info` whole is the smallest change and reads the same as the
  zoomed row and the side-by-side border.
- Mine: under 5 columns the label keeps its phase 63 shapes (` <n> ` from 3, nothing under).
- Not in this slice (the issue's list): state border styles, ordering, smart crop, zoom, filters.

### Drawn text

| Room | Label |
| --- | --- |
| 44 | ` 1 ● api-fix  acme/api · fix-auth  4m ` |
| 24 | ` 1 ● api-fix  acme…  4m ` |
| 14 | ` 1 ● api…  4m ` |
| 5 | ` 1 ● ` |
| 4 | ` 1 ` |

## Tasks

1. `mission::label` takes a `Headline`, the colours and the glyph flag, and draws `info` after
   the number; the tile draws `headline_of`.
2. `docs/mission-control.png` rerendered.

## Outcome

- Built as decided (#295); `docs/mission-control.png` shows the demo's tiles with their places
  and times.
- The place and time follow the title on the left, as the zoomed top row draws them, not at
  the border's right end as the issue's sketch shows.
- Review round 1 found no must or should; its one nit (a test spelling out the drawn label) was
  fixed.

## Hurdles

- none recorded
