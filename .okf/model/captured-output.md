---
type: Domain Concept
title: Captured output
description: What a step's check or verify command — or a program the block names itself — printed, recorded as a fence in the chapter and checked by bower verify.
tags: [model, verification, rendering]
timestamp: '2026-11-07T00:00:00Z'
---

# What it is

An `output="check"`, `output="verify"` or `output="run"` directive, followed by
a fence, binds to a [step](/model/step.md) the way a
[play cell](/model/play-cell.md) does: an explicit `step=`, else the nearest
preceding code block of the repo. It never touches a tree, so recording one
moves no SHA.

The fence holds the **normalized** output of that command at that step. An
empty fence means "not recorded yet".

| Capture | Whose command | Since |
|---|---|---|
| `check` | The repo's `check` from [`bower.toml`](/config/bower-toml.md) | EPIC-11 |
| `verify` | The repo's `verify` | EPIC-11 |
| `run` | The block's own `run="…"` — the book's example program | `986f21e`, 12 Oct 2026 |

`Capture` stays `Copy`; a run output's command lives beside it in
`CapturedOutput.run: Option<String>`. A step's outputs are a `Vec`, in document
order.

# Run outputs

`output="run" run="cargo run -q"` records what the example program itself
printed — the verified-output claim for a book's examples. The settled rules
(see [run-output rules](/decisions/run-output-rules.md)):

- The command sits on the block, whitespace-normalized. **No shell** — it is
  split on whitespace, so a pipe is just an argument.
- **Exit status is not a claim.** Only what was printed is compared. No stdin.
- It runs only where the step must compile: under `pass` or `test_fail`.
- A program that runs past the repo's `timeout` fails verify (`TimedOut`) and
  is never recorded.

Two run outputs on one step are legal as long as their commands differ.

# Normalization

Eight rules, in order, all pure kernel code (`bower-core/src/capture.rs`):
CRLF to LF; ANSI escapes removed; the scratch tree, target directory, and
`$CARGO_HOME` replaced; cargo's status lines dropped; the panicking thread's ID
removed; `; finished in N.NNs` removed; runs of `test … ok` lines sorted;
trailing whitespace and outer blank lines trimmed. Cargo's summary lines
(`error: could not compile …`) stay.

Rule 4 matches cargo's exact layout — the verb right-aligned in a
twelve-column field — so a program's own indented line that happens to start
with a verb (`  Running total: 47`) is kept. It was narrowed for run outputs.

# Matching

A fence without a `[...]` line must equal the live output. A `[...]` line
stands for zero or more lines; the other lines must appear in order, and a
piece at either end is anchored there. For a run output, elide with `[...]`
rather than seeding the fence.

# The verifier

Only an **upheld** step's outputs are judged. A step with an output block runs
with one build job, one test thread, and `RUST_BACKTRACE=0`. Rows are
`ok` / `drft` / `todo` / `skip`, plus `time` and `err ` (the program could not
be run). A drift or a missing recording fails
[`bower verify`](/commands/verify.md). `--record` rewrites only drifted and
missing fences — `run` fences included — then the
[lock](/config/bower-lock.md).

# In the lock

```
011 test-that-fails expect=test_fail …
    output verify at=src/ch04-tests-and-failing-on-purpose.md:113
    > [...]
002 hello-runs expect=pass …
    output run "cargo run -q" at=src/ch01-a-repo-that-builds.md:48
    > Hello, world!
```

Rewording a recording changes the lock, so it is a reviewable diff.

# Errors

| Error | Rule |
|---|---|
| `OutputUnbound` | No preceding step to attach to. |
| `OutputUnknownStep` | Names a step that does not exist. |
| `OutputConflictingKeys` | Carries a tree key, `notebook`, `exercise`, `expect`, `include`, or a line key (`branch`, `from`, `merge`, `pr`). |
| `OutputDuplicate` | A second block for one step with the same capture — and, for `run`, the same normalized command. |
| `OutputNeverRuns` | `Capture::runs_under`: `check` runs unless `expect=none`; `verify` and `run` only under `pass` or `test_fail`. |
| `RunCommandMissing` | `output="run"` without a non-blank `run=`. |
| `RunCommandMisplaced` | `run=` on anything but an `output="run"` or a [`repl`](/model/repl.md) block. |

# Citations

[1] `bower-core/src/capture.rs`, `bower-core/src/directive.rs` (`Capture`), `bower-core/src/plan.rs`, `bower-core/src/block.rs`
[2] `bower/src/verify.rs`, `bower/src/record.rs`, `bower/tests/run_outputs.rs`
[3] `docs/EPIC-11_Diagnostics.md`, `docs/superpowers/specs/2026-10-12-run-output-design.md`, commits `710ae33`, `986f21e`
