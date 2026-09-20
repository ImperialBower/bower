# The Manifest

Every Rust project starts with a `Cargo.toml`. It's the manifest: the tale of
the tape for your crate. Name, weight class, reach, what edition of the
language it fights under, and what rules it agreed to before it stepped into
the cell.

Here's the kata's, exactly as it was delivered to you:

<!-- bower repo="hellbook" step="kata" file="Cargo.toml" expect="compile_fail" msg="the kata, as delivered" -->

```toml
[package]
name = "worlds_simplest_kata"
version = "0.1.3"
authors = ["electronicpanopticon <gaoler@electronicpanopticon.com>"]
edition = "2024"
rust-version = "1.72.1"
description = "A kata to learn how to fix basic issues with rust code."
repository = "https://github.com/devplaybooks/rust_worlds_simplest_kata"
license = "GPL-3.0-only"
keywords = ["rust", "kata", "linting", "xUnit", "CI-CD"]

# See more keys and their definitions at https://doc.rust-lang.org/cargo/reference/manifest.html

[dependencies]

[lib]
name = "worlds_simplest_kata"
path = "src/lib.rs"

[[bin]]
name = "worlds_simplest_kata"
path = "src/main.rs"

[lints.clippy]
pedantic = "warn"
```

## Reading the tape

The [Cargo Book](https://doc.rust-lang.org/cargo/reference/manifest.html) has
the full list of keys. The ones worth your attention here:

- **`edition`** — Rust ships breaking changes to the *language* in editions:
  2015, 2018, 2021, and 2024. An edition is an opt-in contract. Code written
  for 2015 still compiles today, because it says it is 2015 code.
- **`rust-version`** — the oldest compiler this crate promises to build on,
  also called the *Minimum Supported Rust Version*, or MSRV. It's a promise to
  your users, and Cargo holds you to it.
- **`license`** — an [SPDX](https://spdx.org/licenses/) identifier. It should
  agree with the `LICENSE` file sitting at the root of the repo.
- **`[lib]` and `[[bin]]`** — this one package builds two things: a library
  that holds the code, and a binary that calls it. The single brackets on
  `[lib]` and the double brackets on `[[bin]]` are not a typo. A package can
  have at most one library but any number of binaries, and double brackets
  are TOML's way of saying "an array of these."
- **`[lints.clippy]`** — lint configuration that lives in the manifest
  instead of scattered through the source. `pedantic = "warn"` turns on
  Clippy's [pedantic group](https://doc.rust-lang.org/clippy/lints.html#pedantic).
  More on Clippy when we meet the referee.

> ✍️ **EDITOR:** A story about Cargo, or about the first time a manifest
> ruined your day, would sit well here. Something short. The reader is still
> lacing up their gloves.

> 🥊 **CORNER ADVICE:** Every key in this file is a claim. Before you touch the
> code, ask of each one: *is this true?*
