# EPIC-21: The ```` ```bowery ```` block — a checked table in any chapter (TABLES)

## Summary

- **Builds:** a fenced block a chapter writes as ```` ```bowery ```` holding
  a YAML table config. bower checks it at build time against pkcore's rules. In
  the HTML book it becomes a live `<bowery-table>`, and in the epub and PDF a
  still SVG of the moment the block names. *Rust for Failures* gets two: the
  prelude's bots table, and "The Hand" in "Why Rust", replayed where the text
  names Hansen and Negreanu, with the reader able to take Daniel's seat.
- **Why:** EPIC-19 made the table an image that a theme script upgrades,
  and declared that bower knows nothing about it (`bower-spec.md:887-890`).
  That was right for one opaque app. It is wrong for a control whose whole
  value is its config. A wrong config, like the one pkcore shipped for this
  very hand (pkcore DEFECT_040), would reach readers unchecked, and every
  still is a hand-run Playwright screenshot (`make table-shot`).
- **Shape:** the kernel still never sees the block: a fence with no
  directive is ordinary content (`bower-core/src/block.rs:108-111`), and that
  stays true. The `bower` crate gains a `tables` module behind a default-on
  feature. It links the `bowery` rlib (EPIC-20), checks every block before
  rendering, inlines the `hand:` file, and hands `render::chapter` a ready
  replacement per block per target. Bower injects the element and its script;
  the book vendors the bowery release the way it vendored pkarena0-web's.
- **Proves it:** `bower verify` fails, with the chapter, the line and pkcore's
  finding, when the_hand.yaml from before DEFECT_040 is dropped into the
  chapter; and passes with the fixed one. `make failures` renders both tables
  in HTML, epub and PDF. Playwright plays both in the rendered book. EPIC-19's
  `play/` tooling, `table.png`, `theme/table.*` and four Make targets are gone.
  `bower.lock` and every step SHA are unchanged.
- **Status:** Built 25 October 2026 against bowery `v0.3.0` (§ Status,
  § Built). Filed 19 October 2026 on `main` at `c872f7a`. No longer
  blocked on EPIC-20: bowery shipped `v0.1.0` (22 October) and `v0.2.0`
  (24 October). Aligned on 25 October 2026 with bowery `0.3.0` (renamed API,
  pkcore 0.20.0 dead cards), which is bumped on bowery `main` but not yet
  tagged. Phases 0b and 3a wait for that tag. See § What bowery is now.

---

## Context

### Where EPIC-19 left the book

The prelude's table is an image line (`books/rust4failures/src/prelude/ch00a-introduction.md:120`)
upgraded by `theme/table.js` (selector `img[src*="play/table.png"]`, `:17`;
import `:19`; `<pk-table>` `:21-22`), loaded by `book.toml:19-21`, styled by
`theme/table.css` (`book.toml:18`). The vendored build is
`src/play/pkarena/` (eight files, a 2.16 MB wasm), pinned by
`books/rust4failures/play/pkarena.lock` and checked by `play/check.sh`. The
still is `src/play/table.png` (432,885 bytes), taken by `play/shot.mjs`.
`Makefile:141-160` holds `table-fetch`, `table-check`, `table-shot` and
`table-e2e`, and `failures` depends on `table-check` (`:162`). Playwright lives
in `play/e2e/table.spec.ts` (3 tests). `bin/check-dependencies:24` lists npm
for it. `.gitignore:36-39` ignores its output.

**What stays from EPIC-19:** Phase 3, `site_fingerprint` hashing `theme/**`
and `book.toml` (`bower/src/publish.rs:823-851`, `:1027-1056`, `:1088-1092`,
`547bac1`). It is general and correct, and a bowery block still changes
`src/` and so the site.

### "Why Rust" names a hand it cannot show

`books/rust4failures/src/prelude/ch00c-why_rust.md:24-25`: "*Daniel Negreanu
getting crushed by Gus Hansen* in the most brutal hand I have ever seen on High
Stakes Poker", as a YouTube link. pkcore has the hand as data
(`data/hands/the_hand.yaml`). It was wrong in seven ways until pkcore EPIC-93
fixed it in 0.17.1 (DEFECT_040); the file is now recorded from the engine.

### How bower renders a fence today

bower is an mdBook preprocessor (`bower/src/mdbook_bower.rs`, HTML only,
`:43-50`). `preprocess()` resolves the plan and fails the build on error
(`:87-88`), then calls `render::chapter(text, path, plan, forge, target)`
per chapter (`:97-99`). The same function serves epub and PDF through
`render_plan` (`bower/src/publish.rs:520-559`). `render::chapter` is
infallible (`bower/src/render.rs:23-29`, returns `String`) and copies a fence
with no directive through untouched (`:43-58`). The per-target fork pattern
already exists in `wrap_box` (`:588-610`): HTML gets a `<div>`, while epub and
PDF get a blockquote.

Assets reach epub and PDF through `RenderPlan.assets` (`publish.rs:512-515`),
filled from every non-markdown file under `src/` (`book_assets`, `:815`).
Chapter-relative links are rebased for pandoc and Typst (`rebase_asset_links`,
`:569-627`). A generated SVG can join that list without a committed file.

### The boundaries that hold

- **bower-core has no dependencies** (`bower-core/Cargo.toml`; `make purity`,
  `Makefile:49-56`). pkcore cannot go there, and nothing here needs it to.
- **`make minimal`** builds `bower` with `--no-default-features`
  (`Makefile:58-59`). Without the `tables` feature a ```` ```bowery ````
  fence is an ordinary code block, as today.
- **`deny.toml`** allows exactly the licences in use (`deny.toml:7-17`) and
  crates.io only (`:31-32`). bowery and pkcore are MIT OR Apache-2.0. Their
  trees may bring a licence the list lacks, and Phase 0 runs `cargo deny` to
  find out.
- **The toolchain.** bower pins 1.98.1 (`rust-toolchain.toml`,
  `Cargo.toml:9`). pkcore needs 1.99.0. The workspace moves to 1.99.0. The
  *book's* `toolchain = "1.98.1"` for generated steps
  (`books/rust4failures/bower.toml:34`) is a separate pin and does not move.

### What bowery is now (25 October 2026, `0.3.0` on bowery `main`)

This EPIC was written before bowery existed. What shipped differs from the
names and shapes used below in these ways (bowery `CHANGELOG.md`
§ Unreleased, `docs/EPIC-110_Bowery.md`):

- **The API bower calls, renamed in 0.3.0.** bowery has no free functions.
  The calls this EPIC needs are `bowery::check::Checked::new(&config)`
  (was `check::check`), `bowery::draw::Renderer::svg(&frame, layout, width,
  theme)` (was `draw::svg`), `bowery::config::Config::from_yaml`, and
  `bowery::game::Game::new(checked)` with `seek`, `frame(view)` and
  `frame_with_odds(view)`. The types live in their modules, not at the crate
  root: `bowery::check::{Checked, Problem}` (`src/check.rs:66`, `:120`),
  `bowery::config::{Config, Moment}` (`src/config.rs:45`, `:288`).
- **The release tarball** (`scripts/dist.sh:60-65`) holds eight files,
  `bowery.js`, `bowery.css`, `bowery_wasm.js`, `bowery_wasm_bg.wasm`,
  `package.json`, `README.md` and both licences, plus `MANIFEST.sha256`.
  There is no `VERSION` file. The version is `package.json`'s `version`,
  which `dist.sh` refuses to ship unless it equals `Cargo.toml`'s. The wasm
  is about 1.3 MB, against pkarena0-web's 2.16 MB.
- **The still already describes itself.** `Renderer::svg` writes
  `role="img"` and an `aria-label` (the frame's caption) on the root `<svg>`
  (`src/draw/mod.rs:248`), so bower adds no label of its own.
- **Odds and outs** (0.2.0). In `replay` and `interactive` with `view: all`,
  the element shows each live seat's win percent and, two-handed at the turn,
  an outs bar. A `%` button toggles them; `controls: { odds: false }` drops
  the button, not the odds (`src/config.rs:496-502`). The Hand block below
  is that case, so readers see odds by default. In 0.3.0 both odds paths
  pass a folded seat's known cards to pkcore as dead cards (pkcore EPIC-123,
  DEFECT_042), which is what makes The Hand's turn read Negreanu 3%, not 2%.
- **mdBook's dark themes are followed.** The element draws dark when
  `<html>` has `coal`, `navy` or `ayu` (`js/bowery.js:43`), so the book needs
  no theme code for it.
- **Toolchain and licences.** bowery and pkcore 0.20.0 both declare
  `rust-version = "1.99.0"`, as 0a expects. bowery's tree needs MIT,
  Apache-2.0, BSD-3-Clause (`sha1_smol`, through pkcore's `uuid`) and
  Unicode-3.0 (bowery `deny.toml`), all four already in bower's
  `deny.toml:7-17`.

### What this EPIC does not do

- It does not teach the kernel a grammar. No directive key, no `Block` kind,
  no planner change, no `bower.lock` change. The block is content that
  bower's *render* layer understands.
- It does not build or style the table. That is bowery's (EPIC-20).
- It does not put a table in `hello-playbook`. The sample book carries no
  engine (`docs/spikes/figures/m6-wasm-js/README.md`). bower's tests use a
  fixture book under `bower-testkit` instead.
- It does not write the chapter prose around The Hand. It places the block,
  and the author writes the words.

---

## Status

| Component | Status |
|---|---|
| Phase 0 — toolchain 1.99.0, `cargo deny`, the `tables` feature | **Complete** 25 October 2026 — 1.99.0 green after clippy 1.99's new lints (38 sites); `cargo deny` clean, no licence added; `make minimal` and `make purity` green |
| Phase 1 — find and check blocks; located errors from `build`, `verify`, the preprocessor | **Complete** — `Tables::find`/`check`; 17 unit tests, 6 command tests; DEFECT_040's file: 7 findings (4 Seats, 2 Result, 1 Money) |
| Phase 2 — render: HTML element, epub/PDF still, inlined hand | **Complete** — `Renders`, `AssetSource::Bytes`; odds on paper ruled "as the page opens" |
| Phase 3 — the book: vendor bowery, two blocks, EPIC-19 footprint retired | **Complete** — bowery `v0.3.0` vendored (10 files); `bower.lock` byte-identical to `c872f7a` |
| Phase 4 — the proof: Playwright, paper, the red/green config | **Complete** — `make bowery-e2e` 3 passed; PDF page 11 shows The Hand's river; red/green recorded |
| Phase 5 — spec § 17 rewritten, docs, backlog | **Complete** — § 17.1, EPIC-19 superseded row, BACKLOG, TECHNICAL_DEBT |

### Built (25 October 2026)

- **Red, then green, in the real book (4c).** With pkcore's pre-fix file at
  `src/hands/the_hand.yaml`, `make failures` stopped at `failures-book`:
  `bower: 7 problem(s) with the book's tables`, each at
  `src/prelude/ch00c-why_rust.md:29: src/hands/the_hand.yaml:` (seats 2, 3,
  5 and 6 act unlisted (Seats); rank value 117 not 124, and a loss with the
  best hand (Result); a loss of 335,100 from a 331,400 stack (Money)). With
  the fixed file restored, `build` and `verify` were green ("every claim
  holds"). `status` reported the lock stale for a step in an uncommitted
  `ch01a-scratch.md` edit that predates this EPIC, not for a table.
- **Paper (4b).** The epub packs both stills (`EPUB/media/file4.svg`,
  "Preflop · blinds posted, cards dealt"; `file5.svg`, "River · 8♠"). The
  PDF shows The Hand's river on page 11: 9♣ 6♦ 5♥ 5♠ 8♠, Hansen 100%,
  Negreanu 0%, checked by eye.
- **The proof (4a).** `make bowery-e2e`: the prelude plays a hand to its end
  (11.3 s), The Hand goes on the record to the turn, the reader takes seat 4
  and calls, and the river is 8♠ (2.8 s); both from one origin. From
  `file://` each table keeps its still.
- **Rulings** made while building are in the branch's commit message:
  bower takes pkcore as a direct optional dependency to read a `hand:` file on
  its own (file-relative YAML errors, no text inlining); `Tables` is a type
  with associated functions, not free functions; `build` checks tables too
  (Scope 3); odds are drawn on paper when the page opens with them.

---

## Goals

- A chapter says **what table it wants, in YAML, where the text needs it**.
- **bower refuses a false table** at build time, naming the chapter, the line
  and the rule (Things: a block; Requirements: pkcore's rules and bowery's
  config rules; Logic: `bowery::check::Checked::new`).
- **Paper gets a real picture**, drawn by the same function the browser uses,
  at the moment the block names, with no screenshot step.
- **One version, two places:** the bowery crate bower links and the bowery
  build the book vendors are the same release, and `make failures` says so
  or fails.
- The kernel, the planner and `bower.lock` **do not notice**.

## Scope

1. A block is a fence whose info string is exactly `bowery`, with no
   directive before it. A `bowery` fence that *has* a directive is the
   directive's (a book about bower may show one as repo content) and is not a
   table.
2. The body is a bowery `Config` (EPIC-20 § Config) in YAML, plus two keys
   bower consumes and removes: `hand: <path>` (a YAML file, resolved relative
   to the chapter, which must sit under `src/`; bower inlines it) and
   `still: <moment>` (what the epub and PDF draw; default `start`, then the
   final moment).
3. bower checks every block in every chapter the command sees: the
   chapters of the resolved plan for `build`, `verify` and `publish`, and the
   chapters mdBook hands the preprocessor (`bower/src/mdbook.rs:147`).
   `REJECTED_` and commented-out chapters are checked only if listed. Any problem fails
   the command, and all problems are printed, as `Errors` already are
   (`bower-core/src/lib.rs:611`).
4. HTML: the block becomes `<bowery-table base="…">` with the config inline
   and the still as its fallback, an inline `<svg>`. The first block in a chapter also
   emits the module `<script>`.
5. epub and PDF: the block becomes `![<caption>](bowery/<chapter>-<n>.svg)`
   plus one line with the published book's URL for the live table, if
   `bower.toml` names one. The SVG is a generated asset.
6. The vendored bowery build's version must equal the `bowery` crate version
   in `Cargo.lock`. bower reads the `version` field of the book's
   `src/bowery/package.json` (the tarball has no `VERSION` file; § What
   bowery is now). A mismatch is a build error naming both.

---

## Design

### `bower/src/tables.rs` (feature `tables`, default on)

```rust
/// One ```bowery block, found and checked.
pub struct TableBlock {
    pub chapter: String,          // src-relative chapter path
    pub line: usize,              // the fence's opening line, 1-based
    pub config: bowery::check::Checked,  // hand inlined, `hand`/`still` consumed
    pub still: bowery::config::Moment,
}

pub struct TableProblem { pub chapter: String, pub line: usize, pub problem: bowery::check::Problem }

/// Every block in the book, or every problem. Pure apart from reading `hand:` files.
pub fn find(chapters: &[(String, String)], src: &Path) -> Result<Vec<TableBlock>, Vec<TableProblem>>;  // (path, text); `src` resolves `hand:`

/// What `render::chapter` substitutes for each block, per target.
pub fn renders(blocks: &[TableBlock], target: Target, base: &str) -> Renders;   // (chapter, line) -> String
pub fn stills(blocks: &[TableBlock]) -> Vec<RenderAsset>;                        // bowery/<chapter>-<n>.svg
```

`find` reuses `render.rs`'s fence scan (`fence_info`, `:309`) so "what is a
fence" has one answer. A `TableProblem` prints as
`src/prelude/ch00c-why_rust.md:27: hand streets.river.actions[1].amount:
calls 205000 with 201700 behind (Amount)`, and its line offset is inside the
inlined file when the finding is in the hand.

### Wiring

- `render::chapter` gains a `&Renders` argument. For a `bowery` fence with no
  directive, it emits the render for `(chapter, line)` instead of copying.
  It stays infallible, because checking happened before.
- `mdbook_bower::preprocess` (`:70-102`), `run_verify` (`main.rs:367-471`),
  and `run_publish` (`main.rs:835`) call `tables::find` right after `resolve`.
  On `Err` they print every problem and fail: the preprocessor as at
  `:87-88`, verify by counting them into its exit status (`:451-470`).
- `RenderAsset` is a file to copy, `{ rel, from: PathBuf }`
  (`publish.rs:486-493`). It becomes `{ rel, from: AssetSource }` with
  `AssetSource::File(PathBuf) | Bytes(Vec<u8>)`, and `copy_assets`
  (`:902-917`) writes the bytes. A still never touches `src/`. The
  fingerprint is unaffected: it hashes `src/`, and a still is a function of
  the chapter text and `Cargo.lock`, which are hashed already.
- `render_plan` (`publish.rs:520-559`) appends `tables::stills` to `assets`
  for epub and PDF. HTML needs no file: its fallback is the same SVG, inline
  in the page, so the preprocessor writes nothing to disk.
- Without the feature, `Renders` is empty and the fence copies through
  (Scope: `make minimal`).

### The rendered HTML

```html
<bowery-table base="../bowery/">
  <script type="application/yaml">…the checked config, hand inlined…</script>
  <svg class="bowery" role="img" aria-label="…the frame's caption…" …>…the still, from Renderer::svg…</svg>
</bowery-table>
<script type="module" src="../bowery/bowery.js"></script>   <!-- first block in the chapter only -->
```

`base` is chapter-relative, so `file://` and a sub-path site both resolve.
mdBook's `print.html` (on in this book) rewrites only `<a>` and `<img>`
links, so there `base` and the script do not resolve. The table stays as its
inline still, which is the print page's right behaviour, and no error shows.
The fallback is the still's SVG inline, exactly as `Renderer::svg` returns
it; its `role` and `aria-label` are bowery's (§ What bowery is now). Raw HTML passes through
mdBook, and the module tag replaces EPIC-19's `additional-js`. Pages without a
table load no script.

### The book side

```
books/rust4failures/
  bowery/                  (was play/) lock, fetch.sh, check.sh, e2e/, package.json
    bowery.lock            tag = "v0.3.0" + per-file sha256
  src/bowery/              (was src/play/pkarena/) the release tarball's eight files
  src/hands/the_hand.yaml  pkcore's, after DEFECT_040; SOURCE names pkcore's commit
```

`fetch.sh` and `check.sh` are EPIC-19's, renamed and pointed at
`bowery-vX.Y.Z.tar.gz`. The directory is `bowery/`, not `play/`, because
`play` already means a `notebook="play"` cell in this book
(`bower-spec.md` § 15).

The two blocks:

```bowery
# ch00a-introduction.md — replaces the image at :120
mode: play
seat: 1
players:
  - { seat: 1, name: You,               stack: 10000 }
  - { seat: 2, name: tight_aggressive,  stack: 10000, bot: tight_aggressive }
  # … nine seats, as the EPIC-19 table had
table: { stakes: { small_blind: 50, big_blind: 100 } }
layout: ring
```

```bowery
# ch00c-why_rust.md — after :25
mode: interactive
hand: ../hands/the_hand.yaml
view: all
seat: 4          # "Take Daniel's seat" (0-based; pkcore TestData::the_hand_seats)
layout: spotlight
start: flop
still: river
# odds show by default here (interactive, view: all); `controls: { odds: false }`
# would drop the % button but keep them on
```

**Open decision: odds on paper.** The element shows the percents for The
Hand; the epub and PDF still is drawn by bower. Two choices: draw it with
`Game::frame_with_odds` whenever the element would show odds at the `still:`
moment, so paper matches the page; or always with `Game::frame`, so paper
carries no sampled numbers. A preflop percent is Monte Carlo, and 32-bit wasm
and 64-bit native sample differently (bowery `CHANGELOG.md` § 0.2.0), so a
paper preflop figure could differ from the browser's. At The Hand's
`still: river` the percents are exact, Hansen 100% and Negreanu 0% (bowery
`tests/odds.rs:137-143`), so the sampling concern does not arise there.
Decide in Phase 2b.

---

## Work Items

### Phase 0 — Toolchain, licences, feature

- [ ] **0a.** `rust-toolchain.toml` and `Cargo.toml:9` move to 1.99.0, and
  `make` is green before anything else changes. CI installs 1.99.0 fresh;
  reproduce its first run locally with an empty `RUSTUP_HOME` before pushing.
  The comment at `books/rust4failures/bower.toml:30-33` says the book's
  1.98.1 "matches the workspace pin". Reword it so it no longer claims that.
- [ ] **0b.** Add `bowery = { version = "0.3", default-features = false,
  optional = true }` to `bower/Cargo.toml`, and `tables = ["dep:bowery"]` to
  `default`. Run `cargo deny check`. Add a licence to `deny.toml` only if a
  named crate requires it, with the crate named in the comment, as the
  file's rule says (`deny.toml:9-11`). None is expected: bowery's four
  licences are already allowed (§ What bowery is now). Needs bowery
  `v0.3.0` on crates.io.
- [ ] **0c.** `make minimal` and `make purity` are still green.

### Phase 1 — Find and check

- [ ] **1a.** `tables::find` with fixtures in
  `bower-testkit/fixtures/tables/`: a clean block; a block with a config
  problem; a block whose `hand:` is pkcore's pre-DEFECT_040 file; a missing
  `hand:` file; a `hand:` outside `src/`; a `bowery` fence under a directive
  (not a table).
- [ ] **1b.** Wire into the preprocessor, `verify` and `publish`. Tests: each
  command exits non-zero on the bad fixtures and prints `chapter:line:`, and
  a finding for every machine-detectable DEFECT_040 item appears, not just
  the first.
- [ ] **1c.** The version rule (Scope 6) with a fixture whose
  `src/bowery/package.json` names another version.

### Phase 2 — Render

- [ ] **2a.** `Renders` threaded through `render::chapter`. HTML output test:
  the element, the inline config, the fallback image, and one script tag per
  chapter.
- [ ] **2b.** `stills` for epub and PDF, drawn with `Renderer::svg`. Test:
  the asset is in `RenderPlan`, and the link is rebased
  (`rebase_asset_links`). Settle the open decision on odds on paper
  (§ The book side) and test the choice.
- [ ] **2c.** Without `tables`: the fence is byte-identical to today's output.

### Phase 3 — The book

- [ ] **3a.** `books/rust4failures/bowery/` from `play/` (rename, retarget,
  `bowery.lock` at `v0.3.0`, its eight files and `MANIFEST.sha256`),
  `make bowery-fetch bowery-check bowery-e2e`
  replacing `table-*`, and `failures` depending on `bowery-check`.
- [ ] **3b.** `src/hands/the_hand.yaml` with `SOURCE`.
- [ ] **3c.** Replace `ch00a-introduction.md:118-124` (the image, "Press
  **Deal**", the licence caption) with the play block and one line of text.
  Add The Hand block after `ch00c-why_rust.md:25`.
- [ ] **3d.** Retire: `src/play/` (all of it, `table.png` included),
  `theme/table.js`, `theme/table.css`, `book.toml:18-21`, `play/shot.mjs`,
  `Makefile:141-160` and the `table-check` prerequisite at `:162`,
  `bin/check-dependencies:24` (npm stays if `bowery-e2e` needs it),
  `.gitignore:36-39` (retargeted to `bowery/`).
- [ ] **3e.** `make failures` green; `bower.lock` byte-identical to `c872f7a`.

### Phase 4 — The proof

- [ ] **4a.** Playwright against the rendered book: the prelude plays a hand
  to its last frame; "Why Rust" steps from flop to river, takes seat 4, calls, and
  sees 8♠ on the river; every request is same-origin.
- [ ] **4b.** Paper: the epub packs both SVGs, and the PDF shows The Hand's
  river still. Record the page number and check it by eye, as EPIC-19 § Measured
  did.
- [ ] **4c.** The red/green config. Put pkcore's pre-fix file in
  `src/hands/`: `make failures` fails with the findings pkcore reports for it
  (rules {Seats, Result, Money}; EPIC-20 1c). Restore the fixed
  file: green. Record both runs in the Phase 4 commit message.

### Phase 5 — Docs

- [ ] **5a.** `bower-spec.md` § 17 rewritten: "the picture is the embed"
  stays the rule for any embed, and a new subsection covers the one embed
  bower knows by name, why (config is content that can be false), and the
  boundary (render layer only; kernel, planner and lock untouched).
- [ ] **5b.** EPIC-19 § Status gets a closing row: superseded by EPIC-20/21
  at `<sha>`. BACKLOG: move both to Recently completed. The unwritten
  "Figures" EPIC row (`BACKLOG.md:86`) gets a note that bowery's `draw` is
  the poker drawing crate it names.
- [ ] **5c.** `TECHNICAL_DEBT.md:210-216` (epub SVG untested on Kindle and
  EPUB 2): add that the table stills share the risk.

---

## Test Plan

- `tables__find_*` (1a) — what is and is not a block.
- `tables__problems_are_located` — chapter, line, rule; all of them.
- `tables__version_mismatch_fails` — Scope 6.
- `render__bowery_html` / `render__bowery_paper` / `render__bowery_without_feature`.
- `make failures` — the real book, all three targets.
- `bowery/e2e/book.spec.ts` — both tables in the rendered book, same-origin.
- 4c — the red/green run with DEFECT_040's file, recorded.

## Key Files

| File | Role |
|---|---|
| `bower/src/tables.rs` | find, check, render, stills (new) |
| `bower/src/render.rs` | `Renders` substitution at the directive-less fence path (`:43-58`) |
| `bower/src/mdbook_bower.rs`, `main.rs`, `publish.rs` | the check wired into each command; stills into `assets` |
| `bower/Cargo.toml`, `rust-toolchain.toml`, `deny.toml` | feature, toolchain, licences |
| `bower-testkit/fixtures/tables/` | the fixture book |
| `books/rust4failures/bowery/`, `src/bowery/`, `src/hands/` | vendoring, the build, the hand |
| `books/rust4failures/src/prelude/ch00a-introduction.md`, `ch00c-why_rust.md` | the two blocks |
| `bower-spec.md` § 17 | the rule, amended |

## Reuse (do NOT recreate)

- `render.rs` fence scanning (`fence_info`, `:309`) and the target fork
  (`wrap_box`, `:588-610`).
- `RenderPlan.assets` and `rebase_asset_links` (`publish.rs:512-515`,
  `:569-627`): stills ride the existing asset path.
- EPIC-19's `fetch.sh` / `check.sh` / lock shape and its Playwright harness
  (`play/e2e/`, `playwright.config.ts`, `serve.mjs`), renamed.
- `site_fingerprint` over `theme/**` (EPIC-19 Phase 3), kept as is.
- `bowery::check::Checked::new`, `bowery::game::Game`,
  `bowery::draw::Renderer::svg` (EPIC-20, names as of bowery 0.3.0): bower
  adds no poker logic.

## Compatibility

- **Preserves** `bower.lock`, every step SHA, the kernel's zero dependencies,
  `make minimal`, and every book without a ```` ```bowery ```` fence
  (byte-identical output).
- **Adds** the `tables` feature, a default dependency on `bowery` and,
  through it, on pkcore.
- **Changes** the workspace toolchain to 1.99.0, and spec § 17's "no grammar"
  to "no grammar in the kernel".
- **Removes** EPIC-19's book-side tooling and the pkarena0-web embed from
  *Rust for Failures*.

## Dependencies

- **Blocked by:** the bowery `v0.3.0` release (crates.io for 0b, the GitHub
  tarball for 3a). EPIC-20 itself shipped (`v0.1.0`, then `v0.2.0`). pkcore
  EPIC-93 and DEFECT_040, which it needed through EPIC-20, shipped in pkcore
  0.17.1; bowery 0.3.0 rides pkcore 0.20.0.
- **Built on:** EPIC-19 (vendoring shape, harness, fingerprint); EPIC-18 (the
  SVG contract, M3/M7); EPIC-03 (the preprocessor).
- **Related:** the unwritten Figures EPIC (`BACKLOG.md:86`).

## Verification

```bash
make                     # fmt, clippy, tests, purity, minimal, docs
make failures            # bowery-check, then build, verify, status for the real book
cargo run -q -p bower -- --book books/rust4failures publish --target epub
cargo run -q -p bower -- --book books/rust4failures publish --target pdf
make bowery-e2e
git diff c872f7a -- books/rust4failures/bower.lock   # empty
```

Exit criteria:

1. A book with pkcore's pre-fix hand fails `verify`, the preprocessor and
   `publish`, each printing every machine-detectable DEFECT_040 finding with
   chapter and line.
2. *Rust for Failures* builds green in all three targets with both tables. The
   HTML tables play, and the epub and PDF show the stills.
3. `bower.lock` is unchanged and `make purity` is green.
4. No file from EPIC-19's book-side footprint (§ Context) remains, except the
   fingerprint code.
5. A book with no ```` ```bowery ```` fence renders byte-identically to
   `c872f7a`.
