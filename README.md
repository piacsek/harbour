# harbour

Harbour: where shipping begins.

![harbour: a sidebar of sessions beside a live pane](docs/details.png)

## Installation

```sh
brew install piacsek/tap/harbour
```

Or take a tarball from the [latest release](https://github.com/piacsek/harbour/releases/latest)
(macOS arm64 and x86_64, Linux x86_64; each has a `.sha256` and a build-provenance
attestation), or build the newest release from source with Rust 1.98+:

```sh
cargo install --git https://github.com/piacsek/harbour --branch stable --locked
```

Or with Nix (Linux, Apple silicon), from the `stable` branch, which follows the newest release:

```sh
nix --extra-experimental-features 'nix-command flakes' profile install github:piacsek/harbour/stable
```

## Usage

```sh
harbour             # on a terminal: a sidebar of Claude Code sessions beside a live pane
harbour --demo      # the same with made-up acme sessions: no claude needed
harbour --version   # or -V, or version
harbour --help      # or -h, or help
harbour help <word> # a topic, or every entry that mentions the word
harbour changelog   # what each release changed
harbour status      # blocked, working and idle counts for the tmux status line
harbour edit <file> # open the file in the editor of the session that holds it
harbour log         # the path of the newest log, kept unless HARBOUR_LOG is off
harbour config      # the settings file's path and where each setting comes from
```

| Key | Action |
|---|---|
| `n` | start: directory and agent |
| `x` | end, or forget if ended |
| `X` | end and forget |
| `C-/ 1‥9` | jump to card (9 = last) |
| `C-/ C-/` | previous session |
| `C-/ m` | every session as a tile |
| `j k` | select down / up |
| `gg G` | select first / last |
| `J K` | move card down / up |
| `⏎  C-l` | focus or resume |
| `C-l` | editor, from Claude Code |
| `C-h` | back to sidebar / Claude Code |
| `C-/ h l` | sidebar / pane |
| `C-/ z` | zoom to full screen / back |
| `C-/ \` | side by side (120+ cols) |
| `C-/ { }` | swap the halves |
| `C-/ - =` | sidebar narrower / wider |
| `C-/ s` | find a session by name |
| `C-/ r` | rename the card |
| `C-/ e` | next editor (one per dir) |
| `C-/ u` | Claude Code usage |
| `C-/ c` | changelog |
| `C-/ p` | send C-/ to the program |
| `C-/ q` | quit (asks if busy) |
| `C-/ ?` | this help |

`n` picks the directory with fzf, from the directory harbour was opened in and the ones
zoxide ranks; `HARBOUR_DIR_PICKER` names another picker. Without fzf, sessions start in the
directory harbour was opened in. Sessions end when harbour quits. Inside tmux with
vim-tmux-navigator, add `harbour` to the pattern of processes it passes `C-h`, `C-j`, `C-k`
and `C-l` to; `C-j` and `C-k` from the sidebar or Claude Code then move to the tmux pane below
or above harbour, while tmux binds them itself.

## Development

```sh
cargo install cargo-nextest --locked  # the test runner the gates use
scripts/gates.sh          # scrub check, fmt, clippy, tests
scripts/dev-install.sh    # the working tree as ~/.local/bin/harbour-dev
scripts/ship.sh "message" # fmt, scrub check, commit, push, draft PR (--full: gates, dev-install first)
```

Guidelines live in `AGENTS.md`. CI's flaky and slow tests are tracked in
[Codecov Test Analytics](https://app.codecov.io/gh/piacsek/harbour/tests).

## Test health

[Test suite health report](https://piacsek.github.io/harbour/test-speed.svg)
