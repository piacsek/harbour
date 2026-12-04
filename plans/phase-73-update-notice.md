# Phase 73: the sidebar says when a newer harbour release is out

Issue #270. Once a day at most, in the background, harbour asks GitHub for the tag of its
latest release. When that version is newer than the one running, the version on the sidebar's
bottom border turns into the new version in the accent with an arrow (`v0.42.0 ↑`), the zoomed
top row shows `↑` just before the counts, and the help screen's bottom border says
`harbour v0.41.2 · v0.42.0 available: brew upgrade harbour`.

## Verified facts

- **The version on the sidebar's border** is `footer::version` of `env!("CARGO_PKG_VERSION")`,
  laid out with the help hint by `footer::fitted` (`src/footer.rs`), drawn in
  `src/app/draw.rs`; `0.0.0` reads `dev`.
- **The zoomed top row** is `App::zoom_heading` (`src/app/zoom.rs`): the counts at the right,
  the waiting prefix just before them, then the headline.
- **The help box's bottom border** holds `help::footer` (or the search footer) at its right
  (`App::draw_help`, `src/app/draw.rs`); its left is empty.
- **The state folder** is `$XDG_STATE_HOME/harbour/`, else `~/.local/state/harbour/`, as
  `summary::directory_from_env` finds it (`status/` under it); `usage/` and `log/` sit beside.
- **Config booleans read from the file only** go through `Reader::boolean` and are listed by
  `harbour config` (`src/config/report.rs`) and in the usage text of `src/main.rs`.
- **`src/config.rs` is 695 lines and `src/app/mod.rs` 696**, against the 700-line cap of
  `tests/source_size.rs`.
- **`serde_json` is already a dependency**; no HTTP crate is.
- **The latest release today is v0.59.0**.

## Decided

- The check runs `curl -q -fsS --max-time 5 https://api.github.com/repos/piacsek/harbour/releases/latest`,
  `curl` found on `PATH` (`-q` first, so `~/.curlrc` is ignored, review round 1), on a thread of its own with stdin, stderr null; no HTTP crate is added.
  The thread is started once, at start; nothing waits on it.
- The answer's `tag_name` is the latest version. A version is newer only when both it and the
  running version parse as `MAJOR.MINOR.PATCH` (digits only, an optional leading `v`, no
  pre-release or build part) and it is greater; anything else shows nothing.
- The cache is `update` in the state folder (`~/.local/state/harbour/update`), two lines: the
  tag (empty when the request failed or answered no tag) and the check's time in Unix seconds.
  A cache younger than 24 h is used without a request, a failed one too, so a failure also waits
  a day. A time in the future counts as stale. With no state folder, harbour checks once per start.
  The folder is made 0700 when missing, as the others are.
- A `0.0.0` build never checks; `check_updates = false` (from the file only, `true` by default)
  turns the check off, listed by `harbour config` and named in `harbour --help`.
- The sidebar's border with an update reads ` v0.42.0 ↑ ` in the accent, not dimmed. Narrow: the
  help hint goes first, then the version, leaving ` ↑ `, and that goes last.
- Zoomed, ` ↑` sits just before the counts, after the waiting prefix when one shows, in the
  top row's accent; it is left out when the room cannot hold it beside the counts as they
  would draw without it, so it never packs or pushes them out (review round 1). The narrow side-by-side layout,
  which draws the same heading, shows it too.
- The help line is the help box's last inside line, under the legend after a blank line, in the
  accent, shown only while an update is ready and nothing is typed, cut with `…` to the box as
  drawn, a screen narrower than the help included (review round 1). It
  does not sit in the bottom border: with the default keys it and the footer need 78 columns,
  more than the 77 inside the box. The running version is written as the sidebar writes it
  (`dev` for `0.0.0`).
- The issue's narrow order "the help hint goes first, then the old version, and `↑` alone is the
  last to go" is read as: the version text goes before the arrow; the border shows the new
  version, never the running one, while an update is ready.
- `--demo` never runs a check; it fakes an update one minor version above the running one
  (`v0.1.0` for a `0.0.0` build), so `docs/details.png` shows the arrow and a demo run on a
  release never offers an older version.
- To keep `src/config.rs` under its cap, the parsing of `tidy_after` moves to
  `src/config/tidy.rs`.

## States

What the user sees for each thing the check reads:

| State | What the user sees |
| --- | --- |
| A newer release, check on | `v<new> ↑` in the accent on the sidebar's border, `↑` zoomed, the help line |
| The latest release is the running one, or older | the version as before |
| A `0.0.0` (dev) build | `dev`, never a check |
| `check_updates = false` | the version as before, never a check |
| `curl` not on `PATH`, offline, an HTTP error, a timeout (5 s) | the version as before, nothing logged as an error; the cache records the failure |
| An answer that is not JSON, has no `tag_name`, or a tag that is not a version | the version as before |
| The cache younger than 24 h | its tag compared with the running version, no request |
| The cache older than 24 h, in the future, unreadable, malformed or missing | a request |
| No state folder (neither `XDG_STATE_HOME` nor `HOME` absolute) | a request at every start, nothing cached |
| The state folder cannot be written | a request at every start |
| Two harbours started together | both may ask; each writes the cache whole |
| `brew upgrade` done, harbour restarted, cache still fresh | the cached tag equals the running version: nothing shown |
| The check still running while harbour draws | the version as before until it answers |
| The narrowest sidebar (15 columns, 13 inside) | ` v0.42.0 ↑ ` (11) fits alone; a longer version leaves ` ↑ ` |
| A CJK name | not drawn here: the version and arrow are ASCII and `↑`, one column each |

## Outcome

- `src/update.rs` holds the check: `checks`, `check` (a thread), `latest` (cache, then `curl`),
  `newer` (semver compare) and the `Update` handle the app reads each frame.
- The sidebar's border, the zoomed top row and the help show an update; `check_updates` is read,
  reported by `harbour config` and named in `harbour --help`.
- `--demo` fakes one minor version above the running one; every demo screenshot was rerendered
  and now shows `v0.1.0 ↑`, `docs/keys.png` the upgrade line too.
- `tidy_after`'s reading moved to `src/config/tidy.rs` to keep `src/config.rs` under 700 lines;
  `src/app/mod.rs` is at 699.
- The wiring in `tui::run` has no test that runs it: a working-tree build is `0.0.0` and never
  checks, so the check is proven at `src/update.rs` and the drawing through `Update::ready`.

## Hurdles

- `design` the issue put the upgrade line in the help's bottom line, but beside the footer it needs more columns than the box has → code
- `test-seam` the binary's check cannot run in a test, since every test build is `0.0.0` → none
