# tests

What has gone wrong in the tests before, and how the suites are set up to avoid it. Rules are in
the root `AGENTS.md`, working agreements in `docs/process.md`. Most traps below were hit in
conveyor, where these suites come from; the ones about sessions were hit in harbour.

## Where a test belongs

These rules override a TDD skill or personal instruction that prefers outside-in or
integration-first tests. One cosmetic change once cost edits in three files (one added space
after the Clawd glyph: `tests/tabs.rs`, `tests/app/side_border.rs`, `tests/e2e/config.rs`).

- **Each behaviour has an owner test at the lowest level that does it**, and a change's red test
  goes there. A string drawn by a pure function (`tabs::claude`, `card::lines`, `state::title`,
  `help::lines`) is owned by that function's table (`tests/tabs.rs`, `tests/card/`, ...); a string
  only the app draws (the ` | ` between the pane's names, a focused border) by one test under
  `tests/app/`; a script's behaviour by its test in `tests/scripts/`.
- **The owner pins the exact literal, once.** Every other test that shows the same text builds
  its expected text from the production function (`tabs::claude(Some(ClaudeIcon::Clawd))`), or
  checks presence and order (`in_order(top, &["claude", "acme-edit"])`: the glyph before the
  name, the name before the editor), never the literal again.
- **Borders are checked by role, not by glyph.** A pane's border types are `FOCUSED_BORDER` and
  `UNFOCUSED_BORDER` in `src/app/mod.rs`; the helpers (`focused`,
  `unfocused`, `focused_title`, `shows_titled`, `top_left`, `vertical`, `drawn` in `tests/app/`,
  `corner`, `focused_corner`, `focused_on`, `focused_at`, `unfocused_at`, `vertical` in
  `tests/e2e/borders.rs`) read them, and a test that spells a pane border builds it from their sets. Only
  `focus::a_focused_pane_has_the_thick_border` names a pane border's glyphs (`┌`, `┏`) and
  `marks::the_waiting_prefix_shows_on_the_panes_bottom_border` its `┘`, so a new style fails only
  those owners; both helper files take every `BorderType` from `tests/support/borders.rs`, where
  one list feeds both `BORDERS` and an exhaustive `match`, so it stops compiling when ratatui adds
  a style or the list misses one, and `cargo clippy -D warnings` refuses a repeated one. A glyph alone
  may not tell two styles apart (the light dashed sets share `┌` with the plain one, the rounded
  set `│` and `─`), so
  `focused` and `unfocused` pass only a glyph of one style that the other does not draw, and fail
  on a shared one rather than pass with the wrong pane focused; the e2e checks of which pane has
  focus read the corner and the side below it at one display column (`focused_at`,
  `unfocused_at`, `focused_on`), and the e2e `pane_corner` counts display columns too, since tmux
  does not pad a wide glyph; the app's counts cells, since `Screen::draw` gives each cell one
  symbol and a blank after a wide glyph. A zoomed pane's top row is checked with
  `ends_with_a_pane_corner` (`tests/app/main.rs`), which reads only the two pane styles'
  corners, never a block glyph the session drew. The quadrant sets draw `▌`, the selected card's
  bar, so `vertical` and `drawn` match it: a card row's text is read with `inside`, which skips
  the bar.
  A popup's own border is not a pane's: the help's rounded `╭ harbour help` and the changelog's plain `│`
  are named in `tests/app/help.rs` and `tests/app/changelog.rs`. A card's indent is found
  (`column_of`) or trimmed, never counted, outside `tests/card/`.
- **Each level has one job.** Pure tests pin exact strings and every edge of a table (every
  width, every spacing). In-process `tests/app/` tests check what shows, in what order and in
  which pane. `tests/e2e/` proves each user-facing feature (a key, a subcommand, a view, a
  config option) is wired up through the real binary: every feature keeps at least one
  end-to-end test, asserting loosely (presence, order, text built from the production
  function), never the exact literal. What moves down is exact pinning and repeated cases, not
  the feature's one end-to-end test; an end-to-end test that only repeats a case of a feature
  already proven end to end, and covered in process, is deleted.
- **Before adding a test, look for the one that already pins it** at a lower level; add a row
  there, or nothing.
- **A test waits for exactly what it asserts** (see the trap below). A whole-screen comparison
  (`assert_eq!(screen.draw(), before)`) follows a wait for that whole screen or for the screen
  to stop changing (`wait_for_stable` in `tests/app/`: a second without a change, longer than
  the app's slowest periodic redraw, the 500 ms read and check ticks), never a wait for one word
  of it. A line checked on the screen is waited for as that line (`wait_until` with the same
  predicate).
- **Shared helpers live in the binary's `main.rs`** (`tests/app/main.rs`, `tests/e2e/main.rs`;
  the e2e border helpers in `tests/e2e/borders.rs`, since `tests/source_size.rs` caps a file
  at 700 lines); a border helper's own tests sit in that binary's `waits.rs`.
- **Script tests guard what ships and releases**: the gates, `ship.sh`, the scrub check, the
  version check and the release scripts. A test of a usage line or a help text that no gate,
  workflow or user reads is not written.
- **No Rust test reads a workflow file**, except `tests/workflows.rs`: a pull request's CI run
  never runs the release's `tap` job, so nothing else proves where `TAP_TOKEN` is read. Any
  other change to `.github/workflows/*.yml` is proven by the CI run of its own pull request, not
  by a test pinning its text, and needs no red test first.

## Testing traps hit so far

- **tmux is a test harness, not a dependency.** Only the `#[ignore]` tests of `tests/e2e/` use
  it: they run the real binary in a scratch tmux server of their own (`-L harbour-e2e-<name>-<pid>`,
  `-f /dev/null`, killed when the test's `Server` drops), never the user's server. They panic
  with an install hint when tmux is missing; `gates.sh` runs them with `--run-ignored all`
  under `.github/nextest.toml`, whose `e2e` group holds them to 2 threads, after every other target, when tmux is installed and says it skipped them
  otherwise; the `rest` leg of the `shard` job installs it. A pane whose
  command exits at once loses its output before `capture-pane` reads it, even with
  `remain-on-exit`, so the pane command ends in `echo "harbour exited $?"; exec sleep 600`.

- **No elapsed-time bound is an idle-machine constant.** A busy machine stretches every wait, so an
  upper bound on elapsed time comes from `deadline()` in `tests/support/timing.rs` (2 s, times the
  whole number in `HARBOUR_TEST_SLOWDOWN`, 1 when unset), pulled in with `#[path]` (in `tests/app/`
  once, by `main.rs`). A test of giving up injects `deadline()` and asserts `elapsed >= deadline()`
  and `elapsed < 2 * deadline()`, or only the upper bound where a platform refuses at once (a socket
  that never accepts is refused at once on macOS, so `tests/nvim.rs` asserts only it); a test of
  returning early injects or stalls `5 * deadline()` and asserts `elapsed < deadline()`
  (`ending_sessions_that_exit_on_hangup_returns_before_the_grace_runs_out` in `tests/session/`,
  ending sessions that exit on their hangup); any other deadline a seam or a waiting helper takes is
  `5 * deadline()`, and a stall that must outlast a test's waits is `10 * deadline()`. A test that
  harbour is fast checks the order of events the fakes record, not the clock: each session and
  editor hangs up before any is killed (`tests/app/ending.rs`, `tests/app/editor_ending.rs`: a
  fake's HUP trap writes how many fakes it saw alive (by `ps`, so an unreaped zombie counts as dead)
  and exits once every fake has written, giving up after about `5 * deadline()` of polling, under a
  hangup grace of `5 * deadline()` injected with `with_hangup_grace`; fakes that ignore the hangup
  make quitting wait a grace of `deadline()` once in all), C-h on a silent Neovim sends one mode
  query (`tests/app/neovim.rs`), an open that raises a prompt in a running Neovim is refused once a
  mode query sees it (`tests/app/handing.rs`), the picker is drawn and reads a second key before a
  slow list ends (`tests/app/picker.rs`). A time bound stays only where no event can be ordered
  against it: on `deadline()` for an open whose Neovim exits or prompts (`tests/app/handing.rs`) and
  for writes to a log that cannot be written (`tests/log.rs`); on a test constant mirroring `src`
  with the loosest margin a regression still breaks (`PATIENCE` in `tests/app/neovim.rs`, stretched
  by `scaled` from `tests/support/timing.rs`, `OPEN_PATIENCE` in `tests/app/handing.rs` and `ASKING`
  in `tests/edit.rs`, plus `deadline()`) where the time is the product's own latency and no deadline
  can be injected. C-h on a silent Neovim costs one `PATIENCE` wait, so the time it waits is bound
  by `10 * PATIENCE`: the loosest margin that still breaks if the default grows to `OPEN_PATIENCE`.
  Two tests of `tests/app/handing.rs` time a fake against `OPEN_PATIENCE`, which does not scale,
  and stay: an open given `OPEN_PATIENCE / 2` must run out before the product's patience does,
  and a fake answering after 1500 ms must outlast that patience yet answer within `soon()`.
  `tests/wall_clock.rs` fails on a `<` or `<=` bound by a
  `Duration::from_`, or after `as_millis()`, `as_secs()`, `as_secs_f64()`, `as_secs_f32()`,
  `as_micros()` or `as_nanos()` by an operand (read up to a `,`, `)`, `&&` or `||` outside
  brackets) that mentions neither `deadline()` nor `scaled(`, or has a `+` or `-` outside
  brackets, a `Duration::from_` on the left of `>`, a `recv_timeout(Duration::from_` whose call
  is not followed by `.is_err()`, a deadline written `Instant::now() + Duration::from_`, and a
  literal `Duration::from_` anywhere inside a call of `with_program`, `with_patience`,
  `with_hangup_grace`, `hand`, `finish`, `retrying_every`, `nvim::mode` or `nvim::eval`, read
  from the leftmost of them on a line and never inside a longer name (`beforehand(`). It reads
  text, not code: it cannot see a literal reached through a `let`, a `const` or a helper of its
  own, a bound split across lines or written `>` with the count on the right, or a seam call
  holding a raw string or a character escape longer than one character with a parenthesis, and
  an operand that only mentions `deadline()` passes; the gaps it lets through are listed in
  `docs/known-limits.md`.

- **No test starts the real `claude`.** A session runs the program `HARBOUR_SESSION_COMMAND`
  names (`SESSION_COMMAND` in `src/tui.rs`, on the `SEAMS` list), `claude` when it is unset.
  The end-to-end tests set it to `tests/fixtures/agent.sh`, `tests/fixtures/raw-agent.sh` or
  `tests/fixtures/registered-agent.sh` or `tests/fixtures/titled-agent.sh` (which write a registry
  file, and the second a transcript, so only under a scratch `HOME`) or `tests/fixtures/shaped-agent.sh`;
  in-process tests hand `App::new` or `Session::start` a `/bin/sh -c` script; the one executable
  a test writes is a picker whose interpreter is missing. The usage popup of `u` runs the
  session command's program only when its file name is `claude`: `tests/app/usage.rs` links
  `tests/fixtures/args-agent.sh` as `claude` in a scratch directory, and every other test hands
  the report to `App::with_usage` as a script. Every app that presses `u` needs
  `App::with_usage_place` pointing under the scratch `HOME` (`usage_states::app()` does it),
  or `u` refuses for want of a state folder.
- **No test starts the real `codex` or reads `~/.codex`.** Codex cards are tested with
  `tests/fixtures/codex-agent.sh`, which writes an invented rollout (an `acme` title, `pwd -P` as
  its `cwd`) under `$CODEX_HOME/sessions/2026/12/04/`, a fixed day folder since the end-to-end
  `PATH` has no `date`; the end-to-end tests unset `CODEX_HOME` and set
  `CODEX_HOME` under the scratch `HOME`, `tests/app/codex.rs` hands `App::with_rollouts` a scratch
  folder, and `tests/transcript/rollout.rs` writes the rollouts itself. A rollout is looked for
  at every read until found, within 500 ms of being written, and only one created after the card
  started counts: a test whose cards must each take their own rollout writes them after the
  cards start, in the order the cards started.

- **No test asks GitHub for a release.** The binary checks only when its version is not `0.0.0`,
  which a build from a working tree never is, and `--demo` never checks; `tests/update.rs` hands
  `latest` and `check` a `/bin/sh -c` script in place of `curl`, so nothing reaches the network.

- **No test opens the real fzf or reads the real zoxide database or Claude Code's projects.**
  `n` runs fzf over `picker::places` (`zoxide query --list`, then the `cwd` of the transcripts
  under the Claude projects folder, then the subdirectories) unless `picker_list` or
  `HARBOUR_DIR_PICKER` names another list or picker, both fzf and zoxide are on the build
  machine's `PATH`, and a Linux distribution may install both in `/usr/bin`. The tests of
  `places` in `tests/picker.rs` run its script directly with zoxide's name given as
  `tests/fixtures/zoxide.sh` (prints `ACME_ZOXIDE` for `query --list`) or a name on no `PATH`,
  and a scratch projects folder; the end-to-end ones write transcripts under the scratch `HOME`. The
  end-to-end tests clear `HARBOUR_DIR_PICKER` and `HARBOUR_SESSION_COMMAND` unless the test sets
  them, and run the binary on a `PATH` of links to the tools the fixtures need (`tools` in
  `tests/e2e/main.rs`), where neither is, so `n` starts at once, and with `TMPDIR` under the scratch `HOME`, so a picker still open when the tmux server dies leaves no `harbour-pick*` directory behind; they set `HARBOUR_DIR_PICKER`
  to `tests/fixtures/picker.sh` to test the picker; in-process tests hand the builder `.with_picker` of `App` a `Picker` of `/bin/sh -c`
  scripts. A picker script draws on stderr: its stdout is the directory it picks.
  The session finder runs only a picker whose file name is `fzf`, so its tests use
  `tests/fixtures/finder/fzf`, which answers like the directory picker (`.`) when it is not given
  the finder's `--with-nth=2..`, so `n` still starts a session with it set; it reads what is typed
  from `/dev/tty`, a line starting with Esc exits 130 (so a test closes it with Esc, then
  Enter), an empty line is read past, `broken` exits 2 and `cut:<text>` prints the line
  holding `<text>` without its number and dot. `tests/fixtures/nth-finder/fzf` wraps it and
  prints the line without its number unless given `--accept-nth=..` (a user's `--accept-nth`);
  `tests/fixtures/old-finder/fzf` exits 2 on any `--accept-nth`, as an fzf older than 0.60.
  `tests/fixtures/fzf/fzf`, the directory picker's stand-in, prints its arguments and its list
  on stderr, then `acme fzf listed all`, and sleeps; `tests/fixtures/home-fzf/fzf` prints each argument on a line of its own,
  then reads one key from `/dev/tty` and prints `~/acme-web` only when it was ctrl-o and it was
  given `--bind=ctrl-o:print-query`.

- **No test reads the user's config file.** The interface and `harbour config` read
  `$XDG_CONFIG_HOME/harbour/config.toml`, else `~/.config/harbour/config.toml`, so every launch
  of the binary sets `XDG_CONFIG_HOME`, or removes it and sets a scratch `HOME`, in the function
  that launches it; `tests/real_config.rs` names a launch that does neither. A `harbour config`
  test launches through `config_command` (`tests/config/command.rs`), which also removes `PATH`
  (a `codex` on it adds a line) and every `HARBOUR_` variable. A test of a setting
  writes the file under its scratch `HOME`; in-process tests call `Config::read` with the variables they give it.
- **A real Neovim runs only clean, in `tests/app/real_neovim.rs` and `tests/e2e/neovim.rs`.**
  Each test looks for `nvim` on the `PATH` the tests run with through `real_nvim` of
  `tests/support/nvim_on_path.rs`; without one it prints why and passes, and `gates.sh` says so,
  but with `CI` set it fails: the `shard` legs of `ci.yml` install a pinned Neovim, and a step
  that stops doing so turns the tests red, not into no-ops. `CI` counts when set and not empty,
  `CI=false` included, the rule `gates.sh` follows. With one, it links it as `real-nvim`
  on a scratch `PATH` (the one deliberate way that `PATH` finds it) and runs
  `tests/fixtures/nvim/nvim`, a wrapper named `nvim` (so harbour gives it `--listen`) that runs
  `real-nvim --clean`: no configuration or plugin is read, and with `HOME`, `TMPDIR` and
  `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, `XDG_STATE_HOME` and `XDG_CACHE_HOME` under the scratch
  `HOME`, nothing is written outside it. A mapping a test needs (`<C-h>` to `<C-w>h`) is typed
  in that Neovim. Every other test uses `tests/fixtures/editor.sh` or a `/bin/sh -c` script.
  Neovim's TUI runs its server (`real-nvim --embed`) in a process group of its own: killing the
  tmux server does not end it, and one stuck at a swap prompt ignores SIGTERM and outlives the
  run. Dropping a `Neovim` of either file ends what it started, then SIGKILLs every `real-nvim`
  whose command line names the test's scratch `HOME`, and fails the test while one was still
  alive; a test of `tests/e2e/neovim.rs` that leaves one behind on purpose ends it with
  `end_every_neovim`.
- **The Neovim contract tests run its TUI in a harbour `Session`, never headless.** A
  `--headless` Neovim never reaches the prompt states (NVIM v0.12.6): a multi-line `:echo`
  leaves mode `n`, a stale swap file opens without asking. So `tests/app/real_neovim.rs` starts
  the wrapper through `Editor::start` (a PTY, no tmux, no harbour process), under
  `/usr/bin/env -u NVIM -u NVIM_APPNAME -u VIMINIT -u TMUX -u TMUX_PANE` (so a Neovim under test
  never reaches the tmux cargo runs in, and a run inside tmux matches CI) with the scratch variables, finds the
  editor's private socket as the one `harbour-nvim*/socket` under the scratch `TMPDIR`, types
  keys with `session.send`, and waits for each state over that socket (`nvim::mode`, or an
  `nvim::eval` that returns 1) before it asserts on `wants_ctrl_h`, `changes` or `open`. There
  the prompts show: press-enter is mode `r` blocking, the swap prompt `r?`, a pending `C-w`
  mode `n` blocking. `Session::end` ends the embed server too, even at a swap prompt.
  `tests/e2e/neovim.rs` keeps four smoke tests that the wiring through tmux and harbour still
  holds (a tmux command run from Neovim acting on harbour's pane and C-h after it, `x` on a
  modified buffer saying it has unsaved changes, `harbour edit` twice, and `harbour edit` starting
  a Neovim stopped at a stale swap prompt, refused with exit 2)
  beside its extended-keys tests. Its `TMUX_TMPDIR` is an existing folder
  under the scratch `HOME` (tmux ignores one that does not exist), so a tmux command run there
  without `TMUX` finds no server instead of the user's default one.

- **dash is `/bin/sh` on Linux.** A session script's `read` returns non-zero when a trapped
  signal (the window change of a resize) interrupts it, so a loop written `while read` ends on
  Linux and not on macOS; write `while :; do read -r line || continue; ...; done`. A trap runs
  only once the foreground command (`read`, `dd`) returns, so a test that needs the trap to run
  sends the script a byte first.

- **The end-to-end tests lose their screen waits when the machine is busy.** At one test thread
  per core the `e2e` target starts a tmux server, a harbour and sometimes a Neovim per thread.
  Beside 24 CPU-burning processes on the 12-core build machine, 6 runs of 10 lost a test to a
  10 s screen wait (the swap prompt test 3 times, the name full of ex specials twice, the demo's
  made-up editor twice); at 2 threads, 0 of 10 failed. So `gates.sh` runs the target last, in a
  nextest run of its own, which `.github/nextest.toml` holds to 2 threads, at a cost of about
  40 s a run. An in-process
  `app` test has failed while another ship tested beside it; another worktree's gates now wait
  behind the gates lock (`scripts/AGENTS.md`), but load from anything else (a test run
  outside `gates.sh`, a build) is not covered; running out of PTYs is (see the trap below).
- **Every test that opens a PTY holds a slot first.** Several runs at once (builders',
  reviewers', CI's) once ran out of macOS's 511 PTYs (`kern.tty.ptmx_max`), and
  `tests/session/` failed with `failed to openpty: Unknown error -6` (#219); one run alone peaks
  near 70 and releases every one, so the cap is machine-wide, not per run. `hold` of
  `tests/support/pty_slots.rs` takes one of 16 slots, `<n>.lock` files under
  `/tmp/harbour-pty-slots-<uid>` (never `TMPDIR`, which a sandbox or a harness may set apart),
  each held with an exclusive `flock` that the kernel drops when the holder ends, whatever ends
  it; it waits while all are taken and panics naming the folder after its patience
  (`30 * deadline()`). One slot per test thread, kept in a thread-local, so a test that builds
  two screens never waits on itself; a thread of a test's own that opens a PTY takes a slot of
  its own. The holders: `Screen::at` (only after `needs_a_terminal()`, see the trap below) and
  the real-Neovim helper in `tests/app/`, `opened` and
  `opened_as` in `tests/session/`, `Server::start` in `tests/e2e/`, `on_a_terminal` in
  `tests/scripts/` and `wide_session` in `tests/tui.rs`, each with a test that it holds one. A
  new place that opens a PTY goes through one of them, or calls `hold` itself.
- **A `tests/app` screen runs its sessions over pipes unless its test needs a terminal.** In
  phase 54 most `tests/app` tests moved to `Transport::Pipes` (`src/session.rs`): no PTY, no
  slot, and a full `cargo test` peaked at a median of 62 PTYs instead of 110. A pipe gives up the terminal:
  no echo, Enter arrives as `\r` so `read -r line` never ends on it, no `^C`, `stty` fails,
  `[ -t ]` is false and no `WINCH` is sent. A test that needs any of that, or that fails over
  pipes, calls `needs_a_terminal()` on its first line, and its `Screen::at` gives the app a PTY
  and holds a slot. A test whose script opens `/dev/tty` needs one too: a piped child keeps the
  test run's controlling terminal (`setsid` needs `unsafe`), so on a developer's terminal its
  read stops the child (`SIGTTIN`) and its writes print there, while CI has no terminal and the
  open fails. The fake fzf of the session finder exits 2 with `acme fzf needs a terminal` when
  its stderr is not one, so a finder test left on pipes fails at once. A script's
  `stty raw -echo` alone does not need a terminal when the test checks what the program reads,
  not how its lines are laid out: it turns off a line discipline a pipe never had, but also the
  terminal's output processing, while a pipe session always draws each `\n` as `\r\n`, so a
  test of where a raw program's bare newline lands stays on a PTY; over pipes the script prints
  `stty: stdin isn't a terminal` on the screen.
- **System calls differ between macOS and Linux, and `check` runs on Linux only.** Development
  is on macOS. In phase 12 `nix::unistd::getpeereid` did not exist on Linux, so `check` failed to
  build a branch that passed on macOS, and a connection the listener closed without reading its
  request was reset on Linux (`ECONNRESET`) where macOS gives an empty read. A phase that touches
  sockets or other system calls runs its tests in a Linux container before its first push, from
  a `rust:<channel>` image, the channel of `rust-toolchain.toml` (phase 6 used `rust:1.98.1`;
  phase 12 recorded no command). The end-to-end tests are `#[ignore]` and need tmux, which the
  stock image lacks: covering them means installing tmux in the container (the `rest` leg of `shard` in
  `ci.yml` installs it with `apt-get`) and running them as `gates.sh` does, after the rest, at
  2 threads (see the trap above):
  `cargo nextest run --config-file .github/nextest.toml --test e2e --run-ignored all`.
  CI runs the targets with `cargo nextest run` in two shards, the `e2e` target at 2 threads
  (`.github/AGENTS.md`).

- **A screen assertion waits for the text it asserts, never for a neighbouring signal.** A
  session's exit can be seen before its last output is parsed, and one write can reach the
  screen in two reads. `an_exited_session_keeps_its_last_screen_dimmed` waited for the sidebar
  to say exited, then asserted `acme agent done` in the pane, and lost that race on CI. Wait
  for every text the test asserts (`wait_for_all` in `tests/app/`, `wait_for_screen_all` in
  `tests/e2e/`), the whole line rather than its prefix, and end a value the test parses (a pid)
  with a marker to wait for.

- **Keys sent to a program inside harbour are followed by a wait for their visible effect.**
  tmux delivers each `send_keys` at once, and harbour and the program take them in their own
  time, so the next group can land before the last one was handled. In the
  end-to-end test of a modified acwrite buffer, under load, the sidebar
  click was lost and its `x` reached Neovim, whose buffer read `acxme`. After each group, wait
  for what it shows and assert on what the wait returned: the typed text, the mode
  (`-- INSERT --`), a pending key in Neovim's `showcmd`, a focused border (`focused_on(screen, &sidebar_name())`), or,
  where nothing shows, an `:echo` marker that Neovim can only print once it took every key
  before it (`settled` in `tests/e2e/neovim.rs`).

- **`awk` is not the same program everywhere.** macOS ships BSD awk, the ubuntu runner's `awk`
  is `mawk`, and either may be `gawk` where someone installed it; BSD awk (version 20200816)
  and `mawk` count bytes, `gawk` in a UTF-8 locale counts characters, so in conveyor a script
  that measured `" → "` as 5 (its UTF-8 bytes) passed on one machine and failed on another. Measure a non-ASCII separator with `length()` and find it
  with `index()`, and before pushing a script that handles one, run its tests once with `gawk`
  first on `PATH` as `awk` and `LC_ALL=C.UTF-8`.
- **A reader in a pipeline reads to the end.** Under `set -o pipefail`, a writer still writing
  when its reader leaves dies of `SIGPIPE` (status 141) and fails the script: `version-check.sh`
  piped the lock into an `awk` that called `exit` once it had the version, and CI lost that race
  now and then on a correct lock. Below a pipe buffer it is timing, so a green run proves
  nothing; past it, it fails every time. In a script or a workflow, never pipe into `head`,
  `grep -q`, `grep -m`, `sed q`, `read`, a loop that `break`s, or an `awk` that calls `exit`
  outside `BEGIN` and `END`: remember the first answer (`!found && ... { print; found = 1 }`),
  `next` past the rest, set the status in `END`, take the first line with `sed -n 1p`, or feed
  the reader a here-string or a file. `tests/scripts/pipe_readers.rs` reads `scripts/*.sh` as
  shell (quotes, comments and here-documents are text) and fails, naming the file and line, on a
  pipe into `head`, `read` or a `grep` with `-q`, `-m`, `-l`, `-L` or their long names, and on an
  `exit` outside `BEGIN` and `END` in an `awk`, `gawk`, `mawk` or `nawk` program written as one single-quoted word. It
  cannot see, so this rule covers: an `awk` program held in a variable, read from a file
  (`-f`), double-quoted or only partly single-quoted, or given in a here-document; a reader
  started through another program (`xargs`, `env`, `sh -c`, `eval`); `sed q`, `perl`, `python`
  or a loop that `break`s; a `case` inside `$( )`, whose `)` ends the substitution early for the
  scan.
- **A scratch repository's `scripts/` are symlinks to the real scripts.** `link_script` links
  them, so a test that writes to one of those paths (`committed(&work, "scripts/<name>.sh", …)`)
  writes through the link and overwrites the tracked script in the worktree, and every later
  test runs the overwritten one. A test that needs a changed file under `scripts/` uses a name
  no test links.
- **Tests that write an executable and run it in the same test binary race on fork.** On Linux
  CI one test's `fs::write` was still open when another test's `Command` forked, the child
  inherited the fd and `exec` failed with `ExecutableFileBusy` ("Text file busy"); it never
  showed on macOS. `tests/scripts/` takes no mutex: its shims are symlinks to tracked scripts
  under `tests/fixtures/` (an `ln` that fails is `tests/fixtures/failing-ln.sh`, driven by
  `LN_FAILS`, `LN_FAILS_ONCE` and `REAL_LN`; a `sleep` that writes its arguments to `SLEEPS_LOG`
  is `tests/fixtures/recording-sleep.sh`, which runs `REAL_SLEEP`), and the scripts under test are symlinked into the
  scratch directory, except `a_grep_that_cannot_run_fails_the_filter` in `flake_inputs.rs`,
  which still writes its `grep` and runs it without one. A new test that does write an executable takes a mutex
  shared by every such test for its whole body. Treat a green PR run as no proof against this
  class: it is timing-dependent. nextest, which CI and `gates.sh` run, gives each test a process
  of its own, so the race only shows under a plain `cargo test`.
- **A blocked `gates.sh` outlives a test that panics.** Early lock tests left `gates.sh` runs
  waiting on a held gate after their assertions failed, orphaned for minutes in a deleted
  temporary directory, where another builder's `pgrep -f scripts/gates.sh` waited on them. A
  test that starts a `gates.sh` that can wait or block runs it as a `Gates` of
  `tests/scripts/gates_lock.rs`: its own process group, killed on drop, the test failing while
  any of it survives.
- **A scratch `HOME` does not isolate what outranks it.** A variable exported in the shell wins
  over a scratch `HOME`: `HARBOUR_DENYLIST` names the real denylist whatever `HOME` is, and
  `GIT_DIR` or a global git config reaches into the scratch repository. The `ship.sh` and
  `scrub-check.sh` tests remove `HARBOUR_DENYLIST` next to their scratch `HOME`, and `isolated`
  (`tests/scripts/helpers.rs`) drops the git variables and configs; any new launcher that sets a
  scratch `HOME` removes what outranks it too.
- **A sidebar row carries the name of the folder its session starts in.** Harbour starts
  sessions in the directory it runs from, so in-process tests once named their rows after the
  checkout's folder, and three phases had tests that failed only in a worktree with a long name.
  Every `tests/app/` screen is now built by `Screen::of` (or `Screen::wide`, 200 columns), which
  gives the app a scratch folder named `acme-home` (`home()`, `directory()` in
  `tests/app/main.rs`), so a row reads `acme-home 1` wherever the tests run; `Screen::at` takes
  the home as an argument for a test that needs its own. A test that builds an `App` and starts a
  session before `Screen::of` gives it `.with_home(home())` itself; a relative path is read from
  `home()`, not the checkout. In phase 6 three new tests broke this rule while it was enforced by
  review alone, so `tests/checkout_name.rs` now reads every Rust file under `tests/` and fails,
  naming the file and line, on a `current_dir()` call (the process's directory, which cargo sets
  to the checkout; a `Command`'s `.current_dir(<dir>)` is left alone) and on a `Screen` built as a
  struct literal outside `tests/app/main.rs`. Its `ALLOWED` list holds the two lines of
  `tests/app/moving.rs` that compare the process's directory before and after, never draw it. It
  cannot see, so this rule covers: `CARGO_MANIFEST_DIR` or a path built from it handed to a
  session, an app's home, a picker or a socket (every current use reads a file of the repository
  or names a fixture); the directory read another way (`$PWD`, `std::env::var("PWD")`, `"."`, a
  relative path); and an `App` started outside a `Screen`, which takes the process's directory
  as its home.
- **Every wait fails the test when its deadline passes**, naming what it waited for and the last
  screen, path, line or count it saw. Waits once returned the last screen silently, so a wait
  whose text could never show (a stale demo name, a card's old layout, a numbered session that
  raced) passed as a mere pause. A new wait helper fails the same way, and gets no test of its
  own: seeing it fail costs its whole patience on every run. A test that means "nothing
  happens" uses a wait that says so: it keeps drawing for a fixed time and stops early only on
  the unwanted thing (`settled` in `tests/app/main.rs`, `remembered_after_a_while` in
  `tests/app/keeping.rs`).
- **`#{pane_current_path}` is the directory of the pane's foreground process group leader.**
  `Server::run` starts harbour under a non-interactive `sh -c`, which has no job control, so
  harbour stays in the shell's process group and tmux reports the shell's directory, never
  harbour's. A user's interactive shell gives harbour a group of its own. A test that reads the
  pane's directory starts harbour with `Server::exec`, which makes it the pane's own process. No
  in-process test really moves the process: `App::new` moves nothing, and `tests/app/moving.rs`
  hands the app a recording mover.
- **`extended-keys-format` needs tmux 3.5.** The tests of `tests/e2e/keys.rs` set it (and
  `extended-keys`, which `always` needs from 3.2) on the scratch server before harbour starts;
  when tmux refuses an option they print why and pass, as the Neovim tests do without `nvim` outside CI,
  so an older tmux runs them as no-ops instead of failing the gates. `Server::server_option`
  says whether tmux took it; the real-Neovim tests under `extended-keys on` skip the same way.

## Layout

What each test file and fixture covers, moved here from the root `AGENTS.md`. Update this entry,
never the root's Layout, when a test or fixture changes what it covers.

```
tests/           by level (see "Where a test belongs"): `tests/cli.rs` runs the real binary;
                 `tests/scripts/` runs the scripts in a scratch directory and repository, with `tests/fixtures/` standing in for `cargo`, `gh`, `curl` and the scripts they call, but `tests/scripts/ratknife.rs` runs `examples/ratknife.rs` with the real cargo;
                 `tests/e2e/` runs the real binary in a scratch tmux server (`#[ignore]`, see the traps above), with `HARBOUR_SESSION_COMMAND` pointing sessions at `tests/fixtures/agent.sh` (prints its `TMUX` and `TMUX_PANE`, then what it reads, a line at a time) or `tests/fixtures/boxed-agent.sh` (a line of work above an invented Claude Code input box as wide as its terminal, drawn with shell builtins and `stty` alone, since the e2e `PATH` has no `sed` or `cut`) or `tests/fixtures/raw-agent.sh` (asks for bracketed paste and the mouse, and for the extended keys `ACME_KEYS_ASKED` holds when a test sets it, prints every byte it reads, ESC as `^`, CR as `|`, C-a as `@`, C-] as `&` and C-z as `%`) instead of `claude`, or at `tests/fixtures/args-agent.sh` (prints its arguments, also linked as `claude` on the scratch `PATH` to see what the default gets), or at `tests/fixtures/registered-agent.sh` (writes a busy registry file under `CLAUDE_CONFIG_DIR`, else `HOME`, so it only runs with a scratch `HOME`) or `tests/fixtures/titled-agent.sh` (the same with a `sessionId` and a transcript) or `tests/fixtures/resumable-agent.sh` (the same, saying `acme agent resumed <id>`, then `acme agent args:[<its arguments>]`, when `--resume <id>` is among its arguments) or `tests/fixtures/moved-agent.sh` (writes an idle registry file whose `cwd` is `ACME_MOVED_TO`, so Claude Code is seen there) or `tests/fixtures/codex-bin/codex` (a link to `tests/fixtures/codex-agent.sh`, named `codex` so harbour asks its version: `--version` prints `codex-cli` and `ACME_CODEX_VERSION`, 0.156.1 by default; writes a working Codex rollout under `CODEX_HOME`, else `HOME`, with `ACME_TITLE` as its first message; given `resume <id>`, appends `task_started` to that id's rollout and says `acme codex resumed <id>`; with `ACME_PERMISSION` set, pipes a `PermissionRequest` into the first harbour hook command its `config.toml` holds, through `/bin/sh`, as Codex would; with `ACME_SCREEN` set, prints that file and sleeps, such as a screen of `tests/fixtures/codex-screens/`, captured from codex-cli 0.177.1 and redacted: `working.txt` while a command its reviewer approved runs, `approval-prompt.txt` asking the user to run a command, `patch-prompt.txt` asking to make edits) or `tests/fixtures/fifo-agent.sh` (makes its registry file a FIFO, which holds harbour's draw thread in its read until a test opens it for writing, how `tests/e2e/signals.rs` holds the loop); `tests/e2e/cards.rs` holds the tests of the cards, `tests/e2e/cursor.rs` reads `#{cursor_shape}` of harbour's pane with `tests/fixtures/shaped-agent.sh` (sends `ESC [ <line> SP q` for each line it reads), `tests/e2e/keys.rs` the keys under tmux's `extended-keys` on, off and always, in the xterm and the csi-u form, what an editor that asked for extended keys gets and what Claude Code gets after its startup request, `HARBOUR_DIR_PICKER` at `tests/fixtures/picker.sh` (prints its `TMUX` and `TMUX_PANE` on stderr, then the line it reads), `HARBOUR_EDITOR` at `tests/fixtures/editor.sh` (prints its first and last argument and its `TMUX` and `TMUX_PANE`, also linked as `nvim` to see what Neovim gets) or at `tests/fixtures/nvim/nvim` (a real Neovim with `--clean`, see the traps above), all three cleared from the environment unless the test sets them, `CLAUDE_CONFIG_DIR` cleared, `TMPDIR` a directory under the scratch `HOME` (so a picker left open leaves nothing behind), `HARBOUR_LOG` cleared, so the log is on (a failing test prints the newest log under that `HOME`; `tests/e2e/log.rs` checks it never holds what was typed, pasted or a title), and `PATH` a scratch directory of links to the few tools the fixtures run and to the binary as `harbour`, so no fzf or zoxide is on it;
                 `tests/log.rs` covers the log's folder, file, stamp, sweep, `newest` and the `panic` line of `finish_after`; `tests/app/logging.rs`, `logging_lives.rs` and `logging_edits.rs` what the app logs, read from a `Log::sending` channel;
                 `tests/status.rs` runs `harbour status` over summaries a test writes and locks itself, `tests/summary.rs` writes them with `Summary`;
                 `tests/session/` (`card.rs` a Codex card's id in `HARBOUR_CARD` over a PTY and pipes, `keyboard.rs` what a program asked for in keys, `pipes.rs` a session over pipes, `slots.rs` that a session holds a PTY slot, `synchronized.rs` what it draws while its program holds a synchronized update open) and `tests/app/` run sessions in process, as `/bin/sh -c` scripts, `tests/app/frames.rs` the frames written to the terminal and that a synchronized update never ended still shows, `tests/app/piped.rs` that a screen's agent, resume, editor, picker, session finder and usage run over pipes and that `needs_a_terminal()` gives them a PTY;
                 `tests/pty_slots.rs` covers the PTY slots of `tests/support/pty_slots.rs` (one held, another thread's another, a wait while all are taken, one per thread, freed when the thread ends or panics, giving up after its patience, the fixed folder, the count), `tests/scripts/terminal.rs` that `on_a_terminal` holds one;
                 `tests/edit.rs` runs `harbour edit` against listeners of `tests/handoff.rs`'s kind, which a test answers itself; `tests/app/handoff.rs` hands the app requests and stands in a socket for Neovim; `tests/app/nearest.rs` covers which holder gets the file and what moves its last use; `tests/e2e/edit.rs` runs `harbour edit` against harbour, and `tests/e2e/neovim.rs` holds four smoke tests and the extended-keys tests against a real clean Neovim; `tests/app/real_neovim.rs` runs that Neovim's TUI in a harbour session and checks `mode`, `eval`, `edit`, `changes`, `wants_ctrl_h`, `wants_ctrl_l` and `open` against it, and that `real_nvim` of `tests/support/nvim_on_path.rs` (how both files find `nvim`) fails without one in CI and skips outside it; `tests/app/neovim.rs` stands in a socket for Neovim and covers C-h, swapped C-l (`wants_ctrl_h`, `wants_ctrl_l`), `x` and `q` over it; `tests/idle.rs` (Linux only) counts the listener thread's wake-ups while idle;
                 `tests/keymap.rs` is the table of what `Keymap::after` makes of the key after the prefix, `tests/app/prefix.rs` covers the prefix and what follows it in process, `tests/app/previous.rs` the prefix twice switching to the previous card, `tests/app/renaming.rs` the rename popup of the prefix then `r` (what it takes, where it shows, the given title on the card, the headline and the finder), `tests/app/given_titles.rs` a given title saved, recalled and carried over a merge, `tests/rename.rs` the table of the line `line` draws and where its cursor sits, `tests/field.rs` the line editing of `Field` (each key, the grapheme cursor, the length limit), `tests/card/titles.rs` a given title on a card, `tests/memory/titles.rs` the given title in the file, `tests/app/marks.rs` the waiting mark, the way to the help (with the hint bar off) and the version on the sidebar's bottom border (a newer release's too), `tests/app/hints.rs` the hint bar on the sidebar's last row (per focus, the narrow layout, no session, zoomed, under a question, off), `tests/footer.rs` the table of how the hint and the version fit it (a newer release's version and arrow too), `tests/update.rs` the release check (`newer`, the cache and the request of `latest` against `/bin/sh -c` scripts named `curl`, never the network, `checks`, and `check` answering in the background), `tests/app/help_upgrade.rs` the help's upgrade line, `tests/hints.rs` the table of the hint bar at the sidebar's foot and the empty pane's line, `tests/help.rs` the help's groups, lines, title and footer and the table of its search (`matching`, `found`), `tests/search_footer.rs` the table of `search_footer` (the query, the cursor's column, the scrolled view), `tests/app/help.rs` its box (centred, two columns where they fit, clipped, the accent) and the keys of its search, `tests/app/help_editing.rs` the query edited at its cursor and the terminal cursor in the bottom border, `tests/e2e/help.rs` the demo's help narrowed by typing and the newer release the demo fakes, `tests/app/jumping.rs` the prefix then a digit (one read from a card on the screen too), `tests/app/reordering.rs` `J` and `K` moving a card and saving every card's position (none while a memory is left out), `tests/app/grouping.rs` the cards kept grouped by repository (a start, a recall, a session that moved, `j`, the prefix then a digit, `J` and `K` by group), `tests/group.rs` the table of `order`, `step` and `member`, `tests/card/groups.rs` a group's header, line 3 and scroll, `tests/e2e/keys.rs` the prefix sequences through tmux with extended keys on and off;
                 `tests/app/settling.rs` what each step's result ends harbour in (a caught signal stops it and ends by that signal, an end of input or EIO by HUP, any other error stops it and goes on as the error, a signal after a confirmed quit ends by it and logs nothing more), `tests/app/zoom.rs` covers zoom in process, `tests/app/width_keys.rs` the width keys, `tests/app/side.rs` side by side in process, `tests/app/side_jump.rs` the jumps and `harbour edit` while side by side, `tests/app/side_states.rs` the rest of its states, `tests/app/side_border.rs` its borders, `tests/app/side_mouse.rs` its clicks and gestures, `tests/app/side_swap.rs` the swaps, `tests/app/finding.rs` and `tests/app/finding_states.rs` the session finder in process (`HARBOUR_DIR_PICKER`'s place taken by `tests/fixtures/finder/fzf`, a script named `fzf` that prints its arguments and the list on stderr, then picks the first listed line holding what is typed, never a real fzf; `tests/fixtures/nth-finder/fzf` prints the line without its number unless given `--accept-nth=..`, `tests/fixtures/old-finder/fzf` refuses `--accept-nth` as an old fzf does), `tests/finder.rs` its lines, `tests/picker.rs` the message of a list that cannot be written, every state of the default list `places` prints, and a scan of more transcripts than one command line holds, `tests/app/picker.rs` the directory picker in process (the list once each and a line at a time, the ctrl-o bind and its header, left out for the demo, and no Enter bind, a picked `~/`), `tests/e2e/finding.rs` the prefix then `s` through tmux and a working dot drawn yellow in the popup, `tests/app/zoom_border.rs` the zoomed top row (its arrow for a newer release), `tests/zoom.rs` the table of how its headline fits a room and its colours, `tests/mission/main.rs` the table of Mission Control's grid, tiles, labels, borders, notes, moves, order, footer and title, `tests/mission/filters.rs` its title row's marks, the filter's match, its typing line (the cursor's column, the scrolled view) and the no match line, `tests/mission/pages.rs` its pages, turns and dots, `tests/mission/input_box.rs` where Claude Code's input box starts on a screen (`mission::input_box`), `tests/mission/summary.rs` a small tile and its three lines (`mission::small`, `mission::summary`), `tests/app/mission.rs` Mission Control in process (in and out, the keys, the tiles, a Claude Code tile ending above its input box and a Codex or zoomed one not, nothing resized, each state's border, note and dimmed body, the counted title bar), `tests/app/mission_order.rs` its order (waiting first, the numbers, the prefix's digits, the opening tile, the selection kept, `s`, a zoomed card pushed to the next page staying zoomed with that page's chips), `tests/app/mission_pages.rs` its pages (the opening page, `[` and `]`, the dots beside the footer, digits, moves and the prefix's digits on the page, the zoomed strip), `tests/app/mission_filters.rs` `w` and `/` (the shown tiles, the marks, typing, editing at the cursor, the terminal cursor, Backspace, Enter, Esc clearing then leaving, the no match lines, the filter cleared on opening, a zoomed session that stops waiting), `tests/app/mission_small.rs` small tiles (the summary in place of the screen, a tile of 30 by 6 and a zoomed one keeping it, a stopped card), `tests/app/mission_zoom.rs` its zoom (`z` and Enter, the strip and footer, the resize and the size given back, the cursor, keys, Esc and paste to the zoomed session, a stopped card, an exited session's last lines, the prefix then `z`, `h`, `l` and `p`, the input logged under the zoomed session, a prefix action acting on the zoomed card, the size after a terminal resize), `tests/session/tail.rs` a tile's body (`Session::draw_tail`), `tests/e2e/mission.rs` the prefix then `m` in `--demo` through tmux, the waiting session first and `s`, a zoom typed to, flipped and back to the grid, a Claude Code tile ending above its input box, `w`, `/` cleared by Esc, `[` and `]` past nine cards, and the demo's small tiles at 80 by 17;
                 `tests/tmux.rs` runs `select` against a `/bin/sh -c` script in place of tmux (`Tmux::with_program`); `tests/app/navigating.rs` covers C-j and C-k in process the same way; `tests/e2e/navigating.rs` splits the scratch server's window and reads which pane is active, with `tmux` linked onto the scratch `PATH`;
                 `tests/app/moving.rs` hands the app a recording move, never the real one; `tests/e2e/moving.rs` reads `#{pane_current_path}` of a harbour started with `Server::exec`;
                 `tests/app/usage.rs` covers the usage popup of `u` (what reaches it, what it leaves behind, its program), `tests/app/usage_states.rs` what it shows (the loading animation and its clock, nothing, an exit, its size, its width after a shrink and its private folder), `tests/app/usage_bars.rs` the bars a finished report draws, no text before them and `t` while the report loads (that they stay once shown only on Linux, where a PTY still delivers what a child of the report prints after it exits, so that test keeps a PTY), `tests/usage/` the table of what `parse` reads and `lines` draws (`main.rs`) and what `loading` draws (`loading.rs`);
                 `tests/agent.rs` pins what `Agent` says for Claude Code and Codex (program, name, folders, usage, subagents) and what `agent::claude` says (file names, arguments, tasks), `tests/config/agent.rs` the command each agent runs (`command_for`, wrappers included), an old `agent` line ignored, `HARBOUR_AGENT` not read and `codex_icon`, `tests/app/codex.rs` Codex cards in process (a rollout's title and dot, the captured screens read as working or not, `codex` on the border, two cards in one directory, rollouts written together going to the cards in start order, a new conversation's rollout replacing the first, a card left alone by a removed or tidied card keeping its own, `u` with Codex alone on `PATH`, the demo's card), `tests/app/codex_resume.rs` Codex cards remembered, recalled stopped, resumed with `resume <id>` on their own rollout (installing the hook; a hook that cannot be installed still leaves the pane focused, side by side too, with the message shown), dropped when it is gone, forgotten with `x` and tidied, a new or resumed card following the conversation Codex's hook names for its card id, and both agents' remembered sessions back together in their saved order, `tests/app/codex_waits.rs` (its sessions run `tests/fixtures/codex-bin/codex`, or `tests/fixtures/codex-sh/codex`, a `codex` answering `--version` as above, logging each ask to `ACME_VERSION_LOG`, hanging at the first ask when `ACME_VERSION_HANG_ONCE` names a file not there yet, printing a byte that is not UTF-8 first when `ACME_VERSION_NOT_UTF8` is set, and running `/bin/sh` with any other arguments; its apps run on a `with_codex_clock` of `hook::GRACE` ahead, so a request shows waiting at once, but for the test of the grace; `tests/app/codex_resume.rs` uses it too) a Codex card waiting through the hook's status file and back, kept working by a captured screen of a running command but not of a command or patch approval prompt, the hook skipped for an older Codex, its version asked once a run, a failure said once a run (a token count keeps the wait, a tool output ends it), the hook installed at a start, again once removed, never under Claude Code alone, and a failure on the message line, `tests/codex_hook/` installing and checking the hook in `config.toml` and running its command through `/bin/sh` without `harbour` and with `tests/fixtures/old-harbour/harbour` (a `harbour` that knows no `codex-hook`) (`main.rs`), and its status files (`statuses.rs`); `tests/new_session.rs` the table of the new session window's lines (`lines`, `label`, `glyph`, `folder`), `tests/app/new_session.rs` the window in process (one agent skipping it, the directory, the keys, Enter and `l` without a picker focusing the new pane, the window closed by a resize too narrow for it, a Ctrl key doing nothing, no window on a screen too narrow for it, the picker from it and paste and clicks reaching it, the last agent's file, the demo), `tests/e2e/cards.rs` `n` with one and both agents on the scratch `PATH` and a remembered Codex session left out while `codex` is not on it;
                 `tests/tabs.rs` is the table of how the pane border's names fit a width, with and without icons, for `claude` and `codex`;
                 `tests/tidy.rs` is the table of which cards `tidy::due` picks, `tests/app/tidying.rs` the app removing them (an exited card, a stopped one at start, the selected one kept, nothing while something is open, the log, a zoomed card leaving Mission Control's zoom for the grid) under `with_tidy_after`, `with_tidy_every` and `with_tidy_clock`, `tests/config/tidy.rs` reading `tidy_after`, `tests/config/sidebar.rs` an old `sidebar` line accepted, ignored and named by `harbour config`;
                 `tests/app/changelog.rs` covers the changelog view of `c` in process (`App::with_changelog` gives it a text), `tests/changelog.rs` the lines `shown` makes;
                 `tests/text.rs` covers measuring, cutting, wrapping and cleaning text, `tests/card/` a card's lines (`main.rs`, `colours.rs` its colours, `activity.rs` the selected card's lines 3 and 4: the facts, the subagents and the tasks, `compact.rs` an unselected card's rows by its state and its last prompt, the blank between repositories and the scroll as heights change, `heights.rs` cards of any height under `with_rows`, `digits.rs` each card's jump digit), `tests/repo.rs` reading a repository and branch from scratch `.git` layouts, `tests/transcript/` reading a transcript (`main.rs`; `tasks.rs` its tasks; `rollout.rs` a Codex rollout: which file is found, when a newer one replaces it, when it is born and what is read; `resumed.rs` its session id, a resumed rollout found by id, `located` and `existing`; `following.rs` a lost rollout looked for again, the turn of a resumed rollout that was unreadable or rewritten, and the conversation Codex's hook names followed (one from VS Code too, one whose rollout or whole first line appears later, looked for again only after a while; not one of another source, after which a newer rollout of its directory still takes the card, and no newer rollout once one is accepted); `tools.rs` the last tool call of a transcript and of a rollout), `tests/memory/` every file state of the remembered sessions (`reserving.rs` the locks and the sweep, `places.rs` the directory bytes and the configurations);
                 `tests/keys.rs` is the table of the bytes each key sends, `tests/input.rs` the table of what each sequence reads as, `tests/mouse.rs` the table of what a session receives for each mouse event, mode, gesture and modifier;
                 `tests/tui.rs` covers entering the terminal (extended keys asked for) and leaving it (mouse capture, bracketed paste and extended keys off, the default cursor shape only after another was sent) and the panic hook, `tests/cursor.rs` when a cursor shape is sent;
                 `tests/config/` reads the settings file in process (every refusal, the precedence) and runs `harbour config`; `tests/e2e/config.rs` runs the interface over a scratch config (an old `agent` line said to be ignored on the message line, an old `sidebar` line ignored and a card growing as it starts waiting); `tests/real_config.rs` fails while a launch of the binary under `tests/`, or the launch line of `scripts/screenshots.sh`, leaves the user's `XDG_CONFIG_HOME` or `HOME` in place, naming it;
                 `tests/readme.rs` pins the README shape (see `docs/AGENTS.md`);
                 `tests/topics.rs` pins the command-line help (the first page, a topic's layout, an entry for every setting `harbour config` reports and every action, the search, 80 columns) and `tests/help.rs` the `every` it lists the keys from; `tests/e2e/help.rs` runs `harbour --help` on a terminal, bold with `NO_COLOR` empty and plain with it set;
                 `tests/workflows.rs` fails while the one release job reading `secrets.TAP_TOKEN` lacks `environment: homebrew-tap` or has a checkout not pinned to `ref: main`, or a workflow but `release.yml` names `TAP_TOKEN`;
                 `tests/skills.rs` fails while the `orchestrate-issue-execution-autonomously` skill does not find the owner's login as a step of its own, its first `gh issue list` lacks `--author <login>` or `author`, or a `gh issue list`, `gh issue view` or `gh api .../issues/` line without that filter reads a `title`, `body` or `comments` (no `--json`, or no `--jq`, counts as reading them; a listing of `--author app/github-actions` may read a `title`), and while the `adversarial-review` skill's `keys=(` sequence misses a key of `KEYS` of `src/help.rs`, sends one `KEYS` puts after `C-/` without `C-_` before it or one without `C-/` after `C-_`, or does not end with `C-_ q y`;
                 `tests/agents_size.rs` fails while the root `AGENTS.md` is over 12 KiB, a line of the fenced block inside its `## Layout` section over 120 characters, or the `CLAUDE.md` of `src/`, `tests/`, `scripts/`, `docs/` or `.github/` neither a symlink to `AGENTS.md` nor a file holding only that name, or that directory's `AGENTS.md` missing; `tests/scripts/flake_inputs.rs` also checks that an `AGENTS.md` or `CLAUDE.md` under `src/` is no flake input;
                 `tests/source_size.rs` fails while any Rust file under `src/` or `tests/` is longer than 700 lines, naming it;
                 `tests/checkout_name.rs` fails while a test under `tests/` reads the process's directory (`current_dir()`, the checkout under cargo) or builds a `tests/app/` `Screen` outside `tests/app/main.rs`, naming the file and line (what it cannot see: `tests/AGENTS.md`);
                 `tests/toolchain.rs` fails while `rust-version` in `Cargo.toml` differs from the `major.minor` of the channel of `rust-toolchain.toml`, or `flake.nix` stops leaving out its components;
                 `tests/plans.rs` fails while a plan file is missing from the `PLAN.md` index, a phase plan has no `## Outcome` or a malformed `## Hurdles`, a sweep phase's `## Outcome` has no `### Sweep`, or a phase has no `plans/metrics.md` row;
                 `tests/wall_clock.rs` fails while a test bounds elapsed time by a constant or hands a seam a literal deadline (see the traps above);
                 `tests/dead_code.rs` fails while a `pub` item under `src/` has its name nowhere else in `src/` (a name scan, not a resolver) and is not on its `SEAMS` list, while a seam on that list is no longer declared or used by a test, or while a `dead_code` attribute sits anywhere under `src/` or `tests/`, naming each;
                 a test file that outgrows the limit becomes a folder (`tests/<name>/main.rs` plus one file per topic), so it stays one binary
```
