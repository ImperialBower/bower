#!/usr/bin/env bash
# make table-check (EPIC-19): prove src/play/pkarena/ holds exactly the bytes
# pkarena.lock names — no file changed, none added, none missing.
#
# The bytes are the contract: they are a release's, not a build's, so they
# are compared as bytes (EPIC-18 checked its own wasm by what it drew because
# a rebuild moves with rustc; nothing here is rebuilt).
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
book=$(cd "$here/.." && pwd)
lock="$here/pkarena.lock"
dir="$book/src/play/pkarena"

status=0
tag=$(sed -n 's/^tag *= *"\([^"]*\)".*/\1/p' "$lock")
[ -d "$dir" ] || { echo "table-check: $dir is missing — run \`make table-fetch\`" >&2; exit 1; }

locked=$(sed -n 's/^"\([^"]*\)" *= *"sha256:\([0-9a-f]*\)".*/\1 \2/p' "$lock")
[ -n "$locked" ] || { echo "table-check: $lock lists no files — run \`make table-fetch\`" >&2; exit 1; }

while read -r name want; do
	if [ ! -f "$dir/$name" ]; then
		echo "table-check: $name is in the lock but not in $dir" >&2
		status=1
		continue
	fi
	got=$(shasum -a 256 "$dir/$name" | cut -d' ' -f1)
	if [ "$got" != "$want" ]; then
		echo "table-check: $name differs from the lock ($tag)" >&2
		status=1
	fi
done <<< "$locked"

for f in "$dir"/*; do
	name=$(basename "$f")
	grep -q "^\"$name\" = " "$lock" || {
		echo "table-check: $name is in $dir but not in the lock" >&2
		status=1
	}
done

# The still (EPIC-19 Phase 4): src/play/table.png is what paper gets and what
# the page shows before Deal. A screenshot is not byte-stable, so it is not
# in the lock; it must exist and be a PNG. `make table-shot` regenerates it.
png="$book/src/play/table.png"
if [ ! -f "$png" ]; then
	echo "table-check: src/play/table.png is missing — run \`make table-shot\`" >&2
	status=1
elif [ "$(head -c 8 "$png" | xxd -p)" != "89504e470d0a1a0a" ]; then
	echo "table-check: src/play/table.png is not a PNG — run \`make table-shot\`" >&2
	status=1
fi

# A chapter that names the build names this build: every "pkarena0-web vX.Y.Z"
# in the prose must be the lock's tag, so a bump cannot leave a stale caption.
while read -r said; do
	[ -z "$said" ] && continue
	[ "$said" = "pkarena0-web $tag" ] || {
		echo "table-check: a chapter says \"$said\" but the lock is $tag" >&2
		status=1
	}
done <<< "$(grep -rho 'pkarena0-web v[0-9][0-9.]*' "$book/src" --include='*.md' | sort -u)"

if [ "$status" -eq 0 ]; then
	echo "table-check: src/play/pkarena is pkarena0-web $tag, byte for byte ($(echo "$locked" | wc -l | tr -d ' ') files); the still and the caption agree"
else
	echo "table-check: run \`make table-fetch\` to restore the pinned build, or change the tag and fetch" >&2
fi
exit "$status"
