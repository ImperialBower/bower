# EPIC-29: Untrusted books (HARDEN)

## Summary

- **Builds:** the guards that make "a book is untrusted input" true for every
  path, directory, child process and terminal line bower handles.
- **Why:** an Aikido pentest (28 November 2026) filed 30 findings against
  `main`. Each one is a place where a hostile book, branch or local user can
  read, write or run something the operator did not intend.
- **Shape:** four shared mechanisms instead of 30 local patches: one book-path
  resolver and walker, one private scratch directory, one child environment,
  and one terminal-safe display.
- **Proves it:** a regression test per finding, each one written to fail
  first, plus the hostile-book fixture in Phase 6 that `make test` builds.
- **Status:** Planned. Three findings fixed ahead of it at `630d24e`, 28
  November 2026.

---

## Actions

*Checked 28 November 2026 at `630d24e`.*

Nothing has started. Decide the three open questions first. Each one changes
the work items that follow it.

1. **Decide Q1, symlinks.** Should a book symlink that resolves inside the book
   still be followed, as `BookFile::read` does today
   (`bower/src/materialize.rs:22-27`)? Or should every symlink be refused?
2. **Decide Q2, remote refs.** Should `branch-report` and
   `bin/check-branches` run code from a fetched ref only behind an explicit
   flag, or only inside a sandbox? See Phase 5.
3. **Decide Q3, the child environment.** Which variables does a book's
   `check` / `verify` command keep? See Phase 3, item 3a.
4. **Then Phase 1 (items 1a–1j)**, the largest group (11 findings).
5. Phases 2–4 do not depend on each other and can ship in any order after
   Phase 1.

---

## Context

### The threat model is already written down

`docs/DEFECT_Path_Traversal.md` § Threat model: *"A book is a repository
people clone in order to contribute to. CI running `bower verify` on a pull
request would have executed this. The tool's entire purpose is processing
books it did not write."* That defect added one guard at the I/O boundary,
`Materialize::check_path` (`bower/src/materialize.rs:120`). This EPIC
applies the same move to every other boundary.

### What already holds

- **Path spelling.** `Materialize::check_path` refuses empty, backslash,
  absolute, drive-prefixed, `..` and (since `630d24e`) `.git` paths. It is
  used by `write_files`, `write_tree_to_disk`, `loader.rs:135,178`,
  `record.rs:98` and `repl.rs:155`.
- **Symlinks on one route.** `BookFile::read` (`materialize.rs:33`)
  canonicalizes and refuses a path that resolves outside the book.
  `ForgeCli::copy_tree` (`forge.rs:1241`) refuses every symlink, using
  `DirEntry::file_type`.
- **Private scratch on two routes.** `bower push` stages the site in a
  random `0700` directory (`forge.rs:1223`). `branch-report` defaults
  `--work` to `fresh_work_dir` (`branch_report.rs:479`).
- **Process groups.** `verify` puts each child in its own process group, so
  a timeout kills everything it started (`verify.rs:535`).

### What does not hold

- **Walkers that follow links:** `read_dir_recursive` (`materialize.rs:77`,
  using `path.is_dir()` and `fs::read`), `Publish::collect_assets_into`
  (`publish.rs:1315`), `PushPlan::collect_assets` (`push.rs:702`, using
  `p.is_file()`), `BookLoader::suggest` (`loader.rs:229`, using
  `path.is_dir()` at `:260`), and the template read
  (`replay.rs:359`).
- **Single reads that follow links:** cover artwork (`publish.rs:798-801`),
  `template.typ` (`main.rs:1288`) and chapter text (`loader.rs:205`).
- **Predictable scratch:** `Verifier::default_work_dir` is
  `$TMPDIR/bower-verify/<book>` (`verify.rs:615-622`); `bin/check-branches`
  uses `$TMPDIR/bower-check-branches` (`bin/check-branches:59-60`); the
  `.cover.svg` and `cover.svg` writes go to fixed names (`publish.rs:427,680`);
  `record.rs:142` writes its staging file with `fs::write`, then sets the mode.
- **Child environment:** a book-controlled command inherits the whole
  environment, minus `RUSTUP_TOOLCHAIN` (`verify.rs:515-523`).
- **Pushing:** `ForgeCli::git_in` (`forge.rs:1528`) runs `git push` in the
  output repository, with that repository's hooks and config.
- **Terminal output:** book- and remote-controlled strings reach `Display`
  unescaped: `StatusReport::diff`/`list` (`status.rs:458,469`), the PR title
  (`schedule.rs:139`), `LoadError` (`loader.rs:59`), and the push marker text
  (`push.rs:208-228`).

### Not in this EPIC

- **The three findings fixed at `630d24e`:** `.git` writes, repo names
  outside `out`, and `reveal="never"` prose. They are recorded under
  [§ Findings](#findings) for completeness.
- **The SAST false positives ignored in Aikido on 28 November 2026**
  (`forge.rs:1243`, `index.hbs` ×3, the wasm-bindgen and figure JS, and
  `check-m7.mjs`).
- **The dependency advisories** (`rand` 0.9 and `heapless` 0.8). They wait
  on `pkcore`, `bowery`, `proptest` and `gix` upstream.
- **A real OS sandbox** for running book code. Phase 5 decides whether
  bower runs a fetched ref at all; building a container runner is a separate
  EPIC, if Q2 asks for one.
- **Windows.** Every no-follow primitive here is the Unix one. Windows keeps
  today's lexical checks.

---

## Status

| Component | Status |
|---|---|
| `.git` refused, repo names plain, `reveal="never"` prose hidden | **Complete** (`630d24e`) |
| Phase 0: decisions Q1–Q3 | Planned |
| Phase 1: `BookPath` resolver and `BookTree` walker | Planned |
| Phase 2: `Scratch`, private per-run directories | Planned |
| Phase 3: `ChildEnv` and push isolation | Planned |
| Phase 4: `Shown`, terminal-safe display | Planned |
| Phase 5: remote-ref execution is opt-in | Planned |
| Phase 6: hostile-book fixture, publication digest | Planned |

---

## Goals

- **One resolver** for every book-relative path a book's configuration or
  `SUMMARY.md` names, and **one walker** for every directory bower reads or
  copies. A finding is fixed by routing its code through them, not by a
  local check.
- **No predictable path** in a shared temp directory that bower writes to
  or deletes.
- **No ambient secret** handed to a command a book wrote.
- **No raw control byte** from a book, branch or remote reaches the
  operator's terminal.
- **Every Aikido finding closed** by a test that names it, or by an ignore
  whose reason points to a decision in this doc.

## Scope

- A path a book names is resolved against the canonical book root. If the
  result is outside the root, bower refuses it, whatever the path's spelling.
- A directory walk never follows a symlink to a directory. A symlinked file
  is read only if Q1 allows it and it resolves inside the root.
- A scratch directory bower creates is new for each run, has a random name
  and mode `0700`, and is created in one step that fails if the path exists.
- A caller-supplied `--work` is the caller's directory. bower does not make
  it safe, and says so in `--help`.
- Book commands keep the exit-code and output semantics of EPIC-11 and the
  timeout of EPIC-02.

---

## Findings

Every Aikido issue on `bower` (main), as filed on 28 November 2026, with its
phase. IDs are Aikido's.

| Aikido ID | Sev | Finding | Where | Phase |
|---|---|---|---|---|
| 1156678556 | 72 | Book installs `.git/hooks` | `materialize.rs` | **Done** `630d24e` |
| 1156678516 | 72 | Repo name deletes outside `out` | `main.rs` | **Done** `630d24e` |
| 1156678493 | 52 | `reveal="never"` leaks prose | `render.rs` | **Done** `630d24e` |
| 1156678526 | 72 | Release assets escape the book | `push.rs:702` | 1 |
| 1156678533 | 71 | Symlinked assets published | `publish.rs:1315` | 1 |
| 1156678544 | 68 | Repo `template` paths escape | `replay.rs:359` | 1 |
| 1156678541 | 68 | Site walkers follow symlinks | `publish.rs`, `forge.rs` | 1 |
| 1156678486 | 67 | `verify --record` writes through a symlinked parent | `record.rs` | 1 |
| 1156678512 | 62 | Symlinked cover artwork | `publish.rs:798` | 1 |
| 1156678525 | 58 | Chapter read follows symlinks | `loader.rs:205` | 1 |
| 1156678536 | 55 | `BookFile::read` check-then-use race | `materialize.rs:33` | 1 |
| 1156678506 | 51 | Symlink cycle hangs `branch-report` | `materialize.rs:77` | 1 |
| 1156678515 | 45 | Symlinked `template.typ` | `main.rs:1288` | 1 |
| 1156678507 | 43 | Chapter suggestions walk symlinks | `loader.rs:229` | 1 |
| 1156678504 | 72 | Predictable verifier workspace | `verify.rs:615` | 2 |
| 1156678546 | 58 | Default scratch path redirectable | `materialize.rs` | 2 |
| 1156678491 | 46 | Scratch readable by other users | `materialize.rs` | 2 |
| 1156678549 | 52 | `check-branches` predictable scratch | `bin/check-branches:60` | 2 |
| 1156678490 | 62 | Cover output paths overwritable | `publish.rs:427,680` | 2 |
| 1156678497 | 43 | Staging file readable before chmod | `record.rs:142` | 2 |
| 1156678500 | 62 | Shared `--work` redirects cleanup | `branch_report.rs` | 2 |
| 1156678547 | 65 | Book commands inherit the environment | `verify.rs:515` | 3 |
| 1156678535 | 72 | Output repo's hooks run on push | `forge.rs:1528` | 3 |
| 1156678545 | 38 | Escaped child blocks past timeout | `verify.rs:567-570` | 3 |
| 1156678555 | 32 | `branch-report` has no resource limits | `branch_report.rs` | 3 |
| 1242969051 | 70 | `Command` built from a string (SAST) | `bower-follow/src/run.rs:47` | 3 |
| 1155714228 | 70 | `Command` built from a string (SAST) | `verify.rs:515` | 3 |
| 1155714190 | 70 | `Command` built from a string (SAST) | `publish.rs:1150` | 3 |
| 1156678498 | 32 | Control bytes in `bower status` | `status.rs:458` | 4 |
| 1156678519 | 30 | Control bytes in PR titles | `schedule.rs:139` | 4 |
| 1156678484 | 28 | Control bytes in `SUMMARY` links | `loader.rs:59` | 4 |
| 1156678488 | 27 | Control bytes in remote marker text | `push.rs:208` | 4 |
| 1156678557 | 80 | `branch-report` runs fetched code | `branch_report.rs` | 5 |
| 1156678505 | 73 | `check-branches` runs fetched code | `bin/check-branches` | 5 |
| 1156678481 | 52 | Site published after a marker-only check | `push.rs` | 6 |

`publish.rs:1150` is `Publish::tool_present`, which runs a constant tool
name with `--version`. It is a false positive, but it closes in Phase 3 with
the other two so the three SAST findings get one answer.

---

## Design

### `BookPath`: one resolver

`bower/src/materialize.rs` (beside `BookFile`):

```rust
/// A path a book named, resolved and confined to the book root.
pub struct BookPath {
    /// Canonical, and under `root`.
    resolved: PathBuf,
    /// As the book spelled it, for messages.
    rel: String,
}

impl BookPath {
    /// `check_path`'s spelling rules, then canonical containment under
    /// `root`. A missing path is `NotFound`, not a refusal.
    pub fn resolve(root: &Path, rel: &str) -> std::io::Result<Self>;
    pub fn read(&self) -> std::io::Result<Vec<u8>>;
    pub fn path(&self) -> &Path;
}
```

`BookFile::read` becomes `BookPath::resolve(root, rel)?.read()`, so it keeps
its tests. On Unix, `read` opens the file with `O_NOFOLLOW` and checks
`fstat` against the resolved path's metadata (same device and inode). That
closes the check-then-use race (1156678536) without `openat2`, which only
exists on Linux. If Q1 says "refuse every symlink", `resolve` refuses before
canonicalizing, and nothing else changes.

### `BookTree`: one walker

```rust
/// A directory walk that never follows a symlink to a directory.
pub struct BookTree;

impl BookTree {
    /// Every regular file under `root`, relative to it, sorted. A symlinked
    /// directory is an error that names it. A symlinked file follows Q1.
    /// Hidden entries are skipped only when `skip_dot` is set.
    pub fn files(root: &Path, skip_dot: bool) -> std::io::Result<Vec<String>>;
}
```

It replaces the five walkers in § Context. It uses `DirEntry::file_type()`,
as `ForgeCli::copy_tree` (`forge.rs:1241`) already does, so a cycle cannot
recur. It is one function, not a callback-driven iterator: every caller
wants the list, and the release-asset caller wants only the top level, so it
filters the list itself.

### `Scratch`: one private directory

```rust
/// A per-run directory: random name, mode 0700, created in one step,
/// removed on drop unless kept.
pub struct Scratch(tempfile::TempDir);

impl Scratch {
    pub fn new(prefix: &str) -> std::io::Result<Self>;
    pub fn path(&self) -> &Path;
    /// Leave the directory behind, for a reader to inspect after a failure.
    pub fn keep(self) -> PathBuf;
}
```

This is `ForgeCli::stage_site` (`forge.rs:1223`) lifted out of the
forge. `Verifier::default_work_dir` stops returning a fixed path. The one
cost is the shared cargo cache: today two runs on one book reuse `target-*`
(`verify.rs:942`). The cache moves to a per-user directory, created `0700`
and owner-checked before use (`$XDG_CACHE_HOME/bower/<book>`, or
`~/Library/Caches` on macOS). Only target directories go there, never trees.

### `ChildEnv`: what a book command sees

```rust
/// The environment a book-controlled command starts with.
pub struct ChildEnv;

impl ChildEnv {
    /// `env_clear()`, then the Q3 allowlist from the parent, then `extra`.
    pub fn apply(cmd: &mut Command, extra: &[(&str, &str)]);
}
```

It is used by `Verifier` (`verify.rs:515`) and by `bower-follow`
(`bower-follow/src/run.rs:47`). It does not go into `bower-core`: the kernel
spawns nothing.

### Push isolation

`ForgeCli::git_in` gains `-c core.hooksPath=/dev/null` for `push`, and
`push` gets `--no-verify`. `GIT_CONFIG_NOSYSTEM=1` stays out, because the
operator's credential helper comes from their global config. This is the
cheap half of 1156678535; the expensive half ("publish only from a freshly
initialized repo") is what `bower build` already does, and the doc comment
should say so.

### `Shown`: terminal-safe display

`bower/src/display.rs` (new):

```rust
/// A book- or remote-controlled string, displayed with C0 controls, DEL and
/// ESC as visible escapes (`\x1b`, `\r`, `\n`).
pub struct Shown<'a>(pub &'a str);

impl fmt::Display for Shown<'_> { /* … */ }
```

Using `{:?}` would also quote the string, which changes every message's
shape. `Shown` changes only the bytes that matter, so existing message tests
keep passing on honest input.

### Remote refs

Phase 5 turns on Q2. The default proposal: `branch-report` and
`bin/check-branches` refuse to run anything fetched unless the operator
passes `--run-fetched-code` (or sets `CHECK_BRANCHES_RUN=1`), and `--help`
says what that flag means. Without it they still report each ref's
plan, lock and drift, which needs no execution.

---

## Work Items

### Phase 0 — Decisions

- [ ] **0a.** Q1, symlinks inside the book: follow (today) or refuse. Record
  the answer in `BookFile`'s doc comment (`materialize.rs:22`).
- [ ] **0b.** Q2, fetched refs: opt-in flag (proposed), sandbox, or
  status quo plus a warning.
- [ ] **0c.** Q3, the child environment allowlist. Proposed: `PATH`, `HOME`,
  `USER`, `LANG`, `LC_*`, `TERM`, `TMPDIR`, `RUSTUP_HOME`, `CARGO_HOME`,
  plus what `[repos.X] env` (a new key) names.

### Phase 1 — `BookPath` and `BookTree`

- [ ] **1a.** `BookPath::resolve` and `read`, with `BookFile::read` delegating
  to them (`materialize.rs:33`). Tests: inside link, outside link, and a
  file swapped for a link between resolve and read.
- [ ] **1b.** `BookTree::files`. Tests: an outside file link, an outside
  directory link, a link cycle, and a dotfile with `skip_dot` set.
- [ ] **1c.** `read_dir_recursive` uses `BookTree` (`materialize.rs:77`).
  Test: a `branch-report` tree containing a cycle returns an error instead of
  hanging (1156678506).
- [ ] **1d.** `Publish::collect_assets_into` uses `BookTree`
  (`publish.rs:1315`) (1156678533, 1156678541).
- [ ] **1e.** `PushPlan::collect_assets` resolves `assets` with `BookPath`
  and lists it with `BookTree` (`push.rs:702`) (1156678526).
- [ ] **1f.** The repo template read resolves with `BookPath`
  (`replay.rs:359`) (1156678544).
- [ ] **1g.** Cover artwork and `template.typ` are read through `BookPath`
  (`publish.rs:798`, `main.rs:1288`) (1156678512, 1156678515).
- [ ] **1h.** The chapter read at `loader.rs:205` uses `BookPath`
  (1156678525). `suggest` uses `BookTree` (`loader.rs:229`) (1156678507).
- [ ] **1i.** `verify --record` resolves each chapter's parent with
  `BookPath` before staging (`record.rs:98`) (1156678486).
- [ ] **1j.** `cargo test --workspace` and `make lint docs` are green.

### Phase 2 — `Scratch`

- [ ] **2a.** `Scratch`, lifted from `ForgeCli::stage_site`
  (`forge.rs:1223`), which then uses it.
- [ ] **2b.** `Verifier::default_work_dir` returns a `Scratch`, and the cargo
  target cache moves to the per-user cache directory (`verify.rs:615`)
  (1156678504, 1156678546, 1156678491).
- [ ] **2c.** `bin/check-branches` uses `mktemp -d` unless
  `CHECK_BRANCHES_DIR` is set (`bin/check-branches:59-60`) (1156678549).
- [ ] **2d.** `.cover.svg` and `cover.svg` are written inside the run's
  `Scratch`, or with `create_new` (`publish.rs:427,680`) (1156678490).
- [ ] **2e.** The record staging file is created with `create_new(true)` and
  mode `0600`, and its final mode is set before the rename (`record.rs:142`)
  (1156678497).
- [ ] **2f.** `--help` for `--work` (verify, branch-report) says that an
  explicit directory is the caller's to secure (1156678500).

### Phase 3 — Child processes

- [ ] **3a.** `ChildEnv` with the Q3 allowlist, used by `verify.rs:515` and
  `bower-follow/src/run.rs:47`. Test: a sentinel variable set in the parent is
  absent from a book command's output (1156678547, 1155714228, 1242969051).
- [ ] **3b.** `git push` runs with `--no-verify` and `core.hooksPath=/dev/null`
  (`forge.rs:1428`, `forge.rs:1528`). Test: a `pre-push` hook planted in the
  output repo does not run (1156678535).
- [ ] **3c.** The reader thread's `join` is bounded after a kill
  (`verify.rs:567-570`). Test: a command that forks a daemon holding the
  pipe still returns by the timeout plus a grace period (1156678545).
- [ ] **3d.** `branch-report` limits: refs per remote, extracted bytes and
  files per ref, and one deadline for the whole run (1156678555).
- [ ] **3e.** Ignore 1155714190 (`tool_present`, a constant name) in Aikido,
  with this item as the reason.

### Phase 4 — `Shown`

- [ ] **4a.** `Shown` in `bower/src/display.rs`, with tests for LF, CR, ESC,
  an OSC sequence, and plain text unchanged.
- [ ] **4b.** Used in `StatusReport::diff`/`list` (`status.rs:458,469`), the
  `OpenPr` display (`schedule.rs:139`), `LoadError`'s link, suggestion,
  asset and title fields (`loader.rs:59`), and the marker message
  (`push.rs:225`) (1156678498, 1156678519, 1156678484, 1156678488).

### Phase 5 — Remote refs

- [ ] **5a.** Per Q2. Proposed: `branch-report --run-fetched-code`, and
  `bin/check-branches` refuses `--remote` without `CHECK_BRANCHES_RUN=1`.
  Without them, the report covers plan, lock and drift only (1156678557,
  1156678505).
- [ ] **5b.** `make branch-report-*` targets pass the flag, because their
  remotes are the operator's own.

### Phase 6 — Proof and the publication digest

- [ ] **6a.** `bower-testkit`: a hostile-book fixture built at test time
  (links out of the book, a link cycle, a `.git` path, control bytes in a
  `SUMMARY` title, a repo named `..`). `bower build`, `verify`, `status`
  and `publish` each refuse or escape, and nothing outside the scratch
  changes.
- [ ] **6b.** The site freshness check compares a digest of the rendered
  tree, recorded at render, not just the marker and file count (1156678481).
- [ ] **6c.** `docs/DEFECT_Path_Traversal.md` § Threat model moves to a
  top-level `SECURITY.md`, which names `BookPath`, `BookTree`, `Scratch`,
  `ChildEnv` and `Shown` as the boundaries.

---

## Test Plan

Each test is written first and seen failing on `main`.

- `book_path__refuses_a_link_out_of_the_book`,
  `book_path__refuses_a_file_swapped_for_a_link_after_resolve`
- `book_tree__refuses_a_directory_link`, `book_tree__a_cycle_is_an_error`
- `collect_assets__refuses_a_link_out_of_the_book` (push and publish)
- `loader__a_chapter_link_out_of_the_book_is_refused`,
  `loader__suggest_does_not_walk_a_directory_link`
- `record__refuses_a_chapter_under_a_symlinked_parent`
- `scratch__is_private_and_fresh` (mode `0700`, two calls give two paths)
- `default_work_dir__is_not_predictable`
- `record__staging_file_is_never_world_readable`
- `child_env__a_book_command_cannot_see_a_parent_secret`
- `push__a_planted_pre_push_hook_does_not_run`
- `run__returns_after_timeout_when_a_daemon_holds_the_pipe`
- `shown__escapes_controls_and_leaves_text_alone`
- `status__a_filename_with_esc_is_shown_escaped`
- `hostile_book__every_command_refuses_or_escapes` (Phase 6)

## Key Files

| File | Role |
|---|---|
| `bower/src/materialize.rs` | `BookPath`, `BookTree`; `read_dir_recursive` |
| `bower/src/publish.rs` | asset walk, cover artwork, cover output |
| `bower/src/push.rs` | release assets, marker message, digest check |
| `bower/src/loader.rs` | chapter read, suggestions, `LoadError` |
| `bower/src/replay.rs` | template read |
| `bower/src/record.rs` | staging file |
| `bower/src/verify.rs` | `ChildEnv`, `Scratch`, bounded join |
| `bower/src/forge.rs` | `Scratch` source; push isolation |
| `bower/src/branch_report.rs` | limits; fetched-code flag |
| `bower/src/display.rs` | `Shown` (new) |
| `bower-follow/src/run.rs` | `ChildEnv` |
| `bin/check-branches` | `mktemp -d`; run flag |
| `bower-testkit/` | hostile-book fixture |

## Reuse (do NOT recreate)

- `Materialize::check_path` (`materialize.rs:120`): the spelling rules
  that `BookPath::resolve` runs first.
- `BookFile::read` (`materialize.rs:33`): the containment check that
  `BookPath` generalizes.
- `ForgeCli::copy_tree` (`forge.rs:1241`): the no-follow walk pattern.
- `ForgeCli::stage_site` (`forge.rs:1223`): the `Scratch` pattern, already
  using `tempfile` with mode `0700`.
- `BranchReport::fresh_work_dir` (`branch_report.rs:479`): the fresh-directory
  retry loop, for when `tempfile` does not fit.
- `Verifier`'s process-group kill (`verify.rs:535`).

## Compatibility

- **Preserves** every honest book's output byte for byte: no rendered page,
  commit or release changes for a book without links out, control bytes or
  odd names. `make ship-hello` (build, verify, render, then report drift) is
  the proof.
- **Adds** `BookPath`, `BookTree`, `Scratch`, `ChildEnv`, `Shown`, a
  `[repos.X] env` key, and a `--run-fetched-code` flag.
- **Breaks:** a book that links outside itself, if Q1 says to refuse links.
  A book command that relied on an inherited variable outside the allowlist.
  `branch-report` against a remote, until the operator passes the flag. All
  three go in the CHANGELOG under Breaking.

## Dependencies

- **Built on:** `DEFECT_Path_Traversal.md` (the first boundary guard);
  EPIC-02 (verification and timeouts); EPIC-05 (push); EPIC-22 (branch
  reports).
- **Blocks:** nothing.
- **Related:** EPIC-14 (`bower-follow` runs the same book commands).

## Verification

```bash
cargo test --workspace
make lint docs
make slow                 # publish and verify lanes, with real tools
make ship-hello           # hello-playbook: no drift, so honest output is unchanged
```

Exit criteria:

1. Every Phase 1–6 test in § Test Plan exists, was seen failing first, and
   passes.
2. `make ship-hello` reports no drift: honest books are unaffected.
3. Aikido, rescanning `main`, lists none of the 32 open findings in
   § Findings. Each one is fixed, or ignored with a reason that names this
   EPIC's decision.
