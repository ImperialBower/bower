# EPIC-22: Book Branch Reports (BXR)

## Summary

- **Builds:** `bower branch-report`, which writes a `BRANCH_REPORT.md` for a
  published book: every branch and tag on its remote, and whether that tree
  still passes the book's own `check` and `verify`.
- **Why:** nothing re-checked a published book's branches after they were
  pushed. `bin/check-branches` knows only bower's own dev branches and plain
  `cargo test`.
- **Shape:** `Forge::remote_heads` names the branches, `fetch_branch_tree`
  exports each tip, `Verifier::run_tree` runs the book's commands under its
  toolchain pin, and each branch gets one row.
- **Proves it:**
  `branch_report__renders_one_row_per_branch_with_a_log_excerpt_on_failure`,
  against `FakeForge`, with no network.
- **Status:** Shipped 25 October 2026: branches in PR #18 (`1479781`), tags in
  PR #19 (`07c75cf`). Work item 7 is open.

---

## Actions

*Checked 17 November 2026 at `b6d9c2b`.*

1. **Finish work item 7.** Only `books/rust4failures/BRANCH_REPORT.md` is
   committed. Run `make branch-report-hello` and `make branch-report-hell`,
   then commit the two reports.
2. **Debt** ([`TECHNICAL_DEBT.md`](TECHNICAL_DEBT.md) § Branch report): the
   report lists tags that no current chapter makes, and it shows a declared
   `compile_fail` or `test_fail` step as `FAIL`, because it does not know a
   step's expected outcome.

---

## Context

Three books publish to one GitHub repo each, declared in their own
`bower.toml` under `[repos.<name>]`:

- `books/hello-playbook/bower.toml` — `github = "abstecker/hello-playbook"`,
  `check = "cargo check"`, `verify = "cargo test"`, `toolchain = "1.95.0"`.
- `books/hellbook/bower.toml` — `github = "abstecker/hellbook"`,
  `check = "cargo check"`, `verify = "make ci"` (the kata's own CI mirror:
  test, clippy, fmt, doc, `RUSTFLAGS=-Dwarnings`), `toolchain = "1.98.1"`.
- `books/rust4failures/bower.toml` — `github = "abstecker/rust4failures"`,
  `check = "cargo check"`, `verify = "cargo test"`, `toolchain = "1.98.1"`.

Branches exist only where a chapter writes a `branch=` directive
(EPIC-09, `docs/EPIC-09_Branches.md`). Today that is:

- `books/hello-playbook/src/ch07-try-it-on-a-branch.md` — `try/shout`
  (`expect="test_fail"`, an experiment left broken on purpose) and
  `feat/greet-many` (merged back to `main`, but the branch ref itself still
  exists after push).
- `books/hellbook/src/p4-0{2..5}-*.md` — `copilot`, `fable`, `gemini`,
  `chatgpt`, one per AI contender's attempt at the kata, each `from="kata"`.
  `copilot` is `expect="test_fail"` on purpose; the others declare no
  `expect`, i.e. "should pass."
- `books/rust4failures/src/*.md` — no `branch=` directive currently. EPIC-09
  notes its `from-char` PR was a slice-2 candidate "book work, not this
  EPIC's" and it is not in the book today; `rust4failures` publishes only
  `main` and `gh-pages`.

Three things already exist that this EPIC reuses rather than re-implements:

1. **Remote branch enumeration.** `Forge::remote_heads(repo)`
   (`bower/src/forge.rs:148`) returns every branch head on a GitHub remote as
   `ref → SHA`, implemented with `git ls-remote --heads` against
   `remote_url(repo)` = `https://github.com/{repo}.git`
   (`bower/src/forge.rs:623,915-927`). `status.rs`'s `expected_branches`
   (`bower/src/replay.rs:431`) is the *local plan's* branch list, compared
   only against a **locally built** directory's loose refs
   (`bower/src/status.rs:174-231`) — never against the remote, and never for
   compile state.
2. **The compile-state engine.** `Verifier::run` (`bower/src/verify.rs:535`)
   already runs a tree's `check` then `verify` command, pins the configured
   toolchain the first time anything asks for it (`step_env`,
   `bower/src/verify.rs:707`, `pins_toolchain`, `bower/src/verify.rs:691`),
   and scrubs machine-specific paths from captured output
   (`scrub_for`, `bower/src/verify.rs:164`). It is wired to a `PlannedStep`
   and an `Expect` (`bower/src/verify.rs:200,627`) — there is no entry point
   that takes "a tree on disk, a check command, a verify command, a
   toolchain" with no step or plan behind it.
3. **A cruder version of the exact loop.** `bin/check-branches` already does
   "for each branch, export the committed tree with `git archive`, build,
   test, report PASS/FAIL" — but only for *this* repo's own branches
   (`git rev-parse --show-toplevel`, local or `origin`), with `cargo build` /
   `cargo test` hardcoded and no toolchain pin, so it cannot answer the
   question for a published book's remote with that book's own referee.

**This EPIC does not:**

- Fix a branch that fails its book's `verify` — that is book content, decided
  per book (e.g. `copilot`'s `expect="test_fail"` is a correct, expected
  failure, not a defect).
- Support any forge but GitHub. `remote_url` (`bower/src/forge.rs:623`) is
  GitHub-shaped, and GitHub's git server has `git-upload-archive` disabled —
  `git archive --remote=<url>` does not work against it (Decision 1 below).
  Adding another forge is out of scope.
- Re-check PR merge state or open/close pull requests — `Forge::pull_requests`
  (`bower/src/forge.rs:156`) and EPIC-09 already own that.
- Gate CI or fail a build on a red branch. This is a report a human reads,
  not an enforcement mechanism; wiring it into a required CI check is a
  follow-on, not this EPIC.
- Touch `bin/check-branches` itself. That script still answers "is bower's
  own dev branch healthy" and keeps doing exactly that.

---

## Status

| Component | Status |
|---|---|
| Remote branch enumeration (`Forge::remote_heads`) | **Complete** (EPIC-05) |
| Compile-state engine, toolchain pin, scrub (`Verifier`) | **Complete** (EPIC-02/EPIC-11) |
| Tree-only entry point for the engine | **Complete** — `Verifier::run_tree` (`bower/src/verify.rs`) |
| Fetch one branch's tip tree | **Complete** — `fetch_branch_tree` (`bower/src/branch_report.rs:394`), not a `Forge` method |
| `bower branch-report` subcommand | **Complete** — `Command::BranchReport` (`bower/src/main.rs:157`) |
| `BRANCH_REPORT.md` renderer | **Complete** — golden at `bower/src/branch_report.rs:2004` |
| Per-book Makefile target (`branch-report-hello`, `-failures`, `-hell`) | **Complete** — `Makefile:131`, `:212`, `:264` |
| Tags in the report (added after filing) | **Complete** — PR #19 (`07c75cf`) |
| `BRANCH_REPORT.md` committed for each of the three books | **Partial** — `rust4failures` only; `hello-playbook` and `hellbook` have none |

Rows checked against the code on 17 November 2026 at `b6d9c2b`. Until then
this table still said Planned.

---

## Goals

- Give every published book a **`BRANCH_REPORT.md`** at its root, naming
  every branch on its GitHub remote, each branch's tip SHA, and whether that
  tree's `check` and `verify` commands passed.
- Reuse the book's own referee, not a generic one: `hellbook` gets `make ci`,
  not `cargo test`, because that is the whole point of the kata.
- Make the report **re-runnable and honest about staleness**: it names the
  SHA it tested and the time it ran, so a stale report is visibly stale
  rather than silently wrong.
- Never mutate the published remote. This is read-only, the same contract
  `status.rs` and `bin/check-branches` already keep.

## Scope

- One report per `[repos.<name>]` table in a book's `bower.toml` — a book
  with one repo gets one report; nothing here assumes exactly one repo per
  book, since `config.rs` already supports several.
- Every branch `Forge::remote_heads` returns for that repo, not just the ones
  a `branch=` directive names — an unexpected branch on the remote (pushed by
  hand, or left by a future chapter) is reported, not silently skipped,
  mirroring `status.rs`'s `unexpected_branches` philosophy
  (`bower/src/status.rs:188-191`).
- `check` runs first; `verify` only runs if `check` passes, exactly as
  `Verifier::run`'s existing `for step in [check, verify]` early-break shape
  (`bin/check-branches`'s own `for step in build test; do … break; done` loop
  is the same rule, independently arrived at).
- A branch whose tree pins its own toolchain (`rust-toolchain.toml`/
  `rust-toolchain` at its root) keeps that pin; one that does not gets the
  book's `toolchain` key — the same rule `pins_toolchain`
  (`bower/src/verify.rs:691`) already encodes for steps.
- `main` is reported too, not treated as implicit — a reader comparing the
  report to the remote should see every ref `git ls-remote --heads` shows.

---

## Design

### Fetching one branch's tip tree without `git archive --remote`

GitHub refuses `git-upload-archive` (`git archive --remote=…` fails against
`github.com`), so the tree has to come from a real fetch, the same way a
clone would, just without checking anything out into a working tree this
repo owns.

`bower/src/branch_report.rs` (new):

```rust
/// Fetch `branch`'s tip tree from `repo`'s remote into `dest`, which is
/// emptied first (`target/` kept, as `bin/check-branches` already does).
/// Never touches this repo's own `.git`: `git fetch` runs against a scratch
/// bare repo under `dest`'s parent, one per remote, reused across branches
/// so a shared-history pack is fetched once rather than once per branch.
pub fn fetch_branch_tree(
    remote: &str,       // "https://github.com/{repo}.git"
    branch: &str,
    scratch_bare: &Path,
    dest: &Path,
) -> Result<ObjectId, BranchReportError>;
```

This is the one genuinely new piece of plumbing. Everything after it is
either `materialize::read_dir_recursive` turning `dest` into `Blobs`
(`bower/src/materialize.rs:44`, already used by `status.rs`'s `repo_drift`)
or the compile-state engine below.

### A tree-only entry point into the compile-state engine

`Verifier::run` is keyed to a `PlannedStep` with an `Expect`
(`bower/src/verify.rs:200,535`). A branch tip has neither — it is not a book
step, and there is no "expected" verdict beyond "declares `expect="test_fail"`
somewhere on the branch, or should pass." Rather than force a branch through
`PlannedStep`, this EPIC adds a narrower function the existing one can share:

```rust
/// Run `check`, then (only if it passes) `verify`, in `tree_dir`, with the
/// toolchain `step_env` would choose for a tree that pins none of its own —
/// the same rule `pins_toolchain` applies to a step's blobs.
pub fn run_tree(
    tree_dir: &Path,
    target_dir: &Path,
    check: &str,
    verify: &str,
    toolchain: Option<&str>,
    timeout: Duration,
) -> TreeOutcome;

pub struct TreeOutcome {
    pub check: Outcome,            // reuse verify::Outcome (verify.rs:51)
    pub verify: Option<Outcome>,   // None if check failed
}
```

`Verifier::run`'s existing body becomes a caller of `run_tree` once the
toolchain/scrub setup is factored out — this is a refactor the EPIC pays for
(Phase 0 Work Item), not a parallel reimplementation left to drift from the
one `Verifier` already has.

### `BranchReport` and its Markdown rendering

```rust
pub struct BranchReport {
    pub repo: String,          // "abstecker/hello-playbook"
    pub generated_at: String,  // RFC 3339, deterministic only in tests
    pub branches: Vec<BranchResult>,
}

pub struct BranchResult {
    pub name: String,
    pub sha: String,
    pub outcome: Result<TreeOutcome, BranchReportError>, // fetch failure, too
}
```

`impl fmt::Display for BranchReport` follows `status.rs`'s own report-as-text
convention (`StatusReport`'s `Display` impl, `bower/src/status.rs` further
down) — one table, PASS/FAIL/ERROR per branch, a log excerpt for anything
that failed. This is what `bower branch-report --out BRANCH_REPORT.md`
writes.

### CLI

A new `Command::BranchReport` variant beside `Status`/`Push`
(`bower/src/main.rs:49-152`):

```rust
/// Fetch every branch on a book's published remote and report its compile
/// state against the book's own check/verify commands. Read-only.
BranchReport {
    #[arg(long)]
    repo: Option<String>,
    #[arg(short, long, default_value = "BRANCH_REPORT.md")]
    out: PathBuf,
    #[arg(long)]
    work: Option<PathBuf>,
},
```

---

## Work Items

> Ticked 17 November 2026 against the code at `b6d9c2b`; the boxes were
> left open when PRs #18 and #19 merged. Item 7 is open: only
> `books/rust4failures/BRANCH_REPORT.md` is committed.


### Phase 0 — Prerequisites

- [x] **0a.** Factor `Verifier::run`'s check-then-verify-with-toolchain body
      into `run_tree` (`bower/src/verify.rs:535`), with `Verifier::run`
      calling it per step. Existing `verify.rs` tests must stay green
      unchanged — this is a refactor, not a behavior change.
- [x] **0b.** `cargo test -p bower verify::` green before touching anything
      new.

### Phase 1 — Remote tree fetch

- [x] **1.** `fetch_branch_tree` in `bower/src/branch_report.rs`, backed by a
      scratch bare repo per remote (`git init --bare`, `git fetch <url>
      <branch>`, `git archive FETCH_HEAD | tar -x`), mirroring
      `bin/check-branches`'s export discipline (empty tree, keep `target/`,
      `tar -m` to defeat cargo's mtime skip).
- [x] **2.** Unit tests against a local bare repo fixture (no network):
      `fetch_branch_tree__exports_the_tips_tree`,
      `fetch_branch_tree__unknown_branch_is_an_error`,
      `fetch_branch_tree__reuses_the_scratch_bare_repo_across_branches`.

### Phase 2 — Report assembly

- [x] **3.** `BranchReport`/`BranchResult`/`run_tree` wiring in
      `bower/src/branch_report.rs`; one `FakeForge`-backed test per outcome:
      pass, `check` fails, `verify` fails, fetch fails, branch has its own
      `rust-toolchain.toml`.
- [x] **4.** `Display for BranchReport` golden test:
      `branch_report__renders_one_row_per_branch_with_a_log_excerpt_on_failure`.

### Phase 3 — CLI and per-book wiring

- [x] **5.** `Command::BranchReport` in `bower/src/main.rs`, reading
      `check`/`verify`/`toolchain`/`github` off `BookConfig`
      (`bower/src/config.rs`) exactly as `Verify`/`Push` already do.
- [x] **6.** Makefile targets `branch-report-hello`, `branch-report-failures`,
      `branch-report-hell` beside the existing `ship-*` targets
      (`Makefile:104,167,214`), each writing into its book's root.
- [ ] **7.** Run each target once for real and commit the resulting
      `BRANCH_REPORT.md` per book, dated and SHA-stamped.

---

## Test Plan

- `fetch_branch_tree__exports_the_tips_tree` — a local bare fixture repo with
  two branches; asserts the exported tree matches that branch's tip, not the
  other branch's.
- `run_tree__verify_only_runs_when_check_passes` — pins the EPIC-02 rule at
  the new entry point, not just at `Verifier::run`.
- `branch_report__a_branch_with_its_own_toolchain_pin_keeps_it` — mirrors
  `verify.rs`'s existing `toolchain__a_tree_pin_wins`
  (`bower/src/verify.rs:1030`) at the branch-report layer.
- `branch_report__an_unreachable_remote_is_reported_not_panicked` — `FakeForge`
  returns `ForgeError::Unreachable`; the report says so per branch, exit code
  is still non-zero, nothing else in the run is skipped.
- `cli__branch_report_never_calls_a_mutating_forge_method` — asserts against
  `FakeForge::calls()` (`bower/src/forge.rs:344`) that only `remote_heads`
  and the new fetch path run; no `push_ref`, no `create`.

## Key Files

| File | Role |
|---|---|
| `bower/src/branch_report.rs` | New: `fetch_branch_tree`, `BranchReport`, `BranchResult` |
| `bower/src/verify.rs` | `run_tree` extracted from `Verifier::run` (Phase 0) |
| `bower/src/forge.rs` | Reused as-is: `remote_heads`, `remote_url`, `FakeForge` |
| `bower/src/materialize.rs` | Reused as-is: `read_dir_recursive`, `Blobs` |
| `bower/src/main.rs` | New `Command::BranchReport` |
| `Makefile` | New `branch-report-*` targets |
| `books/{hellbook,hello-playbook,rust4failures}/BRANCH_REPORT.md` | New, generated |

## Reuse (do NOT recreate)

- `bower/src/forge.rs:148` — `Forge::remote_heads`; do not re-derive a branch
  list from anything else.
- `bower/src/forge.rs:623` — `remote_url`; the one place a GitHub URL is built.
- `bower/src/verify.rs:691,707` — `pins_toolchain`/`step_env`; the one place
  "which toolchain does this tree get" is decided.
- `bower/src/verify.rs:164` — `scrub_for`; do not write a second path-scrubber.
- `bower/src/materialize.rs:44` — `read_dir_recursive`/`Blobs`; do not
  hand-roll a second tree reader.
- `bin/check-branches` — the export-and-build loop shape (empty-but-`target/`,
  `tar -m`, scratch dir outside the workspace) is already solved there; port
  the shape, don't rewrite it from nothing.

## Compatibility

- **Preserves** every existing `bower` subcommand and `bin/check-branches`
  unchanged. **Adds** `bower branch-report` and three new generated files.
  **Breaks** nothing: this is additive and read-only against every remote it
  touches.

## Dependencies

- **Built on:** EPIC-02 (`Verification`, the compile-state engine),
  EPIC-05 (`Push`, the `Forge` trait and `remote_heads`), EPIC-09 (`Branches`,
  the branches this EPIC reports on), EPIC-11 (`Diagnostics`, scrub/toolchain).
- **Related:** EPIC-04 (`Status`), which reports ref drift against a local
  build, not the remote, and not compile state — the two reports answer
  different questions and should stay separate commands.
- **Blocks:** nothing currently planned.

## Verification

```bash
cargo build --workspace
cargo test -p bower branch_report::
cargo test -p bower verify::
cargo clippy --workspace --all-features -- -D warnings
bower --book books/hello-playbook branch-report --out books/hello-playbook/BRANCH_REPORT.md
bower --book books/hellbook branch-report --out books/hellbook/BRANCH_REPORT.md
bower --book books/rust4failures branch-report --out books/rust4failures/BRANCH_REPORT.md
```

Exit criteria:

1. Each of the three `BRANCH_REPORT.md` files names every branch its book's
   GitHub remote actually has (cross-checked against `git ls-remote --heads
   https://github.com/abstecker/<repo>.git`), with a SHA, and a PASS/FAIL per
   `check`/`verify`.
2. `hellbook`'s report runs `make ci` per branch, not `cargo test` — the
   report for `copilot` reads FAIL (expected) and the others read PASS.
3. No test added here touches the network; the live runs above are manual
   and documented as such, not part of `cargo test`.
4. `bin/check-branches` and every existing `bower` subcommand's test suite
   stays green, unchanged.
