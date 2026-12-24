# Changelog

## Unreleased

## 0.3.0 - 2026-12-24

Everything since `v0.1.2` (19 September 2026). The 0.2.x versions were never
tagged. Every generated commit names the bower version that made it, so the
next `bower build` gives every commit in a generated repo a new hash, and the
push after it moves the branches and tags. `--runner sandbox` needs
`make sandbox-image` run again.

### Added

- From before this file was started (16 November 2026), in brief:
  - The `bowery` block: a poker table in the page, live in HTML and a still
    in the epub and PDF (EPIC-21).
  - `bower branch-report`: checks every branch and tag on a book's remote
    (EPIC-22).
  - `part="…"`: one file written as several fences (EPIC-24).
  - `repl="…"` and `prompt="…"`: a REPL transcript that `bower verify`
    judges, and a live prompt in HTML (EPIC-25).
  - `home="…"`: a generated home page for a book (EPIC-28 Part A).
  - `output="run"`: records what a step's program prints.
  - `op="copy"`: takes a file from the book instead of from a fence.
  - `show_region_markers`, and the whole file on hover for a partial block.
- `bower::sandbox` (EPIC-30 item 2a): `Engine`, podman or docker.
  `Engine::detect` reads `BOWER_SANDBOX_ENGINE`, else picks the first of
  podman, docker that answers `--version`. An unknown value, or an engine
  that is named but not installed, is a `SandboxError`, never a fallback.
  `Engine::require_image` refuses unless the engine holds
  `bower-sandbox:<version>` (`Engine::image`). It never pulls, and its error
  names `make sandbox-image` and quotes what the engine said.
- `SandboxRunner::run_args` (EPIC-30 item 2b): the `run` arguments for one
  book command, in `Pass::Run` (no network, caches read-only, the tree and
  target mounted at their host paths) or `Pass::Fetch` (network on, caches
  writable, no target). Hardened on both: `--read-only`, `--cap-drop ALL`,
  `no-new-privileges`, memory, CPU and process limits. The command is split
  on whitespace as `HostRunner` splits it, not handed to a shell. Host and
  book variables are forwarded by name only, so no value appears in `ps`.
  Also `Pass`, `Limits`, `SandboxCache` and `SandboxRunner::host_names`.
- `Runner for SandboxRunner` and `SandboxRunner::new` (EPIC-30 item 2c):
  runs a book command in a container with the timeout and output limit
  `HostRunner` has. On timeout it kills the container by name
  (`<engine> kill`), then the client. It refuses an empty command and a
  path `--volume` cannot carry (`SandboxError::UnsafePath`), and reports
  the engine's own failure as `SandboxError::EngineFailed`: exit 125, or
  126 with podman's own message last. Such a start is tried again, up to
  five times, inside the command's timeout.
  Nothing selects it yet; `--runner sandbox` comes in Phase 4.
- `Runner::cargo_home` (EPIC-30 item 2d), a provided method: where cargo's
  home is in a command's output. `verify` scrubs that path to
  `$CARGO_HOME`, so under the sandbox `/opt/cargo` is scrubbed, and on the
  host the host's own cargo home is, as before.
- `SandboxRunner::sweep` (EPIC-30 item 2e): removes the containers a
  crashed bower left, meaning those with the `bower.run` label whose name,
  `bower-<pid>-<n>`, names a process that is gone. Another bower's running containers are kept. Also
  `SandboxRunner::ps_args` and `SandboxRunner::stale`.
- The sandbox's fetch pass (EPIC-30 Phase 3). Before a tree's commands, if
  the tree's manifests are new to this run, `SandboxRunner` installs the
  toolchain and fetches the crates in a container that has the network,
  working on a copy that holds only `Cargo.toml`, `Cargo.lock`, the
  toolchain file rewritten from checked values, and empty `.rs` stubs.
  `bower::sandbox::fetch::ToolchainFile::checked` refuses a `path` key, an
  unknown key, and a channel that is not a release, beta or nightly.
  `FetchCopy::write` builds the copy. `SandboxCache::open` creates the
  per-user `<cache>/bower/sandbox` with its `rustup` and `cargo` homes,
  `0700` and owner-checked. New errors: `SandboxError::ToolchainFile` and
  `SandboxError::FetchFailed`.
- `bower verify --runner host|sandbox` and `BOWER_RUNNER` (EPIC-30 Phase
  4): `sandbox` runs every step's commands in the sandbox. The default
  stays `host`. `--sandbox-image <ref>` on `verify` and `branch-report`
  replaces `bower-sandbox:<version>`; it is never pulled, and `bower.toml`
  cannot set it. Under the sandbox on macOS, `verify --record` warns once
  that recorded output comes from a Linux compiler. Sandboxed runs keep
  their cargo targets apart from host runs (`<cache>/bower/sandbox-verify`,
  or `<work>/sandbox`). Library: `bower::sandbox::RunnerKind`,
  `SandboxRunner::ready` and `refusal`, `Engine::notice`.
- `bower_testkit::hostile::HostileRef` (EPIC-30 Phase 5): four trees whose
  code attacks: a probe that reaches for a host file, a variable and the
  network, a fork bomb, a `rust-toolchain.toml` with a `path`, and a
  `.cargo/config.toml` with a `credential-provider`. `bower/tests/sandbox.rs`
  shows that none gets out of the sandbox, and that hello-playbook verifies
  with the same output under both runners. `make slow` runs both, so it now
  needs podman or docker and `make sandbox-image`.
- `SECURITY.md` gains "Running book code", and the README a `branch-report`
  section (EPIC-30 Phase 6): what each runner allows, what the sandbox does
  not cover, and that CI should verify pull requests with `--runner sandbox`.

- `make sandbox-image` (EPIC-30 Phase 1): builds `sandbox/Dockerfile` as
  `bower-sandbox:<version>` with podman, or docker if podman is absent
  (`BOWER_SANDBOX_ENGINE` picks one). The image is Debian bookworm-slim,
  pinned by digest, with `rustup` 1.29.4 pinned by sha256 for amd64 and
  arm64, and no toolchain. Nothing uses it yet; `--runner sandbox` comes in
  Phase 2. `bin/check-dependencies` lists `podman` as optional, and
  Dependabot bumps the image's base digest.

- `SECURITY.md` (EPIC-29 6c): the threat model, moved from
  `docs/DEFECT_Path_Traversal.md`, with the guard for each boundary, what
  bower does not promise, and how to report a vulnerability.

- `bower_testkit::hostile` (EPIC-29 6a): `Hostile`, five hostile books
  written to disk at test time (a link out of the book, a link cycle, a
  `.git` path, control bytes in a `SUMMARY` title, a repo named `..`), each
  beside a victim directory; `HostileBook::honest`, the same book with no
  trick; and `HostileBook::snapshot`, which records a tree without
  following links. `bower/tests/hostile_book.rs` runs `build`, `verify`,
  `status` and `publish` against each book.

- `bower::seal` (EPIC-29 Phase 6, Aikido 1156678481): `SiteSeal`, a SHA-256
  of every file in a rendered site, recorded at render in the per-user cache
  (`<cache>/bower/sites`, `0600`) and checked by `bower status`, the push
  plan, and the staged copy just before the push. `Sealed` says whether a
  directory matches. `Publish::write_and_seal_site`. `SiteDrift::Altered`,
  `SiteDrift::Unsealed` and `SiteDrift::needs_render`. New dependency:
  `sha2` 0.10.

- `bower::runner` (EPIC-29 Phase 5): the `Runner` trait, the one seam every
  book command inside `bower` runs through (`verify`, `branch-report` and
  `repl_build`), with `BookCommand` and `HostRunner`, today's child process.
  EPIC-30's sandbox will be another `Runner`.
- `bower branch-report --run-fetched-code`. Without it, each ref is fetched
  and listed with its SHA, and its `check` and `verify` show NOT RUN
  (Aikido 1156678557). `BranchOutcome::NotRun` is new. The `make
  branch-report-*` targets pass the flag.
- `bin/check-branches --remote` refuses to run unless `CHECK_BRANCHES_RUN=1`
  (Aikido 1156678505).

- `bower::scratch`: `Scratch`, a per-run directory with a random name, mode
  `0700`, removed on drop unless kept; and `UserCache::dir`, the per-user
  cache (`$XDG_CACHE_HOME/bower`, `~/Library/Caches/bower` on macOS, else
  `~/.cache/bower`), whose directories are created `0700` and refused when
  one is a link, another user's, or open to group or others. `Verifier`
  gains `cache_dir`, where the workers' `target-N` directories go.
- `bower::materialize::BookPath` (`resolve`, `read`, `read_listed`,
  `path`), `BookTree::files`, and `Materialize::template`, the one read of a
  repo's `template` directory that `build`, `verify` and the REPL build share.
  `BookLoader::refuse_links`.
- `.bower/steps` (EPIC-14 Phase 0): every generated repo's final tree carries
  a machine-readable twin of `STEPS.md` — the repo's `check` and `verify`
  commands, its hands-on patterns, and per step its tag, `expect`, line,
  chapter, book URL, which files a hands-on reader is given or writes, and
  its exercise. The final commit's SHA changes once; no earlier SHA moves.
  `bower status` reports a stale manifest like a stale `STEPS.md`.
- `[repos.X.follow] given = ["tests/", "region:tests", …]` in `bower.toml`:
  what a hands-on reader is handed. Defaults to `Cargo.toml`, `Cargo.lock`,
  `tests/`, `benches/` and the region `tests`.
- `bower-core`: `PlannedStep::touches` (each block's file and whether it
  wrote the whole file, a region, or its end); the `follow` module
  (`Manifest`, `RepoHeader`, `HandsOn`, `HandsOnSpec`); the `verdict` module
  (below). `Touch` and `TouchKind` join the prelude.
- `bower-follow` (EPIC-14 Phase 1), a new crate and binary for readers of a
  generated repo. `start [<url> [<dir>]] [--from <step>] [--restart]` clones
  if given a URL, refuses a repo `bower` did not write, a dirty tree, or an
  existing `follow` branch, then branches `follow` at the step (default: the
  first). `where` prints the step, its chapter and book URL, its exercise,
  and the mode. `diff [--stat]` compares the working tree with the step's
  tag, leaving out `STEPS.md` and `.bower/steps` and naming untracked files.
  The position is `.git/bower-follow`, never committed. It shells out to
  `git` and depends on `bower-core` alone; `make follow-light`, part of
  `make lint`, asserts that.
- `bower-follow next` and `check` (EPIC-14 Phase 2). `check` runs the
  manifest's `check`/`verify` in the reader's tree through the kernel's
  `Verdict::judge` — the function `bower verify` uses — including a strict
  exercise's named tests, and exits 0 when the step's claim holds, 1 when it
  does not, 2 when `follow` cannot run. A failure on the book's own tree is
  reported as a toolchain difference. `next [--force] [--no-check]` prints
  the next step's diff, writes the files it changes (exec bit kept, removed
  files removed), refuses by name any file the reader changed unless
  `--force`, moves the position, and runs `check`. `diff` now shows files the
  reader's index has never seen, using a throwaway index; the reader's own
  index is never touched.
- Hands-on and exercises in `bower-follow` (EPIC-14 Phase 3). On an
  exercise step `check` judges the *answer* step (Decision 7), so an
  untouched exercise exits 1. `next` accepts a tree that passes as the
  reader's answer: the position moves and their files stay. A failing
  attempt is taken over only with `--force`. `next --hands-on` writes only
  the next step's given files (`[repos.X.follow] given`), sets the attempt,
  and says when a step is *trivial* (its claim holds before the reader
  writes anything); a step mixing given and held-back writes in one file is
  refused by name. An answer kept hidden with `reveal="never"` is neither
  printed nor written without `next --reveal`, and `diff` never shows it.
- `bower verify --hands-on`: judges each step on the tree a hands-on reader
  starts from and reports it as an exercise, trivial, mixed, reading, or
  unjudged (`expect="none"`). Reports only; it never fails on what it finds.
  `make slow` runs it on the sample book, and the exercise loop with real
  cargo.
- EPIC-14 Phase 4, which completes it:
  - `bower-follow check --at <step>` judges a step with no `start` and no
    state file: what a fork's CI runs.
  - A stale clone — a main-line tag that is not an ancestor of `main`, as a
    rebuilt book leaves it — is reported with the `git fetch --tags --force`
    to run; `bower-follow` fetches nothing. A lost state file is recovered
    from `HEAD`'s tree when a `follow` branch exists.
  - `next` on an EPIC-09 branch walks that branch and stops at its head.
  - `bower follow <args>` execs `bower-follow` (beside `bower`, on `PATH`, or
    `BOWER_FOLLOW`), dispatched before `bower.toml` is read, so it works in a
    generated repository.
  - Every generated `STEPS.md` ends with a "Follow along" section. This
    changes the final commit's tree (already changed once by `.bower/steps`);
    no earlier SHA moves.
- `bower-core`: `HandsOn::attempt` (a step with its tree replaced by the
  hands-on tree). `bower`: `BookConfig::given_for`,
  `Verifier::run_hands_on`, `HandsOnReport`, `HandsOnVerdict`, `HandsOnKind`.
- `bower-core`: `follow::Marker`, the `STEPS.md` marker sentence and its
  inverse. `Trailers::marker_line` and `Trailers::book_named_in` now
  delegate to it; their signatures are unchanged.

- Strict exercises (EPIC-13). Three keys beside `exercise=`:
  - `tests="a,b"` names the tests the reader turns green, on a `test_fail`
    step. `bower verify` upholds the step only when exactly those tests fail,
    each of which ran, and the answer only when each runs and passes. It reads
    libtest's `test … ok|FAILED|ignored` lines. Output with none is `Broken`,
    and a named test that never ran gets a `--no-fail-fast` hint.
  - `solution="step-id"` names the answer when it is not the next step. It
    must descend from the exercise and be `pass`. The box calls it "step NNN",
    not "the next step".
  - `reveal="never"` keeps the answer off every page, while it stays tagged
    and verified. The box gives its tag, a browse link, and
    `git diff <exercise-tag> <solution-tag>`.
  - The box prints "The tests to turn green: …".
  - Commits of a strict exercise carry `Bower-Exercise-Tests` and
    `Bower-Solution`; its answer's carry `Bower-Solves`, and its `STEPS.md` row
    says `· solves: <tag>`. A plain exercise's commits are unchanged.
- `bower-core`: `Reveal`, `Exercise::{tests, named, reveal, strict}`,
  `PlannedStep::solves`, `TreeState::defines_fn`, and eight errors:
  `ExerciseKeyWithoutExercise`, `ExerciseTestsNeedTestFail`,
  `ExerciseTestAbsent`, `SolutionDropsTest`, `SolutionUnknownStep`,
  `SolutionNotAfterExercise`, `SolutionNotGreen`, `SolutionShared`.
- `bower`: `verify::TestResult`, `verify::Role`,
  `Verifier::named_tests_verdict`.
- `hello-playbook`: ch04's exercise names its test, and ch09 ends with an
  exercise whose solution is never printed (steps 031–032).
- Generated back matter (EPIC-12). `<!-- bower index="failures" -->`,
  `index="steps"` and `index="files"` put an index where the author places
  it, in every target. `repo="…"` narrows one to a repo.
  - The failure index lists every `compile_fail` and `test_fail` step, with
    the rustc error codes and failing tests its recorded output shows, then
    the same failures by error code. A failure with no code is listed under
    "No error code".
  - The file index lists every path the book wrote, and the steps that
    created, changed, and deleted it.
  - Rows link the step in the book. They also link the repository at the tag
    when the repo has a `tree` template. In the PDF, each row gives the
    step's page.
  - Lints are keys beside error codes: a lint the recorded output shows at
    `deny` or `forbid` (`clippy::unwrap_used`, `unused_variables`) is listed
    with its failure, and in the "By error code or lint" table.
  - An index over a book where two repos share a step id is refused
    (`IndexSharedStepId`): both steps would get the same anchor.
- `[links] lint`: where a `clippy::` lint links. A cargo repo gets clippy's
  lint index by default (`config::CLIPPY_LINTS`).
- `bower-core`: `IndexKind`, `IndexPlacement`, `BackMatter`, `StepRef`,
  `Failure`, `Evidence`, `FileBiography` and `FileEvent`. Also
  `Chapter::heading`, `Chapter::title`, `Recorded::failure_codes`,
  `Recorded::failing_tests`, `Recorded::failure_lints`, `Recorded::headline`
  and `BackMatter::by_lint`. Four new errors: `IndexConflictingKeys`,
  `IndexDuplicate`, `IndexOnEmptyRepo` and `IndexSharedStepId`.
- `bower`: `backmatter::Indices`.
- `hello-playbook`: `Appendix: back matter`, with all three indices.

- `bower::child_env::ChildEnv` (EPIC-29 Phase 3): the environment a
  book's command starts with. `ChildEnv::KEEP` lists the variables kept
  from the parent, and `apply`, `kept`, `keeps` and `named` use it.
- `env = ["NAME", …]` under `[repos.X]` in `bower.toml`: the operator's
  variables a step's commands may see, by name. `RepoConfig::env`,
  `BookConfig::is_env_name`, `ConfigError::EnvName`.
- `ForgeCli::isolated`: a `push` runs with `-c core.hooksPath=/dev/null`
  and `--no-verify`.
- `ForgeCli::foreign_config`, `ForgeCli::INIT_KEYS` and
  `ForgeError::ForeignConfig`: every git command bower runs in an output or
  staging repository first reads its `.git/config`, and refuses the
  repository if it sets any key `git init` does not write. Hooks off was not
  enough: `core.sshCommand` or `credential.helper` there still ran a
  program on push, and `url.*.insteadOf` sent the push to another remote
  (Aikido 1156678535).
- `bower::branch_report::{Limits, Budget}` and
  `BranchReport::build_report_within`: `branch-report` checks at most 200
  refs per remote. It refuses a tree of more than 50,000 files or 512 MiB
  before extracting it, and runs nothing past four hours for the whole run.
  `BranchReport::unchecked` counts the refs left out, and
  `BranchReport::tree_size` reads `git ls-tree` output.
  `BranchReportError::Deadline` marks a ref reached too late.

### Changed

- `bowery` 0.3 to 0.4 and `pkcore` 0.20 to 0.25.1, together, because the hand
  goes into bowery's `Config`. Rust for Failures vendors the `v0.4.0` browser
  build. In a table a reader plays, the big blind now moves one player per
  hand, so nobody skips it or posts it twice in a row.
- The workspace toolchain and `rust-version` go from 1.99.0 to 1.100.1, which
  pkcore needs. Each book keeps its own compiler pin.

- `gix` 0.87 to 0.91, for GHSA-q54r-jf2p-rfr2 and the advisories in
  `gix-fs`, `gix-commitgraph` and `gix-mailmap`. `heapless` 0.8 leaves the
  tree with it. Built repositories are byte-identical: every ref of
  hello-playbook has the hash it had.

- `bower verify` stops reading a command's output once the command is over:
  at most two seconds after a timeout kills it, or after its deadline if it
  finished. A daemon that left the process group used to hold the pipe and
  block `verify` until the daemon exited. Output cut off this way ends with
  a `bower:` line that says so.
- `bower verify` keeps at most 16 MiB of a command's output. The rest is
  read and dropped, and a `bower:` line says so (Aikido 1156678555).

- In the epub and the PDF, a step's anchor is a pandoc span
  (`[]{#step-<id>}`) instead of `<a id="step-<id>">`. Pandoc's Typst writer
  dropped the raw HTML, so the PDF had no step labels to link to. The HTML is
  unchanged.

### Breaking

- The Rust toolchain needed is 1.100.1; `v0.1.2` needed 1.98.1.
- `bower branch-report` runs each fetched ref's `check` and `verify` in
  the sandbox by default (EPIC-30 4b). With no podman or docker, or no
  `bower-sandbox` image, it refuses and names `make sandbox-image` and
  `--run-fetched-code`. `--run-fetched-code` still runs them on this
  machine. `make branch-report-hello` now runs sandboxed.
- `VerifyError` has a new variant, `Sandbox(SandboxError)` (EPIC-30 2c).
  A `match` on `VerifyError` with no wildcard arm needs one more arm.
- `bower push` refuses a site whose files changed since bower rendered it,
  or that has no seal for this user on this machine: rendered elsewhere, or
  before this release. Every existing site needs one more `bower publish
  --target html` before it can be pushed.
- `StatusReport::site_drift` and `PushPlan::plan_push` take a `&SiteSeal`.
  `Forge::push_tree` takes the digest the plan checked. `SitePush` has a
  new field, `digest`, and so does `SiteDrift::InSync`. `MdBookRenderer`
  has a new field, `seal`.

- `Verifier` has a new public field, `runner: &dyn Runner`; pass
  `&HostRunner` for the old behaviour. `Verifier::run_tree` takes the runner
  as a new first argument. `BranchReport::build_report`,
  `build_report_within` and `run_branch_report` take a last argument,
  `Option<&dyn Runner>`, where `None` runs nothing fetched. `BranchOutcome`
  has a new variant, `NotRun`.

- `bower push` refuses an output repository whose `.git/config` holds
  anything beyond what `git init` writes. `bower build` makes a fresh one.
- `ForgeError` has a new variant, `ForeignConfig`.
- A book's `check`, `verify`, run-output and REPL commands no longer inherit
  the environment. They see only `ChildEnv::KEEP`, plus the names the
  repo's `env` lists. A command that relied on another inherited variable
  must name it in `env`.
- `Verifier::step_env` takes the repo's `env` names as a fourth argument,
  and `Verifier::run_tree` takes them as a tenth. `RefKind::fetch_tree`
  takes a `&Limits`. `BranchReport` has a new public field, `unchecked`.

- A book containing a symbolic link under `src/` or `theme/`, or one on any
  path bower reads from the book, no longer loads. This includes a link that
  stays inside the book, which `BookFile::read` used to follow.
  `LoadError::Link` is new. `PushPlan::collect_assets` now returns
  `io::Result`. `LoadError::UnsafeAsset`'s message no longer says the file is
  outside the book, since a refused link may be inside it.
- `Verifier` has a new public field, `cache_dir`, for the workers' cargo
  target directories, which used to go in `work_dir`. Pass the same
  directory for both to keep the old layout. `Verifier::default_work_dir` is
  gone: the default is now a fresh `Scratch` plus the per-user cache, which
  `bower verify` sets up itself. `bower verify` without `--work` no longer
  reuses the trees of the previous run.
- `bower-core`: `PlannedStep` has a new public field, `block_locs`: the
  directive location of every block in the step, prose blocks included. Code
  that builds a `PlannedStep` with a struct literal must set it.
- `bower.toml`: a repo name outside `[A-Za-z0-9][A-Za-z0-9._-]*` is now a
  load error (`ConfigError::RepoName`).
- The spec § 6 matrix moved into the kernel as `bower_core::verdict`
  (EPIC-14 Decision 4), so `bower verify`, the exercise box and
  `bower-follow` share one definition. `Outcome`, `Verdict`, `TestResult`
  and `Role` keep their `bower::verify` paths as re-exports, and `Which` joins
  them. `Verifier::verdict_for` is now `Verdict::of`, and
  `Verifier::named_tests_verdict` is now `Verdict::named_tests`; `Verdict::judge`
  runs the matrix with a caller-supplied runner.
- `bower::replay::Replayer::final_blobs(plan, book_name, config, scaffolding)`
  takes the `BookConfig` in place of the site, because `.bower/steps` needs
  the repo's commands.

- `bower::trailers::Trailers::commit_message(step, plan, book_name, site)`
  takes the step's `RepoPlan` in place of the repo name, which it now reads
  from the plan (EPIC-13).
- `bower::render::StepText::exercise_box` takes the answer step as a third
  argument (EPIC-13).
- `bower-core`: `plan(book, catalog)` is now `BookPlan::resolve(book, catalog)`,
  and `lock_text(&plan)` is now `plan.lock_text()`. The free functions remain
  for one release, `#[deprecated]`, and are still in the prelude.
- `bower::render`: the free functions moved into impl blocks, with no
  deprecated wrappers:
  - `render::chapter(…)` is now `Renders::default().chapter(…)`.
  - `body_lines` is now `Fence::body_lines`.
  - `footer`, `checkout_line`, `merge_line`, `output_commands`,
    `output_session`, `error_caption`, `output_caption`, `exercise_box` and
    `escape_link_text` are now on `StepText`.
- `bower-core`: every other free function moved into an impl block, under
  its original name:
  - `branch::*` is now on `BranchSummary`.
  - `capture::*` is now on a new `Recorded` unit struct.
  - `display::*` is now on `BlockDisplay`.
  - `step::*` is now on `Step`.
  - `tree::*` is now on `TreeState`.
  
  The prelude's `drift`, `error_codes`, `normalize`, `rewrite`, `tidy` and
  `show_marker` remain for one release, `#[deprecated]`. The prelude also
  exports `Recorded`.
- `bower-testkit`: these moved into impl blocks, with no deprecated wrappers:
  - `fixtures::*` is now on `Fixture`, so `fixtures::hello_playbook()` is
    `Fixture::hello_playbook()`.
  - `generators::arb_*` is now on a new `Generators` struct, which the
    prelude exports in place of the free `arb_*`.
  - `textures::*` is now on `Textures`.
- `bower`: every module's free functions moved into an impl block, with no
  deprecated wrappers:
  - `branch_report` → `BranchReport`
  - `forge` → `ForgeCli`
  - `materialize` → `Materialize`
  - `mdbook` → `MdBook`
  - `publish` → `Publish`
  - `push` → `PushPlan`
  - `replay` → `Replayer`
  - `schedule` → `Schedule`; `schedule::schedule` is now `Schedule::new`
  - `status` → `StatusReport`
  - `trailers` → `Trailers`
  - `verify` → `Verifier`
  
  `verify`'s private `run` is now `Verifier::run_command`, since `Verifier`
  already had a `run`.
- `bower-core`: `BookPlan` has a new public field, `indices`, and `Directive`
  has a new public field, `index`. A struct literal that names every field
  must add them, or use `..Default::default()`.
- `bower`: `config::LinkTemplates` has a new public field, `lint`, with the
  same consequence for a struct literal.
- `bower-testkit`: `Mechanism` has a new variant, `IndexPlacement`, and
  `Mechanism::all()` returns 12 values instead of 11.

### Fixed

- The sandbox runner keeps a command's output lines whole and in order. The
  engine carries stdout and stderr apart, so a line of cargo's stderr could
  land inside a test's result line, and `bower verify --runner sandbox` then
  said that the test never ran. The streams are now joined inside the
  container, so an image given to `--sandbox-image` needs `/bin/sh`.
- `make sandbox-image` builds for the engine's own architecture. podman reused
  a local copy of the pinned Debian base whatever its architecture, so an
  arm64 Mac could get an emulated amd64 image, which puts a platform warning
  in every command's output.
- `bower push` recovers a remote whose last push was killed while main stood
  on a stepping stone. A stone has no `STEPS.md`, so every later push was
  refused as "not generated by this tool". The gate now recognizes main by
  its commit, if it is exactly a stone of the built repository, and moves it
  on to its head. A refusal of a book with stones says what to build when
  the sources changed in between. New: `Schedule::stones` and
  `Replayer::tagged_commit`.
- `bower push` commits the site without the operator's global git config. A
  global ignore file could leave files out of the published site without a
  word, and commit signing or a global hook could stop the push.
- `bower status` reports the site as stale when `bower.toml` changes. It holds
  the link templates and `repl_build`, and was not in the site's fingerprint.
  **Every published site reports stale once**, until it is next rendered and
  pushed.
- Text from a book, a fetched branch or a remote no longer reaches the
  terminal raw (EPIC-29 Phase 4). A control character in a file name, lock
  line, PR title, `SUMMARY.md` link or remote marker could overwrite,
  recolour or retitle the operator's terminal. `bower status`, the push
  plan, load errors and the marker refusal now print control characters as
  visible escapes (`\n`, `\r`, `\x1b`, `\u{9b}`); everything else is
  unchanged. New: `bower::display::Shown`. Found by an Aikido pentest (4
  findings).

- `bower push --execute` uploads a release's `.pdf` and `.epub` from
  private copies made just before the upload, each re-read through
  `BookPath`. The files are listed when the plan is made, before the git
  push, and were uploaded by path afterwards, so a file or the `assets`
  directory swapped for a symbolic link in between was uploaded through
  the link. New: `ReleasePush::stage`. Found by Aikido (SAST 1271006222,
  on the path of pentest 1156678526).
- `pin-project-lite` 0.2.17 → 0.2.19 (AIKIDO-2026-202739), in `Cargo.lock`
  and the m6 figures spike's lock. Dev-only, through `rstest`.

- bower no longer writes to a fixed path in the shared temp directory
  (EPIC-29 Phase 2). Another local user could create such a path first, then
  read the trees under test or redirect what bower wrote, built or published.
  Found by an Aikido pentest (7 findings).
  - `bower verify` without `--work` works in a fresh private directory for
    each run. It used `$TMPDIR/bower-verify/<book>`. The directory is removed
    when the run succeeds and kept, and named, when it fails. Cargo's target
    directories move to the per-user cache, so a rerun still builds warm.
  - The HTML REPL modules are built in the per-user cache, not under
    `$TMPDIR/bower-verify`.
  - `bin/check-branches` uses a fresh `mktemp -d` directory, removed when
    every branch passes. `CHECK_BRANCHES_DIR` still names your own.
  - The cover SVG that `publish` writes for pandoc and Typst is written to a
    new file and renamed into place, so a link planted at `.cover.svg`
    is replaced, not written through.
  - `verify --record` creates its staging file exclusively, mode `0600`,
    and refuses one already at that name instead of following it.
  - `--help` for `--work` (`verify`, `branch-report`) says an explicit
    directory is the caller's to secure.

- A book may not contain a symbolic link (EPIC-29 Phase 1, decision Q1).
  bower refuses one wherever it points, including inside the book, on every
  route a book's files take: chapters, `op="copy"` sources, `src/` and
  `theme/` (which mdBook copies into the site), the repo `template`, release
  `assets`, the cover and its artwork, `template.typ`, and the chapters
  `verify --record` rewrites. Before this, a link could publish or commit a
  file from outside the book, and a link cycle could hang `branch-report`.
  Found by an Aikido pentest (11 findings). Two new types carry it:
  `BookPath`, one resolver for a path a book names, and `BookTree`, one
  directory walk that never follows a link.

- A book can no longer write into `.git`. `Materialize::check_path` refuses
  any `.git` component, in any case, so a `file=".git/hooks/pre-commit"`
  block is not installed as a live, executable hook in the repo `bower build`
  writes after `gix::init`. Found by an Aikido pentest.
- A `[repos.<name>]` key must be a plain directory name: a letter or digit,
  then letters, digits, `-`, `_` or `.`. A multi-repo `bower build` wipes
  `out/<name>` before replaying into it, so `[repos."../../x"]` or an
  absolute name deleted a directory outside `out`. `build`, `status` and
  `push` check again where they make the path. Found by an Aikido pentest.
- `reveal="never"` hides every block bound to the hidden answer, including
  `op="none"`, `"delete"` and `"copy"` blocks. Those print no display, so
  their fences used to reach every target. Found by an Aikido pentest.

- `bower push` stages the rendered site in a directory with a random name,
  created with mode `0700` in one step, and removes it on every exit,
  including errors. It used `bower-site-<pid>` in the system temp directory.
  On a shared `/tmp`, another local user could create that path first, then
  read or add to the tree that is force-pushed to the public Pages branch.
  The site staging also refuses symbolic links (`a037f4d`) rather than
  publishing what they point at. `tempfile` is now a direct dependency of
  `bower`; it was already in the build through `gix`.
- `make slow` puts `target/debug` on `PATH` for the publish lane, so
  `a_site_render_serves_its_404_page_from_the_site_path` finds `mdbook-bower`
  on CI. mdBook 0.4 only warns when a preprocessor is missing, which is why
  it passed locally; CI's newer mdBook refuses to build.
