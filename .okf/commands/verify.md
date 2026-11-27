---
type: CLI Command
title: bower verify
description: Runs each step's declared expectation against a real compiler, on a small pool of workers in a scratch directory outside the book, and reports which of the book's claims are not true.
tags: [command, verification, thesis]
timestamp: '2026-11-07T00:00:00Z'
---

# Usage

```
bower --book <DIR> verify [--repo <NAME>] [--step <ID> | --from <ID>] [--work <DIR>] [--record | --hands-on] [--jobs <N>]
```

`--step` and `--from` conflict. A step id no repo holds is an error
(`no step named \`{id}\` in any repo`) rather than a silent success.

# What it does

Writes each step's [tree state](/model/tree-state.md) to a scratch directory and
runs the repo's `check` and `verify` commands against it, comparing what happens
to what the book claimed. See [expectation](/model/expectation.md) for the
matrix. It also judges every [output block](/model/captured-output.md) and
every [REPL transcript](/model/repl.md) bound to an upheld step, and checks the
book's ```` ```bowery ```` tables (`the book's tables are not true`).

**It never touches git**, so it works before `build` has ever run.

# The verdicts

`Upheld` | `Broken { happened, command, output }` | `Skipped`, where `output`
is both streams in the order they were written.

Output is `ok  ` / `skip` / `FAIL` per step. A failure prints the chapter
anchor, the command, and the last 8 lines of its output. The exit line is
`every claim holds`, or `N claim(s) in the book are not true`.

Each output block gets a row under its step:

| Row | Meaning |
|---|---|
| `ok  ` | Matches. |
| `drft` | Recorded, and no longer matches. |
| `todo` | Not recorded yet. |
| `skip` | Unjudged: the step was not upheld. |
| `time` | An `output="run"` program ran past the timeout and was killed. |
| `err ` | An `output="run"` program could not start. |

All but `ok` and `skip` fail the run. A REPL transcript is judged the way a run
output is.

# Parallel, in document order

Steps run on a pool of workers, `--jobs N` (at least 1), defaulting to the
number of cores, **at most four**. Each step gets its own `tree-NNN` directory,
and each worker its own `target-N` directory — one per worker, not per step, so
twenty steps are four cold builds; not one shared, because every step builds the
same package name and one step could run another's binary. Results are sorted
back into document order before they are reported.

**Stop on first error.** Once one step fails *to run* — a verifier fault, not a
`Broken` verdict — no worker takes a new step, and the error of the earliest
step in document order is returned.

A step that records output (an output block or a REPL transcript) runs with one
build job, one test thread, and `RUST_BACKTRACE=0`, so what it prints is
deterministic.

# Timeouts and the process group

Every command has a timeout: `DEFAULT_TIMEOUT` is 600 seconds, overridden per
repo by `timeout = <seconds>` in [`bower.toml`](/config/bower-toml.md). A
command runs in its own process group; on timeout the whole group is killed
with `kill -KILL -- -<pgid>` (the `--` because Linux procps reads `-<pgid>` as an
option otherwise) and the step is `Broken`. A timed-out run output is `time`,
fails the run, and is never recorded; the message says to make the program
finish or raise `timeout` under `[repos.<name>]`.

# Which toolchain

The inherited `RUSTUP_TOOLCHAIN` is always removed from a step's commands, so
whatever launched `bower` never decides. A tree's own `rust-toolchain.toml` (or
`rust-toolchain`) wins; else the repo's `toolchain` key applies. A step that
records output with neither gets a warning: what it records would depend on this
machine's default compiler.

Before a pinned step's commands, `verify` runs `rustc --version` and discards
its output. On a machine without the pinned toolchain, that is where rustup
installs it — so its install notes never reach a recording — and a failed
install stops the run as the verifier's error, not the book's. The probe is
**held under a lock** across workers: two workers asking rustup for the same
missing toolchain would race; one at a time, the first installs and the rest
find it there.

The test suite has the same problem one level up. Every test in
`bower/tests/verification.rs` that runs a compiler calls `Toolchain::ready()`
first, because `hello-playbook` pins `toolchain = "1.95.0"` and two unguarded
tests racing on a fresh rustup turned the slow lane red (9ff8292). See
[CI lanes](/operations/ci-lanes.md).

# --hands-on

Judges each step on the tree a hands-on reader starts from — its first
parent's tree with only the given files laid over it (see
[the step manifest](/model/manifest.md)) — and reports one row per step:
**exercise** (the claim does not hold yet), **trivial** (it already holds),
**mixed** (refused hands-on), **reading** (nothing is the reader's), or
**unjudged** (`expect="none"`). It reports and exits 0 whatever it finds; it
cannot be combined with `--record`. On the sample book: 7 exercises, 20
trivial, 5 reading.

# --record

Rewrites only the output fences that are drifted or not recorded yet, bottom-up
within a chapter, after checking every chapter path with `check_path`. Then it
re-plans and rewrites `bower.lock`. A fence that still matches is left alone, so
a `[...]` trim survives. A second run prints `nothing to record`. It **never**
writes a REPL transcript: the replies are interleaved with the reader's inputs,
and that is the author's to write.

# Where the scratch directory goes, and why

```
std::env::temp_dir()/bower-verify/<book-dir-name>
```

**Not** the book's `target/`. Most Rust books are themselves cargo workspaces,
and cargo refuses to build a package written inside one.

This is recorded in the source as a real defect: the old `target/bower-verify`
default reported all 20 of the sample book's true claims as false — *and no test
caught it, because every test passes `--work` explicitly*. When the condition
does occur, `verify` now names it rather than reporting every true claim as
false.

That note is worth keeping in mind generally: a test suite that always supplies
an override cannot test the default.

# Known gap

`bower verify` does not run the book's own gate. A real defect was caught by eye
rather than by tool as a result — it is the highest-value open item in
`docs/TECHNICAL_DEBT.md`. (Sequential verification, the other gap once listed
here, was closed on 18 September 2026.)

# Citations

[1] `bower/src/verify.rs`, `bower/src/record.rs`, `bower/src/main.rs`, `bower/tests/verification.rs`, `bower/tests/run_outputs.rs`
[2] [`bower-spec.md` §6](/references/bower-spec.md), `docs/EPIC-02_Verification.md`, `docs/EPIC-11_Diagnostics.md`, `docs/EPIC-25_Repl.md`
[3] Commits 1715314, d2f04c6, feb604e, 286cccc (the pool, `--jobs`, timeouts, the group kill), 9ff8292 (`Toolchain::ready`)
