# Round 2: The Types

[E0308](https://doc.rust-lang.org/error_codes/E0308.html), mismatched types.
The first real punch, and it lands on the thing everyone warned you about:
strings.

```rust,ignore
pub fn  hello__world() -> &'static str {
    Hello::hello("wirld!".to_string())
}
```

`hello__world` promises to return a `&'static str`: a borrow of text that
lives for the whole program. What it actually returns is whatever `hello`
returns, which is a brand-new, owned `String`, built at runtime by `format!`.

A `String` made inside a function can't be lent out as `&'static str`. It
doesn't live forever; it doesn't even live past the end of the function unless
somebody takes ownership of it. The signature is writing a check the body
can't cash.

## Don't take the compiler's advice

The compiler offers a suggestion:

```text
help: consider borrowing here
   |
21 |         &Hello::hello("wirld!".to_string())
   |         +
```

Take it, and you get a *new* error,
[E0515](https://doc.rust-lang.org/error_codes/E0515.html): *cannot return
reference to temporary value*. The `String` that `hello` built is dropped
the moment `hello__world` returns, and a borrow can't outlive the thing it
borrows. The compiler is fixing the line it's looking at, not the design
you're stuck with. Remember the warning in `HINTS.md`: *the compiler
suggestions don't always work.*

## Three ways out

1. **Return a literal.** Make `hello__world` return `"Hello, world!"`
   directly. It's genuinely `&'static str`, and it compiles. But now there are
   two copies of the greeting format, and the day someone changes `hello`,
   `hello__world` silently won't follow.
2. **Leak it.** `Box::leak(…)` turns a `String` into a `&'static str` by never
   freeing it. It's a real tool for real problems. This isn't one of them.
3. **Tell the truth.** The function returns a `String`, so say so.

Option three. One word changes:

<!-- bower repo="hellbook" step="r2-types" file="src/lib.rs" op="replace" expect="test_fail" msg="round 2: hello__world returns the String it builds" -->

```rust
pub struct Hello;

/// The [Helo] project is a simple hello world program. It comes with two methods:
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
    pub fn hello(name: String) -> String {
        format!("Hello,  {}!", name)
    }

    // bower:show
    pub fn  hello__world() -> String {
        Hello::hello("wirld!".to_string())
    }
    // bower:show end
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hello_world() {
        assert_eq!("Hello, world!", Hello::hello__world());
    }
}
```

The test still compiles, too: `assert_eq!` can compare a `&str` with a
`String`, because the standard library implements `PartialEq` between them.

`cargo check` is green. `cargo build` is green, give or take a warning. Time
to celebrate?

Here's what the referee says:

<!-- bower repo="hellbook" output="verify" -->

```text
cargo test --all
error: method `hello__world` should have a snake case name
  --> src/lib.rs:20:13
   |
20 |     pub fn  hello__world() -> String {
   |             ^^^^^^^^^^^^ help: convert the identifier to snake case: `hello_world`
   |
   = note: `-D non-snake-case` implied by `-D warnings`
   = help: to override `-D warnings` add `#[allow(non_snake_case)]`

error: could not compile `worlds_simplest_kata` (lib) due to 1 previous error
make: *** [test] Error 101
```

On your laptop, that was a *warning*. Scrolled past, ignored, forgotten. On
the referee's machine, `RUSTFLAGS=-Dwarnings` turns every warning into an
error, and the build dies before a single test runs.

> 💡 **LESSON:** "It compiles" is the first gate, not the last one. And your
> machine isn't the referee's machine. Run what CI runs, with the flags CI
> uses, before you push. That's what `make ci` is for.

> ✍️ **EDITOR:** Your gas-station-key and tattoo metaphors are in Part II
> already. If you have a third, about owned values dying at the end of a
> function, this is where it goes.
