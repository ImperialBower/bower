# Round 7: Format

Remember the extra space between `fn` and `hello_world`, the one we left
alone back in Round 3? `rustfmt` didn't forget it.

The fix isn't to edit it by hand. It's to run the formatter:

```console
$ cargo fmt --all
```

and let it do the edit for you:

<!-- bower repo="hellbook" step="r7-fmt" file="src/lib.rs" op="replace" expect="test_fail" msg="round 7: cargo fmt" -->

```rust
pub struct Hello;

/// The [Helo] project is a simple hello world program. It comes with two methods:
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

    // bower:show
    #[must_use]
    pub fn hello_world() -> String {
    // bower:show end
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

`cargo fmt --all -- --check` is the same formatter asked instead of told: it
reports and fails, and changes nothing. That's what CI runs. On your machine,
run the one that fixes things. Better yet, set your editor to format on save
and never think about it again. The kata's `.devcontainer/devcontainer.json`
already does: `"editor.formatOnSave": true`.

One judge left:

<!-- bower repo="hellbook" output="verify" -->

```text
cargo test --all
[...]
cargo clippy -- -Dclippy::all -Dclippy::pedantic
cargo fmt --all -- --check
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --document-private-items
[...]
error: unresolved link to `Helo`
 --> src/lib.rs:3:10
  |
3 | /// The [Helo] project is a simple hello world program. It comes with two methods:
  |          ^^^^ no item named `Helo` in scope
  |
  = help: to escape `[` and `]` characters, add '\' before them like `\[` or `\]`
  = note: `-D rustdoc::broken-intra-doc-links` implied by `-D warnings`
  = help: to override `-D warnings` add `#[allow(rustdoc::broken_intra_doc_links)]`

error: could not document `worlds_simplest_kata`
make: *** [doc] Error 101
```

> 💡 **LESSON:** Formatting is the one argument a team should never have out
> loud. Let the tool win it, every time, for everyone.
