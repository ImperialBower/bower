// EPIC-18 M6 (off-book): JavaScript draws the grid; pkcore, in wasm, says
// how many combos each hand is. The pattern is pkarena0-web's www/js/table.js
// — build the picture element by element from data — with its el() helper
// taught SVG's namespace.
import init, { range_grid_json, range_grid_svg_engine } from "./pkg/m6_wasm_js.js";

const SVG = "http://www.w3.org/2000/svg";

function el(tag, attrs, text) {
  const e = document.createElementNS(SVG, tag);
  for (const [k, v] of Object.entries(attrs ?? {})) e.setAttribute(k, String(v));
  if (text != null) e.textContent = text;
  return e;
}

// M7's colours, so the two pictures on the page can be compared by eye.
const FILLS = { btn: ["#2f855a", "#9ae6b4"], bb: ["#b7791f", "#f6e05e"] };

function draw(ranges, view) {
  const [full, half] = FILLS[view];
  const svg = el("svg", { viewBox: "0 0 388 388", width: 388, height: 388, role: "img", "aria-label": `Hand range grid, ${view}` });
  ranges.cells.forEach((c, k) => {
    const x = 30 * (k % 13), y = 30 * Math.floor(k / 13);
    const w = c.weights[view] ?? 0;
    const g = el("g", { class: "cell", "data-hand": c.hand, "data-combos": c.combos, "data-weight": w });
    g.append(
      el("title", null, `${c.hand}: ${c.combos} combos (pkcore)`),
      el("rect", { x, y, width: 28, height: 28, rx: 3, fill: w === 1 ? full : w === 0.5 ? half : "#edf2f7", stroke: c.combos === 0 ? "#c53030" : "none", "stroke-width": 2 }),
      el("text", { x: x + 14, y: y + 18, "text-anchor": "middle", "font-family": "sans-serif", "font-size": 9, fill: w === 1 ? "#ffffff" : "#1a202c" }, c.hand),
    );
    svg.append(g);
  });
  return svg;
}

await init();
const ranges = JSON.parse(range_grid_json());
const zero = ranges.cells.filter((c) => c.combos === 0).map((c) => c.hand);
let view = "btn";

function render() {
  document.querySelector("#m6").replaceChildren(draw(ranges, view));
  document.querySelector("#m7").innerHTML = range_grid_svg_engine(view);
  document.querySelector("#zero").textContent = zero.length
    ? `pkcore counts 0 combos for: ${zero.join(", ")} (outlined red)`
    : "pkcore counts every hand";
}
for (const b of document.querySelectorAll("button[data-view]")) {
  b.addEventListener("click", () => { view = b.dataset.view; render(); });
}
render();
