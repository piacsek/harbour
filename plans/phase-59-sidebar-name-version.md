# Phase 59: the sidebar shows harbour's name and version

Nothing on screen says which app this is or which version runs; checking means quitting or
opening another terminal for `harbour --version` (#269). The name goes on the sidebar's top
border and the version on its bottom border, so no row, column or card is taken.

## Verified facts

- **The sidebar's top border is `state::title`** (`src/state.rs`): ` sessions ` then the counts
  above zero (` ● 1 ◉ 2 `), else the counts alone and packed (` ●1 ◉2 `), else nothing when
  there is no session. `src/app/zoom.rs` and `src/app/side.rs` call the same function for the
  zoomed top row and the side-by-side border.
- **The bottom border is `App::bordered_hint`** (`src/app/prefix.rs`): ` C-/ ? help `, dimmed
  and right-aligned, left out when it does not fit whole or the help key is `none`. While the
  prefix waits and no pane shows (a terminal under 60 columns), the waiting mark takes its place.
- **`harbour --version` prints `CARGO_PKG_VERSION`**, `0.0.0` in every build but a release
  commit's (`docs/process.md`, "Two binaries").
- **The sidebar is at least 15 columns** through the width keys (`src/app/split.rs`), so 13 inside
  the corners; `sidebar_width` in the config can set fewer.
- `md-anchor` (U+F0031) and `≈` (U+2248) are each one column wide for `unicode-width`, as every
  glyph of `src/icons.rs`.

## Decided

- The issue's: the top border reads ` <icon> harbour ` where it read ` sessions `, the icon in
  the accent colour, `md-anchor` with `nerd_font` on and `≈` with it off; too narrow, `harbour`
  goes before the counts are touched and the icon stays.
- The issue's: the bottom border shows the version dimmed and right-aligned after the help
  hint; `0.0.0` shows `dev`, any other version `v<version>`; too narrow for both, the hint goes
  first, then the version; nothing is cut.
- Mine: only the sidebar changes. The zoomed top row and the side-by-side border keep
  ` sessions `: the issue asks for the sidebar's borders, and `state::title` stays theirs.
- Mine: the hint moves to the left of the bottom border, as in the issue's mock-up, so the
  version can sit right-aligned. Both show when their widths together fit inside the corners.
- Mine: the icon goes once the packed counts do not fit beside it (four counts at the narrowest
  sidebar), so no count is cut where it fits today.
- Mine: while the waiting mark takes the bottom border (no pane shown), it takes it whole, the
  version included, as it takes the hint today.
- The version is read from `CARGO_PKG_VERSION` at build time; `Cargo.toml` is not touched.

### The top border

Widths are the room inside the corners. `nerd_font` on draws the same text with U+F0031 in
place of `≈`, one column as well, so its rows are the same.

| Room | Counts | Drawn |
| --- | --- | --- |
| 38 (a 120-column terminal) | none | ` ≈ harbour ` |
| 38 | working 1 | ` ≈ harbour ● 1 ` |
| 38 | 1, 2, 3, 4 | ` ≈ harbour ● 1 ◉ 2 ○ 3 · 4 ` |
| 13 (narrowest) | none | ` ≈ harbour ` |
| 13 | working 1 | ` ≈ ● 1 ` |
| 13 | working 1, blocked 2 | ` ≈ ● 1 ◉ 2 ` |
| 13 | 1, 2, 3 | ` ≈ ●1 ◉2 ○3 ` |
| 13 | 1, 2, 3, 4 | ` ●1 ◉2 ○3 ·4 ` (the icon would cut a count) |
| 5 | none | ` ≈ ` |
| 2 | none | nothing: the border stays whole |

A CJK name is not drawn on these borders: no session's title or name reaches them.

### The bottom border

The hint is ` C-/ ? help ` (12 columns with its spaces) with the default prefix and keys.

| Room | Version | Drawn |
| --- | --- | --- |
| 38 | `0.0.0` | ` C-/ ? help ` left, ` dev ` right |
| 38 | `0.41.2` | ` C-/ ? help ` left, ` v0.41.2 ` right |
| 38 | `10.100.1000` | ` C-/ ? help ` left, ` v10.100.1000 ` right |
| 13 (narrowest) | `0.0.0` | ` dev ` right |
| 13 | `0.41.2` | ` v0.41.2 ` right |
| 13 | `10.100.1000` | nothing: 14 columns do not fit |
| 20 | `0.41.2` | ` v0.41.2 `: 12 + 9 do not fit 20 |
| 21 | `0.41.2` | both |
| 38, help key `none` | `0.41.2` | ` v0.41.2 ` right |
| 4 | `0.0.0` | nothing |

## Tasks

1. The plan, its index and metrics rows; the top border's table in `tests/state.rs` (red), then
   `state::sidebar_title` and the sidebar drawing it with the icon in the accent.
2. The bottom border's table for the version label and the fitting (red), then the sidebar
   drawing it; the screenshots rerendered; the fragment.

## Outcome

- The sidebar's top border reads ` ≈ harbour ` (`md-anchor` with `nerd_font` on) before the
  counts, the icon in the accent; `state::sidebar_title` owns it and its table is in
  `tests/state.rs`. The zoomed top row and the side-by-side border keep ` sessions `
  (`state::title`), since the issue asks for the sidebar's borders.
- The bottom border holds the help hint on the left and the version on the right, both dimmed,
  from `src/footer.rs` (`version`, `fitted`), its table in `tests/footer.rs`. The hint moved
  from the right to the left, as in the issue's mock-up.
- Smallest options picked: the hint and the version show together when their widths (each with
  a space on either side) add up to the room, with no extra border column required between them;
  the icon goes once the packed counts do not fit beside it, and the packed counts without it are
  drawn even when they do not fit either, clipped at the corner as before this phase (#287); the
  waiting mark, when no pane shows, takes the whole bottom border, version included; the version
  uses the same `DIM` as the hint.
- At the narrowest sidebar (15 columns) a working-tree build shows ` dev ` and no hint, as the
  issue's drop order says; a release shows ` v<version> ` while it fits whole.
- Tests that found the sidebar by its old title word now build it from `state::sidebar_title`
  (`sidebar_name` in `tests/app/main.rs` and `tests/e2e/borders.rs`); the finder popup keeps its
  own ` sessions ` title.
- Every screenshot showing the sidebar was rerendered.
- Review stopped at the 3-round limit with only minor findings left, listed in the PR body.

## Hurdles

- `test-seam` about forty tests found the sidebar by its title word `sessions`, so renaming it
  touched thirteen test files; they now build the name from the production function → code
