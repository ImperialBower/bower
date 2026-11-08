---
type: Book
title: 'Hell in a Cell: Rust Edition'
description: The kata book — one Rust kata fought round by round against its own CI, then handed to three AI contenders, each replayed on its own branch. A draft.
resource: https://github.com/ImperialBower/bower/tree/main/books/hellbook
tags: [book, draft, kata, branches]
timestamp: '2026-11-07T00:00:00Z'
---

# What it is

A book written as a wrestling match. The reader is locked in a "cell" built
from Rust's judges — the compiler, Clippy in pedantic mode, rustfmt, rustdoc —
and wins only when the **referee**, the kata's own CI workflow, raises their
hand. Added 19 September 2026 in PR #13 (`f21f2b5`).

# Four parts

| Part | Chapters |
|---|---|
| — | Foreword |
| I: Before the Bell | The Announcer, The Cell, Rules of the Match, Your Corner |
| II: The Kata | The Manifest, The Library, The Binary, The Referee, Ding Ding |
| III: The Fight, Round by Round | Rounds 1–10, then The Scorecard |
| IV: Man vs. Machine | Rules of Engagement, CoPilot, Fable, ChatGPT, Gemini, The Final Bell |
| suffix | Appendix: Resources |

# 15 steps

| Step | Expect | What it is |
|---|---|---|
| 001 `corner` | `none` | A `Makefile` whose `make ci` mirrors the kata's CI workflow — the first commit, before the kata. |
| 002 `kata` | `compile_fail` | The kata as handed out, CI workflow included. It carries an exercise: "Make the GitHub Actions green". |
| 003 `r1-manifest` | `compile_fail` | Round 1. |
| 004–009 `r2`…`r7` | `test_fail` | Rounds 2–7: types, name, greeting, doc test, Clippy, format. |
| 010–012 `r8`…`r10` | `pass` | Rounds 8–10: docs, the referee, the undercard. |
| 013 `copilot` | `test_fail` | CoPilot's attempt, on branch `copilot`. |
| 014 `fable` | `pass` | Fable 5.1's attempt, on branch `fable`. |
| 015 `chatgpt` | `pass` | ChatGPT's attempt, on branch `chatgpt`. |

The rounds carry recorded `output check` and `output verify` blocks, so each
round shows exactly what the referee said.

# The referee is `make ci`

`bower.toml` sets `check = "cargo check"` and `verify = "make ci"`. So in this
book `test_fail` means "it compiles, and the gate is still red" — any of
Clippy, rustfmt, the doc tests or the tests can be what fails it. The
[expectation](/model/expectation.md) matrix is unchanged; only the verify
command is the book's own.

Because the inner `make ci` runs under an outer `make`, the Makefile clears
`MAKELEVEL`, `MAKEFLAGS` and `MFLAGS` before running bower (`HELL_BOWER`), so
the recorded outputs say `make: ***` whether you run `make hell` or a bare
`bower verify`.

# The contenders are branches

Each AI contender forks from step 002 — the kata as handed out — and opens a
[pull request](/model/pull-request.md) that is never merged:

| Branch | From | Head | PR |
|---|---|---|---|
| `copilot` | 002 | 013 | "CoPilot's attempt at the kata", open |
| `fable` | 002 | 014 | "Fable 5.1's attempt at the kata", open |
| `chatgpt` | 002 | 015 | "ChatGPT's attempt at the kata", open |

The Gemini chapter (`p4-05-gemini.md`) has no `branch=` directive yet, so it is
not replayed.

# Configuration

`epoch = 2026-09-19T00:00:00Z`, `version = "0.0.1"`, publishing to
`abstecker/hellbook` with `site_branch = "gh-pages"`. The repo pins
`toolchain = "1.98.1"`.

# A draft

44 `EDITOR` placeholders remain across `src/`, and the foreword is one of
them. It is not mentioned in `README.md`.

# The Makefile targets

```
make hell-plan            # regenerate the lock after editing a chapter
make hell-record          # replay and rewrite every recorded output that drifted
make hell                 # build, verify, render HTML, and report drift
make hell-book / hell-epub / hell-pdf
make ship-hell            # the whole book, then report what a push would do
make ship-hell-execute    # the same, then push
make branch-report-hell   # test every branch and tag on the remote (make ci per ref)
```

# Outside every gate

The same rule as [Rust for Failures](/books/rust4failures.md): nothing in
`make ayce`, `make build` or CI reaches these targets (the Makefile says so),
and no EPIC depends on this book. See
[EPICs are proven on the sample book](/decisions/epics-use-the-sample-book.md).

# Citations

[1] `books/hellbook/bower.lock`, `books/hellbook/bower.toml`, `books/hellbook/src/SUMMARY.md`
[2] `Makefile` (the Hell in a Cell section); commits `f21f2b5`, `0b0ac1e`, `a1a52f3`
