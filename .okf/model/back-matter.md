---
type: Domain Concept
title: Back matter — the generated indices
description: An index="failures|steps|files" directive marks where generated back matter goes. The rows are a pure fold over the plan and the book's recorded output, so they cannot drift from the code.
tags: [model, kernel, rendering, indices]
timestamp: '2026-11-16T00:00:00Z'
---

# What it is

A book about failing should be indexed by its failures. The author decides
where an index goes and what heading it sits under. Bower writes what the index
says:

```markdown
## Failures

<!-- bower index="failures" -->
```

| `index=` | Lists |
|---|---|
| `failures` | Every `compile_fail` and `test_fail` step, with what its [captured output](/model/captured-output.md) shows: rustc error codes, lints at `deny` or `forbid`, and failing tests. A table by code or lint follows, and failures with neither are listed under "No error code or lint". |
| `steps` | Every step, per repo, in `seq` order — the book's own version of the repository's `STEPS.md`. |
| `files` | Every path the book wrote, and the steps that created, changed, and deleted it. |

`repo="…"` may narrow an index to one repo. Nothing else may ride along.

# The kernel half

`IndexPlacement::locate` finds placements the way `HomeBlock::locate` finds
home blocks: fence-aware, never a block, never a step, never in the lock.
They land on `BookPlan::indices`. `BackMatter::new(book, plan)` folds the plan
into:

* **The spine** — one `StepRef` per step: tag, subject, expectation, anchor,
  and chapter title (`Chapter::title`, the one title rule). Everything else
  holds an index into it.
* **Failures** — each with `Evidence` read only from recorded output
  (`Recorded::failure_codes`, `failure_lints`, `failing_tests`, `headline`).
  Nothing is guessed from the tree. A `clippy::` lint links through the
  repo's `[links] lint` template.
* **File biographies** — a tree diff against each step's **first parent**, not
  `seq - 1`, so a branch step diffs against its own line. A touch that writes
  the same bytes is not a change, and a re-created file is created twice.

Four [errors](/model/errors.md): `IndexConflictingKeys`, `IndexDuplicate`
(reported at the second placement), `IndexOnEmptyRepo`, and
`IndexSharedStepId`, for an index over a step id two repos share (both steps
would get the same anchor). An unknown `repo=`
is `UnknownRepo`, and `index="play"` is `BadValue` until a target renders play
cells.

# The render half

`bower::backmatter::Indices::renders` puts each index in place of its
directive. It uses the same `Renders` seam as the home page's blocks, so
html, epub, and pdf list the same rows. They differ only in links:

| Target | Step link | Extra |
|---|---|---|
| HTML | `../ch04.md#step-<id>`, relative to the placement | — |
| epub, PDF | `#step-<id>` | PDF rows add `p. N` through raw Typst `counter(page).at(<step-<id>>)` |

To make those fragment links resolve, step anchors outside HTML are pandoc
spans (`[]{#step-<id>}`), not `<a id>`. Pandoc's Typst writer drops raw HTML,
and Typst refuses a link to a missing label. The HTML anchor is unchanged byte
for byte.

# Proven on

`hello-playbook`'s `appendix-back-matter.md`: three failures (ch04's two and
ch07's branch experiment), step 013 under E0308, step 011 with
`tests::greet_ignores_stray_whitespace`, and `src/scratch.rs` created 013,
changed 014, deleted 020.

# Citations

[1] `bower-core/src/backmatter.rs`, `bower-core/src/capture.rs`, `bower/src/backmatter.rs`
[2] `docs/EPIC-12_Back_Matter.md`
