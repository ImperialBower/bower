# Round 3: The Name

`hello__world` has two underscores. Rust names functions in `snake_case`: all
lowercase, words separated by *one* underscore. The compiler's
[`non_snake_case`](https://doc.rust-lang.org/rustc/lints/listing/warn-by-default.html#non-snake-case)
lint flags anything else.

> Did you know a double underscore is called a *dunder*? I learned that at a
> [Central Ohio Python Users Group](http://cohpy.org/) meeting. Python is
> full of them — `__init__` is a "dunder init" — which is exactly why a
> Pythonista's fingers type them without asking.

Renaming a public function is never a one-file change. There are three call
sites: the definition, the unit test, and the binary. Miss one, and you've
traded a warning for an error.

<!-- bower repo="hellbook" step="r3-name" file="src/lib.rs" op="replace" expect="test_fail" msg="round 3: hello_world, one underscore" -->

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
    pub fn  hello_world() -> String {
    // bower:show end
        Hello::hello("wirld!".to_string())
    }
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

<!-- bower repo="hellbook" step="r3-name" file="src/main.rs" op="replace" -->

```rust
use worlds_simplest_kata::Hello;

fn main() {
    println!("{}", Hello::hello_world());
}
```

The doc comment already said `hello_world`, one underscore. The docs were
right and the code was wrong. Remember that; it won't be the last time.

Notice the two spaces between `fn` and `hello_world` are still there. That's
not our fight yet. Fix one thing at a time, and let the referee tell you what
comes next.

At last, the code compiles under the referee's rules, and the tests actually
run. Now they get to fail:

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
 right: "Hello,  wirld!!"
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    tests::hello_world

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out

error: test failed, to rerun pass `--lib`
make: *** [test] Error 101
```

> 💡 **LESSON:** A rename is a refactoring, and a refactoring touches every
> caller. Let the compiler find them for you: rename the definition, build,
> and fix every error it hands you. That's the type system working for you.
