# Phase 70: A Codex session shows when it is waiting on you

A Codex card turns to the waiting dot (`◉`) with what it waits for, as Claude Code's cards do,
through Codex's hooks (#274). Codex cards (phase 62) read only the rollout, which carries no
approval event, so a Codex session asking for approval showed as working.

## Verified facts

Read only from `codex --help`, the `--help` of its subcommands, `codex --version` (codex-cli
0.156.1) and the schemas the installed binary carries (`codex app-server generate-json-schema`
run with `CODEX_HOME` in a scratch folder, and the hook input schemas embedded in the binary).
No Codex session was run and nothing under the real `~/.codex` was read or written.

- **Codex fires these hook events** (`HookEventName`): `PreToolUse`, `PermissionRequest`,
  `PostToolUse`, `PreCompact`, `PostCompact`, `SessionStart`, `SessionEnd`, `UserPromptSubmit`,
  `SubagentStart`, `SubagentStop`, `Stop`, `Interrupt`.
  - Approval requested: `PermissionRequest`, whose input holds `session_id`, `tool_name`,
    `tool_input`, `cwd`, `turn_id` and `hook_event_name`.
  - Turn complete: `Stop` (and `Interrupt` for a turn the user stops).
  - Input needed: no event. A question Codex asks the user (`request_user_input`) fires no hook.
- **Hooks live in `config.toml`** as `[[hooks.<Event>]]` matcher groups holding
  `[[hooks.<Event>.hooks]]` handlers of `type = "command"` and a `command`
  (`ConfiguredHookMatcherGroup`, `ConfiguredHookHandler`); a `PermissionRequest` hook that prints
  nothing leaves the prompt to the user.
- **A new hook runs only once trusted**: Codex records a `trusted_hash` per hook under
  `hooks.state` and asks at start ("Hooks need review": review, trust all, or continue without
  them); `--dangerously-bypass-hook-trust` skips that. Harbour never writes a trust hash.
- **The hook's `session_id` is the session's id**, which the rollout's `session_meta` `id`
  carries (phase 68), so a status file keyed by it names the card's conversation.

## Decided

- **`harbour codex-hook`** reads the hook's JSON on stdin (up to 16 MiB), writes
  `{"event":"<hook_event_name>"}` to `<state>/harbour/codex/<session_id>.json` (0700 folder, 0600
  file, staged and renamed), prints nothing and always exits 0, so it never answers or blocks a
  prompt. A `session_id` other than letters, digits and `-` (at most 64) writes nothing.
- **Harbour installs its hook for `PermissionRequest`, `PostToolUse`, `Stop` and `Interrupt`**:
  the first marks the card waiting, the others end the wait (approved and run, turn over,
  interrupted). The command runs `harbour codex-hook`, found on the `PATH` Codex runs it from.
- **Installed at every Codex start** (a new card or a resume, never under Claude Code or in the
  demo), before the session starts so its Codex reads it: the file read and parsed with
  `toml_edit`, harbour's entry added to each event that lacks it (so a removed entry comes back),
  nothing written when every event has it. The file is written to a staged file beside it with
  the original's permissions (a new file 0600), synced, then renamed over it; a symlinked file is
  written at its target, so the link stays. `hooks` written inline gets inline entries.
- **A failure** (read, parse, a `hooks` that is not a table, an event that is not a list, the
  write) shows `Codex hook not installed: <path>: <reason>` on the message line, the session
  still starting. `harbour config` under the Codex agent checks the same without writing (read,
  parse and, when an entry is missing, whether its folder can be written) and prints that line
  last; under Claude Code it says nothing of Codex.
- **The card**: while the session's status file says `PermissionRequest` (and, since review
  round 1, the rollout was not written after it), its record is `waiting`, `permission prompt` (Claude Code's wording), its time
  the file's; otherwise the rollout's working and idle dots, as before.
- **`--help` leaves `codex-hook` out**: it is harbour's own, run by Codex, never typed.

## Decided in review round 1

- **The installed command is a shell line**, `harbour codex-hook >/dev/null 2>&1 || cat >/dev/null`:
  Codex's handlers carry a `command` string beside a `commandWindows` one, the shape of shell
  lines per platform (as Claude Code's hooks, which Codex imports), so it runs through a shell.
  Without `harbour`, or with one that knows no `codex-hook`, it drains its input, prints nothing
  and exits 0. Not proven by running Codex.
- **A wait also ends at the first rollout write after it** (the rollout's modification time
  newer than the status file's), besides the next hook.
- **Parallel approvals stay a known limit**: `PermissionRequest`'s input has no per-call id
  (`PostToolUse` has `tool_use_id`, the request does not), so nothing pairs a finished tool
  with its prompt.
- **A resume forgets the conversation's old status file**, so the card-start time check and its
  2 s slack went.
- **`install` reads the file again just before the rename** and redoes the edit once when it
  changed; a second change is refused. A dangling symlink is written at its target, and `check`
  looks at the nearest folder that exists. `codex-hook` reads its stdin to the end.

## Decided in review round 2

- **A resume reports its success apart from its message**: `resume` returns `Resumed` (not a
  resume, refused, or started with an optional warning), so a hook warning no longer reads as a
  refused resume. The resumed card's pane takes focus, side by side survives a jump to it, and the
  warning is put on the message line after `stay_side` has run.
- **`harbour codex-hook` ignores any further arguments**, so the installed line also records when
  Codex splits it into arguments instead of running it through a shell; the silent fallback
  without `harbour` still needs a shell (a known limit).
- **A subagent's approval under its own `session_id`** stays a known limit: the
  `PermissionRequest` input has no parent id to map it by.
- **`docs/details.png` is not rerendered**: the demo's Claude Code waiting card already shows the
  waiting dot and `permission prompt`, which is all a Codex card adds.

## Decided in review round 3

- **Any handler that runs `codex-hook` counts as harbour's**: a word whose last path part is
  `harbour` or `harbour-dev` followed by `codex-hook`, so a line the user pointed at another
  `harbour` gets no second entry.
- **A `config.toml` that exists and cannot be written is refused** (`access` with `W_OK`) by
  `install` and `check` alike, never renamed over.
- **A wait ends only on a hook or on a rollout line showing that Codex moved on**
  (`function_call_output`, `task_complete`, `turn_aborted`), timed by the line's `timestamp`, else
  when harbour read it; a `token_count` no longer ends it.
- A dangling symlink chain is followed for up to 40 hops, a missing `CODEX_HOME` is made 0700,
  and a status that cannot be written leaves no staged file.
- **A hook environment without `XDG_STATE_HOME`** stays a known limit, unchecked without Codex.

## Decided in review round 4

- **Freeform and MCP tool outputs end a wait too**: `custom_tool_call_output` (apply_patch and
  other freeform tools) and `mcp_tool_call_output` count beside `function_call_output`.
- **The status file carries the time the hook ran** (`at`, nanoseconds since the epoch), and
  `waiting` compares with that, so a filesystem that keeps whole seconds cannot end a wait early;
  a file without it falls back to its modification time. `waiting` opens only a regular file, so a
  FIFO at its path cannot hold the draw thread.
- **A jump side by side keeps both messages**: when the editor fails to start and the hook fails
  to install, the message line shows the editor's failure, then the hook's.
- **`docs/details.png` stays as it is**, now a known limit with its reason: making the demo's
  Codex card wait adds no new element on screen but would change the demo's counts and the tests
  and screenshots that pin them.

## Decided in review round 5

- **A user's own approving hook stays a known limit**: Codex writes a tool's call line before it
  asks, so a `function_call` or `custom_tool_call` line is never newer than the request and
  cannot end the wait; the card waits until the tool's output.
- **A harbour hook line counts with its words quoted** (`"…/harbour" codex-hook`), and only in a
  group with no `matcher` or a match-all one (`""`, `*`): a group for some tools gets harbour's own.
- **The moment between the re-read and the rename** stays a known limit: no lock, as Codex takes
  none.
- **`codex-hook` still records nothing when draining its input fails** (declined): Codex writes
  through a pipe, and a pipe read never fails after the bounded read succeeded, so the case is
  unreachable and no test could show it red.
- The fragment says the hook is added at each Codex start or resume and Codex asks to trust it.

## Decided in review round 6

- **The hook is installed only for Codex 0.156.1 or newer**, the version whose schema was read:
  harbour runs the session command up to its first word named `codex` with `--version` (2 s at
  most), once a run, and reads the last word as `major.minor.patch`. Older, unparsable, failing,
  or a command with no `codex` word: no install, silently, a known limit. The tests' sessions run
  a `codex` shim for it (`tests/fixtures/codex-bin/codex`, `tests/fixtures/codex-sh/codex`).
- **A relative `CODEX_HOME` (or `HOME`) gets no hook**: `config_for` gives none, so harbour never
  makes a folder under where it was opened.
- **The install failure shows once a run** and names the command to add by hand and its events.

## Decided in review round 7

- **Codex is asked its version on a thread of its own**, started when the first frame reads the
  files under the Codex agent; its output is read for 2 s at most. No answer in time, or a Codex
  that cannot run, is not cached: the next Codex start asks again. A Codex started before the
  answer comes gets the hook once it comes, its failure said if the message line is free.
- **A pre-release counts as its release** (`0.157.0-alpha.2` as `0.157.0`).
- **A failure counts as said only once it shows**: a warning dropped with a refused start or
  resume is said at the next one.
- **`harbour config` applies the same gate** and says `NOT_SUPPORTED` for a Codex it adds no hook
  to, in place of the hand edit.
- **Status files untouched for 30 days are removed** at each hook run, the smallest sweep, as
  remembered files age out.

## Decided in review round 8

- **The version is the first `x.y.z` word Codex prints**, read as lossy UTF-8; output with none
  is unknown, asked again at the next Codex start, not older.
- **`harbour config` says why it adds no hook**: `VERSION_UNKNOWN` for a Codex that does not say
  its version, `NOT_SUPPORTED` for an older one, `RELATIVE_HOME` when `CODEX_HOME` (or `HOME`
  without it) is not absolute.

## Outcome

- **Review finished clean at round 8** (nits only, fixed), after a park at round 3, the 3-round
  limit, and the owner's grant of rounds 4 to 8. The dot's timing and the hook's environment are
  still unverified against a real Codex run.

### Sweep

Skipped at the owner's word on 2026-12-04.

### What shipped

- `agent::codex::hook` (`tests/codex_hook/`): installing, checking, the message, the status
  files; `harbour codex-hook` (`tests/cli.rs`); the `harbour config` line (`tests/config/agent.rs`);
  the card waiting, the wait ending, the install at a start and a resume, a failure on the
  message line (`tests/app/codex_waits.rs`, `tests/app/codex_resume.rs`); the whole path through
  the real binary, its `codex` shim running `harbour codex-hook` once the hook is in its config
  (`tests/e2e/cards.rs`).
- Red runs: `tests/codex_hook/` first failed to compile (no `agent::codex::hook`), then idempotence,
  permissions and the end of a wait were made red by breaking them; the `codex-hook` tests failed
  on their exit status, the `harbour config` test on its last line, the app tests on their waits
  (a stub `with_codex_hooks`), the resume test with its install taken out, the end-to-end test with
  `src/tui.rs` not wiring the hook. Tests green on their first run were made red by breaking the
  code they cover, then restored: the agent check of `harbour config` and of the app's install,
  and `harbour config` installing instead of checking.
- Review round 1: red runs for each fix: `tests/codex_hook` against stubs (`install_with`,
  `forget`, the new `waiting`; 9 tests failed on their assertions), the drain test in
  `tests/cli.rs` on a broken pipe, and the two app tests (a newer rollout line, a resume's old
  wait) before `src/app/hook.rs` changed.
- Review round 2: the two resume tests in `tests/app/codex_resume.rs` failed on their waits (no
  typed line reached the resumed session; the sidebar came back focused instead of side by side),
  and the split-arguments test in `tests/cli.rs` on its exit status.
- Review round 3: in `tests/codex_hook/`, the two user-edited hook lines, the read-only file, the
  dangling chain, the private `CODEX_HOME` and the staged status file failed on their
  assertions; `tests/transcript/rollout.rs`'s tool output and finished turn failed against a stub
  `moved_on`, and `tests/app/codex_waits.rs`'s token count (against the old mtime check) and tool
  output (against the stub). Green on their first run, the token count transcript test and the
  look-alike program were made red by breaking `moved_on` and the program match, then restored.
- `kind: feat` fragment. `toml_edit` added; `nix` gains its `fs` feature for `access`.
- Review round 4: the freeform and MCP tool output tests in `tests/transcript/rollout.rs`, the
  coarse-clock and FIFO tests in `tests/codex_hook/statuses.rs` (the second timing out), and the
  both-failures jump in `tests/app/codex_resume.rs` failed before the fix; the old-file fallback,
  green on its first run, was made red by dropping the fallback, then restored.
- Review round 5: in `tests/codex_hook/`, the double- and single-quoted hook lines and the group
  for some tools only failed before the fix; the match-all group, green on its first run, was made
  red by dropping `*` from the match-all matchers, then restored.
- Review round 6: in `tests/codex_hook/`, the message, the newer and checked versions, the version
  command, running the shim and the relative `CODEX_HOME` failed against stubs; in
  `tests/app/codex_waits.rs`, the older Codex, the version asked once and the failure said once
  failed before the app changed. Green on their first run against the stubs, the older and
  unparsable versions, the command without `codex`, the Codex that cannot run and the absolute
  `CODEX_HOME` were made red by breaking each, then restored.
- Review round 7: in `tests/codex_hook/`, the pre-release, the shim's answer, the older shim, the
  command without `codex` and the month-old status failed against stubs; `tests/config/agent.rs`'s
  older Codex and `tests/app/`'s slow Codex (blocked 2 s), the timed-out version asked again, and
  the warning lost with a refused resume failed before the change. Green on their first run, the
  Codex that does not answer in time, the one that cannot run and the recent status kept were
  made red by breaking each, then restored.
- Review round 8: in `tests/codex_hook/version.rs`, the output without a version, the first
  version word, the Codex printing no version and the byte that is not UTF-8 failed against stubs
  (`supports` wrapped the old reading, the new constants empty); `tests/config/agent.rs`'s Codex
  that does not say its version and the relative home failed before the change. The config tests
  now write `session_command` to the file: `HARBOUR_SESSION_COMMAND` is one word, so the round 7
  older-Codex test had passed on a Codex that could not run. Swapping the unknown and older lines
  made both config tests red, then was restored.

## Hurdles

- `test-seam` `tests/real_config.rs` counts any mention of the binary's path as a launch, so the
  end-to-end test's link of `harbour` onto the scratch `PATH` moved into `harbour_line` → code
- `design` `src/app/mod.rs` sat 6 lines under the 700-line cap, so the hook's builder and logic
  went to `src/app/hook.rs`, leaving it one field → none
- `design` merging main's `update` field put `src/app/mod.rs` 2 lines over the 700-line cap, so
  `App::with_rollouts` moved into `src/app/hook.rs` → none
- `test-seam` the version gate needs a session command with a word named `codex`, so the in-process
  tests that install the hook moved from `/bin/sh -c` scripts to a `codex` shim → code
