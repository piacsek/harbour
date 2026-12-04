# Phase 60: groundwork so harbour can run agents other than Claude Code

Harbour knows Claude Code in a dozen places: the default session command, `CLAUDE_CONFIG_DIR`
and `~/.claude`, the registry and projects folders, `<sessionId>.jsonl`, `--session-id`,
`--resume`, the arguments that pick a conversation, the usage command, the tasks and subagents
folders, and the name on the pane border (#272). Codex comes next (#273, #274, #275), so all of
it moves behind one `Agent` type, Claude Code its only value. Nothing on screen changes.

## Verified facts

- **Every test reaches Claude Code's knowledge through public functions that stay**:
  `registry::sessions_dir` and `projects_dir`, `Transcript::new`, `tabs::claude`, `App::new`.
  Their signatures stay, so no existing test changes.
- **One agent per run.** #273 picks the agent from `HARBOUR_AGENT` or the config's `agent`, so
  the app holds one `Agent`, not one per card.
- **Codex resumes with a subcommand** (`codex resume <id>`, #275), so resuming takes the whole
  command and returns the new one, rather than appending a fixed flag.
- **Codex has no flag to name a session** (#273), and no usage report, tasks or subagents (#271),
  so those are the questions a second agent answers differently.

## Decided

- `src/agent.rs` holds `Agent`, an enum with `ClaudeCode` alone. Each method matches on it, so a
  second value fails to compile until every question has its answer.
- Paths, file names and arguments are methods: `program`, `name`, `runs`, `home_variable`,
  `home`, `registry`, `transcripts`, `transcript_file`, `transcript_id`, `start_arguments`,
  `resume`, `chooses_a_conversation`.
- The features only Claude Code has return an `Option`, `None` when an agent lacks them:
  `usage` (the report's command), `tasks` (the folder) and `subagents` (the folder). The usage
  popup, the task count and the subagent count read nothing when it is `None`.
- The app holds the agent (`App.agent`) and asks it when it starts, resumes and opens the usage
  popup. A module with no agent to ask names `Agent::ClaudeCode` itself: the config's default
  command and `names_sessions`, `src/tui.rs`'s folders, `src/registry.rs`'s folder helpers,
  `src/tabs.rs`'s name, `src/demo.rs` (its stopped card and its setup script), and a new `Transcript`. #273 replaces those with the agent
  it reads from the config.
- Left as they are, since they are Claude Code's formats rather than where they live: the
  registry file's fields, the transcript's JSON lines, the `places` script that reads `cwd` from
  the transcripts, `claude_icon` and `ClaudeIcon` (Claude Code's glyph setting), and the help
  and `--help` texts.
- No setter for the agent yet: nothing would call it, and the dead code check refuses it.

## Outcome

### Sweep

Skipped at the owner's word on 2026-12-04.

### What shipped

- `Agent` in `src/agent.rs`; `tests/agent.rs` pins what it says for Claude Code. Its first run
  failed to compile (`could not find agent in harbour`), then passed once the module existed.
- Each method production code calls was broken once and an existing test went red: `program`
  (`tests/tabs.rs`), `runs` and `chooses_a_conversation` (`tests/config/naming.rs`), `registry`,
  `transcripts` and `home` (`tests/registry.rs`), `transcript_file`, `tasks` and `subagents`
  (`tests/transcript/`), `start_arguments`, `resume`, `usage`, `name` and `transcript_id`
  (`tests/app/`), `home_variable` (`tests/e2e/cards.rs`).
- The demo's setup script builds its transcript, tasks and subagents paths from `Agent` too, and
  `the_demos_working_session_runs_two_subagents` covers the subagents it writes. The demo now
  writes and harbour reads through the same `Agent`, so breaking a path breaks neither side;
  `tests/agent.rs` pins the paths themselves.
- Every existing test passes unchanged, resting on CI run 47280203840 (every job green on
  2e5c0e4, the branch merged with `main` after phase 58). No screenshot moves, since nothing
  drawn changed.
- `kind: internal` fragment.

## Hurdles

- `api-shape` the tests' public functions (`sessions_dir`, `Transcript::new`, `tabs::claude`)
  take no agent, so their modules name `Agent::ClaudeCode` until #273 threads the configured one
  through → none
