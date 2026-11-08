---
type: Domain Concept
title: Plan
description: The fully-resolved, ordered list of steps per repository — a pure value, and the kernel's single front door.
tags: [model, kernel]
timestamp: '2026-11-07T00:00:00Z'
---

# What it is

A plan is the fully-resolved, ordered list of [steps](/model/step.md) for a book
— **a pure value**. Given the same [`BookSource`](/model/book.md) and
`RepoCatalog`, `plan()` returns an identical `BookPlan`, down to every tree byte.

```rust
use bower_core::prelude::*;

let plan = plan(&book, &catalog)?;
let step = &plan.repo("failures").unwrap().steps[0];
assert_eq!(step.tag(), "step-001-ch01-hello");
```

# The types

- `BookPlan { repos: Vec<RepoPlan> }`, with a `.repo(name)` lookup. Repos appear
  in **catalog order**, and a repo the book never feeds is simply skipped rather
  than appearing empty.
- `RepoPlan { repo, steps, branches, show_region_markers }` — `branches` is
  every [branch](/model/branch.md) the repo's steps sit on, as
  `BranchSummary` values in first-appearance order (empty for a straight
  line). `RepoPlan::strips_line(line)` tells the renderer whether a line is a
  region marker the page must not show.

The top-level type is `BookPlan`, not `Plan` — the free function is `plan()`.

# What planning does

```
blocks ──group by (repo, step id)──▶ steps ──order──▶ fold each step's TreeState
```

1. Scan chapters fence-aware (`Block::extract`), pair each
   [directive](/model/directive.md) with its fence, join
   [fence parts](/model/parts.md) into one block, resolve `include=` against
   the block library, validate required keys.
2. Partition the blocks: tree blocks go on; play cells, exercise blocks,
   output blocks, PR blocks and REPL transcripts are set aside to bind later.
3. [Group](/model/step.md) tree blocks into steps.
4. [Order](/model/ordering.md) them, and lay out [branches](/model/branch.md).
5. Fold each step into a complete [`TreeState`](/model/tree-state.md).
6. Compute [display spans](/model/display-markers.md) and their line ranges in
   that tree — one `BlockDisplay` per fence of a part block.
7. Bind [play cells](/model/play-cell.md), [exercises](/model/exercise.md),
   [captured outputs](/model/captured-output.md),
   [REPL transcripts](/model/repl.md) and
   [pull requests](/model/pull-request.md).

Every failure along the way is collected, not thrown — see [errors](/model/errors.md).

# The lock text

`lock_text()` renders the plan as [`bower.lock`](/config/bower-lock.md). It lives
in the kernel and is **the only definition of that format** — there is no
parser. `bower status` compares *rendered text*, because a parser would be a
second definition free to disagree with the first.

Bound blocks print under their step — `output <capture> ["cmd"] at=<loc>`
with `> ` lines, `repl "cmd" at=<loc>` with `| ` lines — and a repo with
branches gets a `[<repo>.branches]` table. Fence parts and book parts leave the
lock unchanged.

# Citations

[1] `bower-core/src/plan.rs`
[2] [`bower-spec.md` §2.1, §4](/references/bower-spec.md)
