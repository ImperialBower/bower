# M6 — pkcore in the page (off-book)

EPIC-18. The range grid with its combo counts computed by a poker engine,
pkcore, compiled to WebAssembly — instead of typed into `ranges.json`. Two
pictures from the same counts:

- **M6:** JavaScript draws the grid (`www/draw.js`), the pattern of
  pkarena0-web's `www/js/table.js`. That file builds HTML with an
  `el(tag, cls, text)` helper; it has no SVG helper (nothing under its
  `www/js` calls `createElementNS`), so `draw.js` lifts `el` and teaches it
  SVG's namespace.
- **M7 with pkcore:** `range_grid_svg_engine(view)` feeds pkcore's counts to
  M7's own `pk_figures::range_grid` — Rust draws and counts.

Not in the sample book, by rule: the book teaches a Rust foundation, not
poker, and carries no engine.

## Run it

```bash
cargo test --manifest-path docs/spikes/figures/m6-wasm-js/Cargo.toml
wasm-pack build --release --target web --no-typescript --no-pack \
  --out-dir www/pkg docs/spikes/figures/m6-wasm-js
python3 -m http.server -d docs/spikes/figures/m6-wasm-js/www 8767
```

`www/pkg` is wasm-pack's output and is not committed.

## The pkcore call

```rust
use pkcore::analysis::gto::{combo::Combo, twos::Twos};
let n = Twos::from(Combo::from_str("AKs")?).len(); // 4
```

`Combo::from_str` reads a hand name (`combo.rs`, the `FromStr` impl);
`Twos::from(Combo)` enumerates its concrete two-card hands (`twos.rs:383`).
`Combo::total_pairs()` also answers 6 / 4 / 12, but by arithmetic on the
hand's shape — that is the typed number again, not the engine's.
`WeightedCombos::from_str` (`weighted_combos.rs:391`) parses a whole weighted
range string through `Combos::from_str`; `to_combos` (`:133`) returns its
`Combos`. The grid needs one hand at a time, so the two calls above suffice.

pkcore is taken from crates.io (0.15.2, the newest published) with
`default-features = false`: the default `entropy` feature asks the OS for
randomness, which `wasm32-unknown-unknown` does not have, and the grid needs
none of equity, charts or player stats.

## Finding: the engine was wrong on two hands

`engine_combos_match_the_typed_ones` failed on its first run. pkcore counts
**0** combos for `42s` and `42o`; the right answers are 4 and 12, as typed.

`impl From<Combo> for Twos` (pkcore `src/analysis/gto/twos.rs`, the match
ending `_ => Twos::default()`) has no arm for `COMBO_42`, `COMBO_42s` or
`COMBO_42o`, so they fall through to an empty `Twos`. The macros that would
fill them exist (`range!(42s)`, `range!(42o)`, `range!(42)` in
`src/macros.rs:501-503`). The same is true of pkcore 0.15.4 locally. Fourteen
more `Combo` constants have no arm either — `COMBO_42_PLUS`, `COMBO_42s_PLUS`,
`COMBO_42o_PLUS`, `COMBO_43_PLUS`, `COMBO_43s_PLUS`, `COMBO_43o_PLUS`,
`COMBO_32s_PLUS`, `COMBO_32o_PLUS`, `COMBO_K2s_PLUS`, `COMBO_K2o_PLUS`,
`COMBO_Q2s_PLUS`, `COMBO_Q2o_PLUS`, `COMBO_J2s_PLUS`, `COMBO_J2o_PLUS` — and
return nothing without an error.

The test pins exactly the two grid hands (`PKCORE_GAPS`): every other hand
must match, and those two must still be 0, so the day pkcore is fixed the test
fails and says to drop them. The page shows what the engine says — 42s and
42o outlined red in M6. M7's picture does not draw a count at all, so there
the wrong number is invisible; only the test caught it.

"Engine truth" is truth only as far as the engine is tested. The typed
fixture, checked against the engine, was the one that was right.

## Measured

rustc 1.98.1, wasm-pack 0.15.0, both crates `opt-level = "z"`, `lto = true`,
`codegen-units = 1`.

| wasm | raw | gzip -9 |
|---|---|---|
| (a) M6: pkcore + M7's grid function | 274,544 B | 91,023 B |
| (b) M7: drawing only (Task 8) | 105,140 B | 47,790 B |
| what pkcore costs, (a) − (b) | **169,404 B** | **43,233 B** |

Glue: `m6_wasm_js.js` 9,077 B; `draw.js` 2,292 B.

Against pkarena0-web's 2.19 MB `pkarena0_web_bg.wasm` (the whole engine and
game, pkcore 0.12.1, as served 8 October 2026), M6 is an eighth: link-time
optimisation keeps only the combo tables and enumeration the grid calls.

| | |
|---|---|
| C1 bytes | 286 KB (wasm 275 KB + glue 9 KB + `draw.js` 2 KB); 95 KB gzipped |
| C2 network | none; from `file://` nothing — the browser will not fetch wasm there |
| C3 tools | wasm-pack + the wasm32 target; pkcore |
| C4 script off | nothing: JavaScript draws the whole grid, so there is no picture before it runs |
| C5 one source | two renderers — `draw.js` in the browser, and paper would need M7's Rust |
| C6 paper | none of its own; paper needs a second, static renderer |
| C7 truth | engine — and the engine was wrong on 2 of 169 hands |
| C8 hover · step · chips | tooltip · no · the two view buttons |
| C9 theme | no — fixed colours |
| C10 keyboard | the buttons; no cell takes focus |
| C11 sample book | cannot — the sample book has no engine, by rule |
| C12 one more state | n/a — M6 draws the grid only; the gate has no engine numbers |
