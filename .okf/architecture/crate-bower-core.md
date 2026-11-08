---
type: Crate
title: bower-core
description: The domain kernel — parses directives, groups and orders steps, folds tree states, computes line maps, and reports every error in one located pass. Zero dependencies.
resource: https://github.com/ImperialBower/bower/tree/main/bower-core
tags: [crate, kernel, rust]
timestamp: '2026-11-07T00:00:00Z'
---

# What it is

> The Bower domain kernel: parse annotated book sources into deterministic repo
> plans and tree states. Pure — no I/O, no git, no serialization in the public
> API.

See [the domain kernel pattern](/architecture/domain-kernel.md) for why it is
shaped this way.

# Module layout

| File | Owns |
|---|---|
| `lib.rs` | Crate docs, `BowerError`, the `Errors` collector, `prelude`. |
| `source.rs` | Caller-supplied input: `BookSource`, `Chapter`, `Location`, `RepoName`, `RepoSpec`, `RepoCatalog`, and book parts — `PartMark`, `PartError`. |
| `directive.rs` | The `<!-- bower … -->` grammar: `Op`, `Expect`, `Capture`, `Directive`, and the key-value pair parser. |
| `block.rs` | Fence-aware chapter scan (`Block::extract`), directive↔fence pairing, [fence-part](/model/parts.md) joining (`Part`, `PartGroup`, `Block::fences()`), `include=` resolution, key validation. `Block`, `BlockContent`. |
| `branch.rs` | Lines of history (EPIC-09): `Line`, the per-line fold, `BranchSummary`, `PullRequest`, `PrState`, `branch_name_problem()`. |
| `capture.rs` | What a command printed, made comparable (EPIC-11): `normalize()`, `drift()`, `rewrite()`, `tidy()`, `error_codes()`, `Scrub`. Pure string functions. |
| `step.rs` | Grouping and ordering. `StepId`, `Step`, `group()`, `order()`. |
| `tree.rs` | The tree fold, op semantics, region engine, marker syntax. `TreeState`, `FileBody`, `ShowMark`, `show_marker()`, `assemble()`. |
| `display.rs` | Which span renders and where it lands. `DisplaySpan`, `LineRange`, `BlockDisplay` (with `part`), `analyze()`, `resolve_ranges()`, `resolve_ranges_from()`. |
| `plan.rs` | The front door: `plan()`, `lock_text()`, `BookPlan`, `RepoPlan`, `PlannedStep`, `PlayCell`, `Exercise`, `ExerciseForm`, `CapturedOutput`, `ReplCell`, `Exchange`. |

# The prelude

`use bower_core::prelude::*;` is the one import a consumer needs. It exports
`BowerError`; `Block`, `BlockContent`; `BranchSummary`, `Line`, `PrState`,
`PullRequest`; `Drift`, `ELISION`, `Scrub`, `drift`, `error_codes`,
`normalize`, `rewrite`, `tidy`; `Capture`, `Directive`, `Expect`, `Op`;
`BlockDisplay`, `DisplaySpan`, `LineRange`; `BookPlan`, `CapturedOutput`,
`Exchange`, `Exercise`, `ExerciseForm`, `PlannedStep`, `PlayCell`, `ReplCell`,
`RepoPlan`, `lock_text`, `plan`; `BookSource`, `Chapter`, `Location`,
`PartError`, `PartMark`, `RepoCatalog`, `RepoName`, `RepoSpec`; `StepId`;
`FileBody`, `ShowMark`, `TreeState`, `show_marker`.

Two naming traps worth knowing:

- The top-level plan type is **`BookPlan`**, not `Plan`. `plan` is the function.
- The public step type is **`PlannedStep`**. The internal `Step` is not
  exported.

# Free functions, partly moved

The house rule is no free functions in Rust. `block.rs` follows it since
`89dcc04` — extraction is `Block::extract`, parts are `PartGroup` methods.
The rest of the kernel still has public free functions: `plan`, `lock_text`,
`step::group` / `order`, `display::analyze` / `resolve_ranges`,
`tree::assemble` / `show_marker`, `branch::branch_name_problem` / `bind_prs`,
and the `capture` functions. Moving a public one is a breaking change.

# Dependencies

**None.** The `[dependencies]` table is empty by design and CI asserts it stays
that way (`make purity`). `rstest` is the only dev-dependency. Features that
need a crate — the [bowery block](/architecture/bowery-block.md)'s `pkcore` and
`bowery` — live in the CLI crate instead.

# Lint posture

```rust
#![warn(clippy::pedantic, clippy::unwrap_used, clippy::expect_used)]
```

with two documented allowances: `module_name_repetitions` (because `RepoPlan`
and `RepoName` read better qualified) and `missing_panics_doc` (because library
code has no panic paths).

# Citations

[1] `bower-core/src/lib.rs`, `bower-core/Cargo.toml`
[2] [`bower-spec.md` §8](/references/bower-spec.md)
