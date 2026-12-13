# Phase 84: the command-line help fits on one screen, with topics and a search by word

Issue #369. `harbour --help` printed 104 lines of prose with no headings, and a mistyped argument
printed all of it on stderr. The help becomes data: a first page that fits one screen, six
topics of one entry a line in aligned columns, `harbour help all`, and a search by word.

## Verified facts

- **`USAGE`** in `src/main.rs` is the one help text: `--help`, `-h`, `help`, `edit --help` and
  `edit -h` print it on stdout and exit 0; every usage error prints it on stderr and exits 1.
  `tests/cli.rs` pins it in full.
- **The Homebrew formula's `test` block** asserts `usage: harbour` in the output of
  `harbour bogus 2>&1` with status 1 (`scripts/homebrew-formula.sh`).
- **`help::groups`** drops the `Keys::Footer` row (`C-/ ?`), since the help box's footer names
  it; every other action of `keymap::ACTIONS` has a row in `KEYS`.
- **`harbour config`** of a default config reports `editor`, `editor_dir`, `picker`,
  `picker_list`, `session_command`, `sidebar_width`, `accent`, `nerd_font`, `claude_icon`,
  `codex_icon`, `hints`, `check_updates`, `prefix`, `tidy_after`, three `colors.*` and twenty
  `keys.*`, each `name = value  (source)`; `sidebar` and `agent` show only as ignored lines.
- **`scripts/screenshots.sh`** shoots `docs/help.png` from `harbour --help` in tmux, as tall as
  its output, so the first page's styles show there.

## Decided

- `src/topics.rs` holds the help as data: `first_page`, `answer` (a topic, `all`, or the entries a
  word matches) and `USAGE`, the two lines a usage error prints. `USAGE` in `src/main.rs` goes.
- The `keys` topic is `help::every` of the default keymap (`groups` with the `C-/ ?` row kept),
  with notes added by entry name; a note naming no key row becomes its own entry. The `config`
  topic's entries carry the names `harbour config` reports; the `keys.*` rows come from
  `keymap::ACTIONS`.
- A topic is a heading, then its entries: a name, its columns, its notes. An entry without
  columns starts its notes on its own line; one with columns puts its notes on the lines below,
  at the notes column. Every line fits 80 columns.
- The search matches a word, case ignored, against an entry's name, columns and notes, and prints
  each match under its topic's heading. No match prints `no help mentions <word>` and the topics
  on stderr, exit 1.
- Headings bold and the keys topic's keys in cyan (the default accent) when stdout is a terminal
  and `NO_COLOR` is unset or empty; plain otherwise. Stderr is always plain.
- The help reads the default keymap and accent, never the config file, so a bad file never stops
  it, as before.

## States

| Case | What the user sees |
| --- | --- |
| `harbour --help`, `-h`, `help` | the first page on stdout, exit 0 |
| `harbour help <topic>` (any case) | that topic on stdout, exit 0 |
| `harbour help all` | every topic, a blank line between them, exit 0 |
| `harbour help <word>` with matches | each matching entry under its topic's heading, exit 0 |
| `harbour help <word>`, no match | `no help mentions <word>` and the topics on stderr, exit 1 |
| `harbour edit --help`, `edit -h` | the `editor` topic on stdout, exit 0 |
| an unknown argument, two words after `help`, no argument off a terminal | `usage: harbour [command]` and `harbour --help for more` on stderr, exit 1 |
| stdout a terminal, `NO_COLOR` unset or empty | bold headings, keys in cyan |
| stdout piped or a file, or `NO_COLOR` set | plain text |
| a CJK or control character in the word | the word echoed with control characters escaped; the search runs as for any word |
| the narrowest sidebar | does not apply: the help prints no sidebar |

## Tasks

1. Red first: `help::every` keeps the `C-/ ?` row (`tests/help.rs`).
2. Red first: `src/topics.rs`, the first page's exact text, every reported setting and every
   action has an entry, the search (a topic, a word, none), no line over 80 (`tests/topics.rs`).
3. Red first: `tests/cli.rs`, each form's stdout, stderr and exit code, plain when piped, the
   short usage on a usage error; `src/main.rs` prints them. The guides, the README usage,
   `docs/help.png`, the fragment.

## Outcome

- `harbour --help`, `-h` and `help` print a first page of 23 lines: the commands, the prefix
  line and six topics (`keys`, `config`, `sessions`, `editor`, `tmux`, `terminal`).
  `harbour help <topic>` prints one, `harbour help all` all six, `harbour help <word>` every
  entry that mentions it under its topic's heading, and a word nothing mentions says so with the
  topics on stderr, exit 1. `harbour edit --help` prints the `editor` topic.
- A usage error prints `usage: harbour [command]` and `harbour --help for more` on stderr, so
  the Homebrew formula's test still finds `usage: harbour`.
- The help is data in `src/topics.rs` (layout, search) and `src/topics/notes.rs` (the text):
  the 104-line `USAGE` of `src/main.rs` is gone, and every sentence it held moved into an
  entry. The `keys` topic is `help::every` (new: `groups` with the `C-/ ?` row) of the default
  keymap; the `config` topic's `keys.<action>` rows come from `keymap::ACTIONS`, and a test
  fails while `harbour config` reports a setting without an entry.
- Headings bold and the keys topic's keys in cyan while stdout is a terminal and `NO_COLOR` is
  unset or empty; piped, plain. `docs/help.png` is rerendered; the README usage gains
  `harbour help <word>`; the root `AGENTS.md` and `docs/AGENTS.md` say a feature's help is an
  entry in its topic, never a paragraph.
- Red runs: `tests/help.rs` (`every` missing, then the help row's index out of bounds; the
  unbound-key test, green on a stub, red once `every` kept an unbound help key); 21 of 25 in
  `tests/topics.rs` against an empty stub (the first page `left: ""`), the other 4 red once the
  code they cover was broken; 22 in `tests/cli.rs` against the old `USAGE` (an unknown argument
  `left: "harbour: Harbour: where shipping begins…"`, `right: "usage: harbour [command]\n…"`),
  the 5 green ones red once `src/main.rs` was broken; both end-to-end tests of `NO_COLOR` red
  once `styled` was broken each way.
- Review round 1: one should, fixed in one commit: `harbour help demo`, `help --demo` and
  `help --version` said nothing mentions them, since the search read only the topics. The search
  now reads the first page's command rows too, printed first under a `commands` heading, and a
  test fails while a command of the first page is not found by its own word (or, as `config`, is
  a topic). Red: `a_search_finds_a_command_of_the_first_page_under_a_commands_heading`
  (`found.starts_with("commands ")`) and the every-command test (`left: ["(no command)",
  "--demo", "config", "changelog", "help [word]", "--version"]`).
- Round 2 was clean.

## Hurdles

- `review-loop` Round 1 found the first page's commands unsearchable: the search read only the topics, and the command rows sat in no topic → code
- `tooling` `src/topics.rs` passed the 700-line cap of `tests/source_size.rs` once the help's text was in it, so the text moved to `src/topics/notes.rs` → code
