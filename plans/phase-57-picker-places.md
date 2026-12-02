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
- **fzf 0.74 takes `--bind=enter:accept-or-print-query`** and prints the query, alone on its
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
- The owner's: when the typed text matches nothing, Enter takes it as a path through fzf's
  `accept-or-print-query`, only when the installed fzf takes it; a leading `~/` is the home
  directory, a relative path is read from harbour's directory.
- The default list is a shell script (`picker::places`), run by the popup's shell as the list
  command is today: it ends with the popup, holds nothing up, and needs no new subcommand.
- Claude Code's directories, bounded: the projects folders newest first (`ls -t`, a folder's
  time moves when a conversation starts in it), and for each the `cwd` of its newest transcript
  read from its first 64 KiB. One directory a folder, since the folder is named after it.
- Duplicates go in the popup's shell: an `awk` that drops harbour's directory, empty lines and
  any line seen before, flushing each line so the list still streams.
- `picker_list` is read from the file only, like `nerd_font`: no variable. `harbour config`
  prints `picker_list = built in  (default)` without one.
- A typed path that is not an existing directory is refused as any picked path is today:
  `Not a directory: <path>`, nothing starts. A bare `~` is not the home directory: only `~/`.
- `~/` is read only for the fzf picker; a `HARBOUR_DIR_PICKER` or non-fzf picker's line is
  joined as today.

What the user sees for each outside state:

| State | What the list shows | What Enter does |
| --- | --- | --- |
| zoxide not installed | harbour's directory, Claude Code's, the subdirectories | as listed |
| zoxide installed | harbour's directory, zoxide's list, then the rest, no duplicate | as listed |
| zoxide fails or prints nothing | as without zoxide | as listed |
| Claude projects folder missing (no `~/.claude`) | no Claude Code directories | as listed |
| Claude projects folder empty | no Claude Code directories | as listed |
| Claude projects folder unreadable | no Claude Code directories | as listed |
| a projects folder or its newest transcript unreadable | that folder left out | as listed |
| newest transcript without `cwd` in its first 64 KiB, or with an escaped one | that folder left out | as listed |
| `cwd` no longer exists | left out | as listed |
| harbour's directory unreadable or with no subdirectory | no subdirectories | as listed |
| `picker_list` set | harbour's directory, then its lines, no duplicate, no zoxide, Claude or subdirectories | as listed |
| `picker_list` fails, cannot start or prints nothing | harbour's directory alone | as listed |
| `picker_list` prints a line that is not a directory | listed | `Not a directory: <path>` |
| typed text matches nothing, fzf takes `accept-or-print-query` | | the text as a path: `~/` from home, relative from harbour's directory |
| typed text matches nothing, fzf too old for it | | nothing happens, as today (fzf exits 1) |
| typed path is not an existing directory | | `Not a directory: <path>`, nothing starts |
| `HOME` unset | | `~/x` is read as a relative path, so `Not a directory` |
| `HARBOUR_DIR_PICKER` or a non-fzf `picker` | that picker alone, as today | as today |
| `--demo` | the made-up directories, as today | as listed |

Shared or changed in between: every read happens when `n` opens the popup; a folder that goes
between the list and Enter is refused as `Not a directory`. Two harbours read, never write.

The plan draws no new text in the interface, so no width table is needed.

## Tasks

1. `picker::places`, the default list script: zoxide, Claude Code's directories, the
   subdirectories, and every state of the table above (`tests/picker.rs`).
2. The popup's shell drops duplicates (`tests/app/picker.rs`).
3. fzf given `--bind=enter:accept-or-print-query` when it takes it (`tests/app/picker.rs`, a
   fixture fzf that refuses it), the e2e fake fzf answering `--version`.
4. A picked `~/` read from the home directory, for fzf only (`tests/app/picker.rs`).
5. `picker_list` read from the file, refused like any program, shown by `harbour config`
   (`tests/config/`).
6. The interface lists the default places and `picker_list`'s lines (`tests/e2e/picker.rs`).
7. `harbour --help` (`tests/cli.rs`), `src/AGENTS.md`, `tests/AGENTS.md`, the fragment.

## Outcome

- **`n` lists useful places without zoxide.** After harbour's directory: zoxide's list when it
  is on `PATH`, the directories Claude Code ran in (one a projects folder, newest folder first),
  then the subdirectories one level below harbour's directory, hidden ones left out, each line
  once. All of it is written by the popup's own shell, so the popup opens as fast as before.
- **`picker_list`** (file only) replaces everything after harbour's directory; `harbour config`
  prints `picker_list = built in  (default)` without it.
- **Enter on text that matches nothing opens it as a path** when fzf takes
  `--bind=enter:accept-or-print-query` (probed with `--version`, as `--accept-nth` is): `~/`
  from `HOME`, relative from harbour's directory; anything else as fzf's no match today. A typed
  path that is not a directory is refused as `Not a directory: <path>`, the existing refusal.
- `HARBOUR_DIR_PICKER`, a non-fzf `picker` and `--demo` behave as before; `~/` is read only for
  the fzf picker.
- No new subcommand: the Claude Code directories are read by the shell script `picker::places`
  in the popup, bounded to one `ls` of each projects folder and the first 64 KiB of its newest
  transcript.

## Hurdles

- `test-seam` The first ordering tests stayed green with `ls -t` swapped for `ls`, since the
  invented names sorted the same way by name as by age; names now sort against their ages → code
