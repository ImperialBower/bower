---
type: Playbook
title: CI — the fast lane, the slow lane, and figures
description: ci.yml splits the gate into five parallel jobs on every PR; slow.yml runs the tool-dependent lanes on main only, with fonts pinned by hand; figures.yml re-proves the sample book's figures when their sources change.
tags: [operations, ci, github-actions]
timestamp: '2026-11-07T00:00:00Z'
---

# Three workflows

| Workflow | Triggers | Contents |
|---|---|---|
| `ci.yml` | push to `main`, **every PR**, Mondays 06:30 UTC, dispatch | Five parallel jobs, each calling the Makefile target it mirrors. |
| `slow.yml` | push to `main`, Mondays 06:00 UTC, dispatch — **not on PRs** | The tool-dependent lanes. |
| `figures.yml` | push to `main` and PRs, **only when a figure's source changes**; dispatch; never scheduled | One job, `figures-check`. See [figures](/operations/figures.md). |

Concurrency cancels superseded runs.

# The fast lane

`ci.yml` splits [`make ayce`](/operations/make-ayce.md) into five jobs — `fmt`
(via `make fmt-check`), `test` (`make build` then `make test`), `lint`, `docs`,
and `security` (installing `cargo-audit` and `cargo-deny`, then
`make security-scan`).

Each job calls the Makefile rather than reimplementing it, so the gate has one
definition and a contributor's local sweep is the same sweep.

# The slow lane

`slow.yml` installs `mdbook`, `cargo-audit`, `cargo-deny` and `wasm-pack`
through `taiki-e/install-action`, **`pandoc` 3.11 pinned from its own release**,
`typst` from its own release
(see below), and **Libertinus 7.051 pinned from a GitHub release** — Ubuntu
24.04 has no `fonts-libertinus` package. It sets `TYPST_FONT_PATHS`, asserts
`typst fonts` can see `Libertinus Serif` and `DejaVu Sans Mono`, then runs
`make check-dependencies`, `make slow`, and `make book`.

`make book` builds chapter 8's [REPL](/model/repl.md) with the repo's
`repl_build` — `wasm-pack build` — inside the bound step's tree, under the
toolchain **the book** pins, not the one this repository pins. So the lane adds
`wasm32-unknown-unknown` to both: it reads the pin out of
`books/hello-playbook/bower.toml` with `sed` and installs that toolchain with
the target, rather than copying the version into the workflow (7561c99).

The book's pin matters to the test suite too: every test that runs a compiler
first calls `Toolchain::ready()`, because two tests racing to install the pinned
toolchain on a fresh rustup turned this lane red from 19 October 2026 until
9ff8292. See [bower verify](/commands/verify.md).

It does **not** build *Rust for Failures*. `make slow` verifies every
`hello-playbook` step against a real compiler, recorded outputs included, so a
compiler that rewords a quoted diagnostic still fails this lane — and a book
in progress never decides whether bower's CI is green. See
[EPICs are proven on the sample book](/decisions/epics-use-the-sample-book.md).

**`mdbook` is deliberately unpinned**, so that an envelope rename like mdBook
0.4 → 0.5 is *reported* rather than hidden. See
[the preprocessor](/architecture/mdbook-bower.md), which reads both shapes.

# Why pandoc is pinned

pandoc is a renderer the byte-identical PDF test makes a claim about, so it is
pinned for the same reason the fonts are. Its Typst writer changes which helper
functions it emits between versions — Ubuntu 24.04's pandoc writes
`#blockquote[…]` where 3.11 writes `#quote(block: true)` — and it renames the
media it embeds in an epub, which the epub test asserts by name.

Coping with the *other* pandoc is a separate concern, and not CI's; see
[the helper shim](/commands/publish.md).

# Why typst is installed by hand

`taiki-e/install-action` has no `typst` entry, and its `cargo-binstall`
fallback cannot stand in: **the `typst` crate on crates.io is the compiler
*library* and ships no binary**, so binstall fails with `no binaries specified
nor inferred`. The CLI exists only as a release artifact.

The workflow therefore pulls
`typst-x86_64-unknown-linux-musl.tar.xz` from the project's latest release and
extracts the single binary into `/usr/local/bin`. It is unpinned for the same
reason `mdbook` is, and installed *before* the font check so that check
interrogates the tool that will actually render the PDF.

# What is `#[ignore]`d, and why

Every ignored test is tool- or compiler-dependent — none is ignored for being
flaky or slow to fix:

| Location | Needs |
|---|---|
| `bower/tests/preprocessor.rs` | `mdbook` and `mdbook-bower` on `PATH` |
| `bower/tests/verification.rs` | A real compiler, per step |
| `bower/tests/publish.rs` | pandoc; pandoc + typst |
| `bower/src/publish.rs` (4 unit tests) | pandoc, typst, and the pinned fonts |

# The supporting scripts

- `bin/check-dependencies` — one definition of what the repo needs, each with
  its install command. Required: `cargo`, `git`, `pandoc`, `typst`,
  `cargo-audit`, `cargo-deny`. Optional (warn only): `mdbook`, `gh`, `node`
  (24.14.1), `mmdc`, `wasm-pack`, `npm` — the figures, the local servers, and
  the bowery proof.
- `bin/check-branches [--remote] [branch…]` — does every branch of **bower
  itself** still build and pass its tests? Each branch's committed tree is
  exported with `git archive | tar -m` into one scratch directory
  (`$CHECK_BRANCHES_DIR`, default `$TMPDIR/bower-check-branches`): no checkout,
  no worktree, no stash, and uncommitted changes are not what is tested.
  `target/` survives between branches so dependencies compile once. The scratch
  directory sits outside the repository because the verifier refuses a tree
  nested in another cargo workspace. Its remote, per-book sibling is
  [`bower branch-report`](/commands/branch-report.md).
- `bin/security-scan` — `cargo audit`, then
  `cargo deny check advisories bans licenses sources`.
- `bin/bookfiles` — walks the `<!-- bower … -->` markers under `books/` in
  reading order. `bookfiles <repo>` lists steps; `bookfiles <repo> <step>` lists
  the files that step writes.

# License policy

`deny.toml` allows exactly `Apache-2.0`, `MIT`, `Unicode-3.0`, `BSD-3-Clause`,
`Zlib`, and `MPL-2.0`. The last is there for a single crate — `uluru`, pulled in
via `gix-pack` — and is recorded as a deliberate decision in
`docs/TECHNICAL_DEBT.md` rather than left as an unexplained allowance. Unknown
registries and git sources are denied; multiple versions warn.

# Citations

[1] `.github/workflows/ci.yml`, `.github/workflows/slow.yml`, `.github/workflows/figures.yml`, `bin/`, `deny.toml`
[2] Commits 7561c99 (wasm-pack and the wasm target), 9ff8292 (`Toolchain::ready`), 4ad5e31 (`bin/check-branches`)
