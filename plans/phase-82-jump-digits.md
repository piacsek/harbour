# Phase 82: sidebar cards show the digit that jumps to them

Issue #364, the third of the sidebar series under #368, built on #363 (counts on headings,
#375). The prefix then a digit jumps to a card, but the digit has to be counted from the top of
the sidebar, headings and scrolling included. Each card that is not selected now shows its digit,
dimmed, in the column the selected card's accent bar uses.

## Verified facts

- **`App::jump_to`** (`src/app/jump.rs`) turns the position after the prefix into an index:
  `9` is `sessions.len() - 1` (saturating), any other position `position - 1`; `jump` ignores an
  index past the last card. So `9` reaches the last card whatever the count, and with 9 cards or
  fewer the last card is reached both by its own position and by `9`.
- **`Sidebar::draw`** (`src/card.rs`) draws the selected card's `▌` at the area's first column
  on every row of the card and each line from the third column; the second column is blank. It
  gets every card, in the order of `App::sessions`, so a card's index is its session's.
- **The compact layout** draws its cards in the same loop, so both layouts get the digit from
  one place.
- **Mission Control's `jump_tile`** has its own copy of the `9` rule over a page's tiles; #368
  leaves Mission Control out of scope, so it stays as it is.
- **The app tests' `inside`** (`tests/app/main.rs`) skips the border, then every `▌` and space,
  so a digit in the first column would show in a card row's text.

## Decided

- `card::reached(position, count)` is the rule `jump_to` uses, moved out of it, and
  `card::digit(index, count)` is the smallest position whose `reached` is that index, so the drawn
  digit and the jump cannot drift.
- With 9 cards or fewer the last card shows its own position, the smallest digit that reaches
  it, so `9` shows only on the ninth card or on the last of ten or more.
- The digit is drawn in the default colour, dimmed, on the card's first row only; the selected
  card keeps the bar and shows no digit.
- The app tests' `inside` skips a digit in the first column as it skips the bar.

## States

| Case | What the first column shows |
| --- | --- |
| Cards 1 to 8, not selected | `1` to `8`, dimmed, on the title row |
| The ninth of exactly nine | `9` |
| Three cards, the last | `3` (`9` also reaches it) |
| The ninth, tenth and eleventh of twelve | nothing |
| The last of twelve | `9` |
| The selected card | the bar on every row, no digit |
| Rows 2 to 4 of a card | nothing |
| An ended card | its digit, dimmed with the whole row |
| Compact layout | the same digits on each unselected card's single title row |
| A heading row | nothing |
| Narrowest sidebar (13 columns) | the digit in the bar's column; no card gets narrower |
| A CJK title | unchanged: the title starts in the third column as before |
| A sidebar with no width | nothing drawn, as for the bar |
| A card scrolled out of view | not drawn; the digits of the cards in view keep their numbers |

## Tasks

1. `tests/card/digits.rs`, red first: the digit on the first, eighth, ninth and last card, none
   on the tenth of twelve, none on the selected card, the last of three showing `3`, compact cards
   too. `card::reached` and `card::digit`, `jump_to` through `reached`, the draw.
2. Existing card rows follow; `inside` skips the digit. `tests/app/jumping.rs`: a jump with the
   digit read from the screen.
3. `scripts/screenshots.sh`, the `src/card.rs` and `src/app/jump.rs` entries in `src/AGENTS.md`,
   the fragment.

## Outcome

- Every card that is not selected shows its jump digit, dimmed, in the first column of its title
  row, in the default and the compact layout; the selected card keeps the bar. `card::reached` is
  the rule `jump_to` used, moved out of it, and the private `card::digit` is the smallest position
  `reached` maps to the card, so `jump` and the digits share one rule.
- `9` with 9 cards or fewer: `jump` takes `9` to the last card whatever the count, so the last
  of three is reached by `3` and by `9`; it shows `3`, the smallest digit. `9` shows only on the
  ninth of nine or the last of ten or more.
  `the_last_of_three_cards_shows_its_own_position_though_nine_reaches_it_too` and
  `the_ninth_of_nine_cards_shows_nine` pin it.
- Red runs: 8 of the 10 new tests in `tests/card/digits.rs` failed on the sidebar without digits
  (`left: "  ○ acme-api 1 ...3m"`, `right: "1 ○ acme-api 1 ...3m"`). The two green before the
  change were made red by breaking the code: `of_twelve_cards_the_ninth_to_the_eleventh_show_no_digit`
  by giving every card its position (`left: "9"`, `right: ""`),
  `only_a_cards_title_row_shows_its_digit` by drawing the digit one row down (`left: "1"`,
  `right: " "`); `the_prefix_then_the_digit_a_card_shows_jumps_to_that_card`
  (`tests/app/jumping.rs`) by drawing the next card's digit (`waited 10s for ["acme agent 3
  got:"]`). Each restored.
- 19 card tests that pinned an unselected card's title row with two leading spaces now pin its
  digit; the app tests' `inside` skips the digit as it skips the bar, and
  `the_selected_card_has_the_cyan_bar_on_all_four_lines` checks the card below has no bar rather
  than a blank column.
- Small choices: the digit in the default colour, dimmed; Mission Control's `jump_tile`, with
  its own copy of the `9` rule over a page's tiles, left alone since #368 leaves Mission Control
  out of scope; the help line `jump to card (9 = last)` and `harbour --help` unchanged, since both
  still hold.

## Hurdles

- none recorded
