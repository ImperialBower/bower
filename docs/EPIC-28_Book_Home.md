# EPIC-28: The book's home, and the imprint (HOME)

## Summary

- **Builds:** a home page for a book, assembled from what bower already knows
  (cover, edition, downloads, contents, narration), and an *imprint*: one site
  holding many books behind a catalog page.
- **Why:** a published book opens on chapter 1. Nothing says what the book is,
  which edition this is, or where the epub is. And three books publish to
  three unrelated sites.
- **Shape:** a `home="…"` directive in an ordinary chapter, expanded by the
  preprocessor; a relocatable site; and an `imprint.toml` listing books,
  folded into a catalog.
- **Proves it:** `hello-playbook` opens on a home page (built). `bower imprint
  build` puts the three books under one root with a catalog, and each still
  publishes alone (planned).
- **Status:** Part A, the home page (Phases 0–3), shipped 11 November 2026 at
  `30c2d41`. Part B, the imprint (Phases 4–5), is planned.

Third of three, after [EPIC-26](EPIC-26_Section_Media.md) and
[EPIC-27](EPIC-27_Media_Hosting.md). Part A (the home page) needs neither.

---

## Actions

*Checked 17 November 2026 at `b6d9c2b`.*

Part A is closed. Part B is last in the build order
([`BACKLOG.md`](../BACKLOG.md) § Order and seams), **blocked on EPIC-27** for
the shared `[media]` table.

1. **Wait for EPIC-27 to merge.**
2. **Phase 4 (items 11–16).** `Imprint::load`, `catalog()`, `bower imprint
   build`, `status` and `push`, and `[media]` inheritance. Set each book's
   `MdBookRenderer::site_path` to its path under the imprint (corrigendum 5).
3. **Phase 5 (items 17–18).** `imprint.toml` for this workspace, `make
   imprint`, the README, and spec § 13 M4.
4. **Debt from Part A** ([`TECHNICAL_DEBT.md`](TECHNICAL_DEBT.md) § From
   EPIC-28 Part A): a home page can link a PDF that was never built, and
   suffix chapters list under the last part.

Open questions 2–6 are Part B's. None is decided.

---

## Context

### What a reader lands on today

`https://abstecker.github.io/hello-playbook` is mdBook's `index.html`: a
copy of the first chapter. The cover exists only in the epub and the PDF
(`compose_cover`, `bower/src/publish.rs:241`). The edition is a release tag.
The downloads are on a GitHub release page the book does not link to.

### What the spec already says

Spec § 13 (`bower-spec.md:606`) names this rung **M4 — the imprint**: every
book shares one workspace, so the imprint is that workspace's furniture: a
catalog page built by reading `books/`, shared configuration each book
inherits, and one command that rebuilds everything. Decision (2) of
5 September put all three books under `books/`. This EPIC is M4's reader-
facing half.

### The pieces that already exist

- **The book's identity.** `BookMeta` (`bower/src/publish.rs:110`): title,
  authors, language, cover. Read from `book.toml`, on purpose, so a title is
  written down once.
- **The edition and its files.** `[book] version`
  (`bower/src/config.rs:45`), `artifact_name`
  (`bower/src/publish.rs:787`), `plan_release` (`bower/src/push.rs:606`).
- **Parts and chapters.** `SUMMARY.md`, with parts (EPIC-17).
- **A directive the author places, expanded at render.** EPIC-12 plans
  `<!-- bower index="…" -->` the same way.
- **A site that is one folder.** `push_tree` (`bower/src/forge.rs:140`)
  publishes any directory as a branch, behind the `.bower-site` marker
  (`site_marker`, `bower/src/publish.rs:1172`).
- **Relative links.** mdBook's pages find their assets relative to
  themselves, and bower's own script tag does too
  (`bower/src/repl.rs:89`).

### What this EPIC does not do

- It does **not** add accounts, comments, search across books, or payment.
- It does **not** replace mdBook's theme. The home page is a chapter.
- It does **not** require an imprint. A book alone is still a whole site.
- It does **not** own editions. EPIC-16 does; the home page shows what
  `[book] version` and the release already say.

---

## Status

| Component | Status |
|---|---|
| **A.** `home="…"` directive and its four blocks | **Done** — `media` filled in by EPIC-26, 23 December 2026 |
| **A.** `BookMeta` gains `description`; cover inlined on the page | **Done** — corrigendum 3 |
| **A.** A relocatable site, asserted by a test | **Done** — one mdBook exception, corrigendum 5 |
| **A.** `hello-playbook` opens on a home page | **Done** |
| **B.** `imprint.toml` and `Imprint` | **Planned** |
| **B.** `catalog()`: the pure fold to a page | **Planned** |
| **B.** `bower imprint build` / `status` / `push` | **Planned** |
| **B.** Shared `[media]` inherited by an imprint's books | **Planned** |
| **B.** The three books under one root | **Planned** |

---

## Goals

- **A front door.** The first page says what the book is and what a reader
  can do with it: read, download, clone, listen.
- **Nothing written twice.** Every fact on the home page is derived from
  `book.toml`, `bower.toml`, `SUMMARY.md`, the lock or the media plan.
- **One render, two addresses.** The same site works at a domain root and
  under `/<book>/`.
- **Both shapes at once.** A book may publish alone, in an imprint, or both.
- **The imprint adds, never changes.** No book's plan, lock, repo or own
  site moves because it joined one.

## Scope

### Part A — the home page

1. **The chapter.** The author writes a chapter, lists it first in
   `SUMMARY.md` as a prefix chapter, and places home directives in it among
   their own prose.
2. **Four blocks**, each one directive:
   - `home="cover"`: the composed cover, the title, the authors, the
     description.
   - `home="editions"`: the current edition, with links to its epub and PDF
     on the release, and to the generated repository.
   - `home="contents"`: parts and chapters, with each chapter's step count.
   - `home="media"`: what is narrated, of how much, with a link to start
     listening (EPIC-26). Empty, and silent, for a book with no media.
3. **Paper.** The epub and the PDF have a cover and a contents of their own.
   A chapter that holds a home directive is HTML only.
4. **Relocatable.** No page in the rendered site links to the site by
   absolute URL. A test builds the sample book and checks.

### Part B — the imprint

5. **`imprint.toml`**, at the workspace root: a title, a description, a
   `site`, and a list of books by path, each with a slug.
6. **`bower imprint build -o <dir>`** renders each book's HTML into
   `<dir>/<slug>/` and writes `<dir>/index.html`, the catalog.
7. **The catalog.** One card per book: cover, title, authors, description,
   edition, and what it offers (repo, downloads, narration). Generated by
   bower from a template; the imprint may supply its own.
8. **`bower imprint status`**: each book's own status, and whether the
   composed site is stale.
9. **`bower imprint push`**: the composed directory to one destination,
   behind the same marker gate and dry run as a book's site.
10. **Shared media.** An imprint's `[media]` is the default for its books;
    a book's own table overrides it. Keys already begin with the book's
    name (EPIC-27), so one store serves all of them.

Not in scope: cross-book step links (the other half of M4), a shared
`bower.toml` starter, `bower publish --all`.

---

## Decisions

1. **A directive in a chapter, not a generated page.** The author decides
   where the cover goes and what is said around it. Bower fills in facts.
   EPIC-12's indices make the same choice, for the same reason.
2. **One key, four values.** `home` is the one annotation key this adds.
   The ideas doc's admission rule allows at most one.
3. **The home page is a chapter mdBook draws.** It gets the book's theme,
   sidebar, search and print rules for nothing. A separate HTML page would
   need all of them again.
4. **HTML only.** Paper has its own front matter, and "every target shows
   the same thing" (README § invariants) is about the book's content, not
   its doorway.
5. **Relocatable by test, not by configuration.** There is no `base_path`
   key. If every link is relative, the site works anywhere; the test is what
   keeps it true.
6. **`[book] site` stays the canonical address.** Commit trailers and paper
   links need one answer. A book in an imprint that sets no `site` of its
   own takes the imprint's `site` plus its slug.
7. **The imprint composes renders; it does not re-plan.** It calls the same
   `publish --target html` each book already has. Nothing about a book is
   computed differently inside an imprint.
8. **The catalog is a pure function.** `catalog(&[BookCard], template) ->
   String`, tested with no renderer installed, as `compose_cover` is.
9. **An imprint lists its books.** Spec § 13 says "built by reading
   `books/`". A list is one line per book and lets a draft stay out.
10. **One destination first: a site branch.** `push_tree` already publishes
    a folder behind a gate. A custom domain is a `CNAME` file in that
    folder. A bucket destination waits for a reason (open question 3).

---

## Domain map

| Domain concept | Code construct | Status |
|---|---|---|
| Who the book is | `BookMeta` `publish.rs:110` | 🟡 gains `description` |
| Its cover | `Cover`, `compose_cover` `publish.rs:153`, `:241` | 🟡 also a site asset |
| Its edition | `[book] version` `config.rs:45` | ✅ reuse |
| Its downloads | `artifact_name` `publish.rs:787`, `ReleasePush` `push.rs:133` | ✅ reuse |
| Its contents | `BookSource` chapters and `PartMark`s | ✅ reuse |
| What can be listened to | `MediaPlan`, `Narration` (EPIC-26) | ✅ reuse |
| A fact the author places | `home` directive, `HomeBlock` | 🔴 new |
| A site that is a folder | `push_tree` `forge.rs:140` | ✅ reuse |
| This site is this book's | `site_marker` `publish.rs:1172` | 🟡 an imprint's marker names the imprint |
| Many books, one site | `Imprint`, `imprint.toml` | 🔴 new |
| One book on the shelf | `BookCard` | 🔴 new |
| The shelf | `catalog()` | 🔴 new |

---

## Design

### The home chapter

```markdown
<!-- bower home="cover" -->

A Rust project foundation, taught as a book that builds its own repository.

<!-- bower home="editions" -->

<!-- bower home="media" -->

## What is in it

<!-- bower home="contents" -->
```

A `home` directive takes no fence and no other key. The kernel parses and
locates it and refuses it beside tree keys, as it does for a play cell. It
plans to nothing: no step, no lock line.

### Where the facts come from

| Block | Source |
|---|---|
| cover | `book.toml` `[book]`, `cover.svg` / `cover.png` |
| editions | `[book] version`, the repo's `assets` directory, `[repos.*] github`, the link templates |
| contents | `SUMMARY.md`, parts, `BookPlan` step counts per chapter |
| media | `media_plan`, `Narration` |

A block with nothing to show renders nothing. `home="editions"` on a book
with no `version` is not an error; it is a book with no editions.

### The imprint file

```toml
[imprint]
title = "ImperialBower"
description = "Books that build their own repositories."
site = "https://books.example.org"

[media]                       # default for every book below
host = "dir"
path = "/srv/media"
base = "https://media.example.org"

[[book]]
path = "books/hello-playbook"
slug = "hello-playbook"

[[book]]
path = "books/rust4failures"
slug = "rust-for-failures"
```

### The composed site

```text
<out>/
  index.html              the catalog
  .bower-site             names the imprint and its fingerprint
  hello-playbook/         that book's site, as it renders alone
  rust-for-failures/
```

The imprint's fingerprint is its file, its template, and each book's own
site fingerprint. A book edited is an imprint stale.

---

## Work Items

### Phase 0 — Prerequisites

- [x] **0a.** `make` green at the starting commit.
- [x] **0b.** Read mdBook's handling of prefix chapters and of `index.html`
  against a real build; record what it does in the corrigendum.

### Phase 1 — The home directive (A)

- [x] **1.** `Directive::home`, the four values, refusals beside tree keys.
- [x] **2.** `HomeBlock` located in the plan; planning to nothing, pinned by
  a lock-unchanged test.
- [x] **3.** `BookMeta::description`; the cover written as a site asset.

### Phase 2 — Rendering the four blocks (A)

- [x] **4.** `cover` and `editions`.
- [x] **5.** `contents`, with step counts.
- [x] **6.** `media`, empty without EPIC-26's plan.
- [x] **7.** The chapter dropped from epub and PDF.

### Phase 3 — Relocatable (A)

- [x] **8.** The test: no absolute self-link in the rendered sample book.
- [x] **9.** Fix what it finds.
- [x] **10.** `hello-playbook/src/home.md`, first in `SUMMARY.md`.

### Phase 4 — The imprint (B)

- [ ] **11.** `Imprint::load`, its refusals (a missing book, two books with
  one slug).
- [ ] **12.** `BookCard` and `catalog()`, with the built-in template.
- [ ] **13.** `bower imprint build`; the composed marker and fingerprint.
- [ ] **14.** `bower imprint status`.
- [ ] **15.** `bower imprint push`, dry run first, through `push_tree`.
- [ ] **16.** `[media]` inheritance.

### Phase 5 — The three books and docs

- [ ] **17.** `imprint.toml` for this workspace; `make imprint`,
  `ship-imprint`, `ship-imprint-execute`.
- [ ] **18.** README § Home and § Imprint; spec § 13 M4 marked as begun;
  `.okf/commands/imprint.md`.

---

## Test Plan

- `parse__home_key_is_read`; `plan__home_with_file_key_is_refused`.
- `plan__home_does_not_change_the_lock`.
- `home__editions_is_empty_without_a_version`.
- `home__contents_counts_steps_per_chapter`.
- `home__media_is_empty_without_sheets`.
- `render__home_chapter_is_not_in_the_epub`.
- `site__has_no_absolute_self_links` (ignored lane; real mdBook).
- `imprint__two_books_with_one_slug_are_refused`.
- `catalog__is_deterministic_and_escapes_titles`.
- `imprint_build__each_book_matches_its_own_render` (byte for byte).
- `imprint_status__an_edited_book_is_a_stale_imprint`.
- `imprint__a_books_own_media_table_wins`.

## Key Files

| File | Role |
|---|---|
| `bower-core/src/directive.rs` | the `home` key |
| `bower-core/src/plan.rs` | `HomeBlock` |
| `bower/src/home.rs` | the four renders (new) |
| `bower/src/imprint.rs` | `Imprint`, `BookCard`, `catalog`, build, status (new) |
| `bower/src/publish.rs` | `BookMeta::description`, cover as an asset |
| `bower/src/main.rs` | the `imprint` subcommand |
| `imprint.toml` | this workspace's imprint (new) |
| `books/hello-playbook/src/home.md` | the proof (new) |

## Reuse (do NOT recreate)

- `BookMeta`, `load_cover`, `compose_cover`
  (`bower/src/publish.rs:110`, `:192`, `:241`).
- `artifact_name` and `release_tag`
  (`bower/src/publish.rs:787`, `bower/src/push.rs:653`).
- `slug` (`bower/src/publish.rs:805`).
- `site_fingerprint`, `site_marker`, `site_drift`
  (`bower/src/publish.rs:1105`, `:1172`, `bower/src/status.rs:292`).
- `plan_site` and `push_tree` (`bower/src/push.rs:739`,
  `bower/src/forge.rs:140`).
- The play-cell pattern for a directive that plans to nothing.

## Compatibility

- **Preserves:** every book with no `home` directive, and every book's own
  site, whether or not an imprint lists it.
- **Adds:** one directive key, `HomeBlock`, `BookMeta::description`, an
  `imprint` subcommand, `imprint.toml`.
- **Breaks:** struct literals of `Directive` and `BookMeta` in tests gain a
  field.

## Dependencies

- **Blocks:** nothing.
- **Built on:** EPIC-06 and EPIC-08 (publish and the site), EPIC-17
  (parts). Part B's shared media needs EPIC-27. The `media` block needs
  EPIC-26 and is empty without it.
- **Related:** EPIC-16 (editions) will want the `editions` block to list
  more than one. EPIC-12 (back matter) is the same mechanism at the other
  end of the book. Idea C6 ("Bower Press, hosted") is what an imprint
  becomes if other authors' books join it.

### Alignment, 11 November 2026

From the ordering of EPIC-12 to 16 with EPIC-26 to 28
([`BACKLOG.md`](../BACKLOG.md) § Order and seams). The seam names S1–S5
are the backlog's.

- **Order:** Part A is first in the order. Part B is last, after
  EPIC-27.
- **S5, generated blocks:** Part A builds the substitution seam in
  `render::chapter` (`bower/src/render.rs:24`) that EPIC-12's `index=`,
  EPIC-16's errata chapter and EPIC-26's media index then reuse. Build it as
  a general block substitution, not one specific to `home=`.
- **Relocatable test:** it guards every link the later EPICs add. EPIC-26's
  listen links and EPIC-16's edition links go through `[book] site`
  (Decision 6), not a path assumed by the page.

## Risks and open questions

| # | Question |
|---|---|
| 1 | **Is the home page the site's `index.html`?** mdBook copies the first chapter there. If a prefix chapter counts as first, this is free; Phase 0b finds out. |
| 2 | **Whose theme is the catalog's?** It is not an mdBook page. A built-in template is plain; borrowing a book's theme ties the imprint to one book. |
| 3 | **A bucket as a site destination.** With media on a store (EPIC-27), the site could go there too. That is a sync with deletes, which `MediaHost` refuses on purpose. A second trait, or stay on a branch? |
| 4 | **A book in two places.** Published alone and in an imprint, which URL do search engines and the paper links prefer? Decision 6 picks; a `canonical` link in the other copy would say so to the web. |
| 5 | **The marker gate for an imprint.** The gate identifies a site by book name. An imprint's marker names the imprint; does a book's site ever need to be adopted into one? |
| 6 | **Is the imprint for other authors?** Ideas doc, Part F, question 7, unchanged. Nothing here decides it, and nothing here blocks it. |

## Corrigenda

Part A, 11 November 2026. What building it found that the plan did not say.

1. **Open question 1 is answered: yes.** mdBook 0.4.52 writes the first
   chapter of `SUMMARY.md` to `index.html`, and a prefix chapter counts. A
   home chapter listed first is the site's front door at no cost.
2. **The S5 seam is `Renders`, not a new one.** `Renders` already put a
   table's render in place of its bare fence (EPIC-21). It now also takes a
   render keyed by a *directive's* line, which replaces the directive and
   consumes nothing after it (`Renders::push_generated`). `Home::renders`
   fills it; EPIC-12's `index=` and EPIC-16's errata need nothing more.
3. **The cover is inlined, not written as an asset.** The mdBook
   preprocessor can add no file to the site, so the composed cover goes on
   the page as a `data:` URI. That works under plain `mdbook build` and
   under `bower publish` alike, and cannot break when the site moves. About
   150 KB of base64 on the sample book's front page.
4. **Downloads are named, not found.** The `editions` block links the files
   `bower publish` writes for this edition (`artifact_name(title, version,
   "epub"|"pdf")`) on the release of each repo that declares `assets`. It
   does not read `assets`: that directory is gitignored, and `make
   ship-hello` renders the HTML *before* the epub and PDF, so the page would
   depend on build order. A book that declares `assets` and never renders a
   PDF links one that 404s.
5. **One absolute self-link is mdBook's: `404.html`'s `<base href="/">`.**
   mdBook writes it from `[output.html] site-url` (default `/`), because a
   404 page is served for any missing path, at any depth. The relocatable
   test (`site_has_no_absolute_self_links` in `bower/tests/preprocessor.rs`,
   run by `make slow`) allows exactly that line. Under `/hello-playbook/` on GitHub Pages it already loads its
   CSS from the domain root — a defect that predates this EPIC. Part B's
   imprint must rewrite it per book, or each book sets `site-url`.
   *Fixed 15 November 2026:* `bower publish --target html` passes the path
   of `[book] site` to mdBook as `MDBOOK_OUTPUT__HTML__SITE_URL`
   (`MdBookRenderer::site_path`). `book.toml` stays relocatable; Part B sets
   `site_path` per book.
6. **The preprocessor never saw parts.** `mdbook::book_source` skipped
   `PartTitle` items, so inside `mdbook build` a book had no parts and the
   `contents` block listed none. It reads them now.
7. **Contents lists suffix chapters under the last part.** `BookSource`
   does not record `SUMMARY.md`'s `---` separator, so "Appendix: credits"
   sits under Part III in the `contents` block. mdBook's sidebar draws it
   apart. Left as is.

## Verification

```bash
make
make plan && git diff --stat books/hello-playbook/bower.lock   # no change
make book                  # the sample book opens on its home page
make slow                  # no absolute self-links
make imprint               # three books and a catalog under one root
make ship-imprint          # dry run
```

Exit criteria:

1. The published `hello-playbook` opens on a page showing its cover, its
   edition with working download links, its contents, and what is narrated.
2. Served from a subdirectory, every page, script and recording still loads.
3. `bower imprint build` produces one folder holding three books and a
   catalog, and each book's folder equals that book's own render.
4. Each book still builds, verifies and pushes alone, with the same SHAs.
5. `bower.lock` of every book is unchanged; `bower-core` still has zero
   dependencies.

---

*Grounded against `ImperialBower/bower` @ `e9c744d`, 10 November 2026.
Drafted from a conversation of the same day; see EPIC-26's footer for what
was decided there.*
