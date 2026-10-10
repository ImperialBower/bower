#!/usr/bin/env bash
# make figures-check (EPIC-18): regenerate every figure into scratch and prove
# the committed ones are what their sources make.
#
#   - SVG and JSON: byte for byte.
#   - M5: by label set. mmdc's layout depends on the fonts its Chromium finds,
#     so a laptop and CI can draw the same diagram a pixel apart.
#   - M7's wasm: by what it draws (check-m7.mjs). Its bytes move with rustc.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
book=$(cd "$here/.." && pwd)
repo=$(cd "$book/../.." && pwd)
committed="$book/src/figures"
out="$repo/target/figures-check/out"

rm -rf "$out"
"$here/build.sh" "$out"

status=0
for dir in data m2 m3 m4 m7; do
	if ! diff -r -x '*.wasm' -x 'pk_figures.js' "$committed/$dir" "$out/$dir"; then
		echo "figures-check: $dir differs from its source — run \`make figures\` and commit" >&2
		status=1
	fi
done

labels() {
	perl -0ne 'while (/<text\b[^>]*>(.*?)<\/text>/gs) { my $t = $1; $t =~ s/<[^>]+>//g; $t =~ s/\s+/ /g; $t =~ s/^ | $//g; print "$t\n" if length $t }' "$1" | sort
}
for f in "$out"/m5/*.svg; do
	name=$(basename "$f")
	if [ ! -f "$committed/m5/$name" ] || [ "$(labels "$f")" != "$(labels "$committed/m5/$name")" ]; then
		echo "figures-check: m5/$name labels differ — run \`make figures\` and commit" >&2
		status=1
	fi
done
for f in "$committed"/m5/*.svg; do
	if [ ! -f "$out/m5/$(basename "$f")" ]; then
		echo "figures-check: m5/$(basename "$f") has no source — run \`make figures\` and commit" >&2
		status=1
	fi
done

node "$here/check-m7.mjs" "$out/m7" || status=1

[ "$status" -eq 0 ] && echo "figures-check: every committed figure is what its source makes"
exit "$status"
