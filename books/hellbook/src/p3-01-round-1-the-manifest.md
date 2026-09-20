# Round 1: The Manifest

Last warning. From here on, everything is a spoiler.

The first thing any fighter does is try the obvious move: build it.

<!-- bower repo="hellbook" output="check" -->

```text
error: failed to parse manifest at `Cargo.toml`

Caused by:
  rust-version 1.72.1 is incompatible with the version (1.85.0) required by the specified edition (2024)
```

We haven't even reached the code. Cargo refuses to *read the manifest*.

It's insane how good the Rust toolchain is at spelling out exactly what's
wrong. `edition = "2024"` needs at least Rust 1.85.0, the release that
[stabilized the 2024 edition](https://blog.rust-lang.org/2025/02/20/Rust-1.85.0/).
Meanwhile, `rust-version = "1.72.1"` promises that this crate builds on a
compiler that doesn't even know the 2024 edition exists. Both claims can't be
true, so Cargo won't go any further.

## The wrong fix

The tempting fix is to set `rust-version` to whatever you happen to have
installed. Run `rustc --version`, see `1.98.1`, type it in, and watch the
error go away.

It goes away on your laptop. Then you push, and the referee disagrees. Look at
the test matrix again:

```yaml
      matrix:
        rust: [stable, 1.85.0]
```

The workflow tests on 1.85.0 *on purpose*. If the manifest claims the crate
needs 1.98.1, then Cargo on the 1.85.0 runner refuses to build it, because the
crate says, correctly, that the compiler is too old. You'd have fixed the
local build by breaking half of the CI matrix.

`rust-version` isn't "the compiler I use." It's the **oldest** compiler you
promise to support, and the CI matrix is where that promise gets checked.

## The right fix

The edition's floor and the CI's floor agree: 1.85.0.

<!-- bower repo="hellbook" step="r1-manifest" file="Cargo.toml" op="replace" expect="compile_fail" msg="round 1: rust-version matches the edition and the CI floor" -->

```toml
[package]
name = "worlds_simplest_kata"
version = "0.1.3"
authors = ["electronicpanopticon <gaoler@electronicpanopticon.com>"]
edition = "2024"
# bower:show
rust-version = "1.85.0"
# bower:show end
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

Now Cargo gets past the manifest, and the fight moves into the code:

<!-- bower repo="hellbook" output="check" -->

```text
error[E0308]: mismatched types
  --> src/lib.rs:21:9
   |
20 |     pub fn  hello__world() -> &'static str {
   |                               ------------ expected `&'static str` because of return type
21 |         Hello::hello("wirld!".to_string())
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `&str`, found `String`
   |
help: consider borrowing here
   |
21 |         &Hello::hello("wirld!".to_string())
   |         +

For more information about this error, try `rustc --explain E0308`.
error: could not compile `worlds_simplest_kata` (lib) due to 1 previous error
```

> 💡 **LESSON:** A version number in a manifest is a promise to other people,
> not a description of your machine. Test the promise, which is exactly what
> the matrix does.

> ✍️ **EDITOR:** Room for an MSRV war story, or your take on how aggressively
> a library should raise its MSRV.
