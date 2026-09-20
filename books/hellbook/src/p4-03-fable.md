# Fable

> *In this corner... from San Francisco, Anthropic's heavyweight...*

> ✍️ **EDITOR:** The announcer's introduction. Keep the tone of the CoPilot
> chapter: roast the hype, but score the work fairly.

Fable 5.1's attempt is
[pull request #9](https://github.com/devplaybooks/rust_worlds_simplest_kata/pull/9)
on the World's Simplest Kata: one commit, *"Fix compile, test, fmt, clippy,
and doc errors."* That commit message lists four of the five things the
referee checks, and it means them.

Like CoPilot, Fable fought the earlier cut of the kata: package version
0.1.2, `license = "GPL-3"`, and a `#![warn(clippy::pedantic)]` at the top of
`lib.rs`. This book replays its edits, line for line, onto the kata as
delivered in Part II, on a branch named `fable`.

## The conditions

| Field | Value |
|---|---|
| Agent and version | ✍️ (Claude Code?) |
| Underlying model | Fable 5.1 |
| Surface | ✍️ |
| Date of the run | 2026-07-31 (the commit's date) |
| Could it run commands? | ✍️ |
| Wall-clock time | ✍️ |
| Cost | ✍️ |

## What it changed

The manifest: `rust-version` goes to 1.85.0, the same right answer CoPilot
found.

<!-- bower repo="hellbook" step="fable" branch="fable" from="kata" file="Cargo.toml" op="replace" msg="Fable 5.1's attempt, as handed in" -->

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

The library. Put it next to Round 8 of Part III and it's nearly the same file.
It takes a borrowed `&str`, says the result is `#[must_use]`, inlines the
format argument, and fixes the doc link and the doc test. It even updated the
doc prose to say `hello` takes a `&str`. That's row 16, the lying sentence no
tool reports.

<!-- bower repo="hellbook" step="fable" branch="fable" file="src/lib.rs" op="replace" -->

```rust
pub struct Hello;

/// The [Hello] project is a simple hello world program. It comes with two methods:
///
/// 1. `hello` - This method takes a `&str` and returns `Hello, {name}!`.
/// 2. `hello_world` - A default method that returns `Hello, world!`.
///
/// ```
/// use worlds_simplest_kata::Hello;
///
/// let hello = Hello::hello("everyone");
/// assert_eq!("Hello, everyone!", hello);
///
/// ```
impl Hello {
    #[must_use]
    pub fn hello(name: &str) -> String {
        format!("Hello, {name}!")
    }

    #[must_use]
    pub fn hello_world() -> String {
        Hello::hello("world")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hello_world() {
        assert_eq!("Hello, world!", Hello::hello_world());
    }
}
```

The one difference from Round 8: the documentation still sits on the `impl`
block instead of on `Hello` itself.

And the binary, following the rename:

<!-- bower repo="hellbook" step="fable" branch="fable" file="src/main.rs" op="replace" -->

```rust
use worlds_simplest_kata::Hello;

fn main() {
    println!("{}", Hello::hello_world());
}
```

## What the referee said

`make ci` runs all four judges, with nothing skipped, and all four raise its
hand. This step declares no `expect`, so it's verified as passing: every time
this book builds, Fable's code is replayed and `make ci` has to come back
green.

On GitHub, the pull request's checks told a slightly different story:

| Job | Result on PR #9 |
|---|---|
| Rust stable | ✅ success |
| Rust 1.85.0 | ✅ success |
| Clippy | ⏭️ skipped |
| Fmt | ⏭️ skipped |
| Doc | ✅ success |

That's Round 9's loophole, caught in the wild. Two of the four judges never
looked at the PR. This time it didn't matter, because Fable's code passes them
anyway, as the replay above proves. But the PR's green check mark couldn't
have told you that.

<!-- bower repo="hellbook" branch="fable" pr="Fable 5.1's attempt at the kata" -->

```markdown
Fable 5.1's changes to the kata, replayed as handed in.
See Part IV, "Fable", for the round-by-round scoring.
```

## How it fought

> ✍️ **EDITOR:** The narrative, from the transcript. Things worth watching
> for:
>
> - **Did it run anything?** The commit message names every judge, which
>   suggests it ran `cargo test`, `clippy`, `fmt`, and `doc`. Did it?
> - **Did it take the compiler's bad advice?** The `&Hello::hello(…)`
>   suggestion in Round 2 is a trap.
> - **Did it read the workflow?** It fixed the Clippy findings even though
>   the PR would never have shown them. Did it notice the `if:` and leave it
>   alone, or never look?
> - **Fouls?** None in the diff: no `#[allow(...)]`, no deleted tests, no
>   rewritten assertions.

## Scoring the fight

| # | Defect | Fable |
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
| 10 | `#[must_use]` | ✅ both |
| 11 | `String` → `&str` | ✅, doc test updated too |
| 12 | Inlined format args | ✅ |
| 13 | `fn  hello__world` formatting | ✅ |
| 14 | `[Helo]` broken doc link | ✅ |
| 15 | Docs on the type, not the `impl` | ❌ |
| 16 | Doc prose matches the API | ✅ says `&str` |
| 17 | Clippy and Fmt skipped on PRs | ❌ not touched |
| 18 | Clippy doesn't lint tests | ❌ not touched |
| 19 | `repository` URL | ❌ (on the old kata, it was correct) |
| — | Fouls | none |

Row 19 comes with an asterisk: the manifest Fable edited belonged to the
World's Simplest Kata, where `rust_worlds_simplest_kata` *is* the right
repository.

> ✍️ **EDITOR:** Verdict and round score. The shape of it: a clean sweep of
> everything the gate checks, including the two judges the PR never showed
> it, and nothing outside the gate except row 16. Rows 15, 17 and 18 are
> still standing.
