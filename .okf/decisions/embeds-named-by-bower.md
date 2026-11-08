---
type: Decision
title: The poker table is the one embed bower knows by name — a reversal
description: EPIC-19 (18 October 2026) ruled that bower knows nothing about an embedded app; EPIC-21 (built 25 October 2026) reversed that for the poker table, which bower now checks against pkcore before rendering.
tags: [decision, embeds, bowery, reversal]
timestamp: '2026-11-07T00:00:00Z'
---

# The question

When a chapter embeds a running app — a figure that redraws, a table a reader
can play — should bower know what it is?

# The general rule, and its exception

**The rule (spec §17, from EPIC-18 and EPIC-19):** the picture is the embed. A
chapter writes an ordinary image; a script in the book's own `theme/` upgrades
it in the browser, and gives up silently when it cannot. Bower injects nothing
and knows nothing about the script. The kernel never sees the embed, so
`bower.lock` cannot move. EPIC-19 put pkarena0-web's table into *Rust for
Failures* this way.

**The exception (spec §17.1, EPIC-21):** a ```` ```bowery ```` fence. Filed
19 October 2026, built 25 October 2026 (PR #20). Bower checks every such block
at build time against pkcore's rules, prints every problem as chapter:line,
and renders a live `<bowery-table>` in HTML and a drawn still in the epub and
PDF. See [the bowery block](/architecture/bowery-block.md).

# Why it was reversed

"Bower knows nothing" was right for one opaque app. It is wrong for a control
whose whole value is its configuration. A wrong config — like the one pkcore
itself shipped for "The Hand" (pkcore DEFECT_040) — would have reached readers
unchecked, and every still was a hand-run Playwright screenshot. With the
check in place, dropping the pre-fix `the_hand.yaml` into the book stops
`make failures` with seven findings; the fixed file passes.

# What did not change

- **The kernel still never sees it.** A fence with no directive is ordinary
  content. The plan, the lock and every step SHA are unchanged.
- **Every other embed follows the general rule.** The table is the one embed
  bower knows by name.
- **The fingerprint.** EPIC-19's hashing of `book.toml` and `theme/**` into
  `site_fingerprint` stays; it is general and correct.

# Rulings made while building

Recorded in the EPIC-21 merge commit and § Status:

- bower takes pkcore as a **direct optional dependency**, to read a `hand:`
  file itself (file-relative YAML errors, no text inlining).
- The module is behind a default-on `tables` feature; `make minimal` builds
  without it.
- `Tables` is a type with associated functions, not free functions.
- `bower build` checks tables too, not only `verify` and the preprocessor.
- **Odds on paper are drawn as the page opens with them.** The alternative —
  never print odds on paper, because a preflop percent is Monte Carlo and
  32-bit wasm samples differently from 64-bit native — was weighed and not
  taken; at The Hand's `still: river` the percents are exact.

# Citations

[1] [`bower-spec.md` §17, §17.1](/references/bower-spec.md)
[2] `docs/EPIC-21_Bowery_Block.md` § Summary, § Status, "Open decision: odds on paper"; `docs/EPIC-19_Table.md`; PR #20 (`278d962`)
