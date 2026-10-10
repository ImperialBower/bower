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
# One block per method. Every tool is checked before anything is written, so
# a missing one stops the run with the committed figures untouched. Each
# method's directory is emptied before it is written, so a dropped state
# leaves no orphan behind.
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
need node "asdf install nodejs 24.14.1"
need mmdc "npm install -g @mermaid-js/mermaid-cli"
if [ "$wasm" = --wasm ]; then
	need wasm-pack "cargo install wasm-pack; rustup target add wasm32-unknown-unknown"
fi

scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT

# fresh <dir>: an empty method directory under $out.
fresh() {
	rm -rf "${out:?}/$1"
	mkdir -p "$out/$1"
}

# data — the fixtures M2 and M7 fetch at read time.
fresh data
cp "$here/gate.json" "$here/ranges.json" "$out/data/"

# M3 — the authored SVGs are the figure; copy them as they are.
fresh m3
cp "$here"/m3/*.svg "$out/m3/"

# M4 — M3 plus <title> and an inline :hover style; no script.
fresh m4
node "$here/make-m4.mjs" "$here/m3" "$out/m4"

# M7 — Rust draws every state from the fixtures. Only its SVGs are cleared:
# without --wasm the committed wasm and glue stay as they are.
mkdir -p "$out/m7"
rm -f "$out"/m7/*.svg
cargo run -q --release --manifest-path "$here/m7-rust-svg/Cargo.toml" -- "$here" "$out/m7"

# M7 wasm — only with --wasm (`make figures`). wasm-pack writes a .gitignore
# of `*` into its out-dir, so build into scratch and copy the two files.
if [ "$wasm" = --wasm ]; then
	wasm-pack build --release --target web --no-typescript --no-pack \
		--out-dir "$scratch/wasm" --out-name pk_figures "$here/m7-rust-svg" >/dev/null
	cp "$scratch/wasm/pk_figures.js" "$scratch/wasm/pk_figures_bg.wasm" "$out/m7/"
fi

# M2 — the custom element's own toSVG, run under node.
fresh m2
node "$here/export-m2.cjs" "$out/m2"

# M5 — Mermaid text compiled to SVG. Plain-text labels: Typst drops
# <foreignObject>, which is Mermaid's default.
fresh m5
mkdir -p "$scratch/mmd"
node "$here/m5/grid-mmd.mjs" "$here/ranges.json" "$scratch/mmd"
for src in "$here"/m5/*.mmd "$scratch"/mmd/*.mmd; do
	name=$(basename "$src" .mmd)
	mmdc -q -i "$src" -o "$out/m5/$name.svg" -c "$here/m5/mermaid.json" \
		-p "$here/m5/puppeteer.json" -I "$name"
done

echo "build.sh: figures written to $out"
