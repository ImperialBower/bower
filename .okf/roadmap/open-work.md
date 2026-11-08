---
type: Roadmap
title: Open work — backlog and technical debt
description: A snapshot of what is outstanding as of 2026-11-07, with pointers to the two files that are authoritative and change often.
tags: [roadmap, backlog, technical-debt]
timestamp: '2026-11-07T00:00:00Z'
---

> **This is a snapshot, not a source of truth.** `BACKLOG.md` and
> `docs/TECHNICAL_DEBT.md` are the live documents and move faster than this
> concept does. Read them before acting on anything here — and note that
> `BACKLOG.md` carries [stale claims](/books/rust4failures.md) about book size
> ("seven chapters, twenty steps" for the sample, which has nine and thirty).

# In flight

Migrating [*Rust for Failures*](/books/rust4failures.md) — spec §11
[Phase 5](/roadmap/phases.md). Next concrete task: ch02, "Cards" — Gemini's
`card_gemini.rs` as a `compile_fail` example and its dealt hand as an
`output="run"`. Then the chapter map over *pkcore*'s `DIARY.md`.

# Next up — not started

From `BACKLOG.md` § Next up:

- **`--target ipynb`** — see [the notebook target](/roadmap/notebook-target.md).
  A Python proof of concept sits at `docs/spikes/bower-jupyter/bower-ipynb-poc/`.
- **Back matter** (EPIC-12) — step, failure and file indices.
- **Exercises, finished** (EPIC-13) — `tests=`, `solution=`, `reveal=`.
- **`bower follow`** (EPIC-14) — a light reader's CLI.
- **The scrubber** (EPIC-15) — time travel over the tree, HTML only.
- **Editions** (EPIC-16) — M2 of [the publishing ladder](/roadmap/publishing-ladder.md);
  owns `[book] version`.
- **Sage** (EPIC-23, spike) — seven ways to put checked SageMath in a book.
- **Figures** — the EPIC that would make M3 the documented way a book draws;
  see [the figures method](/decisions/figures-method.md).
- **Forges** — `docs/DESIGN_Forges.md`: a self-hosted Forgejo per book, and
  the first way to test the `Forge` trait end to end.
- **Voice** (EPIC-10) — phase 1 onward.
- **Authoring bridges** — see [authoring bridges](/roadmap/authoring-bridges.md);
  scoped only after Phase 5.

# Technical debt worth knowing about

`docs/TECHNICAL_DEBT.md` holds 44 open and 18 closed items (by checkbox
count; last re-checked 26 October 2026). The ones that shape how much to trust
the tool:

| Item | Why it matters |
|---|---|
| **`bower verify` does not run the book's own gate.** | A real defect was caught by eye rather than by tool as a result. |
| **`GitHubForge` is untested**, releases included. | Has already cost two real defects. It is the one component that touches the network. |
| **The push gate identifies a book by directory basename.** | The [marker guard](/commands/push.md) is otherwise the strongest safety rule in the system; this is its weak joint. |
| **`bower push` ignores lock drift.** | It checks site staleness but not whether the plan is current. |
| **A push never prunes a tag.** | Tags from earlier shapes of a book stay on the remote; [branch reports](/commands/branch-report.md) show them. |
| **One copyleft crate in the tree** — `uluru`, MPL-2.0, via `gix-pack`. | Allowed deliberately in `deny.toml` and recorded, not accidental. |

**Closed since the last snapshot:** verification is no longer sequential. Since
18 September 2026 steps verify on a worker pool (`--jobs`, default up to 4),
each with its own tree directory, with a per-command timeout and results
reported in document order. See [bower verify](/commands/verify.md).

# Still-open spec questions

Four of ten, all in unbuilt territory: wheel distribution for notebooks,
`expect` for play cells, JupyterLite/pyodide, and whether `devenv.nix` is
hand-authored or derived from `bower.toml` + `rust-toolchain.toml`.

# Documentation drift worth fixing

- `README.md` documents the elision leader as `// ⋯ 9 lines elided`. The code
  emits ASCII `...`, and a test named
  `elision__is_ascii_so_every_font_can_render_it` pins it that way — the
  Unicode character was removed because a font lacked the glyph and xelatex
  dropped it silently. See [display markers](/model/display-markers.md).
- `README.md` calls *Rust for Failures* "one chapter so far", and does not
  mention *Hell in a Cell*.
- Three EPIC headers are stale: EPIC-11 ("In progress"), EPIC-19 ("last commit
  pending") and EPIC-22 ("Planned") are all built. See
  [the EPIC table](/roadmap/phases.md).

# Citations

[1] `BACKLOG.md`, `docs/TECHNICAL_DEBT.md`, `README.md`
