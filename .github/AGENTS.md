# .github

The CI workflows and the branch protection around them, the issue forms, and the release
internals (Releasing internals, below). What a pull request author needs to release is in Releasing
in the root `AGENTS.md`, in full under "Releasing, in full" in `docs/process.md`. The workflows, scripts and most of the learnings below come from conveyor,
a sibling project by the recipe's author; a number measured there says so.

## What is here

```
.github/AGENTS.md CI: what the workflows run and why (`check`, `audit`, the flake build, the `version` check, the release queue, the tap, `stable`), the `main` ruleset, branch cleanup, the sweep issue, the issue forms and Discussions; the release internals, the first release from zero tags included
.github/pull_request_template.md  `## Summary` and `## Changes`: the body `ship.sh` opens a draft PR with
.github/ISSUE_TEMPLATE/       the bug report and feature request forms, and `config.yml` sending questions to Discussions
.github/nextest.toml          the cargo-nextest settings the `check` shards and `scripts/gates.sh` share: a minimum nextest version (CI's pinned one), the `e2e` target first and at two threads, no retries, a hung test ended after 3 min, a JUnit report for Codecov
.github/workflows/            ci.yml, version.yml, release.yml, sweep.yml and delete-closed-branch.yml, each a bullet below
.github/CLAUDE.md             a symlink to this file, so it loads when work touches `.github/`
.github/CONTRIBUTING.md       where a newcomer starts: points here, to `scripts/gates.sh`, `scripts/ship.sh` and the fragment rule, restates none of them
```

## CI

`.github/workflows/ci.yml` runs on every push to `main` and every pull request: two shards and
the gate job `check` over them (below), an `audit` job
(`cargo audit`), and the flake build behind its `paths` and `flake-ok` jobs (below).
No Rust test reads a workflow file but `tests/workflows.rs`, which pins where `TAP_TOKEN` is read
(`tests/AGENTS.md`). Learnings from conveyor's CI
speed-up, when its pipeline went from about 3 min 20 s to 37 s:

- **Measure before touching anything.** Per-step timings are one call away:
  `gh run view <run id> --json jobs --jq '.jobs[] | .name, (.steps[] | .name, .startedAt, .completedAt)'`.
  conveyor's pipeline was bound by one step: `rustsec/audit-check` ran `cargo install cargo-audit`
  from source on every run (about 3 min 10 s).
- **Never `cargo install` a tool in CI.** Take the release binary instead:
  `taiki-e/install-action` with `tool: <name>` downloads the binary and checks it against the
  sha256 committed in the pinned action; `fallback: none` keeps it from quietly falling back to
  `cargo-binstall` and a source build when the download fails. The same applies to any future
  tool (`cargo-insta`, `cargo-deny`).
- **Do not build what another workflow already builds.** `check` runs no `cargo build --release`:
  `release.yml` is what proves the release profile.
- **Two shards in nextest pools, one required gate.** The `shard` job's matrix has two legs: `app`
  runs the `app` target, the biggest by far, and `rest` runs `cargo fmt --check`, clippy
  `-D warnings` and every other test, the tmux e2e tests included (tmux installed for
  `tests/e2e/`), each with one `cargo nextest run --locked --run-ignored all`, nextest installed
  by `taiki-e/install-action` at a pinned version. Both legs install Neovim for the real-Neovim
  tests of `tests/app/` and `tests/e2e/`: the Linux x86_64 tarball of the release phase 12
  verified, not the runner's older package, checked against the SHA-256 the step names (GitHub's
  digest of that release asset; Neovim publishes no checksum file). With `CI` set, those tests
  fail without `nvim` instead of passing as no-ops. One matrix job keeps one `toolchain:` line, and each leg keeps a cache of its own (`key: ${{ matrix.name }}`).
  `check` (`needs: shard`, `if: ${{ !cancelled() }}`) passes only when both legs succeeded, so
  the ruleset keeps requiring one name, and a cancelled run leaves it cancelled, not red. `cargo test` ran the 44 test binaries one after another,
  186 s of the 226 s `check` took in November 2026; one nextest pool of every binary still took
  162 s, so the `app` target, about 350 s of the 610 s of test time, got a runner of its own.
  nextest runs each test in a process of its own, which also ends the fork race of
  `tests/AGENTS.md` in CI. `.github/nextest.toml`
  holds the `e2e` target to two threads, for the local gates too, and starts it first, so its slow
  two-thread tail runs beside the other targets instead of after them, since three `check` runs had
  lost an e2e screen wait at one thread per core; it retries nothing, so a flaky test fails the
  run and is fixed rather than hidden, and runs every test before failing, so one run names
  every flaky test. nextest runs no doctests, so the `rest` leg runs `cargo test --doc` after it. The
  local gates run the same nextest config (`scripts/AGENTS.md`).
- **Flaky and slow tests are tracked by Codecov Test Analytics.** nextest writes
  `target/nextest/default/junit.xml`, and each shard's last step (`if: ${{ !cancelled() }}`, so a
  failed run reports too) uploads it with `codecov/codecov-action` (`report_type: test_results`,
  the shard's name as its flag, the `CODECOV_TOKEN` secret). The step has
  `continue-on-error: true` and the action's `fail_ci_if_error` stays `false`, so a Codecov
  outage or a missing secret never turns a shard red. Slow jobs are
  in GitHub's own Insights → Actions performance metrics, which needs nothing here.
- **The test speed chart is drawn on every push to `main`.** On a push, each shard
  also keeps its `junit.xml` as the artifact `junit-<shard>` for a day. The `test-speed` job
  (`needs: shard`, only on a push and only when both legs succeeded, `contents: read`) runs
  `python3 scripts/test-speed.py` over both into `site/test-speed.svg` and uploads `site/` with
  `actions/upload-pages-artifact`; the `test-speed-deploy` job (`needs: test-speed`) deploys it
  with `actions/deploy-pages` to GitHub Pages (`concurrency: pages` without cancelling), which
  serves it at `https://piacsek.github.io/harbour/test-speed.svg`, which the README's
  `## Test health` links to. Upload and deploy are two jobs, as GitHub's Pages starter workflow has them: run in one
  job, `deploy-pages` listed the run's artifacts right after the upload, found the two
  `junit-*` but not `github-pages`, and failed (run 45328992619). Only the deploy job holds
  `pages: write` and `id-token: write`, and it checks out and runs nothing of the repository.
  Like the Codecov upload, both have `continue-on-error: true`, so a Pages outage, a failed
  deploy or Pages not set up yet (see Owner steps) never turns the run on `main` red; Pages
  keeps the last chart deployed, and the README's link leads nowhere before the first. Neither is a
  required check, so no merge waits on them.
- **Every job has a `timeout-minutes`**, a few times its normal run and at least 5, so a hung tmux or
  Neovim test cannot hold a runner for GitHub's 6-hour default.
- **Here the tests set the floor, not setup.** In conveyor, job setup, checkout, toolchain and
  the `Swatinem/rust-cache` restore took most of its `check`, and fmt, clippy and tests took
  seconds. In harbour the test step took 186 s of `check`'s 226 s in November 2026, so time is
  won in how the tests run (the bullet above), not in caching setup.
- **Trade-off taken.** `rustsec/audit-check` opens a GitHub issue when a new advisory hits
  `main`; with plain `cargo audit` a red `audit` check is the only signal. Add a `schedule`
  trigger if advisories should be caught between pushes.
- **The flake build reports as one gate job, `flake-ok`, and runs only when its inputs change.**
  Three jobs: `paths` runs `scripts/flake-build-needed.sh` against the base (`HEAD^1` of GitHub's
  merge commit on a pull request, `github.event.before` on a push) and outputs `build=true` or
  `build=false`; `flake` runs `nix build` and `--version` on `ubuntu-latest` and `macos-latest`
  unless that output is `false`; `flake-ok` (`needs: [paths, flake]`, `if: always()`) runs
  `scripts/flake-ok.sh` and passes only when the build succeeded, or was skipped because `paths`
  succeeded and said `false`. A failed or cancelled leg fails it, and so does a run cancelled
  before the build. The inputs are the one list in `scripts/flake-inputs.sh`: `src/` (but its `AGENTS.md` and
  `CLAUDE.md` guides, which the flake's fileset leaves out too),
  `Cargo.toml`, `Cargo.lock`, `CHANGELOG.md`, `rust-toolchain.toml`, `flake.nix`, `flake.lock`,
  `ci.yml` and the three flake scripts; `tests/scripts/flake_inputs.rs` fails while a path `flake.nix` names is
  missing from it, or while `flake.nix` names `./.` anywhere but the fileset's `root` or builds a
  path with `+ "/…"`. `CHANGELOG.md` is an input because the binary bundles it (the
  `changelog` subcommand). The paths travel NUL-separated (`git diff -z`, `grep -z`), so a name git would quote
  still matches. A failure to decide (no base, a base the shallow checkout lacks, a failing `git`
  or `grep`, a failed `paths` job) builds, never skips, and `paths` logs the reason on stderr.
  Why not simpler: a workflow-level `paths:` filter leaves a required check pending forever when
  the workflow never starts, and a skipped matrix job reports under its unexpanded name, so
  neither the workflow nor the legs can be what the ruleset requires; only the one gate job is.
  `flake-ok` exists to be required: a merge to `main` is released unattended, `stable-build`
  builds the flake on Linux only, and nothing after the merge builds it on macOS. Requiring it is
  the owner's step (see the ruleset bullet). The cost once it is: a Nix, nixpkgs or
  `cache.nixos.org` outage, or a stalled macOS runner, blocks every pull request that touches the
  flake's inputs; the way out is the one the ruleset bullet gives.
- **No Nix store cache.** Phase 7 tried `nix-community/cache-nix-action`, restoring `/nix` saved
  only from `main`, and dropped it: on macOS the restore took longer than it saved in
  `nix build`, so the leg got slower. Job times are `startedAt` to `completedAt`, step times
  from `gh run view <id> --json jobs`; every run after the first has the toolchain without
  clippy and rustfmt:

  | Run | Leg | Whole job | Cache restore | `nix build` |
  | --- | --- | --- | --- | --- |
  | 44682655741, before phase 7 | macOS | 142 s | none | 105 s |
  | 44690818423, cache miss | macOS | 153 s | miss | 113 s |
  | 44699317602, no cache action | macOS | 149 s | none | 111 s |
  | 44697819759, cache hit | macOS | 215 s | 100 s | 70 s |
  | 44697589406, cache hit | macOS | 162 s | 61 s | 60 s |
  | 44682655741, before phase 7 | Linux | 63 s | none | 55 s |
  | 44690818423, cache miss | Linux | 61 s | miss | 52 s |
  | 44699317602, no cache action | Linux | 72 s | none | 65 s |
  | 44697819759, cache hit | Linux | 71 s | 18 s | 40 s |
  | 44697589406, cache hit | Linux | 55 s | 17 s | 27 s |

  With the same toolchain, `nix build` on macOS took 111 to 113 s without a hit, so a hit saved
  41 to 53 s. In the better sample a 61 s restore bought about 50 s, and the leg was 9 to 13 s
  slower than the 149 to 153 s of the runs without a hit; on Linux the net was a few seconds
  either way. These are two samples, and neither pull request changed only `src/`: 44697589406
  hit the exact key, as a `src/`-only pull request would, and 44697819759 restored an older key
  after a `Cargo.lock` change. From them, a cache would pay off only with a macOS restore much
  faster than about 40 s; that threshold is an estimate, not a measured limit. The saved keys
  were left to GitHub's eviction (7 days unused).
- **The flake builds with the Rust of `rust-toolchain.toml`**, through the locked
  `rust-overlay`, in the file's `minimal` profile but without the `components` it lists
  (`.override { extensions = [ ]; }`): rustfmt and clippy are for the gates, and the build never
  runs them. The profile is `minimal` because the default one adds `rust-docs`, whose unpacking
  cost conveyor's macOS job one to two minutes (`dtolnay/rust-toolchain` installs `minimal`
  anyway). The overlay only knows the Rust
  releases up to its locked commit, so every toolchain bump updates the locked `rust-overlay` in
  `flake.lock` in the same pull request (the command is under Gates, ship and install in
  `scripts/AGENTS.md`). The `version` check refuses a channel change that keeps the locked revision (see
  Releasing internals). Without the update this job, and `stable-build` after the merge, fail to
  evaluate the new channel (`error: Stable <version> is not available`). `stable-build` builds the
  same flake, so it never builds with another Rust than the gates. Nixpkgs 26.11 dropped
  `x86_64-darwin`, so the flake offers `x86_64-linux`, `aarch64-linux` and `aarch64-darwin`; an
  Intel Mac keeps Homebrew or the tarball.
- **Pins.** Every action stays pinned to a commit SHA with the tag in a trailing comment (see
  Releasing internals below for how to bump one).
- **`main` is protected by a ruleset** (`main`, id 27657711, Settings → Rules): a pull request,
  the required status checks `check` and `audit` with the branch up to date with `main` before
  it merges (`strict_required_status_checks_policy: true`), linear history, squash as the only
  merge method, no force-push or deletion, and no bypass for anyone. `version` is required once
  it reports on `main`: rerunning `tui_repo` after the phase 0 merge adds it, since a required
  check that never reports blocks every merge and a `pull_request_target` workflow cannot report
  on the pull request that adds it. `tui_repo` only ever adds `check`, `audit` or `version` to
  this ruleset; it never removes or reorders a rule. `flake-ok` reports on every pull request but
  is not required: adding it is the owner's step by hand, outside this repository. Which checks
  the ruleset requires now:

  ```bash
  gh api repos/piacsek/harbour/rulesets/27657711 --jq '.rules[] | select(.type == "required_status_checks") | .parameters.required_status_checks[].context'
  ```

  The checks are matched by job name, so renaming a required job of `ci.yml` blocks every merge,
  the rename's own pull request included; once `version` is required, renaming it lets the
  rename's own pull request merge (the copy on `main` still reports the old name) and then blocks
  every later one until the ruleset names the new job; an advisory with no fixed version does the
  same through `audit`. Disable the ruleset to get out
  (`gh api -X PUT repos/<owner>/<repo>/rulesets/<id> -f enforcement=disabled`), fix, and enable it
  again. The up-to-date rule exists because every merge to `main` is released unattended and the
  release run only builds, so a pull request's green CI must be a test of exactly what `main`
  becomes. A pull request behind `main` is updated with a merge of `main` (never a rebase of a
  pushed branch), and that push runs the checks again. Squash is the only method the ruleset and
  the repository settings allow: the `version` check judges the pull request's head tree against
  `main`, and a squash lands exactly that tree; a rebase-merge would replay the pull request's
  non-merge commits and drop its merge commits, so a rule broken in one commit and undone inside
  a merge of `main` could land although the check never saw that tree. If another merge method is
  ever allowed, the check must first learn to judge what that method lands.
- **`version.yml` keeps the version out of pull requests.** One job, named `version`. It runs on
  `pull_request_target` (opened, synchronize, reopened, edited; base `main` only), not
  `pull_request`, because that event runs the workflow as it is on `main`: a pull request that
  edits `version.yml` or `scripts/version-check.sh` is still judged by the `main` copies, so it
  cannot weaken the check that judges it (proven in conveyor: a pull request that bumped the
  version and rewrote the script to `exit 0` stayed red). The same holds for `scripts/feeds-binary.sh`, which the script calls: a pull request is judged by `main`'s list, so a path that list starts to leave out lands in a later pull request, once the change is on `main`. The flip side: a change to the check is
  exercised only after it merges, and the pull request that adds the workflow is not checked at
  all. That is this repository's phase 0 pull request: `main` holds neither the workflow nor the
  script before it merges, so its proof is `scripts/version-check.sh origin/main HEAD` run locally
  before it is marked ready (see `plans/phase-0-foundations.md`). The job checks out `main` (the event's default ref), fetches
  the `v*` tags and `refs/pull/<number>/head` (which exists in the base repository for a fork
  too), and runs `scripts/version-check.sh HEAD <head sha>`. The pull request is only data: the
  script reads it with `git diff` against the merge base and `git show`, never checks it out and
  never runs a file from it, so `.gitattributes`, hooks or scripts in the pull request do
  nothing. The one program it runs on the head is
  `cargo metadata --no-deps --offline --format-version 1`, which decides the package version, and
  it runs it on a copy: `git ls-tree -r -z <head>` lists the regular files of the head, each
  `Cargo.toml` is written with `git cat-file blob` and every other file as an empty placeholder
  (cargo only checks that a target file exists), into a fresh `mktemp -d` directory outside the
  checkout that is removed on exit. Symlinks, submodules, any path with a `.cargo` component and
  any `rust-toolchain` or `rust-toolchain.toml` (any case, any depth) are never written;
  `git archive` and `git checkout-index` are not used because they apply the head's
  `.gitattributes` (`export-subst`, filters). cargo runs from an empty directory of its own, so
  neither cargo nor rustup looks for configuration or a toolchain file in the copy, under `env -i`
  with only `PATH`, `HOME` and `CARGO_HOME` (both an empty directory of the scratch area),
  `RUSTUP_HOME` and `RUSTUP_TOOLCHAIN` (the caller's, else `stable`), so no wrapper, `RUSTFLAGS`,
  target directory or user configuration applies. `cargo metadata --no-deps` runs no build script
  and no proc macro and resolves nothing. It runs a second time on the same copy after the check
  has rehearsed the release there: when cargo reads `0.0.0`, the copy's `Cargo.toml` is rewritten
  with the functions `scripts/release-commit.sh` uses (`scripts/release-rewrite.sh`) to a probe
  version drawn from `/dev/urandom` on every run (a major of 100000 or more), and cargo, the
  `build` job's `grep -m1 '^version = '` line and the release script's own verification must all
  read the probe (the lock is rehearsed the same way, as text). So a manifest passes only in the
  plain form the line rewrite handles (`[package]` alone on its line, `version = "0.0.0"` as its
  own line under it, no other `version = ` line above it). The probe is not a fixed value because
  a fixed one can be planted above `[package]`. `tests/scripts/version_check_head.rs` proves that
  a head carrying a `build.rs`, a `.cargo/config.toml` naming a `rustc-wrapper`, `rustc`, aliases
  and `[env]`, or a toolchain file naming a toolchain that does not exist gets its normal verdict
  and nothing it names runs. The check reads cargo's JSON without `jq`: only output starting
  exactly as cargo writes it is read, and the root package is the one whose `manifest_path` is the
  copy's own `Cargo.toml`.
  Workflow commands: the check step echoes `::stop-commands::<token>` before the script, with a
  token made in that step from `/dev/urandom`, folds the script's stderr into stdout, and echoes
  `::<token>::` after it, exiting with the script's code. Between the two the runner reads no
  workflow command, so a path, a fragment line or a cargo error a pull request controls can only
  be printed. The file list comes from git, not the REST files API, which pages 100 at a time and
  stops at 3000 files; `git diff -M` also reports renames. The job holds `contents: read` only, no
  secret, and its one action is pinned. The checkout keeps no credentials
  (`persist-credentials: false`); only the fetch step gets the token, as an `extraheader` in
  `GIT_CONFIG_*` variables of that one step. Draft pull requests are checked like any other. A
  pull request opened against another branch is not checked; retargeting it to `main` starts a
  run (`edited`), and so does an edit of its title or body, which only repeats the check. The job
  runs only while the pull request is open (`if: github.event.pull_request.state == 'open'`):
  after a merge, `main` already holds the pull request's fragment, so an edit of a merged pull
  request's title or body would fail with "is taken on main".
  Known and left: a fragment whose file name git would quote is refused as not a fragment, by
  design; a force-push landing between the event and the fetch makes the superseded run fail with
  "is not a commit here", which the run of the newer push replaces; "feeds the binary" is judged
  by path only (`scripts/feeds-binary.sh`), so once `src/` includes or points at a path outside
  it (`include_str!`, `#[path]`, a symlink, `build =` in `Cargo.toml`), later edits to that path
  need no fragment, and edits to `release.yml` or the release scripts never need one, although
  they change what a release builds; and `cargo metadata` on the copy can be pointed at manifests
  outside it (`workspace.members` with an absolute or `..` path, `package.workspace`, path
  dependencies), which opens only files named `Cargo.toml` and runs nothing, while
  `timeout-minutes: 5` caps a glob over the whole filesystem.
- **`release.yml` is the release queue** (details in Releasing internals below). It starts on
  every push to `main` and on `workflow_dispatch`, never on a tag, under
  `concurrency: { group: release, cancel-in-progress: false }`: one run at a time, and GitHub keeps
  one waiting run per group, cancelling the older waiting one when a newer push arrives. That is
  safe only because a run never releases "the commit that started me": the `tag` job checks out
  `main` at its head and releases every fragment pending since the newest tag. The decisions live
  in `scripts/release-tag.sh` (resume an unfinished tag, else tag what is pending, else nothing)
  with its tests in `tests/scripts/release_tag.rs`; the YAML only wires jobs. The `tag` job is the
  only one besides `publish` and `stable` with `contents: write`, which it uses to push one tag
  with the job's own token; a push made with that token starts no workflow, so the build and
  publish jobs run in the same run, from the tag. Both first run
  `scripts/release-unfinished.sh <tag>` and skip their other steps when the release is already
  complete (published, not a draft, six assets), so a rerun never replaces published assets. That
  check is a step, not a job, on purpose: `gh run rerun --failed` reruns the failed jobs and the
  ones that need them, never a job they need, so a separate gate job would keep its old answer.
  Nothing is ever pushed to `main` (the ruleset has no bypass actor, so nothing could be). The
  `tap` job is skipped outside `piacsek/harbour` and the attestation in a private repository, so
  the same file can be proven in a private throwaway repository, as conveyor's was.
- **The `tap` job of `release.yml` reconciles, it does not replay.** It runs in every release run
  that is not cancelled (`if: !cancelled() && github.repository == 'piacsek/harbour'`), built or
  not, and `scripts/formula-version.sh` decides: the newest published release holding the six
  assets, written only when the formula names an older version or does not exist yet.
  Concurrency alone could not keep the formula from going back (a rerun of an old `tap` after a
  newer release), nor repair a run cancelled between `publish` and `tap`. It still runs one at a
  time (`concurrency: tap`, `cancel-in-progress: false`), so two writes never race. It pushes
  with the `TAP_TOKEN` secret of the `homebrew-tap` environment, whose deployment branches are
  limited to `main`: that branch policy is the guard, refusing the job to a run on any other
  branch before a step runs (a dispatched run takes its YAML from its own branch, so a pin in the
  YAML could not be one). Both its checkouts pin `ref: main`, which keeps the job on `main`'s
  current scripts in every run started after #205; a rerun of an older run uses its own
  workflow file, with neither the environment nor the pin. So the job runs `main`'s
  `scripts/formula-version.sh` and `scripts/homebrew-formula.sh` under the workflow file of the
  run's own commit: a change to those scripts' outputs or arguments must keep old runs working.
  The owner sets the secret before the first release run (see Owner steps): without
  it, `tap` fails in every run that has a formula to write, and nothing else in the run depends
  on it.
- **The `stable-build` and `stable` jobs of `release.yml` reconcile too.** They move the `stable`
  branch, which `nix profile install github:piacsek/harbour/stable` reads, to the commit of the
  newest release, in two jobs so the one that runs the tag's code holds no write token.
  `stable-build` (`contents: read`) runs after `publish` in every run that is not cancelled
  (`needs: [tag, publish]`, `if: !cancelled()`): `scripts/stable-version.sh` picks the newest
  published `complete` release above the version in `Cargo.toml` on `stable` (a 404 means no
  `stable` yet, which is the state before the first release), nothing otherwise; only then does
  it check out that tag without keeping a credential, install Nix, `nix build` it and refuse
  unless `./result/bin/harbour --version` prints `harbour <version>`. Its `version` output is set
  by that build step, so it is empty unless the build passed. `stable` (`contents: write`, no
  Nix, nothing of the tag run) starts only when `stable-build` succeeded with a version, asks
  `stable-version.sh` again, and pushes the tag's commit to `refs/heads/stable`, forced (release
  commits are siblings, not descendants), only when the answer is still the version that built.
  `concurrency: stable` (no cancelling) on the `stable` job is a second guard next to the
  workflow's own group. The job's own `GITHUB_TOKEN` is enough: the ruleset covers only the
  default branch, and a push with that token starts no workflow. Branch cleanup never touches
  `stable`: it is never the head of a pull request. No `github.repository` guard: a fork's
  `stable` follows the fork's releases.
- **A pull request's branch is deleted when it merges or closes.** Merged: the repository
  setting `delete_branch_on_merge`. Closed without merging: GitHub has no setting, so
  `.github/workflows/delete-closed-branch.yml` runs on `pull_request_target: closed` and deletes
  the head branch with the job's own token (`contents: write` on that job only).
  `pull_request_target`, not `pull_request`: GitHub starts no `pull_request` workflow for a pull
  request that conflicts with its base, which is what an abandoned branch usually does. That event
  runs the workflow as it is on `main` with a write token, so a change to it is only exercised
  after it merges, and it must never check out or run the pull request's code (there is no
  checkout, so no action to pin). It leaves the branch alone when the pull request merged, comes
  from a fork, has the default branch as its head, still has another open pull request, or moved
  after the close (its tip is no longer the pull request's head sha). The delete is a
  `git push --force-with-lease=<ref>:<head sha>`, so a push landing between the read and the
  delete is refused by GitHub instead of lost; the REST delete takes no expected sha, and
  `gh api` does not escape a branch name in a path (`fix#1` read `fix`). A closed pull request is
  reopened with GitHub's "Restore branch" button first. The open pull request check is a
  snapshot: closing and reopening one to retrigger CI loses the branch when the reopen comes
  after the job has looked, so push an empty commit or rerun the checks instead.
  Known and left: an open pull request whose **base** is the deleted branch is closed by GitHub
  (branches here are cut from `origin/main`, never stacked).
- **No tag ruleset guards `v*` tags; the owner can still push or delete one by hand.** In
  conveyor, a tag ruleset letting only the release workflow's `GITHUB_TOKEN` create `v*` tags
  could not be tried: the private throwaway repository's plan refused rulesets. GitHub's ruleset
  docs list GitHub Apps as bypass actors without saying whether the job token counts as the
  GitHub Actions app, and a wrong guess makes every release run fail at the tag push. A
  `deletion` rule would also stop the recovery in Releasing internals ("When the newest tag can
  never build") until the ruleset is disabled.
- **`check` runs clippy and the tests with `--locked`.** Without it cargo quietly updates a stale
  `Cargo.lock` on the runner, so a pull request that changed dependencies and forgot the lock
  would be green everywhere until `cargo build --release --locked` in the release run refused
  it, after the tag was pushed. The local gates (`scripts/gates.sh`) do not pass `--locked`:
  there cargo updating the lock is how the lock gets written, and the change shows up in
  `git status`.
- **Known and left: `check` builds and tests on Linux only.** The tests never run on macOS. A
  change that breaks only the macOS build fails the macOS leg of `flake` and so `flake-ok` before
  the merge; one that builds there but fails only in the release run's `build` job (its own
  flags or target) merges and fails after its tag is pushed; that is the "newest tag can never
  build" case in Releasing internals below.

## Issues and Discussions

`.github/workflows/sweep.yml` runs on a push to `main` that touches `plans/` and calls
`scripts/sweep-issue.sh`: when the next phase number (the highest `plans/phase-N-*.md` plus one)
is a multiple of 5, it opens the issue "Sweep due before phase N" with `scripts/sweep-report.sh`
as its body, unless an issue of that exact title exists, open or closed. Its job holds
`contents: read` and `issues: write` and nothing else: it never pushes, so it cannot backfill
`plans/metrics.md` itself. It reads only files merged into `main` and takes no input from a pull
request. Not a required check: a failed run delays a reminder, never a merge.
`tests/scripts/sweep.rs` pins the scripts.

`CONTRIBUTING.md` sits here rather than at the top: GitHub reads it from `.github/`. `ISSUE_TEMPLATE/`
holds two issue forms, `bug_report.yml` (labelled `bug`) and `feature_request.yml` (labelled
`enhancement`); both open with a reminder not to paste private names. `config.yml` turns blank
issues off and links questions to the Q&A category of Discussions. Discussion categories cannot
be created through the API; they are set by hand under Settings. Starter issues carry
`good first issue` or `help wanted`, and `PLAN.md` names the issue each backlog item became.

## Releasing internals

How the `version` check judges a pull request and how a release run tags, builds, publishes and
recovers. What a pull request author needs (the fragment, its `kind`, the tag rules) is in
Releasing in the root `AGENTS.md`, in full under "Releasing, in full" in `docs/process.md`.

**The first release, from zero tags.** No `vX.Y.Z` tag means "never released": every script
counts from the empty tree at version 0.0.0, and the released changelog is empty. So the first
merge with a `feat` fragment would release v0.1.0, and one with only patch kinds (`fix` or
`internal`) releases v0.0.1; the phase 0 fragment is `kind: fix`, so the first release is v0.0.1.
Each case is a test in `tests/scripts/`:

| Script | With no tag | Proven by |
| --- | --- | --- |
| `fragments.sh` `last_tag` | prints nothing and succeeds | `next_version.rs`, `release_tag.rs` |
| `fragments.sh` `released_tree` | the empty tree: every fragment is pending, none was released | `next_version.rs`, `version_check.rs` |
| `next-version.sh` | bumps from 0.0.0 | `next_version.rs` |
| `release-commit.sh` | the version must be above 0.0.0; `CHANGELOG.md` is the `# Changelog` heading and the new section alone, whatever `main` holds | `release_commit.rs`, `release_commit_first.rs` |
| `release-tag.sh` | no release to resume, so no `gh` call: tags what is pending, or nothing | `release_tag.rs` |
| `version-check.sh` | no refusal for the missing tag; repeats are checked against nothing released | `version_check.rs` |
| `release-unfinished.sh`, `releases.sh` | answer `missing` for a release that does not exist | `release_unfinished.rs` |
| `previous-tag.sh` | prints `previous_tag=` (empty) for the lowest tag, which the release action treats as unset | `previous_tag.rs` |
| `formula-version.sh` | reads a 404 as "no formula yet" and picks the newest complete release | `formula_version.rs` |
| `stable-version.sh` | reads a 404 as "no `stable` yet" and picks the newest complete release | `stable_version.rs` |

A clone without its tags reads as "never released" too. The release and version workflows fetch
every `v*` tag before running the scripts, so only a local run can see that state.

**The `version` check enforces the fragment rules of "Releasing, in full" in `docs/process.md` on every
pull request into `main`** (`.github/workflows/version.yml`, details in the `version.yml` bullet
under CI). `scripts/version-check.sh <base> <head>` refuses the pull request, naming the file and
what to do instead, when:

- a path it changes holds a control character (a newline, a tab, any byte below 0x20, or 0x7f):
  the check stops there, before anything else, and prints only how many such paths there are,
  since a newline would split one path into two and could inject a workflow command through its
  output;
- cargo, asked about the `Cargo.toml` at its head, reads a version of the root package other
  than `0.0.0`, cannot load the manifest at all (the refusal quotes cargo's first `error` line),
  finds no package at the root (a virtual manifest) or one not named `harbour`; a workspace member
  keeps its own version. The check never reads the version itself: a decoy line in a multi-line
  string or inline table, or a key spelled with an escape, fooled every line reader conveyor
  tried, while cargo is what decides. Without `cargo` on `PATH` the check fails rather than
  passes;
- cargo reads `0.0.0`, but the release could not set the version: the check rehearses the
  release on its copy of the head, applying to `Cargo.toml` and `Cargo.lock` the very rewrite
  `scripts/release-commit.sh` applies (the functions of `scripts/release-rewrite.sh`, shared by
  both) with a probe version, and refuses unless the release script's own verification passes,
  cargo reads the probe, the line the `build` job of `release.yml` compares with the tag
  (`grep -m1 '^version = ' Cargo.toml | cut -d'"' -f2`, the same spelling there, here and in
  `release-commit.sh`; `tests/scripts/version_check_release.rs` pins the last two) reads it, and the
  lock's `harbour` entry reads it by the lock rules below. The rewrite works line by line, so
  `Cargo.toml` keeps one plain form: `[package]` alone on its line (no comment, no spaces),
  `version = "0.0.0"` as its own line under it (not `version="0.0.0"`, not a quoted key, not
  `version.workspace = true`), LF line endings, and no other line starting with `version = `
  above it;
- `Cargo.lock` holds a `harbour` entry other than `0.0.0`, none, or more than one entry of that
  name;
- `Cargo.lock` at its head is not in the one shape cargo writes it in: it holds a multi-line
  string, a line whose key is `name` or quoted is not exactly `name = "<crate>"` (letters, digits,
  `_` and `-`), or a `name = "harbour"` line is not right after a `[[package]]` line and right
  before its `version = "..."` line; the refusal says to regenerate it with cargo
  (`cargo update --workspace`);
- it changes `CHANGELOG.md` at all (`main` holds only its `# Changelog` heading; only a release
  commit writes a section);
- it edits, deletes or renames a file under `changes/`, or renames a file into it;
- a fragment it adds is not a direct child `changes/<name>.md`, its name is already on the tip of
  `main` (a branch behind `main` re-adding a fragment `main` gained later; it does not count as
  the pull request's fragment), or `fragment_kind` or `refuse_repeats` of `scripts/fragments.sh`
  refuses it (the same functions the release run uses, read at the pull request's head through
  `fragments_at`; `fragment_kind` refuses a carriage return anywhere but at the very end of a
  line), or it repeats a bullet of a fragment `main` holds that the last tag does not (compared
  as `refuse_repeats` compares, naming both files; before any release, every fragment on `main`
  counts): once the two land in different releases the later release run would refuse on every
  run, and with `changes/` add-only nobody could repair it;
- it changes the `channel` under `[toolchain]` of `rust-toolchain.toml` and `flake.lock` at its
  head locks no new `rust-overlay` revision. Both files are read from the fork point and the head
  with `git cat-file`, nothing of the head runs: the channel with `awk`, the revision with `jq` as
  the `locked.rev` of the node the root's `rust-overlay` input names. It refuses when the head's
  revision equals the fork point's, or when the head has none. Without `jq` on `PATH` a channel
  change is refused rather than passed (the `ubuntu-latest` runner carries `jq`);
- a path it changes feeds the binary (`scripts/feeds-binary.sh`, a rename counting both of its
  paths, `CHANGELOG.md` left out since it is refused anyway) and it adds no fragment.

Past the control character check it reports every refusal, not only the first. Every line it
writes to stderr starts with `version check: `, the lines of the `scripts/fragments.sh` functions
included (with a carriage return turned into a space), so a path or a fragment line starting with
`::` is never the first thing on a line. The prefix alone does not keep a pull request from
issuing a workflow command: the runner also reads the legacy `##[warning]...` form anywhere in a
line. What does is the workflow's `::stop-commands::<token>` (see the `version.yml` bullet). The
check judges the head's tree, which is exactly what a squash lands, so squash stays the only merge
method `main` allows until the check learns to judge what another method lands.

**The release run.** `.github/workflows/release.yml` starts on every push to `main` (and by hand:
`gh workflow run release.yml`) and runs one at a time (`concurrency: release`). Its `tag` job
checks out `main` at its current head, not the commit that started it, fetches every `v*` tag
(release commits are reachable only from their tags) and runs `scripts/release-tag.sh`:

1. The newest `vX.Y.Z` tag, when its release is not `complete` (published, not a draft, holding
   exactly the three tarballs and their `.sha256`; `scripts/releases.sh`), is unfinished (only the
   newest tag is looked at): the run builds and publishes that tag and computes nothing new. A
   draft counts as unfinished: `softprops/action-gh-release` creates the release as a draft,
   uploads, then publishes, so a run that dies in between leaves a draft that may already hold
   every asset. A release holding any other asset stops the run; remove that asset by hand.
   Fragments merged since that tag wait for the next run, and the run says so in a
   `::warning::`. With no tag at all there is nothing to resume and `gh` is not called.
2. Otherwise `scripts/next-version.sh` reads the fragments added since that tag (since the empty
   tree when there is none); none means nothing to release: `build` and `publish` are skipped,
   `tap` and `stable-build` still run and only reconcile, and the run is green.
3. Otherwise `scripts/release-commit.sh` writes the version into `Cargo.toml` and `Cargo.lock` and
   a `CHANGELOG.md` with the new section above the last tag's (the new section alone for the
   first release). Before the changelog it reads `Cargo.toml` with the `build` job's own line and
   asks `cargo metadata --no-deps --offline` whether the package version now reads the release;
   on any other answer it puts `Cargo.toml` and `Cargo.lock` back and refuses, so no tag is
   pushed. The `tag` job installs no toolchain: it calls the rustup `cargo` that GitHub's
   `ubuntu-latest` image carries, on the image's preinstalled `stable`. The pin of
   `rust-toolchain.toml` is deliberately not applied there: the job sets
   `RUSTUP_TOOLCHAIN: stable`, because otherwise rustup would
   download the pinned toolchain before `cargo metadata`, a new network step in the job that
   pushes the tag, whose failure would stop the release. `cargo metadata --no-deps` only reads the
   manifest, so any recent cargo answers the same. The confirmation is skipped silently when cargo
   is not on `PATH`. The job commits the release as `github-actions[bot]` (`Release vX.Y.Z`) on
   top of `main` and pushes only the tag. `main` never moves; the tag push starts no other run.

Then `build` and `publish` each start with `scripts/release-unfinished.sh <tag>` and skip every
other step when the tag's release is already `complete`, so no run, a rerun of an old one
included, rebuilds a published version or replaces its assets. Otherwise `build` (one
`macos-latest` job for both Apple targets, Intel cross-compiled, and one Linux job) checks out the
tag, refuses it when `Cargo.toml` there reads another version, and packages one flat tarball per
target (`harbour-<target>.tar.gz` holding just the binary) plus `.sha256`. Its toolchain step
installs the pinned version with the targets and the rustfmt and clippy that
`rust-toolchain.toml` names, so `cargo` downloads nothing. `publish` attests the tarballs
(`gh attestation verify <tarball> --repo piacsek/harbour`) and creates the release with generated
notes. **The notes name the previous tag.** Every tag sits on a release commit reachable only
from that tag, so no release tag is an ancestor of the next one, and GitHub, left to pick the
previous tag itself, takes the nearest ancestor tag. `publish` therefore runs
`scripts/previous-tag.sh <tag>` (when the tag is unfinished) and passes its answer to
`softprops/action-gh-release` as `previous_tag`. The script reads the repository's tag names with
`gh api --paginate`, keeps only names of the exact shape `vX.Y.Z`, and prints `previous_tag=` and
the highest of them below `<tag>` in version order (`v0.10.0` above `v0.9.0`). For the lowest
release tag (v0.0.1, the first release, included) it prints `previous_tag=` with nothing
after it, which the action at its pinned commit reads as
`INPUT_PREVIOUS_TAG?.trim() || undefined`, so GitHub picks as it would unasked.
When `gh` fails it exits 1 naming the tag, before any release is created, and a
rerun resumes. **What the attestation proves:** its subjects are the digests of the published
tarballs, but the source commit it records is the commit of the event that started the run (a
commit on `main`), not the release commit the tag points at, which is what was built. When the
run was not queued behind later merges, the two trees differ only by the version in `Cargo.toml`
and `Cargo.lock` and by `CHANGELOG.md`.

`tap` runs in every release run that is not cancelled, whether or not this run built anything:
`scripts/formula-version.sh` picks the newest published `complete` release, and only when
`Formula/harbour.rb` in `github.com/piacsek/homebrew-tap` names an older version (or the file is
missing) does the job regenerate it with `scripts/homebrew-formula.sh <version>` and push it with
the `TAP_TOKEN` secret of the `homebrew-tap` environment (a fine-grained token with contents:write
on the tap; the environment's deployment branches are limited to `main`; how the owner sets
both up is under Owner steps). The formula depends on nothing and its `test` block checks only `harbour --version` and the usage on an unknown argument, all the binary
does so far (`tests/scripts/homebrew_formula.rs`). The formula never goes backwards: a run
cancelled between `publish` and `tap` is repaired by the next run, and an old `tap` job run again
finds a formula already at or past its release and writes nothing. Asset names carry no version so
`releases/latest/download/` links stay valid.

Merges in quick succession queue up: GitHub keeps one waiting run per group and cancels the
older waiting one, which is harmless because every run releases everything pending at the head of
`main`. A cancelled `release` run is therefore normal; a red one is not.

**When a run fails or a job is stuck** (a macOS job left in `queued`), cancel it if it is still
going and **start a new run** (`gh workflow run release.yml`) rather than rerunning the old one. A
new run reads the head of `main` with the current workflow file and, when the newest tag is
unfinished (no release, a draft, or an asset missing), finishes it and releases nothing new in
that run, so fragments merged meanwhile wait for the run after it (dispatch one more if nothing
else is coming). A rerun (`gh run rerun <id> --failed`) still works but replays the old run: the
workflow file of its commit, and the tag its `tag` job chose then. If `tap` fails, the next
release run repairs the formula; to repair it now, start a new run, or run
`scripts/homebrew-formula.sh <version>` by hand and push the tap. If `stable-build` or `stable`
fails, `stable` stays on the release before and every later run tries again. A failed `nix build`
at a tag is never fixed at that tag: land the fix on `main` through a pull request with a
fragment, and the release it makes moves `stable` past the broken one. A failure of `gh`, of the
Nix install or of the toolchain download in `nix build` is fixed by starting a new run. `stable`
is never pushed by hand. Check with `brew audit --strict --online --formula piacsek/tap/harbour`
after changing the formula script.

**When the newest tag can never build** (its commit does not compile, or its `Cargo.lock` is
stale, so every run resumes it and fails again): the tag has no published release, so the rule
about released tags ("Releasing, in full" in `docs/process.md`) does not cover it. Land the fix on `main`
through a pull request, delete the unfinished tag and its draft release if one exists, then start
a new run, which tags the same version again from the fixed `main`. Deleting a tag is the owner's
decision: an agent asks first.

```bash
gh release delete vX.Y.Z --yes
git push origin :refs/tags/vX.Y.Z
gh workflow run release.yml
```

The first command only applies when a draft exists.

Every action is pinned to a commit SHA with the tag in a trailing comment; bump pins with
`gh api repos/<owner>/<repo>/git/ref/tags/<tag>`. Workflows default to `contents: read`; only the
`tag` job (pushes the tag), `stable` (pushes the `stable` branch, while `stable-build` that builds
the tag stays read-only), `publish` (`contents: write`, `id-token` and `attestations: write` for
`actions/attest-build-provenance`), the `test-speed-deploy` job of `ci.yml` (`pages: write`
and `id-token: write`), the delete job of `delete-closed-branch.yml` and the issue job of `sweep.yml`
get more.

Installed copies: Homebrew puts the release binary in `$(brew --prefix)/bin/harbour`; dev builds
are only reachable as `harbour-dev`.

## Owner steps

Steps only the owner takes, by hand, outside this repository:

- Before merging the pull request that adds `release.yml`: set `TAP_TOKEN` (see the `tap` job
  above and the next step). That merge starts the first release run, and without the secret its
  `tap` job fails (a rerun once the secret is set writes `Formula/harbour.rb`).
- Before merging any change that names the `homebrew-tap` environment: create the environment,
  its `main` policy and its secret, since GitHub creates a missing environment with no branch
  policy. The secret lives in that environment, limited to `main`, never at the repository
  level. Create the environment with deployment limited to chosen branches:

  ```bash
  gh api -X PUT repos/<owner>/<repo>/environments/homebrew-tap -F 'deployment_branch_policy[protected_branches]=false' -F 'deployment_branch_policy[custom_branch_policies]=true'
  ```

  Allow `main` only:

  ```bash
  gh api -X POST repos/<owner>/<repo>/environments/homebrew-tap/deployment-branch-policies -f name=main -f type=branch
  ```

  Then set the secret in it, pasting the token when asked:

  ```bash
  gh secret set TAP_TOKEN --env homebrew-tap --repo <owner>/<repo>
  ```

  When moving it there from the repository level, check the environment holds it:

  ```bash
  gh secret list --env homebrew-tap --repo <owner>/<repo>
  ```

  Then delete the repository-level `TAP_TOKEN` at once: a run cannot show which of the two it
  used, and the `main`-only guard holds only after that deletion.
- After merging the pull request that adds `release.yml`: rerun `tui_repo harbour`, which adds `version` to the ruleset's required
  checks (`check` and `audit` are required from the start) and changes nothing else that is
  already set up. Requiring `flake-ok` stays a choice made by hand (see the ruleset bullet under
  CI).
- For Codecov Test Analytics: install the Codecov GitHub app on this repository and set the
  `CODECOV_TOKEN` secret to its upload token. Until then the upload step logs an error and the
  shards stay green.
- For the test speed chart: under Settings → Pages, set Source to GitHub Actions
  before merging the pull request that adds the `test-speed` job; that creates the
  `github-pages` environment `test-speed-deploy` deploys to. Until then that job fails, without
  failing the run, on every push to `main`, and the README's link to it leads nowhere.
