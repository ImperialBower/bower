# The Command Line Perspective - scratch

When I code I like to be able to play with my code. While I am a fanatic about testing, there<sup id="fnref-2">[2](../FOOTNOTES.md#fn-2)</sup>
is a fundamental weakness in unit testing: all unit tests are self fulfilling prophecies.As a 
developer, you need to conceive it, to create it. The thing is, visualizing things is something
that can be rather challenging for people. We have so many built in preconceived notions, and
compound on top of the fact that the human brain can be very bad at picturing things it has 
never seen before. This is why I always have a command line perspective on my core libraries. 

As a [100x Hackerman](https://www.youtube.com/watch?v=1uvr7CJazqE) (aka lazy), I don't usually want to take the time to write my own
command line parser, so I look for the standard for whatever language I am coding in at th
moment. For Rust, I would use [clap](https://github.com/clap-rs/clap) and add it to the library this way:

```shell
$> cargo add clap 
```

~~NOPE!~~ Scratch that. We're writing a library, so we don't want command line parsing to be a part of the dependencies
that users download, so let's make it a dev dependency:

```shell
$> cargo add clap --dev
```

This will add the library to our Cargo.toml in a dependencies section:

```toml
[dependencies]
clap = "4.6.7"
```

But, wait a minute. Why are we skipping ahead of ourselves and using a custom library when we haven't even rolled our own? Let's
throw away clap and do it ourselves first.

## std::env

There are two ways you can approach command line input. The simplest way is to just read the value in from the arguments
passed into the program like this:

<!-- bower repo="rust4failures" step="command_line_pk" file="examples/pkenv.rs" msg="Adding basic env input" part="includes" -->

```rust
use std::env;
```

We're importing the [`std::env`](https://doc.rust-lang.org/std/env/index.html) module. The Rust Standard Library, `std`
library is going to be your [bat utility belt](https://en.wikipedia.org/wiki/Batman's_utility_belt)
throughout your journey as a Rust developer.<sup id="fnref-3">[3](../FOOTNOTES.md#fn-3)</sup> The Rust core
group is insanely well thought out, and a lot of their decisions have been learning from the mistakes of the brave 
pioneers that went before them.<sup id="fnref-4">[4](../FOOTNOTES.md#fn-4)</sup>

I will confess that in my early days as a developer, I spent a lot of time studying the core documentation of the 
languages I was programming in. Yes, I was one of those assholes that read the Monster Manual and the D&D Dungeon
Master's Guide even though I was just a player. You can't find a better collection of free online reading material
than what is available for Rust developers.<sup id="fnref-5">[5](../FOOTNOTES.md#fn-5)</sup>

`std::env` is for interacting with the environment our program is running under. **One important thing to call out** is
that we be doing that in our actual library. This is just an example program that will be included in the repository.
Normally, we would be including this as a part of another executable program as a dependency. 

<!-- bower part="main" -->

```rust
fn main() {
    let args: Vec<String> = env::args().collect();
```

There's a lot going on in this start of this program. You'll have to forgive me if I am going into so much detail, but
I want you to get a feel for the devil in the details of this language. Every language has a particular flow to how
it works, and it helps a lot once you start to get the feel for it. 

`fn main() {` is the start of every Rust executable program. 

Let's break down  `let args: Vec<String> = env::args().collect()`:

- [env::args()](https://doc.rust-lang.org/std/env/fn.args.html) returns an [Args](https://doc.rust-lang.org/std/env/struct.Args.html) [struct](https://doc.rust-lang.org/book/ch05-01-defining-structs.html).
  - [Args](https://doc.rust-lang.org/std/env/struct.Args.html) implements the [Iterator](https://doc.rust-lang.org/std/iter/trait.Iterator.html) [trait](https://doc.rust-lang.org/book/ch10-02-traits.html).
    - [Iterator](https://doc.rust-lang.org/std/iter/trait.Iterator.html) includes the [collect()](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.collect) function
      - [collect()](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.collect) returns a generic [collection](https://doc.rust-lang.org/std/collections/).
- `let args` declares an immutable variable. By default, variables in Rust are immutable.<sup id="fnref-6">[6](../FOOTNOTES.md#fn-6)</sup>
  - [Vec](https://doc.rust-lang.org/std/vec/struct.Vec.html)<[String](http://doc.rust-lang.org/std/string/struct.String.html)> is what we call a type hint. Since [collect()](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.collect) returns a generic collection of things, we need to give `args` a hint as to what we are passing in. TBH, this can be some of the most mind bending aspects of Rust programming... at least to me. 

So basically, read in the arguments passed into the program and collect them into a vector of Strings. 

<!-- bower part="main2" -->

```rust
    let cards = args.get(1).expect("please provide cards");
```

<!-- bower part="main3" -->

```rust
    println!("Your cards: {cards}");
}
```

### Let's try it

<!-- bower repo="rust4failures" output="run" run="cargo run -q --example pkenv -- AS" -->
```text
Your cards: AS
```

## std::io

### One line in, one reply out

What the program says back doesn't belong in the code that reads and prints.
Keep it in a `Session` that takes a line and returns a line, and anything can
drive it: a terminal, a test, a web page.

`Session` gets a crate of its own, `bowersess`. It is the part of the program
that talks to the outside world, not the poker, and keeping it next door means
the poker library never has to know a terminal or a browser exists. The
dependency runs one way: `bowersess` may use the poker library, never the
reverse.

The repository becomes a workspace: the poker library at the root, and
`bowersess` beside it. `default-members` makes a plain `cargo check` and
`cargo test` cover both, so nothing about how you build changes.

<!-- bower repo="rust4failures" step="pkio_session" file="Cargo.toml" op="append" msg="feat: a Session that answers one line at a time" -->

```toml

[workspace]
members = ["bowersess"]
default-members = [".", "bowersess"]
```

<!-- bower repo="rust4failures" step="pkio_session" file="bowersess/Cargo.toml" -->

```toml
[package]
name = "bowersess"
version = "0.1.0"
rust-version = "1.99.0"
edition = "2024"
publish = false

[dependencies]

[lints.clippy]
pedantic = { level = "warn", priority = -1 }
expect_used = "warn"
unwrap_used = "warn"
```

<!-- bower repo="rust4failures" step="pkio_session" file="bowersess/src/lib.rs" -->

```rust
//! One line in, one reply out: the seam every shell drives.

/// A conversation about the cards in your hand.
#[derive(Debug, Default)]
pub struct Session;

impl Session {
    /// A new conversation.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Answer one line. No reading, no printing.
    pub fn eval(&mut self, line: &str) -> String {
        format!("Your cards: {}", line.trim())
    }
}

#[cfg(test)]
mod tests {
    use super::Session;

    #[test]
    fn the_hand_is_echoed_back() {
        assert_eq!(Session::new().eval("AS KD\n"), "Your cards: AS KD");
    }
}
```

### A terminal to type in

<!-- bower repo="rust4failures" step="command_line_pkio" file="bowersess/examples/pkio.rs" msg="Creating example repl" -->

```rust
use std::io;
use std::io::{IsTerminal, Write};

use bowersess::Session;

/// For this version of reading a string in from the command line, we are going to
/// us Rust's standard library https://doc.rust-lang.org/std/io/#standard-input-and-output module,
/// which handles input, the i, and output, the o.
///
/// Reading and printing live here. What to say back lives in `Session`.
fn main() -> io::Result<()> {
    let mut session = Session::new();
    // Only a person at a terminal needs a prompt. When the input is piped in,
    // a prompt is just noise in the output.
    let interactive = io::stdin().is_terminal();

    loop {
        // Step 1: Prompt the user for his cards:
        if interactive {
            print!("hand> ");
            // OK this is ugly. This is why I use libraries like `clap`.
            io::stdout().flush()?;
        }

        // Step 2: Pass the input into the variable `input`.
        // Our String is `mut`, which stands for mutable so that we
        // can set a value to it later on. One of Rust's code design philosophies
        // is that things are mutable only when they need to be, which reduces the
        // probability of a whole lot of bugs getting through.
        let mut input = String::new();

        // `read_line` returns how many bytes it read. Zero means the input is
        // over: Ctrl-D at a terminal.
        if io::stdin().read_line(&mut input)? == 0 {
            return Ok(());
        }

        // Step 3: Answer.
        println!("{}", session.eval(&input));
    }
}
```

### The same code, in this page

A browser can't run that loop: there is no terminal to read. It can run
`Session`, compiled to WebAssembly, with attributes that say what JavaScript
may call. Every one sits behind a `wasm` feature of `bowersess`, so without it
the crate is exactly what it was, and the poker library never sees any of it.

<!-- bower repo="rust4failures" step="pkio_wasm" file="bowersess/src/lib.rs" op="replace" msg="feat: the same Session, compiled to wasm" -->

```rust
//! One line in, one reply out: the seam every shell drives.

/// A conversation about the cards in your hand.
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
#[derive(Debug, Default)]
pub struct Session;

#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
impl Session {
    /// A new conversation.
    #[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen(constructor))]
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Answer one line. No reading, no printing.
    pub fn eval(&mut self, line: &str) -> String {
        format!("Your cards: {}", line.trim())
    }
}

#[cfg(test)]
mod tests {
    use super::Session;

    #[test]
    fn the_hand_is_echoed_back() {
        assert_eq!(Session::new().eval("AS KD\n"), "Your cards: AS KD");
    }
}
```

<!-- bower repo="rust4failures" step="pkio_wasm" file="bowersess/Cargo.toml" op="append" -->

```toml

[lib]
crate-type = ["rlib", "cdylib"]

[features]
wasm = ["dep:wasm-bindgen"]

[dependencies.wasm-bindgen]
version = "0.2"
optional = true
```

<!-- bower repo="rust4failures" step="pkio_wasm" file="rust-toolchain.toml" op="replace" -->

```toml
[toolchain]
channel = "1.99.0"
components = ["clippy", "rustfmt"]
targets = ["wasm32-unknown-unknown"]
```

### Let's try it

<!-- bower repo="rust4failures" repl="cargo run -q -p bowersess --example pkio" -->

```text
> AS KD
Your cards: AS KD
> 7C 7D
Your cards: 7C 7D
```