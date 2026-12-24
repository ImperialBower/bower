---
type: Book
title: Rust for Failures
description: The real book — "How controlled failing is the way to build solid systems" — and the Phase 5 migration that is Bower's current in-flight work.
resource: https://github.com/ImperialBower/bower/tree/main/books/rust4failures
tags: [book, in-flight, phase-5]
timestamp: '2026-11-07T00:00:00Z'
---

# What it is

*Rust for Failures — How controlled failing is the way to build solid systems*,
by folkengine. This is the book Bower was built to produce, and the reason
[expectations](/model/expectation.md) exist at all: a book about controlled
failing whose controlled failures are executable claims.

# Current state, as of 2026-11-07

**Eleven steps** across four chapters:

| Steps | Chapter | Notes |
|---|---|---|
| 001–002 | `1stPerspective/ch01-local_development.md` | `cargo-init`, `clippy-pendantic`; both `pass`. |
| 003–005 | `1stPerspective/ch01a-scratch.md` ("Command Line") | A `pkenv` example with an `output="run"`; a `Session`; a `pkio` REPL. |
| 006–010 | `1stPerspective/ch03-rank.md` | The rank enum. 008 `from-char-broken` is `compile_fail`, with an exercise ("Make this compile") and a recorded `output check` (E0004). |
| 011 | `2ndPerspective/ch02-cicd.md` | `kata` — the CI workflow; `pass`. |

`ch02-cards.md` is listed in `SUMMARY.md` but has no steps yet.

`SUMMARY.md` opens with `title.md` — a page whose whole content is
`# Rust for Failures`, added 3 October 2026 so the site's front door carries no
relative images — and then three groups: a **Prelude** (Telos, Introduction,
What This Is, Why Rust, Hell in a Cell), **The First Perspective** (Local
Development, Command Line, Cards, Rank), and **The Second Perspective**
(Continuous Integration), followed by `FOOTNOTES.md`. The old `REJECTED_*`
drafts now sit in `src/old/`, out of the summary.

> **Stale claims to watch for.** `README.md` still says "one chapter so far",
> and `BACKLOG.md` still describes ch01 as "five steps" and ch03 as not
> resolving. The lock says eleven steps over four chapters. Trust
> `books/rust4failures/bower.lock` — it is generated — and treat the prose as
> out of date.

# What the book uses

- **A checked poker table (EPIC-21).** Two ```` ```bowery ```` fences in the
  prelude — `ch00a-introduction.md` and `ch00c-why_rust.md`, the latter
  replaying "The Hand" from `src/hands/the_hand.yaml`. bower checks each
  against pkcore at build time and fails the build on a false table. The
  bowery release is vendored in `src/bowery/`, pinned by `bowery/bowery.lock`
  at `v0.4.0` with sha256 digests. This superseded EPIC-19's pkarena0-web
  embed, whose book-side footprint was retired. See
  [the bowery block](/architecture/bowery-block.md) and
  [embeds named by bower](/decisions/embeds-named-by-bower.md).
- **A live REPL (EPIC-25).** Step 005 binds a transcript to
  `cargo run -q --example pkio` with `prompt="hand>"`. The repo sets
  `repl_build`, so the HTML book gets a live prompt. See
  [the REPL control](/model/repl.md).
- **`op="copy"`.** Step 004's `Session` is not on the page: the directive
  copies `code/session.rs` from the book into `src/session.rs`. It took three
  tries — a workspace crate `bowersess` (`0028e32`), then `op="copy"` reading
  its `src` from the book (`df98587`), then the crate folded back into a plain
  file (`d3c167d`). `make failures` replays into `target/rust4failures`, which
  the root `Cargo.toml` excludes from bower's workspace (`a486b1f`).
- **`part=`.** `ch01a-scratch.md` writes `examples/pkenv.rs` as several fences
  (EPIC-24). See [one file, several fences](/model/parts.md).
- **Math.** `book.toml` runs `mdbook-katex` 0.9, per `docs/DESIGN_Math.md`
  (1 November 2026).

# Configuration

`epoch = 2026-09-05T00:00:00Z`, `version = "0.1.4"`, publishing both halves to
`abstecker/rust4failures` — code on the default branch, the rendered book on
`gh-pages`. The repo pins `toolchain = "1.98.1"`, its own pin and not the
workspace's 1.100.1. It has no cover files yet, unlike
[hello-playbook](/books/hello-playbook.md).

# Published, with a branch report

The book has been pushed. `books/rust4failures/BRANCH_REPORT.md` (25 October
2026) lists `main`, `gh-pages` and the step and chapter tags on
`abstecker/rust4failures`, each checked and verified. It also shows tags from
earlier shapes of the book (`step-001-cargo-new`, `step-001-kata`, …):
a push never prunes a tag the book no longer makes. See
[bower branch-report](/commands/branch-report.md).

# Why it lives in this workspace

An earlier decision put each book's source in its own repository. It was
reversed after being tried — see
[one workspace for every book](/decisions/one-workspace-for-books.md). Every
book's source now lives here under `books/`, so a change to the kernel and the
chapter that exercises it are one commit.

# The Makefile targets

```
make failures                # bowery-check, then build, verify, render, and report drift
make serve-failures          # render HTML and serve it on localhost:3000
make failures-epub / -pdf    # the download formats
make bowery-fetch            # download the bowery build bowery.lock names
make bowery-check            # prove src/bowery/ is byte for byte what the lock names
make ship-failures           # report what a push would do
make ship-failures-execute   # the same, then actually push
make branch-report-failures  # test every branch and tag on the remote
```

# Outside every gate

Since 14 September 2026 nothing in `make ayce`, `make build`, or CI reaches
these targets, and no EPIC depends on this book. It is a book in progress: a
chapter that does not resolve yet must never turn bower's own gate red, nor
leave an EPIC unclosable. `hello-playbook` is where features are proven. See
[EPICs are proven on the sample book](/decisions/epics-use-the-sample-book.md).

EPIC-19 and EPIC-21 are the nuance: both name this book as their proving
ground. bower's own tests still use a fixture book; the real-book proof
(`make bowery-e2e`, Playwright) is outside the gate.

# What is next

Per `BACKLOG.md`, ch02 "Cards": Gemini's `card_gemini.rs` as a `compile_fail`
example, the fix, and its dealt hand as an `output="run"` with the shuffled
cards elided. Behind it, the chapter map — the teaching order over *pkcore*'s
`DIARY.md`. See [the roadmap](/roadmap/phases.md).

# Citations

[1] `books/rust4failures/bower.lock`, `books/rust4failures/bower.toml`, `books/rust4failures/src/SUMMARY.md`, `books/rust4failures/BRANCH_REPORT.md`
[2] [`bower-spec.md` §11 Phase 5, §17](/references/bower-spec.md), `BACKLOG.md`
[3] `docs/EPIC-21_Bowery_Block.md`, `docs/EPIC-25_Repl.md`, `docs/DESIGN_Math.md`; commits `0028e32`, `df98587`, `d3c167d`, `a486b1f`, `61cfa1c`
