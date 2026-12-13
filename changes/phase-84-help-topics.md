kind: feat

- `harbour --help` fits on one screen: the commands, then six topics (`keys`, `config`,
  `sessions`, `editor`, `tmux`, `terminal`). `harbour help <topic>` prints one,
  `harbour help all` prints them all, and `harbour help <word>` prints every entry that
  mentions the word, so `harbour help tidy` finds `tidy_after`.
- The help's headings are bold and its keys in colour on a terminal, unless `NO_COLOR` is set;
  piped, it is plain text.
- A mistyped argument prints two lines, `usage: harbour [command]` and
  `harbour --help for more`, instead of the whole help.
- `harbour edit --help` prints the `editor` topic.
