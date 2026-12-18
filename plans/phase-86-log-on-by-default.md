# Phase 86: harbour keeps a log by default

Issue #392. The log was off unless `HARBOUR_LOG` was set before harbour started, so after a
problem `harbour log` had nothing to show. This phase turns it on by default.

## Decided

- The log is on unless `HARBOUR_LOG` is `0` or `off`, in any case. Unset, empty or any other
  value keeps it on, so a setup with `HARBOUR_LOG=1` still works.
- Nothing else about the log changes: never what was typed, pasted or printed, one private file
  a run, removed after 7 days.
- `Config` reads the variable, so `harbour config` prints `log = on` or `off` and its source,
  and the interface opens the log from that setting.
- The `log` entry of `harbour help config` says it is on by default and that `off` or `0` turns
  it off.
- The end-to-end tests clear `HARBOUR_LOG` instead of setting it, so they run with the default.

## Outcome

## Hurdles

- none recorded
