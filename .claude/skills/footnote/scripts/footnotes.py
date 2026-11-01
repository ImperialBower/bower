#!/usr/bin/env python3
"""Move ```footnote / ```aside fences, `> ASIDE:` quotes and inline ASIDE: tails into FOOTNOTES.md.

Usage: footnotes.py BOOK_DIR [BOOK_DIR ...] [--dry-run]

BOOK_DIR is an mdBook root (the folder holding book.toml). Each run:

1. Ensures `[Footnotes](FOOTNOTES.md)` is the last chapter in src/SUMMARY.md
   (as a suffix chapter, after a `---` separator) and that FOOTNOTES.md exists.
2. Lifts every ```footnote / ```aside fence, `> ASIDE:` / `> FOOTNOTE:`
   blockquote, and inline `... text. ASIDE: note` tail (to end of line) out of
   every chapter, leaving a numbered marker glued to the end of the prose line above it.
3. Renumbers every footnote by where its marker appears in reading order
   (SUMMARY order, then top to bottom in the page) and rewrites FOOTNOTES.md
   to match, with a link back to each marker.

Running it twice changes nothing the second time.
"""

import os
import re
import sys

FOOTNOTES = "FOOTNOTES.md"
SUMMARY_ENTRY = f"[Footnotes]({FOOTNOTES})"

FENCE_OPEN = re.compile(r"^(\s*)(`{3,}|~{3,})\s*([^\s`]*)(.*)$")
FOOTNOTE_LANGS = {"footnote", "aside"}
# A blockquote whose first line is `> ASIDE: ...` or `> FOOTNOTE: ...`. The
# label may be bold or italic, with the colon inside or outside the emphasis:
# `> **ASIDE:**`, `> **ASIDE**:`, `> _ASIDE:_`.
QUOTE_OPEN = re.compile(
    r"^\s*>\s*([*_]{0,2})(?:ASIDE|FOOTNOTE)\s*(?:\1\s*:|:\s*\1)\s*(.*)$", re.IGNORECASE
)

# An aside written inline, mid-line: `...are immutable. ASIDE: As someone who...`.
# It runs to the end of the line. Upper case only, so ordinary prose that
# happens to say "aside:" is left alone.
INLINE_OPEN = re.compile(r"(?<=\s)(?:ASIDE|FOOTNOTE):\s*(.*)$")

# In a chapter: <sup id="fnref-3">[3](../FOOTNOTES.md#fn-3)</sup>
MARKER = re.compile(
    r'<sup id="fnref-([A-Za-z0-9_-]+)">\[[^\]]*\]\([^)\s]*#fn-[A-Za-z0-9_-]+\)</sup>'
)
# In FOOTNOTES.md: a section opens with this heading.
SECTION = re.compile(r'^### <a id="fn-([A-Za-z0-9_-]+)"></a>')
BACKLINK = re.compile(r"^\[↩[^\]]*\]\([^)]*#fnref-[A-Za-z0-9_-]+\)\s*$")
ORPHAN_HEADING = "## Unreferenced"


def warn(msg):
    print(f"warning: {msg}", file=sys.stderr)


# --------------------------------------------------------------------------
# SUMMARY.md


def chapter_paths(summary_text):
    """Chapter files in reading order, FOOTNOTES.md excluded."""
    paths = []
    for line in summary_text.splitlines():
        if line.lstrip().startswith("[//]:"):
            continue
        for target in re.findall(r"\[[^\]]*\]\(([^)\s]+\.md)\)", line):
            if target != FOOTNOTES and target not in paths:
                paths.append(target)
    return paths


def ensure_summary_entry(summary_text):
    """Return SUMMARY text with the Footnotes link as the very last chapter."""
    def is_link(l):
        s = l.strip()
        return (
            not s.startswith("[//]:")
            and re.search(r"\[[^\]]*\]\([^)]*\)", s) is not None
        )

    links = [l for l in summary_text.splitlines() if is_link(l)]
    if links and links[-1].strip() == SUMMARY_ENTRY:
        return summary_text

    lines = [l for l in summary_text.splitlines() if l.strip() != SUMMARY_ENTRY]
    last = max((i for i, l in enumerate(lines) if is_link(l)), default=None)
    if last is None:
        insert_at, block = len(lines), ["", SUMMARY_ENTRY]
    elif re.match(r"^\s*[-*]\s", lines[last]):
        # Last chapter is a numbered list item: a suffix chapter needs `---`.
        insert_at, block = last + 1, ["", "---", "", SUMMARY_ENTRY]
    else:
        insert_at, block = last + 1, [SUMMARY_ENTRY]
    lines[insert_at:insert_at] = block
    return "\n".join(lines).rstrip("\n") + "\n"


# --------------------------------------------------------------------------
# Chapters


def is_prose(line):
    s = line.strip()
    return bool(s) and not (
        s.startswith("#")
        or s.startswith("<!--")
        or s.endswith("-->")
        or s.startswith("[//]:")
        or s == "---"
    )


def quote_aside(lines, i):
    """If lines[i] opens a `> ASIDE:` blockquote, return (body_lines, end)."""
    m = QUOTE_OPEN.match(lines[i])
    if not m:
        return None
    body, j = [m.group(2)], i + 1
    # The quote runs to the first blank line; a line without `>` before then
    # is a lazy continuation, which CommonMark renders inside the quote too.
    while j < len(lines) and lines[j].strip() and not (
        FENCE_OPEN.match(lines[j]) or lines[j].lstrip().startswith("#")
    ):
        body.append(re.sub(r"^\s*> ?", "", lines[j]))
        j += 1
    return [l.rstrip() for l in body], j - 1


def inline_aside(line):
    """If `line` is prose with an inline `ASIDE: ...` tail, return (head, body).

    Skips quotes, a tail inside inline code, and a line that is only the label
    (a bullet or nothing before it), which has no text to hang the marker on.
    """
    if line.lstrip().startswith(">") or not is_prose(line):
        return None
    for m in INLINE_OPEN.finditer(line):
        head = line[: m.start()]
        if head.count("`") % 2:
            continue
        if not re.sub(r"^\s*(?:[-*+]|\d+[.)])\s*", "", head).strip():
            continue
        return head.rstrip(), m.group(1).rstrip()
    return None


def extract_blocks(text, new_counter):
    """Pull footnote/aside fences and `> ASIDE:` quotes out of one chapter.

    Returns (new_text, {placeholder_key: body}). A placeholder marker is glued
    onto the nearest prose line above each block (below, if none above).
    """
    lines = text.split("\n")
    out = []  # (line, in_fence)
    bodies = {}
    pending = []  # placeholders waiting for a prose line below them
    i = 0
    while i < len(lines):
        m = FENCE_OPEN.match(lines[i])
        quote = None if m else quote_aside(lines, i)
        if quote:
            body, j = quote
        elif not m:
            inline = inline_aside(lines[i])
            if inline:
                new_counter[0] += 1
                key = f"new{new_counter[0]}"
                bodies[key] = inline[1]
                marker = f'<sup id="fnref-{key}">[?]({FOOTNOTES}#fn-{key})</sup>'
                lines[i] = inline[0] + marker
            out.append([lines[i], False])
            if pending and is_prose(lines[i]):
                out[-1][0] = lines[i].rstrip() + "".join(pending)
                pending = []
            i += 1
            continue
        else:
            indent, fence, lang = m.group(1), m.group(2), m.group(3).lower()
            close = re.compile(rf"^\s*{re.escape(fence[0])}{{{len(fence)},}}\s*$")
            j = i + 1
            while j < len(lines) and not close.match(lines[j]):
                j += 1
            block = lines[i : j + 1]
            if lang not in FOOTNOTE_LANGS:
                out.extend([l, True] for l in block)
                i = j + 1
                continue
            body = [l[len(indent) :] if l.startswith(indent) else l for l in block[1:-1]]
        new_counter[0] += 1
        key = f"new{new_counter[0]}"
        bodies[key] = "\n".join(body).strip("\n")
        marker = f'<sup id="fnref-{key}">[?]({FOOTNOTES}#fn-{key})</sup>'
        target = next(
            (k for k in range(len(out) - 1, -1, -1) if not out[k][1] and is_prose(out[k][0])),
            None,
        )
        if target is None:
            pending.append(marker)
        else:
            out[target][0] = out[target][0].rstrip() + marker
        # Drop the block and the blank lines that would pile up where it was.
        while out and not out[-1][1] and out[-1][0].strip() == "":
            out.pop()
        i = j + 1
        while i < len(lines) and lines[i].strip() == "":
            i += 1
        out.append(["", False])
    if pending:
        warn("footnote with no prose anywhere in its chapter; marker appended at end")
        out.append(["".join(pending), False])
    return "\n".join(l for l, _ in out), bodies


# --------------------------------------------------------------------------
# FOOTNOTES.md


def parse_footnotes(text):
    """{key: body} for every section in an existing FOOTNOTES.md."""
    bodies, key, buf = {}, None, []

    def flush():
        if key is not None:
            bodies[key] = "\n".join(l for l in buf if not BACKLINK.match(l)).strip("\n")

    for line in text.splitlines():
        m = SECTION.match(line)
        if m:
            flush()
            key, buf = m.group(1), []
        elif line.strip() == ORPHAN_HEADING:
            flush()
            key, buf = None, []
        elif key is not None:
            buf.append(line)
    flush()
    return bodies


def render_footnotes(ordered, orphans):
    out = ["# Footnotes", ""]
    for n, (body, chapter) in enumerate(ordered, 1):
        out += [f'### <a id="fn-{n}"></a>{n}', ""]
        if body:
            out += [body, ""]
        out += [f"[↩]({chapter}#fnref-{n})", ""]
    if orphans:
        out += [ORPHAN_HEADING, ""]
        for k, body in enumerate(orphans, 1):
            out += [f'### <a id="fn-orphan{k}"></a>orphan {k}', ""]
            if body:
                out += [body, ""]
    return "\n".join(out).rstrip("\n") + "\n"


# --------------------------------------------------------------------------


def process_book(book, dry_run):
    src = os.path.join(book, "src")
    summary_path = os.path.join(src, "SUMMARY.md")
    if not os.path.isfile(summary_path):
        sys.exit(f"error: {summary_path} not found")
    footnotes_path = os.path.join(src, FOOTNOTES)

    with open(summary_path) as f:
        summary_old = f.read()
    summary_new = ensure_summary_entry(summary_old)

    footnotes_old = ""
    if os.path.isfile(footnotes_path):
        with open(footnotes_path) as f:
            footnotes_old = f.read()
    bodies = parse_footnotes(footnotes_old)

    # Pass 1: lift new blocks out of every chapter.
    chapters, new_counter, moved = {}, [0], 0
    for path in chapter_paths(summary_new):
        full = os.path.join(src, path)
        if not os.path.isfile(full):
            warn(f"{path} is in SUMMARY.md but does not exist")
            continue
        with open(full) as f:
            old = f.read()
        new, found = extract_blocks(old, new_counter)
        bodies.update(found)
        moved += len(found)
        chapters[path] = (old, new)

    # Pass 2: number every marker in reading order and rewrite it.
    ordered, seen, used = [], {}, set()
    for path, (old, new) in chapters.items():
        rel = os.path.relpath(footnotes_path, os.path.dirname(os.path.join(src, path)))
        rel = rel.replace(os.sep, "/")

        def renumber(m, path=path, rel=rel):
            key = m.group(1)
            if key in seen:
                warn(f"{path}: footnote marker fnref-{key} appears twice; both point at {seen[key]}")
                n = seen[key]
            else:
                if key not in bodies:
                    warn(f"{path}: marker fnref-{key} has no text in {FOOTNOTES}; left empty")
                ordered.append((bodies.get(key, ""), path))
                used.add(key)
                n = seen[key] = len(ordered)
            return f'<sup id="fnref-{n}">[{n}]({rel}#fn-{n})</sup>'

        # Only rewrite markers outside code fences: walk line by line.
        lines, fence = new.split("\n"), None
        for idx, line in enumerate(lines):
            m = FENCE_OPEN.match(line)
            if fence is None and m:
                fence = re.compile(rf"^\s*{re.escape(m.group(2)[0])}{{{len(m.group(2))},}}\s*$")
                continue
            if fence is not None:
                if fence.match(line):
                    fence = None
                continue
            lines[idx] = MARKER.sub(renumber, line)
        chapters[path] = (old, "\n".join(lines))

    orphans = [b for k, b in bodies.items() if k not in used]
    if orphans:
        warn(f"{len(orphans)} footnote(s) in {FOOTNOTES} have no marker in the book; "
             f"kept under '{ORPHAN_HEADING}'")
    footnotes_new = render_footnotes(ordered, orphans)

    changed = []
    writes = [(summary_path, summary_old, summary_new), (footnotes_path, footnotes_old, footnotes_new)]
    writes += [(os.path.join(src, p), o, n) for p, (o, n) in chapters.items()]
    for path, old, new in writes:
        if old != new:
            changed.append(os.path.relpath(path, book))
            if not dry_run:
                with open(path, "w") as f:
                    f.write(new)

    verb = "would change" if dry_run else "changed"
    print(f"{book}: {len(ordered)} footnote(s), {moved} newly moved; "
          f"{verb}: {', '.join(changed) if changed else 'nothing'}")


def main(argv):
    dry_run = "--dry-run" in argv
    books = [a for a in argv if a != "--dry-run"]
    if not books:
        sys.exit(__doc__)
    for book in books:
        process_book(book.rstrip("/"), dry_run)


if __name__ == "__main__":
    main(sys.argv[1:])
