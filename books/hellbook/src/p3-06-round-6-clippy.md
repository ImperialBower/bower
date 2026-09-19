# Round 6: Clippy

Four errors, and not one of them is a bug. The code works. Clippy's point is
that it could be *better*, and with `-Dclippy::pedantic`, "could be better"
fails the build. Each lint comes with a link explaining itself, and they're
worth reading.

## `must_use_candidate`

[`#[must_use]`](https://doc.rust-lang.org/reference/attributes/diagnostics.html#the-must_use-attribute)
tells the compiler to warn if a caller throws the return value away. Both of
our functions exist *only* to return a value; they have no side effects.
Calling `Hello::hello_world();` and ignoring the result is certainly a
mistake, so say so.

## `needless_pass_by_value`

`hello(name: String)` demands an owned `String`, then only reads it. Every
caller has to allocate a `String` — `"world".to_string()` — just so `hello`
can borrow it for a moment and drop it.

Borrow instead. `name: &str` accepts a string literal as-is, and a caller with
a `String` passes `&my_string`. This is the same lesson as Round 2, from the
other side: **take borrowed, return owned.** Take the loosest type you can
work with, and hand back what you built.

## `uninlined_format_args`

Since Rust 2021, `format!` can capture variables straight from scope:
`format!("Hello, {name}!")`. It's shorter, and the placeholder says what goes
in it.

## The ripple

Changing `hello`'s parameter is an API change, so every caller changes too:
`hello_world`, and the doc test. The doc comment's prose said `hello` "takes a
`String`," and that's no longer true. No tool catches a lying sentence, so
that's our job.

<!-- bower repo="hellbook" step="r6-clippy" file="src/lib.rs" op="replace" expect="test_fail" msg="round 6: take borrowed, return owned, and say the result matters" -->

```rust
pub struct Hello;

/// The [Helo] project is a simple hello world program. It comes with two methods:
///
// bower:show
/// 1. `hello` - This method takes a name and returns `Hello, {name}!`.
// bower:show end
/// 2. `hello_world` - A default method that returns `Hello, world!`.
///
/// ```
/// use worlds_simplest_kata::Hello;
///
// bower:show
/// let hello = Hello::hello("everyone");
// bower:show end
/// assert_eq!("Hello, everyone!", hello);
///
/// ```
impl Hello {
    // bower:show
    #[must_use]
    pub fn hello(name: &str) -> String {
        format!("Hello, {name}!")
    }

    #[must_use]
    pub fn  hello_world() -> String {
        Hello::hello("world")
    }
    // bower:show end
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

`main.rs` doesn't change. It only ever called `hello_world`, whose signature
held still. That's the payoff of keeping the binary thin.

Clippy is satisfied. The next judge isn't:

<!-- bower repo="hellbook" output="verify" -->

```text
cargo test --all
[...]
cargo clippy -- -Dclippy::all -Dclippy::pedantic
cargo fmt --all -- --check
Diff in src/lib.rs:19:
[...]
-    pub fn  hello_world() -> String {
[...]
make: *** [fmt] Error 1
```

> 💡 **LESSON:** Lints aren't bugs; they're opinions with citations. Turn them
> on early. Every week you wait, there's more code to clean up when you
> finally do. And when a lint changes a signature, follow it through to every
> caller, including the ones in your docs.

> ✍️ **EDITOR:** Your "up to eleven" Spinal Tap bit about pedantic mode would
> fit here too, if it isn't already in Part II.
