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
- **Status:** Shipped 19 December 2026: every work item is on `main`. Phase 1 merged as PR #31 (`bd286e0`), Phase 2
  as PR #32 (`5f81e92`), Phase 3 as PR #34 (`2ad2694`). Phase 4 went
  straight onto `main` as `4c88d7b` (6 December 2026, no PR). Phase 5
  merged as PR #38 (`1ffcd2b`, 18 December 2026). Phase 6's 6b
  merged as PR #39 (`46422a8`, 19 December 2026), and 6a (`d9bceb8`) and
  6c (`cfd7ea2`) as PR #40 (`8c94002`, 19 December 2026). Three findings were fixed ahead of it at
  `630d24e`. Every finding's state is in
  [`SECURITY_Aikido_Findings.md`](SECURITY_Aikido_Findings.md).

---

## Actions

*Checked 20 December 2026 at `8c94002`.*

Every phase is on `main`. How each
differs from the design is under
[§ Phase 1 as built](#phase-1-as-built),
[§ Phase 2 as built](#phase-2-as-built),
[§ Phase 3 as built](#phase-3-as-built),
[§ Phase 4 as built](#phase-4-as-built),
[§ Phase 5 as built](#phase-5-as-built) and
[§ Phase 6 as built](#phase-6-as-built). Only the Aikido bookkeeping in
items 5 and 7 is left.

1. ~~**Commit Phase 2.**~~ Merged as PR #32 (`5f81e92`).
2. ~~**Commit Phase 3.**~~ Merged as PR #34 (`2ad2694`). Item 3e done in
   Aikido on 6 December 2026.
3. ~~**Commit Phase 4.**~~ On `main` as `4c88d7b`, committed directly
   with no PR.
4. ~~**Commit Phase 5.**~~ Merged as PR #38 (`1ffcd2b`). 5e done on
   19 December 2026: 1156678557 and 1156678505 are snoozed in Aikido until
   19 March 2027, citing PR #38. EPIC-30 is unblocked.
5. ~~**Commit 6b**~~, the site seal: merged as PR #39 (`46422a8`)
   ([§ Phase 6 as built](#phase-6-as-built)). 1156678481 is resolved in
   Aikido (recorded 24 December 2026).
6. ~~**Merge 6a and 6c**~~, the hostile-book fixture (`d9bceb8`) and
   `SECURITY.md` (`cfd7ea2`): merged as PR #40 (`8c94002`). The EPIC is
   closed.
7. **Aikido:** pentest findings do not close on a rescan. Once a phase is
   on `main`, resolve its findings by hand in Aikido, citing the commit. As
   of 6 December 2026 the findings fixed at `630d24e` and in Phases 1–2 are
   resolved. Nine fixed findings are not yet, and Aikido still lists them
   open: Phase 3's five (1156678547, 1156678535, 1156678545, 1156678555,
   and SAST 1155714228), citing `04cbc81`, and Phase 4's four (1156678498,
   1156678519, 1156678484, 1156678488), citing `4c88d7b`. The Aikido MCP
   tools can ignore or snooze an issue but not resolve it, so this is done
   in the Aikido UI. SAST 1155714228 may come back on a rescan, since
   `Command::new` stays; if it does, ignore it citing 3a.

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
- **The sandbox runner.** Phase 5 adds the `Runner` seam and a host runner.
  The sandbox that plugs into it is EPIC-30, because it is bigger than the
  rest of Phase 5: it needs a tool on macOS, the toolchain inside, a cache per
  trust domain, and recorded output that does not drift (see Q2).
- **Windows.** Every no-follow primitive here is the Unix one. Windows keeps
  today's lexical checks.

---

## Status

| Component | Status |
|---|---|
| `.git` refused, repo names plain, `reveal="never"` prose hidden | **Complete** (`630d24e`) |
| Phase 0: decisions Q1–Q3 | **Complete** (28 November 2026) |
| Phase 1: `BookPath` resolver and `BookTree` walker | **Complete** (`bd286e0`, PR #31) |
| Phase 2: `Scratch`, private per-run directories | **Complete** (`5f81e92`, PR #32) |
| Phase 3: `ChildEnv` and push isolation | **Complete** (`2ad2694`, PR #34) |
| Phase 4: `Shown`, terminal-safe display | **Complete** (`4c88d7b`, no PR) |
| Phase 5: `Runner` seam; remote-ref execution is opt-in | **Complete** (`1ffcd2b`, PR #38; 5e 19 December 2026) |
| Phase 6: hostile-book fixture, publication digest | **Complete**: 6b as PR #39 (`46422a8`); 6a (`d9bceb8`) and 6c (`cfd7ea2`) as PR #40 (`8c94002`) |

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

- A path a book names is resolved against the book root. If any component
  is a symlink, bower refuses the path, wherever the link points (Q1). If the
  result is outside the root, bower refuses it, whatever the path's spelling.
- A directory walk never follows a symlink. A symlink it meets is an error
  that names the link.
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
    /// `check_path`'s spelling rules, then `symlink_metadata` on each
    /// component below `root`: a symlink anywhere is refused (Q1). A missing
    /// path is `NotFound`, not a refusal.
    pub fn resolve(root: &Path, rel: &str) -> std::io::Result<Self>;
    pub fn read(&self) -> std::io::Result<Vec<u8>>;
    pub fn path(&self) -> &Path;
}
```

`BookFile::read` becomes `BookPath::resolve(root, rel)?.read()`. Its doc
comment (`materialize.rs:22-27`) stops promising that "a link that stays
inside the book is followed", and the test that pins that behaviour is
inverted. On Unix, `read` opens the file with `O_NOFOLLOW` and checks
`fstat` against the device and inode that `resolve` saw. That closes the
check-then-use race (1156678536) on the last component without `openat2`,
which only exists on Linux. A directory swapped for a link between `resolve`
and `read` is the remaining gap; it needs a local attacker who can write
inside the book, and this EPIC accepts it.

Refusing every link is simpler than following the ones that stay inside the
book: there is no canonicalization to get right, and no "inside" to define.
On 28 November 2026, git tracked no symlink in this repo
(`git ls-files -s`, mode `120000`), so no book here breaks.

### `BookTree`: one walker

```rust
/// A directory walk that never follows a symlink.
pub struct BookTree;

impl BookTree {
    /// Every regular file under `root`, relative to it, sorted. Any symlink
    /// is an error that names it (Q1). Hidden entries are skipped only when
    /// `skip_dot` is set.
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
    /// Kept from the parent (Q3). `LC_*` matches by prefix.
    pub const KEEP: &[&str] = &[
        "PATH", "HOME", "USER", "LANG", "LC_*", "TERM", "TMPDIR",
        "RUSTUP_HOME", "CARGO_HOME",
    ];

    /// `env_clear()`, then `KEEP` from the parent, then the repo's
    /// `[repos.X] env` names from the parent, then `extra`.
    pub fn apply(cmd: &mut Command, keep_also: &[String], extra: &[(&str, &str)]);
}
```

`[repos.X] env = ["DATABASE_URL"]` lists names, not values. A book says
which of the operator's variables it needs, and the operator's shell
supplies them. The book never carries a secret. `CARGO_HOME` stays even
though it holds registry credentials: without it cargo re-downloads every
crate, and its tokens matter only to `cargo publish`, which no book runs.

It is used by `Verifier` (`verify.rs:515`). It does not go into
`bower-core`, because the kernel spawns nothing, so `bower-follow` cannot use
it: that crate depends on `bower-core` alone (`bower-follow/Cargo.toml:14`,
held by `make follow-light`). It does not need to. `bower-follow check` is a
reader running the commands of a repo they cloned, on their own machine,
which is the same trust as their typing `cargo test`.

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

### `Runner`: where book code runs

Q2 was decided on 28 November 2026: a sandbox, built as its own EPIC. This
EPIC builds the seam the sandbox plugs into, and a stopgap until it exists.

```rust
/// Runs one book-controlled command against a materialized tree.
pub trait Runner {
    fn run(&self, cmd: &BookCommand, tree: &Path, timeout: Duration)
        -> std::io::Result<RunOutput>;
}

/// Today's behaviour: a child process on this machine, with `ChildEnv`
/// and its own process group.
pub struct HostRunner;
```

`BookCommand` is the program and its arguments, split as `verify.rs:515`
already splits them. `RunOutput` is what the verifier already gets back:
status, combined output, timed-out. The trait is the one seam every place
that runs book code goes through: `Verifier` and `branch-report`, which is
all of them inside `bower`. `bower-follow check` stays outside, for
the reason given under `ChildEnv`. EPIC-30 adds `SandboxRunner`.

Until EPIC-30 ships, `branch-report` and `bin/check-branches` refuse to run
anything from a fetched ref unless the operator passes `--run-fetched-code`
(or sets `CHECK_BRANCHES_RUN=1`), and `--help` says what that means. Without
the flag they still report each ref's plan, lock and drift, which runs
nothing. Once `SandboxRunner` exists, the flag selects `HostRunner`
explicitly and the sandbox becomes the default for fetched refs.

What EPIC-30 has to settle, recorded here so it starts from them:

1. **macOS has no usable built-in sandbox.** `sandbox-exec` is deprecated,
   so it needs Podman, Docker or colima. Linux has bubblewrap or rootless
   Podman. CI runners are already throwaway VMs.
2. **The toolchain inside.** Fetch outside the sandbox (`cargo fetch` and
   `rustup toolchain install` run none of the ref's code), then run `check`
   and `verify` inside with no network.
3. **Caches per trust domain.** The `target-*` cache (`verify.rs:942`) must
   not be shared between refs, or one branch can plant artifacts another
   then uses.
4. **Recorded output must not drift.** Mount the tree at its host path, so
   `verify --record` (EPIC-11) writes the same bytes inside as outside.
5. **Scope.** `bower verify` on a contributor's PR runs untrusted code too,
   so the sandbox should become a choice for `verify`, not only for
   `branch-report`.

---

## Work Items

### Phase 0 — Decisions

All three were decided on 28 November 2026.

- [x] **0a.** Q1, symlinks in a book: **refused**, every one, wherever it
  points. Lands in 1a, with `BookFile`'s doc comment (`materialize.rs:22`).
- [x] **0b.** Q2, fetched refs: **a sandbox**, as EPIC-30. This EPIC builds
  the `Runner` seam and an opt-in flag as the stopgap (Phase 5).
- [x] **0c.** Q3, the child environment: **the proposed allowlist** —
  `PATH`, `HOME`, `USER`, `LANG`, `LC_*`, `TERM`, `TMPDIR`, `RUSTUP_HOME`,
  `CARGO_HOME`, plus the names `[repos.X] env` (a new key) lists.

### Phase 1 — `BookPath` and `BookTree`

- [x] **1a.** `BookPath::resolve` and `read`, with `BookFile::read` delegating
  to them (`materialize.rs:33`). Tests: a link inside the book is refused
  (the existing test that says it is followed is inverted), a link out of the
  book is refused, a symlinked parent directory is refused, and a file
  swapped for a link between `resolve` and `read` is refused.
- [x] **1b.** `BookTree::files`. Tests: a file link, a directory link and a
  link cycle are each an error naming the link, and a dotfile is skipped
  only with `skip_dot` set.
- [x] **1c.** `read_dir_recursive` uses `BookTree` (`materialize.rs:77`).
  Test: a `branch-report` tree containing a cycle returns an error instead of
  hanging (1156678506).
- [x] **1d.** `Publish::collect_assets_into` uses `BookTree`
  (`publish.rs:1315`) (1156678533, 1156678541).
- [x] **1e.** `PushPlan::collect_assets` resolves `assets` with `BookPath`
  and lists it with `BookTree` (`push.rs:702`) (1156678526).
- [x] **1f.** The repo template read resolves with `BookPath`
  (`replay.rs:359`) (1156678544).
- [x] **1g.** Cover artwork and `template.typ` are read through `BookPath`
  (`publish.rs:798`, `main.rs:1288`) (1156678512, 1156678515).
- [x] **1h.** The chapter read at `loader.rs:205` uses `BookPath`
  (1156678525). `suggest` uses `BookTree` (`loader.rs:229`) (1156678507).
- [x] **1i.** `verify --record` resolves each chapter's parent with
  `BookPath` before staging (`record.rs:98`) (1156678486).
- [x] **1j.** `cargo test --workspace` and `make lint docs` are green.

### Phase 1 as built

Recorded 28 November 2026, before merge. Where the code differs from the
design above:

1. **One check covers the preprocessor too.** `BookLoader::refuse_links`
   walks `src/` and `theme/` with `BookTree` and refuses any link
   (`LoadError::Link`). `load` runs it first, and `with_assets` runs it too,
   because the mdBook preprocessor calls `with_assets`, not `load`
   (`bower/src/mdbook_bower.rs:97`). This was not in the design, and it is
   what stops mdBook copying a linked file into the HTML site.
2. **`BookPath::read` compares device and inode** instead of opening with
   `O_NOFOLLOW`. It needs only `std`, and catches a file swapped for a link
   after `resolve`. `BookPath::read_listed` does the same for a path a walk
   listed.
3. **The publish asset walk records a link instead of skipping it.**
   `collect_assets_into` stopped following links (`DirEntry::file_type`), and
   lists a link as an asset, so `AssetSource::read` and `copy_assets` refuse
   it by name. `copy_assets` now reads and writes instead of `fs::copy`,
   which follows links.
4. **Release assets stay top-level only.** `PushPlan::collect_assets` keeps
   its own `read_dir`, now refusing a link with a release asset's name.
   `PushPlan::assets_dir` resolves `assets` through `BookPath`.
5. **One template read.** `Materialize::template` replaces the three copies
   in `replay.rs`, `verify.rs` and `repl.rs`.
6. **`read_dir_recursive` refuses links everywhere it is used,** including
   `bower status`'s read of the output repo and `branch-report`'s fetched
   tree, which are not book directories. Neither ever holds a link that
   bower wrote.

Tests: 14 in `materialize.rs`, 2 in `loader.rs`, 1 each in `publish.rs`
(assets, cover), `push.rs` (2) and `record.rs`, and 3 CLI tests in
`bower/tests/traversal.rs`. Two existing tests were inverted or reworded:
`loader__refuses_a_copy_src_symlinked_inside_the_book` and
`find__a_hand_symlinked_out_of_the_book_is_refused`.

### Phase 2 — `Scratch`

All six implemented on 29 November 2026; see
[§ Phase 2 as built](#phase-2-as-built).

- [x] **2a.** `Scratch`, lifted from `ForgeCli::stage_site`
  (`forge.rs:1223`), which then uses it.
- [x] **2b.** `Verifier::default_work_dir` returns a `Scratch`, and the cargo
  target cache moves to the per-user cache directory (`verify.rs:615`)
  (1156678504, 1156678546, 1156678491).
- [x] **2c.** `bin/check-branches` uses `mktemp -d` unless
  `CHECK_BRANCHES_DIR` is set (`bin/check-branches:59-60`) (1156678549).
- [x] **2d.** `.cover.svg` and `cover.svg` are written inside the run's
  `Scratch`, or with `create_new` (`publish.rs:427,680`) (1156678490).
- [x] **2e.** The record staging file is created with `create_new(true)` and
  mode `0600`, and its final mode is set before the rename (`record.rs:142`)
  (1156678497).
- [x] **2f.** `--help` for `--work` (verify, branch-report) says that an
  explicit directory is the caller's to secure (1156678500).

### Phase 2 as built

Recorded 29 November 2026, before commit. Where the code differs from the
design above:

1. **`Scratch` and `UserCache` live in `bower/src/scratch.rs`,** not in
   `verify.rs`. `ForgeCli::stage_site` and `examples/decon_repl.rs` (named
   in 1156678504) use `Scratch` too.
2. **`Verifier` gains `cache_dir`** for the `target-N` directories, so the
   trees and the cargo cache can live apart. `default_work_dir` is gone;
   `main.rs` (`Cli::with_verify_work`) makes a `Scratch` for the trees and
   asks `UserCache` for `verify/<book>`. An explicit `--work` holds both, as
   before.
3. **The cache owner check needs no `libc`.** `UserCache` compares a
   directory's uid with that of an anonymous `tempfile::tempfile()`. If the
   cache is unusable, `verify` warns and builds cold in the scratch.
4. **The REPL build moved too.** `Repl::modules_for` built under
   `default_work_dir(book)/repl`, the same predictable path; it now uses
   `UserCache::dir(["repl", <book>])`.
5. **A defaulted scratch is kept after a failure,** with its path printed,
   as `branch-report` already does; `bin/check-branches` does the same.
6. **The cover is written to a `NamedTempFile` and renamed over the target**
   (2d), not with `create_new`, because `.cover.svg` is expected to exist
   from the previous run. A rename replaces a planted link.
7. **`--help` only, for an explicit `--work`** (2f), as Scope says.
   `branch-report`'s existing ownership check on `scratch_bare` is
   unchanged.

Tests: 6 in `scratch.rs`, `cover_write__replaces_a_planted_symlink_instead_of_writing_through_it`
in `publish.rs`, and `record__staging_file_is_never_world_readable` and
`record__refuses_a_link_at_the_staging_name_and_leaves_it` in `record.rs`.
The three were each seen failing on the old code. The two
`default_work_dir__*` tests in `verify.rs` went with the function;
`book_key__two_books_two_keys` keeps the second one's claim.

### Phase 3 — Child processes

- [x] **3a.** `ChildEnv` with the Q3 allowlist, used by `verify.rs:515`.
  Tests: a sentinel variable set in the parent
  is absent from a book command's output, and present once `[repos.X] env`
  names it (1156678547, 1155714228).
- [x] **3a′.** `[repos.X] env` in `bower.toml` (`config.rs`, `WireRepo`):
  a list of variable names. A name holding `=` or a NUL is a load error.
- [x] **3b.** `git push` runs with `--no-verify` and `core.hooksPath=/dev/null`
  (`forge.rs:1428`, `forge.rs:1528`). Test: a `pre-push` hook planted in the
  output repo does not run (1156678535).
- [x] **3c.** The reader thread's `join` is bounded after a kill
  (`verify.rs:567-570`). Test: a command that forks a daemon holding the
  pipe still returns by the timeout plus a grace period (1156678545).
- [x] **3d.** `branch-report` limits: refs per remote, extracted bytes and
  files per ref, and one deadline for the whole run (1156678555).
- [x] **3e.** Ignore two SAST findings in Aikido, with this item as the
  reason: 1155714190 (`tool_present` runs a constant name) and 1242969051
  (`bower-follow` runs a reader's own clone; see `ChildEnv`). Ignored on
  6 December 2026; both callers were re-read first, and `Publish::need`
  still passes only `pandoc`, `mdbook` and `typst`.

### Phase 3 as built

Built 6 December 2026, merged as PR #34 (`04cbc81`). `cargo test --workspace` passes 1144 tests, up from
1127. `make lint docs`, `make slow` and `make ship-hello` are green, and
`ship-hello` reports no drift.

- **`ChildEnv` is its own module,** `bower/src/child_env.rs`, not part of
  `verify.rs`, so Phase 5's `HostRunner` can use it. `apply(cmd)` clears the
  environment and puts back `KEEP` from the parent. The design gave it
  `keep_also` and `extra` arguments; instead, `Verifier::step_env` resolves
  the repo's `env` names into the same list as bower's own settings, with
  the named ones first so that bower's own win.
  `env_remove("RUSTUP_TOOLCHAIN")` is gone, since the clear covers it.
- **The sentinel is `CARGO_PKG_NAME`.** Cargo sets it in every test process,
  and it is not on `KEEP`. Setting a variable from the test would need
  `unsafe`, so the test does not.
- **An empty `env` name is an error too,** along with `=` and NUL.
- **Push isolation is in `ForgeCli::git_in`.** `ForgeCli::isolated` rewrites
  a `push` there, so all four push sites are covered and the argument
  builders' tests are unchanged. A second test plants the hook under a
  `core.hooksPath` the repository's own config sets.
- **The bounded join covers a command that finished too,** not only a
  killed one. Today's honest behaviour is kept: a finished command's
  output is read until its own deadline. After a kill, `verify` reads for
  `OUTPUT_GRACE` (two seconds) more. Output cut off this way ends with a
  `bower:` line, and its success is not changed. A stdin feeder still
  blocked is left to end with its pipe instead of being joined. The test's
  daemon is `perl -MPOSIX -e 'POSIX::setsid(); …'`, because macOS has no
  `setsid` command.
- **Limits are constants:** `Limits::DEFAULT` allows 200 refs per remote,
  50,000 files and 512 MiB per tree, and 4 hours per run, with no flag
  yet. Refs past the limit are counted in `BranchReport::unchecked`, which
  fails the report, and are never listed as rows. Size is read with
  `git ls-tree -r -l` before `git archive` runs. The deadline is shared by
  every repo in one `run_branch_report`, and each command's timeout is
  capped at what is left of it.
- **Not bounded:** `git fetch` itself. A remote can still serve a huge pack
  or a slow one. The deadline is checked before each fetch, not during it.
- **Follow-up, 6 December 2026: hooks off was not enough.** Checking the
  fix against Aikido's remediation for 1156678535 found that the output
  repository's own `.git/config` still acted on a push: `core.sshCommand`
  ran a planted command, and `url.*.insteadOf` sent the push to another
  bare repository. Git has no switch for the repository's config, so
  `ForgeCli::git_in` now reads it first (`git config --local --no-includes
  --list -z`, which runs nothing) and refuses the repository if any key is
  not on `ForgeCli::INIT_KEYS`, the keys `git init` and `gix::init` write.
  The operator's own global and system config still apply, since a push to
  GitHub needs their credential helper. The old hooks-path test now expects
  the refusal.
- **Follow-up, 6 December 2026: captured output is capped.** Aikido's
  remediation for 1156678555 names captured stdout and stderr. `Program`
  kept everything a command printed until its timeout. It now keeps 16 MiB
  (`OUTPUT_LIMIT`), reads and drops the rest, and adds a `bower:` line.
  `git fetch` is still not bounded.
- **The 3d tests first failed to compile,** not on an assertion: the API
  they call did not exist yet. The 3a, 3b and 3c tests were each seen
  failing on an assertion: the variable leaked, the hook ran, and the run
  hung for 20 s.

### Phase 4 — `Shown`

- [x] **4a.** `Shown` in `bower/src/display.rs`, with tests for LF, CR, ESC,
  an OSC sequence, and plain text unchanged.
- [x] **4b.** Used in `StatusReport::diff`/`list` (`status.rs:458,469`), the
  `OpenPr` display (`schedule.rs:139`), `LoadError`'s link, suggestion,
  asset and title fields (`loader.rs:59`), and the marker message
  (`push.rs:225`) (1156678498, 1156678519, 1156678484, 1156678488).

### Phase 4 as built

Built 6 December 2026 and committed to `main` as `4c88d7b`. `cargo test --workspace` passes 1157 tests, up from
1148. `make lint docs` is green, and `make ship-hello` reports every claim
holding and no drift, so honest output is unchanged.

- **What is escaped:** every `char::is_control` character, which is the C0
  controls, DEL, and the C1 controls U+0080–U+009F. The design named C0,
  DEL and ESC; C1 is added because some terminals read U+009B as CSI. `\n`,
  `\r` and `\t` print as those escapes, other ASCII controls as `\xNN`, and
  C1 as `\u{NN}`. A tab is escaped too: it is harmless to the terminal but
  can shift a report's columns.
- **What is not:** a backslash. So `a\nb` typed literally and a real
  newline print the same. That is ambiguous to read, but it is not a
  terminal command, and escaping it would change honest text. Unicode
  bidirectional overrides (U+202E and kin) and line separators (U+2028) are
  not controls and pass through; recorded as debt.
- **More sites than the design named,** each one also book- or
  remote-controlled: `bower status`'s site digests, `Move::Branch`,
  `EditPr`'s branch, `PrAction::NotOpened`'s reason, and every `LoadError`
  reason and `PartError` it wraps. `PartError` lives in `bower-core`, which
  prints nothing, so `LoadError` escapes its text rather than the kernel
  learning about terminals.
- **The marker** is escaped where it becomes a message,
  `PushPlan::marker_verdict`. It is the only place a remote's marker text
  is printed; Aikido filed 1156678488 against `main.rs`, which prints that
  message.
- **Tests:** 5 in `display.rs`, and one per finding in `status.rs`,
  `schedule.rs`, `loader.rs` and `push.rs`. The four were seen failing with
  `Shown` printing its text raw.

### Phase 5 — The `Runner` seam and the stopgap

- [x] **5a.** The `Runner` trait and `HostRunner`, carved out of
  `Verifier`'s spawn code (`verify.rs:510-570`) with `ChildEnv` (3a) and the
  bounded join (3c) inside. `Verifier` and `branch-report` take a
  `&dyn Runner`. No behaviour changes; the existing verify
  tests are the proof.
- [x] **5b.** `branch-report --run-fetched-code`. Without it, fetched refs
  get plan, lock and drift only. Test: without the flag, a ref whose `check`
  writes a sentinel file leaves no file (1156678557).
- [x] **5c.** `bin/check-branches` refuses `--remote` without
  `CHECK_BRANCHES_RUN=1` (1156678505).
- [x] **5d.** `make branch-report-*` targets pass the flag, because their
  remotes are the operator's own.
- [x] **5e.** Ignore nothing in Aikido for 1156678557 and 1156678505 until
  EPIC-30 ships. Snooze them with the reason "stopgap in EPIC-29 Phase 5;
  sandbox in EPIC-30".

### Phase 5 as built

Built 18 December 2026, merged as PR #38 (`1ffcd2b`). `cargo test --workspace` passes
1168 tests. `make fmt-check lint docs` is green.

- **The seam is `bower/src/runner.rs`.** `HostRunner` is `verify.rs`'s
  old `Program`, moved, with `kill_group`, the output limit and the grace
  period. The trait's shape differs from the design: `run(&self,
  &BookCommand) -> Result<Outcome, VerifyError>`. `BookCommand` holds the
  command line, tree, target directory, environment, timeout and stdin,
  since a REPL transcript feeds its input through the same seam. It returns
  `Outcome`, the type the verifier already judges, and `VerifyError`, since
  a blank command is `EmptyCommand`, not an I/O error. `Runner: Sync`,
  because `verify`'s workers share one.
- **Cargo's nested-workspace message is read above the seam,** in
  `Verifier::run_book`, not in the runner. So a sandbox runner gets the same
  "verifier's fault" diagnosis without repeating it.
- **Three callers, not two.** `Verifier` (a new `runner` field), and
  `Verifier::run_tree` (a new first argument), which serves both
  `branch-report` and `repl_build` (`repl.rs`). `repl_build` passes
  `&HostRunner` directly: it runs the operator's own book at render time.
  Letting the operator choose there is left to EPIC-30.
- **Without the flag, a ref is still fetched.** The design said such a ref
  gets "plan, lock and drift", but `branch-report` never reported those.
  What it does now: the tree is fetched and checked against the limits,
  which runs none of its code, and the row shows the fetched SHA with
  `NOT RUN` in both columns. A line under the table names the flag.
  `BranchOutcome::NotRun` counts as no failure, so the exit code is 0.
- **`--run-fetched-code` is chosen in `main.rs`,** as
  `Option<&dyn Runner>`. `build_report`, `build_report_within` and
  `run_branch_report` take it, and `None` runs nothing. When EPIC-30 ships,
  the default becomes `Some(&SandboxRunner)`.
- **`bin/check-branches`** refuses `--remote` unless `CHECK_BRANCHES_RUN`
  is exactly `1`, before it touches git, and exits 2. Not covered: naming a
  remote branch explicitly (`bin/check-branches origin/x`) still builds it
  without the flag. That is recorded as debt.
- **Tests, each seen failing first:** a recording runner passed to
  `Verifier` sees `check` and `verify` and spawns nothing (it failed to
  compile, since the trait did not exist). A ref whose `check` touches a
  sentinel leaves no file without a runner, and does touch it with one. The
  first version of that test passed for the wrong reason: the sentinel's
  directory did not exist, so `touch` would have failed either way. A
  mutation that falls back to `HostRunner` now fails it. Three tests in
  `bower/tests/check_branches.rs` cover the refusal and the consent.

### Phase 6 — Proof and the publication digest

- [x] **6a.** `bower-testkit`: a hostile-book fixture built at test time
  (links out of the book, a link cycle, a `.git` path, control bytes in a
  `SUMMARY` title, a repo named `..`). `bower build`, `verify`, `status`
  and `publish` each refuse or escape, and nothing outside the scratch
  changes.
- [x] **6b.** The site freshness check compares a digest of the rendered
  tree, recorded at render, not just the marker and file count (1156678481).
- [x] **6c.** `docs/DEFECT_Path_Traversal.md` § Threat model moves to a
  top-level `SECURITY.md`, which names `BookPath`, `BookTree`, `Scratch`,
  `ChildEnv` and `Shown` as the boundaries.

### Phase 6 as built

6a built 19 December 2026, committed as `d9bceb8`, merged as PR #40 (`8c94002`). `cargo test --workspace`
passes 1206 tests, and `make fmt-check lint docs` is green.

- **One trick per book, five books.** A book carrying all five tricks is
  refused at the first, and proves nothing about the other four. So
  `bower_testkit::hostile::Hostile` writes five books, each an honest
  one-chapter book plus one trick, to `<root>/book`, with the file it
  reaches for in `<root>/outside`. The link out is `src/a.png` →
  `outside/secret.txt`; the cycle is `src/loop` → `.`; the `.git` path is
  a directive writing `.git/hooks/pre-commit`, a hook that would touch
  `outside/PWNED`; the control title is an empty part titled with an OSC
  retitle and a colour change; the repo is `[repos.".."]`.
- **The testkit does I/O now, in this module only.** The rest of it still
  hands `bower-core` text. Links and a directory named `..` exist only on
  disk, and the guards they test are in the CLI.
- **An honest twin.** `HostileBook::honest` is the same book with no
  trick, and must pass `build`, `verify` and `status`. The first run
  showed why: the fixture's directive had `repo=plain`, unquoted, so the
  `.git` book was refused by the parser, not by the `.git` rule. The three
  books refused before parsing passed for the right reason by luck.
- **What "nothing changes" means.** Each command runs with `HOME`,
  `XDG_CACHE_HOME` and `TMPDIR` inside the root. `HostileBook::snapshot`
  records every entry under the root, links by their target and never
  followed, before and after; only the command's own `-o` or `--work`
  directory is left out. One allowance: a command may create empty
  directories under `cache/bower`, because `bower status` opens the site
  seals before it knows the book has no site (in `TECHNICAL_DEBT.md`).
- **Refuses or escapes.** Every command refuses every book, naming the
  trick in its error, except `status` and `publish` on the `.git` book.
  Neither replays a repo tree, so there is nothing to refuse, and the test
  holds them only to the snapshot and the output check. No command prints
  a raw control byte; a second test shows the control title arrives
  escaped (`\x1b]0;pwned\x07`), not stripped.
- **The guards predate the test, so it could not fail first.** Four
  mutations stood in for the red run, and the test caught each: no `.git`
  rule in `Materialize::check_path`; a raw part title in
  `LoadError::EmptyPart`; `BookTree::files` skipping links instead of
  refusing them; and `BookConfig` accepting any repo name.

6c built 19 December 2026, committed as `cfd7ea2`, merged as PR #40 (`8c94002`).

- **`SECURITY.md`** at the top level: how to report, the threat model
  (a book, a fetched ref, another local user; the operator trusted), a
  table of the boundaries and the one guard for each, what bower does not
  promise, and how it is proven. It names `BookPath`, `BookTree`,
  `Scratch`, `ChildEnv` and `Shown`, as the item asked, and also
  `Materialize::check_path`, `is_plain_repo_name`, `UserCache`, `Runner`,
  `ForgeCli`'s hookless push and `SiteSeal`, since each is a boundary too.
- **Not promised, said plainly:** a book's commands run on the host with
  the operator's rights (EPIC-30), an explicit `--work` is the caller's,
  a site must be rendered and pushed by one user on one machine, and
  Windows lacks the inode and ownership checks.
- **Reporting** points at GitHub's private vulnerability reporting. Turn
  it on under the repository's Settings → Code security if it is off.
- `DEFECT_Path_Traversal.md` § Threat model now points at `SECURITY.md`;
  the Aikido ledger and the README link to it.

6b built 19 December 2026, merged as PR #39 (`46422a8`). `cargo test --workspace`
passes 1192 tests, and `make fmt-check lint docs`, `cargo deny` and
`make ship-hello` are green. `ship-hello` renders, seals, and plans the
site push as before.

- **The digest is not kept in `.bower-site`.** Anyone who can write the
  site directory can rewrite the marker too, so a digest there would not
  stop the attacker the finding describes. Aikido asked for "protected
  metadata". The seal is recorded in the per-user cache, `<cache>/bower/sites/<SHA-256
  of the site directory's canonical path>`, written `0600`, under
  `UserCache`'s ownership checks (`bower/src/seal.rs`). Decided with the
  maintainer on 19 December 2026.
- **The cost:** a site must be rendered and pushed by the same user on the
  same machine. A site rendered elsewhere, or before seals existed, is
  `SiteDrift::Unsealed` and is refused until it is rendered again. Every
  existing render reports this once.
- **SHA-256, from `sha2` 0.10.** `Publish::digest` is FNV-1a, which can be
  forged. `sha2` shares `digest`, `cfg-if` and `cpufeatures` with the `sha1`
  gix already brings, so it adds one crate. The digest covers each file's
  `/`-separated path, length and bytes, in path order, dot files included.
  `.git` is left out, as `ForgeCli::copy_tree` leaves it out. A symlink
  anywhere is an error.
- **Checked three times.** At render, `Publish::write_and_seal_site`
  seals the directory after the marker files are written. `bower status`
  and `plan_push` compare the directory with its seal (`SiteDrift::Altered`,
  `SiteDrift::Unsealed`); both count as drift and block the push. Last,
  `ForgeCli::stage_site` hashes the staged copy, which is what is pushed
  and which nobody else can write, and refuses unless it matches the digest
  the plan checked (`SitePush::digest`, passed to `Forge::push_tree`). The
  last check closes the window between the plan and the push.
- **`SiteDrift::needs_render`** names the states whose fix is a new
  render. `has_drift` and `bower status`'s fix hint both use it. The hint
  used to fire for `Stale` alone, so an altered site printed "to fix it,
  run:" followed by nothing; `make ship-hello` with a planted file showed
  it.
- **Tests, each seen failing first:** 15 in `seal.rs`; `status.rs`
  (altered, unsealed, `needs_render`); `push.rs` (an altered site blocked,
  an unsealed one blocked, the digest carried); `forge.rs` (a tree changed
  after the check is not staged); `publish.rs` (the seal covers the marker
  files). Two mutations were run: dropping the staging check, and treating
  `Altered` as in sync. The tests caught both.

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
- **Adds** `BookPath`, `BookTree`, `Scratch`, `ChildEnv`, `Shown`, the
  `Runner` trait and `HostRunner`, a `[repos.X] env` key, and a
  `--run-fetched-code` flag.
- **Breaks:** a book containing any symlink, even one that stays inside it.
  A book command that relied on an inherited variable outside the allowlist
  (fix: name it in `[repos.X] env`). `branch-report` against a remote, until
  the operator passes the flag. All three go in the CHANGELOG under Breaking.

## Dependencies

- **Built on:** `DEFECT_Path_Traversal.md` (the first boundary guard);
  EPIC-02 (verification and timeouts); EPIC-05 (push); EPIC-22 (branch
  reports).
- **Blocks:** [EPIC-30](EPIC-30_Sandbox_Runner.md), the sandbox runner, which needs
  the `Runner` seam from Phase 5.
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
   EPIC's decision. The exception is the two remote-ref findings, which stay
   snoozed until EPIC-30 ships (item 5e).
