# M1 — the design tool's export, in an iframe (off-book)

EPIC-18. Measured in a scratch copy of `hello-playbook`, never in the book:
`target/figures-offbook/m1`, with
`docs/spikes/component_library/Poker Component Library.dc.html` copied to
`src/figures/library/index.html` beside its `support.js`, and one line
appended to the appendix:

```html
<iframe src="figures/library/index.html" width="100%" height="900" title="Poker component library"></iframe>
```

bower and mdBook carry it without complaint: `publish --target html` copies
both files into the site, and the frame renders the whole library — replayer,
cards, equity, timeline, range grid, strategy mix — in its own four themes.

## Measured

Browser: Playwright 1.64 (Chromium headless shell 156), served by
`python3 -m http.server`; the offline and script-off runs are the same page
with every non-localhost request aborted, and with JavaScript disabled.

| | |
|---|---|
| C1 bytes | 112 KB in the book (`index.html` 42,803 + `support.js` 69,150), plus 248 KB fetched from other sites on every open: React + ReactDOM 142,586 from unpkg, the Google Fonts stylesheet 30,477 and five font files 74,880. 360 KB per read. |
| C2 network | `unpkg.com`, `fonts.googleapis.com`, `fonts.gstatic.com`. `support.js` also knows `unpkg.com/@babel/standalone@7.29.0` and loads it only for a JSX component; this export has none, so it was not fetched. |
| C3 tools | none to show it; Playwright (node) to make its paper form |
| C4 script off | the layout with its template text showing: `{{ t.name }}`, `POT {{ potNow }}bb`, `{{ eqNow }}%` |
| offline | an empty frame — the page background and nothing else (React never arrives, so nothing renders) |
| C5 one source | one export, made and changed in the design tool; a 42 KB generated file nobody edits by hand |
| C6 paper | a screenshot (below): kept by every target, but nothing keeps it in step with the page |
| C7 truth | typed — the export's own literals |
| C8 hover · step · chips | yes · yes · yes, inside the frame |
| C9 theme | no — its own four themes, deaf to mdBook's |
| C10 keyboard | the 18 buttons, in order; none of the 127 hoverable cells and rows takes focus |
| C11 sample book | cannot carry: reads from unpkg and Google Fonts at read time; an offline reader sees an empty frame |
| C12 one more state | n/a — the library has no gate; adding one means editing the export in the design tool and exporting again |

## Paper

The static form is `screenshot.mjs`: a full-page Playwright capture of the
library, 1280 × 2374, 367 KB PNG. Probed the way `check.sh` probes an SVG — a
one-line chapter beside the image, then mdBook, pandoc → epub, and pandoc →
Typst:

| target | result |
|---|---|
| html | kept |
| epub | kept (the PNG is in the archive; 357 KB epub) |
| pdf | kept; shrunk to fit one page at 244 ppi, its smallest labels about a millimetre tall |

A raster survives everywhere, which is the only thing M1 has going for it on
paper — and it is a picture of the page on the day it was taken. A change in
the design tool changes the frame and not the screenshot, and no check notices.
