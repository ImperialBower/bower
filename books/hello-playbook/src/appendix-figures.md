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

![The gate at chapter 3: ayce depends on build, fmt, lint](figures/m3/gate-ch03.svg)

![The gate at chapter 5: ayce depends on build, fmt, lint, test, audit](figures/m3/gate-ch05.svg)

![Hand range grid, BTN open](figures/m3/grid-btn.svg)

![Hand range grid, BB defend](figures/m3/grid-bb.svg)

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
