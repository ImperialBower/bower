---
type: Book
title: Hello, Playbook
description: The sample book and the test fixture — 30 steps over nine chapters in three parts that teach a Rust project foundation while building their own repository.
resource: https://github.com/ImperialBower/bower/tree/main/books/hello-playbook
tags: [book, fixture, sample]
timestamp: '2026-11-07T00:00:00Z'
---

# What it is

> A Rust project foundation, taught as a book that builds its own repository.

It has two jobs, and the second is the load-bearing one:

1. A demonstration book, small enough to read end to end.
2. **The fixture** that `bower/tests/*` and `bower-testkit/tests/sample_book.rs`
   drive. The corpus proves the kernel handles constructed books; this proves it
   handles one a reader would actually read.

Every EPIC since 14 September 2026 is proven here, never on a real book — see
[EPICs are proven on the sample book](/decisions/epics-use-the-sample-book.md).
That is why it keeps growing: branches (EPIC-09), parts (EPIC-17), figures
(EPIC-18) and the REPL (EPIC-25) each added a chapter or an appendix.

# Chapters, in three parts

`SUMMARY.md` groups the chapters under three `# Part` titles (EPIC-17 — see
[book parts are marks](/decisions/book-parts-are-marks.md)).

| Part | File | Title |
|---|---|---|
| I: A repo and its gate | `ch01-a-repo-that-builds.md` | A repo that builds |
| | `ch02-the-gate.md` | The gate |
| II: What the gate checks | `ch03-lints-and-format.md` | Lints and format |
| | `ch04-tests-and-failing-on-purpose.md` | Tests, and failing on purpose |
| | `ch05-supply-chain.md` | Supply chain |
| III: The gate at work | `ch06-ci.md` | CI |
| | `ch07-try-it-on-a-branch.md` | Try it on a branch |
| | `ch08-talk-to-it.md` | Talk to it |
| | `ch09-when-it-breaks.md` | When it breaks |
| suffix | `appendix-credits.md` | Appendix: credits |
| suffix | `appendix-figures.md` | Appendix: figures |

# 30 steps

| Steps | Chapter | What they add |
|---|---|---|
| 001–020 | ch01–ch06 | The original foundation: `cargo-init` through `drop-scratch`. |
| 021–025 | ch07 | Two [branches](/model/branch.md) off step 020, and a real merge commit. |
| 026–030 | ch08–ch09 | A `Session` seam, a REPL example, its wasm build, and a change that breaks a reply. |

Three steps carry something other than `expect=pass`:

- `011 test-that-fails` — `test_fail`. It carries the book's only
  [exercise](/model/exercise.md)
  (`form=key answer=test-that-passes task="Make the test pass"`) and a recorded
  `output verify`.
- `013 wont-compile` — `compile_fail`, with a recorded `output check`
  (`error[E0308]: mismatched types`).
- `021 shout` — `test_fail`, on the branch `try/shout`.

Between them they exercise the whole [expectation](/model/expectation.md)
matrix, which is why this book — not a synthetic fixture — is what
`bower/tests/verification.rs` sweeps.

Step 002 `hello-runs` writes no file. It exists to carry an `output="run"`
block — `cargo run -q`, recorded as `Hello, world!` (see
[captured output](/model/captured-output.md)).

# Branches and pull requests

The lock's `[hello-playbook.branches]` table:

| Branch | From | Head | Merged | PR |
|---|---|---|---|---|
| `try/shout` | 020 | 021 | no | "Shout the greeting", open |
| `feat/greet-many` | 020 | 023 | by 025 | "Greet many names at once", merged |

See [pull request](/model/pull-request.md) for how a declared PR reaches the
forge.

# REPL transcripts

Three `repl` blocks run `cargo run -q --example repl`: one in ch08 (line 225)
and two in ch09 (lines 83 and 175). `bower verify` feeds each transcript's
inputs to the step's program and judges the replies; the HTML book swaps the
fence for a live prompt over a wasm `Session` built by `repl_build`. See
[the REPL control](/model/repl.md).

# The figures appendix

EPIC-18 added `appendix-figures.md` (empty on 10 October 2026, filled the same
day, PR #14). It carries five ways of drawing the same two figures, each
interactive in HTML and still on paper, with a measured scorecard. The sources
are in `books/hello-playbook/figures/`; `make figures` redraws them and
`make figures-check` proves the committed pictures are what the sources make.
See [figures](/operations/figures.md) and
[the figures method](/decisions/figures-method.md).

# One deliberate setting worth knowing

```toml
[output.html.playground]
runnable = false
```

The mdBook playground is switched off on purpose. A `compile_fail` step is
*supposed* to break, and the playground would report a different error than the
book's — teaching the reader the wrong lesson about the right failure.

# Configuration and assets

`epoch = 2026-09-01T00:00:00Z`, `version = "0.2.0"`, publishing to
`abstecker/hello-playbook` with `site_branch = "gh-pages"` and
`assets = "published"`. The repo pins `toolchain = "1.95.0"` — not the
workspace's 1.100.1 — sets `show_region_markers = true`, and builds its REPL
module with
`repl_build = "wasm-pack build --target web --no-typescript --no-pack --out-dir {out} -- --features wasm"`.
It ships `cover.svg` + `cover.png`, a `template.typ`, a step-0 `template/`
directory, and a `theme/` holding `step-meta.css`, the whole-file hover
(`whole-file.js`/`.css`) and the figures scripts.

# The Makefile targets

```
make book                 # render HTML
make serve-hello          # render HTML and serve it on localhost:3000
make epub / make pdf      # the download formats
make plan                 # regenerate this book's lock (the only lock `plan` touches)
make figures              # redraw the appendix figures (needs node, mmdc, wasm-pack)
make ship-hello           # build, verify, render, and report what a push would do
make ship-hello-execute   # the same, then actually push
make branch-report-hello  # test every branch and tag on the remote
```

# Citations

[1] `books/hello-playbook/bower.lock`, `books/hello-playbook/bower.toml`, `books/hello-playbook/src/SUMMARY.md`
[2] `bower-testkit/tests/sample_book.rs`, `Makefile`
[3] `docs/EPIC-17_Chapter_Grouping.md`, `docs/EPIC-18_SPIKE_Figures.md`, `docs/EPIC-25_Repl.md`
