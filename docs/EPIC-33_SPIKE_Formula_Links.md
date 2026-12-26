# EPIC-33: Formula links — ways to tie a term in a formula to its part of a figure and its lines of code, read three times (SPIKE)

## Summary

- **Builds:** a gallery in `hello-playbook` of seven ways to link a term in
  a formula to the part of a figure it measures and to the lines of code
  that compute it, and to make a number in the formula follow either. Each
  is rendered to HTML, epub and PDF and scored on one card.
- **Why:** two books need it. The theory book's first rule is that the
  graphic is the formula (`theory-book-concept.md` § 2), and *Rust for
  Failures* sets out to combine the code and the math. The obvious way, a
  KaTeX tag typed in the math, was measured: it works in HTML only with a
  setting that is off by default, shows as a red error without failing the
  build when that setting is off, and reaches the epub as raw TeX.
- **Shape:** one fixture (the regret-matching formula beside regret bars for
  rock-paper-scissors), a `terms` module in the `bower` crate behind a
  default-on feature, `theme/terms.js` in the book, and a path-filtered CI
  lane. The kernel never sees a term.
- **Proves it:** "Appendix: the formula and the picture" renders in all
  three targets; every scorecard cell is measured or says why it cannot be;
  renaming a part in the figure makes `bower verify` fail, naming chapter
  and line.
- **Status:** Planned, filed 25 December 2026. Nothing built. Several cells
  were measured while drafting (§ Measured).

---

## Actions

*Checked 25 December 2026 at bower `8c73f57`.*

1. **Re-take § Measured on pandoc 3.13 and with typst.** The drafting
   sandbox had pandoc 3.1.3 and no typst. The colour rows may well change.
2. **Phase 0, the fixture and the harness.**
3. **Phases 1–6** measure one method each. **Phase 7** fills the scorecard
   and makes the call.

Open questions 1–5 are answered by measuring. Question 6 needs the figures
crate.

---

## Context

### Where a formula goes in bower

`DESIGN_Math.md` settled the route: `mdbook-katex` renders `$…$` at build
time for HTML, and pandoc reads the same delimiters for the epub and the
PDF. It also named a gap: bad math does not fail the build
(`DESIGN_Math.md` § "Bad math does not fail the build").

### Measured, 25 December 2026

Through bower's own HTML route unless a row says otherwise: bower `8c73f57`,
mdbook 0.5.4, mdbook-katex 0.10.0 (which bundles KaTeX 0.16.4, by the
`katex` crate 0.4.6's `KATEX-VERSION`). **pandoc 3.1.3, where the repo uses
3.13.** No typst.

| # | What was tried | Result |
|---|---|---|
| 1 | `$\htmlClass{t-regret}{R^T(I,a)}$`, `mdbook-katex` defaults | `publish --target html` exits 0. The command is shown in the error colour (`#cc0000`). No class on the page |
| 2 | The same, with `trust = true` under `[preprocessor.katex]` | Exits 0. `<span class="enclosing t-regret">` wraps the term |
| 3 | A macro per term in `theme/macros.txt`: `\tPos:{\htmlClass{t-pos}{#1}}` | Works with `trust = true`: `enclosing t-pos` on the page |
| 4 | `$\htmlId{v-bet}{0.33}$`, `trust = true` | `<span class="enclosing" id="v-bet">` holding the digits |
| 5 | Rows 1, 3 and 4 through `publish --target epub` | Exits 0, prints no warning. The page shows raw TeX, dollar signs included |
| 6 | pandoc alone on `\htmlClass` | `Could not convert TeX math … unexpected control sequence \htmlClass`, for epub, MathML and Typst |
| 7 | pandoc alone, `\newcommand{\tRegret}[1]{#1}` at the top of the file | The macro expands: Typst math is written, and `--mathml` reports no failure |
| 8 | pandoc alone, `\color`, `\textcolor`, `\mathcolor` | All three: `Could not convert`. *Re-measure on 3.13* |
| 9 | KaTeX 0.19.2 in node, `strict: 'error'` | Refuses the HTML commands: "HTML extension is disabled on strict mode" |
| 10 | KaTeX 0.19.2 in node, a `trust` function naming only the three HTML commands | Works |
| 11 | A display formula holding a command KaTeX does not know (`\fraext{…}`) | `publish --target html` exits 0. The whole block is left on the page as raw `$$ … $$` text. The epub also exits 0 |

Row 11 is not invented. It is `books/rust4failures/src/FOOTNOTES.md:187` at
`8c73f57`: `\fraext{2 598 960}`, where the lines above it show
`\frac{…}{…} = \text{…}` was meant.

Three things follow.

- **`trust` is all or nothing here.** `mdbook-katex` exposes one boolean
  (`src/cfg.rs:27`, passed on at `src/render/cfg.rs:50`). KaTeX's `trust`
  also governs `\href`, `\url`, `\includegraphics` and `\htmlStyle`, so
  `true` turns those on for the whole book. KaTeX itself can trust by
  command (row 10); `mdbook-katex` cannot ask it to.
- **Bad math is silent, in two ways.** Row 1 exits 0 with a red formula;
  row 11 exits 0 with the source on the page. It is the gap
  `DESIGN_Math.md` named, and a book in the repository has it today.
- **A typed tag cannot reach paper.** Rows 5 and 6. A macro can (row 7),
  because pandoc expands `\newcommand` before it reads the math, and bower
  renders each chapter per target before pandoc sees it
  (`Renders::chapter`, `bower/src/render.rs:38`).

### The patterns this spike stands on

**EPIC-18, figures.** The image link is the figure, and a script the book
owns layers interaction on in HTML (`books/hello-playbook/theme/figures.js`).
The recommendation was M3, an authored SVG, for the sample book, and M7, a
drawing crate, for the poker books. This spike uses M3: the figures crate
does not exist yet.

**EPIC-21, the `bowery` block.** The `bower` crate finds a fence, checks it
before rendering, and substitutes a replacement per target. A table's SVG
already carries its meaning in `data-` attributes (`data-card`, `data-seat`,
`data-moment`; `bowery/tests/e2e/helpers.ts`). A term's part of a figure is
marked the same way: `data-term="regret"`.

**EPIC-23, Sage.** A gallery of methods, one scorecard, and the rule that an
off-book method is a result, not an omission. That EPIC is Planned and not
built; nothing here depends on it.

**Regions and recorded outputs.** A file that grows across chapters is
edited by named region (`region="greet"`, spec § "Mechanism 2 — named
regions"), and the kernel knows each displayed span's lines
(`BlockDisplay::ranges`, `bower-core/src/display.rs:53-61`). A rendered
block carries `data-file` and `data-lines` (`bower/src/render.rs:445`). What
a step's code prints is recorded and judged (`output="run"`, EPIC-11). So
"the lines that compute this term" and "the number this code prints" are
both things bower can already name.

### What this EPIC does not do

- **No change to `bower-core`.** The plan, the lock and every step SHA are
  unchanged, and a test asserts it.
- **No figures crate.** One authored SVG stands in for it.
- **No shared session.** A number slot follows one figure on one page.
- **No typesetting engine of bower's own**, and no fork of `mdbook-katex`.
  If the answer needs a per-command `trust`, the spike says so and names the
  upstream change.
- **No book but `hello-playbook`.** *Rust for Failures* is one of the two
  reasons for this EPIC, and its Cards chapter (`ch02-cards.md`, the
  permutation and combination formulas) is the first place the result would
  be used. It is not a work item, an exit criterion or a status row.

---

## Status

| Component | Status |
|---|---|
| Phase 0 — Fixture, harness, § Measured re-taken | Partly measured |
| Phase 1 — L1 the typed tag, and L5 the legend | Planned |
| Phase 2 — L2 a macro per term, defined twice | Planned |
| Phase 3 — L3 colour on paper | Planned |
| Phase 4 — L4 bower strips the tag | Planned |
| Phase 5 — L6 number slots, `theme/terms.js` | Planned |
| Phase 6 — L7 off-book: KaTeX in the browser | Planned |
| Phase 7 — The check, the scorecard, the call | Planned |

---

## Goals

- Let the HTML reader **point at a term and see its part of the picture
  and its lines of code**, and the reverse, without the epub, the PDF,
  `file://` or a script-off reader losing the formula.
- Make a **link a thing the build checks**: a term with nothing to link to,
  or a part with no term, fails `bower verify` with a chapter and a line.
- Let a **number in a formula be one the step's code printed**.
- Make a **formula that did not typeset** fail the build.
- Keep the **source one text**: the same chapter for every target.
- Say what **paper gets** in place of hover.

## Scope

### The Things

| Thing | What it is |
|---|---|
| **Term** | A named piece of a formula: `regret`, `pos`, `total`. |
| **Part** | A piece of a figure marked `data-term="<name>"`. |
| **Span** | A named region of a step's code, shown in the chapter. |
| **Link** | A term and a part, or a term and a span, with the same name in the same chapter. |
| **Slot** | A number in a formula with an id, which a script may rewrite. On paper it is the number as recorded. |
| **Definitions** | The book's one list of terms. It makes the `mdbook-katex` macro file and the pandoc preamble. |

### The methods

| | Method | In the chapter |
|---|---|---|
| L1 | The typed tag | `\htmlClass{t-regret}{R}` |
| L2 | A macro per term, defined twice | `\tRegret{R}`; HTML defines it as the tag, paper as `#1` |
| L3 | L2 with colour on paper | Paper defines it as coloured `#1`; the part prints in the same colour |
| L4 | bower strips the tag | L1's source; bower removes the wrapper before pandoc |
| L5 | The legend | No tag. The figure labels its parts with the same symbols |
| L6 | Number slots | `\htmlId{v-bet}{0.33}`, or a macro for it; `terms.js` rewrites the digits |
| L7 | KaTeX in the browser (off-book) | The page re-renders the formula as the figure moves |

### The fixture

One formula, regret matching, with three terms:

```latex
\sigma^{T+1}(I,a) = \frac{R^{T,+}(I,a)}{\sum_{b} R^{T,+}(I,b)}
```

One figure: three regret bars and three strategy bars for
rock-paper-scissors, an authored SVG with a few states, by EPIC-18's M3.
The theory book plays that game with cards, as the three-card cycle
(`theory-book-concept.md` § 3); the figure's three bars are J, Q and K.

A second formula for the code link, the one *Rust for Failures* already
prints:

```latex
\binom{n}{r} = \frac{n!}{r!\,(n-r)!}
```

beside a step that adds a `choose` region to the sample crate and a test
that prints the value for 52 and 5. Three terms (`n`, `r`, `choose`) and
one slot (2,598,960).

### The criteria

| # | Criterion |
|---|---|
| C1 | HTML: pointing at a term lights its part, and the reverse |
| C2 | epub: the formula is typeset, with no raw TeX |
| C3 | PDF: the same |
| C4 | Script off, and `file://`: the correct static formula |
| C5 | A wrong term name fails the build with a chapter and a line |
| C6 | What the author types per tagged term, and to add a new term |
| C7 | Keyboard and screen reader: the term takes focus and has a name |
| C8 | The dark theme (`ayu`) |
| C9 | Bytes added to the page |
| C10 | What else the method's settings turn on (`trust`) |
| C11 | Paper carries the link somehow |
| C12 | A number in the formula follows the figure |
| C13 | A term links to the lines of code that compute it, at its step's tag |
| C14 | A slot's number is one the step's code printed, and drift fails `verify` |

### Rules

- Every cell is measured or says why it cannot be.
- A method that needs a setting names the setting and what else it allows.
- The kernel's purity (`make purity`) is untouched by every method.

---

## Design

### `bower/src/terms.rs` (feature `terms`, default on)

- **Find.** Read the book's definitions. Scan each chapter's math for term
  macros and each of its figures for `data-term`. Read the chapter's
  regions and their line ranges from the plan; the kernel is not changed.
- **Check.** `TermUndefined` (a macro the definitions do not have),
  `TermUnlinked` (a term with neither a part nor a span in its chapter),
  `PartOrphan` (a part with no term). Each carries a chapter and a line.
- **Render.** For the pandoc targets, put the paper definitions before the
  chapter as `\newcommand` lines (row 7). For HTML, write the
  `mdbook-katex` macro file from the same definitions.
- **Typeset check.** After an HTML render, fail if a page holds KaTeX's
  error colour (row 1) or an unrendered `$$` or `$` formula (row 11), and
  name the chapter and line the formula came from.
- **Slots.** A slot may name a recorded output of its step
  (`output="run"`). The number on the page is then the recording, and it
  drifts and fails `verify` the way any output does.

`run_verify` and `run_publish` call it where they call the tables
(`Tables::check`, `bower/src/main.rs:1444` onward). Without the feature the
macros are left alone, which is what `make minimal` checks.

### `theme/terms.js`

On pointer or focus entering `.t-<name>`, mark every `[data-term="<name>"]`
in the same section and the lines of the span of that name in the chapter's
code blocks (by their `data-lines`), and the reverse. One tab stop per formula with arrow
keys inside, as EPIC-18's recommendation asks of figures. For L6, listen for
the figure's state change and rewrite each slot's digits.

### Per method

- **L1.** `trust = true`, nothing else. Measures C10 and what paper shows.
- **L2.** The definitions make both files. Measures C2, C3, C6.
- **L3.** Paper's definition adds colour. Blocked on row 8's re-measure: if
  pandoc 3.13 still cannot read a colour command in math, measure a Typst
  show rule or record the method as not working.
- **L4.** A brace matcher in `terms.rs` removes `\htmlClass{…}{` and its
  closing brace for the pandoc targets.
- **L5.** No code. The baseline every other method is compared with.
- **L6.** Slots in HTML; paper prints the number as typed.
- **L7.** Ship `katex.js`; measure C4 and C9.

---

## Work Items

### Phase 0 — Harness

- 0a. Re-take § Measured with pandoc 3.13 and typst; record the versions.
- 0b. The fixture: the formula, the SVG and its states, under
  `books/hello-playbook/src/figures/terms/`.
- 0c. `make terms` and `make terms-check`; a `terms.yml` lane that runs when
  the fixture or `terms.rs` changes.
- 0d. `[preprocessor.katex]` in `hello-playbook`'s `book.toml`. Today only
  `rust4failures` has it.
- 0e. The code fixture: a step with a `choose` region and a test whose
  output is recorded.

### Phase 1 — L1 and L5

- 1a. L5 in the appendix, all three targets.
- 1b. L1 with `trust = true`; record what the epub and the PDF show.
- 1c. List what `trust = true` turns on, by trying each command.

### Phase 2 — L2

- 2a. The definitions file and its two outputs.
- 2b. `terms.rs`: find, render.
- 2c. Three targets; C2, C3, C6.

### Phase 3 — L3

- 3a. Colour in math through pandoc 3.13 to MathML and to Typst.
- 3b. The part's print colour from the same definitions.

### Phase 4 — L4

- 4a. The brace matcher, with a property test over nested braces.
- 4b. Three targets.

### Phase 5 — L6

- 5a. `theme/terms.js`: links, then slots.
- 5b. Keyboard path and names (C7); `ayu` (C8).
- 5c. A Playwright check in `hello-e2e`'s shape: point at the term, read the
  part's state; move the figure, read the slot.
- 5d. The code link: point at `\tChoose`, read the marked lines; C13.
- 5e. A slot bound to a recorded output; change the recording and `verify`
  fails; C14.

### Phase 6 — L7

- 6a. One page that ships `katex.js`; C4, C9.

### Phase 7 — The call

- 7a. `terms.rs`: the three errors and the typeset check.
- 7b. The scorecard; § Recommendation.
- 7c. `BACKLOG.md`, `README.md`, `DESIGN_Math.md` (the gap it named, closed
  or not).

---

## Test Plan

- Rename one `data-term` in the fixture: `bower verify` exits 1 with
  `TermUnlinked` and `PartOrphan`, each with a chapter and a line.
- Remove `trust = true`: the typeset check fails the HTML render.
- Put `\fraext{1}` in a formula: the typeset check fails the HTML render and
  names the chapter and line.
- Rename the `choose` region: `bower verify` exits 1 with `TermUnlinked`.
- `hello-playbook`'s `bower.lock` and every SHA are byte-identical with the
  feature on and off.
- `make minimal` builds with the feature off and leaves the macros alone.
- The epub and the PDF of the appendix hold no `\htmlClass`, no `\t` macro
  name and no dollar sign in the formula's place.
- The Playwright check passes from `http://` and the static formula is
  correct from `file://`.

## Key Files

| File | Change |
|---|---|
| `bower/src/terms.rs`, `terms_off.rs` | New |
| `bower/src/main.rs` | `run_verify`, `run_publish` call it |
| `bower/src/render.rs` | The paper preamble, per target |
| `bower/Cargo.toml` | Feature `terms` |
| `books/hello-playbook/book.toml` | `[preprocessor.katex]` |
| `books/hello-playbook/theme/terms.js`, `terms.css` | New |
| `books/hello-playbook/src/appendix-terms.md` | New |
| `books/hello-playbook/src/figures/terms/**` | New |
| `books/hello-playbook/e2e/tests/terms.spec.ts` | New |
| `.github/workflows/terms.yml` | New |
| `Makefile` | `terms`, `terms-check` |

## Reuse (do NOT recreate)

- `Renders::chapter` and its per-target substitution
  (`bower/src/render.rs:38`).
- The tables module's shape: find, check, render
  (`bower/src/tables.rs:100`, `:140`, `:383`), and `tables_off.rs`.
- `theme/figures.js` and EPIC-18's SVG contract and twelve criteria.
- `hello-e2e` (`books/hello-playbook/e2e/`) for the browser check.
- `mdbook-katex`'s `macros` file (`DESIGN_Math.md` § Configure).

## Compatibility

- A book with no term macro renders exactly as before.
- `trust = true` changes what every formula in a book may do; a book that
  turns it on takes that on for all its math.
- `hello-playbook` gains `mdbook-katex` as a tool. `bin/check-dependencies`
  lists it.

## Dependencies

- `mdbook-katex` 0.10 on `PATH` for `hello-playbook` (already needed by
  `rust4failures`).
- Nothing new in `bower`'s tree.

## Verification

```sh
make terms            # regenerate the two definition outputs
make terms-check      # the committed outputs are what the definitions make
cargo run -q -p bower -- --book books/hello-playbook verify
make book epub pdf    # the appendix, three targets
make hello-e2e        # the browser check
make ayce
make purity
```

---

## Scorecard

*To fill in Phase 7. Cells marked ● were measured while drafting, on pandoc
3.1.3.*

| | C1 | C2 | C3 | C4 | C5 | C6 | C7 | C8 | C9 | C10 | C11 | C12 | C13 | C14 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| L1 typed tag | ● class present with `trust` | ● raw TeX | | | | | | | | ● all of `trust` | | | | |
| L2 macro, twice | ● class present with `trust` | ● macro expands (pandoc alone) | ● Typst math written (pandoc alone) | | | | | | | ● all of `trust` | | | | |
| L3 colour | | ● not converted on 3.1.3 | ● not converted on 3.1.3 | | | | | | | | | | | |
| L4 strip | | | | | | | | | | | | | | |
| L5 legend | | | | | | | | | | | | | | |
| L6 slots | ● id present with `trust` | | | | | | | | | | | | | |
| L7 KaTeX in the page | | | | | | | | | | | | | | |

## Open questions

1. Does pandoc 3.13 read a colour command in math, to MathML and to Typst?
2. Does `mdbook-katex` print KaTeX's strict-mode warning for the HTML
   commands, and where? None was shown through `bower publish`.
3. Does rewriting a slot's digits keep KaTeX's spacing when the number
   changes width?
4. Is a per-command `trust` worth asking `mdbook-katex` for, or is `true`
   acceptable for a book whose every formula is the author's own?
5. Is one tab stop per formula enough, or does each term need its own?
6. With the figures crate: does a part's name come from the figure's YAML
   config, so the check reads the config and not an SVG?
7. Does a recorded output make EPIC-23's Sage unnecessary for any number
   the book's own Rust can compute?
8. On paper, is a code link the footer's file and line range, a margin
   note, or nothing?
