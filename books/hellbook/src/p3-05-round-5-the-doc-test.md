# Round 5: The Doc Test

The unit test passed. The *doc* test failed.

I love Rust's
[documentation tests](https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html).
One of the biggest problems in keeping software healthy is keeping the
documentation up to date. The code changes, everybody is in a hurry, and
nobody goes back to fix the examples. Before long, developers will tell you
the docs are worse than useless, and they're right.

A doc test turns the example into a test. If the example goes stale, the
build goes red. You end up with documentation you *know* is correct, because
it ran.

Here the example expected `"Hello, everyone."`, with a period, while `hello`
has always ended with `!`. The code is right; the documentation lied. The fix
goes in the doc comment:

<!-- bower repo="hellbook" step="r5-doc-test" file="src/lib.rs" op="replace" expect="test_fail" msg="round 5: the doc test expects what hello says" -->

```rust
pub struct Hello;

/// The [Helo] project is a simple hello world program. It comes with two methods:
///
/// 1. `hello` - This method takes a `String` and returns `Hello, {name}!`.
/// 2. `hello_world` - A default method that returns `Hello, world!`.
///
// bower:show
/// ```
/// use worlds_simplest_kata::Hello;
///
/// let hello = Hello::hello("everyone".to_string());
/// assert_eq!("Hello, everyone!", hello);
///
/// ```
// bower:show end
impl Hello {
    pub fn hello(name: String) -> String {
        format!("Hello, {}!", name)
    }

    pub fn  hello_world() -> String {
        Hello::hello("world".to_string())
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

`cargo test` is green: unit tests, doc tests, everything.

*Boom. We're green. Ship it!*

```console
$ git commit -am "Fixed failing tests, and compilation errors"
$ git push
```

The test job goes green on both compilers. Then the next judge scores the
round:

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
  --> src/lib.rs:20:13
   |
20 |     pub fn  hello_world() -> String {
   |             ^^^^^^^^^^^
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#must_use_candidate
help: add the attribute
   |
20 ~     #[must_use]
21 ~     pub fn  hello_world() -> String {
   |

error: could not compile `worlds_simplest_kata` (lib) due to 4 previous errors
make: *** [clippy] Error 101
```

> 💡 **LESSON:** `cargo test` being green means the *tests* are green. It
> doesn't say anything about the other three judges. There are four of them.
> Count to four.

> ✍️ **EDITOR:** This is where the old draft had its "Boom! We are green.
> Ship it!" moment. Your reaction to the red Clippy job belongs right here.
