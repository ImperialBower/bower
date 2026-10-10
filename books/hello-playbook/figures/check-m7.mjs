// EPIC-18 M7: the committed wasm must draw exactly what the host build wrote.
// One check, two claims: the wasm is not stale, and the browser draws what
// paper gets.
//   node check-m7.mjs [<dir-of-host-svgs>]   (default: the committed m7/)
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const m7 = join(here, "..", "src", "figures", "m7");
const want = process.argv[2] ?? m7;

// The glue is an ES module named .js beside no package.json; node needs .mjs.
const tmp = mkdtempSync(join(tmpdir(), "pk-figures-"));
writeFileSync(join(tmp, "glue.mjs"), readFileSync(join(m7, "pk_figures.js")));
const glue = await import(pathToFileURL(join(tmp, "glue.mjs")).href);
glue.initSync({ module: readFileSync(join(m7, "pk_figures_bg.wasm")) });

const gate = readFileSync(join(here, "gate.json"), "utf8");
const ranges = readFileSync(join(here, "ranges.json"), "utf8");
let bad = 0;
function check(name, got) {
  const exp = readFileSync(join(want, name), "utf8");
  if (got === exp) {
    console.log(`  same     ${name}`);
    return;
  }
  bad += 1;
  let i = 0;
  while (i < got.length && got[i] === exp[i]) i += 1;
  console.log(`  DIFFERS  ${name} at char ${i}: wasm ${JSON.stringify(got.slice(i, i + 40))} host ${JSON.stringify(exp.slice(i, i + 40))}`);
}
for (const s of JSON.parse(gate).states) check(`gate-${s}.svg`, glue.gate_svg(gate, s));
for (const v of JSON.parse(ranges).views) check(`grid-${v.id}.svg`, glue.range_grid_svg(ranges, v.id, undefined));
if (bad) {
  console.error(`check-m7: ${bad} drawing(s) differ`);
  process.exit(1);
}
console.log("check-m7: the committed wasm draws what the host wrote");
