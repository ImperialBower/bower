---
type: Playbook
title: make ayce — the gate
description: All-you-can-eat, the whole pre-push sweep — plus the rule that keeps its prerequisite list from ever changing, and a map of every other target the Makefile carries.
tags: [operations, make, ci, gate]
timestamp: '2026-11-07T00:00:00Z'
---

# The command

```
make           # prints help — the default target is `help`, not the gate
make ayce      # the whole gate
make slow      # the #[ignore]d lanes
```

`ayce` is "all-you-can-eat: full pre-push sweep". `default: help`: every target
carries a `## comment`, and `make help` prints them.

# The contract

`ayce` runs a fixed list: `check-dependencies`, then `clean`, `fmt`, `build`,
`test`, `lint`, `security-scan`, `docs`.

**Those targets never change.** `check-dependencies` is the exception in kind —
it is a gate rather than a step, and runs first so a missing tool is named in a
second instead of surfacing as a test failure minutes in.

# The folding rule

This project's own invariants are extra targets, **folded into `build` and
`lint`** so a plain `make ayce` runs them without altering the contract:

| Folded into | Target | What it asserts |
|---|---|---|
| `build` | `minimal` | The CLI compiles with `--no-default-features` — without the preprocessor *and* without the `tables` feature. |
| `build` | `plan` | The **sample book's** [lock](/config/bower-lock.md) is regenerated, so an edited chapter never leaves a stale anchor. Only `hello-playbook`. |
| `lint` | `purity` | `cargo tree -p bower-core -e normal` prints exactly one line. |

`fmt-check` exists separately, for CI: the same formatter as `fmt`, asked
instead of told.

If the purity line ever grows a second row, something crossed a boundary it
should not have. See [the domain kernel pattern](/architecture/domain-kernel.md).

# Why `plan` is folded in

Chapter anchors in `bower.lock` are line numbers. Adding a paragraph shifts
them, `bower status` correctly reports `lock STALE`, and `bower/tests/status.rs`
fails — which is the test suite doing its job, but it reads like a mysterious
breakage to whoever edited the prose.

Regenerating the sample's lock during `build` closes the loop: the sweep either
passes, or leaves a reviewable lock diff to commit. The other books are
deliberately not in it — see
[EPICs are proven on the sample book](/decisions/epics-use-the-sample-book.md).

# The slow lane

`make slow` runs the five tool- and compiler-dependent lanes that are
`#[ignore]`d in the fast build:

```
cargo test -p bower --test verification -- --ignored     # a real compiler, per step
cargo build -p bower --all-features
… --test preprocessor -- --ignored                        # needs mdbook on PATH
… --test publish -- --ignored                             # needs pandoc, typst
cargo test -p bower --lib -- --ignored
```

# Everything else in the Makefile

None of these is in `ayce`.

| Group | Targets | Notes |
|---|---|---|
| The sample book | `book`, `epub`, `pdf`, `serve-hello`, `ship-hello`, `ship-hello-execute`, `branch-report-hello` | See [releases and the site](/operations/releases-and-site.md). |
| Figures (EPIC-18) | `figures`, `figures-check` | See [figures](/operations/figures.md). |
| *Rust for Failures* | `failures-book`, `failures-epub`, `failures-pdf`, `serve-failures`, `failures`, `ship-failures[-execute]`, `branch-report-failures` | `failures` runs `bowery-check` first. |
| The bowery bundle (EPIC-21) | `bowery-fetch`, `bowery-check`, `bowery-e2e` | Fetch the pinned bowery browser build into the book, prove it byte for byte, and run the Playwright proof. |
| *Hell in a Cell* | `hell-plan`, `hell-record`, `hell-book`, `hell-epub`, `hell-pdf`, `hell`, `ship-hell[-execute]`, `branch-report-hell` | Its repo's `verify` is `make ci` inside each tree, so `MAKELEVEL`/`MAKEFLAGS`/`MFLAGS` are cleared first — otherwise the inner make prints `make[1]: ***` where the recordings say `make: ***`. |
| Convenience | `open` | Opens the `origin` remote's web page in a browser. |

`serve-hello` and `serve-failures` render the HTML book and serve it with the
dependency-free `bowery/serve.mjs` on `localhost:3000` (`SERVE_PORT=n` moves
it) — over http, because the tables load only from an origin.

The *Rust for Failures* and *Hell in a Cell* targets are standalone on purpose:
nothing in `ayce`, `build`, or CI reaches them.

# Citations

[1] `Makefile`, `bin/check-dependencies`
[2] [`README.md`](https://github.com/ImperialBower/bower/blob/main/README.md) — note that its own copy still says `ayce` is the default target
[3] Commits 3da4e1f (`default: help`, `serve-*`), 7561c99 (`open`)
