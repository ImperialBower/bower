---
type: Component
title: The bowery block — a checked poker table in any chapter
description: A ```bowery fence holding a bowery table config, checked against pkcore's hand rules at build time, rendered as a live <bowery-table> in HTML and a drawn still on paper (EPIC-21).
tags: [component, rendering, embed, tables]
timestamp: '2026-11-07T00:00:00Z'
---

# What it is

A fence whose info string is exactly `bowery`, with **no directive above it**,
holds a [bowery](https://github.com/ImperialBower/bowery) `Config` in YAML
plus two keys bower consumes:

````markdown
```bowery
mode: interactive
hand: ../hands/the_hand.yaml
view: all
seat: 4
start: flop
still: river
```
````

- `hand:` — a YAML file beside the chapter (it must sit under `src/`), which
  bower reads and puts in the config.
- `still:` — the moment paper draws. Defaults to the config's `start`; for a
  recorded hand with none, its final moment.

It is the one embed bower knows by name. Every other embed's configuration is
opaque to bower; a poker table's config can be *false* — pkcore once shipped
The Hand wrong in seven ways (pkcore DEFECT_040) — so this one is checked. See
[embeds bower names are checked](/decisions/embeds-named-by-bower.md).

# Checked, located, all at once

`build`, `verify`, `publish` and the [preprocessor](/architecture/mdbook-bower.md)
check every block with bowery's `Checked::new`, which runs pkcore's hand rules
and bowery's config rules. Every problem prints as `chapter:line: …`; a hand
finding is placed at the `hand:` line and names the file. `verify` counts a
false table into its exit status and still judges every step.

# What each target gets

| Target | Rendering |
|---|---|
| HTML | `<bowery-table>` with the checked config inline and the still as its fallback. The chapter's first table loads the module. `print.html` and `file://` keep the still. |
| epub, PDF | An SVG drawn by bowery's own renderer (`bowery/<chapter>-<n>.svg`, generated, never in `src/`) plus a line linking the live table at `[book] site`. |

The book vendors the bowery release's browser build under `src/bowery/`; its
`package.json` version must equal the `bowery` crate bower links, or the build
fails naming both. Rust for Failures pins it with `bowery/bowery.lock` and
`make bowery-fetch` / `bowery-check` / `bowery-e2e`.

# The boundary is the render layer

No directive key, no `Block` kind, no planner change, no
[`bower.lock`](/config/bower-lock.md) change: to the
[kernel](/architecture/crate-bower-core.md) a `bowery` fence is ordinary
content. It lives in `bower/src/tables.rs` behind the default-on **`tables`**
cargo feature, which links the optional `bowery` and `pkcore` crates. Without
it (`make minimal`, via `tables_off.rs`) the fence is an ordinary code block,
byte for byte.

A `bowery` fence is found the way the kernel finds every fence — three or more
backticks at a line start, indentation ignored — so one shown inside a `~~~`
fence or a multi-line comment is still checked. Show an example inside a longer
backtick fence instead.

# History

It replaced EPIC-19's pkarena0-web table embed, whose `play/` tooling,
`theme/table.*` and four Make targets were removed. It depends on EPIC-20,
which shipped bowery as its own repository (v0.1.0, 22 October 2026). Built
25 October 2026 against bowery v0.3.0, PR #20. It has linked and vendored
bowery v0.4.0 since 23 December 2026.

# Citations

[1] `bower/src/tables.rs`, `bower/src/tables_off.rs`, `bower/Cargo.toml` (`tables` feature)
[2] [`bower-spec.md` §17.1](/references/bower-spec.md), `docs/EPIC-21_Bowery_Block.md`, `docs/EPIC-20_Bowery.md`
[3] Commit `278d962` (PR #20)
