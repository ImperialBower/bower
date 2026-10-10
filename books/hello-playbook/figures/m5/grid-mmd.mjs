// EPIC-18 M5: the grid as Mermaid block-beta text, one file per view.
// 169 blocks and 169 style lines — nobody writes this by hand, so the build
// writes it from ranges.json. That is the finding: for a grid, the "text
// diagram" is generated too.
//   node grid-mmd.mjs <ranges.json> <out-dir>
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const [from, to] = process.argv.slice(2);
if (!from || !to) { console.error("usage: grid-mmd.mjs <ranges.json> <out-dir>"); process.exit(2); }
mkdirSync(to, { recursive: true });
const FILL = { btn: ["#2f855a", "#9ae6b4"], bb: ["#b7791f", "#f6e05e"] };
const ranges = JSON.parse(readFileSync(from, "utf8"));
for (const view of ranges.views) {
  const [full, half] = FILL[view.id === "bb" ? "bb" : "btn"];
  let s = "block-beta\n  columns 13\n";
  ranges.cells.forEach((c, k) => { s += `  c${k}["${c.hand}"]\n`; });
  ranges.cells.forEach((c, k) => {
    const w = c.weights[view.id] || 0;
    const fill = w >= 1 ? full : w > 0 ? half : "#edf2f7";
    const ink = w >= 1 ? "#ffffff" : "#1a202c";
    s += `  style c${k} fill:${fill},color:${ink},stroke:none\n`;
  });
  writeFileSync(join(to, `grid-${view.id}.mmd`), s);
}
