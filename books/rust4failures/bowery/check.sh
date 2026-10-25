#!/usr/bin/env bash
# make bowery-check (EPIC-21): prove src/bowery/ holds exactly the bytes
# bowery.lock names — no file changed, none added, none missing — and that
# the build is the release of the bowery crate bower links.
#
# The bytes are the contract: they are a release's, not a build's, so they
# are compared as bytes. bower checks the version again on every build
# (Scope 6); this says so before a render, with the fix.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
book=$(cd "$here/.." && pwd)
root=$(cd "$book/../.." && pwd)
lock="$here/bowery.lock"
dir="$book/src/bowery"

status=0
tag=$(sed -n 's/^tag *= *"\([^"]*\)".*/\1/p' "$lock")
[ -d "$dir" ] || { echo "bowery-check: $dir is missing — run \`make bowery-fetch\`" >&2; exit 1; }

locked=$(sed -n 's/^"\([^"]*\)" *= *"sha256:\([0-9a-f]*\)".*/\1 \2/p' "$lock")
[ -n "$locked" ] || { echo "bowery-check: $lock lists no files — run \`make bowery-fetch\`" >&2; exit 1; }

while read -r name want; do
	if [ ! -f "$dir/$name" ]; then
		echo "bowery-check: $name is in the lock but not in $dir" >&2
		status=1
		continue
	fi
	got=$(shasum -a 256 "$dir/$name" | cut -d' ' -f1)
	if [ "$got" != "$want" ]; then
		echo "bowery-check: $name differs from the lock ($tag)" >&2
		status=1
	fi
done <<< "$locked"

for f in "$dir"/*; do
	name=$(basename "$f")
	grep -q "^\"$name\" = " "$lock" || {
		echo "bowery-check: $name is in $dir but not in the lock" >&2
		status=1
	}
done

# One version, two places: the crate in Cargo.lock and the vendored build.
crate=$(awk '/^name = "bowery"$/ { getline; sub(/^version = "/, ""); sub(/"$/, ""); print }' "$root/Cargo.lock")
[ "v$crate" = "$tag" ] || {
	echo "bowery-check: bower links bowery $crate (Cargo.lock) but the book vendors $tag" >&2
	status=1
}

if [ "$status" -eq 0 ]; then
	echo "bowery-check: src/bowery is bowery $tag, byte for byte ($(echo "$locked" | wc -l | tr -d ' ') files), the release bower links"
else
	echo "bowery-check: run \`make bowery-fetch\` to restore the pinned build, or change the tag and fetch" >&2
fi
exit "$status"
