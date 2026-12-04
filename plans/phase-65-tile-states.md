# Phase 65: Mission Control tiles show at a glance which sessions wait on you

Every Mission Control tile had the same plain border (phase 63), so a session waiting on you
looked like any other until you read its dot (#284).

## Verified facts

- **`State`** (`src/state.rs`) gives a card's state from its exit and its registry file:
  `Blocked` (waiting, red), `Working`, `Idle`, `Exited` (a stopped card is `Exited` too, as
  `Entry::ended` counts it), `Unknown`.
- **`Headline::age`** (`src/zoom.rs`, filled by `App::headline_of` in `src/app/zoom.rs`) is the time since the status last changed, or since
  the session exited, as `card::age` writes it (`2h`).
- **`state::sidebar_title`** fits ` <icon> harbour ` before the counts, dropping the name first,
  then packing the counts; `mission::title` drew ` <icon> mission control` with no counts.

## Decided

- The issue's: working a plain border; waiting a heavy border (`BorderType::Thick`) in the
  waiting dot's colour with `waiting on you` on the bottom border; idle, exited and stopped the
  border and the body dimmed with `idle <time>` or `exited` on the bottom border; selected, the
  border in the accent whatever the state, a waiting tile keeping its heavy border; the title
  bar shows the counts as the sidebar's border does.
- Mine: a stopped card's bottom border reads `stopped`, as the session finder writes it.
- Mine: an unknown state draws as working: a plain border and no note.
- Mine: the note sits at the right end of the bottom border, flush with the corner, in the
  border's style; a note wider than the room is left out whole, never cut.
- Mine: the selected tile keeps its bold beside the accent.
- Mine: an idle session with no time yet reads `idle`.
- Mine: the title bar is the sidebar's title with `mission control` in place of `harbour`
  (`state::named_title`), so it fits the same way: the name dropped first, then the counts packed.
- Not in this slice (the issue's list): ordering, smart crop, zoom, filters.

### States

| State | Border | Style | Bottom note | Body |
| --- | --- | --- | --- | --- |
| working | plain | none | none | as drawn |
| unknown | plain | none | none | as drawn |
| waiting | heavy | red | ` waiting on you ` | as drawn |
| idle | plain | dim | ` idle 2h ` | dim |
| exited | plain | dim | ` exited `, or ` exited 1 ` with the code in red | dim |
| stopped | plain | dim | ` stopped ` | dim |
| any, selected | heavy when waiting, else plain | accent, bold | as above | as above |

## Tasks

1. `mission::border`: the border type and style by state and selection; the tile draws it.
2. `mission::note`: the bottom border's note; the tile draws it on the right.
3. The body of an idle, exited or stopped tile dimmed.
4. `mission::title` takes the counts through `state::named_title`.
5. `docs/mission-control.png` rerendered.

## Outcome

### Sweep

Skipped at the owner's word on 2026-12-04.

### What shipped

- Built as decided (#297); `docs/mission-control.png` shows the demo's working, waiting, idle,
  exited, unknown and stopped tiles and the counts in the title bar.
- A tile's labels take its border's style where they have no colour of their own, so a waiting
  tile's title reads in the waiting colour and an idle one's dimmed.
- Review round 1 found one should (a test opening Mission Control before its second session
  was read; it now waits for the title bar to count both) and four nits, all fixed: an exit with
  a code or signal shows it in red on the bottom border, as the card's `card::exited` draws it.
- Review round 2 found no must or should; its two nits were fixed: a one-row tile leaves its
  note out, which would cover its top label, and this plan's citation of `Headline::age`.
- Red runs: `tests/mission.rs` (`border`, `note`, `title` with counts) first failed to compile or
  against a stub; the three `note` tests green on the stub went red once the code they cover
  was broken. `tests/app/mission.rs` went red before each wiring: the heavy border, the waiting
  note, the dimmed idle and stopped bodies, the counted title bar.

## Hurdles

- none recorded
