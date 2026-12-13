# Phase 80: each repository heading counts its sessions by state

Issue #363, the second of the sidebar series under #368. Phase 79 gave every repository a
heading; it names the repository and draws a rule to the edge. To see how a repository's
sessions are doing, one still reads each of its cards. Each heading now ends with its own
sessions' counts by state, in the form the sidebar's top border already uses for all of them.

## Verified facts

- **`Card::header_line`** (`src/card.rs`) draws the heading: the name cut by `text::fit`, a
  space and a `─` rule to the edge when a column is left after the space, the whole line dimmed.
  `Sidebar::draw` calls it for every `Item` with `header` set, which `items` puts above the first
  card of each run of one repository.
- **A card knows its `State`** (`Card::state`, from `State::of` with its exit and record), the
  same state the top border counts.
- **The top border's counts** come from `state::tallied` (private): for each of working,
  blocked, idle and unknown above zero, the dot (working yellow, blocked red, idle and unknown
  in the default style) and `{gap}{count} `, each count followed by a space. `named_title`,
  `title` and `sidebar_title` call it; `state::counts` folds `(exited, record)` pairs into
  `Counts`, an exited session counted as idle.
- **The time on a card's line 1** ends at the sidebar's last column, so counts ending there line
  up with it.
- **`docs/details.png`** shows the demo's sidebar with its headings, so the change shows with no
  new demo data.

## Decided

- `state::tally` draws the counts above zero, each dot in its state's colour followed by a
  space and its count, the counts separated by one space, with nothing after the last; the
  private `tallied` builds on it, so the top border reads as before. `Counts::of` folds states
  into counts, and `state::counts` builds on it.
- The heading is the name and the rule dimmed, a space, then the tally, its last count at the
  sidebar's last column, like the time on line 1.
- Counts show only with at least one column of rule before them; otherwise the heading is
  today's (the counts go first, then the rule, the name is cut last).
- A group's counts cover every card of its run, whether scrolled into view or not, except a
  stopped one, which the top border leaves out too.

## States

| Case | What the heading shows |
| --- | --- |
| Two idle cards, 30 columns | `acme-api ─────────────── ○ 2` |
| One card of each state | `acme-api ─── ● 1 ◉ 1 ○ 1 · 1`, in the top border's order |
| A group whose cards share one state | that state's count alone |
| An exited card | counted under `○`, as in the top border |
| A stopped card (remembered, not running) | left out, as in the top border; a group of only stopped cards shows no counts |
| Room for the name and the counts but no column of rule | today's heading, no counts |
| Narrowest sidebar (13 columns), a short name | `acme-api ──`, no counts |
| Narrowest sidebar, a long name | the name cut with `…`, no rule, no counts |
| Narrowest sidebar, a CJK name | cut between wide characters, no counts |
| A CJK name with room for counts | the rule counted in columns, the counts at the edge |
| A group partly scrolled out of view | the counts of all its cards |
| A session changes state | the heading's counts follow on the next frame |
| Selected card in the group | the heading is never drawn selected |

## Tasks

1. `tests/card/groups.rs`, red first: exact heading lines with counts, with too little room for
   them and for a group whose sessions share one state; the dots' colours. `state::tally`,
   `Counts::of`, the heading takes its run's counts. Existing heading rows follow.
2. `tests/app/status.rs`: a heading's counts follow a change of state.
3. `scripts/screenshots.sh`, the `src/card.rs` and `src/state.rs` entries in `src/AGENTS.md`, the
   fragment.

## Outcome

### Sweep

Phases 76 to 79, `scripts/sweep-report.sh` (8 hurdles: `review-loop` 3, `tooling` 2,
`api-shape`, `process` and `test-seam` 1 each; 3 went `→ none`). Phase 79's ready, merged and
released were read from GitHub. The owner decided in advance that every finding becomes an
issue or is declined and that no rule changes.

- `test-seam`: tests find a card's rows by their number from the sidebar's top, so a row added
  above a card renumbers them (79 `→ none`, about thirty rows across nine files; 44 before it,
  seven tests). The compact sidebar of #366 and #367 changes card heights next → issue #373.
- `process`: 79's branch met phase 78 and #365 in `src/card.rs`, `src/AGENTS.md` and the
  screenshots (`→ none`; 7, 25, 27 to 29 and 32 before it). Declined: the owner's order in #368
  runs #365 beside the heading issues on purpose, the lane rule of the orchestration skill
  already says overlapping code shares a lane, and the merge rule resolved it.
- `review-loop` (76, 77, 79): three one-offs of their feature (a check on the UI thread, a path
  cut from its end that the demo's relative paths hid, a help sentence the grep missed), each
  fixed in code. Declined.
- `tooling` (76 a test file over its cap, 78 BSD sed and a `git checkout` that dropped uncommitted
  edits): two different problems, the second a one-off. Declined.
- `api-shape` (77, Codex's `exec` custom call): a fact of Codex, fixed in code. Declined.
- Metrics: 2 review rounds in each of 76 to 79. Reviewer tokens per round 1 were 106617,
  154777, 100179, 131885 and per round 2 130958, 186027, 120471, 148385: no drift. Build start to
  release took 39 min 44 s, 1 h 0 min 13 s, 49 min 35 s and 1 h 16 min 35 s; the builder's last
  figures (187109, 281544, 184000, 284070) follow each phase's size. Process drift: none; every
  phase had a worktree, a review and a metrics row.

### What shipped

- Each repository heading ends with its run's counts by state, stopped cards left out as the
  top border leaves them out, the last count at the sidebar's
  last column; with less room than a column of rule before them the heading is phase 79's.
  `state::tally` draws the counts and the top border's titles build on it; `Counts::of` folds
  states, and `state::counts` builds on it.
- Red runs: 13 of `tests/card` failed on the heading without counts (`left: "  acme-api
  ───────────────────"`, `right: "  acme-api ─────────────── ○ 1"`). Green on their first run,
  `a_heading_with_no_room_for_a_column_of_rule_before_its_counts_drops_the_counts_first` was made
  red by letting the counts show with no rule, and `a_headings_counts_follow_a_change_of_status`
  (`tests/app/status.rs`) by counting every card as working (`waited ... for the idle count`);
  both restored.
- Every sidebar screenshot under `docs/` rerendered; `docs/details.png` shows `● 1 ◉ 1`, `○ 2`
  and `· 1` on the demo's headings. `kind: feat` fragment.
- Review round 1: one should, fixed in one commit: a stopped card counted under `○` on its
  heading while the top border and `harbour status` leave stopped sessions out, so three
  remembered sessions after a restart read `○ 3` on the heading and nothing in the title. A card
  now knows it is stopped and `group_counts` skips it;
  `a_heading_leaves_its_stopped_sessions_out_of_its_counts_as_the_title_does` and
  `a_heading_of_only_stopped_sessions_shows_no_counts` failed first (`○ 3` for `○ 1`, `○ 2` for
  no counts).
- `origin/main` (phase 81, #374) merged in: the compact layout's headings go through the same
  `header_line`, so they show the counts too; two of its tests in `tests/card/compact.rs` that
  pinned a heading without counts now pin it with them.
- Review round 2 was clean, at 19:29:58Z: 49 min 41 s from build start, 2 rounds.

## Hurdles

- none recorded
