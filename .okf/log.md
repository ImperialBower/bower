# Update Log

## 2026-12-23

EPIC-26, section media.

* **Creation**: [Section media](/model/media.md) — sections and their mdBook ids, the media sheet, `MediaPlan`, and staleness by digest.
* **Creation**: [bower media](/commands/media.md) — the report, `--init`, `--record`.
* **Update**: [errors](/model/errors.md) has 72 variants; [book source](/model/book.md) carries the sheets; [bower status](/commands/status.md) has a media line.

## 2026-11-26

EPIC-14, `bower-follow`.

* **Creation**: [The step manifest](/model/manifest.md) — `.bower/steps`, its `format 1` line shape, and the hands-on split.
* **Creation**: [bower-follow](/commands/follow.md) — the six verbs, attempts and acceptance, recovery and staleness, and a fork's CI with `check --at`.
* **Update**: [the command surface](/commands/index.md) — `bower follow` is dispatched before the config is loaded.

## 2026-11-16

EPIC-12, generated back matter.

* **Creation**: [Back matter](/model/back-matter.md) — `index="failures|steps|files"`, the `BackMatter` fold, evidence read from captured output, and per-target links. Step anchors outside HTML are now pandoc spans.
* **Update**: [the directive](/model/directive.md) has 26 keys. `index` is new, and `home` (EPIC-28), which the bundle had missed, is added.
* **Update**: [errors](/model/errors.md): 65 variants and 62 broken fixtures, with new Home-block and Back-matter groups.
* **Update** (later): EPIC-12's open questions decided. [Back matter](/model/back-matter.md) keys failures by lint as well as by code and refuses an index over a shared step id; [errors](/model/errors.md) has 66 variants and 63 fixtures.

## 2026-11-07

Brought the bundle up to `84dd727`, 152 commits after its last entry: EPICs 17–25, `output="run"`, verify parallelism, site-branch hardening, and a third book.

* **Creation**: [Fence parts](/model/parts.md) — EPIC-24's `part="name"`. One block written as several fences is still one write, one step and one commit, so no SHA moves. The page warns against confusing these with EPIC-17's book parts.
* **Creation**: [REPL transcript](/model/repl.md) — EPIC-25's `repl="cmd"` and `prompt=`. `bower verify` judges it, `--record` never writes it, and HTML turns it into a live prompt through `repl_build`.
* **Creation**: [The bowery block](/architecture/bowery-block.md) — EPIC-21's ```` ```bowery ```` fence, checked against pkcore at build time behind the `tables` feature. It never reaches the kernel or the lock.
* **Creation**: [bower branch-report](/commands/branch-report.md) — EPIC-22 (PRs #18, #19). It fetches every branch and tag on a book's remote and runs the book's own `check`/`verify` on each.
* **Creation**: [Figures](/operations/figures.md) — EPIC-18's figures, committed the way the lock is: `make figures`, `make figures-check`, and the path-filtered `figures.yml`.
* **Creation**: [Hell in a Cell: Rust Edition](/books/hellbook.md) — the kata book (PR #13): 15 steps, `verify = "make ci"` as the referee, three AI contenders on branches. It is a draft and outside every gate.
* **Creation**: Five [decisions](/decisions/index.md):
  * [book parts are marks](/decisions/book-parts-are-marks.md) (EPIC-17);
  * [the figures method](/decisions/figures-method.md) (EPIC-18);
  * [run-output rules](/decisions/run-output-rules.md);
  * [embeds named by bower](/decisions/embeds-named-by-bower.md) (EPIC-21, which reverses EPIC-19);
  * [the REPL seam is `Session::eval`](/decisions/repl-seam-is-eval.md) (EPIC-25).
* **Update**: [errors](/model/errors.md) and [the directive](/model/directive.md):
  * Errors count 61 variants and 59 broken fixtures, with new Parts, Run and REPL groups.
  * The directive has 24 keys. `run`, `part`, `repl` and `prompt` are new, and `output` gains `run`.
* **Update**: [captured output](/model/captured-output.md) gains `output="run"`. [Book source](/model/book.md), [step](/model/step.md), [plan](/model/plan.md), [display markers](/model/display-markers.md), [bower-core](/architecture/crate-bower-core.md), [the preprocessor](/architecture/mdbook-bower.md) and [invariants](/architecture/invariants.md) are brought up to the current types and property tests.
* **Update**: [bower verify](/commands/verify.md):
  * It runs on a worker pool (`--jobs`) and stops on the first error.
  * Each command has a `timeout`, enforced with a process-group kill.
  * The "sequential" gap is closed.
* **Update**: [bower push](/commands/push.md) and [releases and the site](/operations/releases-and-site.md):
  * Branches and main move by the EPIC-09 schedule, in one atomic push.
  * `site_branch_problem` and the refspec-only `site_push_args` (a3be000).
  * Pages is retried while it is not serving the branch (129c5ff).
* **Update**: [bower.toml](/config/bower-toml.md) gains `timeout`, `repl_build`, `show_region_markers` and `links.compare`/`links.branch`. [bower.lock](/config/bower-lock.md) gets its full grammar.
* **Update**: [make ayce](/operations/make-ayce.md), [CI lanes](/operations/ci-lanes.md) and [getting started](/getting-started.md):
  * `default` is `help`, not `ayce`.
  * `make plan` covers the sample book only.
  * There are three workflows.
  * `slow.yml` installs wasm-pack and the wasm target.
* **Update**: [publish](/commands/publish.md) and [status](/commands/status.md) gain EPIC-17 part dividers, `rebase_asset_links`, the wider site fingerprint, and the `cargo run` fix hint.
* **Update**: [Hello, Playbook](/books/hello-playbook.md) and [Rust for Failures](/books/rust4failures.md):
  * Hello, Playbook has 30 steps.
  * Rust for Failures has 11 steps, the bowery block and the `pkio` REPL, and has been pushed.
* **Update**: [The build plan](/roadmap/phases.md) and [open work](/roadmap/open-work.md):
  * The build plan carries an EPIC-01–25 status table.
  * Technical debt stands at 44 open and 18 closed.
* **Update**: [bower-spec.md](/references/bower-spec.md) is now 1037 lines, with §17 mapped. [Design docs](/references/design-docs.md) adds the new doc families and `AI-BOM.md`. [compile_fail asserts failure](/decisions/failure-only-diagnostics.md) records its EPIC-11 amendment.
* **Note**: Drift outside the bundle, found while writing:
  * `README.md` still shows the `⋯` elision leader and calls `ayce` the default target.
  * The `Makefile` `slow` comment says 25 steps.
  * The EPIC-11, 17, 19 and 22 headers are stale.
  * `bower/src/repl.rs` cites spec §15.2 for what is §17.2.
  * `kill_group` in `bower/src/verify.rs` is a free function.

## 2026-09-14

* **Creation**: [EPICs are proven on the sample book](/decisions/epics-use-the-sample-book.md) — no EPIC and no gate depends on *Rust for Failures*; `make plan` plans `hello-playbook` only and `slow.yml` no longer runs `make failures`. Recorded in [CI lanes](/operations/ci-lanes.md), [bower plan](/commands/plan.md), [bower.lock](/config/bower-lock.md), [getting started](/getting-started.md), and [Rust for Failures](/books/rust4failures.md).
* **Update**: [errors](/model/errors.md) count 50 variants with `RegionNested`, and [assembly](/model/assembly.md) says why regions may not nest — one of three fixes from the review of all EPIC-09 work (PR #8).

* **Update**: [pull request](/model/pull-request.md) — EPIC-09 slice 2 built: the push schedule and stepping stones (`bower/src/schedule.rs`), the `Forge` methods that replace `Forge::push` (`remote_heads`, `pull_requests`, `push_ref`, `push_tags`, `open_pull_request`, `edit_pull_request`, `set_default_branch`), and the PR body's footer and `bower-pr:` digest (Decision 23). The live run (exit criterion 9) is still open.
* **Update**: [pull request](/model/pull-request.md) — the final review's fixes: PRs from forks are never Bower's (filtered out by `isCrossRepository`), and the branches and main's first move go out in one atomic push (`Forge::push_refs`), because an open PR survives a rebuild only when head and base move together (the `pr-remote` spike's Q2b).
* **Update**: [pull request](/model/pull-request.md) — EPIC-09 slice 2 shipped: the live run on `abstecker/hello-playbook` opened `feat/greet-many`'s PR on a stepping stone and GitHub marked it merged by Bower's merge commit; `try/shout`'s stays open; a second push opens and edits nothing.

## 2026-09-13

* **Creation**: [Branch](/model/branch.md) and [pull request](/model/pull-request.md) — EPIC-09 slice 1's `branch=`, `from=`, `merge=`, and `pr=` keys, the per-line fold, the merge and conflict rules, branch-name collisions, and the `PULLS.md`/lock homes for a declared PR.
* **Update**: [the bower directive](/model/directive.md) gains the four keys; [errors](/model/errors.md) counts 49 variants and gains the twelve EPIC-09 variants' row; [the domain model index](/model/index.md) lists both new pages and the new error count.

## 2026-09-12

* **Creation**: [Captured output](/model/captured-output.md) — EPIC-11's `output="check"|"verify"` blocks, their normalization, `[...]` matching, and five errors.
* **Update**: [bower verify](/commands/verify.md) gains `--record`, output rows, and the toolchain rule; [bower.toml](/config/bower-toml.md) gains `toolchain` and `links.error_code`; [errors](/model/errors.md) counts 37 variants.

## 2026-09-09

* **Update**: `bower publish --target pdf` now defines the Typst helpers pandoc's writer assumes its own template supplies (`PANDOC_TYPST_HELPERS`). Older pandoc emits `#blockquote[…]`, so every book with an exercise failed to build a PDF on a distro pandoc. `slow.yml` pins pandoc 3.11 alongside. Recorded in [bower publish](/commands/publish.md) and [CI lanes](/operations/ci-lanes.md).
* **Update**: `slow.yml` now installs typst from its own GitHub release rather than through `taiki-e/install-action`, which has no typst entry and whose cargo-binstall fallback fails because the crates.io `typst` crate is the compiler library and ships no binary. Recorded in [CI lanes](/operations/ci-lanes.md).

* **Creation**: Scaffolded the bundle with `okf_init.py`.
* **Creation**: Wrote the [domain model](/model/index.md) — directives, steps, ordering, plans, tree states, assembly, display markers, expectations, exercises, play cells, and errors — distilled from `bower-spec.md` §2–§6 and read against `bower-core/src/`.
* **Creation**: Wrote the [architecture](/architecture/index.md) set — the pipeline, the domain-kernel pattern, the four crates, and the [invariants](/architecture/invariants.md) table naming the suite that proves each property.
* **Creation**: Wrote the [command surface](/commands/index.md), [configuration](/config/index.md), [books](/books/index.md), and [operations](/operations/index.md).
* **Creation**: Recorded six settled [decisions](/decisions/index.md) with their dates, and the [roadmap](/roadmap/index.md) for the four spec sections that are design rather than code.
* **Note**: Recorded two documentation drifts found while writing. `README.md` documents the elision leader as `⋯`; the code emits ASCII `...` and pins it with a test. `BACKLOG.md` and `README.md` describe *Rust for Failures* as further along than its `bower.lock` (2 steps) shows.
