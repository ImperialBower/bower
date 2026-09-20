# Round 4: The Greeting

The unit test finally speaks, and look at what the code actually says:

```text
  left: "Hello, world!"
 right: "Hello,  wirld!!"
```

Three bugs in one string:

1. **Two spaces** after the comma, courtesy of `format!("Hello,  {}!", name)`.
2. **`wirld`**, a typo of the kind that sails straight through a code review,
   because reviewers read what they expect to see.
3. **Two exclamation points.** `hello` already adds the `!`. `hello_world`
   passes in `"wirld!"`, which brings its own. The caller and the callee both
   think punctuation is their job.

That last one is the interesting one. It's not a typo; it's a disagreement
about who's responsible for what. `hello` owns the format — `Hello, {name}!` —
so callers should pass a *name* and nothing else.

<!-- bower repo="hellbook" step="r4-greeting" file="src/lib.rs" op="replace" expect="test_fail" msg="round 4: one space, one exclamation point, one world" -->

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
    // bower:show
    pub fn hello(name: String) -> String {
        format!("Hello, {}!", name)
    }

    pub fn  hello_world() -> String {
        Hello::hello("world".to_string())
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

`cargo run` finally prints `Hello, world!`. The unit test passes.

But `cargo test` runs more than the unit tests:

<!-- bower repo="hellbook" output="verify" -->

```text
cargo test --all

running 1 test
test tests::hello_world ... ok
[...]
running 1 test
test src/lib.rs - Hello (line 8) ... FAILED

failures:

---- src/lib.rs - Hello (line 8) stdout ----
Test executable failed (exit status: 101).

stderr:
[...]
assertion `left == right` failed
  left: "Hello, everyone."
 right: "Hello, everyone!"
[...]
error: doctest failed, to rerun pass `--doc`
make: *** [test] Error 101
```

> 💡 **LESSON:** When the caller and the callee both do the same job, you get
> it done twice. Decide who owns each responsibility, and have everyone else
> stay out of it.

> ✍️ **EDITOR:** Good spot for a story about a one-character bug that cost
> real money or real sleep.
