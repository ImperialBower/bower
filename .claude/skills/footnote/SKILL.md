---
name: footnote
description: Move ```footnote / ```aside fenced blocks and `> ASIDE:` / `> FOOTNOTE:` blockquotes out of an mdBook's chapters into a FOOTNOTES.md page at the end of SUMMARY.md, leave a numbered link glued to the text where each one was, link each note back to its spot, and renumber every footnote in reading order. Use when the user types /footnote, or asks to "collect the footnotes", "move the asides to the footnotes page", "renumber the footnotes", "fix footnote order", or adds a footnote/aside block to a book in this repo — even if they don't say /footnote.
---

# /footnote

Books in this repo live under `books/<name>/` (mdBook roots with `book.toml`,
chapters in `src/`, table of contents in `src/SUMMARY.md`). Authors drop notes
into a chapter while they write, either as a fenced block or as a blockquote
whose first line starts with `ASIDE:` or `FOOTNOTE:`:

````markdown
The Rust core group learned from the pioneers that went before them.

```aside
One of my favorite programming books is *Effective Java*.
```

The `std` library is going to be your bat utility belt.

> ASIDE: IDK why I am always using militaristic references when I talk
> about code.
````

This skill lifts those blocks out to one `FOOTNOTES.md` page and keeps the
numbering honest. All of the work is done by a bundled script, so the result
is the same on every run and a second run changes nothing.

## What to run

```bash
python3 .claude/skills/footnote/scripts/footnotes.py books/<name> [--dry-run]
```

Pick the book from the request. If the user names none, use the book they are
working in (recently edited chapters, `git status`); if that is unclear, run it
on every directory in `books/` that has a `src/SUMMARY.md`. The script takes
several book directories at once.

Use `--dry-run` first only when the user asks to preview; otherwise just run it.

## What the script does

1. **SUMMARY.md** — makes `[Footnotes](FOOTNOTES.md)` the very last chapter.
   mdBook only allows a plain link after the numbered chapters if a `---`
   separator comes first, so it adds one when needed. If the entry already
   exists elsewhere, it is moved to the end.
2. **Lift blocks** — two kinds of block are removed from their chapter:
   - a fence whose language is `footnote` or `aside` (any case, backticks or
     tildes); its content goes to FOOTNOTES.md verbatim, so it can hold any
     markdown.
   - a blockquote whose first line is `> ASIDE:` or `> FOOTNOTE:` (any
     case). The label may be bold or italic, with the colon inside or
     outside: `> **ASIDE:**`, `> **ASIDE**:`, `> _ASIDE:_`. The quote runs
     to the next blank line. The `>` markers and the label are stripped; the
     rest goes over as-is. Ordinary blockquotes are left alone.
   - an inline tail on a prose line: `...are immutable. ASIDE: As someone
     who...`. Upper-case `ASIDE:` / `FOOTNOTE:` preceded by whitespace and
     some text, running to the end of the line. The marker replaces the tail
     in place. Ignored inside inline code, in `>` quotes, and when nothing but
     a list bullet comes before it.
3. **Marker** — a superscript link is glued, with no space, onto the end of
   the nearest prose line above where the block was:
   `...before them.<sup id="fnref-3">[3](../FOOTNOTES.md#fn-3)</sup>`.
   Headings, HTML comments (including `<!-- bower ... -->` directives) and
   code are skipped when picking that line.
4. **Renumber** — walks chapters in SUMMARY order, top to bottom, and numbers
   every marker 1, 2, 3… Existing footnotes keep their text and follow their
   marker, so moving a paragraph or adding a note earlier in the book
   renumbers everything after it.
5. **FOOTNOTES.md** — rewritten from scratch each run. Each note is a
   `### <a id="fn-N"></a>N` heading, the text, and a
   `[↩](<chapter>#fnref-N)` link back to the marker.

Editing a note's text directly in FOOTNOTES.md is fine: the script keeps the
body and only regenerates the heading and the back link.

## Read the warnings

The script prints warnings to stderr. Pass them on to the user; don't silently
fix them, because each one means the author's intent is unclear:

- **no marker in the book** — the marker was deleted from the chapter but the
  note still exists. It is kept under `## Unreferenced` at the bottom of
  FOOTNOTES.md rather than lost. Ask whether to delete it or put the marker
  back.
- **appears twice** — a marker was copy-pasted. Both copies point at one note.
- **no text** — a marker whose note is missing from FOOTNOTES.md.
- **in SUMMARY.md but does not exist** — a chapter file is missing; its
  footnotes were not scanned.

## Report

Afterwards, tell the user in a few lines: how many footnotes the book has, how
many were newly moved, which files changed, and any warnings. Show one marker
line as an example if blocks were moved this run.

## Not handled

Only chapters listed in SUMMARY.md are scanned. A file in `src/` that isn't
linked from SUMMARY.md (drafts, `old/`) keeps its asides; mention any you
notice, since they'll be picked up once the chapter is added to SUMMARY.md.
