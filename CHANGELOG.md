# Changelog

## v0.77.0 (2026-12-23)
- When the session you are in ends, Claude Code or Codex, the keys go back to the sidebar with its card selected, so harbour no longer looks frozen. An editor you are typing in keeps the keys.
- `C-l` in the sidebar on an ended session goes back to its open editor, or opens one when there is nothing to resume. The prefix then `e` opens it on any session that ended while harbour ran.

## v0.76.0 (2026-12-18)
- harbour now keeps its log by default, so `harbour log` has the run that just went wrong; `HARBOUR_LOG=off` (or `0`) turns it off, and `harbour config` shows whether it is on.

## v0.75.6 (2026-12-18)
- A Codex card keeps its working dot while a command Codex approved by itself runs, instead of turning red after 5 seconds.

## v0.75.5 (2026-12-18)
- A Codex card no longer flashes red for a moment when a permission request arrives while harbour refreshes.

## v0.75.4 (2026-12-18)
- A Codex card turns red for a permission prompt only 5 seconds after Codex asks, so approvals
  Codex grants by itself within 5 seconds no longer flash it.

## v0.75.3 (2026-12-14)
- The new session window no longer shows the directory's branch and whether it is clean.

## v0.75.2 (2026-12-14)
- The sidebar uses the Codex pane’s working indicator when it cannot match a resumed conversation.

## v0.75.1 (2026-12-14)
- The sidebar shows the working dot when the Codex terminal reports its source as `vscode` before the first hook runs.

## v0.75.0 (2026-12-13)
- A sidebar card that is working or idle shows the last prompt you gave its session, dimmed, under its title, unless the card is selected.

## v0.74.0 (2026-12-13)
- `harbour --help` fits on one screen: the commands, then six topics (`keys`, `config`,
  `sessions`, `editor`, `tmux`, `terminal`). `harbour help <topic>` prints one,
  `harbour help all` prints them all, and `harbour help <word>` prints every entry that
  mentions the word, so `harbour help tidy` finds `tidy_after`.
- The help's headings are bold and its keys in colour on a terminal, unless `NO_COLOR` is set;
  piped, it is plain text.
- A mistyped argument prints two lines, `usage: harbour [command]` and
  `harbour --help for more`, instead of the whole help.
- `harbour edit --help` prints the `editor` topic.

## v0.73.0 (2026-12-13)
- The compact sidebar is now the only sidebar: each session takes only the rows its state needs, with nothing to set. A `sidebar` line left in the config file is ignored, and `harbour config` says so.

## v0.72.0 (2026-12-13)
- Each card in the sidebar shows, dimmed at its left, the digit that jumps to it after the prefix.

## v0.71.0 (2026-12-13)
- Each repository heading in the sidebar ends with how many of its sessions are working,
  waiting on you, idle or unknown, the same dots as the sidebar's title.

## v0.70.0 (2026-12-13)
- `sidebar = "compact"` in the config file gives each session in the sidebar only the rows its state needs: one row while idle or ended, two while working, three while it waits on you, with what it waits for in colour.

## v0.69.0 (2026-12-13)
- Every repository in the sidebar gets its own heading, even with a single session, so a lone card no longer reads as part of the group above it; a card's third line shows only its branch and pull request.

## v0.68.1 (2026-12-13)
- v0.68.1: internal changes only.

## v0.68.0 (2026-12-13)
- The new session window labels its directory and agent rows, marks the row your keys act on with a bar and dims the other, shows the chosen agent with a filled radio mark, and, with Nerd Fonts on, has a new glyph in its title.

## v0.67.4 (2026-12-13)
- v0.67.4: internal changes only.

## v0.67.3 (2026-12-13)
- A Codex card follows a conversation resumed inside it, with `/resume` or `codex resume --last`, from the end of that conversation's first turn or its first tool call.

## v0.67.2 (2026-12-13)
- Ctrl+Esc and other modified keys reach Claude Code and Codex in sessions in the form they ask for.

## v0.67.1 (2026-12-13)
- v0.67.1: internal changes only.

## v0.67.0 (2026-12-12)
- Mission Control tiles under 30 columns or 6 rows show three lines in place of the session's
  cramped screen: its title, its state with the time in it, and its last tool call (the tool's
  name, then the command it ran or the file it touched), for Claude Code and Codex alike.

## v0.66.6 (2026-12-12)
- When harbour itself crashes, the log (`HARBOUR_LOG`) ends with a `panic` line and keeps every line written before it.
- When harbour stops on an unexpected terminal error, the log names the error's kind (`error kind=BrokenPipe`), never what was typed.
- With the log off, harbour no longer does the log's bookkeeping on every key, paste, mouse event and frame.

## v0.66.5 (2026-12-12)
- Esc pressed twice quickly reaches a session as two Escs.
- An Esc at the end of a long burst of input, such as a mouse drag, is no longer held and merged
  with the next key as Alt.
- In the sidebar, a key held with Alt or Ctrl no longer runs the action of the key alone:
  Alt+Shift+X no longer asks to end a session, Ctrl+N no longer starts one and Alt+J or Alt+K no
  longer move a card.
- A `[keys]` setting that puts `new`, `end` or `close` on `j`, `k`, `J` or `K` is refused naming
  what that key does, such as `"J" moves the card down`.

## v0.66.4 (2026-12-12)
- Removing a card with `x` no longer swaps two of the cards left after harbour restarts.
- Side by side with the halves swapped, Enter in the sidebar comes back to the editor you left
  with C-h, not to Claude Code.
- With no session, the empty pane names the key `new` is bound to, and says only "No session
  yet." while `new` is unbound.
- Zooming a finished session in Mission Control shows its last lines and exit message.

## v0.66.3 (2026-12-12)
- A Codex card no longer takes the conversation of a card removed from the same directory, or the one it left after `/new`.
- A Codex card that resumed a conversation shows a turn started while its rollout could not be read, and keeps its own conversation meanwhile.
- Resuming a Codex card works when its session command sets a variable whose path ends in `codex`, or ends its options with `--`.

## v0.66.2 (2026-12-12)
- v0.66.2: internal changes only.

## v0.66.1 (2026-12-12)
- v0.66.1: internal changes only.

## v0.66.0 (2026-12-12)
- `gg` and `G` in the sidebar select the first and the last card.

## v0.65.2 (2026-12-11)
- The new session window no longer lists recent directories: it shows the directory, its checkout and the agents again, and `j` goes straight from the directory to the agents.

## v0.65.1 (2026-12-11)
- A session card stops counting a subagent once it returns its result, so the count drops to zero
  after a `/code-review`.

## v0.65.0 (2026-12-09)
- The new session window lists up to 3 directories you recently started sessions in; move to one with `j` and press Enter to start there.

## v0.64.0 (2026-12-09)
- The help search and Mission Control's filter edit like the rename box: move the cursor by
  character or word, type or delete anywhere, and C-w, C-u and C-k work, with the cursor shown
  where it is.

## v0.63.4 (2026-12-09)
- The new session window marks the row you are on with a clear `❯`, on the agent row too.

## v0.63.3 (2026-12-09)
- With the prefix set to a Ctrl key the rename box also edits with (such as `C-u`), pressing it while renaming no longer changes the title.

## v0.63.2 (2026-12-09)
- The rename box edits like a shell prompt: move with the arrows, Home, End, `C-a`, `C-e` and by word, delete with Delete, `M-Backspace`, `C-w`, `C-u` and `C-k`, and type or paste anywhere in the title.

## v0.63.1 (2026-12-08)
- Harbour uses a newer version of its JSON library, which fixes one of three reported flaws; the other two wait for its next version.

## v0.63.0 (2026-12-04)
- With Claude Code and Codex both installed, `n` opens a small `new session` window: the
  directory (with its branch and whether it has changes) and the agent, both filled in, so Enter
  starts the session; `l` picks another directory, `h` and `l` switch the agent.
- The `agent` setting and `HARBOUR_AGENT` are gone: the window picks the agent, starting on the
  last one used, and an `agent` line left in the file is ignored, as `harbour config` says. `session_command` applies to
  the agent it runs, through a wrapper such as `npx codex` too, and one naming neither to
  Claude Code.

## v0.62.0 (2026-12-04)
- A Codex card shows the waiting dot and `permission prompt` while Codex waits for an approval,
  through a hook harbour adds to Codex's `config.toml` each time it starts or resumes a Codex
  session; Codex asks you to trust the hook first.

## v0.61.1 (2026-12-04)
- Harbour opens again when `session_command` runs Codex and no agent is set: it takes Codex as the agent.

## v0.61.0 (2026-12-04)
- When a newer harbour release is out, the sidebar shows its version with an arrow (`v0.42.0 ↑`), the zoomed top row an arrow, and the help screen how to upgrade. Harbour asks GitHub at most once a day; `check_updates = false` turns it off.

## v0.60.0 (2026-12-04)
- Typing in the help screen narrows it to the actions whose description or key matches; Esc clears the search.

## v0.59.0 (2026-12-04)
- Mission Control finds a session in a busy grid: `w` shows only the sessions waiting on you, `/` filters by title or repository, and `[` and `]` turn pages of nine tiles.

## v0.58.1 (2026-12-04)
- Mission Control tiles of Claude Code sessions end on the agent's work, above Claude Code's input box.

## v0.58.0 (2026-12-04)
- Codex sessions come back as stopped cards after harbour restarts, and Enter resumes one with
  `codex resume <id>` in its directory.

## v0.57.0 (2026-12-04)
- In Mission Control, `z` or Enter zooms a tile and every key goes to that session; `C-/ h` and `C-/ l` flip to the previous or next one, `C-/ z` goes back to the grid.

## v0.56.0 (2026-12-04)
- `HARBOUR_AGENT=codex`, or `agent = "codex"` in the config file, makes `n` start Codex: its card
  shows the session's title, directory, branch and whether it is working, and the pane border
  names `codex` (with `codex_icon` choosing its Nerd Font glyph).

## v0.55.0 (2026-12-04)
- Mission Control puts the sessions waiting on you first, the longest waiting first; `s` switches to the sidebar's order and back.

## v0.54.0 (2026-12-04)
- A Mission Control tile shows its state at a glance: a heavy border in the waiting colour with `waiting on you` for a session that waits, a dimmed tile with `idle <time>`, `exited` or `stopped` for one that does not run, and the title bar shows the counts.

## v0.53.0 (2026-12-04)
- A Mission Control tile's top border shows its session's repository, branch and time after the title, as the zoomed top row does.

## v0.52.0 (2026-12-04)
- `C-/ m` shows Mission Control: every session as a live tile on one screen, up to 9, moved
  through with `hjkl` or the arrows, `1`-`9` to select, Enter to open, Esc to go back.

## v0.51.0 (2026-12-04)
- The sidebar shows the most-used keys for whatever has focus on its last row; `hints = false` in the config file hides them.

## v0.50.1 (2026-12-04)
- v0.50.1: internal changes only.

## v0.50.0 (2026-12-04)
- The help (`C-/ ?`) is a centred box with one key per row, grouped by what the keys do, the
  keys after the prefix in the accent colour and the status dots on one line in their colours.

## v0.49.0 (2026-12-04)
- The sidebar names harbour on its top border and shows the running version on its bottom border (`dev` for a build from a working tree).

## v0.48.0 (2026-12-02)
- `n` lists, after the directory harbour was opened in, zoxide's list when zoxide is
  installed, then the directories Claude Code ran in, newest transcript first, then the
  subdirectories, each once.
- `picker_list` in the config file names a command whose lines `n` lists in their place.
- In fzf, ctrl-o opens the typed text as a path, and the picker's header says so: `~/` is the
  home directory, a relative path starts where harbour was opened.

## v0.47.0 (2026-11-27)
- With `editor_dir = "mirror"`, the editor opens the folder the session started in, in
  whichever checkout Claude Code is in now: after Claude Code moves into a git worktree, C-l
  opens the same subfolder there.

## v0.46.0 (2026-11-27)
- The session finder colours each session's dot by its state, as the sidebar does.

## v0.45.1 (2026-11-27)
- Sessions can run their program over plain pipes as well as a terminal; harbour itself still
  always uses a terminal, and most of the in-process tests now use pipes.

## v0.45.0 (2026-11-27)
- Pressing the prefix twice (`C-/ C-/`) switches to the session selected before the current one,
  and pressing it twice again switches back, so it toggles between the last two sessions.
- The prefix then `p` sends the prefix key to the program in the focused pane, as pressing the
  prefix twice did before; `send_prefix` in `[keys]` moves it to another key.

## v0.44.3 (2026-11-27)
- Claude Code sessions and the editor no longer flicker a half-drawn screen while they repaint.

## v0.44.2 (2026-11-27)
- Ctrl+z in a session no longer sends Claude Code or Neovim to the background.

## v0.44.1 (2026-11-26)
- A card's task count stays right when Claude Code clears a finished task list: tasks deleted before the clearing no longer count, several tasks finished just before it still show all done in green, and a broken task file no longer freezes the count.

## v0.44.0 (2026-11-26)
- Each sidebar card has a fourth line for agent activity: the subagents still running, then how many of the session's tasks are done (`tasks 3/7`), green once all are done. Line 3 keeps the repository, branch and pull request.
- With `nerd_font` on, the subagents show a family tree glyph, and the tasks a clipboard glyph that gains a check mark once all are done.

## v0.43.0 (2026-11-26)
- The zoomed top row and the side-by-side border show the repository and branch in their sidebar colours (`[colors]`), with their glyphs when `nerd_font` is on, and the time dimmed.

## v0.42.0 (2026-11-26)
- `editor_dir = "exact"` in the config file opens the editor in the folder a session started in,
  not at its repository root, even after Claude Code moves elsewhere; `harbour edit` and the
  folder tmux follows use that folder too.

## v0.41.1 (2026-11-25)
- A zoomed pane's top row shows its names and headline in the accent colour, as a focused border's title does.

## v0.41.0 (2026-11-25)
- After the prefix, Ctrl may stay held for the next key: `C-/ C-s` opens the session finder as
  `C-/ s` does. A digit with Ctrl held jumps as the digit does where the terminal reports
  extended keys.

## v0.40.0 (2026-11-25)
- A card whose session has not run for 6 hours leaves the sidebar by itself, as `x` would
  remove it: an exited card counted from its exit, a stopped one from its conversation's last
  change. `tidy_after` in the config file, or `HARBOUR_TIDY_AFTER`, sets the hours (`"12h"`) or
  turns it `"off"`, and `claude --resume` still finds the conversation.

## v0.39.0 (2026-11-25)
- Sessions on the same repository sit together in the sidebar under its name, and their cards
  drop the repository from their third line. `J` and `K` move a card within its group; on a
  group's first card they move the whole group.

## v0.38.0 (2026-11-25)
- The prefix then `r` renames the selected card: type a title of your own in a popup,
  Enter saves it, Esc cancels, and an empty title brings back Claude
  Code's. The title shows on the card, the zoomed headline, the side-by-side border and the
  session finder, survives a restart, and moves to another key under `[keys]` as `rename`.

## v0.37.0 (2026-11-25)
- `prefix = "C-;"` (or `HARBOUR_PREFIX='C-;'`) makes Ctrl+semicolon harbour's prefix, in a terminal that reports extended keys; `harbour --help` says what tmux needs for it.

## v0.36.0 (2026-11-25)
- Ctrl+C in the sidebar quits harbour as `C-/ q` does: it asks `Quit? y/n` while a session runs, and Ctrl+C again answers yes when nothing is unsaved in an editor.

## v0.35.0 (2026-11-24)
- `J` and `K` in the sidebar move the selected card down or up, and the new order comes back after a restart.

## v0.34.2 (2026-11-24)
- Removing an ended card while its pane has focus gives the keys back to the sidebar, so the
  next keys no longer reach another session.

## v0.34.1 (2026-11-24)
- Quitting harbour or ending a session no longer waits the full grace when its programs close as soon as they are hung up.

## v0.34.0 (2026-11-24)
- `X` ends a running session and removes its card in one go; `x` is unchanged.
- A key bound in one case no longer also takes the other case when that case has its own binding.

## v0.33.5 (2026-11-24)
- Session cards no longer end with the Neovim icon when the session has an editor open; the pane border still shows it.

## v0.33.4 (2026-11-24)
- v0.33.4: internal changes only.

## v0.33.3 (2026-11-23)
- The focused and unfocused border types are named once in `src/app/mod.rs`, so the tests derive
  them instead of naming the glyphs.

## v0.33.2 (2026-11-23)
- Under tmux 3.7, Ctrl+J and Ctrl+K each stay in harbour when tmux does not bind that key, instead
  of jumping to another tmux pane: the key reaches Claude Code, or moves between cards in the sidebar.

## v0.33.1 (2026-11-23)
- The Nix flake's source leaves out the agent guides under `src/`, so editing one does not change
  the build.

## v0.33.0 (2026-11-23)
- A card's third line is coloured by kind: the repository blue, the branch magenta, the pull
  request cyan, the subagents and the dots between facts dimmed. With `nerd_font` on, each glyph
  takes its fact's colour.
- A card's age is dimmed, `exited` is dimmed after a clean exit and red after a failed one, and a
  card that ended is dimmed unless it is selected.
- The dot of a session in an unknown state is drawn in the terminal's default colour.
- A `[colors]` table in `config.toml` sets the repository, branch and pull request colours
  (`repository`, `branch` and `pull_request`, each a colour name or `#rrggbb`); `harbour config`
  prints each with where it comes from.

## v0.32.0 (2026-11-23)
- Harbour's actions now sit behind one prefix key, `C-/`: press it, then `z` to zoom, `\` for
  side by side, `{` and `}` to swap the halves, `s` to find a session, `e` for the next editor,
  `h` and `l` to focus the sidebar or the pane, `-` and `=` for the sidebar's width, `u` for
  the usage, `c` for the changelog, `?` for the help, `q` to quit, or a digit to jump to a
  card. They work from the sidebar and from every pane, with or without tmux's extended keys.
  `C-/` twice sends `C-/` to the program.
- While the prefix waits for its key, `C-/` shows on the pane's border, and the sidebar's
  bottom border shows `C-/ ? help`.
- `M-z`, `M-\`, `M-{`, `M-}`, `M-s`, `M--`, `M-=`, `C-1` to `C-9`, and `e`, `u`, `c`, `?` and
  `q` in the sidebar are gone: those keys now reach the program you are in. The sidebar keeps
  `j`, `k`, Enter, `C-h`, `C-l`, `n` and `x`.
- The `prefix` setting picks another prefix key (`C-]` or `C-Space`, for one), and a `[keys]`
  table moves an action to another key or turns it off with `"none"`; `harbour config` shows
  both and the help lists the keys in force.

## v0.31.0 (2026-11-22)
- Alt-z zooms without a border: the session's headline and the counts sit on one plain top row,
  and the session fills every row below it, edge to edge. Side by side keeps its borders.

## v0.30.1 (2026-11-22)
- adds a space after clawd's icon

## v0.30.0 (2026-11-22)
- `claude_icon = "clawd"` in the config file draws U+100000 before `claude` in the pane border
  and the side-by-side borders while `nerd_font` is on, for a font of your own mapped to that
  code point; `"sparkle"` stays the default. `harbour --help` shows how to map it in Ghostty.

## v0.29.0 (2026-11-22)
- With vim-tmux-navigator, C-j and C-k from the sidebar or Claude Code move to the tmux pane
  below or above harbour, when there is one; add harbour to the processes it sends C-h, C-j, C-k
  and C-l to. Without a tmux binding for them, they act as before.

## v0.28.0 (2026-11-22)
- While the usage report of `u` loads, the popup shows a moving bar and `reading usage…`
  instead of the report's text, so the text no longer flashes before the bars.
- `t` while the report loads shows its text as it arrives, and `t` again the animation.

## v0.27.1 (2026-11-22)
- The cursor no longer flickers over Neovim or Claude Code's pane.

## v0.27.0 (2026-11-21)
- `c` in the sidebar shows what changed in each release, newest first, over the whole screen, as
  `?` shows the help. `j` and `k`, the arrows or the mouse wheel scroll a line, Ctrl-d and
  Ctrl-u half a page, PageDown and PageUp a whole page, and any other key closes it. A build without releases says it has no release notes.

## v0.26.0 (2026-11-21)
- The usage popup of `u` draws Claude Code's report as bars: one per limit, coloured green,
  yellow or red by how full it is, and one per share of each breakdown. `t` shows the report as
  printed and back; a report harbour cannot read shows as printed, as before.

## v0.25.0 (2026-11-21)
- Side by side, Alt-} puts Claude Code in the right half and its editor in the left one, and
  Alt-{ puts them back. C-h and C-l still move left and right, clicks and borders follow each
  program to its half, and a jump keeps the order. Like Alt-\, it needs the extended keys and
  never comes from the editor half.

## v0.24.2 (2026-11-21)
- When harbour is ended by `kill`, an interrupt sent from outside, or its terminal or tmux pane
  closing, it now ends its sessions and cleans up as a quit does, and gives the terminal back
  with the mouse, bracketed paste and extended keys turned off, so Ctrl+C and Ctrl+D work again
  in the shell after it. It then ends by that same signal, so a shell or a script sees it was
  killed or interrupted. A second `kill` or interrupt ends a harbour that is stuck at once.
  Any other signal, SIGKILL included, still leaves the terminal needing `reset`.

## v0.24.1 (2026-11-21)
- `harbour --help` says that under tmux a terminal tmux does not know, such as Ghostty, also needs `extkeys` in `terminal-features` for Ctrl-1 to Ctrl-9 and Shift-Enter.

## v0.24.0 (2026-11-21)
- Alt-s lists every session in fzf, running, ended and stopped alike, by title, repository and
  branch, with each one's time, or `exited` or `stopped` in its place; typing filters the list,
  Enter jumps to the one picked as Ctrl-1 to Ctrl-9 do (a stopped one resumes), and Esc closes
  it and changes nothing. With a picker other than fzf it
  says the finder needs fzf.
- Alt-s works only where the terminal sends it as an extended key (under tmux, `extended-keys
  on`), and never from the editor. Under tmux, Esc then `s` typed fast in Claude Code arrives as
  Alt-s and opens the list.
- The help view says `C-l/Enter  focus or resume; C-l in Claude Code: editor`, so the whole
  help still fits 20 rows beside the narrowest sidebar.
- Alt-\ hides the sidebar and shows the selected session's Claude Code on the left and its
  editor on the right, each in half the terminal; Alt-\ again brings the sidebar back. It needs
  a terminal at least 120 columns wide and one that sends Alt-\ as an extended key (under tmux,
  `extended-keys` on), and never acts from the editor half: C-h there first.
- Side by side, C-l and C-h move the focus between the halves, a click focuses the half it
  lands in, and only the focused half shows a cursor. Below 120 columns the focused half fills
  the screen until the terminal is wide enough again.

## v0.23.0 (2026-11-21)
- Alt-minus makes the sidebar 2 columns narrower and Alt-equals 2 columns wider, from the
  sidebar or the Claude Code pane, between 15 columns and half the terminal, until harbour
  quits. A held key repeats, and Shift held as well changes nothing.
- They work only where the terminal sends them as extended keys (under tmux, `extended-keys on`),
  and never from the editor. Under tmux, Esc then `-` or `=` typed fast in Claude Code arrives
  as the Alt key and changes the width.
- A session that has ended keeps its last screen whole when the sidebar, the terminal or a zoom
  changes the pane's width; it was cut at the right edge for good.

## v0.22.0 (2026-11-21)
- `u` in the sidebar shows Claude Code's usage and limits in a popup; Esc or `q` closes it.

## v0.21.0 (2026-11-21)
- Alt-z zooms the selected session to the whole screen, and back. The sidebar hides and the
  pane's top border shows the session's dot, title, repository and branch, and time, then the
  names, with the counts at the right. C-h from Claude Code ends the zoom, and C-1 to C-9 jump
  to another session still zoomed.
- Alt-z zooms only where the terminal sends it as an extended key (under tmux,
  `extended-keys on`), and never from an editor: C-h first. Under tmux, Esc then z typed fast in Claude Code
  arrives as Alt-z and zooms.
- The help says `q` quits "after a yes while anything runs", a shorter line that leaves room for
  the new key.

## v0.20.0 (2026-11-21)
- With `nerd_font = true`, a card's third line puts an icon before its repository, its branch,
  its pull request and its count of running subagents, in place of the dots and the word
  "subagents", and ends with a Neovim icon while the session has Neovim open. A narrow sidebar
  drops the facts from the end as before, and an icon never shows without some of its text.

## v0.19.0 (2026-11-21)
- Ctrl-1 to Ctrl-8 select the session card at that position and focus its pane, Ctrl-9 the
  last card, from the sidebar or from inside a pane; a stopped card resumes as Enter does.
  Under tmux they need `extended-keys on`; without it the keys reach the session as before.

## v0.18.0 (2026-11-21)
- `nerd_font = true` in the config file puts an icon before `claude` and before `nvim` in the
  pane's border. It needs a terminal font with Nerd Font glyphs, so it is off by default, and an
  editor other than Neovim gets no icon. `harbour config` shows the setting and where it comes
  from, and a value other than `true` or `false` is refused like any other bad setting.

## v0.17.0 (2026-11-21)
- Harbour reads its settings from `$XDG_CONFIG_HOME/harbour/config.toml`, else
  `~/.config/harbour/config.toml`, at start: `editor`, `picker` and `session_command` (each a
  program with its arguments), `sidebar_width` and `accent`. A `HARBOUR_` variable still wins
  over the file; without a file nothing changes.
- `sidebar_width` sets the sidebar's columns, borders included, with the pane keeping at least
  half, and `accent` colours the focused border and the selected card's bar (cyan by default).
- `harbour config` prints the file's path and every setting with where it comes from: the file,
  a variable or the default. A bad file is named with its line and key in one line, here and at
  start.
- A `picker` or `session_command` from the file whose program is named `fzf` or `claude` runs
  as the default does (fzf over the list, claude with its session id), with the arguments given;
  a configured picker that cannot start says so instead of being skipped. A `claude` whose own
  arguments already pick a conversation (`--continue`, `--resume`, `--session-id`) runs as given.

## v0.16.1 (2026-11-21)
- An editor or the directory picker that asks for extended keys, as Neovim does, now gets each
  key in the form it asked for, so Ctrl+Esc, Ctrl+Tab, Ctrl+Enter, Shift+Enter, Ctrl with a
  digit or punctuation, Ctrl+Shift with a letter, and F13 and above reach it as themselves.
  Ctrl+I, Ctrl+M and Ctrl+[ reach it apart from Tab, Enter and Esc when the terminal tells them
  apart (under tmux, with `extended-keys on`).
- Claude Code gets the same keys as before, whatever it asks for.
- With extended keys on in tmux, Ctrl+M in the sidebar acts as Enter, and Ctrl+Shift+H and
  Ctrl+Shift+L act as Ctrl+H and Ctrl+L where harbour uses those keys.

## v0.16.0 (2026-11-21)
- While the sidebar has focus, the pane shows no cursor, for Claude Code and for the editor; it
  comes back at the same place, with its shape, as soon as the pane has focus again.

## v0.15.0 (2026-11-21)
- The cursor in a pane takes the shape its program asks for: a thin bar in Neovim's insert mode,
  an underline in its replace mode, a block in normal mode. It is the terminal's own cursor,
  so it blinks and is coloured as the terminal draws it, and harbour gives the terminal back
  its default shape when it quits.

## v0.14.0 (2026-11-21)
- The help view (`?`) shows only the keys and what the dots mean, with a line saying
  `harbour --help` has the rest, so new keys have room.
- `harbour --help` carries the notes the help view used to show: the directory picker and the
  editor settings, the C-h rule in Neovim, C-Backspace, vim-tmux-navigator and the newline
  under tmux.

## v0.13.2 (2026-11-21)
- Under tmux with `extended-keys on`, Shift+Enter and Ctrl+Enter in a session start a new line
  instead of sending the message, whichever `extended-keys-format` tmux uses.

## v0.13.1 (2026-11-21)
- Inside tmux, the editor harbour opens beside a session keeps harbour's `TMUX` and
  `TMUX_PANE`, so a tmux command it runs acts on harbour's pane: a test runner that drives
  tmux opens its split beside harbour instead of failing with "not inside tmux session".
  Claude Code sessions and the directory picker still start outside tmux.

## v0.13.0 (2026-11-21)
- The selected card no longer shows its last prompt while its session works or idles, so the sidebar stays still; what a blocked, exited or stopped card says still shows on it.
- A working card that is not selected shows its last prompt, dimmed, as an idle one does, instead of its last tool call.

## v0.12.1 (2026-11-21)
- v0.12.1: internal changes only.

## v0.12.0 (2026-11-21)
- The sidebar title leaves out the session counts that are zero, as `harbour status` already
  does: `sessions ● 1 ○ 2` instead of `sessions ● 1 ◉ 0 ○ 2 · 0`, and `sessions` alone with
  none.

## v0.11.0 (2026-11-21)
- With `HARBOUR_LOG` set to anything but empty, harbour keeps a private log of what it saw and
  decided: its start and quit, the keys it acted on, where input went (by byte count only),
  focus and selection, what it refused, each session and editor starting and exiting, every
  `harbour edit` request and Neovim call, frames of 100 ms or more, and the screen errors it
  recovered from. It never records what was typed, pasted or printed, or a session's title.
  One file a run under harbour's state folder, removed after 7 days.
- `harbour log` prints the path of the newest log, so `tail -f "$(harbour log)"` follows it.

## v0.10.0 (2026-11-20)
- `harbour edit <file>` opens a file in the editor of the harbour session whose repository or
  worktree holds it, from a script or another terminal: harbour selects that session and shows
  its editor with the file open and the keys in it. When several hold the file, the one whose
  repository or worktree lies deepest wins, then the selected one, then the one used last. The editor must be Neovim; one is started with the file
  when the session has none open. Anything else prints why: it exits 3 when no harbour runs or
  answers, no session holds the file, or a Neovim harbour started did not answer in time or exited, so a script can open it itself, and 2 when harbour or
  Neovim refused it (Neovim waiting for a key, for one) or a harbour went silent once it had the
  file, since it may still open it.

## v0.9.0 (2026-11-20)
- Sessions come back after harbour closes: each conversation harbour started is remembered,
  and the next harbour shows it as a stopped card at its place in the sidebar. Enter or
  `Ctrl-l` resumes it in its directory; `x` forgets it.

## v0.8.0 (2026-11-20)
- Harbour works in the directory of the selected session: the root of its repository or
  worktree, or the directory itself outside one. A tmux shortcut that opens a split, a window
  or a popup at `#{pane_current_path}` now opens where the selected session works, and follows
  when another session is selected or Claude Code moves into a worktree. With no session, or
  when that directory is gone, it is where harbour was opened.
  It follows when harbour is typed at a shell prompt, or when a tmux pane command or a
  wrapper script ends with `exec harbour`.

## v0.7.0 (2026-11-20)
- Each session has an editor beside its Claude Code pane: `Ctrl-l` from Claude Code opens Neovim at the root of the repository or worktree Claude Code is in, and the pane shows one or the other. The pane's top border names both and marks the one shown, with the editor's directory.
- `Ctrl-h` from Neovim's leftmost window in normal mode goes back to Claude Code; anywhere else in Neovim it stays there. From the sidebar, `Ctrl-l` and Enter go to what the pane last showed.
- When Claude Code moves to another worktree, `Ctrl-l` opens a second editor there and the first keeps running, hidden, with its buffers; moving back shows it again, and `e` in the sidebar shows each of a session's editors in turn. Quitting the editor returns to Claude Code.
- `HARBOUR_EDITOR` names another editor. `x` and `q` end a session's editors with it, and their questions say when a Neovim has unsaved changes.

## v0.6.0 (2026-11-20)
- Each session in the sidebar is a card of three lines: its title and how long it has been in
  its state; what it is doing, what it waits for, its last prompt or how it exited; and its
  repository, branch, pull request and running subagents. The cards scroll to keep the
  selected one in view.

## v0.5.1 (2026-11-20)
- The Nix flake builds with a toolchain that leaves out clippy and rustfmt, which the build never runs.

## v0.5.0 (2026-11-20)
- `harbour status` prints how many sessions of every running harbour are blocked, working, idle
  or unknown, as tmux status-line text: put `#(harbour status)` in your tmux `status-right`, for
  example `set -g status-right '#(harbour status) %H:%M'`, and raise `status-right-length` if
  the counts are cut off. It prints nothing when no harbour runs a session.

## v0.4.0 (2026-11-20)
- `n` opens a directory picker before it starts a session: fzf, fed with the directory harbour was opened from (first and selected) and the directories zoxide ranks. Enter starts the session there, typing finds another one, Esc starts nothing. Each session is named after its own directory.
- Once the picker confirms a directory, the new session's pane takes the focus, so you can type to it at once.
- `HARBOUR_DIR_PICKER` names another picker: a program that draws on the terminal and prints one directory. Without fzf and without `HARBOUR_DIR_PICKER`, `n` starts the session where harbour was opened, as before.

## v0.3.0 (2026-11-20)
- Each session's dot in the sidebar follows Claude Code's own status: a yellow `●` while it works, a red `◉` with what it waits for while it is blocked on you, a dim `○` while it is idle or once it has exited, and a dark grey `·` when its status cannot be read.
- The sidebar title counts the sessions by dot: `sessions ● 1 ◉ 1 ○ 2 · 1`.
- `?` explains the dots.
- `harbour --demo` shows a made-up session in each state.

## v0.2.0 (2026-11-20)
- The selected session has a cyan bar on its left edge in place of the `›` marker, and the side that has the keys (the sidebar or the pane) has a cyan border.

## v0.1.0 (2026-11-20)
- `harbour` with no argument, on a terminal, opens a sidebar of Claude Code sessions beside a live pane.
- `n` starts a session in the current directory, `j` and `k` select one, `Ctrl-l` or Enter focuses its pane and `Ctrl-h` comes back.
- Keys, pastes and the mouse reach the focused session, and the sidebar shows when a session has exited and with what code.
- `x` ends a session or removes one that has exited, `?` shows the keys, and `q` asks first while a session runs.
- `harbour --demo` shows the same with made-up sessions, no `claude` needed.

## v0.0.1 (2026-11-19)
- harbour installs from Homebrew, a release tarball or Nix, and answers `--version`, `--help` and `changelog`.
