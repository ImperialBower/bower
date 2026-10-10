# Figures Gallery (EPIC-18) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Ship an "Appendix: figures" in `books/hello-playbook` that shows two figures (F-gate, F-grid) drawn by every carryable method, with each method's measured scorecard, kept honest by `make figures-check` and a path-filtered `figures.yml`.

**Architecture:** Every figure is a markdown image link to a committed SVG under `src/figures/<method>/`, which bower already carries to HTML, epub, and PDF. Interaction is layered on in the HTML book only (`theme/figures.js`, `theme/pk-elements.js`, an M7 wasm), and falls back to the image. Sources live in `books/hello-playbook/figures/`; `figures/build.sh` regenerates outputs, `figures/compare.sh` proves the committed outputs match.

**Tech Stack:** Rust 1.98.1 (bower; the excluded `pk-figures` crate, serde_json, wasm-bindgen), mdBook 0.4, pandoc 3.11, Typst, node 24 (via asdf), `wasm-pack`, `@mermaid-js/mermaid-cli` (`mmdc`), bash, GitHub Actions.

**Spec:** `docs/EPIC-18_SPIKE_Figures.md` — read it before any task. This plan argues from it.

## Global Constraints

- **Git:** the executor never runs a state-changing git command (user's global rule). Every "Commit" step means: stop and tell the user the exact `git add … && git commit -m "…"` to run, and wait. Reading git (`status`, `diff`, `log`) is fine.
- **Sample book:** chapters 1–7, `bower.toml`, and `bower.lock` are not edited. `make plan` must leave `bower.lock` byte-identical; `make build` must produce the same SHAs.
- **No `bower:` directive** appears in `appendix-figures.md`.
- **bower-core is not changed.** No figure directive, preprocessor, or per-target embed is added to bower.
- **No pkcore** in `books/hello-playbook/` or the workspace. pkcore appears only under `docs/spikes/figures/m6-wasm-js/`.
- **No Rust for Failures** dependency in any task, check, or exit criterion.
- **`make ayce` gains no required tool.** node, `mmdc`, `wasm-pack` are optional in `bin/check-dependencies`.
- **SVG contract** (spec § Design → The SVG contract): root `<svg>` carries `class="pk-figure" data-figure="gate|grid" data-state="…" data-states="…" role="img" aria-label="…"`; nodes are `<g class="node" data-node data-detail>`; cells are `<g class="cell" data-hand data-combos data-weight>`; colours are presentation attributes (paper ignores CSS); **no `id` attributes, no `opacity`, no `display:none`, no `<foreignObject>`** anywhere in a figure SVG.
- **Integer coordinates only** in generated SVG, and weights written as the strings `1`, `0.5`, `0` — so the native and wasm builds cannot disagree on float formatting.
- **Before any commit point:** `make` (the full `ayce`, which includes `make docs`) green. Clippy alone misses private doc links.
- **Test names** follow the module's existing `subject__behaviour` convention (`bower/src/publish.rs:2140`).
- **Measurement protocol (used by every method task):**
  - C1: `wc -c` summed over every file the figure needs beyond mdBook's own (its SVGs, scripts, CSS, wasm, JSON).
  - C2: serve with `python3 -m http.server -d books/hello-playbook/book 8000`, open `http://localhost:8000/appendix-figures.html` with devtools Network open; record any request not to `localhost`. Then open the same file via `file://` and record what still works.
  - C3: tool names the method needs that are not in `bin/check-dependencies` as of `b512033` (cargo, git, pandoc, typst, cargo-audit, cargo-deny, mdbook, gh).
  - C4: devtools → Command menu → "Disable JavaScript", reload, record what the section shows.
  - C5: "one file" / "generated from one source" / "two renderers".
  - C6: the `check.sh` table for the method's SVGs (paste it into the section).
  - C7: "typed" (author's literals) or "engine".
  - C8: hover · step-through · chips, each yes/no.
  - C9: switch mdBook's theme ayu → light → coal; does the figure follow?
  - C10: Tab from the top of the section; can every hover target be reached and does the detail line update?
  - C11: can `hello-playbook` carry it without pkcore? yes / cannot (+reason).
  - C12: in a scratch copy, add a `docs` node that joins the gate at a new state `ch08` (`detail: "cargo doc --no-deps"`); count the lines you wrote for that method and the minutes it took; discard the copy.

## Review Focus

1. **The book opened from `file://` or with fetch blocked** — a reader expects every figure to still appear as a picture. Pinned in Task 5 Step 6 and Task 9 Step 6 (script must leave the `<img>` and log, never blank it).
2. **mdBook's `print.html`** — it concatenates every chapter, so every figure appears there too, and the scripts run there. A reader printing the book expects the figures to render and chips not to cross-wire. Pinned in Task 5 Step 7 (no `id`s in SVGs; behaviour per box, not per page).
3. **Dark themes (`ayu` is the default)** — a reader expects a static `<img>` figure on a dark page to be legible. The presentation fills are light-on-light by design, so the figure is a light card; pinned in Task 4 Step 5 (view every method's static form on ayu).
4. **Keyboard-only reader** — expects chips to be real buttons and every hover target focusable, and expects focus not to vanish when M7 redraws. Pinned in Task 5 Step 8 and Task 8 Step 6.
5. **The epub** — a reader expects each figure exactly once. Raw HTML (`<pk-gate>`, `<object>`) survives into an epub and may duplicate or blank a figure. Pinned in Task 6 Step 4 and Task 9 Step 7 (open the epub and count figures).

---

## File Structure

| Path | Responsibility | Task |
|---|---|---|
| `bower/src/publish.rs` | `digest_bytes`, `AssetBytes`, `read_assets`, `site_assets`, `site_fingerprint(book, lock, assets)` | 1 |
| `bower/src/main.rs` | pass assets at the three `site_fingerprint` call sites | 1 |
| `bower/tests/site.rs` | pass assets in its two call sites | 1 |
| `books/hello-playbook/src/SUMMARY.md` | list the appendix | 2 |
| `books/hello-playbook/src/appendix-figures.md` | the gallery | 2, then every method task |
| `bower-testkit/src/fixtures.rs` | the fixture mirrors the new chapter | 2 |
| `bower/src/loader.rs`, `bower/src/publish.rs`, `bower/tests/publish.rs` | chapter-list tests: 8 → 9 | 2 |
| `.tool-versions` | pin node for asdf | 3 |
| `books/hello-playbook/figures/gate.json`, `ranges.json` | the two fixtures | 3 |
| `docs/spikes/figures/transcribe-ranges.mjs` | provenance of `ranges.json` | 3 |
| `docs/spikes/figures/check.sh` | the paper probe | 3 |
| `docs/spikes/figures/SCORECARD.md` | the matrix | 3, 14 |
| `books/hello-playbook/figures/build.sh` | regenerate outputs into a directory | 3, then each method task appends a block |
| `books/hello-playbook/figures/m3/*.svg` | M3's authored SVGs | 4 |
| `docs/spikes/figures/m3-grid-once.mjs` | provenance of the two authored grid SVGs | 4 |
| `books/hello-playbook/theme/figures.js`, `figures.css` | the HTML-only layer | 5, 8 |
| `books/hello-playbook/book.toml` | `additional-js`, `additional-css` | 5, 9 |
| `books/hello-playbook/figures/make-m4.mjs` | M3 → M4 (titles, hover style) | 6 |
| `Cargo.toml` | `exclude` the M7 crate | 7 |
| `books/hello-playbook/figures/m7-rust-svg/` | the drawing crate | 7, 8 |
| `books/hello-playbook/figures/check-m7.mjs` | committed wasm vs host SVGs | 8 |
| `books/hello-playbook/theme/pk-elements.js` | M2's custom elements + `toSVG` | 9 |
| `books/hello-playbook/figures/export-m2.cjs` | writes M2's SVGs | 9 |
| `books/hello-playbook/figures/m5/` | Mermaid sources and configs | 10 |
| `books/hello-playbook/figures/compare.sh` | `figures-check` | 11 |
| `Makefile`, `bin/check-dependencies`, `.github/workflows/figures.yml` | tooling | 11 |
| `docs/spikes/figures/m1-iframe/` | off-book M1 | 12 |
| `docs/spikes/figures/m6-wasm-js/` | off-book M6 and M7-with-pkcore | 13 |
| `docs/EPIC-18_SPIKE_Figures.md`, `BACKLOG.md` | status, scorecard, recommendation | 14 |

---

### Task 1: The site fingerprint sees assets

**Files:**
- Modify: `bower/src/publish.rs:958-1004` (digest, site_fingerprint), tests at `:2140-2210`
- Modify: `bower/src/main.rs:641`, `:713`, `:808`
- Modify: `bower/tests/site.rs:46`, `:174-177`

**Interfaces:**
- Produces: `pub type AssetBytes = (String, Vec<u8>);` · `pub fn digest_bytes(bytes: &[u8]) -> String` · `pub fn read_assets(assets: &[RenderAsset]) -> Result<Vec<AssetBytes>, PublishError>` · `pub fn site_assets(book_root: &Path) -> Result<Vec<AssetBytes>, PublishError>` · `pub fn site_fingerprint(book: &BookSource, lock: &str, assets: &[AssetBytes]) -> String`

- [ ] **Step 1: Write the failing tests** in the `tests` module of `bower/src/publish.rs`, after `fingerprint__a_moved_part_changes_it`:

```rust
    #[test]
    fn fingerprint__a_changed_figure_changes_it() {
        // The bug EPIC-18 found: a redrawn figure left `bower status` saying
        // the site was in sync, because only prose was hashed.
        let (book, _) = sample_plan();
        let a = vec![("figures/a.svg".to_string(), b"<svg>one</svg>".to_vec())];
        let b = vec![("figures/a.svg".to_string(), b"<svg>two</svg>".to_vec())];
        assert_ne!(
            site_fingerprint(&book, "lock", &a),
            site_fingerprint(&book, "lock", &b)
        );
        assert_ne!(
            site_fingerprint(&book, "lock", &a),
            site_fingerprint(&book, "lock", &[]),
            "adding a figure is a change too"
        );
    }

    #[test]
    fn fingerprint__a_book_without_assets_is_unchanged() {
        // A site published before figures existed must not turn stale the day
        // they ship: no assets, no bytes appended.
        let (book, _) = sample_plan();
        let mut before = String::from("lock");
        for c in &book.chapters {
            before.push_str(&c.path);
            before.push('\n');
            before.push_str(&c.text);
        }
        for part in &book.parts {
            before.push_str("\npart\n");
            before.push_str(&part.title);
            before.push('\n');
            before.push_str(&part.first);
            before.push('\n');
        }
        assert_eq!(site_fingerprint(&book, "lock", &[]), digest(&before));
    }

    #[test]
    fn fingerprint__reads_non_utf8_bytes() {
        // A `.wasm` is not text. The fingerprint hashes bytes, not a String.
        let (book, _) = sample_plan();
        let wasm = vec![("figures/m7/x.wasm".to_string(), vec![0x00, 0x61, 0x73, 0x6d, 0xff])];
        assert_eq!(site_fingerprint(&book, "lock", &wasm).len(), 16);
    }

    #[test]
    fn book_assets__lists_figures_in_order() {
        let dir = std::env::temp_dir().join("bower-book-assets-figures");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src/figures/m3")).unwrap();
        std::fs::write(dir.join("src/ch01.md"), "# One\n").unwrap();
        std::fs::write(dir.join("src/figures/m3/gate-ch03.svg"), "<svg/>").unwrap();
        std::fs::write(dir.join("src/figures/m3/gate-ch02.svg"), "<svg/>").unwrap();
        let rels: Vec<String> = book_assets(&dir).into_iter().map(|a| a.rel).collect();
        assert_eq!(rels, ["figures/m3/gate-ch02.svg", "figures/m3/gate-ch03.svg"]);
        let read = read_assets(&book_assets(&dir)).unwrap();
        assert_eq!(read[0], ("figures/m3/gate-ch02.svg".to_string(), b"<svg/>".to_vec()));
    }
```

Also update the existing calls in that module to the new arity: `fingerprint__a_partless_book_is_unchanged` (`site_fingerprint(&book, "lock")` → `site_fingerprint(&book, "lock", &[])`), `fingerprint__a_renamed_part_changes_it` (three calls), `fingerprint__a_moved_part_changes_it` (two calls), and the two calls near `:2205` (`site_fingerprint(&sample_plan().0, "lock-a")` → `…, "lock-a", &[])`, same for `lock-b`).

- [ ] **Step 2: Run to verify failure**

Run: `cargo test -p bower --lib fingerprint__ book_assets__lists`
Expected: compile errors — `site_fingerprint` takes 2 arguments, `read_assets` not found.

- [ ] **Step 3: Implement** in `bower/src/publish.rs`. Replace `digest` (`:964-971`) with:

```rust
pub fn digest(text: &str) -> String {
    digest_bytes(text.as_bytes())
}

/// [`digest`] over raw bytes. A figure's SVG is text; its `.wasm` is not, and
/// the site fingerprint has to hash both.
#[must_use]
pub fn digest_bytes(bytes: &[u8]) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{h:016x}")
}
```

(keep `digest`'s existing doc comment and `#[must_use]` above it). Replace `site_fingerprint` (`:987-1004`) with the version below, and add one sentence to its doc comment: after "So: the lock, plus every chapter's source, plus every part mark." add "plus the bytes of every file under `src/` that is not a chapter — a redrawn figure changes the render without changing a word (EPIC-18)."

```rust
pub fn site_fingerprint(book: &BookSource, lock: &str, assets: &[AssetBytes]) -> String {
    let mut all = String::from(lock);
    for chapter in &book.chapters {
        all.push_str(&chapter.path);
        all.push('\n');
        all.push_str(&chapter.text);
    }
    // Parts go last, and only when there are any, so a book without parts
    // keeps the fingerprint it had before parts existed.
    for part in &book.parts {
        all.push_str("\npart\n");
        all.push_str(&part.title);
        all.push('\n');
        all.push_str(&part.first);
        all.push('\n');
    }
    // Assets go after parts by the same rule: a book without figures keeps
    // the fingerprint it had before figures existed.
    let mut bytes = all.into_bytes();
    for (rel, data) in assets {
        bytes.extend_from_slice(b"\nasset\n");
        bytes.extend_from_slice(rel.as_bytes());
        bytes.push(b'\n');
        bytes.extend_from_slice(data);
    }
    digest_bytes(&bytes)
}

/// One asset as the site fingerprint reads it: its `src`-relative path and
/// its bytes.
pub type AssetBytes = (String, Vec<u8>);

/// Read every asset [`book_assets`] found, keeping its order.
///
/// # Errors
///
/// [`PublishError::Read`] if a file cannot be read — removed between the walk
/// and the read, or unreadable. A fingerprint that skipped it would claim a
/// site is in sync with a book nobody could render.
pub fn read_assets(assets: &[RenderAsset]) -> Result<Vec<AssetBytes>, PublishError> {
    assets
        .iter()
        .map(|a| {
            std::fs::read(&a.from)
                .map(|bytes| (a.rel.clone(), bytes))
                .map_err(|source| PublishError::Read {
                    path: a.from.clone(),
                    source,
                })
        })
        .collect()
}

/// Every asset of the book at `book_root`, read — what [`site_fingerprint`]
/// needs beside the book and the lock.
///
/// # Errors
///
/// As [`read_assets`].
pub fn site_assets(book_root: &Path) -> Result<Vec<AssetBytes>, PublishError> {
    read_assets(&book_assets(book_root))
}
```

- [ ] **Step 4: Update the callers.** In `bower/src/main.rs`:
  - `run_status`: after `let Ok(book_for_site) = BookLoader::new(book_root).load() else { … };` add
    ```rust
    let site_assets = match bower::publish::site_assets(book_root) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("bower: {e}");
            return ExitCode::FAILURE;
        }
    };
    ```
    and change `:641` to `&bower::publish::site_fingerprint(&book_for_site, &lock_text(&resolved), &site_assets),`.
  - `run_push` (`:713`): add the same `let site_assets = match … ;` block after the book loads, then `site_fingerprint(&book, &lock_text(&resolved), &site_assets)`.
  - `run_publish` (`:808`): add the same block right after `let book = match BookLoader::new(book_root).load() { … };`, then inside the closure `site_fingerprint(&book, &lock_text(&resolved), &site_assets)`.

  In `bower/tests/site.rs`: add `site_assets` to the `use bower::publish::{…}` line; in `sample()` change to `site_fingerprint(&book, &lock_text(&resolved), &site_assets(&book_root()).unwrap())`; in `a_prose_edit_alone_makes_the_site_stale` add `let assets = site_assets(&book_root()).unwrap();` and pass `&assets` to both calls.

- [ ] **Step 5: Run to verify pass**

Run: `cargo test -p bower --lib fingerprint__ book_assets__ digest__ && cargo test -p bower --test site`
Expected: all PASS.

- [ ] **Step 6: Gate**

Run: `make`
Expected: green.

- [ ] **Step 7: Commit (user runs)**

```bash
git add bower/src/publish.rs bower/src/main.rs bower/tests/site.rs
git commit -m "publish: the site fingerprint hashes every asset under src/ (EPIC-18 phase 1)"
```

---

### Task 2: The appendix exists, empty, in every target

**Files:**
- Create: `books/hello-playbook/src/appendix-figures.md`
- Modify: `books/hello-playbook/src/SUMMARY.md`
- Modify: `bower-testkit/src/fixtures.rs:85-150`
- Modify: `bower/src/loader.rs:458-472`, `bower/src/publish.rs:2017-2040` (and `write_chapters__a_partless_book_writes_todays_names` just after), `bower/tests/publish.rs:114-128`, `:219-223`

**Interfaces:**
- Produces: the chapter `src/appendix-figures.md` titled `Appendix: figures`, ninth and last in the book. Every later task fills one of its sections.

- [ ] **Step 1: Write the failing test changes first.**
  - `bower/src/loader.rs` `loader__reads_hello_playbook_in_summary_order`: append `"src/appendix-figures.md",` after `"src/appendix-credits.md",`.
  - `bower/src/publish.rs` `write_chapters__…` (the parted one at `:2017`): change the comment to `// Nine chapters and the sample's three part dividers (EPIC-17).`, append `"012-appendix-figures.md",` after `"011-appendix-credits.md",`, and change the message to `"the appendices are last, outside Part III"`. In `write_chapters__a_partless_book_writes_todays_names`, append `"009-appendix-figures.md",` after `"008-appendix-credits.md",`.
  - `bower/tests/publish.rs` `both_targets_carry_every_chapter_and_its_metadata`: `8` → `9`; keep `assert_eq!(p.chapters[7].title, "Appendix: credits");` and add `assert_eq!(p.chapters[8].title, "Appendix: figures");`. In the nav test at `:219`, after the credits assertion add:
    ```rust
    let figures = nav.find("Appendix: figures").expect("no figures appendix");
    assert!(figures > appendix, "the figures appendix follows the credits");
    ```
  - Any other `assert_eq!(files.len(), N)` on the partless or parted sample in `publish.rs` (e.g. `:2112` `assert_eq!(files.len(), 10);`) — leave it if it uses `parted_plan` with a hand-built three-chapter parts list; re-run decides.

- [ ] **Step 2: Run to verify failure**

Run: `cargo test --workspace`
Expected: FAIL in `loader__reads_hello_playbook_in_summary_order`, `write_chapters__…`, `both_targets_carry_every_chapter_and_its_metadata`.

- [ ] **Step 3: Create the chapter.** `books/hello-playbook/src/appendix-figures.md`:

```markdown
# Appendix: figures

This appendix is a test bench. It draws the same two pictures several ways,
so that every build of this book — the web page, the epub, the PDF — shows
whether each way still works.

The two pictures are:

- **The gate** — `make ayce` and what it depends on, at chapter 2, chapter 3,
  and chapter 5. The list grows as the book does.
- **A hand-range grid** — thirteen by thirteen poker starting hands, shaded by
  how often a player on the button opens them, or the big blind defends. It
  is not about Rust. It is here because it is the kind of figure the poker
  books need, and a grid is a harder test than a graph.

On the web page a figure can respond: hover or tab to a box for its detail,
press a chip to change the state. In the epub and the PDF every figure is a
still picture. If a figure ever goes missing from one of them, that is this
appendix doing its job.

Each section ends with a scorecard row. The criteria are listed at the end.
The full write-up, and the reasoning behind the choice of method, is
`docs/EPIC-18_SPIKE_Figures.md` in the bower repository.

## M3 — the picture is the figure

*Not yet drawn.*

## M4 — no script at all

*Not yet drawn.*

## M7 — drawn by Rust, on paper and in the browser

*Not yet drawn.*

## M2 — a custom element

*Not yet drawn.*

## M5 — a text diagram

*Not yet drawn.*

## Not carried: M1 and M6

*Not yet measured.*

## The scorecard

*Filled in when every method has been measured.*
```

  `books/hello-playbook/src/SUMMARY.md`: after `[Appendix: credits](appendix-credits.md)` add a line `[Appendix: figures](appendix-figures.md)`.

  `bower-testkit/src/fixtures.rs`: after the `src/appendix-credits.md` chapter entry add
  ```rust
            chapter(
                "src/appendix-figures.md",
                include_str!("../../books/hello-playbook/src/appendix-figures.md"),
            ),
  ```
  and in the doc comment above `hello_playbook()`, change "plus an appendix that credits the cover artwork and carries no directives at all — which is what makes it the fixture's one prose-only chapter." to "plus two appendices — one crediting the cover artwork, one holding the figures gallery (EPIC-18) — that carry no directives at all, the fixture's prose-only chapters."

- [ ] **Step 4: Run to verify pass**

Run: `cargo test --workspace`
Expected: PASS. If another test pins the chapter list, update it the same way and name it in the commit message.

- [ ] **Step 5: Prove nothing reached the plan**

Run: `make plan && git diff --exit-code books/hello-playbook/bower.lock && make build`
Expected: no lock diff; `make build` succeeds. Then `make slow` — expected green (the publish lane now renders the appendix to epub and PDF).

- [ ] **Step 6: Look at it.** `make book epub pdf`; open `books/hello-playbook/book/appendix-figures.html`, the epub, and the last page of the PDF. Expected: the appendix appears last in all three.

- [ ] **Step 7: Gate** — `make` green.

- [ ] **Step 8: Commit (user runs)**

```bash
git add books/hello-playbook/src/appendix-figures.md books/hello-playbook/src/SUMMARY.md bower-testkit/src/fixtures.rs bower/src/loader.rs bower/src/publish.rs bower/tests/publish.rs
git commit -m "hello-playbook: an empty figures appendix, listed after the credits (EPIC-18 phase 0)"
```

---

### Task 3: Fixtures, the paper probe, the scorecard, and build.sh

**Files:**
- Create: `.tool-versions`
- Create: `books/hello-playbook/figures/gate.json`, `books/hello-playbook/figures/ranges.json`, `books/hello-playbook/figures/build.sh`
- Create: `docs/spikes/figures/transcribe-ranges.mjs`, `docs/spikes/figures/check.sh`, `docs/spikes/figures/SCORECARD.md`

**Interfaces:**
- Produces: `gate.json` schema `{root:{id,detail}, nodes:[{id,detail,from}], states:[…]}` — a node is present at state `s` iff `states.indexOf(from) <= states.indexOf(s)`. `ranges.json` schema `{ranks, views:[{id,label}], cells:[{hand,combos,weights:{btn,bb}}]}`, 169 cells in row-major order (`i` = row, `j` = column over `ranks`). `build.sh <out-dir> [--wasm]`. `check.sh <file.svg> [<file.svg>…]` printing a survived/dropped table.

- [ ] **Step 1: Pin node.** `.tool-versions` (repo root): `nodejs 24.14.1`. Run `node --version` → `v24.14.1`.

- [ ] **Step 2: `books/hello-playbook/figures/gate.json`** — read off the three `GATE :=` blocks (`ch02-the-gate.md:17`, `ch03-lints-and-format.md:54-63`, `ch05-supply-chain.md:48-63`):

```json
{
  "root": { "id": "ayce", "detail": "make ayce — all your code, evaluated" },
  "nodes": [
    { "id": "build", "detail": "cargo build --workspace", "from": "ch02" },
    { "id": "fmt", "detail": "cargo fmt --all --check", "from": "ch03" },
    { "id": "lint", "detail": "cargo clippy --workspace --all-targets -- -D warnings", "from": "ch03" },
    { "id": "test", "detail": "cargo test --workspace", "from": "ch05" },
    { "id": "audit", "detail": "./bin/security-scan", "from": "ch05" }
  ],
  "states": ["ch02", "ch03", "ch05"]
}
```

- [ ] **Step 3: `docs/spikes/figures/transcribe-ranges.mjs`** — the DC template's weights are functions, not literals (`…dc.html:342-383`), so they are transcribed by running them verbatim once:

```js
// EPIC-18: transcribe the design tool's range weights into ranges.json, once.
// btnW and bbW are copied verbatim from
// docs/spikes/component_library/Poker Component Library.dc.html:342-383.
// Run: node docs/spikes/figures/transcribe-ranges.mjs > books/hello-playbook/figures/ranges.json
const R = 'AKQJT98765432';
const btnW = (i, j) => {
  if (i === j) return 1;
  if (i < j) { const hi = i, lo = j;
    if (hi === 0 || lo - hi === 1) return 1;
    if (hi === 1) return 1;
    if (hi === 2) return lo <= 10 ? 1 : 0.5;
    if (hi === 3) return lo <= 8 ? 1 : (lo === 9 ? 0.5 : 0);
    if (hi === 4) return lo <= 8 ? 1 : (lo === 9 ? 0.5 : 0);
    if (hi === 5) return lo <= 8 ? 1 : (lo === 9 ? 0.5 : 0);
    if (hi === 6) return lo <= 9 ? 1 : 0;
    if (hi === 7) return lo <= 10 ? 1 : 0;
    if (hi === 8) return lo <= 10 ? 1 : 0;
    if (hi === 9) return lo === 10 ? 1 : (lo === 11 ? 0.5 : 0);
    if (hi === 10) return lo === 11 ? 0.5 : 0;
    return 0; }
  const hi = j, lo = i;
  if (hi === 0) return lo <= 10 ? 1 : 0.5;
  if (hi === 1) return lo <= 6 ? 1 : (lo === 7 ? 0.5 : 0);
  if (hi === 2) return lo <= 5 ? 1 : (lo === 6 ? 0.5 : 0);
  if (hi === 3) return lo <= 5 ? 1 : 0;
  if (hi === 4) return lo === 5 ? 1 : 0;
  if (hi === 5) return lo === 6 ? 0.5 : 0;
  return 0;
};
const bbW = (i, j) => {
  if (i === j) return i >= 3 ? 1 : 0.5;
  if (i < j) { const hi = i, lo = j;
    if (hi === 0) return lo >= 5 ? 1 : 0.5;
    if (lo - hi <= 3 || hi <= 2) return 1;
    if (hi <= 6) return 1;
    return lo <= 11 ? 0.5 : 0; }
  const hi = j, lo = i;
  if (hi === 0) return lo <= 6 ? 1 : 0.5;
  if (hi === 1) return lo <= 6 ? 1 : (lo <= 8 ? 0.5 : 0);
  if (hi === 2) return lo <= 6 ? 1 : 0;
  if (hi === 3) return lo <= 5 ? 1 : 0;
  if (hi === 4) return lo === 5 ? 1 : 0;
  if (lo - hi === 1 && hi <= 7) return 0.5;
  return 0;
};
const handName = (i, j) => i === j ? R[i] + R[j] : (i < j ? R[i] + R[j] + 's' : R[j] + R[i] + 'o');
const combosOf = (i, j) => i === j ? 6 : (i < j ? 4 : 12);

const lines = [];
for (let i = 0; i < 13; i++) for (let j = 0; j < 13; j++) {
  lines.push(`    { "hand": "${handName(i, j)}", "combos": ${combosOf(i, j)}, "weights": { "btn": ${btnW(i, j)}, "bb": ${bbW(i, j)} } }`);
}
process.stdout.write(`{
  "ranks": "${R}",
  "views": [{ "id": "btn", "label": "BTN open" }, { "id": "bb", "label": "BB defend" }],
  "cells": [
${lines.join(',\n')}
  ]
}
`);
```

Run: `node docs/spikes/figures/transcribe-ranges.mjs > books/hello-playbook/figures/ranges.json && node -e 'const r=require("./books/hello-playbook/figures/ranges.json"); if (r.cells.length!==169) throw 1; console.log(r.cells[0], r.cells[1], r.cells[13])'`
Expected: `{ hand: 'AA', combos: 6, weights: { btn: 1, bb: 0.5 } }`, `AKs … combos: 4`, `AKo … combos: 12`.

- [ ] **Step 4: `docs/spikes/figures/check.sh`** (make it executable, `chmod +x`):

```bash
#!/usr/bin/env bash
# EPIC-18 paper probe: what of an SVG survives mdBook, a pandoc epub, and a
# pandoc→Typst PDF. The same probe for every method, so C6 compares pictures,
# not plumbing.
#
#   docs/spikes/figures/check.sh <file.svg> [<file.svg> …]
#
# Outputs land in target/figures-check/<name>/ (book/, book.epub, book.pdf).
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)

features=(
	'rx=|rounded corners'
	'text-anchor=|centred text'
	'font-family=|named font'
	'<title|native tooltip'
	'data-|data attributes'
	'<style|inline stylesheet'
	'var\(|CSS variables'
	'<foreignObject|HTML inside SVG'
	'opacity|transparency'
	'display: ?none|hidden layers'
	'class="[^"]*"[^>]*>|class-only styling'
)

probe() {
	local svg=$1 name dir
	name=$(basename "$svg" .svg)
	dir="$root/target/figures-check/$name"
	rm -rf "$dir"
	mkdir -p "$dir/src"
	cp "$svg" "$dir/src/fig.svg"
	printf '# Figure\n\n![%s](fig.svg)\n' "$name" >"$dir/src/ch.md"
	printf -- '- [Figure](ch.md)\n' >"$dir/src/SUMMARY.md"
	printf '[book]\ntitle = "probe"\nsrc = "src"\n' >"$dir/book.toml"

	local html=no epub=no pdf=no
	mdbook build "$dir" -d "$dir/book" >/dev/null 2>&1 && [ -f "$dir/book/fig.svg" ] && html=yes
	(cd "$dir/src" && pandoc ch.md -o ../book.epub 2>/dev/null) && unzip -l "$dir/book.epub" | grep -q '\.svg' && epub=yes
	(cd "$dir/src" && pandoc ch.md -t typst -o ../book.typ 2>/dev/null && typst compile ../book.typ ../book.pdf 2>"$dir/typst.err") && pdf=yes

	echo "$name — html: $html · epub: $epub · pdf: $pdf"
	echo "| feature | in source | paper |"
	echo "|---|---|---|"
	local entry pat what present paper
	for entry in "${features[@]}"; do
		pat=${entry%%|*}
		what=${entry#*|}
		if grep -qE "$pat" "$svg"; then present=yes; else present=no; fi
		paper=—
		if [ "$present" = yes ]; then
			case "$what" in
				'inline stylesheet'|'CSS variables'|'class-only styling') paper="ignored by Typst" ;;
				'HTML inside SVG') paper="dropped by Typst" ;;
				'native tooltip'|'data attributes') paper="inert" ;;
				*) paper="kept" ;;
			esac
		fi
		echo "| $what | $present | $paper |"
	done
	if [ -s "$dir/typst.err" ]; then
		echo
		echo "typst said:"
		sed 's/^/    /' "$dir/typst.err"
	fi
	echo
}

[ $# -gt 0 ] || { echo "usage: check.sh <file.svg> [<file.svg> …]" >&2; exit 2; }
for svg in "$@"; do probe "$svg"; done
```

The "paper" column is the expectation for each feature class; **open each `book.pdf` and look** before pasting a table into the appendix, and correct any row the picture contradicts (that correction is a finding — write it in the method's section).

Run: `docs/spikes/figures/check.sh books/hello-playbook/cover.svg`
Expected: `cover — html: yes · epub: yes · pdf: yes` and a table. Open `target/figures-check/cover/book.pdf` and confirm the cover drew.

- [ ] **Step 5: `docs/spikes/figures/SCORECARD.md`:**

```markdown
# EPIC-18 scorecard

Filled from each method's section of `books/hello-playbook/src/appendix-figures.md`
using the measurement protocol in `docs/superpowers/plans/2026-10-09-figures-gallery.md`.
Where F-gate and F-grid differ, the cell holds the worse and the appendix holds both.

| | C1 bytes | C2 network | C3 tools | C4 script off | C5 one source | C6 paper | C7 truth | C8 hover/step/chips | C9 theme | C10 keyboard | C11 sample book | C12 effort |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| M1 iframe (off-book) | | | | | | | | | | | | |
| M2 custom element | | | | | | | | | | | | |
| M3 SVG + upgrade | | | | | | | | | | | | |
| M4 no script | | | | | | | | | | | | |
| M5 Mermaid | | | | | | | | | | | | |
| M6 wasm + JS draws (off-book) | | | | | | | | | | | | |
| M7 Rust draws SVG | | | | | | | | | | | | |
```

- [ ] **Step 6: `books/hello-playbook/figures/build.sh`** (`chmod +x`). Later tasks append one block each, above the final `echo`:

```bash
#!/usr/bin/env bash
# Regenerate the sample book's figures (EPIC-18).
#
#   build.sh <out-dir> [--wasm]
#
# `make figures` runs it into src/figures with --wasm, and the result is
# committed — the way bower.lock is. `make figures-check` runs it into a
# scratch directory without --wasm and compares (compare.sh): wasm bytes move
# with the rustc version, so the committed wasm is checked by what it draws.
#
# One block per method. A missing tool stops the run and names itself.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
book=$(cd "$here/.." && pwd)
out=${1:?usage: build.sh <out-dir> [--wasm]}
wasm=${2:-}
mkdir -p "$out"
out=$(cd "$out" && pwd)

need() {
	command -v "$1" >/dev/null 2>&1 || {
		echo "build.sh: \`$1\` is not installed — $2" >&2
		exit 1
	}
}

# data — the fixtures M2 and M7 fetch at read time.
mkdir -p "$out/data"
cp "$here/gate.json" "$here/ranges.json" "$out/data/"

echo "build.sh: figures written to $out"
```

Run: `books/hello-playbook/figures/build.sh books/hello-playbook/src/figures && ls books/hello-playbook/src/figures/data`
Expected: `gate.json ranges.json`.

- [ ] **Step 7: Gate** — `make` green; `make book` still renders.

- [ ] **Step 8: Commit (user runs)**

```bash
git add .tool-versions books/hello-playbook/figures books/hello-playbook/src/figures docs/spikes/figures
git commit -m "figures: fixtures, the paper probe, the scorecard, build.sh (EPIC-18 phase 0)"
```

---

### Task 4: M3 — the authored SVGs, as static pictures

**Files:**
- Create: `books/hello-playbook/figures/m3/gate-ch02.svg`, `gate-ch03.svg`, `gate-ch05.svg`, `grid-btn.svg`, `grid-bb.svg`
- Create: `docs/spikes/figures/m3-grid-once.mjs`
- Modify: `books/hello-playbook/figures/build.sh`, `books/hello-playbook/src/appendix-figures.md`

**Interfaces:**
- Produces: the exact SVG format M7 (Task 7) must reproduce byte for byte. Gate layout: `n` present nodes; `w = max(130n+30, 300)`, `h = 190`, `row = 130n−30`, `start = (w−row)/2`, `mid = w/2`; root rect `x=mid−60 y=20 w=120 h=40`; child `k` rect `x=start+130k y=130 w=100 h=40`, centre `cx=start+130k+50`; edge `(mid,60)→(cx,130)`. Grid: cell `(i,j)` rect `x=30j y=30i w=28 h=28 rx=3`, text at `(30j+14, 30i+18)`, viewBox `0 0 388 388`. Colours: gate root `#2d3748`/text `#ffffff`, node `#edf2f7` stroke `#2d3748`/text `#1a202c`, edge `#718096`; grid `btn` w1 `#2f855a`, w0.5 `#9ae6b4`; `bb` w1 `#b7791f`, w0.5 `#f6e05e`; w0 `#edf2f7`; cell text `#ffffff` on w1 else `#1a202c`.

- [ ] **Step 1: Author the gate SVGs by hand.** Each file ends with a single newline after `</svg>`. Indentation is two spaces.

`books/hello-playbook/figures/m3/gate-ch02.svg`:

```xml
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 300 190" width="300" height="190" class="pk-figure" data-figure="gate" data-state="ch02" data-states="ch02 ch03 ch05" role="img" aria-label="The gate at ch02: ayce depends on build">
  <line class="edge" x1="150" y1="60" x2="150" y2="130" stroke="#718096" stroke-width="2"/>
  <g class="node root" data-node="ayce" data-detail="make ayce — all your code, evaluated">
    <rect x="90" y="20" width="120" height="40" rx="6" fill="#2d3748" stroke="#2d3748"/>
    <text x="150" y="45" text-anchor="middle" font-family="sans-serif" font-size="14" fill="#ffffff">ayce</text>
  </g>
  <g class="node" data-node="build" data-detail="cargo build --workspace">
    <rect x="100" y="130" width="100" height="40" rx="6" fill="#edf2f7" stroke="#2d3748"/>
    <text x="150" y="155" text-anchor="middle" font-family="sans-serif" font-size="14" fill="#1a202c">build</text>
  </g>
</svg>
```

`books/hello-playbook/figures/m3/gate-ch03.svg`:

```xml
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 420 190" width="420" height="190" class="pk-figure" data-figure="gate" data-state="ch03" data-states="ch02 ch03 ch05" role="img" aria-label="The gate at ch03: ayce depends on build, fmt, lint">
  <line class="edge" x1="210" y1="60" x2="80" y2="130" stroke="#718096" stroke-width="2"/>
  <line class="edge" x1="210" y1="60" x2="210" y2="130" stroke="#718096" stroke-width="2"/>
  <line class="edge" x1="210" y1="60" x2="340" y2="130" stroke="#718096" stroke-width="2"/>
  <g class="node root" data-node="ayce" data-detail="make ayce — all your code, evaluated">
    <rect x="150" y="20" width="120" height="40" rx="6" fill="#2d3748" stroke="#2d3748"/>
    <text x="210" y="45" text-anchor="middle" font-family="sans-serif" font-size="14" fill="#ffffff">ayce</text>
  </g>
  <g class="node" data-node="build" data-detail="cargo build --workspace">
    <rect x="30" y="130" width="100" height="40" rx="6" fill="#edf2f7" stroke="#2d3748"/>
    <text x="80" y="155" text-anchor="middle" font-family="sans-serif" font-size="14" fill="#1a202c">build</text>
  </g>
  <g class="node" data-node="fmt" data-detail="cargo fmt --all --check">
    <rect x="160" y="130" width="100" height="40" rx="6" fill="#edf2f7" stroke="#2d3748"/>
    <text x="210" y="155" text-anchor="middle" font-family="sans-serif" font-size="14" fill="#1a202c">fmt</text>
  </g>
  <g class="node" data-node="lint" data-detail="cargo clippy --workspace --all-targets -- -D warnings">
    <rect x="290" y="130" width="100" height="40" rx="6" fill="#edf2f7" stroke="#2d3748"/>
    <text x="340" y="155" text-anchor="middle" font-family="sans-serif" font-size="14" fill="#1a202c">lint</text>
  </g>
</svg>
```

`books/hello-playbook/figures/m3/gate-ch05.svg`:

```xml
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 680 190" width="680" height="190" class="pk-figure" data-figure="gate" data-state="ch05" data-states="ch02 ch03 ch05" role="img" aria-label="The gate at ch05: ayce depends on build, fmt, lint, test, audit">
  <line class="edge" x1="340" y1="60" x2="80" y2="130" stroke="#718096" stroke-width="2"/>
  <line class="edge" x1="340" y1="60" x2="210" y2="130" stroke="#718096" stroke-width="2"/>
  <line class="edge" x1="340" y1="60" x2="340" y2="130" stroke="#718096" stroke-width="2"/>
  <line class="edge" x1="340" y1="60" x2="470" y2="130" stroke="#718096" stroke-width="2"/>
  <line class="edge" x1="340" y1="60" x2="600" y2="130" stroke="#718096" stroke-width="2"/>
  <g class="node root" data-node="ayce" data-detail="make ayce — all your code, evaluated">
    <rect x="280" y="20" width="120" height="40" rx="6" fill="#2d3748" stroke="#2d3748"/>
    <text x="340" y="45" text-anchor="middle" font-family="sans-serif" font-size="14" fill="#ffffff">ayce</text>
  </g>
  <g class="node" data-node="build" data-detail="cargo build --workspace">
    <rect x="30" y="130" width="100" height="40" rx="6" fill="#edf2f7" stroke="#2d3748"/>
    <text x="80" y="155" text-anchor="middle" font-family="sans-serif" font-size="14" fill="#1a202c">build</text>
  </g>
  <g class="node" data-node="fmt" data-detail="cargo fmt --all --check">
    <rect x="160" y="130" width="100" height="40" rx="6" fill="#edf2f7" stroke="#2d3748"/>
    <text x="210" y="155" text-anchor="middle" font-family="sans-serif" font-size="14" fill="#1a202c">fmt</text>
  </g>
  <g class="node" data-node="lint" data-detail="cargo clippy --workspace --all-targets -- -D warnings">
    <rect x="290" y="130" width="100" height="40" rx="6" fill="#edf2f7" stroke="#2d3748"/>
    <text x="340" y="155" text-anchor="middle" font-family="sans-serif" font-size="14" fill="#1a202c">lint</text>
  </g>
  <g class="node" data-node="test" data-detail="cargo test --workspace">
    <rect x="420" y="130" width="100" height="40" rx="6" fill="#edf2f7" stroke="#2d3748"/>
    <text x="470" y="155" text-anchor="middle" font-family="sans-serif" font-size="14" fill="#1a202c">test</text>
  </g>
  <g class="node" data-node="audit" data-detail="./bin/security-scan">
    <rect x="550" y="130" width="100" height="40" rx="6" fill="#edf2f7" stroke="#2d3748"/>
    <text x="600" y="155" text-anchor="middle" font-family="sans-serif" font-size="14" fill="#1a202c">audit</text>
  </g>
</svg>
```

- [ ] **Step 2: Draw the grids once, by script, and own the output.** 169 cells by hand is not authoring, it is typing; the script is provenance, the SVGs are the source from now on. `docs/spikes/figures/m3-grid-once.mjs`:

```js
// EPIC-18 M3: draw the two grid SVGs once. After this they are authored
// source, edited by hand if at all; this script is kept as provenance only.
// Run: node docs/spikes/figures/m3-grid-once.mjs
import { readFileSync, writeFileSync } from "node:fs";
const dir = "books/hello-playbook/figures";
const ranges = JSON.parse(readFileSync(`${dir}/ranges.json`, "utf8"));
const FILL = { btn: { 1: "#2f855a", 0.5: "#9ae6b4" }, bb: { 1: "#b7791f", 0.5: "#f6e05e" } };
const weight = (w) => (w >= 1 ? "1" : w > 0 ? "0.5" : "0");
for (const view of ranges.views) {
  const states = ranges.views.map((v) => v.id).join(" ");
  let s = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 388 388" width="388" height="388" class="pk-figure" data-figure="grid" data-state="${view.id}" data-states="${states}" role="img" aria-label="Hand range grid, ${view.label}">\n`;
  ranges.cells.forEach((c, k) => {
    const i = Math.floor(k / 13), j = k % 13, x = 30 * j, y = 30 * i;
    const w = weight(c.weights[view.id]);
    const fill = w === "0" ? "#edf2f7" : FILL[view.id][w];
    const ink = w === "1" ? "#ffffff" : "#1a202c";
    s += `  <g class="cell" data-hand="${c.hand}" data-combos="${c.combos}" data-weight="${w}">\n`;
    s += `    <rect x="${x}" y="${y}" width="28" height="28" rx="3" fill="${fill}"/>\n`;
    s += `    <text x="${x + 14}" y="${y + 18}" text-anchor="middle" font-family="sans-serif" font-size="9" fill="${ink}">${c.hand}</text>\n`;
    s += `  </g>\n`;
  });
  s += `</svg>\n`;
  writeFileSync(`${dir}/m3/grid-${view.id}.svg`, s);
}
```

Run: `node docs/spikes/figures/m3-grid-once.mjs && grep -c 'class="cell"' books/hello-playbook/figures/m3/grid-btn.svg`
Expected: `169`.

- [ ] **Step 3: Validate every SVG parses and obeys the contract.**

Run: `for f in books/hello-playbook/figures/m3/*.svg; do xmllint --noout "$f" && ! grep -qE ' id=|opacity|display:|foreignObject' "$f" && echo "ok $f"; done`
Expected: five `ok` lines.

- [ ] **Step 4: Append the M3 block to `build.sh`** (above the final `echo`):

```bash
# M3 — the authored SVGs are the figure; copy them as they are.
mkdir -p "$out/m3"
cp "$here"/m3/*.svg "$out/m3/"
```

Run: `books/hello-playbook/figures/build.sh books/hello-playbook/src/figures`

- [ ] **Step 5: Fill the M3 section** of `appendix-figures.md` (replace `*Not yet drawn.*` under `## M3`):

```markdown
The figure is an SVG file, drawn once and kept in the book. On the web page a
small script swaps the picture for the same SVG inline and makes it respond;
everywhere else, the picture is all there is.

![The gate at chapter 2: ayce depends on build](figures/m3/gate-ch02.svg)

![The gate at chapter 3: ayce depends on build, fmt, lint](figures/m3/gate-ch03.svg)

![The gate at chapter 5: ayce depends on build, fmt, lint, test, audit](figures/m3/gate-ch05.svg)

![Hand range grid, BTN open](figures/m3/grid-btn.svg)

![Hand range grid, BB defend](figures/m3/grid-bb.svg)
```

Run `make book epub pdf` and look at all three, **including the HTML on the default `ayu` theme** (Review Focus 3): the figures must read as light cards on the dark page. Run `docs/spikes/figures/check.sh books/hello-playbook/figures/m3/*.svg` and keep its output for Task 5's scorecard row.

- [ ] **Step 6: Gate and commit (user runs)** — `make` green, then:

```bash
git add books/hello-playbook/figures books/hello-playbook/src docs/spikes/figures/m3-grid-once.mjs
git commit -m "figures: M3's authored SVGs in the appendix, static (EPIC-18 phase 2)"
```

---

### Task 5: M3 — the upgrade script and theme

**Files:**
- Create: `books/hello-playbook/theme/figures.js`, `books/hello-playbook/theme/figures.css`
- Modify: `books/hello-playbook/book.toml:17`, `books/hello-playbook/src/appendix-figures.md`

**Interfaces:**
- Consumes: the SVG contract; `path_to_root` (a global mdBook defines on every page).
- Produces: `theme/figures.js` upgrades every `img[src*="figures/m3/"]` and `img[src*="figures/m7/"]` into `<div class="pk-figure-box">` holding `.pk-chips`, the inline `svg.pk-figure`, and `p.pk-detail`. Task 8 adds the M7 branch inside the same file through the function `m7Draw(figure, state, hover)`; in this task `m7Draw` is defined but only reached for M7 images, which do not exist yet.

- [ ] **Step 1: `books/hello-playbook/theme/figures.js`:**

```js
// Figures (EPIC-18): turn a figure's <img> into inline, interactive SVG.
//
// The image is the figure. This script only adds to it, and gives up
// silently — script off, fetch refused, file:// — leaving the picture that
// paper gets anyway. Every box is wired on its own, so print.html, which holds
// every chapter at once, works the same as a single page.
(function () {
  "use strict";
  const root = typeof path_to_root === "string" ? path_to_root : "";
  const SELECTOR = 'img[src*="figures/m3/"], img[src*="figures/m7/"]';
  const TARGET = "[data-node], [data-hand]";

  function parse(text, where) {
    const svg = new DOMParser().parseFromString(text, "image/svg+xml").documentElement;
    if (!svg || svg.nodeName !== "svg") throw new Error(where + ": not an SVG");
    return document.importNode(svg, true);
  }

  async function fetchSvg(url) {
    const res = await fetch(url);
    if (!res.ok) throw new Error(url + ": HTTP " + res.status);
    return parse(await res.text(), url);
  }

  // M7 redraws with the Rust function that wrote the static file (Task 8).
  let m7 = null;
  async function m7Draw(figure, state, hover) {
    if (!m7) {
      m7 = (async () => {
        const mod = await import(root + "figures/m7/pk_figures.js");
        await mod.default({ module_or_path: root + "figures/m7/pk_figures_bg.wasm" });
        const [gate, ranges] = await Promise.all([
          fetch(root + "figures/data/gate.json").then((r) => r.text()),
          fetch(root + "figures/data/ranges.json").then((r) => r.text()),
        ]);
        return { mod, gate, ranges };
      })();
    }
    const { mod, gate, ranges } = await m7;
    const text = figure === "gate"
      ? mod.gate_svg(gate, state)
      : mod.range_grid_svg(ranges, state, hover || undefined);
    if (!text) throw new Error("m7: the drawing came back empty");
    return parse(text, "m7");
  }

  function describe(g) {
    if (g.dataset.node) return g.dataset.node + " — " + g.dataset.detail;
    return g.dataset.hand + " · " + g.dataset.combos + " combos · weight " + g.dataset.weight;
  }

  function current(box) {
    return box.querySelector("svg.pk-figure");
  }

  function install(box, svg) {
    const old = current(box);
    if (old) old.replaceWith(svg); else box.insertBefore(svg, box.querySelector(".pk-detail"));
    svg.querySelectorAll(TARGET).forEach((g) => g.setAttribute("tabindex", "0"));
  }

  function wire(box, method) {
    const detail = box.querySelector(".pk-detail");
    const show = async (ev) => {
      const g = ev.target.closest(TARGET);
      if (!g || !box.contains(g)) return;
      detail.textContent = describe(g);
      if (method !== "m7" || !g.dataset.hand || box.dataset.hover === g.dataset.hand) return;
      box.dataset.hover = g.dataset.hand;
      const hadFocus = document.activeElement === g;
      try {
        const svg = current(box);
        install(box, await m7Draw(svg.dataset.figure, svg.dataset.state, g.dataset.hand));
        if (hadFocus) {
          const again = current(box).querySelector('[data-hand="' + g.dataset.hand + '"]');
          if (again) again.focus();
        }
      } catch (e) {
        console.warn("figures:", e.message);
      }
    };
    // Listen on the box, not the svg: the svg is replaced on every chip.
    box.addEventListener("mouseover", show);
    box.addEventListener("focusin", show);
  }

  function chips(box, method, src) {
    const svg = current(box);
    const states = (svg.dataset.states || "").split(/\s+/).filter(Boolean);
    if (states.length < 2) return;
    const bar = document.createElement("div");
    bar.className = "pk-chips";
    for (const s of states) {
      const b = document.createElement("button");
      b.type = "button";
      b.textContent = s;
      b.dataset.state = s;
      b.setAttribute("aria-pressed", String(s === svg.dataset.state));
      b.addEventListener("click", async () => {
        try {
          const now = current(box);
          const next = method === "m7"
            ? await m7Draw(now.dataset.figure, s, null)
            : await fetchSvg(src.replace(/-[a-z0-9]+\.svg(?=$|[?#])/, "-" + s + ".svg"));
          box.dataset.hover = "";
          install(box, next);
          bar.querySelectorAll("button").forEach((x) =>
            x.setAttribute("aria-pressed", String(x.dataset.state === s)));
        } catch (e) {
          console.warn("figures:", e.message);
        }
      });
      bar.appendChild(b);
    }
    box.prepend(bar);
  }

  async function upgrade(img) {
    const method = img.getAttribute("src").includes("figures/m7/") ? "m7" : "m3";
    let svg;
    try {
      svg = await fetchSvg(img.src);
    } catch (e) {
      console.warn("figures: keeping the picture —", e.message);
      return;
    }
    const box = document.createElement("div");
    box.className = "pk-figure-box";
    const detail = document.createElement("p");
    detail.className = "pk-detail";
    detail.setAttribute("aria-live", "polite");
    box.appendChild(detail);
    install(box, svg);
    img.replaceWith(box);
    wire(box, method);
    chips(box, method, img.src);
  }

  document.querySelectorAll(SELECTOR).forEach(upgrade);
})();
```

- [ ] **Step 2: `books/hello-playbook/theme/figures.css`:**

```css
/* Figures (EPIC-18). An inlined figure follows mdBook's theme through these
   rules, which beat the SVG's presentation attributes. A figure left as an
   <img> keeps its own light colours, and paper never reads this file. */
.pk-figure-box { margin: 1em 0; }
.pk-figure-box svg.pk-figure { max-width: 100%; height: auto; }
.pk-figure-box .node rect { fill: var(--quote-bg); stroke: var(--fg); }
.pk-figure-box .node text { fill: var(--fg); }
.pk-figure-box .root rect { fill: var(--fg); stroke: var(--fg); }
.pk-figure-box .root text { fill: var(--bg); }
.pk-figure-box .edge { stroke: var(--sidebar-fg); }
.pk-figure-box [data-node]:hover rect,
.pk-figure-box [data-node]:focus rect { stroke: var(--links); stroke-width: 3; }
.pk-figure-box [data-hand]:hover rect,
.pk-figure-box [data-hand]:focus rect { stroke: var(--links); stroke-width: 2; }
.pk-figure-box [tabindex]:focus { outline: none; }
.pk-detail { min-height: 1.5em; margin: 0.25em 0 0; font-family: var(--mono-font, monospace); font-size: 0.9em; }
.pk-chips { display: flex; gap: 6px; margin-bottom: 6px; }
.pk-chips button {
  font: inherit; font-size: 0.85em; padding: 2px 10px; border-radius: 999px;
  border: 1px solid var(--fg); background: var(--bg); color: var(--fg); cursor: pointer;
}
.pk-chips button[aria-pressed="true"] { background: var(--links); border-color: var(--links); color: var(--bg); }
.pk-paper { display: none; }
```

- [ ] **Step 3: Load them.** `books/hello-playbook/book.toml`, `[output.html]`:

```toml
additional-css = ["theme/step-meta.css", "theme/figures.css"]
additional-js = ["theme/figures.js"]
```

- [ ] **Step 4: Trim the M3 section** to one image per figure, since chips now step the states. Replace the five images with:

```markdown
![The gate at chapter 2: ayce depends on build](figures/m3/gate-ch02.svg)

![Hand range grid, BTN open](figures/m3/grid-btn.svg)
```

…and add, after them, one sentence: "On paper this section shows chapter 2 and the button's range; the other states are one chip away on the web page, and listed in full under M7."

Then add to M7's section later (Task 8) all states, so paper still carries every state somewhere.

- [ ] **Step 5: Build and exercise.** `make book`; serve with `python3 -m http.server -d books/hello-playbook/book 8000`; open `http://localhost:8000/appendix-figures.html`. Expected: chips `ch02 ch03 ch05` above the gate, hovering `lint` (after `ch03`) shows `lint — cargo clippy …`; grid chips `btn bb`, hovering a cell shows `AKs · 4 combos · weight 1`. Console: no errors.

- [ ] **Step 6: Review Focus 1 — fallback.** Open `books/hello-playbook/book/appendix-figures.html` via `file://` (Chrome refuses `fetch` there). Expected: both images still showing, one `figures: keeping the picture —` warning per image, no blank boxes. Then on localhost, devtools → Network → block request URL pattern `*figures/m3/*`, reload. Expected: same.

- [ ] **Step 7: Review Focus 2 — print.html.** Open `http://localhost:8000/print.html`, scroll to the appendix. Expected: figures upgraded; pressing a chip on the gate changes only that gate. `grep -c ' id=' books/hello-playbook/figures/m3/*.svg` → all `0`.

- [ ] **Step 8: Review Focus 4 — keyboard.** Tab from the M3 heading. Expected: the chips are reachable and pressable with Space/Enter; every node and cell takes focus with a visible stroke, and `.pk-detail` updates on focus.

- [ ] **Step 9: Measure** C1–C12 per the protocol; write M3's scorecard row and `check.sh` table (from Task 4 Step 5) at the end of the M3 section as:

```markdown
| C1 | C2 | C3 | C4 | C5 | C6 | C7 | C8 | C9 | C10 | C11 | C12 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| <measured> | … |
```

and copy the row into `docs/spikes/figures/SCORECARD.md`.

- [ ] **Step 10: Gate and commit (user runs)** — `make` green; `make slow` green.

```bash
git add books/hello-playbook/theme books/hello-playbook/book.toml books/hello-playbook/src/appendix-figures.md docs/spikes/figures/SCORECARD.md
git commit -m "figures: M3 upgrade script, theme-following styles, measured (EPIC-18 phase 2)"
```

---

### Task 6: M4 — no script

**Files:**
- Create: `books/hello-playbook/figures/make-m4.mjs`
- Modify: `books/hello-playbook/figures/build.sh`, `books/hello-playbook/src/appendix-figures.md`

**Interfaces:**
- Consumes: `figures/m3/*.svg` in Task 4's exact format.
- Produces: `src/figures/m4/*.svg` — M3's files plus a `<title>` first in every `<g data-node>` / `<g data-hand>` and one inline `<style>` after the root tag.

- [ ] **Step 1: `books/hello-playbook/figures/make-m4.mjs`:**

```js
// EPIC-18 M4: M3's SVGs plus native tooltips and a :hover rule — no script.
// Run by build.sh: node make-m4.mjs <m3-dir> <out-dir>
import { mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const [from, to] = process.argv.slice(2);
if (!from || !to) { console.error("usage: make-m4.mjs <m3-dir> <out-dir>"); process.exit(2); }
mkdirSync(to, { recursive: true });

const STYLE = '  <style>.node:hover rect,.cell:hover rect{stroke:#3182ce;stroke-width:3}</style>\n';
const unesc = (s) => s.replaceAll("&quot;", '"').replaceAll("&lt;", "<").replaceAll("&gt;", ">").replaceAll("&amp;", "&");
const esc = (s) => s.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;");

for (const name of readdirSync(from).filter((f) => f.endsWith(".svg")).sort()) {
  let svg = readFileSync(join(from, name), "utf8");
  svg = svg.replace(/^(<svg[^>]*>\n)/, `$1${STYLE}`);
  svg = svg.replace(/(<g class="node[^"]*" data-node="([^"]*)" data-detail="([^"]*)">\n)/g,
    (_, open, node, detail) => `${open}    <title>${esc(node)} — ${esc(unesc(detail))}</title>\n`);
  svg = svg.replace(/(<g class="cell" data-hand="([^"]*)" data-combos="([^"]*)" data-weight="([^"]*)">\n)/g,
    (_, open, hand, combos, weight) => `${open}    <title>${hand} · ${combos} combos · weight ${weight}</title>\n`);
  writeFileSync(join(to, name), svg);
}
```

- [ ] **Step 2: Append to `build.sh`:**

```bash
# M4 — M3 plus <title> and an inline :hover style; no script.
need node "asdf install nodejs (see .tool-versions)"
node "$here/make-m4.mjs" "$here/m3" "$out/m4"
```

Run it into `src/figures`, then `grep -c '<title>' books/hello-playbook/src/figures/m4/grid-btn.svg` → `169`, `grep -c '<title>' …/m4/gate-ch05.svg` → `6`.

- [ ] **Step 3: Try the embed.** Fill the M4 section:

```markdown
The same SVG, with a tooltip on every box and a hover rule inside the file,
and no script at all. Hover only: there is no stepping between states.

<object class="pk-object" type="image/svg+xml" data="figures/m4/gate-ch05.svg" aria-label="The gate at chapter 5"></object>
<div class="pk-paper">

![The gate at chapter 5: ayce depends on build, fmt, lint, test, audit](figures/m4/gate-ch05.svg)

</div>

<object class="pk-object" type="image/svg+xml" data="figures/m4/grid-bb.svg" aria-label="Hand range grid, BB defend"></object>
<div class="pk-paper">

![Hand range grid, BB defend](figures/m4/grid-bb.svg)

</div>
```

- [ ] **Step 4: Record what each target shows — Review Focus 5.** `make book epub pdf`. For each target, count M4 figures:
  - HTML: expected one `<object>` each, `.pk-paper` hidden; tooltip on hover.
  - PDF: expected the image each (the `<object>` dropped, the `<div>`'s markdown kept).
  - epub: open in Apple Books / Calibre; count. If it shows a figure twice or not at all, that is the per-target-embed finding.

  **If all three show each figure exactly once:** keep the embed; C4 "full figure", C6 per `check.sh`.
  **Otherwise:** replace each `<object>`+`<div>` pair with the plain image link only; write in the section "The `<object>` embed showed ⟨what⟩ in ⟨target⟩, so this section uses a plain image, and its hover is lost: an SVG inside `<img>` runs no styles' `:hover` and shows no `<title>`. A per-target embed in bower would fix it — recorded for the Figures EPIC." and set C8 to "no · no · no".

- [ ] **Step 5: Measure** C1–C12; `check.sh books/hello-playbook/src/figures/m4/*.svg`; write the row and table; copy to `SCORECARD.md`.

- [ ] **Step 6: Gate and commit (user runs)** — `make` green.

```bash
git add books/hello-playbook/figures books/hello-playbook/src docs/spikes/figures/SCORECARD.md
git commit -m "figures: M4, the script-free SVG, and what each target did with its embed (EPIC-18 phase 3)"
```

---

### Task 7: M7 — the drawing crate, native

**Files:**
- Modify: `Cargo.toml` (root, `[workspace]`)
- Create: `books/hello-playbook/figures/m7-rust-svg/Cargo.toml`, `src/lib.rs`, `src/main.rs`
- Modify: `books/hello-playbook/figures/build.sh`

**Interfaces:**
- Consumes: `gate.json`, `ranges.json` schemas (Task 3); M3's exact SVG format (Task 4).
- Produces: `pk_figures::{Gate, GateNode, Ranges, View, Cell}`, `pub fn gate(gate: &Gate, chapter: &str) -> String`, `pub fn range_grid(ranges: &Ranges, view: &str, hover: Option<&str>) -> String`; binary `pk-figures <data-dir> <out-dir>` writing `gate-<state>.svg` and `grid-<view>.svg`.

- [ ] **Step 1: Exclude the crate.** Root `Cargo.toml`, in `[workspace]` after `members`: `exclude = ["books/hello-playbook/figures/m7-rust-svg"]`.

- [ ] **Step 2: `books/hello-playbook/figures/m7-rust-svg/Cargo.toml`:**

```toml
[package]
name = "pk-figures"
version = "0.1.0"
edition = "2024"
rust-version = "1.98.1"
license = "MIT OR Apache-2.0"
publish = false
description = "EPIC-18 M7: the sample book's figures, drawn by Rust for paper and for the browser"

[lib]
crate-type = ["cdylib", "rlib"]

[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"

[target.'cfg(target_arch = "wasm32")'.dependencies]
wasm-bindgen = "0.2"

[profile.release]
opt-level = "z"
lto = true
codegen-units = 1
```

- [ ] **Step 3: Write the failing tests** — `src/lib.rs` starts as only the test module plus the type and function signatures returning `String::new()`:

```rust
//! EPIC-18 M7: the sample book's two figures, drawn as SVG text.
//!
//! One function per figure. The native `main` calls them to write the static
//! files paper reads; the wasm build calls the same functions in the browser,
//! so the picture on screen and the picture on paper cannot drift.

use std::collections::BTreeMap;

use serde::Deserialize;

/// `gate.json`: the gate and what it depends on, chapter by chapter.
#[derive(Debug, Deserialize)]
pub struct Gate {
    pub root: GateNode,
    pub nodes: Vec<GateNode>,
    pub states: Vec<String>,
}

/// One box in the gate. `from` is the first chapter it appears in.
#[derive(Debug, Deserialize)]
pub struct GateNode {
    pub id: String,
    pub detail: String,
    #[serde(default)]
    pub from: Option<String>,
}

/// `ranges.json`: 169 starting hands and a weight per view.
#[derive(Debug, Deserialize)]
pub struct Ranges {
    pub ranks: String,
    pub views: Vec<View>,
    pub cells: Vec<Cell>,
}

/// One chip: `btn` / "BTN open".
#[derive(Debug, Deserialize)]
pub struct View {
    pub id: String,
    pub label: String,
}

/// One cell, in row-major order over `ranks`.
#[derive(Debug, Deserialize)]
pub struct Cell {
    pub hand: String,
    pub combos: u32,
    pub weights: BTreeMap<String, f64>,
}

#[must_use]
pub fn gate(_gate: &Gate, _chapter: &str) -> String {
    String::new()
}

#[must_use]
pub fn range_grid(_ranges: &Ranges, _view: &str, _hover: Option<&str>) -> String {
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture_gate() -> Gate {
        serde_json::from_str(include_str!("../../gate.json")).unwrap()
    }

    fn fixture_ranges() -> Ranges {
        serde_json::from_str(include_str!("../../ranges.json")).unwrap()
    }

    #[test]
    fn gate__reproduces_the_authored_m3_svgs() {
        // M3 was drawn by hand; M7 draws it from data. Same bytes, so the
        // scorecard compares methods, not pictures.
        let g = fixture_gate();
        assert_eq!(gate(&g, "ch02"), include_str!("../../m3/gate-ch02.svg"));
        assert_eq!(gate(&g, "ch03"), include_str!("../../m3/gate-ch03.svg"));
        assert_eq!(gate(&g, "ch05"), include_str!("../../m3/gate-ch05.svg"));
    }

    #[test]
    fn range_grid__reproduces_the_m3_grids() {
        let r = fixture_ranges();
        assert_eq!(range_grid(&r, "btn", None), include_str!("../../m3/grid-btn.svg"));
        assert_eq!(range_grid(&r, "bb", None), include_str!("../../m3/grid-bb.svg"));
    }

    #[test]
    fn range_grid__hover_outlines_one_cell_only() {
        let r = fixture_ranges();
        let svg = range_grid(&r, "btn", Some("AKs"));
        assert_eq!(svg.matches("stroke=\"#1a202c\"").count(), 1);
        assert!(svg.contains("data-hand=\"AKs\""));
    }

    #[test]
    fn gate__an_unknown_chapter_draws_the_root_alone() {
        let svg = gate(&fixture_gate(), "ch99");
        assert!(svg.contains("data-node=\"ayce\""));
        assert!(!svg.contains("data-node=\"build\""));
    }

    #[test]
    fn detail_text_is_escaped() {
        let g: Gate = serde_json::from_str(
            r#"{"root":{"id":"a","detail":"x < y & \"z\""},"nodes":[],"states":["s"]}"#,
        )
        .unwrap();
        assert!(gate(&g, "s").contains("x &lt; y &amp; &quot;z&quot;"));
    }
}
```

- [ ] **Step 4: Run to verify failure**

Run: `cargo test --manifest-path books/hello-playbook/figures/m7-rust-svg/Cargo.toml`
Expected: 5 FAIL (empty strings).

- [ ] **Step 5: Implement.** Replace the two stub functions with:

```rust
const W_GAP: i32 = 130;

impl Gate {
    /// The nodes present at `chapter`: each from its `from` chapter onward.
    /// An unknown chapter has none — the root stands alone.
    #[must_use]
    pub fn at(&self, chapter: &str) -> Vec<&GateNode> {
        let index = |s: &str| self.states.iter().position(|x| x == s);
        let Some(now) = index(chapter) else {
            return Vec::new();
        };
        self.nodes
            .iter()
            .filter(|n| n.from.as_deref().and_then(index).is_some_and(|i| i <= now))
            .collect()
    }
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// The fixture holds only 0, 0.5 and 1. Written as fixed strings so native
/// and wasm builds cannot format a float two ways.
fn weight(w: f64) -> &'static str {
    if w >= 1.0 {
        "1"
    } else if w > 0.0 {
        "0.5"
    } else {
        "0"
    }
}

fn node(out: &mut String, class: &str, n: &GateNode, x: i32, y: i32, width: i32, fill: &str, ink: &str) {
    let cx = x + width / 2;
    out.push_str(&format!(
        "  <g class=\"{class}\" data-node=\"{id}\" data-detail=\"{detail}\">\n    <rect x=\"{x}\" y=\"{y}\" width=\"{width}\" height=\"40\" rx=\"6\" fill=\"{fill}\" stroke=\"#2d3748\"/>\n    <text x=\"{cx}\" y=\"{ty}\" text-anchor=\"middle\" font-family=\"sans-serif\" font-size=\"14\" fill=\"{ink}\">{id}</text>\n  </g>\n",
        id = esc(&n.id),
        detail = esc(&n.detail),
        ty = y + 25,
    ));
}

/// The gate at `chapter`, as M3 draws it by hand.
#[must_use]
pub fn gate(gate: &Gate, chapter: &str) -> String {
    let nodes = gate.at(chapter);
    let n = i32::try_from(nodes.len()).unwrap_or(0);
    let w = (n * W_GAP + 30).max(300);
    let row = n * W_GAP - 30;
    let start = (w - row) / 2;
    let mid = w / 2;
    let deps: Vec<&str> = nodes.iter().map(|n| n.id.as_str()).collect();
    let mut s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} 190\" width=\"{w}\" height=\"190\" class=\"pk-figure\" data-figure=\"gate\" data-state=\"{st}\" data-states=\"{states}\" role=\"img\" aria-label=\"The gate at {st}: {root} depends on {deps}\">\n",
        st = esc(chapter),
        states = esc(&gate.states.join(" ")),
        root = esc(&gate.root.id),
        deps = esc(&deps.join(", ")),
    );
    for k in 0..n {
        let cx = start + k * W_GAP + 50;
        s.push_str(&format!(
            "  <line class=\"edge\" x1=\"{mid}\" y1=\"60\" x2=\"{cx}\" y2=\"130\" stroke=\"#718096\" stroke-width=\"2\"/>\n"
        ));
    }
    node(&mut s, "node root", &gate.root, mid - 60, 20, 120, "#2d3748", "#ffffff");
    for (k, child) in (0..).zip(&nodes) {
        node(&mut s, "node", child, start + k * W_GAP, 130, 100, "#edf2f7", "#1a202c");
    }
    s.push_str("</svg>\n");
    s
}

/// The 13×13 grid at `view`, with `hover` outlined when given.
#[must_use]
pub fn range_grid(ranges: &Ranges, view: &str, hover: Option<&str>) -> String {
    let (full, half) = if view == "bb" { ("#b7791f", "#f6e05e") } else { ("#2f855a", "#9ae6b4") };
    let label = ranges.views.iter().find(|v| v.id == view).map_or(view, |v| v.label.as_str());
    let states: Vec<&str> = ranges.views.iter().map(|v| v.id.as_str()).collect();
    let mut s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 388 388\" width=\"388\" height=\"388\" class=\"pk-figure\" data-figure=\"grid\" data-state=\"{v}\" data-states=\"{st}\" role=\"img\" aria-label=\"Hand range grid, {l}\">\n",
        v = esc(view),
        st = esc(&states.join(" ")),
        l = esc(label),
    );
    for (k, c) in (0_i32..).zip(&ranges.cells) {
        let (x, y) = (30 * (k % 13), 30 * (k / 13));
        let w = weight(c.weights.get(view).copied().unwrap_or(0.0));
        let fill = match w {
            "1" => full,
            "0.5" => half,
            _ => "#edf2f7",
        };
        let ink = if w == "1" { "#ffffff" } else { "#1a202c" };
        let outline = if hover == Some(c.hand.as_str()) { " stroke=\"#1a202c\" stroke-width=\"2\"" } else { "" };
        s.push_str(&format!(
            "  <g class=\"cell\" data-hand=\"{h}\" data-combos=\"{n}\" data-weight=\"{w}\">\n    <rect x=\"{x}\" y=\"{y}\" width=\"28\" height=\"28\" rx=\"3\" fill=\"{fill}\"{outline}/>\n    <text x=\"{tx}\" y=\"{ty}\" text-anchor=\"middle\" font-family=\"sans-serif\" font-size=\"9\" fill=\"{ink}\">{h}</text>\n  </g>\n",
            h = esc(&c.hand),
            n = c.combos,
            tx = x + 14,
            ty = y + 18,
        ));
    }
    s.push_str("</svg>\n");
    s
}
```

If clippy flags `too_many_arguments` on `node`, add `#[allow(clippy::too_many_arguments)]` with a one-line reason ("a drawing helper; a struct for eight coordinates is ceremony").

- [ ] **Step 6: Run to verify pass**

Run: `cargo test --manifest-path books/hello-playbook/figures/m7-rust-svg/Cargo.toml`
Expected: 5 PASS. If `reproduces_the_authored_m3_svgs` fails, diff the two strings and fix **the Rust**, never the authored SVG — unless the authored SVG breaks the contract.

- [ ] **Step 7: `src/main.rs`:**

```rust
//! Write every state of both figures: `pk-figures <data-dir> <out-dir>`.

use std::error::Error;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

use pk_figures::{Gate, Ranges, gate, range_grid};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [data, out] = args.as_slice() else {
        eprintln!("usage: pk-figures <data-dir> <out-dir>");
        return ExitCode::FAILURE;
    };
    match run(Path::new(data), Path::new(out)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("pk-figures: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(data: &Path, out: &Path) -> Result<(), Box<dyn Error>> {
    let g: Gate = serde_json::from_str(&fs::read_to_string(data.join("gate.json"))?)?;
    let r: Ranges = serde_json::from_str(&fs::read_to_string(data.join("ranges.json"))?)?;
    fs::create_dir_all(out)?;
    for s in &g.states {
        fs::write(out.join(format!("gate-{s}.svg")), gate(&g, s))?;
    }
    for v in &r.views {
        fs::write(out.join(format!("grid-{}.svg", v.id)), range_grid(&r, &v.id, None))?;
    }
    Ok(())
}
```

- [ ] **Step 8: Append to `build.sh`:**

```bash
# M7 — Rust draws every state from the fixtures.
cargo run -q --release --manifest-path "$here/m7-rust-svg/Cargo.toml" -- "$here" "$out/m7"
```

Run into `src/figures`; `diff -r books/hello-playbook/figures/m3 books/hello-playbook/src/figures/m7` → no output (same bytes).

- [ ] **Step 9: Lint the crate** — `cargo clippy --manifest-path books/hello-playbook/figures/m7-rust-svg/Cargo.toml --all-targets -- -D warnings` and `cargo fmt --manifest-path … --check` clean. `make` green (the workspace must not see the crate).

- [ ] **Step 10: Commit (user runs)**

```bash
git add Cargo.toml books/hello-playbook/figures/m7-rust-svg books/hello-playbook/figures/build.sh books/hello-playbook/src/figures/m7
git commit -m "figures: M7's drawing crate reproduces M3 from data (EPIC-18 phase 4)"
```

---

### Task 8: M7 — wasm in the browser, checked by what it draws

**Files:**
- Modify: `books/hello-playbook/figures/m7-rust-svg/src/lib.rs`
- Create: `books/hello-playbook/figures/check-m7.mjs`
- Modify: `books/hello-playbook/figures/build.sh`, `books/hello-playbook/src/appendix-figures.md`
- Create (generated, committed): `books/hello-playbook/src/figures/m7/pk_figures.js`, `pk_figures_bg.wasm`

**Interfaces:**
- Consumes: `gate`, `range_grid` (Task 7); `m7Draw` in `theme/figures.js` (Task 5) calls `mod.default({module_or_path})`, `mod.gate_svg(gateJson, state)`, `mod.range_grid_svg(rangesJson, view, hover|undefined)`.
- Produces: wasm exports `gate_svg(gate_json: &str, chapter: &str) -> String`, `range_grid_svg(ranges_json: &str, view: &str, hover: Option<String>) -> String` (empty string on bad JSON).

- [ ] **Step 1: Add the wasm surface** at the end of `lib.rs`, above `#[cfg(test)]`:

```rust
/// The browser's entry points: the same functions, behind JSON strings.
/// Bad JSON draws nothing; the page keeps the picture it has.
#[cfg(target_arch = "wasm32")]
mod web {
    use wasm_bindgen::prelude::wasm_bindgen;

    #[wasm_bindgen]
    #[must_use]
    pub fn gate_svg(gate_json: &str, chapter: &str) -> String {
        serde_json::from_str::<super::Gate>(gate_json)
            .map(|g| super::gate(&g, chapter))
            .unwrap_or_default()
    }

    #[wasm_bindgen]
    #[must_use]
    pub fn range_grid_svg(ranges_json: &str, view: &str, hover: Option<String>) -> String {
        serde_json::from_str::<super::Ranges>(ranges_json)
            .map(|r| super::range_grid(&r, view, hover.as_deref()))
            .unwrap_or_default()
    }
}
```

- [ ] **Step 2: Build it.** `rustup target add wasm32-unknown-unknown`. Append to `build.sh`:

```bash
# M7 wasm — only with --wasm (`make figures`). wasm-pack writes a .gitignore
# of `*` into its out-dir, so build into scratch and copy the two files.
if [ "$wasm" = --wasm ]; then
	need wasm-pack "cargo install wasm-pack; rustup target add wasm32-unknown-unknown"
	scratch=$(mktemp -d)
	wasm-pack build --release --target web --no-typescript --no-pack \
		--out-dir "$scratch" --out-name pk_figures "$here/m7-rust-svg" >/dev/null
	cp "$scratch/pk_figures.js" "$scratch/pk_figures_bg.wasm" "$out/m7/"
	rm -rf "$scratch"
fi
```

Run: `books/hello-playbook/figures/build.sh books/hello-playbook/src/figures --wasm && ls -l books/hello-playbook/src/figures/m7/`
Expected: five SVGs, `pk_figures.js`, `pk_figures_bg.wasm`; no `.gitignore`. Record the `.wasm` byte count for C1 (compare to pkarena0-web's 2.19 MB).

- [ ] **Step 3: `books/hello-playbook/figures/check-m7.mjs`:**

```js
// EPIC-18 M7: the committed wasm must draw exactly what the host build wrote.
// One check, two claims: the wasm is not stale, and the browser draws what
// paper gets.
//   node check-m7.mjs [<dir-of-host-svgs>]   (default: the committed m7/)
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const m7 = join(here, "..", "src", "figures", "m7");
const want = process.argv[2] ?? m7;

// The glue is an ES module named .js beside no package.json; node needs .mjs.
const tmp = mkdtempSync(join(tmpdir(), "pk-figures-"));
writeFileSync(join(tmp, "glue.mjs"), readFileSync(join(m7, "pk_figures.js")));
const glue = await import(pathToFileURL(join(tmp, "glue.mjs")).href);
glue.initSync({ module: readFileSync(join(m7, "pk_figures_bg.wasm")) });

const gate = readFileSync(join(here, "gate.json"), "utf8");
const ranges = readFileSync(join(here, "ranges.json"), "utf8");
let bad = 0;
function check(name, got) {
  const exp = readFileSync(join(want, name), "utf8");
  if (got === exp) {
    console.log(`  same     ${name}`);
    return;
  }
  bad += 1;
  let i = 0;
  while (i < got.length && got[i] === exp[i]) i += 1;
  console.log(`  DIFFERS  ${name} at char ${i}: wasm ${JSON.stringify(got.slice(i, i + 40))} host ${JSON.stringify(exp.slice(i, i + 40))}`);
}
for (const s of JSON.parse(gate).states) check(`gate-${s}.svg`, glue.gate_svg(gate, s));
for (const v of JSON.parse(ranges).views) check(`grid-${v.id}.svg`, glue.range_grid_svg(ranges, v.id, undefined));
if (bad) {
  console.error(`check-m7: ${bad} drawing(s) differ`);
  process.exit(1);
}
console.log("check-m7: the committed wasm draws what the host wrote");
```

Run: `node books/hello-playbook/figures/check-m7.mjs`
Expected: five `same` lines and the success line. Then prove it can fail: edit one `detail` in `gate.json`, run `build.sh` **without** `--wasm` into `target/figures-check/out`, run `node …/check-m7.mjs target/figures-check/out/m7` — expected: still `same` (the wasm draws from the JSON you pass it, the host from the same JSON). Now instead change `#2d3748` to `#2d3749` in `lib.rs`'s gate, rebuild without `--wasm`, rerun — expected: `DIFFERS gate-ch02.svg …`, exit 1. Revert both.

- [ ] **Step 4: Fill the M7 section:**

```markdown
The picture is drawn by a small Rust crate from the same data the other
sections use. The build runs it once to write the files paper reads; the web
page runs the same code, compiled to WebAssembly, every time a chip or a hover
asks for a new picture. Because one function draws both, the screen and the
paper cannot disagree — a check in the build proves it on every change.

Every state is listed here, so paper carries all of them:

![The gate at chapter 2](figures/m7/gate-ch02.svg)

![The gate at chapter 3](figures/m7/gate-ch03.svg)

![The gate at chapter 5](figures/m7/gate-ch05.svg)

![Hand range grid, BTN open](figures/m7/grid-btn.svg)

![Hand range grid, BB defend](figures/m7/grid-bb.svg)
```

- [ ] **Step 5: Exercise in the browser.** `make book`; serve; on the M7 section press `ch05` on any gate — expected: redrawn by wasm (devtools Network shows `pk_figures_bg.wasm` fetched once). Hover grid cells — expected: one outlined cell follows the pointer, detail updates, no flicker loop.

- [ ] **Step 6: Review Focus 4 — focus survives redraw.** Tab into an M7 grid and arrow… Tab through three cells. Expected: focus stays on the cell just reached after each redraw (it is restored by `data-hand`), and `.pk-detail` reads that cell.

- [ ] **Step 7: Measure** C1–C12 (C1 includes the wasm and glue and both JSONs; C5 "generated from one source"; C7 "typed" — the gallery's M7 draws fixtures, pkcore is Task 13); `check.sh books/hello-playbook/src/figures/m7/*.svg`; write the row; copy to `SCORECARD.md`.

- [ ] **Step 8: Gate and commit (user runs)** — `make` green; crate clippy clean.

```bash
git add books/hello-playbook/figures books/hello-playbook/src docs/spikes/figures/SCORECARD.md
git commit -m "figures: M7 in wasm, redrawing in the browser, checked against the host (EPIC-18 phase 4)"
```

---

### Task 9: M2 — the custom element

**Files:**
- Create: `books/hello-playbook/theme/pk-elements.js`, `books/hello-playbook/figures/export-m2.cjs`
- Modify: `books/hello-playbook/book.toml`, `books/hello-playbook/theme/figures.css`, `books/hello-playbook/figures/build.sh`, `books/hello-playbook/src/appendix-figures.md`

**Interfaces:**
- Consumes: `src/figures/data/*.json` (Task 3), `path_to_root`.
- Produces: `<pk-gate src state>` and `<pk-range-grid src state>`; CommonJS export `{ gateSvg(gate, state) -> string, gridSvg(ranges, view) -> string }` producing the M3 format.

- [ ] **Step 1: `books/hello-playbook/theme/pk-elements.js`:**

```js
// EPIC-18 M2: the sample book's figures as vanilla custom elements.
//
// <pk-gate src="figures/data/gate.json" state="ch02"></pk-gate> and
// <pk-range-grid src="figures/data/ranges.json" state="btn"></pk-range-grid>
// draw with divs, as the design-tool panel they were lifted from does
// (docs/spikes/component_library/…dc.html:156-175). Each hides the image link
// after it, which is what script-off and paper still show.
//
// The file is also a CommonJS module: export-m2.cjs requires it and calls
// gateSvg / gridSvg to write the static SVGs. That is M2's second renderer —
// the cost the scorecard's C5 records.
(function () {
  "use strict";
  const FILL = { btn: { 1: "#2f855a", 0.5: "#9ae6b4" }, bb: { 1: "#b7791f", 0.5: "#f6e05e" } };
  const esc = (s) => String(s).replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;").replaceAll('"', "&quot;");
  const weight = (w) => (w >= 1 ? "1" : w > 0 ? "0.5" : "0");

  function presentAt(gate, state) {
    const now = gate.states.indexOf(state);
    if (now < 0) return [];
    return gate.nodes.filter((n) => { const i = gate.states.indexOf(n.from); return i >= 0 && i <= now; });
  }

  function svgNode(cls, n, x, y, width, fill, ink) {
    const cx = x + width / 2;
    return `  <g class="${cls}" data-node="${esc(n.id)}" data-detail="${esc(n.detail)}">\n` +
      `    <rect x="${x}" y="${y}" width="${width}" height="40" rx="6" fill="${fill}" stroke="#2d3748"/>\n` +
      `    <text x="${cx}" y="${y + 25}" text-anchor="middle" font-family="sans-serif" font-size="14" fill="${ink}">${esc(n.id)}</text>\n` +
      `  </g>\n`;
  }

  function gateSvg(gate, state) {
    const nodes = presentAt(gate, state), n = nodes.length;
    const w = Math.max(n * 130 + 30, 300), row = n * 130 - 30, start = (w - row) / 2, mid = w / 2;
    let s = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${w} 190" width="${w}" height="190" class="pk-figure" data-figure="gate" data-state="${esc(state)}" data-states="${esc(gate.states.join(" "))}" role="img" aria-label="The gate at ${esc(state)}: ${esc(gate.root.id)} depends on ${esc(nodes.map((x) => x.id).join(", "))}">\n`;
    for (let k = 0; k < n; k++) {
      s += `  <line class="edge" x1="${mid}" y1="60" x2="${start + k * 130 + 50}" y2="130" stroke="#718096" stroke-width="2"/>\n`;
    }
    s += svgNode("node root", gate.root, mid - 60, 20, 120, "#2d3748", "#ffffff");
    nodes.forEach((c, k) => { s += svgNode("node", c, start + k * 130, 130, 100, "#edf2f7", "#1a202c"); });
    return s + "</svg>\n";
  }

  function gridSvg(ranges, view) {
    const label = (ranges.views.find((v) => v.id === view) || { label: view }).label;
    let s = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 388 388" width="388" height="388" class="pk-figure" data-figure="grid" data-state="${esc(view)}" data-states="${esc(ranges.views.map((v) => v.id).join(" "))}" role="img" aria-label="Hand range grid, ${esc(label)}">\n`;
    ranges.cells.forEach((c, k) => {
      const x = 30 * (k % 13), y = 30 * Math.floor(k / 13), w = weight(c.weights[view] || 0);
      const fill = w === "0" ? "#edf2f7" : FILL[view === "bb" ? "bb" : "btn"][w];
      const ink = w === "1" ? "#ffffff" : "#1a202c";
      s += `  <g class="cell" data-hand="${esc(c.hand)}" data-combos="${c.combos}" data-weight="${w}">\n` +
        `    <rect x="${x}" y="${y}" width="28" height="28" rx="3" fill="${fill}"/>\n` +
        `    <text x="${x + 14}" y="${y + 18}" text-anchor="middle" font-family="sans-serif" font-size="9" fill="${ink}">${esc(c.hand)}</text>\n` +
        `  </g>\n`;
    });
    return s + "</svg>\n";
  }

  const api = { gateSvg, gridSvg, presentAt };
  if (typeof module === "object" && module.exports) {
    module.exports = api;
    return;
  }

  const root = typeof path_to_root === "string" ? path_to_root : "";
  const el = (tag, cls, text) => {
    const e = document.createElement(tag);
    if (cls) e.className = cls;
    if (text !== undefined) e.textContent = text;
    return e;
  };

  class PkFigure extends HTMLElement {
    async connectedCallback() {
      if (this.started) return;
      this.started = true;
      try {
        const res = await fetch(root + this.getAttribute("src"));
        if (!res.ok) throw new Error("HTTP " + res.status);
        this.data = await res.json();
      } catch (e) {
        console.warn("pk-elements: keeping the picture —", e.message);
        return;
      }
      this.state = this.getAttribute("state");
      const next = this.nextElementSibling;
      if (next && next.querySelector('img[src*="figures/m2/"]')) next.hidden = true;
      this.render();
    }

    frame(states) {
      this.textContent = "";
      const bar = el("div", "pk-chips");
      for (const s of states) {
        const b = el("button", "", s);
        b.type = "button";
        b.setAttribute("aria-pressed", String(s === this.state));
        b.addEventListener("click", () => { this.state = s; this.render(); });
        bar.appendChild(b);
      }
      const body = el("div", "pk-m2-body");
      const detail = el("p", "pk-detail");
      detail.setAttribute("aria-live", "polite");
      this.append(bar, body, detail);
      return { body, detail };
    }

    target(box, text, detail) {
      box.tabIndex = 0;
      const show = () => { detail.textContent = text; };
      box.addEventListener("mouseenter", show);
      box.addEventListener("focus", show);
      return box;
    }
  }

  class PkGate extends PkFigure {
    render() {
      const g = this.data;
      const { body, detail } = this.frame(g.states);
      body.className = "pk-m2-gate";
      const top = el("div", "pk-m2-row");
      top.appendChild(this.target(el("div", "pk-m2-node pk-m2-root", g.root.id), g.root.id + " — " + g.root.detail, detail));
      const bottom = el("div", "pk-m2-row");
      for (const n of presentAt(g, this.state)) {
        bottom.appendChild(this.target(el("div", "pk-m2-node", n.id), n.id + " — " + n.detail, detail));
      }
      body.append(top, bottom);
    }
  }

  class PkRangeGrid extends PkFigure {
    render() {
      const r = this.data;
      const { body, detail } = this.frame(r.views.map((v) => v.id));
      body.className = "pk-m2-grid";
      for (const c of r.cells) {
        const w = weight(c.weights[this.state] || 0);
        const cell = el("div", "pk-m2-cell w" + w.replace(".", ""), c.hand);
        if (w !== "0") cell.style.background = FILL[this.state === "bb" ? "bb" : "btn"][w];
        if (w === "1") cell.style.color = "#ffffff";
        body.appendChild(this.target(cell, c.hand + " · " + c.combos + " combos · weight " + w, detail));
      }
    }
  }

  customElements.define("pk-gate", PkGate);
  customElements.define("pk-range-grid", PkRangeGrid);
})();
```

- [ ] **Step 2: Styles.** Append to `theme/figures.css`:

```css
/* M2: div-drawn, like the design-tool panel. */
pk-gate, pk-range-grid { display: block; margin: 1em 0; }
.pk-m2-gate { display: flex; flex-direction: column; align-items: center; gap: 28px; }
.pk-m2-row { display: flex; gap: 30px; justify-content: center; flex-wrap: wrap; }
.pk-m2-node { min-width: 100px; padding: 10px 0; text-align: center; border: 1px solid var(--fg); border-radius: 6px; background: var(--quote-bg); color: var(--fg); }
.pk-m2-root { background: var(--fg); color: var(--bg); }
.pk-m2-grid { display: grid; grid-template-columns: repeat(13, 28px); gap: 2px; }
.pk-m2-cell { height: 28px; display: flex; align-items: center; justify-content: center; font-size: 9px; border-radius: 3px; background: #edf2f7; color: #1a202c; }
.pk-m2-node:focus, .pk-m2-cell:focus, .pk-m2-node:hover, .pk-m2-cell:hover { outline: 2px solid var(--links); }
```

`book.toml`: `additional-js = ["theme/figures.js", "theme/pk-elements.js"]`.

- [ ] **Step 3: `books/hello-playbook/figures/export-m2.cjs`:**

```js
// EPIC-18 M2: write the static SVGs with the element's own toSVG functions.
//   node export-m2.cjs <out-dir>
const { mkdirSync, readFileSync, writeFileSync } = require("node:fs");
const { join } = require("node:path");
const { gateSvg, gridSvg } = require("../theme/pk-elements.js");

const out = process.argv[2];
if (!out) { console.error("usage: export-m2.cjs <out-dir>"); process.exit(2); }
mkdirSync(out, { recursive: true });
const gate = JSON.parse(readFileSync(join(__dirname, "gate.json"), "utf8"));
const ranges = JSON.parse(readFileSync(join(__dirname, "ranges.json"), "utf8"));
for (const s of gate.states) writeFileSync(join(out, `gate-${s}.svg`), gateSvg(gate, s));
for (const v of ranges.views) writeFileSync(join(out, `grid-${v.id}.svg`), gridSvg(ranges, v.id));
```

Append to `build.sh`:

```bash
# M2 — the custom element's own toSVG, run under node.
need node "asdf install nodejs (see .tool-versions)"
node "$here/export-m2.cjs" "$out/m2"
```

Run into `src/figures`; then `diff -r books/hello-playbook/figures/m3 books/hello-playbook/src/figures/m2` — expected: no output. If it differs, fix `pk-elements.js` (the format is M3's).

- [ ] **Step 4: Fill the M2 section:**

```markdown
A custom HTML element draws the figure with ordinary page boxes, the way the
design tool's panel did. The same file can also write the figure out as an
SVG, which is what paper gets — two drawings of one figure, kept in step only
by being in the same file.

<pk-gate src="figures/data/gate.json" state="ch03"></pk-gate>

![The gate at chapter 3](figures/m2/gate-ch03.svg)

<pk-range-grid src="figures/data/ranges.json" state="bb"></pk-range-grid>

![Hand range grid, BB defend](figures/m2/grid-bb.svg)
```

- [ ] **Step 5: Exercise.** `make book`, serve, open the section. Expected: the elements draw, the image below each is hidden, chips and hover/focus work.

- [ ] **Step 6: Review Focus 1.** Open via `file://`. Expected: the elements stay empty and the images show; a `pk-elements: keeping the picture —` warning per element.

- [ ] **Step 7: Review Focus 5 — epub.** `make epub`; open it. Count M2 figures: expected one picture each (the unknown `<pk-gate>` element is empty in an epub reader). If pandoc rejects or mangles the custom element, record it as an M2 C6 finding.

- [ ] **Step 8: Measure** C1–C12 (C5 "two renderers"); `check.sh books/hello-playbook/src/figures/m2/*.svg`; row; `SCORECARD.md`.

- [ ] **Step 9: Gate and commit (user runs)** — `make` green.

```bash
git add books/hello-playbook/theme books/hello-playbook/book.toml books/hello-playbook/figures books/hello-playbook/src docs/spikes/figures/SCORECARD.md
git commit -m "figures: M2, the custom element and its toSVG (EPIC-18 phase 5)"
```

---

### Task 10: M5 — Mermaid

**Files:**
- Create: `books/hello-playbook/figures/m5/gate-ch02.mmd`, `gate-ch03.mmd`, `gate-ch05.mmd`, `mermaid.json`, `puppeteer.json`
- Modify: `books/hello-playbook/figures/build.sh`, `books/hello-playbook/src/appendix-figures.md`

**Interfaces:**
- Produces: `src/figures/m5/gate-<state>.svg`. No F-grid output (recorded "cannot" or the attempt).

- [ ] **Step 1: Install** — `npm install -g @mermaid-js/mermaid-cli` (under the asdf node), then `asdf reshim nodejs`; `mmdc --version`.

- [ ] **Step 2: Sources.** `figures/m5/gate-ch02.mmd`:

```text
flowchart TD
  ayce[ayce] --> build[build]
```

`figures/m5/gate-ch03.mmd`:

```text
flowchart TD
  ayce[ayce] --> build[build]
  ayce --> fmt[fmt]
  ayce --> lint[lint]
```

`figures/m5/gate-ch05.mmd`:

```text
flowchart TD
  ayce[ayce] --> build[build]
  ayce --> fmt[fmt]
  ayce --> lint[lint]
  ayce --> test[test]
  ayce --> audit[audit]
```

`figures/m5/mermaid.json` — plain SVG text, because Typst drops `<foreignObject>`:

```json
{ "theme": "neutral", "flowchart": { "htmlLabels": false } }
```

`figures/m5/puppeteer.json` (CI runs Chromium as root):

```json
{ "args": ["--no-sandbox"] }
```

- [ ] **Step 3: Record the default first.** Run once **without** `-c`: `mmdc -i books/hello-playbook/figures/m5/gate-ch03.mmd -o /tmp/m5-default.svg` and `docs/spikes/figures/check.sh /tmp/m5-default.svg`. Open its PDF. Expected finding: labels missing on paper (`<foreignObject>`). Write that sentence into the M5 section.

- [ ] **Step 4: Append to `build.sh`:**

```bash
# M5 — Mermaid text compiled to SVG. Plain-text labels: Typst drops
# <foreignObject>, which is Mermaid's default.
need mmdc "npm install -g @mermaid-js/mermaid-cli"
mkdir -p "$out/m5"
for src in "$here"/m5/*.mmd; do
	name=$(basename "$src" .mmd)
	mmdc -q -i "$src" -o "$out/m5/$name.svg" -c "$here/m5/mermaid.json" \
		-p "$here/m5/puppeteer.json" -I "$name"
done
```

Run into `src/figures`; `check.sh books/hello-playbook/src/figures/m5/*.svg`.

- [ ] **Step 5: Attempt F-grid.** Try a Mermaid `block-beta` diagram of 13×13 labelled blocks with `style` fills for one view in `/tmp/grid.mmd`; render it. Record in one paragraph whether it renders, its size, and how it looks on paper. Commit nothing from the attempt unless it renders legibly; if it does, add `grid-btn.mmd` to `figures/m5/` and its image to the section.

- [ ] **Step 6: Fill the M5 section:**

```markdown
The figure is a few lines of text in a diagram language, Mermaid, compiled to
a picture when the figures are rebuilt. It is the least work to write and the
least to look at: no hover, no chips, the same picture everywhere.

![The gate at chapter 5, drawn by Mermaid](figures/m5/gate-ch05.svg)

<the F-grid finding from Step 5, and the default-labels finding from Step 3>
```

(Write the two findings as prose — they are measurements, not placeholders.)

- [ ] **Step 7: Measure** C1–C12 (C3 adds `mmdc` and the Chromium it downloads; C8 "no · no · no"); row; `SCORECARD.md`.

- [ ] **Step 8: Gate and commit (user runs)** — `make` green.

```bash
git add books/hello-playbook/figures books/hello-playbook/src docs/spikes/figures/SCORECARD.md
git commit -m "figures: M5, the gate in Mermaid; the grid's verdict (EPIC-18 phase 6)"
```

---

### Task 11: `make figures`, `make figures-check`, and figures.yml

**Files:**
- Create: `books/hello-playbook/figures/compare.sh`, `.github/workflows/figures.yml`
- Modify: `Makefile` (`.PHONY` line 1; after the `pdf` target), `bin/check-dependencies:17-20`

**Interfaces:**
- Consumes: `build.sh <out> [--wasm]` (Tasks 3–10), `check-m7.mjs <dir>` (Task 8).
- Produces: `make figures`, `make figures-check`; workflow `figures`.

- [ ] **Step 1: `books/hello-playbook/figures/compare.sh`** (`chmod +x`):

```bash
#!/usr/bin/env bash
# make figures-check (EPIC-18): regenerate every figure into scratch and prove
# the committed ones are what their sources make.
#
#   - SVG and JSON: byte for byte.
#   - M5: by label set. mmdc's layout depends on the fonts its Chromium finds,
#     so a laptop and CI can draw the same diagram a pixel apart.
#   - M7's wasm: by what it draws (check-m7.mjs). Its bytes move with rustc.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
book=$(cd "$here/.." && pwd)
repo=$(cd "$book/../.." && pwd)
committed="$book/src/figures"
out="$repo/target/figures-check/out"

rm -rf "$out"
"$here/build.sh" "$out"

status=0
for dir in data m2 m3 m4 m7; do
	if ! diff -r -x '*.wasm' -x 'pk_figures.js' "$committed/$dir" "$out/$dir"; then
		echo "figures-check: $dir differs from its source — run \`make figures\` and commit" >&2
		status=1
	fi
done

labels() {
	perl -0ne 'while (/<text\b[^>]*>(.*?)<\/text>/gs) { my $t = $1; $t =~ s/<[^>]+>//g; $t =~ s/\s+/ /g; $t =~ s/^ | $//g; print "$t\n" if length $t }' "$1" | sort
}
for f in "$out"/m5/*.svg; do
	name=$(basename "$f")
	if [ ! -f "$committed/m5/$name" ] || [ "$(labels "$f")" != "$(labels "$committed/m5/$name")" ]; then
		echo "figures-check: m5/$name labels differ — run \`make figures\` and commit" >&2
		status=1
	fi
done

node "$here/check-m7.mjs" "$out/m7" || status=1

[ "$status" -eq 0 ] && echo "figures-check: every committed figure is what its source makes"
exit "$status"
```

- [ ] **Step 2: Makefile.** Add `figures figures-check` to the `.PHONY` line. After the `pdf:` target add:

```make
FIGURES := $(HELLO)/figures

figures: ## regenerate the sample book's figures (needs node, mmdc, wasm-pack — optional in check-dependencies)
	$(FIGURES)/build.sh $(HELLO)/src/figures --wasm

figures-check: ## prove the committed figures are what their sources make (EPIC-18)
	$(FIGURES)/compare.sh
```

- [ ] **Step 3: Prove it, both ways.**

Run: `make figures && git status --short books/hello-playbook/src/figures`
Expected: no output (only the `.wasm`/glue may show if rustc moved; if so, `make figures-check` must still pass — note it).

Run: `make figures-check` → expected success line.

Then edit `figures/gate.json` (`"cargo build --workspace"` → `"cargo build --workspace --locked"`), run `make figures-check` → expected: exit 1, `data differs`, `m2 differs`, `m7 differs`. Run `make figures && make figures-check` → expected: green. Revert the edit and run `make figures` again; `git status` clean.

- [ ] **Step 4: `bin/check-dependencies`** — add to `optional=(`:

```bash
	"node|asdf install nodejs (version in .tool-versions)|make figures, make figures-check"
	"mmdc|npm install -g @mermaid-js/mermaid-cli|make figures: the M5 Mermaid figures"
	"wasm-pack|cargo install wasm-pack (and: rustup target add wasm32-unknown-unknown)|make figures: the M7 wasm"
```

Run: `bin/check-dependencies` → the three appear under `optional:`; exit 0 even if absent.

- [ ] **Step 5: `.github/workflows/figures.yml`:**

```yaml
# figures-check: the sample book's figures are what their sources make.
#
# EPIC-18. The appendix's pictures are committed, the way bower.lock is, so
# `make ayce` needs none of the tools that draw them. This job is where those
# tools run: it regenerates every figure and fails on a difference.
#
# Only when something a figure is made from changes, and never on a schedule:
# a figure that did not change does not need re-proving. Rendering the
# appendix to epub and PDF is already slow.yml's job, weekly.

name: figures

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
    paths:
      - "books/hello-playbook/figures/**"
      - "books/hello-playbook/src/figures/**"
      - "books/hello-playbook/theme/figures.*"
      - "books/hello-playbook/theme/pk-elements.js"
      - ".github/workflows/figures.yml"
  workflow_dispatch:

concurrency:
  group: figures-${{ github.ref }}
  cancel-in-progress: true

env:
  CARGO_TERM_COLOR: always

jobs:
  figures-check:
    name: figures-check
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - run: rustup show active-toolchain
      # No wasm target and no wasm-pack: figures-check never rebuilds the
      # wasm. It checks the committed one by what it draws (check-m7.mjs).
      - uses: Swatinem/rust-cache@v2
        with:
          workspaces: books/hello-playbook/figures/m7-rust-svg
      - uses: actions/setup-node@v4
        with:
          node-version-file: .tool-versions
      - run: npm install -g @mermaid-js/mermaid-cli
      - name: the drawing crate's own gate
        run: |
          cargo fmt --manifest-path books/hello-playbook/figures/m7-rust-svg/Cargo.toml --check
          cargo clippy --manifest-path books/hello-playbook/figures/m7-rust-svg/Cargo.toml --all-targets -- -D warnings
          cargo test --manifest-path books/hello-playbook/figures/m7-rust-svg/Cargo.toml
      - run: make figures-check
```

- [ ] **Step 6: Gate and commit (user runs)** — `make` green.

```bash
git add books/hello-playbook/figures/compare.sh Makefile bin/check-dependencies .github/workflows/figures.yml
git commit -m "figures: make figures, make figures-check, and a path-filtered CI job (EPIC-18 phase 8)"
```

- [ ] **Step 7: First CI run.** After the user pushes a branch, watch the `figures` run: `gh run list --workflow figures.yml --limit 1` then `gh run watch <id>`. Expected: green. If M5's label check or M7's check differs on CI only, record the first difference in the EPIC and fix the cause (not the check).

---

### Task 12: Off-book M1 — the export in an iframe

**Files:**
- Create: `docs/spikes/figures/m1-iframe/README.md`, `docs/spikes/figures/m1-iframe/screenshot.mjs`
- Modify: `books/hello-playbook/src/appendix-figures.md` (the "Not carried" section)

**Interfaces:**
- Produces: a measured M1 row; nothing in the book but prose and the row.

- [ ] **Step 1: Scratch copy.** `rm -rf target/figures-offbook/m1 && mkdir -p target/figures-offbook/m1 && cp -R books/hello-playbook/. target/figures-offbook/m1/ && mkdir -p target/figures-offbook/m1/src/figures/library && cp "docs/spikes/component_library/Poker Component Library.dc.html" target/figures-offbook/m1/src/figures/library/index.html && cp docs/spikes/component_library/support.js target/figures-offbook/m1/src/figures/library/`. Append to the copy's `src/appendix-figures.md`:

```markdown
## M1 (scratch)

<iframe src="figures/library/index.html" width="100%" height="900" title="Poker component library"></iframe>
```

Build: `PATH="$PWD/target/debug:$PATH" cargo run -q -p bower -- --book target/figures-offbook/m1 publish --target html -o target/figures-offbook/m1/book`.

- [ ] **Step 2: `docs/spikes/figures/m1-iframe/screenshot.mjs`** — the static form, by browser:

```js
// EPIC-18 M1: the iframe's static form is a screenshot.
//   npx -y playwright@1 test --version  (ensures the CLI); then
//   node docs/spikes/figures/m1-iframe/screenshot.mjs <url> <out.png>
import { chromium } from "playwright";
const [url, out] = process.argv.slice(2);
const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1280, height: 900 } });
await page.goto(url, { waitUntil: "networkidle" });
await page.screenshot({ path: out, fullPage: true });
await browser.close();
```

Run (from a scratch dir with `npm i playwright@1`): screenshot `target/figures-offbook/m1/src/figures/library/index.html` via `file://` to `target/figures-offbook/m1/library.png`. Then probe paper: put the PNG beside a one-line chapter and run pandoc → epub and pandoc → Typst by hand as `check.sh` does; record that a raster survives everywhere.

- [ ] **Step 3: Measure** C1 (`wc -c` of the page + `support.js` + what devtools shows fetched from unpkg and Google), C2 (list the hosts), C4 (empty frame?), the rest per protocol. C11: "cannot carry — reads from unpkg and Google Fonts at read time; an offline reader sees an empty frame". Write `docs/spikes/figures/m1-iframe/README.md` with the measurements and the `check.sh`-style paper table.

- [ ] **Step 4: Appendix.** In "Not carried: M1 and M6", add:

```markdown
**M1 — the design tool's export, as is.** Dropped into the page as a frame,
it works — until the reader is offline. It fetches React, a JavaScript
compiler, and fonts from other sites every time it is opened, and paper gets
a screenshot that nothing keeps in step with the page.
```

…followed by M1's measured row.

- [ ] **Step 5: Commit (user runs)**

```bash
git add docs/spikes/figures/m1-iframe books/hello-playbook/src/appendix-figures.md docs/spikes/figures/SCORECARD.md
git commit -m "figures: M1 measured off-book (EPIC-18 phase 7)"
```

---

### Task 13: Off-book M6 — pkcore in wasm, and M7 with pkcore

**Files:**
- Create: `docs/spikes/figures/m6-wasm-js/Cargo.toml`, `src/lib.rs`, `www/index.html`, `www/draw.js`, `README.md`
- Modify: `Cargo.toml` (`exclude` gains `"docs/spikes/figures/m6-wasm-js"`), `books/hello-playbook/src/appendix-figures.md`

**Interfaces:**
- Consumes: pkcore 0.15 (crates.io); `pk_figures::range_grid` (Task 7) by path dependency for 13c.
- Produces: `range_grid_json() -> String` (169 cells with combos **computed by pkcore**); a page that draws it; size numbers.

- [ ] **Step 1: Find the pkcore call.** pkcore's ranges live under `src/analysis/gto/` (`combo_range.rs:32` `ComboRange`, `weighted_combos.rs:133` `to_combos`, `:391` `FromStr`). Read those three in `~/src/github.com/ImperialBower/pkcore` (v0.15.4 locally) and write down, in the README, the exact call that expands a range string such as `"AKs"` into its concrete two-card combos. That call is what makes C7 "engine": `combos` comes from pkcore enumerating cards, not from `combosOf`'s 6/4/12.

- [ ] **Step 2: Crate.** `Cargo.toml`:

```toml
[package]
name = "m6-wasm-js"
version = "0.1.0"
edition = "2024"
publish = false

[lib]
crate-type = ["cdylib", "rlib"]

[dependencies]
pkcore = "0.15"
pk-figures = { path = "../../../../books/hello-playbook/figures/m7-rust-svg" }
serde_json = "1"
wasm-bindgen = "0.2"

[profile.release]
opt-level = "z"
lto = true
codegen-units = 1
```

`src/lib.rs` — `range_grid_json` builds the same JSON shape as `ranges.json`, taking hand names and weights from the fixture (`include_str!("../../../../books/hello-playbook/figures/ranges.json")`) but replacing each `combos` with the count from the Step 1 call; `range_grid_svg_engine(view)` feeds that JSON to `pk_figures::range_grid`. Write a native test first:

```rust
#[test]
fn engine_combos_match_the_typed_ones() {
    // If pkcore and the typed fixture disagree, the fixture is wrong.
    let engine: serde_json::Value = serde_json::from_str(&range_grid_json()).unwrap();
    let typed: serde_json::Value =
        serde_json::from_str(include_str!("../../../../books/hello-playbook/figures/ranges.json")).unwrap();
    for (e, t) in engine["cells"].as_array().unwrap().iter().zip(typed["cells"].as_array().unwrap()) {
        assert_eq!(e["hand"], t["hand"]);
        assert_eq!(e["combos"], t["combos"], "{}", t["hand"]);
    }
}
```

Run `cargo test --manifest-path docs/spikes/figures/m6-wasm-js/Cargo.toml` → FAIL until implemented, then PASS.

- [ ] **Step 3: wasm and page.** `wasm-pack build --release --target web --no-typescript --out-dir www/pkg docs/spikes/figures/m6-wasm-js`. `www/draw.js` — a lift of pkarena0-web's `www/js/table.js` pattern (JS builds SVG from JSON); open `~/src/github.com/ImperialBower/pkarena0-web/www/js/table.js`, copy its SVG-element helper, and draw the 169 cells from `range_grid_json()`. `www/index.html` loads `draw.js` as a module. Serve `www/` and confirm the grid draws.

- [ ] **Step 4: Measure.** `.wasm` size for (a) M6 with pkcore, (b) the drawing-only M7 from Task 8, and the delta pkcore costs — the number that decides whether "engine truth" is affordable per page. Fill M6's row (C11 "cannot — the sample book has no engine, by rule") and README.

- [ ] **Step 5: Appendix.** In "Not carried", add:

```markdown
**M6 — a poker engine in the page.** The hand counts on the grid could come
from a real poker library compiled to WebAssembly, instead of being typed in.
It works, and it costs ⟨measured size⟩ per page against ⟨M7 size⟩ for drawing
alone. This book teaches a Rust foundation, not poker, so it carries no engine.
```

…replacing the ⟨⟩ with Step 4's numbers, then M6's row.

- [ ] **Step 6: Commit (user runs)**

```bash
git add Cargo.toml docs/spikes/figures/m6-wasm-js books/hello-playbook/src/appendix-figures.md docs/spikes/figures/SCORECARD.md
git commit -m "figures: M6 and M7-with-pkcore measured off-book (EPIC-18 phase 7)"
```

---

### Task 14: The scorecard and the call

**Files:**
- Modify: `books/hello-playbook/src/appendix-figures.md` (`## The scorecard`), `docs/spikes/figures/SCORECARD.md`, `docs/EPIC-18_SPIKE_Figures.md` (Status, Work Items, Scorecard, Recommendation, Test Plan names), `BACKLOG.md`

- [ ] **Step 1: Completeness check.** Every cell of `SCORECARD.md` holds a number, yes/no, or "cannot — reason". `grep -n '| |' docs/spikes/figures/SCORECARD.md` → no output.

- [ ] **Step 2: Appendix scorecard.** Replace `*Filled in when every method has been measured.*` with the full matrix and a criteria key:

```markdown
| | C1 | C2 | … | C12 |
|---|---|---|---|---|
<the seven rows from SCORECARD.md>

**C1** bytes the figure adds to the page · **C2** other sites contacted while
reading · **C3** tools added to build the book · **C4** what shows with
JavaScript off · **C5** whether the web and paper pictures can drift ·
**C6** what paper lost · **C7** whether the numbers are computed or typed ·
**C8** hover · step · chips · **C9** follows the light/dark theme ·
**C10** every hover reachable by keyboard · **C11** carried by this book
without a poker engine · **C12** lines and minutes to add one more state.
```

- [ ] **Step 3: EPIC.** In `docs/EPIC-18_SPIKE_Figures.md`: copy the matrix into § Scorecard; write § Recommendation (one paragraph for the sample book, one for the poker books, each naming its method and measured minuses; then what belongs in bower vs a book's `theme/` vs a crate beside pkcore, and whether M4 needs a per-target embed); flip each Status row to `**Complete**` citing the commit the user made; tick Work Item boxes whose evidence exists; update the Summary's **Status** bullet with today's date and HEAD.

- [ ] **Step 4: BACKLOG.** Add EPIC-18 under its completed/active section in `BACKLOG.md`, following the file's existing entry format, and a line naming the follow-up Figures EPIC.

- [ ] **Step 5: Final verification** — the spec's block, run in full:

```bash
docs/spikes/figures/check.sh books/hello-playbook/cover.svg
cargo test -p bower --lib fingerprint__ book_assets__
cargo test -p bower --test publish both_targets_carry_every_chapter
make figures && git status --short books/hello-playbook/src/figures
make figures-check
make book epub pdf
grep -rlE 'unpkg|googleapis|cdn\.' books/hello-playbook/book/ || echo "no CDN"
make plan && git diff --exit-code books/hello-playbook/bower.lock
make build
make
make slow
```

Expected: every command green; "no CDN"; empty `git status` for figures; no lock diff. Open the PDF and epub one last time and count every appendix figure against the HTML.

- [ ] **Step 6: Commit (user runs)**

```bash
git add books/hello-playbook/src/appendix-figures.md docs/spikes/figures/SCORECARD.md docs/EPIC-18_SPIKE_Figures.md BACKLOG.md
git commit -m "EPIC-18: scorecard filled, recommendation written, status flipped"
```
