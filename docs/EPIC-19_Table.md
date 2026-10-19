# EPIC-19: The table in the page — pkarena0-web inside the HTML book (TABLE)

## Summary

- **Builds:** a playable poker table inside the HTML edition of *Rust for
  Failures*: the reader presses **Deal** in the prelude and plays a hand of
  No-Limit Hold'em against pkcore's bots, in the page, with nothing installed
  and no other site involved. The epub and the PDF show a picture of the same
  table and the address of the live one.
- **Why:** the prelude already *tells* the reader about the table
  (`books/rust4failures/src/prelude/ch00a-introduction.md:111`,
  `ch00c-why_rust.md:88`) and sends them to `imperialbower.github.io` to try
  it. The book is about building that engine; the reader should be able to
  play what they will build without leaving the chapter. A link is a promise;
  a table in the page is proof.
- **Shape:** three pieces in three repos. pkarena0-web grows an *embed build*,
  `pk-table.js` + its wasm + one stylesheet, mounted as a `<pk-table>` custom
  element with no fonts, no top bar, no log, no audio, pinned by tag and
  released as a tarball. The book vendors that build under `src/play/pkarena/`
  with a lock of its tag and digests, places an ordinary `![…](play/pkarena/table.png)`
  in the prelude, and a `theme/play.js` upgrades the picture to the live table
  in HTML only, the M3 move from EPIC-18 ("the image is the figure; the script
  only adds to it"). bower itself changes in one place: `site_fingerprint`
  learns to hash `theme/**` and `book.toml`, the gap EPIC-18 deferred.
- **Proves it:** a Playwright run against the rendered book plays one hand to
  showdown and records that the page fetched nothing off its own origin;
  `make play-check` is green on a clean tree and red after one byte of the
  vendored wasm changes; the epub and the PDF carry the picture and the URL;
  `bower.lock` and every SHA `make build` produces are unchanged.
- **Status:** Planned. Filed 18 October 2026 on `run-output` at `f4024d9`.
  The same day pkarena0-web `v0.2.0` relicensed to `MIT OR Apache-2.0`
  (decision 0a, done), Phase 3 — the fingerprint — shipped at `547bac1`,
  Phase 1 shipped upstream as pkarena0-web v0.2.1 (`f90337c`), and Phase 2
  — the pin and its tools — was built on `run-output` (commit pending).
  Next: Phase 4, the mount.

---

## Context

### The book names the table it cannot show

*Rust for Failures* opens on the thing it is building. The prelude's
"SPOILER ALERT" lists "a client based poker table where you play against eight
bots" and links the live demo
(`books/rust4failures/src/prelude/ch00a-introduction.md:111`); "Why Rust"
calls it "a poker table that turns GitHub into a mock casino"
(`ch00c-why_rust.md:88`). `ch00e-the_plan.md` ends on `TODO: More about the
project plan. What are we building?` (line 45) and is not yet listed in
`SUMMARY.md` (`src/SUMMARY.md:5-9` list `ch00_` through `ch00d` only). The
table *is* the answer to that question. Today the reader gets a hyperlink and
leaves the book.

### What pkarena0-web is, as of v0.2.0

`ImperialBower/pkarena0-web` (`Cargo.toml` at `v0.2.0`: version 0.2.0,
`cdylib`, `license = "MIT OR Apache-2.0"` since 18 October 2026 — v0.1.28 was
`GPL-3.0-or-later`; `LICENSE-MIT` and `LICENSE-APACHE` replace `LICENSE`, and
its changelog says no game logic, wasm export, or bot data changed —
`rust-version = "1.94.1"`) compiles pkcore 0.12.1 with four
features (`bot-profiles`, `hand-histories`, `equity`, `player-stats`) to wasm
with `wasm-bindgen`. All game state lives in `thread_local!` singletons
(`src/lib.rs:69`); JavaScript calls a small exported surface and gets JSON
back: `version()` (`:215`), `init_game(seed)` (`:278`), `set_blinds` (`:394`),
`human_action(json)` (`:409`), `undo_action` (`:476`), `next_hand` (`:501`),
`get_state` (`:773`), `get_session_yaml` (`:781`), `step_bot` (`:1365`), plus
difficulty and adaptive toggles (`:227-262`). The human sits at seat 0 against
eight bots; `step_bot()` is called once per second until it is the human's
turn (`www/js/main.js:199`), with a test-only path that drops the delay to zero
(`main.js:335`). The version badge is `_playMod.version()` (`main.js:352`).

The page is one application, not a component. `www/index.html` loads five
Google Fonts (`:16-18`) and five stylesheets (`:19-23`), declares a PWA
manifest and icons, a top bar with tabs (Play / Arena / Replay), theme and deck
toggles, a hand-log aside, a settings panel, and an experimental voice layer
(`www/audio/`). `www/js/main.js` is 68 KB and reaches into the document by id
76 times; `createTable(rootEl, { replay })` (`www/js/table.js:111`) is the one
piece that already takes a mount point. `deploy.yml` builds the release wasm
and uploads `www/` as a GitHub Pages artifact; there is no `gh-pages` branch
and two GitHub releases, `v0.1.0` (26 April 2026) and `v0.2.0`
(18 October 2026), neither with assets, though tags run through `v0.1.28`. Served on 8 October 2026 the wasm was 2.19 MB raw with 18 KB of
glue (EPIC-18 § Context); the 0.1.28 changelog gives the download as 478 KB
brotli and warns that enabling `hup-charts` by accident took it to 3.84 MB.
Choosing the number of bots (`init_game_configured`) is EPIC-54 there, planned
and unbuilt.

### What bower already does for a file under `src/`

- `book_assets` records every non-markdown file under `src/`
  (`bower/src/publish.rs:815`), `read_assets` hashes their bytes into the site
  fingerprint (`publish.rs:1035`, `:996`), `copy_assets` mirrors them for
  pandoc and Typst (`publish.rs:871`), and `rebase_asset_links` fixes the
  paths in the single-file targets (`publish.rs:569`). A `.js`, `.css`,
  `.wasm` or `.png` under `src/play/` is carried to all three targets with no
  new code, and mdBook copies it into the HTML book unasked.
- The sample book already loads a lazy wasm module from a theme script:
  `theme/figures.js` imports `figures/m7/pk_figures.js` on first use and
  resolves the path against the page, not the script
  (`books/hello-playbook/theme/figures.js:10-12`, `:33-34`), and gives up
  silently from `file://` or with script off (`figures.js:3-6`). The book
  wires it with `additional-js` (`books/hello-playbook/book.toml:18`).
  *Rust for Failures* has `additional-css` only
  (`books/rust4failures/book.toml:18`) and a custom `theme/index.hbs` that
  already pulls MathJax from cdnjs (`theme/index.hbs:53`).
- `wrap_box` (`bower/src/render.rs:588`) is the per-target markup pattern; it
  is not needed here, because a Markdown image already renders on every
  target and the upgrade happens in the browser.
- The fingerprint misses `theme/` and `book.toml`: editing the script that
  upgrades a picture leaves `bower status` saying the site is in sync.
  EPIC-18 found this and left it for the next EPIC ("Where each piece
  belongs", first bullet); `docs/TECHNICAL_DEBT.md:236` records the coarser
  half of the same problem.

### The directive grammar stays as it is

`bower-core/src/directive.rs:303-331` knows `exercise`, `branch`, `from`,
`merge`, `pr`, `run`, `output`, and `notebook="play"` (spec § 15's play cell,
a Python cell bound to a step). This EPIC adds **no key**. An embedded app is
a picture with a script behind it; the kernel never sees it, the planner never
sees it, and `bower.lock` cannot move. The word "play" is already taken by
§ 15, so the directory, the script, and this EPIC say **table**.

### What this EPIC does not do

- It does not put a poker engine in `hello-playbook`. The sample book
  "teaches a Rust foundation, not poker, and carries no engine"
  (`docs/spikes/figures/m6-wasm-js/README.md`). The bower change in Phase 3
  is proven there; the table itself is *Rust for Failures* book work and is
  carried here because it is the point of the EPIC, not because bower depends
  on it. No bower exit criterion needs the book.
- It does not build the embed inside the bower repo. pkarena0-web owns its
  `www/`; the embed build is its work, specified by § Contract below and
  tracked by an EPIC there.
- It does not render the table on paper. The epub and the PDF get a still
  picture and the live URL, and that is the design, not a shortfall.
- It does not make the table a step. No chapter's generated repository gains
  a file; the reader's clone of `abstecker/rust4failures` is untouched.
- It does not change pkcore, pick a bot count (EPIC-54, upstream), or add
  the arena, replay, log, audio, or settings surfaces of the full app.

---

## Status

| Component | Repo | Status |
|---|---|---|
| Decision 0a — license matches the workspace | pkarena0-web | **Complete** — `v0.2.0`, 18 October 2026: `MIT OR Apache-2.0` |
| § Contract agreed; pkarena0-web EPIC opened, naming this one | pkarena0-web | **Complete** — `EPIC-56_Embed_Build.md` at `ccb874e`, 18 October 2026 |
| Phase 1 — `pk-table.js` embed build: custom element, scoped CSS, no fonts, release tarball on tag | pkarena0-web | **Complete** — v0.2.1 at `f90337c` (PR #39), 18 October 2026; `pk-table-v0.2.1.tar.gz` on the release, manifest verified |
| Phase 2 — `play/` tooling in the book: `pkarena.lock`, `fetch.sh`, `check.sh`, `make table-*` | bower repo (book side) | **Complete** — built 18 October 2026 on `run-output`, commit pending; v0.2.1 fetched, check green/red/green, `make failures` green |
| Phase 3 — `site_fingerprint` hashes `theme/**` and `book.toml` | bower | **Complete** — built 18 October 2026 on `run-output`, commit pending; `make` green (680 tests) |
| Phase 4 — the mount: `theme/table.js`, `theme/table.css`, the picture, the prelude edit | *Rust for Failures* | Planned |
| Phase 5 — the proof: Playwright hand to showdown, off-origin request count zero, paper check | bower repo | Planned |
| Phase 6 — license carriage, docs, backlog | all three | Planned |

---

## Goals

- A reader of the HTML book **plays a hand** against pkcore's bots inside the
  prelude, with no install, no account, and **no request to any origin but
  the book's own**.
- The **picture is the embed**: every target gets a correct still of the
  table; only the HTML target, with script on, over `http(s)`, upgrades it.
  Script off, `file://`, or a wasm that will not load leaves the picture and
  the link, never a spinner or an empty box.
- The table is a **pinned, checkable build** of pkarena0-web: a tag, a digest
  per file, a `version()` badge the reader can see, and a check that fails
  when the vendored bytes and the lock disagree.
- The **first paint costs the picture only**. The wasm loads when the reader
  asks to deal, not when the page opens.
- bower's **kernel and grammar are untouched**; `bower.lock` and every SHA
  are unchanged; the only bower change is the fingerprint, proven on
  `hello-playbook`.
- The build is **carried with its license files and its source address**;
  its license matches the workspace's (`MIT OR Apache-2.0`, decision 0a).

## Scope

- The mount is a Markdown image: `![…](play/pkarena/table.png)` with a caption
  that names the live URL. No HTML in the chapter source, so the epub and
  the PDF need nothing new.
- Any number of tables per page. `print.html` holds every chapter; the
  script upgrades each mount it finds, and each gets its own engine
  instance through the query-string import pkarena0-web already uses for
  Play and Arena (`www/js/main.js:321-322`); the wasm bytes are fetched
  once (HTTP cache) and instantiated per element.
- The embed's surface is what a hand needs: felt, seats with stacks and
  bets, community cards, pot, the hero's two cards, Fold / Check / Call / Bet /
  Raise / All-in with a size control, a status line (`aria-live="polite"`),
  **Deal** / **Next hand**, and a one-line badge: "pkarena0-web v0.1.NN".
  Nothing else from `www/index.html`.
- Bots: eight, seat 0 the hero, blinds 50/100, one second between bot
  actions, all the v0.1.28 defaults. A `bots` attribute waits for EPIC-54
  upstream and is named in the contract as reserved.
- Seeded: `seed` attribute → `init_game(seed)`, so an author can pin the
  bot lineup; it cannot pin the cards (pkcore deals from entropy), so a
  chapter must not promise a particular opening hand. Absent, a fresh seed
  per Deal.
- Theme: the element's surround follows mdBook's theme through CSS custom
  properties; its felt and cards are its own. No Google Fonts; the system
  stack.
- Keyboard: the action buttons are `<button>`s in reading order; focus
  stays on the row across redraws (the M7 lesson, `figures.js`).
- Byte budget, stated so it can be missed: wasm ≤ 2.3 MB raw and ≤ 600 KB
  brotli (the v0.1.28 numbers plus slack); `pk-table.js` + CSS ≤ 60 KB.
  Measured in Phase 5 and written into § Measured.

---

## Domain map

| Domain concept | Code construct | Status |
|---|---|---|
| **The Table** — one hand of NLHE, hero vs. bots | pkarena0-web `src/lib.rs` exports (`init_game`, `step_bot`, `human_action`, `next_hand`, `get_state`) | ✅ exists |
| **The Embed** — a table that mounts into any element | `<pk-table>` in `www/js/embed/pk-table.js` + `pk-table.css` (new, upstream) | ❌ absent |
| **The Release** — the embed as a versioned tarball | `pk-table-<tag>.tar.gz` on the GitHub release of each tag (new, upstream) | ❌ absent |
| **The Pin** — which build the book carries | `books/rust4failures/play/pkarena.lock` (new) | ❌ absent |
| **The Carriage** — vendored bytes reach all three targets | `book_assets` / `copy_assets` / `rebase_asset_links` (`publish.rs:815`, `:871`, `:569`) | ✅ exists |
| **The Mount** — the picture that becomes the table | `![…](play/pkarena/table.png)` + `theme/table.js` (new) | ❌ absent |
| **The Still** — what paper and the offline reader see | `src/play/pkarena/table.png` (new) | ❌ absent |
| **The Fingerprint** — a theme edit makes the site stale | `site_fingerprint` (`publish.rs:996`) over `theme/**` + `book.toml` | 🟡 assets only |
| **The Check** — vendored bytes = the pinned tag's bytes | `play/check.sh`, `make table-check` (new) | ❌ absent |
| **The Proof** — a hand played in the rendered book | `play/e2e/table.spec.ts` (new) | ❌ absent |

---

## Design

### Contract: the embed build (pkarena0-web's side)

Written here because this repo is the driver; it moves to
`EPIC-19_Table_spec.md` the day it needs a second consumer. pkarena0-web's
EPIC for it is `docs/EPIC-56_Embed_Build.md` there (drafted 18 October
2026, next in its own 46–55 run; note pkcore's `ROADMAP.md:416` gives
50–59 to `pkgate`, an overlap pkarena0-web already lives with and
EPIC-56 item 0c registers).

**Files.** A release of tag `vX.Y.Z` attaches `pk-table-vX.Y.Z.tar.gz`
holding one flat directory:

```
pk-table.js            ES module; defines <pk-table>; imports ./pkarena0_web.js
pk-table.css           scoped under pk-table; no @import, no url() to fonts
pkarena0_web.js        wasm-bindgen glue, `--target web --no-typescript --no-pack`
pkarena0_web_bg.wasm   release build, the four features of Cargo.toml, no hup-charts
LICENSE-MIT            verbatim (v0.2.0 and later)
LICENSE-APACHE         verbatim
MANIFEST.sha256        one line per file above; `sha256sum -c` clean
```

The tarball is produced by `deploy.yml`'s build job on a tag push, beside
the Pages artifact, and uploaded with `gh release create`. The glue and the
wasm are the same files the live site serves, so one build is measured once.

**Element.**

```html
<script type="module" src="play/pkarena/pk-table.js"></script>
<pk-table seed="42" delay="1000" base="play/pkarena/">
  <img src="play/pkarena/table.png" alt="…">   <!-- kept until Deal; shown forever if wasm fails -->
</pk-table>
```

| Attribute | Meaning | Default |
|---|---|---|
| `base` | URL prefix for `pkarena0_web.js` and `_bg.wasm`, resolved against the document | the module's own directory |
| `seed` | `init_game(seed)`: seeds **which bots sit down**, not the cards — pkcore shuffles the deck from entropy, so no seed pins a deal (found building EPIC-56 Phase 2) | fresh per Deal |
| `css` | where `pk-table.css` is; only needed when it is not beside the module | beside the module |
| `delay` | ms between bot actions, as `main.js:199` | `1000` |
| `bots` | **reserved** for EPIC-54's `init_game_configured`; ignored with a console warning until then | `8` |

Behaviour the contract pins, each with a Playwright test upstream:

1. **Nothing happens until Deal.** Constructing the element fetches nothing.
   The light-DOM `<img>` stays; the element adds one **Deal** button under it.
2. **Each element its own engine.** Deal imports the glue as
   `pkarena0_web.js?instance=<n>` from `base` — the module cache keys on the
   full URL, so each element gets its own `thread_local!` state
   (`src/lib.rs:69`), the trick `main.js:321-322` already plays for Play
   and Arena — inits the wasm, calls `init_game`, replaces the `<img>` with
   the table, and keeps the module for the element's lifetime. The wasm
   bytes come from the HTTP cache the second time.
3. **Failure keeps the picture.** If the import or the init rejects, the
   `<img>` stays, the Deal button is disabled, and the status line says the
   table needs a served page (`file://`) or that the wasm did not load. No
   spinner outlives a failure.
4. **No other origin.** The module requests only `base`-relative URLs. No
   font, no CDN, no analytics. The test counts requests by origin and
   asserts one.
5. **Events.** `pk-table:ready` (with `version`), `pk-table:hand-over` (with
   the result JSON from `get_state`), `pk-table:error` (with a message). The
   book's script listens to none of them today; a chapter later may.
6. **Styles.** `pk-table.css` uses mdBook's variables when present
   (`--bg`, `--fg`, `--links`, `--sidebar-bg`) for the surround and falls
   back to its own; the felt stays green on every theme.
7. **Keyboard.** Deal is focusable first; the action row keeps focus across
   `render()`; `Escape` does nothing destructive. `aria-live="polite"` on the
   status line, as `www/index.html` has today.
8. **Version.** The badge reads `version()`; the test asserts it equals the
   tag being released.

What the embed drops from `www/index.html`, by name: the top bar and tabs,
Arena, Replay, the hand-log aside and YAML export, settings, theme and deck
toggles, the voice layer, the PWA manifest and icons, Google Fonts,
`localStorage`, and the URL hash. `createTable` (`table.js:111`) and
`makeCard` (`cards.js`) are reused as they are; the embed's controller is a
new file, not a trimmed `main.js`.

### `books/rust4failures/play/` — the pin and its tools

```
play/
  pkarena.lock      tag = "v0.2.x"\n[files]\n"pk-table.js" = "sha256:…" …
  fetch.sh          downloads pk-table-<tag>.tar.gz by the lock's tag into src/play/pkarena/, verifies MANIFEST.sha256, rewrites the lock's digests
  check.sh          sha256 of every file under src/play/pkarena/ against the lock; exit 1 on any difference or any extra/missing file
  shot.mjs          Playwright: serve the rendered book, Deal with the lock's seed, screenshot the table at 2× → src/play/pkarena/table.png
  e2e/table.spec.ts the proof (Phase 5)
```

`fetch.sh` is the only thing that writes under `src/play/pkarena/`; a reader
of the diff sees a tag change and a digest change together or not at all.
`check.sh` does not rebuild anything: the wasm is a release's bytes, and
rebuilding it would move with rustc, which is the reason EPIC-18 checked its
committed wasm "by what it draws" (`figures/build.sh:8-9`). Here the bytes are
the contract, so the bytes are checked.

The picture is a screenshot, not an SVG, by choice: pkarena0-web draws with
divs (`table.js:38`, the `el` helper), and EPIC-18 showed a 2× screenshot
survives paper at 244 ppi (M1's row). It is not byte-checked (screenshots
are not stable); `shot.mjs` regenerates it on demand and `check.sh` only
asserts it exists and is a PNG.

### `theme/table.js` and `theme/table.css` — the mount

```js
// Table (EPIC-19): turn the prelude's picture of the table into the table.
// The image is the embed. This script only adds to it, and gives up silently
// — script off, file://, import refused — leaving the picture paper gets.
(function () {
  "use strict";
  const root = typeof path_to_root === "string" ? path_to_root : "";
  const abs = (p) => new URL(root + p, document.baseURI).href;
  for (const img of document.querySelectorAll('img[src*="play/pkarena/table.png"]')) {
    const el = document.createElement("pk-table");
    el.setAttribute("base", abs("play/pkarena/"));
    if (img.dataset.seed) el.setAttribute("seed", img.dataset.seed);
    img.replaceWith(el);
    el.append(img);
    import(abs("play/pkarena/pk-table.js")).catch(() => el.replaceWith(img));
  }
})();
```

Twelve lines, the shape of `figures.js:7-12`. It belongs to the book's
`theme/`, as `step-meta.css` and `figures.js` do; bower injects nothing. The
seed rides on the image as `{ data-seed=42 }` only if mdBook's attribute
syntax carries it through the preprocessor; Phase 4 checks, and otherwise the
seed is a constant in the script.

Why not a directive, an iframe, or a bower feature:

- **Not a directive.** `<!-- bower table=… -->` would put an HTML-only widget
  in the kernel's grammar, next to steps that change trees. The picture
  renders on every target through code that exists (`publish.rs:815`,
  `:871`, `:569`); a key would buy a second way to do the same thing.
- **Not an iframe to the live site.** EPIC-18 measured M1: offline, "an empty
  frame" (C2, C4), and the book's page would depend on another deployment's
  uptime and layout. A reader offline is a real reader
  (`.okf/roadmap/reader-environments.md`).
- **Not a new bower feature.** Everything the mount needs is a file under
  `src/` and a line of `additional-js`. The one thing bower gets wrong today
  is the fingerprint, so that is the one thing bower changes.

### `site_fingerprint` over `theme/**` and `book.toml`

`bower/src/publish.rs:996`:

```rust
pub fn site_fingerprint(book: &BookSource, lock: &str, assets: &[AssetBytes]) -> String
```

gains the bytes of every file under `theme/` and of `book.toml`, in path
order, after the `src/` assets. `book_assets` (`:815`) is widened by a
sibling, `theme_assets(book_root)`, rather than taught a second root, so
`copy_assets` keeps copying only what a chapter can link. Consequence,
stated: every book with a `theme/` reports its site stale once after the
upgrade, and one `bower push` clears it. The sample book's `figures.js` and
`pk-elements.js` become visible to `bower status` for the first time.

---

## Work Items

### Phase 0 — Decisions and the contract

- [x] **0a.** License. pkarena0-web was `GPL-3.0-or-later` at v0.1.28; the
  bower workspace is `MIT OR Apache-2.0` (`Cargo.toml:10`). **Done
  18 October 2026:** pkarena0-web `v0.2.0` is `MIT OR Apache-2.0`
  (`Cargo.toml:8` at the tag; `LICENSE-MIT`, `LICENSE-APACHE`; CHANGELOG
  0.2.0). `fetch.sh` refuses a tarball whose license files are not those
  two. The vendored directory carries them and a `SOURCE` file naming the
  tag's URL.
- [x] **0b.** § Contract copied into pkarena0-web as
  `docs/EPIC-56_Embed_Build.md` (`ccb874e`, 18 October 2026), citing this
  file; `bots` reserved there and in its README.
- [ ] **0c.** Confirm the two chapters that mount the table:
  `prelude/ch00a-introduction.md` under "SPOILER ALERT" (line 111) and
  `prelude/ch00e-the_plan.md` in place of its line-45 `TODO`, once that
  chapter is listed. `print.html` then holds two live tables (rule 2);
  decide whether the second should instead stay a picture there.

### Phase 1 — The embed build (pkarena0-web, as EPIC-56 there)

- [x] **1a.** `www/js/embed/pk-table.js` (Shadow DOM, over `createTable`
  and `makeCard`, with `buttonsFor` lifted from `main.js` into
  `www/js/actions.js`); `www/css/pk-table.css`, no `@import`, no `url()`,
  system font stack. Shipped in v0.2.1 (`f90337c`).
- [x] **1b.** `tests/embed.spec.ts`: the eight rules plus a seed rule and a
  script-off run, ten green; `tests/bundle.spec.ts` five more on the
  artefact. The full pkarena0-web suite is 85.
- [x] **1c.** A separate `release.yml` (not `deploy.yml`): release build,
  `scripts/embed-bundle.mjs` (refuses tag ≠ crate version and wasm ≥
  2.3 MB), tarball, `gh release upload --clobber`.
- [x] **1d.** v0.2.1, 18 October 2026: `pk-table-v0.2.1.tar.gz`
  (714,101 bytes; wasm 2,164,759) on the release; run 39172102196.

### Phase 2 — The pin and its tools (book side, this repo)

- [x] **2a.** `books/rust4failures/play/pkarena.lock`, `fetch.sh`, `check.sh`
  as § Design. `fetch.sh` reads only the tag from the lock, downloads the
  release asset over plain https (no `gh`), verifies the tarball's own
  `MANIFEST.sha256` before a byte lands, refuses an unexpected file set or
  licenses other than MIT and Apache-2.0, replaces `src/play/pkarena/`
  wholesale, writes `SOURCE`, and rewrites `[files]` (eight entries; sorted
  with `LC_ALL=C` — the macOS locale sorts `_bg.wasm` before `.js`, which
  cost one refused run). `check.sh` compares every locked digest and flags
  a file in the directory the lock does not name. The `table.png` check
  joins it in Phase 4 with the picture.
- [x] **2b.** Root `Makefile`: `table-fetch` and `table-check` beside
  `failures:`, which now depends on `table-check` first. `table-shot`
  comes with the picture in Phase 4.
- [ ] **2c.** `bin/check-dependencies`: `node` already listed (`:21`);
  Playwright as optional joins it with `table-shot` (Phase 4), when there
  is a target that needs it. Phase 2's tools are `curl`, `tar`, `shasum`.
- [x] **2d.** Recorded 18 October 2026: `make table-fetch` → v0.2.1, eight
  files, lock rewritten. `make table-check` → `byte for byte (8 files)`,
  exit 0. One byte appended to the wasm → `pkarena0_web_bg.wasm differs
  from the lock (v0.2.1)`, exit 2. A stray file → named as not in the lock.
  `make table-fetch` again → green. Then `make failures` green with the
  check first: 10 chapters rendered, the eight files under
  `book/play/pkarena/`, 8 steps verified, `bower.lock` unchanged, status
  in sync.

### Phase 3 — The fingerprint (bower, proven on hello-playbook)

- [x] **3a.** `theme_assets(book_root)` beside `book_assets`
  (`publish.rs:815`); `site_assets` folds `book.toml` and `theme/**` after
  the `src/` assets, so `site_fingerprint` (`:996`) and its callers are
  unchanged. Tests, as built:
  `theme_assets__lists_theme_files_and_book_toml_in_order` (order, dotfiles
  skipped, `book_assets` untouched),
  `site_assets__a_theme_edit_changes_the_fingerprint`,
  `site_assets__a_book_toml_edit_changes_the_fingerprint`,
  `site_assets__a_book_without_theme_or_book_toml_is_unchanged`.
- [x] **3b.** Noted in `BACKLOG.md` (header, 18 October 2026) and
  `docs/TECHNICAL_DEBT.md` (a checked item beside the cover-drift one);
  EPIC-18's deferred bullet carries a closing pointer. Proven against the
  binary on 18 October 2026: `make book`, then `bower status` said
  `site in sync — 86 files`; one appended comment in
  `theme/figures.js` → `site STALE — rendered from 262dc04f…, book is now
  dddc722a…`; file restored → in sync. The one-time "stale" on each *live*
  site will show at the next `bower status` against it.
- [x] **3c.** `bower-spec.md` § 17 "Embedded apps: the picture is the
  embed" — the M3 rule, the `theme/` ownership, the fingerprint's reach, no
  new grammar.

### Phase 4 — The mount (*Rust for Failures*)

- [ ] **4a.** `make table-fetch` at the relicensed tag; commit
  `src/play/pkarena/` (seven files + `SOURCE`), `play/pkarena.lock`.
- [ ] **4b.** `theme/table.js`, `theme/table.css`; `book.toml` gains
  `additional-js = ["theme/table.js"]` and the CSS. Check whether
  `{ data-seed=… }` on the image survives `mdbook-bower`; else a constant.
- [ ] **4c.** `ch00a-introduction.md:111`: the sentence keeps its link and
  gains the mount below it with a caption naming
  `https://imperialbower.github.io/pkarena0-web/`. `ch00e-the_plan.md`:
  the `TODO` becomes the second mount or a cross-reference, per 0c.
- [ ] **4d.** `make table-shot` → `src/play/pkarena/table.png` at 2×, the
  lock's seed, hero cards visible.
- [ ] **4e.** `make failures`; `git diff --exit-code books/rust4failures/bower.lock`
  (the user runs it) — nothing reached the plan.

### Phase 5 — The proof

- [ ] **5a.** `play/e2e/table.spec.ts`: serve `target/rust4failures/book`
  (or the HTML output dir `make failures` writes) on localhost; open the
  prelude; press Deal; act until `pk-table:hand-over`; assert the badge
  says the lock's tag; assert every request's origin is localhost.
- [ ] **5b.** Script off (Playwright `javaScriptEnabled: false`): the
  picture and the link, no `pk-table` in the DOM. `file://`: same.
- [ ] **5c.** `make failures-epub failures-pdf`: the picture appears at the
  mount in both; `unzip -l` the epub shows `table.png` packed; the PDF page
  shows it (`pdftoppm` one page, eyeball, note the ppi).
- [ ] **5d.** § Measured: wasm raw and brotli, `pk-table.js` + CSS bytes,
  first-paint request count (must be zero for `play/`), time from Deal to
  the first bot action on the laptop.

### Phase 6 — Carriage, docs, backlog

- [ ] **6a.** `src/play/pkarena/LICENSE-MIT`, `LICENSE-APACHE` and `SOURCE`
  are in the vendored set (fetch.sh writes `SOURCE`); the book's credits (or
  the mount's caption) name the tag.
- [ ] **6b.** Flip the Status table; add the result to `BACKLOG.md`
  § Recently completed; close the EPIC-18 fingerprint bullet in both places.

---

## Test Plan

- `site_assets__a_theme_edit_changes_the_fingerprint` — one edit to
  `theme/table.js` changes `site_fingerprint`; `bower status` then reports
  `SiteDrift`.
- `site_assets__a_book_toml_edit_changes_the_fingerprint` — an
  `additional-js` edit is a stale site.
- `site_assets__a_book_without_theme_or_book_toml_is_unchanged` — a
  theme-less book keeps the fingerprint it had at `f4024d9`.
- `theme_assets__lists_theme_files_and_book_toml_in_order` — path order,
  dotfiles skipped, and `book_assets` (what paper copies) untouched.
- `embed.spec.ts` (upstream) — the eight contract rules, one `test` each.
- `table.spec.ts` (Phase 5) — a hand to showdown in the rendered book; one
  origin; the badge equals the lock's tag.
- `make table-check` — the drift test: green clean, red after one byte.
- `make failures` — the book builds, verifies, and `bower.lock` is unchanged
  with the table mounted.
- `make build` before and after — every generated SHA of both books
  unchanged.

## Key Files

| File | Role |
|---|---|
| pkarena0-web `docs/EPIC-56_Embed_Build.md` | The upstream EPIC; its phases are Phase 1 here |
| pkarena0-web `www/js/embed/pk-table.js`, `www/css/pk-table.css`, `www/js/actions.js` (new) | The embed; the action row lifted out of `main.js` |
| pkarena0-web `tests/embed.spec.ts` (new), `.github/workflows/deploy.yml` | Contract tests; the release tarball |
| `books/rust4failures/play/{pkarena.lock,fetch.sh,check.sh,shot.mjs}` (new) | Pin, fetch, drift check, the still |
| `books/rust4failures/play/e2e/table.spec.ts` (new) | The proof |
| `books/rust4failures/src/play/pkarena/` (new, vendored) | Seven files + `SOURCE` |
| `books/rust4failures/theme/table.js`, `table.css` (new) | The upgrade |
| `books/rust4failures/book.toml:18` | `additional-js`, `additional-css` |
| `books/rust4failures/src/prelude/ch00a-introduction.md:111` | First mount |
| `books/rust4failures/src/prelude/ch00e-the_plan.md:45` | Second mount or cross-reference |
| `bower/src/publish.rs:815`, `:1049` | `theme_assets`; `site_assets` folds it in |
| `Makefile:127-147` | `table-fetch`, `table-check`, `table-shot` |
| `bin/check-dependencies:21` | Playwright, optional |
| `bower-spec.md` | The one-screen section |

## Reuse (do NOT recreate)

- `bower/src/publish.rs:815-887` — `book_assets`, `copy_assets`: the
  vendored files reach every target through these. No asset list anywhere.
- `bower/src/publish.rs:569` — `rebase_asset_links` already fixes
  `play/pkarena/table.png` for the single-file targets.
- `books/hello-playbook/theme/figures.js:7-12`, `:33-34` — the page-relative
  `abs()` and the lazy `import()`; `table.js` is that shape.
- `books/hello-playbook/figures/build.sh`, `compare.sh`, `check-m7.mjs` —
  the fetch/check split and the "committed bytes vs. source" discipline.
- pkarena0-web `www/js/table.js:111` `createTable`, `www/js/cards.js`
  `makeCard` — the drawing; the embed's controller is new, the drawing is not.
- pkarena0-web `www/js/main.js:335` — the zero-delay test path; the embed's
  `delay` attribute generalises it.
- `docs/spikes/figures/m1-iframe/screenshot.mjs` — the 2× screenshot for
  paper.

## Compatibility

- **Preserves** every public type, the directive grammar, the lock format,
  every generated SHA of both books, chapters and steps of *Rust for
  Failures*, and the epub/PDF of `hello-playbook` byte for byte. **Adds**
  `theme_assets`, `theme/**` + `book.toml` bytes in `site_fingerprint`, three
  Make targets, `play/` and `src/play/` in one book, two theme files, one
  spec section. **Changes** every book's site fingerprint once (all three
  have a `theme/`). **Breaks** nothing a reader or a downstream book relies
  on.

## Dependencies

- **Blocks:** any later chapter that wants to deal a specific hand in the
  page (`seed`), and the "poker crate beside pkcore" EPIC-18 recommends,
  which would draw the same table for paper from data.
- **Built on:** EPIC-18 (the M3 rule, the asset fingerprint, the lazy
  wasm import, the M1 and M6 measurements that rule out an iframe and an
  engine in `hello-playbook`); EPIC-06 / EPIC-07 (the targets); EPIC-08 (the
  site branch the table is served from); EPIC-17 (the fingerprint-gap
  pattern).
- **Related:** pkarena0-web EPIC-54 (bot count — the reserved `bots`
  attribute); `bower-spec.md` § 15 (play cells: a Python surface for the
  *same* code, by another route; the two must not share a name);
  `.okf/roadmap/reader-environments.md` (why offline must degrade, not
  break); `docs/TECHNICAL_DEBT.md:236` (the fingerprint's grain).

## Verification

```bash
# bower: the fingerprint
cargo test -p bower --lib -- fingerprint__ theme_assets__ site_assets__
make                                   # the gate: fmt, build, test, lint, docs

# the pin
make table-check                       # green on a clean tree
printf '\0' >> books/rust4failures/src/play/pkarena/pkarena0_web_bg.wasm
make table-check; echo "exit $?"       # 1
# then: git checkout -- books/rust4failures/src/play/pkarena/   (the user runs it)

# the book, three targets, nothing reaching the plan
make failures failures-epub failures-pdf
git diff --exit-code books/rust4failures/bower.lock
# the HTML asks nothing of another origin for the table
grep -rlE "https?://" books/rust4failures/src/play/pkarena/ || echo "no URLs in the bundle"
ls -l books/rust4failures/src/play/pkarena/*.wasm
brotli -c -q 11 books/rust4failures/src/play/pkarena/pkarena0_web_bg.wasm | wc -c

# the proof
npx playwright test books/rust4failures/play/e2e/table.spec.ts

# nothing else moved
make build && git status --short books/   # empty
```

Exit criteria:

1. In the rendered HTML book served over `http`, a reader presses Deal in
   the prelude and plays one hand to showdown; the page made no request to
   any origin but its own; the badge shows the lock's tag.
2. With script off, or opened from `file://`, the same place shows the
   picture and the live URL and nothing else; no spinner, no empty box.
3. The epub packs `table.png` and shows it at the mount; the PDF shows it.
4. `make table-check` is green on a clean tree and red after one byte of
   the vendored wasm changes.
5. `cargo test -p bower --lib -- fingerprint__ theme_assets__ site_assets__`
   is green; editing `books/hello-playbook/theme/figures.js` makes
   `bower status` report the site stale.
6. `bower.lock` of *Rust for Failures*, and every SHA `make build` produces
   for both books, are unchanged. `make` is green.
7. § Measured holds the wasm's raw and brotli sizes, the script's bytes,
   and the first-paint request count for `play/` (zero).

---

## Measured

Filled by Phase 5. Until then, the release itself: `pk-table-v0.2.1.tar.gz`
holds a 2,164,759-byte wasm (484 KB brotli measured on the equivalent local
build), 18,442 bytes of glue, `pk-table.js` 33,422 and `pk-table.css`
13,418 — 46.8 KB for the pair against the 60 KB budget. Within budget before
the book's own work starts.

| | raw | brotli | note |
|---|---|---|---|
| `pkarena0_web_bg.wasm` | | | budget ≤ 2.3 MB / ≤ 600 KB |
| `pkarena0_web.js` | | | |
| `pk-table.js` + `pk-table.css` | | | budget ≤ 60 KB |
| `table.png` | | | 2×, the lock's seed |
| requests to `play/` before Deal | 0 | | the picture is an ordinary `<img>` |
| Deal → first bot action | | | laptop, warm cache |
