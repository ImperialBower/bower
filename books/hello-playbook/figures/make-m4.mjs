// EPIC-18 M4: M3's SVGs plus native tooltips and a :hover rule — no script.
// Run by build.sh: node make-m4.mjs <m3-dir> <out-dir>
import { mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const [from, to] = process.argv.slice(2);
if (!from || !to) { console.error("usage: make-m4.mjs <m3-dir> <out-dir>"); process.exit(2); }
mkdirSync(to, { recursive: true });

const STYLE = '  <style>.node:hover rect,.cell:hover rect{stroke:#3182ce;stroke-width:3}</style>\n';
const unesc = (s) => s.replaceAll("&quot;", '"').replaceAll("&lt;", "<").replaceAll("&gt;", ">").replaceAll("&amp;", "&");
const esc = (s) => s.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;");

for (const name of readdirSync(from).filter((f) => f.endsWith(".svg")).sort()) {
  let svg = readFileSync(join(from, name), "utf8");
  svg = svg.replace(/^(<svg[^>]*>\n)/, `$1${STYLE}`);
  svg = svg.replace(/(<g class="node[^"]*" data-node="([^"]*)" data-detail="([^"]*)">\n)/g,
    (_, open, node, detail) => `${open}    <title>${esc(node)} — ${esc(unesc(detail))}</title>\n`);
  svg = svg.replace(/(<g class="cell" data-hand="([^"]*)" data-combos="([^"]*)" data-weight="([^"]*)">\n)/g,
    (_, open, hand, combos, weight) => `${open}    <title>${hand} · ${combos} combos · weight ${weight}</title>\n`);
  writeFileSync(join(to, name), svg);
}
