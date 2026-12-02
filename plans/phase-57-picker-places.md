# Phase 57: the directory picker lists useful places, and takes a typed path

`n` opens fzf over the directory harbour was opened in, then `zoxide query --list`. Without
zoxide it lists one directory, and a directory never visited cannot be picked at all (#263).

## Verified facts

- **The popup's own shell writes fzf's list.** `LISTING_INTO` (`src/picker.rs`) makes a FIFO in
  the pick's private directory, writes harbour's directory then the list command's lines into
  it from a background subshell, and runs fzf on it, so a slow list never holds up the popup
  (`a_slow_list_holds_up_neither_harbour_nor_the_picker`). The subshell is in the popup's
  process group and ends with it.
- **The list command is `Picker::Fuzzy`'s `list`**, `zoxide query --list` from `dir_picker` in
  `src/tui.rs`; `--demo` gives its own made-up script and no harbour directory.
- **Superseded by review round 5, which moved the typed path to ctrl-o:** **fzf 0.74 takes `--bind=enter:accept-or-print-query`** and prints the query, alone on its
  line and exit 0, when nothing matches, `--no-print-query` included (checked in a scratch
  tmux). `fzf --bind=enter:<unknown> --version` exits 2 with `unknown action`, and with a known
  action prints the version and exits 0, so the same probe as `READING_FROM`'s
  `--accept-nth=.. --version` tells an fzf that knows the action.
- **A picked line is joined to the directory harbour was opened in and canonicalized**
  (`Pick::picked`); a line that is not a directory is refused by `Session::start` as
  `Not a directory: <path>` on the message line, the way a stale zoxide entry is refused today.
- **Claude Code names each projects folder after the directory a conversation started in**, and
  every transcript line of a conversation carries `"cwd":"<path>"`, written by
  `JSON.stringify`: only `"`, `\` and control characters are escaped.

## Decided

- The owner's: one list, duplicates removed, in this order: harbour's directory; zoxide's list
  when zoxide is installed; the directories Claude Code has run in, newest first, existing ones
  only; the subdirectories one level below harbour's directory, hidden ones left out.
- The owner's: `picker_list` (a program, then its arguments) replaces all but harbour's
  directory; `HARBOUR_DIR_PICKER` and a `picker` that is not fzf behave as today.
- The owner's: a typed path is opened by a key of its own, ctrl-o (`print-query`), never by
  Enter, which stays fzf's accept of the highlighted line (review round 5, replacing the Enter
  bind of rounds 1 to 4); fzf's header names the key; a leading `~/` is the home directory, a
  relative path is read from harbour's directory.
- The default list is a shell script (`picker::places`), run by the popup's shell as the list
  command is today: it ends with the popup, holds nothing up, and needs no new subcommand.
- Claude Code's directories, bounded: the projects folders ordered by their newest transcript
  (review round 4, since a folder's own time moves only when a file is added or removed in it),
  found with `find` and `xargs` so no command line holds every transcript (review round 5),
  and for each the `cwd` of that transcript,
  read line by line until the first line holding one or until about 64 KiB have been read
  (whole lines, so a longer first line is still read whole). One directory a folder, since the
  folder is named after it.
- Duplicates go in the popup's shell: an `awk` that drops harbour's directory, empty lines and
  any line seen before, flushing each line so the list still streams.
- `picker_list` is read from the file only, like `nerd_font`: no variable. `harbour config`
  prints `picker_list = built in  (default)` without one.
- A typed path that is not an existing directory is refused as any picked path is today:
  `Not a directory: <path>`, nothing starts. A bare `~` is not the home directory: only `~/`.
- `~/` is read only for the fzf picker; a `HARBOUR_DIR_PICKER` or non-fzf picker's line is
  joined as today.

What the user sees for each outside state:

| State | What the list shows | What Enter or ctrl-o does |
| --- | --- | --- |
| zoxide not installed | harbour's directory, Claude Code's, the subdirectories | as listed |
| zoxide installed | harbour's directory, zoxide's list, then the rest, no duplicate | as listed |
| zoxide fails or prints nothing | as without zoxide | as listed |
| Claude projects folder missing (no `~/.claude`) | no Claude Code directories | as listed |
| Claude projects folder empty | no Claude Code directories | as listed |
| Claude projects folder unreadable | no Claude Code directories | as listed |
| a projects folder or its newest transcript unreadable | that folder left out | as listed |
| newest transcript without `cwd` in the lines read before about 64 KiB, or with an escaped one | that folder left out | as listed |
| `cwd` no longer exists | left out | as listed |
| harbour's directory unreadable or with no subdirectory | no subdirectories | as listed |
| `picker_list` set | harbour's directory, then its lines, no duplicate, no zoxide, Claude or subdirectories | as listed |
| `picker_list` fails, cannot start or prints nothing | harbour's directory alone | as listed |
| `picker_list` prints a line that is not a directory | listed | `Not a directory: <path>` |
| text typed, then Enter | | the highlighted line, as fzf always does; nothing when nothing matches |
| text typed, then ctrl-o | | the text as a path: `~/` from home, relative from harbour's directory, even when it matches a listed path |
| ctrl-o with nothing typed | | nothing starts |
| the user's `FZF_DEFAULT_OPTS` has its own `--header` | | harbour's header replaces it (a command-line option wins) |
| the user's `FZF_DEFAULT_OPTS` binds ctrl-o | | harbour's bind replaces it in this picker |
| more transcripts than one command line holds | as with fewer | |
| the Claude projects folder is a symlink | as when it is not (`find -H`) | |
| GNU ls with `QUOTING_STYLE` set, a projects path with a space | listed as without it | |
| typed path is not an existing directory | | `Not a directory: <path>`, nothing starts |
| `HOME` unset | | `~/x` is read as a relative path, so `Not a directory` |
| `HARBOUR_DIR_PICKER` or a non-fzf `picker` | that picker alone, as today | as today |
| `--demo` | the made-up directories, as today | as listed; no ctrl-o and no header, so the demo never starts in a real directory |

Shared or changed in between: every read happens when `n` opens the popup; a folder that goes
between the list and Enter is refused as `Not a directory`. Two harbours read, never write.

The only new text is fzf's one-line header, which fzf fits to the popup, so no width table is needed.

## Tasks

1. `picker::places`, the default list script: zoxide, Claude Code's directories, the
   subdirectories, and every state of the table above (`tests/picker.rs`).
2. The popup's shell drops duplicates (`tests/app/picker.rs`).
3. fzf given `--bind=ctrl-o:print-query` and its header, never an Enter bind
   (`tests/app/picker.rs`), and ctrl-o through tmux (`tests/e2e/config.rs`).
4. A picked `~/` read from the home directory, for fzf only (`tests/app/picker.rs`).
5. `picker_list` read from the file, refused like any program, shown by `harbour config`
   (`tests/config/`).
6. The interface lists the default places and `picker_list`'s lines (`tests/e2e/config.rs`).
7. `harbour --help` (`tests/cli.rs`), `src/AGENTS.md`, `tests/AGENTS.md`, the fragment.

## Outcome

- **`n` lists useful places without zoxide.** After harbour's directory: zoxide's list when it
  is on `PATH`, the directories Claude Code ran in (one a projects folder, ordered by its newest
  transcript),
  then the subdirectories one level below harbour's directory, hidden ones left out, each line
  once. All of it is written by the popup's own shell, so the popup opens as fast as before.
- **`picker_list`** (file only) replaces everything after harbour's directory; `harbour config`
  prints `picker_list = built in  (default)` without it.
- **ctrl-o opens the typed text as a path** (review round 5): fzf gets
  `--bind=ctrl-o:print-query` and `--header=ctrl-o: open the typed path`; Enter is fzf's own
  accept again. `print-query` has been in fzf since 0.12.2, so no probe; it prints the text
  alone and exits 0, which harbour reads as any picked line. ctrl-o is in none of fzf's default
  bindings. The header and the bind replace a user's own from `FZF_DEFAULT_OPTS`, since a
  command-line option wins. Rounds 1 to 4 tried to make Enter tell a typed path from a search
  (an inline `case`, `--with-shell`, a private script fzf ran through `sh`, a path-shape rule,
  a directory check); every round found another hole, so the owner moved it to its own key and
  all of that was deleted. `~/` is read from `HOME`, a relative path from harbour's directory.
- **The list streams under mawk** (review round 1): mawk holds a pipe's input until its end, so
  the dedup `awk` gets `-W interactive` when `awk -W version` names mawk.
- **The Claude Code scan forks a fixed number of processes** (review round 1): `find` names the
  projects folders, `xargs` hands them to `ls -t`, which lists each folder whole by age, an `awk`
  keeps each folder's newest transcript, `xargs` hands those to `ls -t` again to order the
  folders by it (review round 4), and one `awk` reads each; `QUOTING_STYLE=literal` keeps GNU ls
  from quoting a path (review round 3). Round 4's single `ls -t` over every transcript failed
  with `E2BIG` past about 7,000 transcripts and the section vanished; with `xargs` no command
  line holds every transcript (review round 5), and past about 7,000 folders the order holds
  only within each batch. Kept in shell rather than Rust: in Rust the scan would need a thread
  of its own handing a file to the popup's shell, or a hidden subcommand, which the usage rule
  forbids; the shell fix is a few lines. 500 folders took 8.1 s before round 1; 500 folders of
  10 transcripts each take about 0.16 s now.
- A typed path that is not a directory is refused as `Not a directory: <path>`, the existing
  refusal; `~/` followed by more slashes stays under the home directory (review round 7).
- A projects folder reached through a symlink is followed (`find -H`, review round 6), and
  only `ls` lines that start with the projects path are read as folder headers (review round 7).
- Seven review rounds; the last found no must or should.
- `HARBOUR_DIR_PICKER`, a non-fzf `picker` and `--demo` behave as before; `~/` is read only for
  the fzf picker.
- No new subcommand: the Claude Code directories are read by the shell script `picker::places`
  in the popup: two `ls -t` through `xargs` and one `awk` that reads each newest
  transcript line by line until a `cwd` or about 64 KiB.

## Hurdles

- `review-loop` Round 1 found the list held back by mawk on Linux, Enter on a half-typed word
  opening it as a path, and an 8 s scan of 500 projects folders; a mawk on `PATH` and a timed
  run of 500 made-up folders would have shown the first and last before review → code
- `design` The typed-path Enter took two rounds of holes (a bare word before the list loaded,
  then `--with-shell` changing every fzf child's shell) before it became a script of its own,
  run by whatever shell fzf uses → code
- `test-seam` The first ordering tests stayed green with `ls -t` swapped for `ls`, since the
  invented names sorted the same way by name as by age; names now sort against their ages → code
- `review-loop` Round 4 found a typed directory losing to a listed path it fuzzy-matched, since
  `accept-or-print-query` takes a match first; a hand check with a typed path that matches a
  listed one would have shown it → code
- `design` The Claude Code scan needed three rounds for one class each (GNU `ls` quoting,
  folder time against transcript time, `E2BIG` on a glob of every transcript); a test with more
  transcripts than one command line holds now guards the last → code
- `design` One key for both the fzf filter and a typed path kept breaking: four review rounds
  each found a state where Enter did the wrong one, so the owner moved the typed path to a key
  of its own, ctrl-o → code
- `review-loop` Round 7 found no must or should; its nits (two e2e tests asserting text they
  never waited for, `~//` leaving the home directory, an `ls` line ending in `:` read as a
  folder header) were fixed in the closing ship → code
- `ci` `gates_lock::poll::gates_waiting_for_the_lock_check_it_again_after_the_poll` failed two
  ships under load (a 1 s wait polled every 0.2 s) and passed alone and on the rerun → backlog
