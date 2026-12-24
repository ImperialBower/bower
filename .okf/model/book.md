---
type: Domain Concept
title: Book source
description: The pure input to the kernel — chapters in reading order, an optional block library, and binary assets — with no filesystem behind it.
tags: [model, kernel, input]
timestamp: '2026-11-07T00:00:00Z'
---

# What it is

`BookSource` is everything the [kernel](/architecture/domain-kernel.md) is
allowed to see. It is handed in by the caller as values; the kernel never opens
a file to get it.

| Field | Type | Meaning |
|---|---|---|
| `chapters` | `Vec<Chapter>` | Reading order — which is `SUMMARY.md` order, and therefore the default [step order](/model/ordering.md). |
| `parts` | `Vec<PartMark>` | Book part titles (EPIC-17), in reading order. Empty for a book without parts. **The planner never reads them.** |
| `library` | `BTreeMap<String, String>` | The block library, addressed by the `include=` key on a [directive](/model/directive.md). |
| `assets` | `BTreeMap<String, Vec<u8>>` | Raw bytes for `op="copy"`. |
| `media` | `BTreeMap<String, String>` | [Media sheets](/model/media.md), by path. The planner never reads them. |

Constructed in tests and doc examples with `BookSource::from_chapters`.

# Book parts

A `# Part title` line in `SUMMARY.md` becomes a
`PartMark { title, first }` — the title and the path of the first chapter
under it. It says where a part opens, not where it closes, because mdBook does
not either. `BookSource::with_parts(marks)` checks the marks against the
chapters and returns the first `PartError`:

| `PartError` | Rule |
|---|---|
| `UnknownChapter` | `first` names no chapter in the book. |
| `OutOfOrder` | A mark opens before the mark ahead of it. |
| `Shared` | Two marks open at one chapter, so the first part is empty. |
| `Untitled` | A title of nothing but whitespace. |

`part_at(chapter)` finds the mark that opens there. Parts group chapters for a
reader and mean nothing to a generated repository: a property test
(`plan_ignores_parts`) pins that. They reach the epub and PDF as divider pages
— see [`bower publish`](/commands/publish.md) and
[book parts are marks](/decisions/book-parts-are-marks.md).

Not to be confused with [fence parts](/model/parts.md) (`part="name"`, EPIC-24),
which split one block across several fences.

# Assets come from the loader

The kernel stays pure: `BookSource::copy_sources()` lists every `src` an
`op="copy"` block names, and the CLI's `BookLoader::with_assets` reads exactly
those files into `assets` (`df98587`). A `src` that leaves the book is refused
there (`LoadError::UnsafeAsset`); a missing file is left for the kernel to
report as `AssetMissing`. `mdbook-bower` calls `with_assets` too. Before this,
`assets` was always empty outside tests.

# Chapter

`Chapter { path, text }`. Its `stem()` strips directories and the `.md` suffix
— `src/ch01-ranks.md` becomes `ch01-ranks` — and that stem is what derives
commit subjects and auto step ids. See [steps](/model/step.md).

# Location

`Location { chapter: String, line: usize }`, 1-based. Its `Display` is
deliberately grep-shaped:

```
src/ch03.md:42
```

Every [error](/model/errors.md) and every step anchor carries one. This is the
single mechanism that lets Bower say *which line of which chapter* is wrong,
rather than merely that something is.

# Repo catalog

The book declares which repositories exist; a [directive](/model/directive.md)
naming any other is an `UnknownRepo` error.

- `RepoName(pub String)`
- `RepoSpec { keep_region_markers: bool, show_region_markers: bool }`
- `RepoCatalog(pub BTreeMap<RepoName, RepoSpec>)`

`keep_region_markers` leaves `// bower:begin/end` markers in the materialized
tree. `show_region_markers` (`23d872b`) shows them on the page, and follows
`keep_region_markers` unless the book says otherwise — a book that teaches
regions shows them even when its repo strips them.

`RepoSpec` holds **only settings that affect pure computation**. Remotes,
identities, and verify commands are the replay layer's business and never cross
into the kernel — [`bower.toml`](/config/bower-toml.md) projects the catalog and
drops the rest. A test (`config__catalog_carries_only_kernel_settings`) pins that
boundary by equality.

# Why this shape matters

Because the input is a value, the [plan](/model/plan.md) is a pure function of
it. That is what makes [determinism](/architecture/invariants.md) provable rather
than hoped for, and it is why the mdBook preprocessor, the CLI, and the
publishing pipeline can all be consumers of one kernel without any of them
owning a second copy of the grammar.

# Citations

[1] `bower-core/src/source.rs`, `bower/src/loader.rs`, `bower/src/mdbook_bower.rs`
[2] [`bower-spec.md` §2, §8](/references/bower-spec.md), `docs/EPIC-17_Chapter_Grouping.md`
[3] `bower-testkit/tests/properties.rs` (`plan_ignores_parts`)
