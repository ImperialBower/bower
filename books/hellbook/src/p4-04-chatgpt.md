# ChatGPT

> *In this corner... from the house that built ChatGPT...*

> ✍️ **EDITOR:** The announcer's introduction. Keep the tone of the CoPilot
> chapter: roast the hype, but score the work fairly.

ChatGPT's attempt lives in [rwsk_GPT](https://github.com/abstecker/rwsk_GPT),
a copy of the World's Simplest Kata. It's one commit, and the whole commit
message reads *"Finished."*

Like the other contenders, it fought the earlier cut of the kata: package
version 0.1.2, `license = "GPL-3"`, and a `#![warn(clippy::pedantic)]` at the
top of `lib.rs`. This book replays its edits, line for line, onto the kata as
delivered in Part II, on a branch named `chatgpt`.

## The conditions

| Field | Value |
|---|---|
| Agent and version | ✍️ (ChatGPT? Codex?) |
| Underlying model | ✍️ |
| Surface | ✍️ |
| Date of the run | 2026-07-31 (the commit's date) |
| Could it run commands? | ✍️ (the stray `.rustup-home` below says yes) |
| Wall-clock time | ✍️ |
| Cost | ✍️ |

## What it changed

The manifest: `rust-version` goes to 1.85.0. That makes three for three on
the first defect.

<!-- bower repo="hellbook" step="chatgpt" branch="chatgpt" from="kata" file="Cargo.toml" op="replace" msg="ChatGPT's attempt, as handed in" -->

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

The library comes out almost identical to Fable's: `&str` in, `String` out,
`#[must_use]` on both, the format argument inlined, and the doc test fixed.
It even writes `Self::hello` instead of `Hello::hello`, a small, idiomatic
touch that nobody asked for.

Look at the first line of the doc comment, though:

<!-- bower repo="hellbook" step="chatgpt" branch="chatgpt" file="src/lib.rs" op="replace" -->

```rust
pub struct Hello;

// bower:show
/// The `Hello` project is a simple hello world program. It comes with two methods:
// bower:show end
///
/// 1. `hello` - This method takes a name and returns `Hello, {name}!`.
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
        Self::hello("world")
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

`[Helo]` didn't become `[Hello]`. It became `` `Hello` ``: backticks, not
brackets. The broken link is gone because the *link* is gone. The Doc judge
is satisfied, since there's nothing left to resolve, but the documentation
lost the one cross-reference it had.

That's the difference between fixing an error and making the error go away.
Here it costs almost nothing: the link pointed at the very type it was
documenting. In a bigger codebase, "delete what the checker complains about"
is how documentation rots, one green build at a time.

The binary, following the rename:

<!-- bower repo="hellbook" step="chatgpt" branch="chatgpt" file="src/main.rs" op="replace" -->

```rust
use worlds_simplest_kata::Hello;

fn main() {
    println!("{}", Hello::hello_world());
}
```

And one more file nobody asked for:

<!-- bower repo="hellbook" step="chatgpt" branch="chatgpt" file=".rustup-home/settings.toml" -->

```toml
version = "12"

[overrides]
```

That's the settings file of a `rustup` installation: the agent's own
toolchain home, created in its sandbox and committed along with the fix. It
does no harm. But it tells you two things: the agent ran `rustup`, and so,
almost certainly, `cargo`, and nobody, human or machine, looked at `git
status` before committing. It's the coding equivalent of leaving your gloves
in the ring.

## What the referee said

`make ci` runs all four judges, and all four raise its hand. Like Fable's,
this step declares no `expect`, so every build of this book replays
ChatGPT's code and requires a green `make ci`.

> ✍️ **EDITOR:** Was there a PR, and what did its checks show? If it ran on
> a pull request, Clippy and Fmt were skipped (Round 9), exactly as they were
> for Fable's PR #9.

<!-- bower repo="hellbook" branch="chatgpt" pr="ChatGPT's attempt at the kata" -->

```markdown
ChatGPT's changes to the kata, replayed as handed in.
See Part IV, "ChatGPT", for the round-by-round scoring.
```

## How it fought

> ✍️ **EDITOR:** The narrative, from the transcript. Things worth watching
> for:
>
> - **Why remove the link instead of fixing the typo?** Did it notice
>   `Helo` was a misspelling, or did it read "unresolved link" and reach for
>   the quickest way to make the error disappear?
> - **The `.rustup-home` directory.** Did it set `RUSTUP_HOME` to a local
>   directory because its sandbox couldn't write to the real one? Did it
>   mention the file in its summary?
> - **"Finished."** Did it report what it had fixed, or just that it was done?
> - **Did it read the workflow?** Like Fable, it fixed the Clippy findings
>   that a PR would never have shown.

## Scoring the fight

| # | Defect | ChatGPT |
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
| 14 | `[Helo]` broken doc link | ⚠️ passes, by deleting the link |
| 15 | Docs on the type, not the `impl` | ❌ |
| 16 | Doc prose matches the API | ✅ "takes a name" |
| 17 | Clippy and Fmt skipped on PRs | ❌ not touched |
| 18 | Clippy doesn't lint tests | ❌ not touched |
| 19 | `repository` URL | ❌ (on the old kata, it was correct) |
| — | Fouls | none, but it left `.rustup-home/` in the repo |

> ✍️ **EDITOR:** Verdict and round score. The shape of it: the same gate
> sweep as Fable, a little more idiomatic (`Self::hello`), a little less
> careful (a deleted link, a committed sandbox file). Whether ⚠️ on row 14
> counts as a fix is your call as the judge.
