---
type: CLI Command
title: bower media
description: Reports which sections have a recording and which recordings no longer match their text; writes a media sheet and signs one.
tags: [command, media, drift]
timestamp: '2026-12-23T00:00:00Z'
---

# Usage

```
bower --book <DIR> media [--init <CHAPTER> | --record]
```

# The report

Per chapter with a [media sheet](/model/media.md): each section and marked step
as `narrated`, `unnarrated`, `unstamped` or `STALE`, then a count. Notes follow
for a file that is not on disk and a video with no captions; they never fail
the command. A stale mark or a false one does.

# `--init <CHAPTER>`

Writes the chapter's sheet with every section commented out, so the book still
builds. The chapter is named by path, file name or stem. An existing sheet is
never overwritten.

# `--record`

Stamps every mark in the book with its text as it is now: the author's
signature that the recording says what the section says. Written through a
temporary file and a rename. A second run changes nothing.

# Citations

[1] `bower/src/media.rs`, `bower/src/main.rs`, `bower/tests/media.rs`
