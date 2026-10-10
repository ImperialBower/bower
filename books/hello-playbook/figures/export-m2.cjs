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
