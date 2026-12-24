# EPIC-26: Section media — recordings bound to the book (MEDIA)

## Summary

- **Builds:** a media sheet per chapter that binds the author's recordings
  (narration, video) to a section or a step, with a start time. HTML gets a
  play button on each bound heading. `bower media` reports what is narrated,
  what is not, and what changed since it was recorded.
- **Why:** recordings are kept by hand beside the book and drift from it, the
  way example repos used to.
- **Shape:** the kernel learns what a section is and folds a chapter's sheet
  into a pure `MediaPlan`, with located errors. Timestamps are the author's.
  bower binds and hosts media; it never generates or decodes any.
- **Proves it:** `hello-playbook` chapter 1 plays from each heading. Edit one
  paragraph and `bower media` names that section as stale. No lock line, tag
  or SHA moves.
- **Status:** Built 23 December 2026, except the author's own recording (item 15).

This is the first of three. [EPIC-27](EPIC-27_Media_Hosting.md) moves the
files off the site and onto a media host. [EPIC-28](EPIC-28_Book_Home.md)
gives a book a home page and puts many books under one imprint.

---

## Actions

*Updated 23 December 2026, on a working tree at `db4b0e7`.*

Phases 0–4 and items 16–17 are built. One item is left, and only the author
can do it.

1. **Item 15: record `hello-playbook` chapter 1, read aloud.**

   ```bash
   cargo run -q -p bower -- --book books/hello-playbook media --init ch01-a-repo-that-builds
   # put the recording in books/hello-playbook/media/files/, then uncomment
   # and time the lines in books/hello-playbook/media/ch01-a-repo-that-builds.media
   make book serve-hello      # listen to each heading
   cargo run -q -p bower -- --book books/hello-playbook media --record
   git add -f books/hello-playbook/media/files/<the recording>
   ```

2. **Then the testkit's copy of the sample book needs the sheet.**
   `Fixture::hello_playbook` must `include_str!` it into `BookSource::media`, or
   `loader__matches_the_testkit_fixture_exactly` fails.
3. **Exit criterion 1 waits on item 15.** The other four are met.

Known limits are in [`TECHNICAL_DEBT.md`](TECHNICAL_DEBT.md) § From EPIC-26.

---

## Context

### What a book can carry today

- **Text and code**, checked: steps, expectations, recorded output.
- **Pictures**, by the rule of spec § 17 (`bower-spec.md:892`): an ordinary
  image, upgraded in the browser by the book's own script.
- **Two controls bower knows by name**: the `bowery` table (EPIC-21) and the
  REPL (EPIC-25).
- **Nothing for the ear or for moving pictures.** EPIC-10 (Voice) plans the
  narrator's script and stops before any audio exists.

### What is missing

A recording has three facts the book does not hold: which file it is, where
in that file a section starts, and what the section said on the day it was
recorded. The third is the one that goes stale silently.

### The pieces that already exist

- **Headings are already read.** `Block::heading_text`
  (`bower-core/src/block.rs:480`) and the scanner around it
  (`bower-core/src/block.rs:162-176`) track the heading above each block, to
  name steps. They skip fenced code. Nothing keeps the headings themselves.
- **A bower-owned script.** `Repl::SCRIPT` (`bower/src/repl.rs:31`) ships as
  a generated asset (`bower/src/repl.rs:174`) and is linked relative to the
  page (`bower/src/repl.rs:89`).
- **Fence and heading replacement per target.** `Renders`
  (`bower/src/render.rs:475`).
- **Files that are not chapters.** `BookLoader::with_assets`
  (`bower/src/loader.rs:173`) and `book_assets`
  (`bower/src/publish.rs:880`).
- **A change detector.** `digest` (`bower/src/publish.rs:1073`), FNV-1a,
  written out so the project carries no hashing dependency.
- **A record flag.** `bower verify --record` writes what was observed back
  into the book (EPIC-11).

### What this EPIC does not do

- It does **not** generate content. No text-to-speech, no rendered video, no
  forced alignment, no computed timestamps.
- It does **not** read media. Bower never opens an audio or video container;
  a file is bytes with a name.
- It does **not** upload anything. Until EPIC-27, a bound file travels with
  the site as an asset.
- It does **not** change `plan()`, `bower.lock`, any tree, tag or SHA.

---

## Status

| Component | Status |
|---|---|
| Kernel: `Section` and `sections()` over a chapter | **Done** |
| Kernel: the media sheet grammar, parser and writer, round-trip | **Done** |
| Kernel: `MediaPlan`, binding marks to sections and steps, located errors | **Done** |
| Kernel: `digest` promoted from `bower::publish`; section text digest | **Done** |
| `bower media`: the report, `--init`, `--record` | **Done** |
| HTML render: play buttons, one player per page, `media.js` | **Done** |
| epub / PDF render: a "listen" line linking to the hosted page | **Done** |
| `hello-playbook` chapter 1, narrated by the author | **Open** — item 15, the author's |

---

## Goals

- A recording is **bound to the book**: every mark names a section or a step
  that exists, or the build says which one does not.
- **Per-section playback.** A reader presses play on a heading and hears that
  section.
- **Drift is visible.** A section edited after it was recorded is named.
- **The author's hands stay on the content.** Bower stores what it is told
  and checks what it can.
- **A book without a sheet is unchanged.** Same lock, trees, SHAs and pages.

## Scope

1. **Section.** A heading in a chapter, outside any fence, of any level. Its
   id is the anchor mdBook gives that heading, so `#id` already works. Its
   text runs from the heading line to the line before the next heading.
2. **Media sheet.** One file per chapter, under the book's `media/`
   directory, mirroring `src/`: `src/ch01-a-repo-that-builds.md` has
   `media/ch01-a-repo-that-builds.media`. Line text, in `bower.lock`'s
   shape.
3. **Mark.** One line of a sheet: a kind (`audio` or `video`), an anchor (a
   section id, or `step:<id>`), a file, a start time, and optionally the
   digest of the section text it was recorded from.
4. **Files.** Under `media/files/`, named by the sheet. Git-ignored by
   convention; a small book may commit them.
5. **One file or many.** Marks in one chapter may share a file (a chapter
   read in one take) or each name their own (a section re-recorded alone).
   Both are the same sheet.
6. **`bower media`.** Prints, per chapter: sections narrated, unnarrated,
   stale and unstamped. Exits non-zero on stale. `--init <chapter>` writes a
   sheet with every section and no times. `--record` stamps each mark with
   its section's current digest.
7. **The page.** A bound heading gains a play button. One player sits at
   the foot of the page, follows the reader, and marks the playing section.
   A video mark renders a `<video>` at its anchor.
8. **Fallbacks.** With script off, the button is a plain link to the file at
   its start time (`#t=102`). The epub and the PDF print one line under the
   heading linking to that section of the hosted book, and nothing when the
   book declares no `site`.

Not in scope: captions authoring, chapter-level playlists across pages,
download-the-audiobook packaging, analytics.

---

## Decisions

1. **A sheet, not a directive in the chapter.** Timestamps are made after
   the prose, by someone working in an audio editor, and change on every
   re-record. In the chapter they would turn each re-record into a prose
   edit, move `site_fingerprint` (`bower/src/publish.rs:1105`), and mark the
   very section they describe as stale.
2. **"Mark" and "media sheet", not "cue".** EPIC-10 already calls its
   `<!-- voice … -->` directives cues. A mark says *where a recording is*;
   a voice cue says *how to perform*. Two words, so two EPICs can be read
   together.
3. **Line text, not TOML.** The kernel promises no format crate in any
   signature (`bower-core/src/lib.rs:13`). The sheet has `bower.lock`'s
   shape, as EPIC-14 chose for `.bower/steps`, with a `format 1` header.
4. **A separate fold, not part of `plan()`.** `media_plan(book, sheets)` is
   its own function. `plan()` never sees a sheet, so the lock cannot move
   because a chapter was read aloud. Parts set the precedent (EPIC-17).
5. **Section ids are mdBook's.** The reader's URL is the id, so the kernel
   must compute the same string. The rule is reimplemented in the kernel and
   pinned against a real mdBook build in the ignored preprocessor lane.
6. **The digest covers what a listener could hear.** The section's source
   text with directive comment lines removed
   (`Directive::is_directive_line`) and trailing whitespace trimmed. Code
   stays in: a narrator may describe it. A false "stale" costs one listen; a
   false "in sync" ships the wrong audio. The same trade `site_fingerprint`
   makes.
7. **`--record` is the author's signature.** Bower cannot hear. Stamping a
   mark means "I listened, and this recording says what the section says".
   A mark with no stamp is *unstamped*, reported, and not drift.
8. **Unnarrated is not an error.** A book is narrated a chapter at a time.
   Only a false mark fails the build: an unknown section, an unknown step, a
   duplicate, or times that go backwards within one file.
9. **Bower owns the player script.** Like the REPL, and unlike a figure
   (spec § 17): the control is the same in every book, and its markup is
   bower's to keep in step with the script.
10. **No feature flag.** The work adds no dependency. EPIC-25's corrigendum 4
    made the same call for the REPL.
11. **`digest` moves to the kernel.** Staleness is pure logic and belongs
    with `media_plan`. `bower::publish::digest` re-exports it; no caller
    changes.

---

## Domain map

| Domain concept | Code construct | Status |
|---|---|---|
| A heading above a block | `Block::heading` `block.rs:56` | ✅ reuse the scanner |
| A section of a chapter | `Section { id, title, level, loc, text }` | 🔴 new |
| A chapter's sections | `Chapter::sections()` | 🔴 new |
| A chapter's recordings | `MediaSheet`, `Mark` | 🔴 new |
| Where a mark points | `Anchor::{Section, Step}` | 🔴 new |
| The book's bound media | `MediaPlan`, `media_plan()` | 🔴 new |
| Did the words change | `digest` `publish.rs:1073` | 🟡 moves to `bower-core` |
| Recorded from this text | `Mark::text` | 🔴 new |
| Narrated / unnarrated / stale / unstamped | `Narration` | 🔴 new |
| The page swaps a heading for a control | `Renders` `render.rs:475` | 🟡 headings are new to it |
| A script bower ships | `Repl::SCRIPT` `repl.rs:31` | ✅ pattern to follow |

---

## Design

### The sheet

```text
# media/ch01-a-repo-that-builds.media — review and edit; `bower media --record` stamps it
format 1
audio a-repo-that-builds  file="ch01.m4a" at=0:00 text=9f3c2a1be07d5544
audio hi-jeffercodians    file="ch01.m4a" at=1:42 text=41d0c7aa90e2b6f1
video step:cargo-init     file="cargo-init.mp4" at=0:00 poster="cargo-init.jpg"
```

- `at` is `m:ss`, `h:mm:ss`, or either with `.mmm`.
- `text` is absent until `--record` writes it.
- `poster` and `captions` are optional and name files beside the media.
- Comment lines and blank lines are kept on rewrite.

### Kernel — `bower-core`

- `section.rs`: `Section`, `Chapter::sections()`, the id rule, and
  `Section::spoken()` (Decision 6).
- `media.rs`: `MediaSheet::parse`, `MediaSheet::text`, `Mark`, `Anchor`,
  `MediaPlan`, `media_plan(&BookSource, &BookPlan) -> Result<MediaPlan,
  Vec<BowerError>>`, and `Narration` per section.
- `BookSource` gains its sheets as `(path, text)` pairs, handed in by the
  loader the way assets are.
- `BowerError` gains `MediaParse`, `MediaUnknownSection`,
  `MediaUnknownStep`, `MediaDuplicate`, `MediaOutOfOrder`, `MediaBadTime`,
  each with a `Location` in the sheet. The enum is `#[non_exhaustive]`.

A mark's end is not written. The player stops at the next mark in the same
file, or at the file's end.

### CLI — `bower`

- `bower media` prints the report and exits non-zero on a stale mark or a
  kernel error.
- `bower media --init <chapter>` refuses to overwrite a sheet.
- `bower media --record` rewrites sheets through a temporary file and a
  rename, so an interrupted run leaves the old sheet whole. (The debt doc's
  worst open finding is `verify --record` writing in place.)
- `status` gains a media line: counts, and the stale sections by name.

### The page

- `Renders` gains a per-heading render: the button, with `data-file`,
  `data-at` and `data-end`.
- `media.js` ships as a generated asset, linked like `repl.js`.
- The player: play, pause, speed, a scrub bar, the section title. It scrolls
  nothing and never starts on its own. Position and speed are remembered in
  the browser, per book, and the page works without them.
- A URL of `#hi-jeffercodians` with `?play` starts there after one press.
- `print.html` shows no buttons.

### Where the files are

Until EPIC-27, a bound file is a render asset: copied into the site under
`media/`, so `make book` and any static host just work. EPIC-27 adds
`media_base`, after which the same markup points off-site and the files stop
travelling. The markup does not change between the two.

---

## Work Items

### Phase 0 — Prerequisites

- [x] **0a.** `make` is green at the starting commit.
- [x] **0b.** `media/files/` added to the sample book's `.gitignore`, with
  the one sample recording force-added (it is small and it is the proof).

### Phase 1 — Kernel: sections

- [x] **1.** `Section` and `Chapter::sections()`; fenced headings skipped.
- [x] **2.** The id rule, with duplicates numbered.
- [x] **3.** `digest` moved; `publish::digest` re-exports it.
- [x] **4.** `Section::spoken()` and its digest.

### Phase 2 — Kernel: sheets and the plan

- [x] **5.** `MediaSheet::parse` / `text`, round-trip, comments kept.
- [x] **6.** `media_plan`: binding, the six errors, `Narration`.
- [x] **7.** Testkit: fixtures for each error, a generator for valid sheets,
  and media added to the state coverage report.
- [x] **8.** `cargo test -p bower-core && make purity`.

### Phase 3 — CLI

- [x] **9.** Loader reads `media/**/*.media` into `BookSource`.
- [x] **10.** `bower media`, `--init`, `--record` (atomic write).
- [x] **11.** `status` media line.

### Phase 4 — Render

- [x] **12.** Heading render in HTML; `media.js`; asset wiring.
- [x] **13.** The paper line in epub and PDF.
- [x] **14.** Bound files as render assets when no `media_base` is set.

### Phase 5 — The sample book and docs

- [ ] **15.** **Author:** record chapter 1 of `hello-playbook`, mark its
  sections, `--record`. This is the one item code cannot do.
- [x] **16.** A scripted browser check in `make slow`, or a note in the
  corrigendum saying it was checked by hand (EPIC-25 corrigendum 10).
- [x] **17.** README § Media; spec § 18; `.okf/model/media.md`.

---

## Test Plan

Kernel:

- `sections__headings_in_a_fence_are_not_sections`.
- `sections__duplicate_titles_get_numbered_ids`.
- `sections__text_ends_at_the_next_heading_of_any_level`.
- `spoken__a_directive_edit_is_not_a_spoken_change`.
- `spoken__a_code_edit_is_a_spoken_change`.
- `sheet__round_trips_with_comments`.
- `sheet__bad_time_is_located`.
- `media_plan__unknown_section_is_refused_at_its_line`.
- `media_plan__unknown_step_is_refused`.
- `media_plan__times_must_increase_within_one_file`.
- `media_plan__two_files_in_one_chapter_are_legal`.
- `media_plan__a_book_without_sheets_plans_empty`.
- `narration__edited_section_is_stale_and_its_neighbours_are_not`.
- Property: a generated valid sheet always plans, and `plan()` of the same
  book is byte-identical with and without it.

`bower`:

- `record__stamps_every_mark_and_is_a_no_op_twice`.
- `record__an_interrupted_write_leaves_the_old_sheet`.
- `init__lists_every_section_and_refuses_to_overwrite`.
- `render__bound_heading_gets_a_button_in_html`.
- `render__bound_heading_gets_a_link_line_in_epub`.
- `render__book_without_sheets_is_byte_identical`.
- Ignored lane: section ids match a real mdBook build of the sample book.

## Key Files

| File | Role |
|---|---|
| `bower-core/src/section.rs` | sections, ids, spoken text (new) |
| `bower-core/src/media.rs` | sheets, marks, `media_plan` (new) |
| `bower-core/src/lib.rs` | six error variants, `digest` |
| `bower/src/loader.rs` | reading sheets |
| `bower/src/media.rs` | the command, record, render (new) |
| `bower/src/media.js` | the player (new) |
| `bower/src/render.rs` | heading renders |
| `bower/src/status.rs` | the media line |
| `books/hello-playbook/media/` | the proof |

## Reuse (do NOT recreate)

- The heading scanner and its fence tracking
  (`bower-core/src/block.rs:162-176`, `:480`).
- `Renders` and the REPL's asset and script wiring
  (`bower/src/render.rs:475`, `bower/src/repl.rs:31,89,174`).
- `digest` (`bower/src/publish.rs:1073`).
- `BookLoader::with_assets` (`bower/src/loader.rs:173`) for files that are
  not chapters.
- The lesson of `verify --record` (debt doc, deep review): write the whole
  file, through a rename.

## Compatibility

- **Preserves:** every book without a `media/` directory. Same lock, trees,
  SHAs, pages, and site fingerprint.
- **Adds:** two kernel modules, six error variants, a `media` subcommand, a
  generated script, a `media/` convention.
- **Moves:** `digest`, re-exported from its old path.
- **Site fingerprint:** sheets and bound files join it once a book has any.
  A re-record is a stale site, which is correct.

## Dependencies

- **Blocks:** EPIC-27 (hosting), EPIC-28's media block on the home page.
- **Built on:** EPIC-03 (preprocessor), EPIC-06 (render plan), EPIC-25
  (a bower-owned script and control).
- **Related:** EPIC-10 (Voice): its breakdown estimates a chapter's running
  time; a sheet holds the real one. EPIC-12 (back matter): a media index is
  a natural fourth index. EPIC-16 (editions): a frozen edition must keep the
  recordings it shipped with, which EPIC-27's content-addressed keys allow.

### Alignment, 11 November 2026

From the ordering of EPIC-12 to 16 with EPIC-26 to 28
([`BACKLOG.md`](../BACKLOG.md) § Order and seams). The seam names S1–S5
are the backlog's.

- **Order:** fourth. It is independent of the reader track and can run
  beside EPIC-12 and 13.
- **S1, `digest`:** EPIC-16 plans the same promotion of `publish.rs`'s
  `digest`. It happens once, here, and EPIC-16 reuses it.
- **S2, the listen link:** the epub and PDF "listen" line links a living
  page from files EPIC-16 will freeze. Build the link in one function, so
  that EPIC-16 can scope it later to an edition URL or to EPIC-27's key. That
  choice is EPIC-16's.
- **S3, page scripts:** `media.js` follows `repl.js` (`bower/src/repl.rs:31`).
  EPIC-15's scrubber is aligned to the same convention.
- **S4, one line format:** this EPIC ships first of the four line-oriented
  files (`.bower/steps`, `EditionManifest` and `media.lock` are the others),
  so the sheet's `format 1` header and parse rules are written here as the
  shared convention, not borrowed from an unbuilt EPIC-14.
- **S5, generated blocks:** a media index, if built, is a fourth EPIC-12
  index and goes through the same `render::chapter` seam.

## Risks and open questions

| # | Question |
|---|---|
| 1 | **Does code count as spoken?** Decision 6 says yes. A book whose narrator skips listings will see stale marks on every refactor. A per-book `spoken = "prose"` key is the escape; wait for the first narrated chapter to say. **Open.** |
| 2 | **A heading renamed is a section lost.** The id is derived from the title, so a rename orphans the mark, and the error says "unknown section". Should the report suggest the nearest id? mdBook's `{#id}` attribute would let an author pin one; does the kernel honour it? **Decided:** `{#id}` is honoured, and the error lists every section id the chapter has. |
| 3 | **Importing marks.** Editors export label tracks and chapter lists. An importer saves typing and is not content generation. Which format first, and is it this EPIC's? **Open**, and not this EPIC's. |
| 4 | **Captions.** A narrated section has its own text as a transcript. A video does not. Should `bower media` report a video with no `captions`? **Decided:** yes, as a note that never fails. |
| 5 | **The start of a chapter.** Text before the first heading belongs to no section. Mark it with the chapter's own H1, or allow an anchor of `top`? **Decided:** mark the H1. A step above the first heading is stamped against that opening text. |
| 6 | **Reading the file's length.** Checking `at` against the duration means opening a container, which § *What this EPIC does not do* refuses. An optional `ffprobe` check, like the font check, is the lean. **Open.** |

## Corrigenda

Where the build differs from the text above, 23 December 2026.

1. **`media_plan()` is `MediaPlan::resolve()`**, and `digest` is `Digest::of`:
   the project has no free functions. `Publish::digest` still works.
2. **The sheet follows `.bower/steps`, not the other way round.** EPIC-14
   shipped first, so the sheet reuses `Manifest`'s field reader.
3. **`spoken()` drops blank lines too.** Removing a directive leaves a blank
   line behind, which nobody hears.
4. **`--init` comments its lines out.** A line with no `at=` is an error, so a
   sheet of untimed marks would have broken the book it was written for.
5. **A sheet for no chapter is refused** (`MediaParse`): a renamed chapter
   must not lose its recordings without a word.
6. **`status` reports a stale recording and does not fail for it.** It fails
   for what bower can rebuild. `bower media` is the gate.
7. **`publish --target html` refuses a mark whose file is missing;**
   `bower media` only notes it, since recordings are git-ignored.
8. **The `.gitignore` rule is in the root file**, as every `books/*/` rule is.
9. **The browser check is in `make hello-e2e`** (which `slow.yml` runs), not
   `make slow`: that is where Playwright lives. It publishes its own small
   narrated book, `e2e/media-book/`, with generated tones, so it does not wait
   for item 15 and no fake narration is in the sample book.
10. **A link's fallback carries the end too:** `#t=102,161`.

## Verification

```bash
make                       # fmt, build, test, lint, docs, purity
make plan && git diff --stat books/hello-playbook/bower.lock   # no change
cargo run -p bower -- --book books/hello-playbook media        # the report
make book                  # chapter 1: play from each heading
make slow                  # section ids against real mdBook
```

Exit criteria:

1. A reader of the published `hello-playbook` presses play on a chapter 1
   heading and hears that section, from a recording the author made.
2. Editing one paragraph makes `bower media` name exactly that section.
3. A mark naming a section that does not exist fails the build at the
   sheet's line.
4. The epub and the PDF link each narrated section to the hosted page.
5. `bower.lock` and every SHA are unchanged; `bower-core` still has zero
   dependencies.

---

*Grounded against `ImperialBower/bower` @ `e9c744d` ("docs: backlog refresh
after EPIC-24 and EPIC-25"), 10 November 2026. Drafted from a conversation
of the same day. Decided there: no generated content, only hosting; open
access now, gating possible later; single-book sites and an imprint both;
per-section playback.*
