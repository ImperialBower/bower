---
type: Decision
title: Book parts are marks beside the chapter list, not a tree around it
description: Decided 2026-09-19 (EPIC-17) — a part is mdBook's own `# H1` in SUMMARY.md, held as a PartMark beside the flat chapter list, ignored by the planner, and drawn as a flat divider in the epub and PDF.
tags: [decision, parts, publishing, book-source]
timestamp: '2026-11-07T00:00:00Z'
---

# The question

How should a book group its chapters under titles ("Part I: …"), so that the
grouping reaches the epub and the PDF as well as the HTML?

Not to be confused with EPIC-24's `part="name"`, which splits one *file*
across several fences — see [one file, several fences](/model/parts.md).

# The decisions

Recorded in EPIC-17 and confirmed when it was built, **19 September 2026**:

1. **mdBook's syntax, not a new one.** A part is an `# H1` in `SUMMARY.md`.
   The HTML target already honours it with no code, so any other spelling
   would make the HTML disagree with the epub. An unlinked list item is a
   draft chapter in mdBook, not a part.
2. **Marks beside the list.** `BookSource` keeps `chapters: Vec<Chapter>` and
   gains `parts: Vec<PartMark { title, first }>`, where `first` names the
   part's first chapter by its `src/`-prefixed path, not by index.
3. **The planner ignores them.** Parts come from the same file chapter order
   does, so they live on `BookSource`; `plan_ignores_parts` pins that a part
   cannot move a step, a tree or a SHA.
4. **A divider, not a heading shift.** In the epub and PDF a part is its own
   page between two chapters.
5. **A part with no chapter is a hard error**, not a warning — Bower refuses
   what mdBook accepts.

# The alternatives rejected

- **A tree, `parts: Vec<Part { title, chapters }>`.** Rejected because it
  rewrote about thirty call sites for a thing the planner never reads; because
  chapters before the first part would need a part with an empty title — "no
  part" as an empty string, a state that should not be writable; and because
  it is not mdBook's model, where `PartTitle` is a sibling of the chapters in
  one flat list.
- **A nested table of contents.** Spiked through pandoc 3.11 on 19 September:
  it nests correctly, but pandoc's heading shift moves the part too, running
  chapters through pandoc reflowed prose and broke Bower's step anchors, and
  the sample template's level-1 heading rule would start styling parts. The
  flat divider matches what mdBook's sidebar shows. Not planned; the recipe is
  kept in the EPIC for whoever reopens it.

# Still open

Two levels ("books" holding parts), part-end tags such as `part-1-end` (the
lean is no), and how the PDF should style the part page.

# What it changed

`hello-playbook` gained three parts. `site_fingerprint` hashes the part marks
when a book has any, so a retitled part is a stale site. See
[hello-playbook](/books/hello-playbook.md) and
[bower publish](/commands/publish.md).

# Citations

[1] `docs/EPIC-17_Chapter_Grouping.md` § Decisions, § Open questions; PR #12 (`4d3a78c`)
[2] `bower-core/src/source.rs` (`PartMark`, `PartError`)
