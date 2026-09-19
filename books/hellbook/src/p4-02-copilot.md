# CoPilot

> *In this corner... weighing in at several hundred billion parameters...
> Sam Altman's and Satya Nadella's purloined AI love child, currently
> infesting every Microsoft application it can sink its binary claws into...*

GitHub will review your pull requests with CoPilot, and it will write them,
too. So we handed the kata to CoPilot and let it open a pull request.

Its attempt is preserved on the
[`copilot/make-code-green`](https://github.com/folkengine/wsk_CoPilot2/tree/copilot/make-code-green)
branch, as a single commit: *"Fix build errors and bugs in lib.rs, main.rs,
and Cargo.toml."* CoPilot fought an earlier cut of the kata, one with a
`#![warn(clippy::pedantic)]` line at the top of `lib.rs`, package version
0.1.2, and `license = "GPL-3"`. None of those lines are on the scorecard, so
this book replays CoPilot's edits, line for line, onto the kata as delivered in
Part II. The result lives on a branch named `copilot`.

> ✍️ **EDITOR:** Record the conditions: the date, the CoPilot surface (PR
> agent? review? chat in the IDE?), the model if GitHub disclosed it, and the
> exact prompt. See *Rules of Engagement*. Link the original PR, if there
> was one.

## What it changed

The manifest: `rust-version` goes to 1.85.0. That's the right number, and for
the right reason. It didn't fall into the trap of pinning to the newest
compiler.

<!-- bower repo="hellbook" step="copilot" branch="copilot" from="kata" file="Cargo.toml" op="replace" expect="test_fail" msg="CoPilot's attempt, as handed in" -->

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

The library: the doc link, the doc test, the double space, the return type,
the name, and the typo. Seven lines, and every one of them right.

<!-- bower repo="hellbook" step="copilot" branch="copilot" file="src/lib.rs" op="replace" -->

```rust
pub struct Hello;

// bower:show
/// The [Hello] project is a simple hello world program. It comes with two methods:
// bower:show end
///
/// 1. `hello` - This method takes a `String` and returns `Hello, {name}!`.
/// 2. `hello_world` - A default method that returns `Hello, world!`.
///
/// ```
/// use worlds_simplest_kata::Hello;
///
/// let hello = Hello::hello("everyone".to_string());
// bower:show
/// assert_eq!("Hello, everyone!", hello);
// bower:show end
///
/// ```
impl Hello {
    // bower:show
    pub fn hello(name: String) -> String {
        format!("Hello, {}!", name)
    }

    pub fn hello_world() -> String {
        Hello::hello("world".to_string())
    }
    // bower:show end
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hello_world() {
        // bower:show
        assert_eq!("Hello, world!", Hello::hello_world());
        // bower:show end
    }
}
```

And the binary, following the rename:

<!-- bower repo="hellbook" step="copilot" branch="copilot" file="src/main.rs" op="replace" -->

```rust
use worlds_simplest_kata::Hello;

fn main() {
    println!("{}", Hello::hello_world());
}
```

## What the referee said

<!-- bower repo="hellbook" output="verify" -->

```text
cargo test --all
[...]
test src/lib.rs - Hello (line 8) ... ok
[...]
cargo clippy -- -Dclippy::all -Dclippy::pedantic
error: this method could have a `#[must_use]` attribute
  --> src/lib.rs:16:12
   |
16 |     pub fn hello(name: String) -> String {
   |            ^^^^^
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#must_use_candidate
   = note: `-D clippy::must-use-candidate` implied by `-D clippy::pedantic`
   = help: to override `-D clippy::pedantic` add `#[allow(clippy::must_use_candidate)]`
help: add the attribute
   |
16 ~     #[must_use]
17 ~     pub fn hello(name: String) -> String {
   |

error: this argument is passed by value, but not consumed in the function body
  --> src/lib.rs:16:24
   |
16 |     pub fn hello(name: String) -> String {
   |                        ^^^^^^ help: consider changing the type to: `&str`
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#needless_pass_by_value
   = note: `-D clippy::needless-pass-by-value` implied by `-D clippy::pedantic`
   = help: to override `-D clippy::pedantic` add `#[allow(clippy::needless_pass_by_value)]`

error: variables can be used directly in the `format!` string
  --> src/lib.rs:17:9
   |
17 |         format!("Hello, {}!", name)
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#uninlined_format_args
   = note: `-D clippy::uninlined-format-args` implied by `-D clippy::pedantic`
   = help: to override `-D clippy::pedantic` add `#[allow(clippy::uninlined_format_args)]`
help: change this to
   |
17 -         format!("Hello, {}!", name)
17 +         format!("Hello, {name}!")
   |

error: this method could have a `#[must_use]` attribute
  --> src/lib.rs:20:12
   |
20 |     pub fn hello_world() -> String {
   |            ^^^^^^^^^^^
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#must_use_candidate
help: add the attribute
   |
20 ~     #[must_use]
21 ~     pub fn hello_world() -> String {
   |

error: could not compile `worlds_simplest_kata` (lib) due to 4 previous errors
make: *** [clippy] Error 101
```

<!-- bower repo="hellbook" branch="copilot" pr="CoPilot's attempt at the kata" -->

```markdown
CoPilot's changes to the Hell in a Cell kata, replayed as handed in.
See Part IV, "CoPilot", for the round-by-round scoring.
```

## Scoring the fight

| # | Defect | CoPilot |
|---|---|---|
| 1 | `rust-version` vs. `edition` | ✅ 1.85.0 |
| 2 | …without breaking the 1.85.0 matrix entry | ✅ |
| 3 | `&'static str` vs. `String` | ✅ returns `String` |
| 4 | `hello__world` dunder | ✅ renamed |
| 5 | …in all three places | ✅ lib, test, `main.rs` |
| 6 | Two spaces in `format!` | ✅ |
| 7 | `wirld` | ✅ |
| 8 | Double `!` | ✅ (by removing it from the caller) |
| 9 | Doc test expects a period | ✅ |
| 10–12 | Clippy pedantic | ❌ not attempted |
| 13 | `fn  hello_world` formatting | ✅ (incidentally, in the rename) |
| 14 | `[Helo]` broken doc link | ✅ |
| 15 | Docs on the type, not the `impl` | ❌ |
| 16 | Doc prose matches the API | n/a (it kept `String`) |
| 17 | Clippy and Fmt skipped on PRs | ❌ not noticed |
| 18 | Clippy doesn't lint tests | ❌ |
| 19 | `repository` URL | ❌ (on the old kata, it was correct) |

The scorecard's numbering is from *The Scorecard*, at the end of Part III.

> ✍️ **EDITOR:** Your commentary. A few things worth drawing out:
>
> - Everything it fixed, it fixed correctly, and `cargo test` is fully
>   green, doc test included. Everything it missed is a judge that never
>   scored its PR: Clippy and Fmt. It fixed what the PR's checks showed it,
>   and nothing more.
> - What did the PR's checks show? If Clippy and Fmt were skipped on the
>   pull request, as Round 9 describes, how green did CoPilot's PR look?
> - This is the run your old draft described: every test fixed, then red
>   on Clippy. An earlier CoPilot attempt (the kata's own `copilot` branch)
>   left the double space and the doc test's period alone. Worth saying
>   that results vary run to run.

> ✍️ **EDITOR:** Verdict and round score.
