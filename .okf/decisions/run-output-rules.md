---
type: Decision
title: Run outputs — the command on the block, no shell, exit status not a claim
description: Decided 2026-10-12 — `output="run"` names its command on the block, spawns it without a shell, elides varying lines rather than seeding them, judges only what was printed, and fails verify on a timeout.
tags: [decision, verification, output, run]
timestamp: '2026-11-07T00:00:00Z'
---

# The question

A book wants to show what an example program *prints*, checked on every
verify the way compiler output already is ([captured
output](/model/captured-output.md)). Where does the command live, how is it
run, and what exactly is being claimed?

# The decisions

From the run-output design, **12 October 2026** (shipped in PR #15):

1. **The command sits on the block**, as `run="…"` beside
   `output="run"`. It sits next to the output it produced, the caption shows
   the reader what to type, and adding an example needs no config edit.
2. **Elide, don't seed.** Output that varies run to run is matched with
   `[...]` lines. The book shows the program as written, not a version altered
   to be testable — *Rust for Failures*' Gemini example keeps its clock-seeded
   shuffle.
3. **A unit variant plus a field.** `Capture::Run` with the command in
   `CapturedOutput.run`, not `Capture::Run(String)`: `Capture` stays `Copy`,
   and `Capture::all()` stays meaningful for coverage.
4. **Exit status is not a claim.** The step's [`expect`](/model/expectation.md)
   already says whether the code builds and its tests pass; a run output says
   only what was printed.
5. **`DEFAULT_CHECK` stays `cargo check`.** `--all-targets` is opt-in per book.
6. **No shell.** A run command is whitespace-split and spawned the way `check`
   and `verify` are — no `sh -c`. One execution model for every command Bower
   runs; a book that needs a pipeline writes a script into its tree.
7. **A timeout fails `verify`** with its own `OutputResult::TimedOut`, rather
   than reusing `Unjudged`, which passes.

# The alternatives rejected

- **Named commands in `bower.toml`**, and a cargo-aware `example=`
  shorthand — both rejected for decision 1.
- **Seeding the program** so its output is fixed — rejected for decision 2.
- **Running through a shell** — rejected for decision 6; a test pins that a
  quoted or piped command is spawned literally.

# What followed

The [REPL control](/decisions/repl-seam-is-eval.md) reused all of it: a
`repl="…"` command has the same shape as `run=`, and `bower verify` judges a
transcript as a run output.

# Citations

[1] `docs/superpowers/specs/2026-10-12-run-output-design.md` § 9 Decisions; `docs/superpowers/plans/2026-10-12-run-output.md`
[2] `bower/tests/run_outputs.rs`; commits `710ae33`, `986f21e`
