#!/usr/bin/env bash
# make table-fetch (EPIC-19): put the pinned pkarena0-web embed build under
# src/play/pkarena/ and write its digests into pkarena.lock.
#
# The tag comes from the lock; nothing else does. The tarball is fetched from
# the tag's GitHub release over plain https (no gh, no token), its own
# MANIFEST.sha256 is verified before a byte lands in the book, and the two
# license files are checked to be the two this workspace shares — a GPL
# build (pkarena0-web before v0.2.0) is refused. A SOURCE file names the tag.
#
# Only this script writes under src/play/pkarena/. A reader of the diff sees
# a tag change and the digest changes together, or not at all.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
book=$(cd "$here/.." && pwd)
lock="$here/pkarena.lock"
dest="$book/src/play/pkarena"
repo_url="https://github.com/ImperialBower/pkarena0-web"

tag=$(sed -n 's/^tag *= *"\([^"]*\)".*/\1/p' "$lock")
[ -n "$tag" ] || { echo "fetch.sh: no tag in $lock" >&2; exit 1; }
tarball="pk-table-$tag.tar.gz"
url="$repo_url/releases/download/$tag/$tarball"

for tool in curl tar shasum; do
	command -v "$tool" >/dev/null 2>&1 || { echo "fetch.sh: \`$tool\` is not installed" >&2; exit 1; }
done

scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT

echo "fetch.sh: $url"
curl -fsSL --retry 3 -o "$scratch/$tarball" "$url"
mkdir -p "$scratch/x"
tar xzf "$scratch/$tarball" -C "$scratch/x"

# The release's own manifest, before anything is trusted.
(cd "$scratch/x" && shasum -a 256 -c --quiet MANIFEST.sha256) || {
	echo "fetch.sh: $tarball does not match its MANIFEST.sha256 — refusing" >&2
	exit 1
}
expected="LICENSE-APACHE LICENSE-MIT MANIFEST.sha256 pk-table.css pk-table.js pkarena0_web.js pkarena0_web_bg.wasm"
actual=$(cd "$scratch/x" && ls | LC_ALL=C sort | tr '\n' ' ' | sed 's/ $//')
[ "$actual" = "$expected" ] || {
	echo "fetch.sh: unexpected file set in $tarball:" >&2
	echo "  got:  $actual" >&2
	echo "  want: $expected" >&2
	exit 1
}
grep -q 'MIT License' "$scratch/x/LICENSE-MIT" && grep -q 'Apache License' "$scratch/x/LICENSE-APACHE" || {
	echo "fetch.sh: the licenses are not MIT and Apache-2.0 — refusing (decision 0a)" >&2
	exit 1
}

# Where it came from, for the reader of the directory and of the site.
cat > "$scratch/x/SOURCE" <<SRC
pkarena0-web $tag — the <pk-table> embed build, vendored unchanged.
source:  $repo_url/tree/$tag
release: $repo_url/releases/tag/$tag
asset:   $tarball (its MANIFEST.sha256 verified by play/fetch.sh)
license: MIT OR Apache-2.0 (LICENSE-MIT, LICENSE-APACHE beside this file)
SRC

# Replace the directory wholesale: a dropped file leaves no orphan.
rm -rf "$dest"
mkdir -p "$dest"
cp "$scratch/x/"* "$dest/"

# The lock's [files]: everything in the directory, sorted, digested.
{
	sed -n '1,/^\[files\]$/p' "$lock"
	(cd "$dest" && for f in $(ls | LC_ALL=C sort); do
		printf '"%s" = "sha256:%s"\n' "$f" "$(shasum -a 256 "$f" | cut -d' ' -f1)"
	done)
} > "$scratch/lock"
mv "$scratch/lock" "$lock"

echo "fetch.sh: $tag → $dest ($(ls "$dest" | wc -l | tr -d ' ') files); lock rewritten"
