---
type: CLI Command
title: bower publish
description: Folds the book into one render plan and hands it to a renderer — html, epub, or pdf — with every external tool checked by name before anything is written.
tags: [command, rendering, pdf, epub]
timestamp: '2026-11-07T00:00:00Z'
---

# Usage

```
bower --book <DIR> publish --target <html|epub|pdf> [-o|--out <DIR>]
```

`--target` is **required**; `--out` defaults to `published`.

# The render plan

Publishing is a pure fold, the same discipline the kernel applies to trees:

```rust
RenderPlan { target, meta, version, chapters, parts, assets }
```

`RenderedChapter { path, title, markdown }`, where the title comes from the
first `#` ATX heading, else the path. Because the fold is pure, most of
`bower/tests/publish.rs` asserts against the plan with **no renderer installed**.

All targets share one display-marker engine and differ in exactly one rule — see
[display markers and elision](/model/display-markers.md).

# Parts on paper (EPIC-17)

`parts: Vec<RenderedPart { title, before }>` carries the `# Part` titles of
`SUMMARY.md`, each naming the chapter it precedes. epub and PDF get a divider
page from `part_divider` — the title as a level-1 heading between two Typst
`#pagebreak(weak: true)` fences, which epub simply drops. The HTML target
ignores parts: mdBook draws its own. Dividers share the chapter count when
files are named, so a book without parts keeps its file names. (Not to be
confused with a block's `part=` key, which splits one file across several
fences — see [the directive](/model/directive.md).)

# Assets, and nested chapters

`assets` lists every non-markdown file under `src/`. mdBook copies them itself,
so HTML ignores the list; pandoc and Typst are handed only what Bower writes,
and would otherwise render a book with holes in it.

A chapter in a subdirectory (`src/prelude/…`) links its images relative to
itself, but pandoc and Typst see one flattened document based at `src/`.
`rebase_asset_links` rewrites those links so they resolve from `src/` — only
links that land on a known asset; URLs, `#` anchors, `/`-rooted paths, and links
to other chapters are left alone, and a top-level chapter is untouched. Not
applied for HTML (cb6063f).

# Embedded apps: live on the page, still on paper

Two kinds of block are a program in HTML and a picture everywhere else:

| Block | HTML | epub / PDF |
|---|---|---|
| A ```` ```bowery ```` table (the `tables` feature, EPIC-21) | A live `<bowery-table>` | A drawn still |
| A [REPL control](/model/repl.md) (EPIC-25) | The transcript with a live prompt, backed by a wasm module the repo's `repl_build` command builds in the bound step's tree | The transcript, as text |

See [the bowery block](/architecture/bowery-block.md). A failing `repl_build`
fails the HTML render with `repl_build \`…\` failed in the bound step's tree`;
a repo with no `repl_build` renders its transcripts only.

# Preflight: every tool named before anything is written

The `Renderer` trait is `preflight()` + `render()`, and `preflight()` runs
before any output. `tool_present` probes `<tool> --version`.

| Target | Needs | Install hint given on failure |
|---|---|---|
| `html` | `mdbook`, then `mdbook-bower` on `PATH` | `cargo install mdbook`; `cargo build -p bower && export PATH="$PWD/target/debug:$PATH"` |
| `epub` | `pandoc` | `brew install pandoc` |
| `pdf` | `pandoc`, `typst`, plus a font check | `brew install typst` |

Because `book.toml` declares `[preprocessor.bower]`, an `html` build without
`mdbook-bower` **fails** rather than rendering a book whose directives were
never applied.

# The PDF route, and why it is not LaTeX

`pandoc --to typst`, then `typst compile` — not `pandoc --to pdf`. EPIC-07 Phase
0 measured LaTeX as non-reproducible even with `SOURCE_DATE_EPOCH` and
`FORCE_SOURCE_DATE`; Typst is byte-identical with `SOURCE_DATE_EPOCH` alone.

That epoch is `bower.toml`'s `epoch` — the same value that pins commit SHAs. One
configured instant makes the git history and the PDF reproducible together.

`template.typ` is found by convention beside `book.toml` and is **prepended** as
a preamble, since Typst's `#set` rules apply forward.

Because the preamble replaces pandoc's standalone template, Bower must also
supply the helper functions pandoc's Typst writer *calls* but does not emit.
`PANDOC_TYPST_HELPERS` defines them. Which ones matter depends on the pandoc
version: 3.11 emits `#quote(block: true)` and `#divider()`, both in Typst's
standard library, while Ubuntu 24.04's pandoc emits `#blockquote[…]` and
`#horizontalrule`, which are not. Without the shim, **every book containing an
[exercise](/model/exercise.md) failed to build a PDF on the pandoc most readers
have** — an exercise box is a block quote outside HTML. An unused `#let` emits
no content, so defining a helper the installed pandoc never calls cannot move a
byte of the PDF.

Every font the template names is checked against `typst fonts` output first; a miss is reported as a missing
tool. That check exists because silent font substitution had already hidden a
real bug — see [display markers](/model/display-markers.md).

# Covers

Two files by convention beside `book.toml`: `cover.svg` (the title band —
required, no svg means no cover) and optional artwork, matched in the fixed
order `cover.png`, `cover.jpg`, `cover.jpeg` so directory iteration cannot
change the artifact.

`compose_cover` stacks them into **one 1600×2400 SVG** (an 800px title band over
1600px of artwork), with the artwork embedded as a `data:` URI so the result is
self-contained — pandoc's and Typst's working directories differ. Artwork uses
`preserveAspectRatio="xMidYMid slice"`, so it crops rather than letterboxes.

Both renderers receive the same bytes — pandoc as `--epub-cover-image`, Typst as
a full-bleed first page with the page counter reset afterwards — so the epub and
the PDF cannot show different covers. The composition is a pure function, so it
is tested with no renderer installed.

# Artifact naming

`slug(title)` plus `_{version}` when the book declares one:

```
rust-for-failures_0.1.0.epub
hello-playbook.epub
```

# Citations

[1] `bower/src/publish.rs`, `bower/src/render.rs`, `bower/src/repl.rs`, `bower/src/tables.rs`
[2] `docs/EPIC-06_Publish.md`, `docs/EPIC-07_Pdf.md`, `docs/EPIC-17_Chapter_Grouping.md`, `docs/EPIC-21_Bowery_Block.md`, `docs/EPIC-25_Repl.md`, [`bower-spec.md` §13, §17](/references/bower-spec.md)
[3] Commits 0871549 (parts), cb6063f (nested asset links)
