# Phase 68: Codex sessions come back after a restart and can be resumed

Codex cards (phase 62) are never remembered: after harbour restarts they are gone. This phase
remembers them as Claude Code's cards are, brings them back stopped, and resumes one with Enter
as `codex resume <id>` in its directory (#275). A resumed card follows its own rollout by id,
never by the time search, which never finds a resumed conversation (#302).

## Verified facts

- **`codex resume [SESSION_ID]`** resumes "a previous interactive session" by its UUID
  (`codex resume --help`); global options go before the subcommand (`codex [OPTIONS] <COMMAND>`).
  `codex fork` is the separate command that makes a new session from an old one.
- **A rollout's file name ends in its session id**: in every local rollout (key names and
  equality checks only, no value printed) `session_meta.payload.id` equals `payload.session_id`
  and is the last 36 characters of the file name before `.jsonl`.
- **A resume appends to the original rollout.** No local session id is in more than one file,
  every rollout has exactly one `session_meta` line, and `resume` keeps the id where `fork` makes
  a new one, so a resumed conversation keeps writing its first rollout, in its first day folder,
  created before the resume. No local rollout was resumed on a later day, so this rests on the
  help and the structure, not on a seen resume.

## Decided

- **The saved id is the rollout's `session_meta` id**, read from the first line the search
  already reads; the card's directory, title, given title and position are saved with it, as
  for Claude Code.
- **Codex has its own memory**: the remembered sessions live under the fingerprint of the Codex
  sessions folder, as Claude Code's live under its projects folder, so neither agent recalls the
  other's cards. Recalled cards take the app's agent, as before.
- **A rollout is found by id** by its file name, `rollout-*-<id>.jsonl`, in any day folder.
- **Enter on a stopped Codex card** runs the session command up to its `codex` word (a wrapper
  such as `env` or `npx` kept), then its options, then `resume <id>`, in the card's directory: a
  subcommand or a prompt in the session command, and what follows it, is left out, as
  `codex resume --last` or `codex "<prompt>"` would pick another conversation, and so are
  `-i`/`--image` and their images, which belonged to the first ask. A command with no `codex`
  word is kept whole. A card whose rollout is gone is dropped with "This conversation is gone: Codex no
  longer has it."; recall leaves out a card whose rollout is gone, as for a transcript.
- **A resumed card follows its own rollout**, found by id when it resumes and then at most every
  5 s until found, wherever its day folder is. It reads the rollout from the start; when longer
  than a MiB, its first MiB for the first message and the branch, then its last MiB. It is idle
  until a turn line written after the resume. A card alone in its directory still moves to a
  rollout created after the resume (`/new`).
- **A Codex card that moves to another rollout keeps the first one remembered**: a lone card
  takes any newer rollout in its directory, which may be another terminal's Codex, so the
  conversation it left stays saved and comes back stopped at the next start, unless the card is
  forgotten (`x`, `X`, the tidy), which forgets the conversations it left too.
- **A Codex card reads no task list**: the task folder is Claude Code's.
- `x` and `X` forget a stopped Codex card through the same path as Claude Code's.

## Outcome

### What shipped

- `Agent::resume` (`tests/agent.rs`); `rollout::located`, `rollout::existing`, the found rollout's
  session id, `Transcript::resuming` and no task list for Codex (`tests/transcript/resumed.rs`);
  Codex cards remembered, recalled, resumed on their own rollout, dropped when it is gone,
  forgotten with `x` and tidied (`tests/app/codex_resume.rs`); Codex's own memory in `src/tui.rs`
  and the whole round trip through the real binary (`tests/e2e/cards.rs`, with
  `tests/fixtures/codex-agent.sh` taking `resume <id>`).
- Red runs: `tests/agent.rs` and `tests/transcript/resumed.rs` first failed to compile (no
  `Agent::resume`, `rollout::located`, `rollout::existing`, `Transcript::resuming`); the session
  id and the task list tests were made red by dropping the id and the agent check. Three app tests
  (a gone rollout left out at recall, the resumed card following its rollout, the gone message)
  failed on their assertions; the four green on their first run were made red by breaking recall,
  the `resume` argument, the id and the forget, then restored. The tidy test failed against the
  old `src/app/tidy.rs`. The end-to-end test failed until `src/tui.rs` handed Codex its memory,
  and again with `resuming` taken out.
- `kind: feat` fragment.

### Decided while building

- Stopped Codex cards tidy by their rollout's modification time, as Claude Code's do by their
  transcript's; without it they never aged.
- The gone message names the agent: `This conversation is gone: Codex no longer has it.`
- A rollout is found by id from its file name only; reading every first line at recall would
  read about 22 KiB a rollout.
- Review round 1: a switch keeps the remembered conversation it leaves (replacing it lost it
  for good); a rollout over 1 MiB reads its first MiB for the title and branch, which also gives
  a card that switches to a long rollout its title, branch and folder (#301); a resumed card is
  idle until a new turn line; an id is looked for at most every 5 s; a switch to a rollout with
  no id leaves the card no id; Codex's resume keeps only the session command's options; harbour
  not seeing a Codex conversation open elsewhere is a known limit.
- Review round 2: a wrapper before `codex` is kept and `-i`/`--image` dropped from a resume; only
  a resumed card ignores the turn lines it found, so a fresh card that finds its lost rollout
  again keeps its turn; a long rollout's start gives only its title, branch and folder; forgetting
  a card forgets the conversations it left.
- Review round 3, the last allowed, found no must; its should findings became #305 (a resume
  behind `env CODEX_HOME=...` or with `--` before a prompt) and #306 (a resumed card that briefly
  loses its rollout can take another one or look idle).
- This fully fixes #302's resume case for a card harbour resumed itself; a `/resume` typed inside
  a running Codex, or a `session_command` of `codex resume --last`, is still searched by time.

## Hurdles

- `test-seam` an in-process script's arguments start at `$0`, not `$1`, so the first resume test
  waited for the wrong text → none
- `test-seam` the first long-rollout test padded its filler by replacing text the line never
  held, so the file stayed small and the test passed on old code → none
- `test-seam` the first tidy test kept its only card because the selected card is never tidied
  → none
