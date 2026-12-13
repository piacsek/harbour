# Phase 79: every repository in the sidebar gets its own heading

Issue #362, the first of the sidebar series under #368. A repository with a single session has
no heading today: its name sits on its card's third line, so nothing closes the group above it
and the card reads as that group's last member. Every repository now gets the heading groups
have, a single session included, and no card carries the repository on its third line.

## Verified facts

- **`Card::in_group`** (`src/card.rs`) drops the repository from line 3 and, on a group's first
  card, sets the header the sidebar's `items` draws above it. `src/app/draw.rs` calls it from
  `group::member` (`src/group.rs`): `Alone` (a group of one) leaves the card as it is, `First`
  and `Later` call `in_group(true)` and `in_group(false)`. `App::members` (`src/app/group.rs`)
  is its only caller.
- **`App::regroup`** runs on every frame before the draw, so the cards reach `Sidebar::draw`
  with each repository's cards next to each other. `J`/`K` go through `group::step` and
  `group::order`, which never read `member`.
- **A folder outside a repository** has its folder's name as `Place::repository`
  (`repo::place`, `name_of`), the name a lone card shows on its third line today.
- **The zoomed row** (`src/zoom.rs` `info`), the side-by-side border and Mission Control's tiles
  build their headline from `zoom::info`, which carries its own `Kind::Repository`; none reads a
  `Card`.
- **`tests/card/`** draws most cards alone or two of `acme-api` side by side without
  `in_group`, so their rows start at row 0 with no heading; the icon tests of line 3 start with
  the repository glyph.
- **The demo** (`src/demo.rs`) has lone cards of `acme-web`, `acme-docs` and `acme-cli`, so
  `docs/details.png` shows the change with no new demo data.

## Decided

- The sidebar decides the heading itself: a card heads its run when it is the first card or
  its repository differs from the card above it. `in_group`, `group::member`, `Member` and
  `App::members` go, since nothing calls them after that (the dead code rule).
- Line 3 holds the branch and the pull request only, on every card.
- The heading keeps today's look: the name dimmed, a space and a `─` rule to the edge, the rule
  only when a column is left after the space, never selected, left out when its card's first
  row has no room below it.
- The scroll is unchanged in its rule: it keeps the selected card whole, with its heading when
  the height allows. Since every first card of a repository now has one, a single card in a
  repository scrolls with its heading too.

## States

| Case | What the sidebar shows |
| --- | --- |
| One card, in a repository | `acme-api ───` above it; line 3 its branch and pull request, empty with neither |
| One card, in a folder outside a repository | the folder's name as the heading |
| Two repositories of one card each | a heading above each card, the blank line between cards kept above the second heading |
| A group of two then a lone card | the group's heading, its two cards, then the lone card's heading |
| Narrowest sidebar (13 columns), a long name | the name cut with `…`, no rule |
| Narrowest sidebar, a CJK name | cut between wide characters, the rule counted in columns |
| Too short for the heading above the selected card | the selected card whole, the heading scrolled out |
| A heading with no room for its card's first row below it | not drawn |
| With icons | line 3 starts with the branch glyph; no repository glyph on any card |
| Zoomed row, side-by-side border, Mission Control tile | the repository as before |

## Tasks

1. The sidebar heads every repository's first card and line 3 drops the repository
   (`tests/card/`, red first: the exact lines of a lone card change, one test pins the heading
   over a lone card). `in_group`, `group::member`, `Member` and `App::members` go.
2. The app-level and end-to-end strings that waited for the repository on a lone card's third
   line follow; `tests/app/cards.rs` proves the heading over a lone session and a folder's name
   as the heading outside a repository.
3. `scripts/screenshots.sh`, the `src/card.rs` and `src/app/group.rs` entries in
   `src/AGENTS.md`, the fragment.

## Outcome

- Every repository's first card in the sidebar has the heading groups had, a lone card and a
  folder outside a repository included; line 3 of every card holds only the branch and the pull
  request. The zoomed row, the side-by-side border and Mission Control's tiles keep the
  repository, and `J`/`K`, the scroll and the order of the cards are unchanged.
- The sidebar decides the heading from the cards' order (`items` in `src/card.rs`); `in_group`,
  `group::member`, `Member` and `App::members` are gone.
- `tests/card/` rows shift by the heading's row; the card tests that cut a line through the
  repository now cut it through the branch or the pull request. The end-to-end colour test of
  `[colors]` moved from the repository to the branch, the only fact colour left on a card; the
  zoomed row's repository colour stays covered in `tests/app/zoom_border.rs`.
- The demo's tests at 26 rows waited for its last card, which the extra headings pushed below
  the sidebar; they run at 28 rows.
- #365 (#370) gave each card and item its own rows while this phase was built; the heading over
  a lone card is an `Item` of 1 row like a group's.
- Review round 1: one should, fixed in one commit: `harbour --help` and `src/AGENTS.md` still
  said the `[colors]` table colours a card's repository; the help now says `repository` colours
  the zoomed headline and Mission Control, and `docs/help.png` is rerendered. Round 2 was clean.

## Hurdles

- `process` Phase 78 (#361) and #365 (#370) merged while this branch was unshipped, so the screenshots were shot three times and `src/card.rs` and `src/AGENTS.md` met conflicts twice → none
- `review-loop` Round 1 found `harbour --help` still promising a repository colour on cards; the grep for text about line 3 missed the help's wording "a card's repository" → code
- `test-seam` App and card tests count the first card's rows from the sidebar's top, so a heading over a lone card moved about thirty row numbers across nine test files → none
