// EPIC-18 M3: draw the two grid SVGs once. After this they are authored
// source, edited by hand if at all; this script is kept as provenance only.
// Run: node docs/spikes/figures/m3-grid-once.mjs
import { readFileSync, writeFileSync } from "node:fs";
const dir = "books/hello-playbook/figures";
const ranges = JSON.parse(readFileSync(`${dir}/ranges.json`, "utf8"));
const FILL = { btn: { 1: "#2f855a", 0.5: "#9ae6b4" }, bb: { 1: "#b7791f", 0.5: "#f6e05e" } };
const weight = (w) => (w >= 1 ? "1" : w > 0 ? "0.5" : "0");
for (const view of ranges.views) {
  const states = ranges.views.map((v) => v.id).join(" ");
  let s = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 388 388" width="388" height="388" class="pk-figure" data-figure="grid" data-state="${view.id}" data-states="${states}" role="img" aria-label="Hand range grid, ${view.label}">\n`;
  ranges.cells.forEach((c, k) => {
    const i = Math.floor(k / 13), j = k % 13, x = 30 * j, y = 30 * i;
    const w = weight(c.weights[view.id]);
    const fill = w === "0" ? "#edf2f7" : FILL[view.id][w];
    const ink = w === "1" ? "#ffffff" : "#1a202c";
    s += `  <g class="cell" data-hand="${c.hand}" data-combos="${c.combos}" data-weight="${w}">\n`;
    s += `    <rect x="${x}" y="${y}" width="28" height="28" rx="3" fill="${fill}"/>\n`;
    s += `    <text x="${x + 14}" y="${y + 18}" text-anchor="middle" font-family="sans-serif" font-size="9" fill="${ink}">${c.hand}</text>\n`;
    s += `  </g>\n`;
  });
  s += `</svg>\n`;
  writeFileSync(`${dir}/m3/grid-${view.id}.svg`, s);
}
