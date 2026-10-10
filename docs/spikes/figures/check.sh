#!/usr/bin/env bash
# EPIC-18 paper probe: what of an SVG survives mdBook, a pandoc epub, and a
# pandoc→Typst PDF. The same probe for every method, so C6 compares pictures,
# not plumbing.
#
#   docs/spikes/figures/check.sh <file.svg> [<file.svg> …]
#
# Outputs land in target/figures-check/<name>/ (book/, book.epub, book.pdf).
set -euo pipefail
root=$(cd "$(dirname "$0")/../../.." && pwd)

features=(
	'rx=|rounded corners'
	'text-anchor=|centred text'
	'font-family=|named font'
	'<title|native tooltip'
	'data-|data attributes'
	'<style|inline stylesheet'
	'var\(|CSS variables'
	'<foreignObject|HTML inside SVG'
	'opacity|transparency'
	'display: ?none|hidden layers'
	'class="[^"]*"[^>]*>|class-only styling'
)

probe() {
	local svg=$1 name dir
	name=$(basename "$svg" .svg)
	dir="$root/target/figures-check/$name"
	rm -rf "$dir"
	mkdir -p "$dir/src"
	cp "$svg" "$dir/src/fig.svg"
	printf '# Figure\n\n![%s](fig.svg)\n' "$name" >"$dir/src/ch.md"
	printf -- '- [Figure](ch.md)\n' >"$dir/src/SUMMARY.md"
	printf '[book]\ntitle = "probe"\nsrc = "src"\n' >"$dir/book.toml"

	local html=no epub=no pdf=no
	mdbook build "$dir" -d "$dir/book" >/dev/null 2>&1 && [ -f "$dir/book/fig.svg" ] && html=yes
	(cd "$dir/src" && pandoc ch.md -o ../book.epub 2>/dev/null) && unzip -l "$dir/book.epub" | grep '\.svg' >/dev/null && epub=yes
	# Typst resolves image() from the .typ file's own directory, so it lives beside the SVG.
	(cd "$dir/src" && pandoc ch.md -t typst -o book.typ 2>/dev/null && typst compile book.typ ../book.pdf 2>"$dir/typst.err") && pdf=yes

	echo "$name — html: $html · epub: $epub · pdf: $pdf"
	echo "| feature | in source | paper |"
	echo "|---|---|---|"
	local entry pat what present paper
	for entry in "${features[@]}"; do
		pat=${entry%%|*}
		what=${entry#*|}
		if grep -qE "$pat" "$svg"; then present=yes; else present=no; fi
		paper=—
		if [ "$present" = yes ]; then
			case "$what" in
				'inline stylesheet'|'CSS variables'|'class-only styling') paper="ignored by Typst" ;;
				'HTML inside SVG') paper="dropped by Typst" ;;
				'native tooltip'|'data attributes') paper="inert" ;;
				*) paper="kept" ;;
			esac
		fi
		echo "| $what | $present | $paper |"
	done
	if [ -s "$dir/typst.err" ]; then
		echo
		echo "typst said:"
		sed 's/^/    /' "$dir/typst.err"
	fi
	echo
}

[ $# -gt 0 ] || { echo "usage: check.sh <file.svg> [<file.svg> …]" >&2; exit 2; }
for svg in "$@"; do probe "$svg"; done
