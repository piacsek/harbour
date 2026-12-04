kind: feat

- With Claude Code and Codex both installed, `n` opens a small `new session` window: the
  directory (with its branch and whether it has changes) and the agent, both filled in, so Enter
  starts the session; `l` picks another directory, `h` and `l` switch the agent.
- The `agent` setting and `HARBOUR_AGENT` are gone: the window picks the agent, starting on the
  last one used, and an `agent` line left in the file is ignored, as `harbour config` says. `session_command` applies to
  the agent it runs, through a wrapper such as `npx codex` too, and one naming neither to
  Claude Code.
