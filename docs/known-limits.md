# Known limits

Accepted limits, one line each, with where they are written down. The orchestrator reads this
file and treats them as decided when it rates review findings, and so does the `adversarial-review`
skill. The `/code-review` agent does not read it (the root `CLAUDE.md` only points here), so
filtering its findings against this list is the orchestrator's job. Pointing reviewers here is not
priming, since the list is in the repo. A limit joins it when a review finding is declined for
good; a finding on one still counts as must when it shows new impact.

- **The `version` check judges "feeds the binary" by path only**, can be pointed by cargo at
  manifests outside its copy, and refuses a fragment name git would quote
  (`.github/AGENTS.md`, `version.yml`).
- **`check` builds and tests on Linux only**: the tests never run on macOS, and a macOS-only
  break of the release build itself fails in the release run; the flake's macOS leg catches a
  plain macOS build break (`.github/AGENTS.md`).
- **C-h over Neovim, `x`, `q`, C-l from Claude Code, `side` and a jump while side by side, and
  swapped C-h from Claude Code and C-l over Neovim do their I/O on the key thread**: C-h, swapped
  C-l, `x` and `q` ask each Neovim `nvim_get_mode`, then `nvim_eval`, within one 100 ms deadline (a
  Neovim that never answers costs that much per key; C-h then shows Claude Code, a blocking
  Neovim gets the key, and `x` and `q` say it may have unsaved changes, `src/nvim.rs`); C-l
  reads the session's registry file, then lists the transcript projects for the transcript of
  the session id it follows and reads what was appended to it, at most its last MiB
  (`src/transcript.rs`), and so does swapped C-h from Claude Code, which opens the editor as C-l
  does; `side` and a jump while side by side (the prefix then a digit, a pick from the
  session finder, a stopped card that resumes) do the same reads for where the session works when
  it has no editor yet, and start that editor (`src/app/side.rs`); closing the usage popup while its report still loads hangs up its
  process group and waits up to 200 ms, killing it only if it is still alive (`src/session.rs`).
- **C-j and C-k under tmux run tmux on the key thread**: from the sidebar or Claude Code each
  press runs `tmux list-keys`, then `tmux display-message` when tmux binds the key, then
  `tmux select-pane` when a pane lies that way (about 7 ms each measured), the first two within
  one 100 ms deadline and the move within one of its own, so a stalled tmux server delays that
  key by at most 200 ms; a stalled check lets the key go on as without tmux, a stalled move
  takes the key whether or not tmux moved (`src/tmux.rs`).
- **An open of `harbour edit` into a running Neovim runs on the draw thread**: the listener's
  threads accept and read requests, but the RPC to Neovim (`nvim_get_mode`, retried while its
  socket is not up yet, then `nvim_cmd`, its mode asked every 50 ms while that waits, so a prompt it raises is refused within 50 ms) runs on the draw thread, at most 1 s each for a
  running Neovim and the whole request deadline (under 5 s) for one harbour has just started,
  4 a frame, so a Neovim that never answers holds the interface that long; once the command is
  sent, it may still land after `harbour edit` reported a failure (a swap prompt answered after
  harbour gave up still switches the buffer); every ask and every open first reads again where
  each running session works, as the draw thread's periodic read does (its registry file, the
  new end of its transcript, at most 1 MiB, and a listing of the projects directory at most every
  5 s while it has no transcript), so each `harbour edit` costs those reads once per session in every harbour it
  asks, then again in the one it opens in; a state directory path too long for a
  Unix socket (104 bytes on macOS) means harbour never listens and `harbour edit` says none is
  running (`plans/phase-12-edit-from-outside.md`).
- **A harbour ended by any signal but TERM, INT and HUP, SIGKILL included, or a crash, or a second TERM or INT that ends it before the clean-up, leaves its `harbour edit` socket behind** until the next
  harbour to start sweeps it: senders skip it, since its connect is refused; under a flood from
  the same user, a starting harbour can take a live harbour's socket for dead and sweep it; the
  listener binds again within 5 s (`src/handoff.rs`).
- **Every editor shares harbour's own tmux pane**: each one gets harbour's `TMUX` and
  `TMUX_PANE`, so a plugin that keeps state on "its" pane (a pane option, a renamed window,
  passthrough) collides between editors, and an editor ended by hangup leaves that state behind;
  a pane-navigation plugin may run `tmux select-pane` at a Neovim window edge and move tmux's
  focus out of harbour, C-h in the leftmost window in terminal or insert mode included (harbour
  hands it to Neovim), not checked with a real plugin; every program the editor starts (a
  `:terminal` shell, plugin jobs) inherits both too, so tmux run there acts on harbour's pane and
  a nested `tmux new` is refused (`src/editor.rs`).
- **Each `u` leaves a folder in the Claude Code configuration**: `-p /usage` makes one empty `projects/<encoded usage folder>/memory/` for harbour's usage folder, once, and one `session-env/<id>/` holding the user's `SessionStart` hook script per press, which harbour never removes (`plans/phase-26-usage-popup.md`).
- **While the usage report of `u` loads, `t` switches the popup's view instead of reaching the report**: a report waiting for typed input could never receive a `t`; `claude -p` takes none (`plans/phase-33-usage-loading.md`).
- **Alt+Shift+O or Alt+[ followed by another key loses that key**: `ESC O` and `ESC [` start a sequence, so harbour waits for its rest and drops the unknown sequence the next key completes (`src/input.rs`).
- **On a terminal that sends Alt+arrow as `ESC ESC [ x`, harbour reads Esc then the arrow**: a session gets those two keys, and in harbour's own popups it acts as Esc; a terminal honouring `modifyOtherKeys` sends `ESC [ 1 ; 3 x` instead (`src/input.rs`).
- **An editor's empty socket directory stays behind when any signal but TERM, INT and HUP, SIGKILL included, or a crash ends harbour**, or a second TERM or INT ends it before the clean-up: each
  Neovim's private directory in the temp directory is removed when its editor is dropped, which
  neither reaches (`src/editor.rs`).
- **A harbour ended by any signal but TERM, INT and HUP, SIGKILL included, leaves its terminal modes on**, as does a second TERM or INT that ends harbour before the clean-up: mouse capture, bracketed paste
  and the extended-keys request stay set, so at the shell after it a click or the wheel prints
  escape codes, a paste comes wrapped in `^[[200~`, and Ctrl-C, Ctrl-D, Shift-Enter or Ctrl with
  any key prints an escape code such as `^[[27;2;13~` (`^[[27;5;104~` for C-h) until `reset`;
  a frame cut by it leaves synchronized output on, so the terminal shows nothing new until its
  own timeout for that mode ends it;
  a quit, a panic, a first TERM or INT and any HUP turn them off (`src/tui.rs`).
- **A pipe session's watcher is a safety net, not a guarantee**: once the session drops, it hangs up and then kills the group by its number even when the child was reaped and the group emptied, so it could reach another group only if the pid counter wrapped while an exited card stayed open (seconds, in a test); a watcher that failed to start goes unnoticed and the session runs without it; pipes serve tests only (`src/session.rs`, `plans/phase-54-pipes-transport.md`).
- **On macOS a pipe session's pipes can leak into another test's child for a moment**: std creates a pipe and only then marks its ends close-on-exec (macOS has no `pipe2`), so a child another test thread spawns in between keeps a write end, and that session reads to its end, or its watcher hangs up its group, only once that child ends too; pipes serve tests only and Linux CI creates them atomically (`src/session.rs`, `plans/phase-54-pipes-transport.md`).
- **A session that exited by itself leaves behind what ignores hangup**: once its command is
  reaped its pid can be reused, so harbour does not signal its group again, and a background
  process that ignores hangup keeps running after its row is removed or harbour quits, as in any
  terminal (`src/session.rs`). The one exception is the hangup grace: harbour may reap a
  session's command during it and still SIGKILL its group when it ends, but only while a probe
  just before shows the group has members. A group number reused inside that 5 ms window is
  accepted as unreachable in practice, because keeping the command unreaped instead makes every
  quit on Linux wait the full grace.
- **Keys typed as a session dies act on the sidebar**: once the focused session ends, the next key
  is the sidebar's, so typing into a session that crashes can move the selection, remove its card
  (`x`) or quit harbour (C-c). No grace period: the owner
  decided it for C-c (#394), and the other keys follow it. A removed card
  loses only harbour's memory of it: the conversation stays on disk and the agent still resumes it.
- **Harbour keeps its working directory in the selected session's directory**, an exited
  session's too, so it can keep a volume busy until another session is selected or harbour
  quits (`plans/phase-11-follow-selected-session.md`).
- **tmux's `#{pane_current_path}` follows only when harbour leads its pane's foreground process
  group**: typed at a shell prompt, or a pane command or wrapper script ending with
  `exec harbour`, which `harbour --help` says (`plans/phase-11-follow-selected-session.md`).
- **A subagent's count can stay wrong** (`src/transcript.rs`). These count as running until their
  session exits when their meta file never says `"finished": true`: one started by another
  subagent, whose result lands in its parent's transcript, which harbour does not read; a
  background one stopped or killed before it ends, which Claude Code reports in a task
  notification, not in a `toolUseResult`; and a foreground one whose result line harbour never
  reads, since a first read starts at the transcript's last MiB and a line over a MiB is skipped
  (a restart after a MiB more was written, or a result line over a MiB). A subagent resumed after
  it finished or ended is not counted again, since such a one is never read again.
- **No tag ruleset guards `v*` tags**: the owner can still push or delete one by hand
  (`.github/AGENTS.md`).
- **A Nix outage blocks merges that touch the flake's inputs once the ruleset requires
  `flake-ok`**: a Nix, nixpkgs or `cache.nixos.org` outage then holds them until the ruleset is
  disabled; requiring it is the owner's step by hand (`.github/AGENTS.md`, the flake build, has
  the command that shows whether it is required).
- **The session registry, each session's git files, the new end of its transcript and its task
  files are read, and the counts for `harbour status` written, on the draw thread**: a Claude
  config directory, a repository or a state directory on slow storage (a network home) delays
  keys by the time those reads take (a few small files, at most 1 MiB of transcript and at most
  256 task files of at most 64 KiB per session, after a walk of the whole tasks folder to find
  the lowest ids), at most
  every 500 ms, by one listing of the projects directory per session still without its
  transcript at most every 5 s, by the time a write takes,
  only when a count changed, and by two file checks or one fresh publication (with its sweep of
  dead ones) at most every 5 s
  (`plans/phase-3-status-dots.md`, `plans/phase-5-tmux-status-line.md`).
- **Remembered sessions are read and written on the draw thread too**: at start every remembered
  file is read once (at most 64 KiB each) and every projects folder listed once, so a few
  thousand files cost seconds once (2000 files over 300 folders took about 2.6 s before the cap
  and the pruning); then at most 100 cards, each a directory check, plus one listing of the
  registry and of the reservations every 500 ms while a card is stopped, and a write of a few
  hundred bytes only when a session's id, title or position changed
  (`plans/phase-10-resumable-sessions.md`).
- **Any signal but TERM, INT and HUP, SIGKILL included, loses what changed since the last read**:
  it skips the read at quit (a first TERM or INT and any HUP do it, as a quit does), so a title or id that changed in the last 500 ms is not remembered,
  and its reservation files stay until the next harbour sweeps them as dead. A new conversation
  is remembered only once its transcript is found, which Claude Code creates at the first message
  and harbour searches for at most every 5 s, so such a signal in the up to 5 s after that first
  message loses the whole new conversation
  (`plans/phase-10-resumable-sessions.md`).
- **Two harbours pressing Enter on one conversation at the same instant can both refuse**: each
  sees the other's lock, retries once after 20 to 80 ms, and about 2 tries in 100 still find it
  held in both (measured in process); pressing Enter again resumes it, never a second copy
  (`plans/phase-10-resumable-sessions.md`).
- **A card held `open elsewhere` by a reused pid cannot be forgotten and returns at every
  start**: a registry file left by a crash whose pid now belongs to another process names its id
  until that process ends, the safe side, never a second copy of a conversation
  (`plans/phase-10-resumable-sessions.md`).
- **At most 100 remembered conversations are shown**: the files beyond the first 100 by
  position are neither shown nor removed while their transcripts exist
  (`plans/phase-10-resumable-sessions.md`).
- **A damaged state directory still shows its cards**: when the remembered folder cannot be made
  private or written, the cards show and Enter refuses with `Could not reserve this
  conversation` (`plans/phase-10-resumable-sessions.md`).
- **A project folder harbour cannot read counts as holding no conversations**: at start, a
  remembered file older than 30 days whose transcript sits in an unreadable folder under the
  Claude Code configuration is removed, though the conversation still exists and Claude Code
  itself still resumes it (`plans/phase-10-resumable-sessions.md`).
- **The release attestation records the `main` commit that started the run, not the release
  commit the tag points at**: its subjects are the right tarballs, but the source commit it
  names is the merge (`.github/AGENTS.md`, "What the attestation proves").
- **The border's and the cards' icons are counted as one column each**: a terminal set to draw
  ambiguous-width characters double-wide pushes the pane's top border out of place with
  `nerd_font` on, and the zoomed top row's names a column into its counts (`src/tabs.rs`), and a card's third or fourth line can reach the sidebar's border
  (`src/card.rs`).
- **A card move can undo another harbour's change made in the same instant**: `Memory::place`,
  like `keep` and `forget`, reads a file, then renames a new one over it with nothing guarding the
  gap, so a forget or a title saved by another harbour inside that sub-millisecond window is
  undone (`src/memory.rs`).
- **Ctrl+C twice in the sidebar quits and ends every running session** when nothing is unsaved:
  the owner asked for Ctrl+C to answer the quit question, so a double tap meant for Claude Code
  while the sidebar has the keys quits harbour (`plans/phase-41-ctrl-c-quits.md`).
- **A merge keeps one given title**: when a stopped card is merged into the session that resumed
  its conversation and both have a title the user gave, the session's wins, on the card and in
  that conversation's remembered file (`src/app/remember.rs`).
- **Ctrl held after the prefix on a key that needs Shift works only where the terminal reports
  the shifted character**: `?`, `{` and `}` with Ctrl held reach harbour as that character only
  in some terminals and layouts, and with the default prefix, Ctrl-Shift-/ in the csi-u form
  matches the prefix and switches to the previous session; without extended keys a Ctrl key whose control
  byte is another key's acts as that key (C-- and C-7 as C-_ switch to the previous session under the default prefix, C-4 as
  C-\ toggles side by side, C-2 is C-Space, C-3 is Esc and cancels, C-5, C-6 and C-8 are C-],
  C-^ and Backspace, and Ctrl-Shift with a letter is Ctrl with it, so `C-/ C-S-x` ends rather than
  closes); after a width key pressed with Ctrl held, the same Ctrl key within 500 ms repeats it
  instead of reaching the program, which matters only when `wider` or `narrower` is a letter that
  is also a Ctrl shortcut (`plans/phase-46-ctrl-held-after-prefix.md`).
- **A card's task count is not remembered across a restart, and a task finished during a clearing can drop out of it**:
  a harbour started after Claude Code cleared a session's finished task list shows no task fact
  for that session until a new list starts; a task that completes and is deleted between two
  reads (500 ms apart) while other task files are still there counts as a deleted task and leaves
  the total, so a list cleared in that instant can show `2/2` for three tasks; and a list
  abandoned by deleting its last open tasks (Claude Code removes a deleted task's file), one at a
  time or all at once, leaves an emptied folder that shows every task done, green
  (`plans/phase-50-task-count-edges.md`).
- **Ctrl+z never reaches any program harbour runs**, nor do Ctrl+Shift+z and Ctrl+Alt+z, in
  every form: an editor where Ctrl+z is undo (micro, or a Neovim mapping) loses it, an editor's
  Ctrl+Shift+z redo is lost as well, and a C-z prefix sent with `send_prefix` sends nothing (`src/keys.rs`).
- **Mission Control's tile numbers follow the live order**: a session that starts or stops
  waiting between the frame you read and the digit you press moves the tiles, so the digit can
  pick a different session than the one you saw under it (`plans/phase-66-waiting-first.md`).
- **The help shows two columns from 79 columns; narrower, it is one column clipped at the
  bottom** (on 24 rows its last groups and the legend do not show), its legend line cut below 74
  columns and its key rows only below about 42 (`plans/phase-58-help-overlay.md`).
- **The help draws `n`, `x` and `X` as keys pressed alone**, with no note that they also work
  after the prefix from a focused pane, as in the owner's mock-up
  (`plans/phase-58-help-overlay.md`).
- **The help tells keys after the prefix from keys pressed alone by the accent colour only**, so
  an accent close to the default foreground (white) or a monochrome terminal shows them alike
  (`plans/phase-58-help-overlay.md`).
- **A Codex card is tied to its rollout by directory and time until Codex's hook first names
  its conversation**: Codex has no flag, variable or `session_meta` field harbour could use to
  name its own session, so harbour starts each Codex card with a card id in `HARBOUR_CARD` and
  its hook records which conversation that card's Codex is on. Before the hook's first run in
  the card (the end of its first turn or its first tool call, never without a trusted hook), any
  Codex in the card's directory whose rollout is first saved after the card started can be taken as the card's,
  one started in another terminal included, even one opened before the card that saves its
  first turn later. Two cards started in one directory before either rollout is written take
  them in start order, so the one whose `codex` wrote first goes to the card started first.
  A card moves to a newer rollout of its directory (`/new`) only
  while it is the only running Codex card there; two cards sharing a directory keep the
  rollouts they first took (`plans/phase-62-codex-cards.md`). Once the card follows a conversation
  the hook named, it moves only to what the hook names next.
- **A shared Codex server can send hook events with an earlier card’s id.** After a resume
  inside Codex, the conversation may predate the card and escape discovery by directory and
  time. When no turn is known, Harbour recognizes the English
  `Working` or `Reviewing approval request` line with its timer and `esc to interrupt` above
  the prompt, allowing a detail, a tip and the prompt's rules. While either shows there, a
  permission hook counts as working. A review or command hidden for more than 5 seconds can
  still show waiting. A hidden or wrapped indicator
  can leave the card unknown. This fallback supplies no conversation id, title or approval state.
- **A Codex card shows the conversation it had until the first hook event after a resume inside
  it**: `/resume`, or `codex resume --last` as the session command, switches the card at the end
  of the resumed conversation's first turn or at its first tool call, the first hook events
  harbour installs, and up to 5 s later when its rollout was not written yet; a conversation of a
  source other than `cli` or `vscode` (such as a `codex exec` run from inside the card, which
  inherits `HARBOUR_CARD`) is never followed, and each card's record stays in the hook's status
  folder until 30 days untouched.
- **A Codex card whose rollout is moved or deleted while it runs stays without a conversation
  until it is restarted**: a card that lost its rollout looks for it again only by its id.
- **Harbour cannot tell when a Codex conversation is open elsewhere**: Codex keeps no registry
  of running sessions harbour could read, so Enter resumes a stopped Codex card even while that
  conversation runs in another terminal, and two Codex processes then append to one rollout
  (`plans/phase-68-codex-resume.md`).
- **A Codex card shows waiting only through harbour's hook, once Codex trusts it**: harbour adds
  `harbour codex-hook` to Codex's `config.toml` for `PermissionRequest`, `PostToolUse`, `Stop` and
  `Interrupt`, but Codex runs a new hook only after the user trusts it at its "Hooks need review"
  prompt; until then, and without `harbour` on the `PATH` Codex runs it from, the card shows the
  rollout's working and idle dots. Codex has no hook for a question it asks the user
  (`request_user_input`), so only an approval prompt shows as waiting. A wait ends at the next
  hook or at a rollout line written after it that shows a tool's output or the turn's end
  (`function_call_output`, `custom_tool_call_output`, `mcp_tool_call_output`, `task_complete`,
  `turn_aborted`), timed by the line's own `timestamp` (when harbour read it for a line without
  one), so an approved command keeps the dot until it finishes
  (`plans/phase-70-codex-waiting.md`).
- **A tool the user's own hook approves may still show waiting until it finishes**: if another
  `PermissionRequest` hook approves the call, Codex shows no prompt, yet harbour's hook (if Codex
  runs it too) marks the card waiting from 5 seconds after the request until the tool's output line
  when nothing ends the wait sooner. The tool's call line comes
  before the request, so it cannot end the wait; which hooks Codex runs is not checked without
  running Codex.
- **A real Codex permission prompt shows waiting up to 5 seconds late**: Codex sends
  `PermissionRequest` before its automatic reviewer decides, so harbour keeps the card working for
  `GRACE` (5 s, `src/agent/codex/hook.rs`) after the request and shows waiting only if no later
  hook event or rollout line ended the wait by then; the wait is still timed from the request.
- **A Codex card counts its pane's `Working` line as working even while a permission hook
  waits**: codex-cli 0.177.1, run in a 100 by 30 tmux pane, showed `Working` above the prompt
  while a command its automatic reviewer approved ran, and no status line above its own
  approval prompts for a shell command and a patch (`tests/fixtures/codex-screens/`); other
  prompt layouts, such as an MCP tool's, are not checked without running Codex. A later Codex that keeps `Working` on
  screen under its prompt would hide the wait until the prompt's answer.
- **A trust Codex writes to `config.toml` while harbour installs its hook can be lost**: harbour
  reads the file again just before renaming its edit over it, but a write in the moment between
  that read and the rename is overwritten. Harbour takes no lock, since Codex takes none either.
- **`docs/details.png` shows no waiting Codex card**: the demo's Claude Code card already shows
  the waiting dot and `permission prompt`, all a waiting Codex card adds. Making the demo's
  Codex card wait would wire the hook into the demo, change its counts and the tests and
  screenshots that pin them, for no new element on screen.
- **The hook finds harbour's state folder only through the environment Codex gives it**: it
  writes under `XDG_STATE_HOME`, else `HOME`. If Codex runs hooks with a filtered environment
  that drops `XDG_STATE_HOME` while harbour runs with one, the hook writes where harbour does not
  look and the card never shows waiting. Not checked without running Codex.
- **Parallel approvals in one Codex session share one wait**: `PermissionRequest` carries no id
  of its call (`PostToolUse` has `tool_use_id`, the request does not), so harbour keeps one status
  a session and the latest event wins: a tool finishing while another prompt is still open ends
  the wait the card shows.
- **Only Codex 0.156.1 or newer gets harbour's hook**: its hook events were checked against that
  version's schema, and an older Codex might refuse a config naming events it does not know, in
  every session. So harbour asks the session command's `codex` for `--version` in the
  background, once a run (again at the next Codex start when it gave no answer within 2 s), and
  installs the hook only for 0.156.1 or newer, read from the first `x.y.z` word it prints; an
  older Codex, a session command with no word named `codex` (a wrapper script) or a relative
  `CODEX_HOME` gets no hook, and its cards never show waiting. A Codex that prints no version is
  asked again at the next Codex start. A Codex started before the answer comes gets
  the hook only once it comes, so that first session may run without it.
- **Status files untouched for 30 days are removed** by the next hook run; a wait older than that
  is long over.
- **A hook that cannot be installed is said once a run**: the message line names it at the
  first Codex start or resume that fails, with the command to add by hand, and later starts stay
  quiet until harbour restarts; `harbour config` says it every time.
- **Harbour's hook lives in Codex's global `config.toml`**: it runs in Codex sessions outside
  harbour too (recording a status file, saying nothing, and doing nothing without a `harbour`
  that knows `codex-hook`), and harbour adds it back at each Codex start. To drop it, remove the
  entries and stop starting Codex cards in harbour.
- **The hook's silent fallback needs Codex to run its command through a shell**: the installed
  line is `harbour codex-hook >/dev/null 2>&1 || cat >/dev/null`. Through a shell, a missing or
  older `harbour` drains the input and says nothing; split into arguments, `harbour codex-hook`
  ignores the rest and still records, but a missing or older `harbour` fails the hook. Which one
  Codex does is inferred from its schema, not seen.
- **A subagent's approval may not reach its parent's card**: a `PermissionRequest` carries only
  its own `session_id`, so if Codex gives a subagent a session id of its own, that prompt is
  recorded under the subagent's id and the parent card keeps its working dot. Not checked
  without running Codex.
- **A session that exits while Mission Control zooms it keeps the zoomed size**: an exited
  session's screen is never resized again (phase 27, so its last screen is not cut), so it is
  clipped to the pane when drawn there (`plans/phase-67-mission-zoom.md`).
- **Mission Control finds Claude Code's input box from the screen's content**: when Claude Code
  changes its layout, tiles fall back to the screen's last rows; so does a box with more than 4
  rows of text under it, such as a multi-line `statusLine` plus a mode row
  (`plans/phase-69-tile-crop.md`).
- **`session_command` goes to the first agent program among its words, with no option parser**:
  an option's separate value whose file name is `claude` or `codex` (`env -C /home/me/codex
  claude`) decides before the program it precedes; `NAME=value` words and words starting with
  `-` are skipped (`plans/phase-74-new-session.md`).
- **`tests/wall_clock.rs` reads text, not code, so some fixed bounds pass**: a count bound
  passes when its operand mentions `deadline()` or `scaled(` anywhere with no `+` or `-` outside
  brackets (`LIMIT_MS.min(deadline().as_millis())`, `deadline().as_millis().saturating_sub(1500)`),
  the operand is not cut at `;`, `{` or `}` (`if waited.as_millis() < 1500 { deadline() }`),
  `deadline()` is found inside a longer name (`short_deadline()`), a negated
  `!rx.recv_timeout(Duration::from_millis(200)).is_err()` passes as a wait that must not
  arrive, and a fixed deadline is found only written `Instant::now() + Duration::from_` on one
  line (`tests/AGENTS.md`).
