---
type: Domain Concept
title: Fence parts — one write, several fences
description: A part="name" key that lets one block's code be written as several fences with prose between them, joined into one write, one step, one commit (EPIC-24).
tags: [model, kernel, authoring, assembly]
timestamp: '2026-11-07T00:00:00Z'
---

# What it is

A chapter that walks a reader through a file a few lines at a time used to have
no checked way to do it. Splitting a `create` into a `create` plus `append`s
in one step is refused (`DuplicateFileInStep`), and splitting it across steps
needs commits whose trees cannot compile.

`part="name"` solves it. The first fence's directive carries `part` and every
key the block needs; each later fence carries only `<!-- bower part="…" -->`
— naming itself, since names within a group must differ — and, optionally,
its own `show=`. From the sample book's ch04:

````markdown
<!-- bower repo="hello-playbook" step="greet-lib" file="src/lib.rs" msg="…" part="header" -->
```rust
//! A greeting, and nothing else.

// bower:begin mods
// bower:end mods
```
Prose about the empty region…
<!-- bower part="greet" -->
```rust
// bower:begin greet
pub fn greet(name: &str) -> String { … }
// bower:end greet
```
````

# The rules

- The fences join, in document order, into **one `Block`** (`Block.parts`), so
  steps, trees and the lock never learn the word. Proven by the property
  `a_fence_cut_into_parts_is_the_same_write`: cutting any `create` fence into
  parts leaves every tree unchanged. When the sample book's ch04 `greet-lib`
  was rewritten in two parts, all 35 replayed refs kept their SHAs.
- A group ends at the next directive that is not a continuation, or at the end
  of the chapter. It never crosses chapters and never comes from the block
  library. A single part is just an ordinary block.
- Only ops that write text can be split: `create`, `replace`, `region`,
  `append`.
- A continuation is recognised by carrying `part` and naming no repo and no
  `include`. It inherits everything else from its head — except `show=`.
- Every fence must be in the head's language — the info string's first token,
  so `rust` and `rust,ignore` agree.

# On the page

Each fence renders with its own header and its own line range, anchored in
order, so a short part (a lone `}`) lands after the part before it. A
continuation's header says `part k of n`; the checkout line appears only after
the last part; in HTML each header carries a whole-file popup. See
[display markers](/model/display-markers.md) and
[the preprocessor](/architecture/mdbook-bower.md).

# Errors

| Error | Rule |
|---|---|
| `PartWithoutHead` | A continuation with no head before it in the chapter. |
| `DuplicatePart` | Two parts of one group share a name. |
| `PartForeignKey` | A continuation carries a key other than `part` or `show`; or a head puts `part` on an op that writes no text. |
| `PartLanguageMismatch` | A part's fence language differs from its head's. |

# A naming trap

These are **fence parts**, EPIC-24. They have nothing to do with **book
parts**, EPIC-17 — the `# Part title` lines in `SUMMARY.md` that group
chapters for a reader and become `PartMark`s on the
[book source](/model/book.md). See
[book parts are marks](/decisions/book-parts-are-marks.md).

# Citations

[1] `bower-core/src/block.rs` (`Part`, `PartGroup`, `Block::fences`), `bower-core/src/plan.rs`, `bower-core/src/display.rs`
[2] [`bower-spec.md` §3.3](/references/bower-spec.md), `docs/EPIC-24_Parts.md`
[3] `bower-testkit/tests/properties.rs`, commit `7ce8f68` (PR #21)
