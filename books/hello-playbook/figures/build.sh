#!/usr/bin/env bash
# Regenerate the sample book's figures (EPIC-18).
#
#   build.sh <out-dir> [--wasm]
#
# `make figures` runs it into src/figures with --wasm, and the result is
# committed — the way bower.lock is. `make figures-check` runs it into a
# scratch directory without --wasm and compares (compare.sh): wasm bytes move
# with the rustc version, so the committed wasm is checked by what it draws.
#
# One block per method. A missing tool stops the run and names itself.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${1:?usage: build.sh <out-dir> [--wasm]}
wasm=${2:-}
mkdir -p "$out"
out=$(cd "$out" && pwd)

need() {
	command -v "$1" >/dev/null 2>&1 || {
		echo "build.sh: \`$1\` is not installed — $2" >&2
		exit 1
	}
}

# data — the fixtures M2 and M7 fetch at read time.
mkdir -p "$out/data"
cp "$here/gate.json" "$here/ranges.json" "$out/data/"

# M3 — the authored SVGs are the figure; copy them as they are.
mkdir -p "$out/m3"
cp "$here"/m3/*.svg "$out/m3/"

# M4 — M3 plus <title> and an inline :hover style; no script.
need node "asdf install nodejs 24.14.1"
node "$here/make-m4.mjs" "$here/m3" "$out/m4"

# M7 — Rust draws every state from the fixtures.
cargo run -q --release --manifest-path "$here/m7-rust-svg/Cargo.toml" -- "$here" "$out/m7"

# M7 wasm — only with --wasm (`make figures`). wasm-pack writes a .gitignore
# of `*` into its out-dir, so build into scratch and copy the two files.
if [ "$wasm" = --wasm ]; then
	need wasm-pack "cargo install wasm-pack; rustup target add wasm32-unknown-unknown"
	scratch=$(mktemp -d)
	wasm-pack build --release --target web --no-typescript --no-pack \
		--out-dir "$scratch" --out-name pk_figures "$here/m7-rust-svg" >/dev/null
	cp "$scratch/pk_figures.js" "$scratch/pk_figures_bg.wasm" "$out/m7/"
	rm -rf "$scratch"
fi

# M2 — the custom element's own toSVG, run under node.
need node "asdf install nodejs 24.14.1"
node "$here/export-m2.cjs" "$out/m2"

# M5 — Mermaid text compiled to SVG. Plain-text labels: Typst drops
# <foreignObject>, which is Mermaid's default.
need mmdc "npm install -g @mermaid-js/mermaid-cli"
mkdir -p "$out/m5"
gridmmd=$(mktemp -d)
node "$here/m5/grid-mmd.mjs" "$here/ranges.json" "$gridmmd"
for src in "$here"/m5/*.mmd "$gridmmd"/*.mmd; do
	name=$(basename "$src" .mmd)
	mmdc -q -i "$src" -o "$out/m5/$name.svg" -c "$here/m5/mermaid.json" \
		-p "$here/m5/puppeteer.json" -I "$name"
done
rm -rf "$gridmmd"

echo "build.sh: figures written to $out"
