# EPIC-18: Figures — a bake-off of ways to draw once and read three times (SPIKE)

## Summary

- **Builds:** a comparison, not a feature. Seven ways to put a *figure* in a
  chapter — a diagram that is interactive in the HTML book and a static
  picture in the epub, the PDF, and the markdown — each built against the
  same two figures and scored on the same twelve criteria.
- **Why:** `docs/spikes/component_library/` shows nine poker panels worth
  having in a book, and `pkarena0-web` shows pkcore running in the browser.
  Between "paste the export in" and "draw it in Rust" lie several real
  designs, and the right one is not obvious from an armchair. Picking one
  without measuring is how a book ends up with a diagram that vanishes on
  paper — the EPIC-17 failure, again.
- **Shape:** two fixtures (a gate graph for the sample book, a hand-range
  grid for the poker books), one check script that pushes an SVG through
  mdBook, pandoc, and Typst, and one scorecard every method fills in.
- **Proves it:** every method's row in § Scorecard holds a measured number
  or a recorded "cannot", and § Recommendation names the method the Figures
  EPIC should build, with its minuses stated.
- **Status:** Spike filed 8 October 2026 at `e87924c`, reframed as a
  bake-off the same day. Nothing built. Every row below is Planned.

---

## Context

### What the spike folder holds

`docs/spikes/component_library/` is an export from a design tool, untracked
as of `e87924c`. One page, `Poker Component Library.dc.html` (42.8 KB),
declares nine panels as `<section data-screen-label="…">` blocks: Hand
Replayer (line 39), Board and Hole Cards, Equity Bar, Stack and Pot, Action
Timeline, Hand Range Grid (line 156), GTO Strategy Mix, Range vs Range, and
Combo Breakdown. The page is a template: its markup sits inside `<x-dc>`
(line 9), loops are `<sc-for list="{{ seats }}" as="s">`, and the state
lives in `class Component extends DCLogic` (line 258), which also carries
four theme tables ported from `ImperialBower/pkarena0-web` (`github.md`).

- **It needs a runtime.** `support.js` (69 KB, "GENERATED from
  dc-runtime/src/*.ts") compiles the template with React 18.3.1 and Babel
  that it fetches at load time from unpkg (`support.js:1143-1147`); the page
  pulls fonts from Google (`…dc.html:11-12`).
- **It draws with divs.** The page has zero `<svg>` elements. There is no
  static picture to extract; a static form has to be made.
- **Its numbers are typed in.** "55.3% preflop range equity", "27 value
  (67.5%)", "GTO target 72 : 28" are literals in the template. Nothing
  computed them.
- **Its interaction patterns are the ones a book wants.** Step through a
  street and every panel follows; hover a cell and a legend fills in; flip
  a view with chips.

### What pkarena0-web holds

`ImperialBower/pkarena0-web` compiles `pkcore` 0.12.1 to wasm with
`wasm-bindgen` and drives an SVG table from vanilla modules: `www/js/table.js`
(12.5 KB), `www/js/replay.js` (6.3 KB), `www/js/main.js` (68 KB). The engine
exports `init_game`, `human_action`, `next_hand`, `get_state`, and
`parse_hand_collection` (its `src/lib.rs`), all returning JSON. As served on
8 October 2026, `pkarena0_web_bg.wasm` is 2.19 MB and its glue 18 KB.
Building it needs `wasm-pack` and the `wasm32-unknown-unknown` target.
`pkcore` is MIT OR Apache-2.0 on crates.io (0.15.2 current); pkarena0-web is
GPL-3.0-or-later, and both are the author's to change.

### What bower does with a picture today

- **Static images already cross all three targets.** `book_assets` records
  every non-markdown file under `src/` (`bower/src/publish.rs:815-820`),
  because "guessing at a list of image extensions instead would drop the
  next `.svg` or `.csv` a chapter links" (`publish.rs:811-813`).
  `copy_assets` mirrors them for pandoc and Typst (`publish.rs:871-887`), and
  `rebase_asset_links` fixes paths for the single-file targets
  (`publish.rs:569`). *Rust for Failures* uses this now
  (`books/rust4failures/src/prelude/ch00_-thelos.md:26`).
- **Rendering already forks per target.** `render_plan` passes the `Target`
  to `render::chapter` (`publish.rs:533`); `wrap_box` emits a `<div>` for
  HTML and a blockquote for epub and PDF (`bower/src/render.rs:586-605`).
- **A book can load its own script and stylesheet.** The sample book ships
  `additional-css = ["theme/step-meta.css"]` (`books/hello-playbook/book.toml:17`).
  mdBook's `additional-js` is the same mechanism, unused so far.
- **The PDF is pandoc → Typst, not a browser** (`publish.rs:1157-1210`).
  Typst's `image()` reads SVG but knows no CSS variables, stylesheets, web
  fonts, or script. pandoc keeps raw HTML blocks in an epub and drops them
  from Typst, silently.
- **Figures are invisible to the site fingerprint.** `site_fingerprint`
  hashes the lock, chapters, and parts (`publish.rs:987-1004`), never an
  asset. Redrawing a figure leaves `bower status` saying the site is in
  sync. This is true of every method and is measured once.

### Tools on the authoring machine, 8 October 2026

Present: mdbook 0.4.52, pandoc 3.11, typst 0.15.1, `wasm-pack`, node (via
asdf), a Playwright Chromium cache, `rsvg-convert`, `inkscape`,
`mdbook-embed`. Absent: the `wasm32-unknown-unknown` target,
`mdbook-mermaid`, `mdbook-graphviz`, `mdbook-d2`, `d2`, `dot`, `bun`, `deno`.
"New tool" in the scorecard means not in `bin/check-dependencies` today,
whether or not it happens to be on this laptop.

This EPIC does **not** touch the plan, the lock, a step, a tag, a commit, or
a SHA. A figure is reading matter; the generated repository never sees it.
`bower-core` is not changed: `Directive` (`bower-core/src/directive.rs:188`)
binds to a fence and a step, and a figure has neither. The sample book is
not edited; every method embeds its figure in a **copy** of `hello-playbook`
under `target/`, as EPIC-17 measured parts on a copy. Nothing ships to a
real book until § Recommendation is written and a Figures EPIC follows.

---

## Status

| Component | Status |
|---|---|
| Harness — two fixtures, the three-target check script, the scorecard | Planned |
| M1 — the export as-is, in an iframe (React + Babel from a CDN) | Planned |
| M2 — one panel lifted to a vanilla custom element, DOM-drawn | Planned |
| M3 — the SVG is the figure: authored SVG, script upgrades it in place | Planned |
| M4 — no script: SVG `<title>` and `:hover` only | Planned |
| M5 — text diagram compiled at build time (Mermaid / D2 / Graphviz) | Planned |
| M6 — pkcore in wasm, JavaScript draws (pkarena0-web's `table.js`) | Planned |
| M7 — Rust draws the SVG, built for the host and for wasm | Planned |
| Method-independent — `site_fingerprint` covers `src/figures/` | Planned |
| Scorecard filled, § Recommendation written | Planned |

---

## Goals

- Every method builds the **same two figures**, so the comparison is of
  methods and not of diagrams.
- Every method is scored on the **same criteria**, measured, not estimated.
  A criterion a method cannot meet is recorded as "cannot", which is a
  result.
- The pluses and minuses are written **after** measuring. The expectations
  under each method below are hypotheses; the scorecard replaces them.
- The spike ends with a **recommendation and its minuses**, not a feature.
  The Figures EPIC that follows inherits a decision with evidence under it.

## Scope

### The two fixtures

- **F-gate** — the sample book's gate as a dependency graph: `ayce` and
  what it depends on, which grows chapter by chapter
  (`books/hello-playbook/src/ch02-the-gate.md:5-6`: "what varies is what it
  depends on, and that list grows as the book does"). Three states:
  `GATE := build` (`ch02-the-gate.md:16`), `build fmt lint`
  (`ch03-lints-and-format.md:54`), `build fmt lint test audit`
  (`ch05-supply-chain.md:48`). Interactive form: hover a node for its
  command; chips step the graph ch02 → ch03 → ch05. Static form: the graph
  at one chapter. Data: `gate.json`, hand-written from those three blocks.
- **F-grid** — the Hand Range Grid: 13×13 cells, BTN-open and BB-defend
  weights. Interactive form: hover a cell for hand, combos, weight; chips
  flip BTN/BB. Static form: one grid at one view. Data: `ranges.json`,
  two 169-entry weight maps, lifted from the DC template's literals
  (`…dc.html:258` onward) — or, for M6 and M7, computed by pkcore.

A method that can build one fixture and not the other records why. F-gate
is what `hello-playbook` can prove; F-grid is what the poker books need.

### The twelve criteria

| # | Criterion | How measured |
|---|---|---|
| C1 | Bytes shipped for the figure's page | `du` of what the HTML page loads beyond mdBook's own |
| C2 | Network at read time | request log with the site served from `file://` and from `localhost` |
| C3 | New build tools | names not in `bin/check-dependencies` |
| C4 | Script off | what the HTML page shows with JavaScript disabled |
| C5 | One source | can the static and the interactive form drift? (one file / generated from one file / two files) |
| C6 | Paper | what Typst and pandoc dropped from the static form |
| C7 | Truth | are the numbers computed by an engine or typed by the author? |
| C8 | Interaction | hover · step-through · chips, each yes/no |
| C9 | Theme | follows mdBook's light/dark switch? |
| C10 | Keyboard | every hover reachable by focus? |
| C11 | Sample-book proof | can `hello-playbook` carry it (no pkcore)? |
| C12 | Author effort | lines an author writes for a *second* figure of the same kind, and minutes measured |

### Rules

- The static form, whatever produces it, is a file under the book copy's
  `src/figures/` and is embedded by a markdown image link. That is the one
  path bower already carries (`publish.rs:815`), and every method shares it
  for the paper targets so C6 compares the pictures, not the plumbing.
- The HTML form may use raw HTML, `additional-js`, a per-page module, or
  an iframe. What it uses is recorded under C1–C4.
- Each method lives in `docs/spikes/figures/<method>/` with a `README.md`
  holding its measurements, and embeds into `target/figures-bakeoff/<method>/`,
  a copy of the sample book made by the harness.
- No method edits `books/hello-playbook/` or any crate under the workspace.
  The one bower change, the fingerprint, is method-independent and sits in
  its own phase.

---

## Domain map

| Domain concept | Code construct | Status |
|---|---|---|
| Figure (one drawing, one identity) | `src/figures/<name>.svg` or `.png` | ❌ absent |
| Figure data | `gate.json`, `ranges.json`, or pkcore types | ❌ absent |
| Static rendering | the file `book_assets` carries | ✅ plumbing exists, pictures unmeasured |
| Interactive rendering | one of M1–M7 | ❌ absent |
| Rendering per target | `render::chapter(…, target)` | ✅ seam exists, unused for figures |
| Site staleness | `site_fingerprint` | 🟡 blind to assets |

---

## Design

Each method below states what the author writes, what the reader gets in
each target, how the static form is produced, and what is **expected** —
hypotheses, to be replaced by the scorecard.

### Harness — `docs/spikes/figures/`

```text
docs/spikes/figures/
  fixtures/gate.json          # nodes and edges at ch02, ch03, ch05, hand-written
  fixtures/ranges.json        # BTN/BB weights, 169 each, from the DC literals
  check.sh                    # svg → mdbook page, pandoc epub, typst pdf; reports what survived
  bakeoff.sh <method>         # copies books/hello-playbook to target/figures-bakeoff/<method>/
  SCORECARD.md                # the matrix, one row per method, filled by hand from each README
  m1-iframe/ … m7-rust-svg/   # one folder per method, each with README.md
```

`check.sh` takes one SVG and reports, per target, which of these survived:
`rx`, `text-anchor`, `font-family`, `<title>`, `data-*`, `<style>`, `var()`,
`<foreignObject>`, `opacity`, `display:none`. It is the same probe for every
method, so C6 is comparable.

### M1 — the export as-is, in an iframe

Author writes raw HTML: `<iframe src="figures/library.html">` pointing at a
copy of `Poker Component Library.dc.html` and `support.js`. Static form: a
Playwright screenshot to PNG (`figures/library.png`), embedded by an image
link for paper.

Expected: zero rewrite, so C12 is lowest. C2 fails outright (unpkg, Google
Fonts). C4 shows an empty frame. C5 is two files with nothing tying them.
This is the baseline every other method must beat, and it is included
because "just embed it" is the first thing anyone will suggest.

### M2 — one panel lifted to a vanilla custom element, DOM-drawn

`<pk-range-grid src="figures/ranges.json">` defined in a per-page
`<script type="module">`. Keeps the DC panel's div-per-cell drawing
(`…dc.html:156-175`), replaces `sc-for` and `{{ }}` with a render function,
drops React and Babel. Static form: Playwright opens the page and either
screenshots (PNG) or serializes the element to SVG via a `toSVG()` the
element provides.

Expected: small (C1 in the low tens of KB), no network, a faithful port of
the spike's look. C4 is empty unless the element renders a `<noscript>`
image. C5 depends on `toSVG()` existing, which is a second renderer in the
same file. C3 adds node and Playwright to the authoring toolchain for the
static export.

### M3 — the SVG is the figure, script upgrades it in place

The author draws (or generates, see M7) `figures/gate-ch02.svg` with
`data-node`, `data-detail`, `data-chapter` on its `<g>` elements and embeds
it with `![alt](figures/gate-ch02.svg)`. `theme/figures.js`, loaded by
`additional-js`, finds `img[src*="figures/"][src$=".svg"]`, fetches the
file same-origin, swaps the `<img>` for the inline `<svg>`, and attaches
hover, focus, and chips by reading the `data-*` attributes. Script off, or
fetch failed: the `<img>` stays.

Expected: C1 is the SVG plus a few KB of script; C2, C3, C4, C9, C10 all
good; C5 is one file. C7 is "typed" unless paired with M7. The minus is
that chips which change the picture (ch02 → ch05) need one SVG per state
or layered `<g>`s toggled by script, and layers must not leak into the
static form — `display:none` is on `check.sh`'s probe list for this reason.

### M4 — no script at all

The same authored SVG as M3, with `<title>` children for native tooltips
and `:hover` rules in an inline `<style>` (which paper ignores). Embedded
as `<object data="figures/gate-ch02.svg">` in the HTML so the SVG's own
styles and titles are live, and as an image link for paper.

Expected: the cheapest viable interactive form and the only one with zero
script. C8 is hover-only; no step-through, no chips. C9 is "no" unless the
SVG uses `currentColor`. Included because it bounds the question: if
hover is all a book figure needs, nothing else is worth its weight.

### M5 — text diagram compiled at build time

`gate.mmd` (Mermaid) or `gate.d2` as the source. `mdbook-mermaid` renders
client-side in the HTML; `mmdc` or `d2` writes the SVG for paper. The
author writes a text diagram, not a drawing.

Expected: the lowest C12 for graph-shaped figures like F-gate, and the
best C5 — one text file, two compilers. C8 is near zero (pan/zoom at
most). F-grid is awkward or impossible: a 13×13 heat map is not a graph.
C3 adds `mdbook-mermaid` and a node-based CLI. Included because for the
gate figure specifically it is the obvious cheap answer, and the scorecard
should say whether the poker figures are the only reason to look further.

### M6 — pkcore in wasm, JavaScript draws

A `cdylib` over pkcore exposing `range_grid_json(view)` and
`equity_json(...)`, built with `wasm-pack --target web`, loaded by a
per-page module that draws with a lift of pkarena0-web's `table.js`
pattern: JS builds the SVG from JSON. Static form: Playwright serializes
the drawn SVG.

Expected: C7 is "engine" — the only method besides M7 where the numbers
are true. C1 is dominated by the wasm (2.19 MB in pkarena0-web; a
figures-only crate with fewer features should be smaller, and the
scorecard records by how much). C3 adds `wasm-pack` and the wasm target,
plus node for the static export. C11 is "cannot": the sample book has no
engine, so F-gate is built with a stub and F-grid is the real test.

### M7 — Rust draws the SVG, host and wasm

A crate, `pk-figures` say, with one function per figure kind returning an
SVG string from pkcore types:

```rust
pub fn range_grid(range: &Range, view: View, hover: Option<Hand>) -> String;
pub fn gate(graph: &Gate, chapter: &str) -> String;   // the F-gate stub, no pkcore
```

Built for the host, a `make figures` writes `src/figures/*.svg` the way
`make plan` writes the lock, and the files are committed. Built for wasm,
the same function redraws in the browser on hover and chips, through the
M3 upgrade script. The static SVG and the live SVG come from one function.

Expected: the best C5 possible (same bytes, provable by diffing host output
against browser output), C7 "engine", C6 whatever the SVG writer avoids.
C1 carries the wasm; C3 carries `wasm-pack`. C11 holds for F-gate because
the gate function needs no pkcore. The open question the measurement
answers is whether the wasm bundle for a drawing crate is small enough to
load per page, and whether host and browser output are byte-identical.

### Method-independent — site staleness

`site_fingerprint` gains the bytes of every asset under `src/figures/`,
after parts, in `book_assets` order (`publish.rs:987-1004`, `815-820`). A
book with no figures keeps the fingerprint it has, by the rule parts
followed. Every method needs this; it is built once, after the scorecard
says figures are worth having at all.

---

## Work Items

Boxes stay unchecked until the cited evidence exists. The Status table is
the live signal.

### Phase 0 — Harness

- [ ] **0a.** `docs/spikes/figures/fixtures/gate.json`: nodes and edges of
  the gate at ch02, ch03, and ch05, read off the three `GATE :=` blocks
  (`ch02-the-gate.md:16`, `ch03-lints-and-format.md:54`,
  `ch05-supply-chain.md:48`), each node carrying its command as `detail`.
- [ ] **0b.** `fixtures/ranges.json`: BTN-open and BB-defend weights, 169
  hands each, transcribed from the DC template's range literals.
- [ ] **0c.** `check.sh <file.svg>`: builds a one-chapter mdBook, a pandoc
  epub, and a Typst PDF around the file; prints the survived/dropped list
  for the probe features; leaves the three outputs under `target/figures-check/`.
  Verify it on `books/rust4failures/src/images/middleground.svg` first.
- [ ] **0d.** `bakeoff.sh <method>`: copies `books/hello-playbook/` to
  `target/figures-bakeoff/<method>/`, so `make`-style targets can run there.
- [ ] **0e.** `SCORECARD.md`: the C1–C12 matrix with one empty row per
  method and one per fixture.

### Phase 1 — M1, the export in an iframe

- [ ] **1a.** Copy the DC page and `support.js` into the book copy's
  `src/figures/`; embed by iframe in ch02; `mdbook build`.
- [ ] **1b.** Playwright screenshot to `library.png`; embed for paper;
  `check.sh` on the PNG path through pandoc and Typst.
- [ ] **1c.** Record C1–C12 in `m1-iframe/README.md`.

### Phase 2 — M2, the vanilla custom element

- [ ] **2a.** `pk-range-grid` element, no dependencies, from the Range Grid
  section's markup; `pk-gate` likewise from `gate.json`.
- [ ] **2b.** `toSVG()` on each; Playwright script writes both SVGs;
  `check.sh` both.
- [ ] **2c.** Record C1–C12.

### Phase 3 — M3, the SVG is the figure

- [ ] **3a.** Hand-draw `gate-ch02.svg`, `gate-ch03.svg`, `gate-ch05.svg`
  and `grid-btn.svg`, `grid-bb.svg` with `data-*` attributes; `check.sh`
  each.
- [ ] **3b.** `theme/figures.js` in the book copy with `additional-js`:
  inline, hover, focus, chips that swap between the per-state SVGs.
- [ ] **3c.** Measure script-off and fetch-blocked. Record C1–C12.

### Phase 4 — M4, no script

- [ ] **4a.** The M3 SVGs with `<title>` and an inline `:hover` style;
  `<object>` embed in HTML, image link for paper; `check.sh`.
- [ ] **4b.** Record C1–C12, with C8 honest about what hover alone gives.

### Phase 5 — M5, text diagram

- [ ] **5a.** `gate.mmd`; `mdbook-mermaid` in the book copy for HTML;
  `mmdc` (or `d2`) for the paper SVG; `check.sh`.
- [ ] **5b.** Attempt F-grid as a Mermaid or D2 table/heat map; record
  whether it is possible and what it looks like.
- [ ] **5c.** Record C1–C12.

### Phase 6 — M6, pkcore in wasm, JavaScript draws

- [ ] **6a.** `rustup target add wasm32-unknown-unknown`; `m6-wasm-js/`
  crate over pkcore with `range_grid_json`; `wasm-pack build --target web`.
  Record the `.wasm` size against pkarena0-web's 2.19 MB.
- [ ] **6b.** A per-page module that draws the grid from the JSON, lifted
  from `table.js`'s pattern; Playwright serializes the SVG for paper;
  `check.sh`.
- [ ] **6c.** Record C1–C12, C11 as "cannot" with the reason.

### Phase 7 — M7, Rust draws the SVG

- [ ] **7a.** `m7-rust-svg/` crate: `gate()` with no dependencies and
  `range_grid()` over pkcore, each returning SVG text; a `main` writes the
  fixture SVGs to disk; `check.sh` each.
- [ ] **7b.** The same crate built with `wasm-pack`; the M3 upgrade script
  calls it on hover and chips. Diff the host-written SVG against the
  browser's serialized SVG; record identical or not, and the first
  difference if not.
- [ ] **7c.** Record C1–C12, including the wasm size for a drawing-only
  crate.

### Phase 8 — Method-independent

- [ ] **8a.** `publish.rs:987`: extend `site_fingerprint` with the bytes
  of every asset under `src/figures/`, after parts, in `book_assets` order.
  Tests `publish__fingerprint_changes_when_a_figure_does` and
  `publish__fingerprint_is_unchanged_for_a_book_without_figures`.
- [ ] **8b.** `cargo test -p bower` and `cargo clippy --workspace
  --all-targets --all-features -- -D warnings` green; `make docs` green.

### Phase 9 — Scorecard and the call

- [ ] **9a.** Fill `SCORECARD.md` from the seven READMEs; copy the matrix
  into § Scorecard below.
- [ ] **9b.** Write § Recommendation: the method for the Figures EPIC,
  the method for the poker books if different, and each one's minuses as
  measured. Name what belongs in bower (the `figures/` convention, the
  fingerprint, perhaps a default `figures.js` in the repo template) and
  what belongs in a book's `theme/` or in a crate beside pkcore.
- [ ] **9c.** Flip the Status table; add this EPIC to `BACKLOG.md`.

---

## Test Plan

- `publish__fingerprint_changes_when_a_figure_does` — a book with
  `src/figures/a.svg` gets a different `site_fingerprint` when the file's
  bytes change and nothing else does.
- `publish__fingerprint_is_unchanged_for_a_book_without_figures` — the
  fixture book's fingerprint is byte-for-byte what it was at `e87924c`.
- `publish__book_assets_lists_figures` — `book_assets` yields
  `figures/gate-ch02.svg` for a book that has one, sorted among the others.
- `check.sh` is the spike's test: the same probe over every method's
  static form, its output pasted into each README. A spike's evidence is a
  table of what was seen.
- `make build` on the untouched sample book before and after the spike:
  every SHA unchanged. The spike never reached the plan.

## Key Files

| File | Role |
|---|---|
| `docs/spikes/component_library/Poker Component Library.dc.html` | The nine panels as exported; M1's content, M2's and M3's source of markup and literals |
| `docs/spikes/component_library/support.js` | The DC runtime; M1 ships it, no other method does |
| `docs/spikes/figures/` (new) | The harness, the fixtures, one folder per method, the scorecard |
| `target/figures-bakeoff/<method>/` | A copy of the sample book per method; never committed |
| `books/hello-playbook/book.toml:17` | `additional-css` today; the book copies add `additional-js` or a preprocessor |
| `books/hello-playbook/src/ch02-the-gate.md` | The chapter each copy embeds F-gate in |
| `bower/src/publish.rs:987` | `site_fingerprint`, extended in Phase 8 |
| `bower/src/render.rs:586` | `wrap_box`: the per-target seam, if the recommended method needs a rewrite |

## Reuse (do NOT recreate)

- `bower/src/publish.rs:815-887` — `book_assets` and `copy_assets` carry
  every file under `src/` to paper. No method adds an image list.
- `bower/src/publish.rs:569` — `rebase_asset_links` already fixes `../`
  paths for the single-file targets.
- `bower/src/render.rs:586-605` — `wrap_box`, the pattern for per-target
  markup.
- `bower/src/publish.rs:241-380` — `compose_cover`, `nest_svg`, `attrs_of`
  already parse and nest SVG for the cover; any SVG handling bower grows
  starts there.
- `ImperialBower/pkarena0-web` `www/js/table.js`, `replay.js` — the
  vanilla SVG table and replayer; M6's drawing code is lifted from here,
  not rewritten.
- `books/rust4failures/src/images/middleground.svg` — a real SVG already
  in a real book; `check.sh`'s first input.

## Compatibility

- **Preserves** every public type, the directive grammar, the lock format,
  every generated SHA, the sample book's source, and the fingerprint of a
  book without figures. **Adds** `docs/spikes/figures/` and, in Phase 8
  only, figure bytes to `site_fingerprint`. **Breaks** nothing.

## Dependencies

- **Blocks:** the Figures EPIC this spike recommends; the poker books' use
  of the nine panels.
- **Built on:** EPIC-06 (publish: html, epub), EPIC-07 (PDF via Typst),
  EPIC-17 (per-target rendering of a book-level construct; measuring on a
  copy of the sample book; the fingerprint-gap pattern).
- **Related:** `ImperialBower/pkarena0-web` (pkcore in wasm, a vanilla SVG
  table; same author, license and API free to change), EPIC-08 (site
  branch: where a book's script is served from), `bower-spec.md` § 15 (the
  notebook target: a fourth rendering a figure will one day need),
  `.okf/roadmap/reader-environments.md` (the reader offline is a real
  reader).

## Verification

```bash
# Harness
docs/spikes/figures/check.sh books/rust4failures/src/images/middleground.svg
docs/spikes/figures/bakeoff.sh m3-svg-upgrade

# Per method, inside its book copy
cd target/figures-bakeoff/m3-svg-upgrade
PATH="$OLDPWD/target/debug:$PATH" cargo run -q -p bower --manifest-path "$OLDPWD/Cargo.toml" -- --book . publish --target html -o book
cargo run -q -p bower --manifest-path "$OLDPWD/Cargo.toml" -- --book . publish --target epub -o published
cargo run -q -p bower --manifest-path "$OLDPWD/Cargo.toml" -- --book . publish --target pdf  -o published
grep -rlE 'unpkg|googleapis|cdn\.' book/ || echo "no CDN"         # C2

# M6, M7
rustup target add wasm32-unknown-unknown
wasm-pack build --target web docs/spikes/figures/m7-rust-svg
ls -l docs/spikes/figures/m7-rust-svg/pkg/*.wasm                    # C1

# Method-independent
cargo test -p bower publish__fingerprint
cargo clippy --workspace --all-targets --all-features -- -D warnings
make docs
make build && git status --short books/hello-playbook               # SHAs and source unchanged
```

Exit criteria:

1. `check.sh` has run on every method's static form, and its output is in
   that method's README.
2. Every cell of § Scorecard holds a number, a yes/no, or "cannot" with a
   reason. No cell is blank and none says "expected".
3. The sample book's source and every SHA `make build` produces are
   unchanged.
4. § Recommendation names a method and its minuses in one paragraph each
   for the sample book and for the poker books.

---

## Scorecard

*Filled by Phase 9 from the method READMEs. Empty until measured.*

| | C1 bytes | C2 network | C3 tools | C4 script off | C5 one source | C6 paper | C7 truth | C8 hover/step/chips | C9 theme | C10 keyboard | C11 sample book | C12 effort |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| M1 iframe | | | | | | | | | | | | |
| M2 custom element | | | | | | | | | | | | |
| M3 SVG + upgrade | | | | | | | | | | | | |
| M4 no script | | | | | | | | | | | | |
| M5 text diagram | | | | | | | | | | | | |
| M6 wasm + JS draws | | | | | | | | | | | | |
| M7 Rust draws SVG | | | | | | | | | | | | |

Per fixture, where a method's answer differs between F-gate and F-grid,
the README holds both and the cell holds the worse one.

## Recommendation

*Written by Phase 9.*
