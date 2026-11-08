---
type: Decision
title: How a book draws a figure — M3 for the sample, M7 for the poker books
description: Decided 2026-10-10 by measurement (EPIC-18 spike) — authored SVG plus figures.js for a book with a handful of figures; a drawing crate fed from data at build time for the poker books.
tags: [decision, figures, publishing, spike]
timestamp: '2026-11-07T00:00:00Z'
---

# The question

A figure must be interactive in the HTML book and a correct still picture in
the epub and the PDF. Which way of drawing it should a bower book use?

# How it was settled

Not by argument: by a gallery. EPIC-18 (built 10 October 2026, PR #14) carries
five methods side by side in `hello-playbook`'s figures appendix, each drawing
the same two figures, each scored on the same twelve criteria — two more were
measured off-book. The measurements ship in the book, so a later pandoc or
Typst that breaks a method shows up in `make figures-check`.

# The decisions

**The sample book: M3, authored SVG with `figures.js`.** The only method that
adds no tool at all; it loses nothing on paper; with script off or from
`file://` it degrades to correct stills; and it is the cheapest on the page
(51 KB for both figures' first state). Its measured minuses: layout is
arithmetic done by hand; one file per state, kept consistent only by care; a
plain `<img>` cannot follow the dark theme; and one tab stop per cell makes
the keyboard path long (717 stops on the appendix page). The fix named for the
last is one stop per figure with arrow keys inside.

**The poker books: M7, a drawing crate fed at build time.** Many states, and
numbers that must be right: M7 draws every state from data with one function,
so a new state is data, not code, and screen and paper cannot drift. The
numbers come from pkcore run **natively** at build time, written into the
fixture and tested against an independent count — not computed in the page.

# The alternatives rejected

- **M4** — M3 without the script; buys nothing M3 lacks.
- **M2** — draws twice, kept in step only by a shared file.
- **M5 (Mermaid)** — needs mmdc and its own Chromium, loses every label on
  paper unless its HTML labels are off, and makes the grid 116 KB.
- **M6, pkcore in the page** — 169 KB raw on top of the drawing, and found
  wrong on two of 169 hands. The test, not the picture, caught pkcore.
- **M1 (iframe)** — out for any book: an offline reader gets an empty frame.

# What followed

The poker drawing crate became bowery's `draw` (EPIC-20), which bower links
for table stills since EPIC-21 — see
[embeds named by bower](/decisions/embeds-named-by-bower.md). Hashing `theme/`
into the site fingerprint, which the spike left to a later EPIC, was done by
EPIC-19 on 18 October 2026. The Figures EPIC that would make M3 the documented
way is not yet written. See [figures](/operations/figures.md).

# Citations

[1] `docs/EPIC-18_SPIKE_Figures.md` § Recommendation; `docs/spikes/figures/SCORECARD.md`; PR #14 (`c634033`)
[2] `BACKLOG.md` § Next up ("Figures")
