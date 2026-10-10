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

The figure is an SVG file, drawn once and kept in the book. On the web page a
small script swaps the picture for the same SVG inline and makes it respond;
everywhere else, the picture is all there is.

![The gate at chapter 2: ayce depends on build](figures/m3/gate-ch02.svg)

![Hand range grid, BTN open](figures/m3/grid-btn.svg)

On paper this section shows chapter 2 and the button's range; the other
states are one chip away on the web page, and listed in full under M7.

What paper kept, from the probe run on every M3 file (the chapter 5 gate
shown; the others match):

| feature | in the SVG | on paper |
|---|---|---|
| rounded corners | yes | kept |
| centred text | yes | kept |
| named font | yes | kept |
| data attributes | yes | inert |
| classes | yes | ignored — but every colour is also written on the shape itself, so nothing was lost |
| tooltips, inline styles, CSS variables, HTML inside SVG, transparency, hidden layers | no | — |

Read in a browser, the script fetches each picture from the book's own
server. Opened straight from disk (`file://`), the browser refuses that fetch
and the page keeps the plain pictures: still correct, just still.

| bytes | other sites | new tools | script off | one source | paper | numbers | hover · step · chips | theme | keyboard | this book | one more state |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 51 KB on load (both figures' first state + 6.6 KB script and style); 99 KB with every state | none; from disk, interaction is lost, pictures stay | none | the pictures | one file per state | everything | typed | yes · yes · yes | inline yes; as a picture no | yes, but one stop per cell: 171 for this section, 717 for the page with every grid on it, a long way to Tab past | yes | 16 lines: a new file, plus every existing state's list of states; the work is the layout arithmetic |

## M4 — no script at all

The same SVG, with a tooltip on every box and a hover rule written inside the
file, and no script anywhere. The plan was to embed it with `<object>`, which
runs an SVG's own styles and tooltips, and keep a plain picture for paper.

That embed did not survive the epub. pandoc kept the `<object>` tag but
packed only the plain picture's file, so the epub carried a frame pointing at
a file that is not in the book, beside the picture. The PDF got its picture
and the web page got the `<object>` with the picture hidden; the epub was not
right. So this section uses a plain picture, and its
hover is lost: an SVG shown as a picture runs none of its own styles and
shows none of its tooltips. Fixing that needs bower to write a different
embed for each target — recorded for the Figures EPIC.

![The gate at chapter 5: ayce depends on build, fmt, lint, test, audit](figures/m4/gate-ch05.svg)

![Hand range grid, BB defend](figures/m4/grid-bb.svg)

On paper the tooltips and the hover rule are simply ignored; the picture is
the same as M3's.

| bytes | other sites | new tools | script off | one source | paper | numbers | hover · step · chips | theme | keyboard | this book | one more state |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 55 KB for the two figures shown; no script | none | node, to write the tooltips in at build time | the same pictures — there is no script | generated from M3's files | everything; tooltips and hover style ignored | typed | no · no · no as a picture (hover only, with a per-target embed) | no | no — a picture has nothing to focus | yes | none beyond M3's: it is derived from them |

## M7 — drawn by Rust, on paper and in the browser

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

The WebAssembly that redraws them is 105 KB — a twentieth of the 2.2 MB a
whole poker engine compiles to — and the drawings it makes in the browser are
checked, character for character, against the files paper uses. On paper
every file matched M3's exactly: they are the same bytes.

| bytes | other sites | new tools | script off | one source | paper | numbers | hover · step · chips | theme | keyboard | this book | one more state |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 226 KB for the section, 105 KB of it the WebAssembly | none; from disk, interaction is lost, pictures stay | wasm-pack and the wasm target (to build); node (to check) | the pictures | one function draws both, checked on every change | everything | typed — the engine-backed version is measured off-book | yes · yes · yes | inline yes; as a picture no | yes, and focus survives every redraw; one stop per cell, as M3 | yes | 2 lines of data, no code |

## M2 — a custom element

A custom HTML element draws the figure with ordinary page boxes, the way the
design tool's panel did. The same file can also write the figure out as an
SVG, which is what paper gets — two drawings of one figure, kept in step only
by being in the same file.

<pk-gate src="figures/data/gate.json" state="ch03"></pk-gate>

![The gate at chapter 3](figures/m2/gate-ch03.svg)

<pk-range-grid src="figures/data/ranges.json" state="bb"></pk-range-grid>

![Hand range grid, BB defend](figures/m2/grid-bb.svg)

Its SVG output matched M3's files byte for byte — but only because both were
written to match; nothing ties the boxes on screen to the file on paper. In
the epub the element is an empty tag a reader ignores, and the picture
shows once.

| bytes | other sites | new tools | script off | one source | paper | numbers | hover · step · chips | theme | keyboard | this book | one more state |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 65 KB (7 KB element, the two pictures, the data) | none; from disk, the element stays empty and the pictures show | node, to write the pictures at build time | the pictures | two renderers in one file | everything | typed | yes · yes · yes | gate yes; grid colours fixed | yes | yes | 2 lines of data, no code |

## M5 — a text diagram

The figure is a few lines of text in a diagram language, Mermaid, compiled to
a picture when the figures are rebuilt. The whole of the chapter 5 gate is
six lines. It is the least work to write and the least to look at: no hover,
no chips, the same picture everywhere.

![The gate at chapter 5, drawn by Mermaid](figures/m5/gate-ch05.svg)

![Hand range grid, BTN open, drawn by Mermaid](figures/m5/grid-btn.svg)

Two findings. First, Mermaid's default puts every label inside a piece of
HTML embedded in the SVG, which the PDF drops: paper got five empty boxes.
Turning that off (plain SVG text) brought the labels back. Second, the grid
can be drawn — as a "block" diagram — but its text is 340 lines, one block and
one colour per hand. Nobody writes that by hand, so the build generates it
from the same data the other sections use, and the "text diagram" for a grid
is a generated file like any other.

Mermaid's pictures also break the rules the other sections' pictures keep:
they carry ids, transparency and fractional coordinates, and none of the
data attributes a script needs, so nothing could ever make them respond.

| bytes | other sites | new tools | script off | one source | paper | numbers | hover · step · chips | theme | keyboard | this book | one more state |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 131 KB for the two pictures shown; the grid alone is 116 KB, almost three times M3's | none | mmdc, which brings its own Chromium; node | the pictures | one text file per gate state; the grid's text is generated | everything, once labels are plain text; nothing but boxes with Mermaid's default | typed | no · no · no | no | no | yes | 7 lines: copy the chapter 5 file, add one |

## Not carried: M1 and M6

**M1 — the design tool's export, as is.** Dropped into the page as a frame,
it works — until the reader is offline. It fetches React and its fonts from
other sites every time it is opened, and paper gets a screenshot that nothing
keeps in step with the page.

| bytes | other sites | new tools | script off | one source | paper | numbers | hover · step · chips | theme | keyboard | this book | one more state |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 112 KB in the book, plus 248 KB from other sites on every open | unpkg (React), Google Fonts; offline, an empty frame | none to show it; a browser driver for the screenshot | the layout with its template text showing | one export, made in the design tool | a screenshot, kept everywhere, a millimetre-high label on a PDF page, and out of date the day the export changes | typed | yes · yes · yes, inside the frame | its own four, not the book's | buttons yes, cells no | cannot: reads from other sites at read time | none to add: the library has no gate |

**M6 — a poker engine in the page.** The hand counts on the grid could come
from a real poker library compiled to WebAssembly, instead of being typed in.
It works, and it costs 275 KB per page against 105 KB for drawing alone. This
book teaches a Rust foundation, not poker, so it carries no engine.

It also turned out to be wrong: the engine counts no combinations at all for
four-deuce, suited or not. Nothing in the picture showed it. A test comparing
the engine's numbers with the typed ones did, and the typed ones were right.

| bytes | other sites | new tools | script off | one source | paper | numbers | hover · step · chips | theme | keyboard | this book | one more state |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 286 KB, 275 KB of it WebAssembly; the engine alone adds 169 KB | none; from a file, nothing | wasm-pack, the wasm target, the engine | nothing: script draws the whole grid | two renderers: script for the screen, Rust for paper | none of its own | from the engine — wrong for 2 hands of 169 | tooltip · no · views | no | buttons yes, cells no | cannot: no engine, by rule | none to add: it draws the grid only |

## The scorecard

| | C1 bytes | C2 network | C3 tools | C4 script off | C5 one source | C6 paper | C7 truth | C8 hover/step/chips | C9 theme | C10 keyboard | C11 sample book | C12 effort |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| M1 iframe (off-book) | 112 KB + 248 KB fetched per open | unpkg, Google Fonts; offline: empty frame | none (Playwright for the screenshot) | template text (`{{ … }}`) | one export, from the design tool | a screenshot: kept, 244 ppi, never in step | typed | yes · yes · yes (in frame) | its own four, not mdBook's | 18 buttons yes, 127 cells no | cannot (other sites at read time) | n/a (no gate in the library) |
| M2 custom element | 65 KB (7 KB element) | none (file://: images only) | node (build only) | images | two renderers in one file | nothing lost | typed | yes · yes · yes | gate yes, grid fixed | yes | yes | 2 data lines, 0 code |
| M3 SVG + upgrade | 51 KB load / 99 KB all states | none (file://: static only) | none | images | one file per state | nothing lost | typed | yes · yes · yes | inline yes, img no | yes, but one stop per cell: 171 here, 717 Tab stops on the whole page | yes | 16 lines, layout by hand |
| M4 no script | 55 KB, no script | none | node (build only) | same pictures | generated from M3 | nothing lost (tooltips, style ignored) | typed | no · no · no (hover needs a per-target embed) | no | no | yes | 0 beyond M3 |
| M5 Mermaid | 131 KB (grid 116 KB) | none | mmdc (+ its Chromium), node | images | one .mmd per gate state; grid text generated; breaks the SVG contract (ids, opacity, no data-node/data-hand) | nothing lost with plain-text labels; all labels lost by default | typed | no · no · no | no | no | yes | 7 lines (1 new) |
| M6 wasm + JS draws (off-book) | 286 KB (wasm 275 KB; pkcore adds 169 KB raw / 43 KB gz over M7) | none (file://: nothing) | wasm-pack + wasm target; pkcore | nothing | two renderers (JS screen, Rust paper) | none of its own | engine — wrong on 2/169 (42s, 42o: pkcore 0.15 gap) | tooltip · no · views | no | buttons yes, cells no | cannot (no engine, by rule) | n/a (grid only) |
| M7 Rust draws SVG | 226 KB section (wasm 105 KB) | none (file://: static only) | wasm-pack + wasm target; node to check | images | one function, checked (check-m7) | nothing lost (= M3 bytes) | typed (pkcore off-book) | yes · yes · yes | inline yes, img no | yes, focus survives redraw; one stop per cell, as M3 | yes | 2 data lines, 0 code |

**C1** bytes the figure adds to the page · **C2** other sites contacted while
reading · **C3** tools added to build the book · **C4** what shows with
JavaScript off · **C5** whether the web and paper pictures can drift ·
**C6** what paper lost · **C7** whether the numbers are computed or typed ·
**C8** hover · step · chips · **C9** follows the light/dark theme ·
**C10** every hover reachable by keyboard · **C11** carried by this book
without a poker engine · **C12** lines and minutes to add one more state.

Where a method's answer differs between the gate and the grid, the cell holds
the worse one and the method's section holds both.
