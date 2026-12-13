# Phase 85: sidebar cards show a session's last prompt again

Asked by the owner directly (no issue). Phase 83 (#377) made the compact sidebar the only one
and with it dropped the one place a card drew the session's last prompt, while
`src/transcript.rs` and `src/rollout.rs` still read it. This phase answers the backlog line
"Show a session's last prompt again somewhere, or stop reading it": an unselected working or
idle card shows it again, dim, on the line under its title. Phase 85 is a multiple of 5, so it
opens with the sweep of phases 81 to 83.

## Verified facts

- **`Card::new`** (`src/card.rs`) keeps `doing` only for an ended card (`exited`, why it cannot
  resume) and a waiting one (what it waits for); before #377 a working or idle card's `doing`
  was `facts.prompt`, cleaned, dim (`git show 7b48544:src/card.rs`).
- **`Card::rows`** gives an unselected card its rows by its state alone: idle, ended or unknown
  1, working 2, waiting 3; the selected card 4. `lines` draws a waiting card's reason on line 2
  with `fit`, its facts on line 3; every other unselected card its facts on line 2.
- **`selected_lines`** draws line 2 from `doing`, so a working or idle card's prompt must not
  reach it: phase 17's rule, the live pane beside the selected card already shows it.
- **`Facts::prompt`** is the transcript's `last-prompt` (`src/transcript.rs`) or a rollout's
  latest `UserMessage` (`src/rollout.rs`), kept to its first 4 KiB, an empty one ignored.
- **The demo** gives its working card (`Fix the flaky retry test`) and its idle card (`Bump
  acme-web to the new client`) a last prompt; the `details` shot presses `j`, so the waiting
  card is selected and both show their prompt in `docs/details.png`.
- **`harbour --help`** says nothing about a card's rows, so it does not change.

## Decided

- An unselected working or idle card with a last prompt shows it, dim, fitted to one line with
  `fit`, on the line under its title: working is title, prompt, facts (3 rows), idle title,
  prompt (2 rows). Without one (none read, or empty once cleaned) the card keeps 2 and 1 rows,
  with no blank row.
- The selected card shows no prompt while working or idle. Exited, stopped, unknown and waiting
  cards are unchanged. Mission Control and zoom are out of scope.
- The prompt is a field of its own on `Card`, beside `doing`, so `selected_lines` never sees it.

## States

| Case | What the user sees |
| --- | --- |
| Unselected working card with a prompt | title, the prompt dimmed, the facts (3 rows) |
| Unselected working card without a prompt | title, the facts (2 rows) |
| Unselected idle card with a prompt | title, the prompt dimmed (2 rows) |
| Unselected idle card without a prompt | title (1 row) |
| A prompt of spaces or control characters only | as without a prompt |
| A prompt the same as the title the card draws (a Codex card's first prompt) | as without a prompt |
| A renamed card whose old title was its prompt | the prompt shows under the new name |
| Selected working or idle card | 4 rows, line 2 blank, as today |
| Waiting, exited, stopped, unknown card | as today; a prompt never shows |
| A long prompt | one line, cut with `…` at the sidebar's edge |
| Narrowest sidebar (13 columns), a CJK prompt | cut with `…` between wide characters |
| The transcript changes its last prompt | the card shows the new one on the next draw |
| The selected card scrolls as a card above grows | it stays whole (the scroll already reads each card's rows) |

## Tasks

1. Red first (`tests/card/compact.rs`): an unselected working card with a prompt takes 3 rows
   with the prompt dimmed under its title, an idle one 2; without a prompt or with an empty one
   they keep 2 and 1; a long and a CJK prompt are cut at the narrowest sidebar; the selected
   card hides it. `Card` keeps the prompt and `rows` and `lines` read it.
2. Red first (`tests/app/`): an unselected session's last prompt read from its transcript shows
   under its title. `src/AGENTS.md`, `tests/AGENTS.md`, the screenshots, the fragment, the
   backlog line out of `PLAN.md`.

## Outcome

### Sweep

Phases 81 to 84, `scripts/sweep-report.sh 81`, rerun once phase 84 (#381) was on `main` (8
hurdles: `test-seam` 4, `process` 2, `review-loop` and `tooling` 1 each; 4 went `→ none`).
Phase 83's and 84's ready, merged and released were read from GitHub; this phase backfills 84's
row. The owner decided in advance that every finding becomes an issue and that no rule changes.

- `process` (81, 83, both `→ none`): the builder's brief stated something about the code that
  did not hold (no screenshot change in 81, an unknown config key skipped in 83), found only
  mid-build; 83 stopped and asked → issue #378.
- `test-seam` (83 twice, `→ code`): once cards shrank, four scroll tests passed without
  scrolling and waits for text no card drew passed at once or timed out, caught only by
  reading → issue #379, blocked by #373, which rewrites the same tests.
- Not findings: 81's expectations written at a width that cuts the line and 82's test helper
  widened past need (each `test-seam`, `→ none`) are two different one-offs; 84's `review-loop`
  (the search missed the first page's commands) and `tooling` (`src/topics.rs` over the
  700-line cap, split) are one-offs fixed in code. A file over its cap also came up in 76; both
  times the cap did its job and the split was cheap, so no new issue.
- Metrics: 1 review round in each of 81 to 83 and 2 in 84 (2 in each of 76 to 80). Reviewer
  tokens per round 1: 183027, 116347, 182407, 127985 (84's round 2: 135480), within the 100179
  to 183027 of every round 1 since phase 76 (80's unknown): no drift. Build start to release:
  36 min 59 s, 37 min 15 s, 50 min 31 s, 55 min 0 s; the builder's last figures (289936, 196587,
  362389, 327760) follow each phase's size. Process drift: none; every phase had a worktree, a
  review and a metrics row.

### What shipped

- An unselected working or idle card with a last prompt shows it, dimmed and cut to one line,
  under its title: working 3 rows (title, prompt, facts), idle 2. Without one, or with one empty
  once cleaned, the card keeps 2 and 1 rows. The selected card, and waiting, exited, stopped and
  unknown cards, are unchanged. `docs/details.png` shows the prompt on the demo's working and
  idle cards.
- `Card` keeps the prompt in a field of its own, only for a working or idle card, so the
  selected card's line 2 (`doing`) never sees it; `rows` adds its row and `lines` draws it where
  a waiting card draws its reason. `indented` draws both, and the selected card's line 2.
- Red runs: 5 of the 11 new tests in `tests/card/compact.rs` failed on the card without the
  prompt (`left: "    fix-retry · #40 · 1 subagent · tasks 0/1"`, `right: "    fix the flaky
  retry test"`). The 6 green before the change were made red by breaking the code, then
  restored: the two empty-prompt tests by taking the prompt uncleaned (`left: ""`), the waiting,
  exited, unknown and selected ones by drawing the prompt first on a waiting card, giving every
  state its prompt row, and drawing it on the selected card's line 2.
  `an_unselected_working_session_shows_its_last_prompt_under_its_title` (`tests/app/`) by
  dropping the prompt in `Card::new` (`waited 10s for ["fix the login test"]`).
- Review round 1: one should, fixed in one commit: a Codex card's title is its first prompt
  and its prompt the latest, so until a second prompt the card drew the same text twice (the
  demo's `acme-cli` card). A card now leaves out a prompt equal to the title it draws, read at
  draw time so a given title counts: `a_working_card_whose_last_prompt_is_its_title_keeps_two_rows`
  and `an_idle_card_whose_last_prompt_is_its_title_keeps_one_row` failed first (`left: "    fix
  the flaky retry test"`); `a_renamed_card_shows_the_last_prompt_its_old_title_repeated`, green
  first, was made red by comparing with the transcript's title in `Card::new`, then restored.
- Review round 2: one should, fixed in one commit: the first `### Sweep` left phase 84 to the
  next sweep, which starts after this one and would never read it. Once phase 84 (#381) merged,
  `origin/main` was merged in, the sweep rerun over 81 to 84, and phase 84's row backfilled.
- Review round 3 was clean, at 22:11:47Z: 1 h 5 min 9 s from build start, 3 rounds.
- `a_heading_counts_only_its_own_groups_sessions` reads the second heading a row lower: its
  working card has a prompt, so it takes 3 rows.
- The backlog line "Show a session's last prompt again somewhere, or stop reading it" is
  answered and removed from `PLAN.md`.

## Hurdles

- `review-loop` Round 1 found a Codex card drawing the same text twice: its title is its first prompt and its prompt the latest, which the plan's states table did not list → code
- `process` The first `### Sweep` left phase 84, still in flight, to the next sweep, but the sweep report starts after the newest `### Sweep`, so phase 84 would never have been swept; round 2 caught it, and the sweep was rerun over 81 to 84 once 84 merged → code
- `ci` A second `version` run, started by the PR body's edit, hung in "Complete job" while GitHub's API answered 502 and was cancelled at its 10-minute limit; one rerun passed in 8 s → none
