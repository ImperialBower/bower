# EPIC-18: Figures — a gallery of ways to draw once and read three times (SPIKE)

## Summary

- **Builds:** a figures appendix in `hello-playbook` that draws the same two
  figures seven ways (five in the book, two measured off-book) and scores each
  on twelve criteria.
- **Why:** picking a drawing method without measuring is how a diagram
  vanishes on paper. Measurements that ship in the book are re-run by every
  build.
- **Shape:** two fixtures (a gate graph and a hand-range grid), one SVG
  contract, `make figures-check`, and a `figures.yml` lane that runs only when
  figures change.
- **Proves it:** the appendix renders in HTML, epub and PDF; every scorecard
  cell is measured or says why it cannot be; `figures-check` goes red after a
  one-line fixture edit.
- **Status:** Spike complete, 10 October 2026, merged as PR #14 (`c634033`).
- **Found:** M3 (an authored SVG plus `figures.js`) for the sample book; M7 (a
  Rust drawing crate fed at build time) for the poker books. See §
  Recommendation.

---

## Actions

*Checked 17 November 2026 at `b6d9c2b`.*

The spike is closed. Its follow-up, a **Figures EPIC**, is not written
([`BACKLOG.md`](../BACKLOG.md) § Next up).

1. **Write the Figures EPIC** from § Recommendation: make M3's SVG contract
   and `figures.js` the documented way a bower book draws.
2. **In it, fix the keyboard path.** One tab stop per figure, arrow keys
   inside. The appendix page has 717 stops now.
3. **In it, decide** whether M4's per-target embed is worth building. With
   M3's script available it is low priority.
4. **pkcore.** M6 found no match arms for 42s and 42o. When pkcore fixes them,
   drop `PKCORE_GAPS` in `docs/spikes/figures/m6-wasm-js/` and run its test by
   hand; no CI job runs it.

Already done since the spike: `theme/**` and `book.toml` are in the site
fingerprint (EPIC-19 Phase 3), and the poker drawing crate exists as bowery
(EPIC-20).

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
`pkcore` is MIT OR Apache-2.0 on crates.io (0.15.2 current); pkarena0-web is
GPL-3.0-or-later, and both are the author's to change.

### What bower does with a picture today

- **Static images already cross all three targets.** `book_assets` records
  every non-markdown file under `src/` (`bower/src/publish.rs:815`), because
  "guessing at a list of image extensions instead would drop the next `.svg`
  or `.csv` a chapter links" (`publish.rs:811-813`). `copy_assets` mirrors
  them for pandoc and Typst (`publish.rs:871`), and `rebase_asset_links`
  fixes paths for the single-file targets (`publish.rs:569`). A `.js` or
  `.wasm` under `src/` is carried the same way, and mdBook copies it into the
  HTML book unasked.
- **Rendering already forks per target.** `render_plan` passes the `Target`
  to `render::chapter` (`bower/src/publish.rs:533`, `render.rs:23`); `wrap_box` emits a `<div>`
  for HTML and a blockquote for epub and PDF (`render.rs:586-605`).
- **A book can load its own script and stylesheet.** The sample book ships
  `additional-css = ["theme/step-meta.css"]` (`books/hello-playbook/book.toml:17`).
  mdBook's `additional-js` is the same mechanism, unused so far.
- **The PDF is pandoc → Typst, not a browser.** Typst's `image()` reads SVG
  but knows no CSS variables, stylesheets, web fonts, or script. pandoc keeps
  raw HTML blocks in an epub and drops them from Typst, silently.
- **Figures are invisible to the site fingerprint.** `site_fingerprint`
  (`publish.rs:987-1004`) hashes the lock, every chapter, and every part — it
  takes a `BookSource`, which has no assets. Redrawing a figure leaves
  `bower status` saying the site is in sync. Today that is latent; once this
  EPIC puts figures in the sample book it is a live bug, so it is fixed first.
- **The sample book's chapter count is pinned.**
  `both_targets_carry_every_chapter_and_its_metadata`
  (`bower/tests/publish.rs:114-126`) asserts 8 chapters with
  "Appendix: credits" last. The figures appendix makes it 9.

### Tools on the authoring machine, 9 October 2026

Present: mdbook, pandoc, typst, `wasm-pack`, `rsvg-convert`, node (via asdf).
Absent: `mmdc`, the `wasm32-unknown-unknown` target. `bin/check-dependencies`
requires cargo, git, pandoc, typst, cargo-audit, cargo-deny and lists mdbook
and gh as optional (`bin/check-dependencies:8-20`). "New tool" in the
scorecard means not in that file today.

### What this EPIC does not do

It does **not** touch the plan, the lock, a step, a tag, a commit, or a SHA.
A figure is reading matter; the generated repository never sees it, and the
appendix carries no `bower:` directive. It does not edit chapters 1–7.
`bower-core` is not changed: `Directive` (`bower-core/src/directive.rs:188`)
binds to a fence and a step, and a figure has neither. It does **not** add a
figure directive, a preprocessor, or a per-target embed to bower; if a method
needs one, the appendix records that as the method's result and the change
goes to the follow-up Figures EPIC. It does not bring `pkcore` into the
sample book: the two engine-backed methods' poker truth (M6, and M7's pkcore
variant) is measured off-book. It does not depend on *Rust for Failures*.

---

## Status

| Component | Status |
|---|---|
| Phase 0 — fixtures, `check.sh`, scorecard, empty appendix | **Complete** — `a9656fe`, `1b92503` |
| Phase 1 — `site_fingerprint` covers assets | **Complete** — `e090537` |
| Phase 2 — M3, authored SVG + `theme/figures.js` upgrade | **Complete** — `a6ff133`, `e0ee643` |
| Phase 3 — M4, no script: `<title>` and `:hover` | **Complete** — `33dbdfe`; the `<object>` embed failed the epub, so M4 is a plain picture and the per-target embed goes to the Figures EPIC |
| Phase 4 — M7, Rust draws the SVG, host and wasm | **Complete** — `f83998e`, `4d0ce1e` |
| Phase 5 — M2, vanilla custom element + `toSVG()` | **Complete** — `1669ffb` |
| Phase 6 — M5, Mermaid compiled by `mmdc` | **Complete** — `d8d2056` |
| Phase 7 — off-book: M1 iframe, M6 pkcore wasm | **Complete** — `f190acc`, `3e92f2a` |
| Phase 8 — `make figures`, `make figures-check`, `figures.yml` | **Complete** — `2c707f3`; `figures.yml` green on PR #14 (first run 38085418264) |
| Phase 9 — scorecard filled, § Recommendation written | **Complete** — the commit after `3e92f2a` |

**History.** Spike filed 8 October 2026 at `e87924c`; reframed as a bake-off
the same day; reframed again on 9 October 2026 at `b512033` as a gallery that
ships in `hello-playbook`. Built 10 October 2026 on `epic-18-figures`
(`e090537`‥`3e92f2a`, then the scorecard commit): five methods carried in the
appendix, two measured off-book, every scorecard cell filled, and
`figures.yml` green on PR #14 (run 38089237869, at `b608214`). The appendix
first ships in the first release cut from `main` after v0.1.2.

---

## Goals

- Every method builds the **same two figures**, so the comparison is of
  methods and not of diagrams.
- Every method is scored on the **same criteria**, measured, not estimated.
  A criterion a method cannot meet is recorded as **"cannot"**, which is a
  result.
- The gallery **ships** in `hello-playbook`'s next release and is rebuilt by
  every `make book`, `make epub`, `make pdf`, and by `make slow` in CI, so a
  tool upgrade that breaks a method shows up as a broken page.
- What the book shows is **provably what its sources produce**:
  `make figures-check` regenerates every static form and fails on any
  difference.
- The heavy tools stay **optional**: `make ayce` gains no required tool.
- The spike ends with a **recommendation and its minuses**. The Figures EPIC
  that follows inherits a decision with evidence under it.

## Scope

### The Things

| Thing | What it is |
|---|---|
| **Figure** | one drawing with one identity: F-gate or F-grid, in one method |
| **State** | one picture of a figure: `ch02`/`ch03`/`ch05` for F-gate, `btn`/`bb` for F-grid |
| **Static form** | an SVG under `src/figures/<method>/`, embedded by a markdown image link |
| **Interactive form** | whatever the HTML book layers on top of the static form |
| **Source** | `figures/gate.json`, `figures/ranges.json`, `figures/gate.mmd`, or a generator |
| **Method** | one way of turning a source into both forms: M1–M7 |
| **Scorecard row** | C1–C12 for one method, measured |

### The two fixtures

- **F-gate** — the sample book's gate as a dependency graph: `ayce` and what
  it depends on, which grows chapter by chapter
  (`books/hello-playbook/src/ch02-the-gate.md:5-6`: "what varies is what it
  depends on, and that list grows as the book does"). Three states:
  `GATE := build` (`ch02-the-gate.md:17`), `build fmt lint`
  (`ch03-lints-and-format.md:54`), `build fmt lint test audit`
  (`ch05-supply-chain.md:48`). Interactive: hover or focus a node for its
  command; chips step ch02 → ch03 → ch05.
- **F-grid** — the Hand Range Grid: 13×13 cells, BTN-open and BB-defend
  weights. Interactive: hover or focus a cell for hand, combos, weight; chips
  flip BTN/BB. Data: two 169-entry weight maps transcribed from the DC
  template's literals (`…dc.html:258` onward). Typed, not computed — C7 says
  so for every gallery method.

### The twelve criteria

| # | Criterion | How measured |
|---|---|---|
| C1 | Bytes shipped for the figure | `du` of what the HTML page loads beyond mdBook's own |
| C2 | Network at read time | request log with the book served from `file://` and from `localhost` |
| C3 | New build tools | names not in `bin/check-dependencies` today |
| C4 | Script off | what the HTML page shows with JavaScript disabled |
| C5 | One source | can the static and interactive forms drift? (one file / generated from one source / two renderers) |
| C6 | Paper | what pandoc and Typst dropped, from `check.sh` |
| C7 | Truth | numbers computed by an engine, or typed by the author? |
| C8 | Interaction | hover · step-through · chips, each yes/no |
| C9 | Theme | follows mdBook's light/dark switch? |
| C10 | Keyboard | every hover reachable by focus? |
| C11 | Sample-book proof | can `hello-playbook` carry it without pkcore? |
| C12 | Author effort | lines written for a *second* figure of the same kind, and minutes measured |

### Rules

- **The image link is the figure.** Every figure in the appendix is a
  markdown image link to its static form under `src/figures/<method>/`. That
  is the one path bower already carries to every target
  (`publish.rs:815`). Interaction is layered on top in HTML only; script
  off, a failed fetch, or paper falls back to the image.
- **One SVG contract.** Every generator, including the hand-drawn one,
  writes the attributes in § Design → The SVG contract, so one script reads
  them all.
- **Sources outside `src/`, outputs inside.** `figures/` holds what an author
  edits; `src/figures/` holds what `make figures` writes. Both are committed,
  the way `bower.toml` and `bower.lock` are.
- **No method edits chapters 1–7, bower-core, the plan, or the lock.** The
  one bower change, the fingerprint, is method-independent and lands first.
- **Off-book is a result, not an omission.** A method that cannot ship
  (network at read time, an engine in the sample book) is measured in
  `docs/spikes/figures/<method>/` and still gets its row, with the reason,
  in the appendix.

---

## Domain map

| Domain concept | Code construct | Status |
|---|---|---|
| Figure source | `books/hello-playbook/figures/` | ❌ absent |
| Static form | `src/figures/<method>/*.svg`, carried by `book_assets` | ✅ plumbing exists (`publish.rs:815`), pictures absent |
| Interactive form | `theme/figures.js`, `theme/pk-elements.js`, `src/figures/m7/*.wasm` | ❌ absent |
| Rendering per target | `render::chapter(…, target)` (`render.rs:23`) | ✅ seam exists, unused for figures |
| Site staleness | `site_fingerprint` (`publish.rs:987`) | 🟡 blind to assets |
| Drift between source and output | `make figures-check` | ❌ absent |

---

## Design

### Layout

```text
books/hello-playbook/
  book.toml                     # + additional-js, + theme/figures.css
  figures/                      # sources and generators — outside src/, never published
    gate.json                   # nodes, edges, detail per node, at ch02/ch03/ch05
    ranges.json                 # btn and bb, 169 weights each
    m3/*.svg                    # M3's hand-drawn SVGs (the authored source)
    m5/                         # M5's .mmd sources, mermaid.json, puppeteer.json
    m7-rust-svg/                # crate: Cargo.toml, src/lib.rs, src/main.rs
    build.sh                    # build.sh <out> [--wasm]: regenerate every method into <out>
    compare.sh                  # make figures-check: build into scratch, compare
    make-m4.mjs                 # M3 → M4: <title> and an inline :hover style
    export-m2.cjs               # runs pk-elements.js's toSVG() under node
    check-m7.mjs                # loads the committed .wasm, diffs against host SVGs
  src/
    appendix-figures.md         # the gallery
    figures/                    # everything `make figures` writes — committed
      data/gate.json  data/ranges.json
      m2/ m3/ m4/ m5/ m7/       # *.svg per method and state
      m7/pk_figures.js  m7/pk_figures_bg.wasm
  theme/
    figures.js                  # M3's upgrade script; M7 hooks into it
    figures.css                 # theme-following colours for inlined SVG
    pk-elements.js              # M2's custom elements
docs/spikes/figures/
  check.sh                      # svg → mdBook page, pandoc epub, typst pdf; survived/dropped
  SCORECARD.md                  # the matrix, the source the appendix copies from
  m1-iframe/README.md           # off-book measurement
  m6-wasm-js/                   # off-book crate and README.md
```

`m7-rust-svg/` sits inside the cargo workspace's directory tree, so the root
`Cargo.toml` gains `exclude = ["books/hello-playbook/figures/m7-rust-svg"]`;
otherwise cargo refuses to build it as a package that thinks it belongs to a
workspace that does not list it. Its `target/` is already ignored by the
repo's bare `target` line in `.gitignore`.

### The SVG contract

```xml
<svg xmlns="http://www.w3.org/2000/svg" viewBox="…"
     class="pk-figure" data-figure="gate" data-state="ch03"
     data-states="ch02 ch03 ch05">
  <g class="node" data-node="lint" data-detail="cargo clippy --workspace --all-targets -- -D warnings">
    <rect … /><text …>lint</text>
  </g>
  <g class="cell" data-hand="AKs" data-combos="4" data-weight="1.0">…</g>
</svg>
```

- Sibling states are files named `<figure>-<state>.svg` in the same folder,
  so a chip for `ch05` fetches `gate-ch05.svg`.
- Colour is by class (`.node`, `.edge`, `.cell[data-weight]` bands) with a
  fallback `fill` written as a presentation attribute, so paper — which
  ignores stylesheets — still gets colour, and an inlined SVG can be
  re-coloured by `theme/figures.css` to follow mdBook's light/dark switch.
- Nothing hidden: no `display:none` layers, so no state leaks onto paper.
  `check.sh` probes for it.

Why one contract: it is what lets M3's script serve M7 unchanged, and it
makes C5 and C6 comparisons of drawing methods rather than of markup habits.

### Per method

| | Author writes | HTML | Static form from |
|---|---|---|---|
| **M2** custom element | `<pk-gate src="figures/data/gate.json" state="ch02">` above the image link | `theme/pk-elements.js` (`additional-js`) draws divs, as the DC panel does (`…dc.html:156-175`), and hides the image link after it | the element's `toSVG()`, a pure string function, run under node by `export-m2.cjs` — a second renderer in the same file, which is the C5 cost |
| **M3** SVG + upgrade | the image link | `theme/figures.js` finds `img[src*="figures/m3/"]`, fetches same-origin, swaps in the inline `<svg>`, adds `tabindex`, hover, focus, and chips from `data-states` | hand-drawn `figures/m3/*.svg`, copied by `make figures` |
| **M4** no script | an embed that gives HTML `<object>` and paper the image | the SVG's own `<title>` and inline `:hover` | the M3 SVGs plus `<title>` and `<style>` |
| **M5** Mermaid | the image link | the same SVG as an image; no `mdbook-mermaid`, no client-side Mermaid | `mmdc -i figures/gate.mmd` |
| **M7** Rust draws | the image link | `figures.js` on `img[src*="figures/m7/"]` imports `figures/m7/pk_figures.js` and redraws by calling the wasm on each chip | `pk-figures`'s native `main`, writing `src/figures/m7/*.svg` |

**M4's embed is the open question, measured rather than assumed.** One
markdown source must give HTML an `<object>` and Typst an image. The
candidate is a raw `<object data="…"><img src="…"></object>` block followed
by the image link inside a `<div class="pk-paper">` that `figures.css`
hides in HTML. Whether pandoc keeps the `<div>`'s markdown child in Typst,
and what the epub shows, is what Phase 3 records. If no markdown-only embed
works, M4's row says "needs a per-target embed", the appendix shows M4's SVG
as a plain image with its hover a recorded "no", and the embed goes to the
Figures EPIC.

### M7 — the drawing crate

```rust
// books/hello-playbook/figures/m7-rust-svg/src/lib.rs
pub struct Gate { /* nodes, edges, detail, per-chapter membership — from gate.json */ }
pub struct Ranges { /* btn, bb: 169 weights each — from ranges.json */ }

pub fn gate(gate: &Gate, chapter: &str) -> String;
pub fn range_grid(ranges: &Ranges, view: &str, hover: Option<&str>) -> String;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen] pub fn gate_svg(gate_json: &str, chapter: &str) -> String;
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen] pub fn range_grid_svg(ranges_json: &str, view: &str, hover: Option<String>) -> String;
```

No pkcore: the functions draw from the fixtures, so C11 holds and the sample
book stays engine-free. Built natively, `main` writes every state to
`src/figures/m7/`. Built with `wasm-pack build --target web`, the same
functions ship as `src/figures/m7/pk_figures_bg.wasm` plus its glue. The
scorecard records the `.wasm` size for a drawing-only crate against
pkarena0-web's 2.19 MB. A pkcore-backed `range_grid` — the only way C7 says
"engine" — is measured off-book in Phase 7, beside M6.

### `make figures` and `make figures-check`

```makefile
figures:        ## regenerate books/hello-playbook/src/figures/ from figures/
figures-check:  ## regenerate into a temp dir; fail on any difference from what is committed
```

`figures` writes, in order: `data/` (copies of the two fixtures), `m3/`
(copies), `m4/` (M3 plus titles and hover style), `m5/` (`mmdc`), `m7/`
(native run, then `wasm-pack`), `m2/` (node, `export-m2.cjs`).

`figures-check` regenerates every SVG and JSON into `target/figures-check/`
and diffs byte for byte against `src/figures/`. The `.wasm` is **not**
diffed by bytes: its bytes move with the rustc version, so CI and the laptop
would disagree for no reason. Instead `check-m7.mjs` loads the *committed*
`.wasm` through wasm-bindgen's `initSync`, calls `gate_svg` and
`range_grid_svg` for every state, and diffs the strings against the
host-written SVGs. One check proves two things: the committed wasm is not
stale, and the browser draws exactly what goes to paper.

`bin/check-dependencies` lists node, `mmdc`, and `wasm-pack` as **optional**
("make figures"); `make ayce` gains nothing.

### `figures.yml`

```yaml
on:
  push:
    branches: [main]
    paths:
      - "books/hello-playbook/figures/**"
      - "books/hello-playbook/src/figures/**"
      - "books/hello-playbook/theme/figures.*"
      - "books/hello-playbook/theme/pk-elements.js"
      - ".github/workflows/figures.yml"
  pull_request:
    paths:            # the same five, written out again
      - "books/hello-playbook/figures/**"
      - "books/hello-playbook/src/figures/**"
      - "books/hello-playbook/theme/figures.*"
      - "books/hello-playbook/theme/pk-elements.js"
      - ".github/workflows/figures.yml"
  workflow_dispatch:
```

No schedule: a figure that did not change does not need re-proving. The
renders themselves are already exercised over time by `slow.yml`'s weekly
`make slow`, which publishes the sample book through pandoc and Typst
(`.github/workflows/slow.yml:5,26`) — the appendix rides along.

### `site_fingerprint` covers assets

`site_fingerprint` gains the bytes of every asset, after parts, in
`book_assets` order, and only when there are any — the rule parts followed,
so a book with no assets keeps its fingerprint. `BookSource` carries no
assets today, so either it gains them where it is built or
`site_fingerprint` takes them as a third argument; Phase 1 picks whichever
touches fewer callers and records why. `hello-playbook/src/` holds only
markdown today (`cover.png` and `cover.svg` sit outside it), so the sample
book's fingerprint is unchanged by Phase 1 and changes once, when Phase 2
adds its first figure.

---

## Work Items

Boxes stay unchecked until the cited evidence exists. The Status table is
the live signal.

### Phase 0 — Harness

- [x] **0a.** `books/hello-playbook/figures/gate.json`: nodes and edges at
  ch02, ch03, ch05, read off the three `GATE :=` blocks
  (`ch02-the-gate.md:17`, `ch03-lints-and-format.md:54`,
  `ch05-supply-chain.md:48`), each node carrying its command as `detail`.
- [x] **0b.** `figures/ranges.json`: `btn` and `bb`, 169 weights each,
  transcribed from the DC template's range literals.
- [x] **0c.** `docs/spikes/figures/check.sh <file.svg>`: builds a
  one-chapter mdBook, a pandoc epub, and a Typst PDF around the file; prints
  survived/dropped for `rx`, `text-anchor`, `font-family`, `<title>`,
  `data-*`, `<style>`, `var()`, `<foreignObject>`, `opacity`,
  `display:none`, class-only fill; leaves outputs under
  `target/figures-check/`. Verify it on `books/hello-playbook/cover.svg`.
- [x] **0d.** `docs/spikes/figures/SCORECARD.md`: the C1–C12 matrix, one
  empty row per method.
- [x] **0e.** `src/appendix-figures.md` with its intro and one empty section
  per method; listed in `SUMMARY.md` after `appendix-credits.md`. Update
  `both_targets_carry_every_chapter_and_its_metadata`
  (`bower/tests/publish.rs:114-126`) to 9 chapters, credits at index 7,
  figures at 8. `make plan` leaves `bower.lock` unchanged.

### Phase 1 — The fingerprint sees figures

- [x] **1a.** `publish.rs:987`: `site_fingerprint` includes asset bytes as
  in § Design. Tests `fingerprint__a_changed_figure_changes_it`,
  `fingerprint__a_book_without_assets_is_unchanged`,
  `fingerprint__reads_non_utf8_bytes`, `book_assets__lists_figures_in_order`.
- [x] **1b.** `cargo test -p bower`, clippy, `make docs` green.

### Phase 2 — M3, the SVG is the figure

- [x] **2a.** Hand-draw `figures/m3/gate-{ch02,ch03,ch05}.svg` and
  `grid-{btn,bb}.svg` to the contract; `check.sh` each.
- [x] **2b.** `theme/figures.js` and `theme/figures.css`; `book.toml` gains
  `additional-js = ["theme/figures.js"]` and the stylesheet. Inline, hover,
  focus, chips.
- [x] **2c.** Fill M3's appendix section: both figures, the `check.sh`
  table, script-off and fetch-blocked observations, C1–C12.

### Phase 3 — M4, no script

- [x] **3a.** `m4/` SVGs: M3's plus `<title>` and an inline `:hover` style.
- [x] **3b.** Try the `<object>` + `pk-paper` embed; record what HTML, epub,
  and PDF each show. Keep it if all three are right; otherwise fall back as
  § Design says and record "needs a per-target embed".
- [x] **3c.** Fill M4's section, C8 honest about what hover alone gives.

### Phase 4 — M7, Rust draws the SVG

- [x] **4a.** `figures/m7-rust-svg/` crate, `exclude`d from the workspace;
  `gate()` and `range_grid()` with unit tests that pin one state of each.
  Native `main` writes `src/figures/m7/*.svg`; `check.sh` each.
- [x] **4b.** `rustup target add wasm32-unknown-unknown`; `wasm-pack build
  --target web`; commit `pk_figures.js` and `pk_figures_bg.wasm` under
  `src/figures/m7/`. Record the `.wasm` size.
- [x] **4c.** `figures.js` hooks `figures/m7/` images to the wasm on chips
  and hover.
- [x] **4d.** `check-m7.mjs`: committed wasm vs host SVGs, every state.
  Record identical, or the first difference.
- [x] **4e.** Fill M7's section.

### Phase 5 — M2, the custom element

- [x] **5a.** `theme/pk-elements.js`: `pk-gate` and `pk-range-grid`, no
  dependencies, div-drawn from the Range Grid section's markup.
- [x] **5b.** `toSVG()` on each; `export-m2.cjs` writes `src/figures/m2/`;
  `check.sh` each.
- [x] **5c.** Fill M2's section.

### Phase 6 — M5, Mermaid

- [x] **6a.** `figures/m5/gate-ch0{2,3,5}.mmd` (one file per state); `mmdc` writes `src/figures/m5/`;
  `check.sh` each.
- [x] **6b.** Attempt F-grid in Mermaid; record whether it is possible and
  what it looks like. The appendix shows the attempt or the "cannot".
- [x] **6c.** Fill M5's section.

### Phase 7 — Off-book

- [x] **7a.** M1: the DC page and `support.js` embedded by iframe in a
  scratch copy of the book under `target/figures-offbook/m1/`; a Playwright
  screenshot for paper; `check.sh` the PNG; `docs/spikes/figures/m1-iframe/README.md`.
  (`check.sh` reads SVG only; the PNG went through the same three targets by
  hand, and the README holds the table.)
- [x] **7b.** M6: `docs/spikes/figures/m6-wasm-js/` crate over pkcore with
  `range_grid_json`; `wasm-pack build --target web`; a module that draws the
  grid from JSON, lifted from pkarena0-web's `table.js`; size against
  2.19 MB; README. (275 KB. The engine was wrong on 42s and 42o — README.)
- [x] **7c.** M7 with pkcore: the same `range_grid` fed by pkcore types in
  the M6 crate; record the size delta over the drawing-only `.wasm`.
- [x] **7d.** M1's and M6's rows in the appendix, each with "not carried,
  because …".

### Phase 8 — Tooling

- [x] **8a.** `make figures` and `make figures-check` in the root
  `Makefile`, beside `book`/`epub`/`pdf`.
- [x] **8b.** `bin/check-dependencies`: node, `mmdc`, `wasm-pack` optional.
- [x] **8c.** `.github/workflows/figures.yml` as § Design; one green run.
  (PR #14: runs 38085418264, 38087685603, 38089237869, all green.)
- [x] **8d.** `figures-check` green on a clean tree; red after editing one
  detail in `figures/gate.json`; green after `make figures`.

### Phase 9 — Scorecard and the call

- [x] **9a.** Fill `SCORECARD.md`; copy the matrix into § Scorecard below
  and into the appendix's closing table.
- [x] **9b.** Write § Recommendation: the method for the Figures EPIC, the
  method for the poker books if different, each one's minuses as measured;
  what belongs in bower (the `figures/` convention, the fingerprint, a
  default `figures.js` in the repo template, a per-target embed if M4 needed
  one) and what belongs in a book's `theme/` or a crate beside pkcore.
- [x] **9c.** Flip the Status table; add this EPIC to `BACKLOG.md`; note the
  release the appendix first ships in.

---

## Test Plan

- `fingerprint__a_changed_figure_changes_it` — a book whose
  `figures/a.svg` bytes change, and nothing else, gets a different
  `site_fingerprint`; adding a figure changes it too.
- `fingerprint__reads_non_utf8_bytes` — a `.wasm` asset hashes without
  panicking; the fingerprint is over bytes, not a `String`.
- `fingerprint__a_book_without_assets_is_unchanged` — a book with no
  assets keeps the fingerprint it had at `b512033`.
- `book_assets__lists_figures_in_order` — `book_assets` yields
  `figures/m3/gate-ch02.svg` before `gate-ch03.svg`, and `read_assets`
  returns their bytes in that order.
- `both_targets_carry_every_chapter_and_its_metadata` — updated: 9 chapters,
  "Appendix: figures" last.
- `pk-figures` unit tests — one state of `gate()` and one of `range_grid()`
  pinned, so a drawing change is a failing test before it is a diff.
- `make figures-check` — the drift test: byte diff for every SVG and JSON
  but M5's, which is compared by label set (mmdc's layout follows the fonts
  its Chromium finds); committed-wasm-vs-host for M7 (`check-m7.mjs`).
- `engine_combos_match_the_typed_ones` (off-book, `m6-wasm-js`) — pkcore's
  combo count for every hand equals the typed one, except the two pkcore 0.15
  gets wrong, which are pinned so a pkcore fix fails the test.
- `check.sh` — the paper test, its table pasted into each method's appendix
  section.
- `make slow` — publishes the sample book to epub and PDF, so the appendix
  is rendered weekly by `slow.yml` without new wiring.
- `make build` before and after: every generated SHA unchanged.

## Key Files

| File | Role |
|---|---|
| `books/hello-playbook/src/appendix-figures.md` (new) | The gallery |
| `books/hello-playbook/figures/` (new) | Fixtures, M3's authored SVGs, M5's source, M7's crate, node scripts |
| `books/hello-playbook/src/figures/` (new) | Everything `make figures` writes; committed |
| `books/hello-playbook/theme/figures.js`, `figures.css`, `pk-elements.js` (new) | The HTML-only layer |
| `books/hello-playbook/book.toml:17` | Gains `additional-js` and `figures.css` |
| `books/hello-playbook/src/SUMMARY.md` | Lists the appendix |
| `bower/src/publish.rs:987` | `site_fingerprint`, Phase 1 |
| `bower/tests/publish.rs:114` | Chapter-count test, Phase 0 |
| `Cargo.toml` | `exclude` for the M7 crate |
| `Makefile` | `figures`, `figures-check` |
| `bin/check-dependencies` | Optional tools |
| `.github/workflows/figures.yml` (new) | Path-filtered `figures-check` |
| `docs/spikes/figures/` (new) | `check.sh`, `SCORECARD.md`, off-book M1 and M6 |
| `docs/spikes/component_library/Poker Component Library.dc.html` | M1's content; M2's markup; F-grid's literals |

## Reuse (do NOT recreate)

- `bower/src/publish.rs:815-887` — `book_assets` and `copy_assets` carry
  every file under `src/` to paper. No method adds an image list.
- `bower/src/publish.rs:569` — `rebase_asset_links` already fixes paths for
  the single-file targets.
- `bower/src/render.rs:586-605` — `wrap_box`, the pattern for per-target
  markup, if the follow-up EPIC needs M4's embed.
- `bower/src/publish.rs:241` — `compose_cover`, `nest_svg`, `attrs_of`
  already parse and nest SVG; any SVG handling bower grows starts there.
- `books/hello-playbook/book.toml:17` — `additional-css`; `additional-js`
  is its sibling.
- `ImperialBower/pkarena0-web` `www/js/table.js` — M6's drawing code is
  lifted from here, not rewritten.
- `.github/workflows/slow.yml` — already renders the book weekly; the
  appendix rides it.

## Compatibility

- **Preserves** every public type, the directive grammar, the lock format,
  every generated SHA, chapters 1–7, and the fingerprint of a book without
  assets. **Adds** the appendix, `figures/`, `src/figures/`, three theme
  files, two Make targets, one workflow, three optional tools, and asset
  bytes in `site_fingerprint`. **Changes** the sample book's site
  fingerprint once (it gains assets) and its chapter count from 8 to 9.
  **Breaks** nothing a reader or a downstream book relies on.

## Dependencies

- **Blocks:** the Figures EPIC this spike recommends; the poker books' use
  of the nine panels.
- **Built on:** EPIC-06 (publish: html, epub), EPIC-07 (PDF via Typst),
  EPIC-08 (site: where a book's script is served from), EPIC-17 (per-target
  rendering of a book-level construct; the fingerprint-gap pattern).
- **Related:** `ImperialBower/pkarena0-web` (pkcore in wasm, a vanilla SVG
  table), `bower-spec.md` § 15 (the notebook target: a fourth rendering a
  figure will one day need), `.okf/roadmap/reader-environments.md` (the
  reader offline is a real reader — why M1 is off-book).

## Verification

```bash
# Harness
docs/spikes/figures/check.sh books/hello-playbook/cover.svg

# Fingerprint and the chapter count
cargo test -p bower --lib -- fingerprint__ book_assets__
cargo test -p bower --test publish both_targets_carry_every_chapter

# Figures: regenerate, then prove nothing drifted
make figures && git status --short books/hello-playbook/src/figures   # empty
make figures-check

# The book, all three targets
make book epub pdf
# C2: a URL to a CDN, not a mention: the appendix names unpkg as M1's host
grep -rlE "//[^\"' )]*(unpkg|googleapis|cdn\.)" books/hello-playbook/book/ || echo "no CDN"
ls -l books/hello-playbook/src/figures/m7/*.wasm                                 # C1

# Nothing reached the plan
make plan && git diff --exit-code books/hello-playbook/bower.lock
make build

# The gate
make
make slow
```

Exit criteria:

1. `appendix-figures.md` renders in HTML, epub, and PDF, and every carried
   method shows both figures (or its recorded "cannot") in all three.
2. Every cell of the scorecard holds a number, a yes/no, or "cannot" with a
   reason. No cell is blank and none says "expected".
3. `make figures-check` is green on a clean tree, red after a one-line edit
   to `figures/gate.json`, and `figures.yml` has gone green once.
4. `make` is green; `bower.lock` and every SHA `make build` produces are
   unchanged.
5. § Recommendation names a method and its minuses in one paragraph each for
   the sample book and for the poker books.

---

## Scorecard

Filled by Phase 9 from `docs/spikes/figures/SCORECARD.md`; the same matrix
closes the appendix. Each method's section of `appendix-figures.md` (and, for
M1 and M6, its README under `docs/spikes/figures/`) holds the evidence.

| | C1 bytes | C2 network | C3 tools | C4 script off | C5 one source | C6 paper | C7 truth | C8 hover/step/chips | C9 theme | C10 keyboard | C11 sample book | C12 effort |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| M1 iframe (off-book) | 112 KB + 248 KB fetched per open | unpkg, Google Fonts; offline: empty frame | none (Playwright for the screenshot) | template text (`{{ … }}`) | one export, from the design tool | a screenshot: kept, 244 ppi, never in step | typed | yes · yes · yes (in frame) | its own four, not mdBook's | 18 buttons yes, 127 cells no | cannot (other sites at read time) | n/a (no gate in the library) |
| M2 custom element | 65 KB (7 KB element) | none (file://: images only) | node (build only) | images | two renderers in one file | nothing lost | typed | yes · yes · yes | gate yes, grid fixed | yes | yes | 2 data lines, 0 code |
| M3 SVG + upgrade | 51 KB load / 99 KB all states | none (file://: static only) | none | images | one file per state | nothing lost | typed | yes · yes · yes | inline yes, img no | yes, but one stop per cell: 171 here, 717 Tab stops on the whole page | yes | 16 lines, layout by hand |
| M4 no script | 55 KB, no script | none | node (build only) | same pictures | generated from M3 | nothing lost (tooltips, style ignored) | typed | no · no · no (hover needs a per-target embed) | no | no | yes | 0 beyond M3 |
| M5 Mermaid | 131 KB (grid 116 KB) | none | mmdc (+ its Chromium), node | images | one .mmd per gate state; grid text generated; breaks the SVG contract (ids, opacity, no data-node/data-hand) | nothing lost with plain-text labels; all labels lost by default | typed | no · no · no | no | no | yes | 7 lines (1 new) |
| M6 wasm + JS draws (off-book) | 286 KB (wasm 275 KB; pkcore adds 169 KB raw / 43 KB gz over M7) | none (file://: nothing) | wasm-pack + wasm target; pkcore | nothing | two renderers (JS screen, Rust paper) | none of its own | engine — wrong on 2/169 (42s, 42o: pkcore 0.15 gap) | tooltip · no · views | no | buttons yes, cells no | cannot (no engine, by rule) | n/a (grid only) |
| M7 Rust draws SVG | 226 KB section (wasm 105 KB) | none (file://: static only) | wasm-pack + wasm target; node to check | images | one function, checked (check-m7) | nothing lost (= M3 bytes) | typed (pkcore off-book) | yes · yes · yes | inline yes, img no | yes, focus survives redraw; one stop per cell, as M3 | yes | 2 data lines, 0 code |

Where a method's answer differs between F-gate and F-grid, the appendix
holds both and the cell holds the worse one. C12 is counted in lines, not
minutes: the minutes were an agent's, and would not predict an author's.

## Recommendation

**The sample book: M3, the authored SVG with `figures.js`.** It is the only
carried method that adds no tool at all (C3), it loses nothing on paper (C6),
it degrades to correct still pictures with script off or from `file://`
(C2, C4), and it is the cheapest on the page — 51 KB for both figures' first
state, 99 KB with every state (C1). Every hover target takes focus (C10).
Its minuses, as measured: the layout is arithmetic done by hand,
so one more gate state cost 16 lines — a new file plus an edit to every
existing state's `data-states` (C12); a figure is one file per state, so
nothing but care keeps the states consistent (C5); as a plain `<img>` it
cannot follow the dark theme, so a static figure keeps its own fixed colours
on `ayu` — legible, but not themed (C9); and one tab stop per cell makes the
keyboard path long — 171 stops for M3's section, 717 for the appendix page
with four grids (C10). The fix is one stop per figure with arrow keys inside
(a roving `tabindex`), and an upgraded SVG that stops calling itself
`role="img"` once its parts take focus. For a book with a handful of figures
and a few states each, that is the right trade. M4 is M3 without the script
and buys nothing M3 lacks; M2
draws twice and keeps the two in step only by sharing a file; M5 needs mmdc
and its own Chromium, loses every label on paper unless its HTML labels are
turned off, and makes the grid 116 KB of generated text. None of them beats
M3 for this book.

**The poker books: M7, a drawing crate beside pkcore, fed at build time.** The
poker panels have many states (streets, seats, views) and numbers that must be
right. M7 draws every state from data with one function, so a new state is two
lines of data and no code (C12); the screen and paper cannot drift, and
`check-m7.mjs` proves it on every change (C5); its 105 KB of WebAssembly
redraws in the browser with focus kept across redraws (C10). Its minuses, as
measured: 226 KB for the section (C1); wasm-pack and the wasm target to build
it, though the committed output means `make ayce` needs neither (C3); the same
fixed colours on a dark theme as M3 when shown as a picture (C9), and the same
one-stop-per-cell keyboard path (C10). The numbers should come from pkcore,
but **not in the page**: M6 measured pkcore at 169 KB raw, 43 KB gzipped, on
top of the drawing, and found it wrong on two of 169 hands (42s, 42o:
`From<Combo> for Twos` has no arm for them). Run pkcore natively when the
figures are built, write its numbers into the fixture, and test them against
an independent count — the test is what caught pkcore, not the picture. That
arrangement was not measured as one piece; its parts were (M7's drawing, M6's
engine call). M1 is out for any book: an offline reader gets an empty frame
(C2, C4).

**Where each piece belongs.**

- **bower** — the fingerprint over asset bytes (done in Phase 1, `e090537`).
  *(Closed 18 October 2026 by EPIC-19 Phase 3: `theme_assets`.)*
  It still misses `theme/` and `book.toml`: editing `theme/pk-elements.js`,
  which draws M2 on screen, or `figures.js` leaves `bower status` saying the
  site is in sync. Hashing `theme/**` would mark every book's site stale once
  (all three have a `theme/`), so it was left for the Figures EPIC rather
  than slipped in here;
  the `figures/` → `src/figures/` convention, with `make figures` and
  `figures-check` as the pattern a book copies; and, only if a book asks for
  script-free hover, a per-target embed: M4 showed it is needed, since
  pandoc keeps an `<object>` but packs only the fallback's file, leaving the
  epub with a dangling reference. `wrap_box` (`render.rs:586-605`) is the
  pattern. With M3's script available it is low priority.
- **a book's `theme/`** — `figures.js`, `figures.css`, and any custom
  element. They are HTML-only, so they belong to the book, as
  `step-meta.css` does. A repo template may carry a copy; bower should not
  inject one.
- **a crate beside pkcore** — the range grid's drawing (`pk-figures`'s
  `range_grid`) and the other poker panels. The gate is the sample book's
  own and stays in `books/hello-playbook/figures/`.
- **pkcore itself** — the three missing match arms for 4-2 (and 14 more
  `*_PLUS` constants that return nothing), found by M6. A fix there, then
  drop `PKCORE_GAPS` in `m6-wasm-js`. That test is off-book and no CI job
  runs it, so nothing announces the fix: run it by hand after a pkcore
  upgrade.

The follow-up is a **Figures EPIC**: promote M3's contract and `figures.js` to
the documented way a bower book draws, close the `theme/` and `book.toml`
fingerprint gap, give figures one tab stop each, decide whether the per-target
embed is worth building, and start the poker crate.