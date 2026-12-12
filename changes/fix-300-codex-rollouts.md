kind: fix

- A Codex card no longer takes the conversation of a card removed from the same directory, or the one it left after `/new`.
- A Codex card follows a conversation resumed in it with `/resume` or `codex resume`, wherever its rollout is.
- A Codex card that resumed a conversation shows a turn started while its rollout could not be read, and keeps its own conversation meanwhile.
- Resuming a Codex card works when its session command sets a variable whose path ends in `codex`, or ends its options with `--`.
