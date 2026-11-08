---
type: Roadmap
title: The build plan — phases 1 to 6, and the EPICs
description: Phases 1 to 4 are built; Phase 5, migrating Rust for Failures, is in flight with eleven steps; EPIC-01 to EPIC-25 with their status as of 2026-11-07.
tags: [roadmap, status, phases, epics]
timestamp: '2026-11-07T00:00:00Z'
---

# The plan, and where it stands

| Phase | Contents | Status |
|---|---|---|
| **1 — kernel** | `bower-core` parser, plan, tree fold, region + display engines, error enum; `bower-testkit` alongside, fixtures first. | Built |
| **2 — replay** | `build`, `plan`, [`bower.lock`](/config/bower-lock.md), deterministic commits, tags, trailers, `STEPS.md`. | Built |
| **3 — verify** | The [`expect`](/model/expectation.md) matrix, per-step verification. *"The phase that makes the tool worth having."* | Built |
| **4 — surfaces** | [preprocessor](/architecture/mdbook-bower.md), [`push`](/commands/push.md), [`status`](/commands/status.md), and (beyond the original scope) [`publish`](/commands/publish.md) for html, epub and PDF. | Built |
| **5 — migration** | Stand up *Rust for Failures*, move the DIARY/doc-comment material chapter by chapter, generate the repo for real. | **In flight** |
| **6+ — publishing maturity and authoring bridges** | See [the publishing ladder](/roadmap/publishing-ladder.md) and [authoring bridges](/roadmap/authoring-bridges.md). | Not started |

Past the original plan, the spec gained **§17, embedded apps** (EPIC-21): the
poker table and the REPL control.

# The EPICs

Status as read from each EPIC's own header, corrected where the header is
known to be stale (noted).

| EPIC | Title | Status |
|---|---|---|
| 01–08 | Replay, verification, preprocessor, status, push, publish, PDF, site branch | Closed — the phase-4 surfaces |
| 09 | Branches, merges, and pull requests | Shipped 14 September 2026 (PRs #6–#8). See [branch](/model/branch.md), [pull request](/model/pull-request.md). |
| 10 | Voice — the book as the source of truth for the ear | Phase 0 spike done (`docs/spikes/bower-voice-spike/`); phases 1–5 not started |
| 11 | Captured diagnostics | Shipped, PR #5 (`d8f24a4`). *Header still says "In progress".* See [captured output](/model/captured-output.md). |
| 12 | Generated back matter — the failure index | Planned |
| 13 | Exercises, finished | Planned; base exercises shipped earlier in PR #4 |
| 14 | `bower follow` — the reader's CLI | Planned |
| 15 | The scrubber | Planned |
| 16 | Editions | Planned — M2 of the publishing ladder |
| 17 | Parts — grouping chapters under a title | Built 19 September 2026, PR #12. See [book parts are marks](/decisions/book-parts-are-marks.md). |
| 18 | Figures (spike) | Built 10 October 2026, PR #14. See [the figures method](/decisions/figures-method.md). |
| 19 | The table in the page — pkarena0-web | Shipped 19 October 2026 (`4ab0259`), then superseded by EPIC-21. *Header still says "last commit pending".* |
| 20 | bowery — a poker table control, configured not compiled | Shipped in its own repository: bowery v0.1.0 (22 October), v0.2.0 (24 October), v0.3.0 (25 October 2026) |
| 21 | The `bowery` block | Built 25 October 2026, PR #20. See [the bowery block](/architecture/bowery-block.md). |
| 22 | Book branch reports | Built, PRs #18 and #19. *Header still says "Planned".* See [bower branch-report](/commands/branch-report.md). |
| 23 | Sage — checked mathematics (spike) | Planned, filed 25 October 2026; nothing built |
| 24 | One file, several fences | Built 31 October 2026, PR #21. See [one file, several fences](/model/parts.md). |
| 25 | Command REPL control | Built 1 November 2026, PR #23; the scripted browser check is deferred. See [the REPL control](/model/repl.md). |

Two defect documents, both fixed: `DEFECT_Path_Traversal.md` (path traversal via
book-controlled `file=` paths, found in review 2 September 2026, reproduced and
regression-tested) and `DEFECT_Review_Findings.md` (three bugs found by review —
scaffolding deleted at step 1, so every generated repo shipped with no licence
file; `verify --step` broken on multi-repo books; `show=` ignored at render
time). Each fix landed with a failing test first.

# Where Phase 5 actually is

[*Rust for Failures*](/books/rust4failures.md) has **eleven steps** over four
chapters, a checked poker table, a live REPL, and has been pushed to
`abstecker/rust4failures`. The next concrete task is ch02, "Cards"; behind it,
the chapter map over *pkcore*'s `DIARY.md`.

A third book, [*Hell in a Cell: Rust Edition*](/books/hellbook.md), was added
on 19 September 2026 beside it: fifteen steps, a draft. Neither book is
reached by any gate.

`BACKLOG.md` and the `README` both still describe *Rust for Failures* as
smaller than its lock file does. The lock is generated; trust it.

# Citations

[1] [`bower-spec.md` §11, §17](/references/bower-spec.md), `docs/EPIC-*.md`, `BACKLOG.md`
[2] `books/*/bower.lock`
