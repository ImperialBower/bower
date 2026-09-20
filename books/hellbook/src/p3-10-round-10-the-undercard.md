# Round 10: The Undercard

The main event is over. The gate is green, the loopholes are closed, and
every judge scores every fight. What's left are the bouts nobody bought a
ticket for: things no tool in the gate checks, so only a human reading
carefully will ever catch them.

## The manifest points at the wrong repo

```toml
repository = "https://github.com/devplaybooks/rust_worlds_simplest_kata"
```

This kata lives at `hell_in_a_cell_kata_rust_edition`. The manifest still
points at its ancestor, the World's Simplest Kata. crates.io would link to the
wrong place, and so would `cargo info` and anything else that reads the
metadata. Nothing fails. It's just wrong, quietly, forever.

<!-- bower repo="hellbook" step="r10-undercard" file="Cargo.toml" op="replace" msg="round 10: the manifest points at this kata" -->

```toml
[package]
name = "worlds_simplest_kata"
version = "0.1.3"
authors = ["electronicpanopticon <gaoler@electronicpanopticon.com>"]
edition = "2024"
rust-version = "1.85.0"
description = "A kata to learn how to fix basic issues with rust code."
# bower:show
repository = "https://github.com/devplaybooks/hell_in_a_cell_kata_rust_edition"
# bower:show end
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

Should the package itself be renamed, too? It's still `worlds_simplest_kata`.
That's a judgment call. Renaming a crate breaks every `use` of it, and the
kata's own `main.rs` and doc test would have to follow. I'd leave the name
alone, and fix the pointer.

> ✍️ **EDITOR:** Your call on whether the crate name stays. If it should
> change, it's one more step here: `Cargo.toml`, `main.rs`, and the doc test.

## Out of the ring

A few more things the gate will never see. They're outside what this book
replays, but they're worth a look before you call the kata done:

- **`Cargo.lock` is in `.gitignore`.** The comment in that file repeats old
  advice: commit the lock file for executables, ignore it for libraries. This
  package is both, and since
  [2023](https://blog.rust-lang.org/2023/08/29/committing-lockfiles/) Cargo's
  guidance is to commit it by default. A committed lock file makes CI builds
  reproducible.
- **The dev container is a museum piece.** `ubuntu:18.04` reached the end of
  its standard support in 2023. The `matklad.rust-analyzer` extension ID was
  retired years ago in favor of `rust-lang.rust-analyzer`, and
  `terminal.integrated.shell.linux` is a VS Code setting that no longer does
  anything.
- **`cargo test --all`.** `--all` is a deprecated alias for `--workspace`. It
  still works, but it's the kind of thing that stops working on the day you
  least expect it.
- **`dtolnay/rust-toolchain@master`** pins an action to a moving branch, so
  whatever lands on `master` runs in your CI with `contents: read` on your
  repo. That's
  [a supply-chain risk worth weighing](https://docs.github.com/en/actions/security-for-github-actions/security-guides/security-hardening-for-github-actions#using-third-party-actions).
  Pinning to a commit SHA is the hardened option.

> ✍️ **EDITOR:** Decide which of these, if any, the kata *intends* as
> defects. If the dev container is meant to be fixed, it could become a real
> round, replayed like the others.

> 💡 **LESSON:** A green gate means that everything the gate checks is fine.
> It's silent about everything else. Know what your gate doesn't check.
