# CoPilot

> *In this corner... weighing in at several hundred billion parameters...
> Sam Altman's and Satya Nadella's purloined AI love child, currently
> infesting every Microsoft application it can sink its binary claws into...*

GitHub will review your pull requests with CoPilot, and it will write them,
too. So we handed the kata to CoPilot and let it open a pull request.

Its attempt is preserved on the `copilot` branch of
[the kata](https://github.com/devplaybooks/hell_in_a_cell_kata_rust_edition/tree/copilot).
In this book's repository it's replayed exactly as it was handed in, forked
from the kata as delivered, on a branch of the same name.

> ✍️ **EDITOR:** Record the conditions: the date, the CoPilot surface (PR
> agent? review? chat in the IDE?), the model if GitHub disclosed it, and the
> exact prompt. See *Rules of Engagement*. The original PR is linked from the
> branch's README.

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

The library: the doc link, the return type, the name, and the typo.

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
/// assert_eq!("Hello, everyone.", hello);
///
/// ```
impl Hello {
    // bower:show
    pub fn hello(name: String) -> String {
        format!("Hello,  {}!", name)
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

running 1 test
test tests::hello_world ... FAILED

failures:

---- tests::hello_world stdout ----

thread 'tests::hello_world' panicked at src/lib.rs:31:9:
assertion `left == right` failed
  left: "Hello, world!"
 right: "Hello,  world!"
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    tests::hello_world

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out

error: test failed, to rerun pass `--lib`
make: *** [test] Error 101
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
| 6 | Two spaces in `format!` | ❌ |
| 7 | `wirld` | ✅ |
| 8 | Double `!` | ✅ (by removing it from the caller) |
| 9 | Doc test expects a period | ❌ |
| 10–12 | Clippy pedantic | ❌ not attempted |
| 13 | `fn  hello_world` formatting | ✅ (incidentally, in the rename) |
| 14 | `[Helo]` broken doc link | ✅ |
| 15 | Docs on the type, not the `impl` | ❌ |
| 16 | Doc prose matches the API | n/a (it kept `String`) |
| 17 | Clippy and Fmt skipped on PRs | ❌ not noticed |
| 18 | Clippy doesn't lint tests | ❌ |
| 19 | `repository` URL | ❌ |

The scorecard's numbering is from *The Scorecard*, at the end of Part III.

> ✍️ **EDITOR:** Your commentary. A few things worth drawing out:
>
> - The fixes it made are the ones a compiler error or a squint at the diff
>   hands you. The ones it missed need something to be *run*: the unit test
>   would have caught the double space, and `cargo test` runs the doc test.
>   Did it run anything at all?
> - What did the PR's checks show? If Clippy and Fmt were skipped on the
>   pull request, as Round 9 describes, how green did CoPilot's PR look?
> - Your old draft saw a different CoPilot run get six of seven gates green,
>   and fail only on Clippy. Worth saying whether results vary run to run.

> ✍️ **EDITOR:** Verdict and round score.
