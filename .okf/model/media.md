---
type: Domain Concept
title: Section media — recordings bound to the book
description: A media sheet binds the author's audio or video to a chapter's sections and steps, and a digest of the text says when a recording has gone stale (EPIC-26).
tags: [model, kernel, media, rendering]
timestamp: '2026-12-23T00:00:00Z'
---

# Section

A heading and the text under it, down to the next heading of any level:
`Section { id, title, level, loc, text }`, from `Chapter::sections()`. Only ATX
headings outside fences and HTML comments count. `id` is the anchor mdBook
gives the heading, computed by mdBook's rule and pinned against a real build in
`make slow`. A `{#id}` attribute is honoured, so an author can pin an id before
renaming a heading.

# The sheet

`media/x.media` is for `src/x.md`. It has the line format of
[the step manifest](/model/manifest.md): `format 1`, comments, one mark a line.

```text
format 1
audio hi-jeffercodians  file="ch01.m4a" at=1:42 text=41d0c7aa90e2b6f1
video step:cargo-init   file="cargo-init.mp4" at=0:00 poster="cargo-init.jpg"
```

`MediaSheet` keeps every line as written; stamping changes only `text=`. Files
are plain paths under `media/files/`. Bower never opens one.

# The plan

`MediaPlan::resolve(&BookSource, &BookPlan)` binds each mark, and is a fold of
its own: `BookPlan` never sees a sheet, so no lock line, tag or SHA moves. A
mark ends where the next one in the same file starts, in any chapter. False
marks are [located errors](/model/errors.md) in the sheet.

# Narration

| State | Meaning | Fails `bower media` |
|---|---|---|
| `Unnarrated` | no mark | no |
| `Unstamped` | a mark nobody has signed | no |
| `Narrated` | the text is what was signed | no |
| `Stale` | the text has changed since | **yes** |

The digest covers what a listener could hear: directive lines, blank lines and
trailing spaces are left out, code stays in.

# On the page

`Media::renders` adds a control after each bound heading or step anchor,
through `Renders::insert_after`. In HTML that is a link `media.js` turns into a
button and one player, or a `<video>`. On paper it is a line linking to the
hosted section (`Media::listen_url`, the one place that URL is built), or
nothing without `site`. The step of a never-revealed answer gets no control.

# Citations

[1] `bower-core/src/section.rs`, `bower-core/src/media.rs`, `bower/src/media.rs`, `bower/src/media.js`
[2] [`bower-spec.md` § 18](/references/bower-spec.md)
[3] `docs/EPIC-26_Section_Media.md`
