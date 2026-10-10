# EPIC-18 scorecard

Filled from each method's section of `books/hello-playbook/src/appendix-figures.md`
using the measurement protocol in `docs/superpowers/plans/2026-10-09-figures-gallery.md`.
Where F-gate and F-grid differ, the cell holds the worse and the appendix holds both.

| | C1 bytes | C2 network | C3 tools | C4 script off | C5 one source | C6 paper | C7 truth | C8 hover/step/chips | C9 theme | C10 keyboard | C11 sample book | C12 effort |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| M1 iframe (off-book) | 112 KB + 248 KB fetched per open | unpkg, Google Fonts; offline: empty frame | none (Playwright for the screenshot) | template text (`{{ … }}`) | one export, from the design tool | a screenshot: kept, 244 ppi, never in step | typed | yes · yes · yes (in frame) | its own four, not mdBook's | 18 buttons yes, 127 cells no | cannot (other sites at read time) | n/a (no gate in the library) |
| M2 custom element | 65 KB (7 KB element) | none (file://: images only) | node (build only) | images | two renderers in one file | nothing lost | typed | yes · yes · yes | gate yes, grid fixed | yes | yes | 2 data lines, 0 code |
| M3 SVG + upgrade | 51 KB load / 99 KB all states | none (file://: static only) | none | images | one file per state | nothing lost | typed | yes · yes · yes | inline yes, img no | yes, but one stop per cell: 171 here, 717 Tab stops on the whole page | yes | 16 lines, layout by hand |
| M4 no script | 55 KB, no script | none | node (build only) | same pictures | generated from M3 | nothing lost (tooltips, style ignored) | typed | no · no · no (hover needs a per-target embed) | no | no | yes | 0 beyond M3 |
| M5 Mermaid | 131 KB (grid 116 KB) | none | mmdc (+ its Chromium), node | images | one .mmd per gate state; grid text generated; breaks the SVG contract (ids, opacity, no data-node/data-hand) | nothing lost with plain-text labels; all labels lost by default | typed | no · no · no | no | no | yes | 7 lines (1 new) |
| M6 wasm + JS draws (off-book) | 286 KB (wasm 275 KB; pkcore adds 169 KB raw / 43 KB gz over M7) | none (file://: nothing) | wasm-pack + wasm target; pkcore | nothing | two renderers (JS screen, Rust paper) | none of its own | engine — wrong on 2/169 (42s, 42o: pkcore 0.15 gap) | tooltip · no · views | no | buttons yes, cells no | cannot (no engine, by rule) | n/a (grid only) |
| M7 Rust draws SVG | 226 KB section (wasm 105 KB) | none (file://: static only) | wasm-pack + wasm target; node to check | images | one function, checked (check-m7) | nothing lost (= M3 bytes) | typed (pkcore off-book) | yes · yes · yes | inline yes, img no | yes, focus survives redraw; one stop per cell, as M3 | yes | 2 data lines, 0 code |
