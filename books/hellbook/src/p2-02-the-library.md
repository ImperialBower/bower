# The Library

This is where the fight is. Thirty-three lines of Rust that do one thing: say
hello. Read all of it before you read a word of what follows.

<!-- bower repo="hellbook" step="kata" file="src/lib.rs" -->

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

    pub fn  hello__world() -> &'static str {
        Hello::hello("wirld!".to_string())
    }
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

## Anatomy of a Hello

Top to bottom, here's what each piece is *for*. Whether each piece actually
does its job is your problem.

### A unit struct

```rust,ignore
pub struct Hello;
```

A struct with no fields. It holds no data and takes up no memory. It exists
only to give the functions below a name to hang off of, so that callers write
`Hello::hello(…)`. Plenty of Rust code would use free functions here instead.
This is a stylistic choice, not a bug.

### Doc comments

Lines that start with `///` aren't comments to the compiler — they're
documentation, and they belong to whatever item comes right after them.
`cargo doc` turns them into the HTML pages you've seen on
[docs.rs](https://docs.rs). They're Markdown, and they have two superpowers
most documentation doesn't:

1. **Intra-doc links.** Put an item's name in square brackets — `[Hello]` — and
   `rustdoc` turns it into a link to that item's page. It *resolves* the name,
   the same way the compiler would.
2. **Doc tests.** A fenced code block inside a doc comment is compiled and run
   by `cargo test`, as if it were a little program of its own that uses your
   crate from the outside. Documentation that is also a test is documentation
   that can't quietly go stale.

### The `impl` block

`impl Hello { … }` attaches two associated functions to `Hello`. Neither takes
`self`, so they're called on the type, not on a value: `Hello::hello(…)`, not
`some_hello.hello(…)`.

### Two kinds of string

Look at the signatures. One function speaks `String`; the other speaks
`&'static str`. Rust has more than one kind of string, and the difference is
the first real bruise every newcomer takes.

- A [`String`](https://doc.rust-lang.org/std/string/struct.String.html) is
  *owned*. It lives on the heap, it can grow, and whoever holds it is
  responsible for it. It's the extra suitcase you check on a trip so you have
  room for the junk you pick up along the way.
- A [`&str`](https://doc.rust-lang.org/std/primitive.str.html) is a *borrowed
  view* of some text that lives somewhere else. It's the key to the gas
  station restroom, chained to an old license plate. You can use it, but it's
  not yours.
- `&'static str` is a borrow that lasts for the entire run of the program.
  String literals — anything you type between double quotes — are
  `&'static str`, because they're baked right into the binary. That's the
  tattoo you got that one night. It's not going anywhere.

Keep those three in your head. You'll need them.

### `format!`

[`format!`](https://doc.rust-lang.org/std/macro.format.html) works like
`println!`, except it hands you back a `String` instead of printing it. The
`{}` is a placeholder, filled in by the arguments that follow.

### The test module

```rust,ignore
#[cfg(test)]
mod tests {
```

`#[cfg(test)]` means this module only exists when compiling for `cargo test`;
it's stripped out of your real build. `use super::*;` pulls in everything from
the file above it, and `#[test]` marks a function the test runner should call.
`assert_eq!` panics — failing the test — if its two arguments aren't equal.

> ✍️ **EDITOR:** Your "Rust strings still terrify me" confession from the old
> Rust for Failures draft belongs somewhere around here. It's honest, and it
> tells the reader they aren't the only one.

> 🥊 **CORNER ADVICE:** Count what's wrong. Write the number down. Then check
> it against the scorecard at the end of Part III. Most people come up short
> by at least three.
