kind: fix

- When harbour itself crashes, the log (`HARBOUR_LOG`) ends with a `panic` line and keeps every line written before it.
- When harbour stops on an unexpected terminal error, the log names the error's kind (`error kind=BrokenPipe`), never what was typed.
- With the log off, harbour no longer does the log's bookkeeping on every key, paste, mouse event and frame.
