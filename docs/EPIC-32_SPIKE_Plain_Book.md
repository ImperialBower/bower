# EPIC-32: The plain book — a bower book with no repository (SPIKE)

## Summary

- **Builds:** `books/plain/`, a one-chapter sample with a formula, a checked
  `bowery` table and no repository; a table of what every `bower` command
  does with it; and its site at a URL by two routes, each scored.
- **Why:** the theory book checks its figures and numbers, not a repository
  (`theory-book-concept.md` § 1). Measured today: `bower publish` renders
  such a book, and `plan`, `verify`, `build`, `status` and `push` all exit 1
  with `bower: no repo matched`.
- **Shape:** the five commands tell "this book has no repositories" from
  "`--repo` matched nothing"; `verify` runs the book-level checks alone; the
  site gets a destination that is not a generated repository. `bower-core` is
  not touched.
- **Proves it:** every command exits 0 on `books/plain/`; `bower verify`
  fails on a bad table block, naming chapter and line; the rendered site is
  reachable at a URL; `hello-playbook`'s lock and SHAs are byte-identical.
- **Status:** Planned, filed 25 December 2026. Nothing built. Most of Phase
  0's measurements were taken while drafting (§ Measured).

---

## Actions

*Checked 25 December 2026 at bower `8c73f57`.*

1. **Finish Phase 0.** Re-take § Measured on the authoring machine, with
   pandoc 3.13 and typst, and fill the three rows marked *not measured*.
2. **Phase 1, the guard.** One change in five places; everything after
   depends on it.
3. **Phases 2–4** measure one question each. **Phase 5** makes the call on
   the site route.

Open questions 1–5 are answered by measuring. Question 6 is for the theory
book, not this spike.

---

## Context

### Measured, 25 December 2026

A book with `[book]` and `[identity]` in `bower.toml`, no `[repos.*]`, one
chapter and no directives. Built from `8c73f57` with rustc 1.100.1; mdbook
0.5.4; mdbook-katex 0.10.0; bowery 0.4.0 from npm; **pandoc 3.1.3, where the
repo uses 3.13**; no typst.

| Command | Exit | What it says or writes |
|---|---|---|
| `plan` | 1 | `bower: no repo matched`. No `bower.lock` is written |
| `verify` | 1 | `bower: no repo matched`, then `kept the scratch directory for inspection` |
| `build -o` | 1 | `bower: no repo matched` |
| `status` | 1 | `bower: no repo matched` |
| `push -o` | 1 | `bower: no repo matched` |
| `publish --target epub` | 0 | `wrote …/no-repo.epub` |
| `publish --target html` | 0 | `wrote …/index.html`; no `.bower-site` beside it |
| `publish --target pdf` | — | *Not measured*: no typst |

With a `bowery` block and bowery 0.4.0 vendored in `src/bowery/`:

| Check | Result |
|---|---|
| HTML | One `<bowery-table>`, and a `bowery/` directory in the site |
| epub | Carries the table's still (`EPUB/media/file0.svgz`) |
| A bad block (`bot: no_such_bot`) | `publish` exits 1: `src/ch01-regret.md:11: players[2].bot: …` |
| `verify` with a good block | Exit 1, `no repo matched` |
| `verify` with a bad block | Prints the table problem, then `no repo matched` |

A declared repository with no steps (`[repos.site]` and no directive) gives
the same five failures: a repository with no steps is not in the plan.

Not measured: the home page (EPIC-28), the back matter (EPIC-12), a `repl`
directive, the PDF, and math in the epub on pandoc 3.13.

### Where `no repo matched` comes from

The guard was written for a mistyped `--repo`. Its comment says so
(`bower/src/main.rs:623-624`): *"`build`, `status`, and `push` all refuse an
unmatched `--repo`. Printing nothing and exiting 0 reads as success."* The
test is `selected.is_empty()`, which is also true when the book has nothing
to select from.

| Command | Function | Guard |
|---|---|---|
| `plan` | `run_plan` (`main.rs:612`) | `:625-628` |
| `build` | `run_build` (`:711`) | `:727-730` |
| `verify` | `run_verify` (`:829`) | `:857-860` |
| `status` | `run_status` (`:1226`) | `:1260` |
| `push` | `run_push` (`:1352`) | `:1389` |

### What already allows for no repository

- `bower.toml`'s `repos` is `#[serde(default)]` (`bower/src/config.rs:489-490`).
- `run_publish` (`main.rs:1444`) never selects a repository. It builds its
  link map from `cfg.repos` and renders whatever the plan holds.
- The back matter has a line for it: *"This book has no steps."*
  (`bower/src/backmatter.rs:80`).
- The `bowery` block is found by the `bower` crate, not the kernel
  (`Tables::check`, `bower/src/tables.rs:100`), so it needs no step.
- A book with no `site_branch` is already "a normal book"
  (`bower/src/push.rs:87`).

### What ties a site to a repository

- `site_branch` is a key of `[repos.X]` (`config.rs:83`, `:512`).
- A render is sealed and marked only when some repository declares one:
  `render_seal` (`main.rs:1793-1798`). No repository, no `.bower-site`.
- `bower push` plans a site per repository (`plan_site`, `push.rs:926`) and
  refuses a site with no marker (`site_gate__content_without_a_marker_is_refused`).
- `bower status` reports a stale site from the seal (`site_drift`,
  `bower/src/status.rs:451`).

So a plain book loses three things it could keep: the marker, the push and
the stale-site report.

### What this EPIC does not do

- **No change to `bower-core`.** The plan, every lock and every step SHA of
  the other books are unchanged, and `make purity` still prints one line.
- **No figures element and no theory content.** The sample uses what exists:
  one formula and one `bowery` block.
- **No step-free REPL.** `Repl::modules_for` walks repositories and their
  steps (`bower/src/repl.rs:150-158`). The spike records what a `repl`
  directive does in a plain book and stops there.
- **No formula-to-figure links.** That is EPIC-33.
- **No new target.**

---

## Status

| Component | Status |
|---|---|
| Phase 0 — `books/plain/`, § Measured re-taken, the missing rows | Partly measured |
| Phase 1 — The guard: no repositories is not an unmatched `--repo` | Planned |
| Phase 2 — `verify` runs the book-level checks alone | Planned |
| Phase 3 — Site route S1: bower renders, CI deploys | Planned |
| Phase 4 — Site route S2: a book-level `[site]` | Planned |
| Phase 5 — Scorecard, the call, BACKLOG and README | Planned |

---

## Goals

- Make **a book with no repository a normal book**: every command either
  does its work or says there is none, and exits 0.
- Keep **`verify` as the arbiter**: a false table fails it, with a chapter
  and a line, whether or not the book has steps.
- Get the **site to a URL** without inventing a repository for it to live in.
- Change **nothing** for a book that has repositories.

## Scope

### The Things

| Thing | What it is |
|---|---|
| **Plain book** | A book whose plan holds no repository: no `[repos.*]`, or none with a step. |
| **Book-level check** | A check that belongs to a chapter, not a step. Today: the `bowery` block. |
| **Site route** | How the rendered HTML reaches a URL. |
| **S1** | `bower publish --target html -o <dir>`; a Pages workflow deploys `<dir>`. |
| **S2** | A `[site]` table in `bower.toml`; `bower push` publishes to a branch of a repository bower did not generate. |

### Rules

- "`--repo X` matched nothing" stays an error. "This book has no
  repositories" is not one.
- A plain book's `plan` prints that it has no repositories and writes an
  empty lock, so the site fingerprint has a lock to hash
  (`site_fingerprint`, `bower/src/publish.rs:1474`).
- `verify` on a plain book exits by its book-level checks alone and leaves
  no scratch directory behind.
- `build` on a plain book says there is nothing to build.
- An off-book method is a result, not an omission (EPIC-18's rule).

### The criteria

| # | Criterion |
|---|---|
| P1 | Lines changed in `bower/src` |
| P2 | `bower status` still reports a stale site |
| P3 | `bower push` still refuses a site it did not render |
| P4 | Works with GitHub out of the loop (`DESIGN_Forges.md`) |
| P5 | Steps the author runs to publish |
| P6 | What a second book on the same host costs |

---

## Design

### The guard

One helper replaces the five tests: given the plan's repositories and
`--repo`, it answers `Selected(repos)`, `Unmatched(name)` or `Plain`.
`Unmatched` keeps today's message and exit. `Plain` is handled per command
as § Rules says.

### `verify` on a plain book

`run_verify` already loads the tables before it selects
(`main.rs:829-860`): the bad-block run printed the table problem first. For
`Plain` it returns the tables' verdict and skips the scratch directory.

### S1 — CI deploys

No bower change after Phase 1. The workflow is the one bowery and
pkleduc-web already use (`bowery/.github/workflows/pages.yaml`,
`pkleduc-web/.github/workflows/deploy.yml`): build, upload the directory,
deploy. There is no marker and no seal, so P2 and P3 are lost unless the
workflow runs `bower status` against the deployed site.

### S2 — a book-level `[site]`

```toml
[site]
github = "ImperialBower/theory"
branch = "gh-pages"
```

`render_seal` and `plan_site` read it when no repository declares a
`site_branch`. The marker, the seal, the gate and `site_drift` then work as
they do today. The branch belongs to a repository bower did not generate,
most naturally the book's own source repository.

---

## Work Items

### Phase 0 — The sample and the baseline

- 0a. `books/plain/`: `bower.toml`, `book.toml`, `SUMMARY.md`, one chapter
  with one formula and one `bowery` block, bowery vendored in `src/bowery/`.
- 0b. Re-take § Measured with the repo's tools. Record pandoc and typst
  versions.
- 0c. Measure the rows marked *not measured*: PDF, the home page, the back
  matter, a `repl` directive, epub math.
- 0d. `make plain`: the commands of § Verification.

### Phase 1 — The guard

- 1a. The selection helper and its three answers.
- 1b. `run_plan`: `Plain` prints and writes an empty lock.
- 1c. `run_build`, `run_status`, `run_push`: `Plain` says so and exits 0.
- 1d. Tests: a plain fixture for each command; an unmatched `--repo` on a
  book with repositories still exits 1.

### Phase 2 — `verify`

- 2a. `run_verify`: `Plain` returns the book-level verdict.
- 2b. No scratch directory is made or kept for a plain book.
- 2c. Tests: good block exits 0; bad block exits 1 with chapter and line.

### Phase 3 — S1

- 3a. A Pages workflow for `books/plain/`.
- 3b. Score P1–P6.

### Phase 4 — S2

- 4a. `[site]` in `config.rs`, `deny_unknown_fields` kept.
- 4b. `render_seal` and `plan_site` read it.
- 4c. `bower status` reports the plain book's stale site.
- 4d. Score P1–P6.

### Phase 5 — The call

- 5a. Scorecard in this document; § Recommendation.
- 5b. `BACKLOG.md`, `README.md` (a plain book in the invariants list).

---

## Test Plan

- Each of the five commands exits 0 on the plain fixture and prints one line
  that names the book as having no repositories.
- `bower verify` on the plain fixture with a false table exits 1 and names
  `chapter:line`.
- `bower plan --repo nope` on `hello-playbook` still exits 1 with
  `no repo matched`.
- `hello-playbook`: `bower.lock` and every SHA byte-identical before and
  after (`bower/tests/determinism.rs`).
- `make purity` prints one line.
- S2: edit one paragraph of the plain book and `bower status` reports the
  site out of date (`bower/tests/site.rs`'s shape).

## Key Files

| File | Change |
|---|---|
| `books/plain/**` | New |
| `bower/src/main.rs` | The helper; five call sites; `render_seal` |
| `bower/src/config.rs` | `[site]` (S2) |
| `bower/src/push.rs` | `plan_site` reads `[site]` (S2) |
| `bower/tests/plain.rs` | New |
| `Makefile` | `plain` |
| `.github/workflows/` | The plain book's lane; the Pages workflow (S1) |

## Reuse (do NOT recreate)

- `Tables::check`, `Tables::find`, `renders`, `stills`
  (`bower/src/tables.rs:100`, `:140`, `:383`, `:398`).
- `site_fingerprint`, `site_marker`, the seal (`bower/src/publish.rs:1474`,
  `bower/src/seal.rs`).
- `plan_site` and the site gate (`bower/src/push.rs:926`).
- `site_drift` (`bower/src/status.rs:451`).
- The Pages workflows in bowery and pkleduc-web.

## Compatibility

- A book with repositories behaves exactly as before.
- A plain book that failed five commands now passes them. No book in the
  repository is plain today, so nothing changes for `hello-playbook`,
  `rust4failures` or `hellbook`.
- `[site]` is a new table; `deny_unknown_fields` means an older bower
  rejects a `bower.toml` that has it.

## Dependencies

None new.

## Verification

```sh
cargo run -q -p bower -- --book books/plain plan
cargo run -q -p bower -- --book books/plain verify
cargo run -q -p bower -- --book books/plain build -o /tmp/plain
cargo run -q -p bower -- --book books/plain status
cargo run -q -p bower -- --book books/plain publish --target html -o /tmp/plain-site
cargo run -q -p bower -- --book books/plain publish --target epub -o /tmp/plain-pub
cargo run -q -p bower -- --book books/plain publish --target pdf  -o /tmp/plain-pub

# The other books did not move
make ayce
make purity
```

---

## Scorecard

*To fill in Phase 5.*

| | P1 | P2 | P3 | P4 | P5 | P6 |
|---|---|---|---|---|---|---|
| S1 — CI deploys | | | | | | |
| S2 — `[site]` | | | | | | |

## Open questions

1. What does the home page (EPIC-28) show with no repositories?
2. What does a `repl` directive do in a plain book: a plan-time error, or
   silence?
3. Does an empty lock change `site_fingerprint` for any existing book? It
   must not.
4. Is S2's branch in the book's source repository, or in a repository of
   its own?
5. Should a declared repository with no steps be an error? Today it is
   silently absent from the plan.
6. Does the theory book want a second, repo-backed track
   (`theory-book-concept.md` § 9 question 4)? If so it is not a plain book,
   and this spike is only its first chapter's proof.
