# Talk to it

Every chapter so far has shown you code and what it printed. This one lets you
type at it. The greeter learns to answer one line at a time, and the same
answer is given in two places: a terminal, and this page.

## One line in, one reply out

<!-- bower repo="hello-playbook" step="session" file="src/session.rs" msg="feat: a Session that answers one line at a time" -->

```rust
//! One line in, one reply out: the seam every shell drives.

use crate::greet;

/// A conversation with the greeter.
#[derive(Debug, Default)]
pub struct Session;

impl Session {
    /// A new conversation.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Answer one line: greet the name on it, or the world if it is blank.
    pub fn eval(&mut self, line: &str) -> String {
        let name = line.trim();
        greet(if name.is_empty() { "world" } else { name })
    }
}

#[cfg(test)]
mod tests {
    use super::Session;

    #[test]
    fn a_name_is_greeted() {
        assert_eq!(Session::new().eval("Ada"), "Hello, Ada!");
    }

    #[test]
    fn a_blank_line_greets_the_world() {
        assert_eq!(Session::new().eval("  "), "Hello, world!");
    }
}
```

`eval` reads nothing and prints nothing. It takes a line and returns a line.
That is the whole point of it: whatever drives it — a terminal, a test, a web
page — only has to hand it text and show what comes back. None of them can
answer differently, because none of them answers at all.

It takes `&mut self` although it keeps nothing yet. A conversation that
remembers what was said needs it, and changing the signature later would
change every shell.

<!-- bower repo="hello-playbook" step="session" file="src/lib.rs" op="region" region="mods" -->

```rust
mod session;
pub use session::Session;

```

## A terminal to type in

<!-- bower repo="hello-playbook" step="repl-example" file="examples/repl.rs" msg="feat: a terminal shell over Session" -->

```rust
//! Type a name, press Enter, and the greeter answers. Ctrl-D ends it.

use hello_playbook::Session;

fn main() -> std::io::Result<()> {
    let mut session = Session::new();
    for line in std::io::stdin().lines() {
        println!("{}", session.eval(&line?));
    }
    Ok(())
}
```

An example, not a second binary. `cargo run` still runs the greeter from
chapter 1, and `cargo run --example repl` runs this:

```sh
cargo run -q --example repl
```

## The same code, in this page

A browser cannot run that loop, but it can run `Session`. Compiled to
WebAssembly, with three attributes that say what JavaScript may call, the type
from the start of this chapter becomes something a page can hold.

<!-- bower repo="hello-playbook" step="repl-wasm" file="src/session.rs" op="replace" msg="feat: the same Session, compiled to wasm" -->

```rust
//! One line in, one reply out: the seam every shell drives.

use crate::greet;

/// A conversation with the greeter.
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
#[derive(Debug, Default)]
pub struct Session;

#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
impl Session {
    /// A new conversation.
    #[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen(constructor))]
    #[must_use]
    pub fn new() -> Self {
        #[cfg(feature = "wasm")]
        console_error_panic_hook::set_once();
        Self
    }

    /// Answer one line: greet the name on it, or the world if it is blank.
    pub fn eval(&mut self, line: &str) -> String {
        let name = line.trim();
        greet(if name.is_empty() { "world" } else { name })
    }
}

#[cfg(test)]
mod tests {
    use super::Session;

    #[test]
    fn a_name_is_greeted() {
        assert_eq!(Session::new().eval("Ada"), "Hello, Ada!");
    }

    #[test]
    fn a_blank_line_greets_the_world() {
        assert_eq!(Session::new().eval("  "), "Hello, world!");
    }
}
```

Every attribute is behind `cfg_attr(feature = "wasm", …)`. Without the feature
the crate is exactly what it was, and the terminal shell does not pull in
anything it does not use.

The one new line in `new` is for the day something goes wrong. A panic in a
terminal prints its message and where it happened. A panic in WebAssembly
prints `unreachable`, and nothing else, unless something was told to keep the
message: `console_error_panic_hook` does that, once, the first time a session
starts. The page shows the message in place of a reply, and closes the prompt,
because a module that has panicked cannot be trusted with another line.

The feature, and the two dependencies it turns on:

<!-- bower repo="hello-playbook" step="repl-wasm" file="Cargo.toml" op="append" -->

```toml

[lib]
crate-type = ["rlib", "cdylib"]

[features]
wasm = ["dep:wasm-bindgen", "dep:console_error_panic_hook"]

[dependencies.wasm-bindgen]
version = "0.2"
optional = true

[dependencies.console_error_panic_hook]
version = "0.1"
optional = true
```

`cdylib` is the kind of library a WebAssembly module is; `rlib` keeps the
ordinary one, which the example and the tests link.

The compiler needs the target installed. Naming it in the pinned toolchain
means anyone who clones the repository gets it the first time they build:

<!-- bower repo="hello-playbook" step="repl-wasm" file="rust-toolchain.toml" op="replace" -->

```toml
[toolchain]
channel = "1.95.0"
components = ["clippy", "rustfmt"]
targets = ["wasm32-unknown-unknown"]
```

And one more thing changes, because chapter 5 meant it. Until now `cargo deny`
has checked the dependencies of the default build, and that was every
dependency there was. An optional one is only in the graph when its feature
is on, so the gate would never look at `wasm-bindgen`. One table fixes that,
and the first thing it finds is a licence: `wasm-bindgen` builds its
attributes with `syn`, and `syn` reads identifiers with `unicode-ident`, which
carries the Unicode licence as well as MIT or Apache.

<!-- bower repo="hello-playbook" step="repl-wasm" file="deny.toml" op="replace" -->

```toml
[advisories]
version = 2

[licenses]
version = 2
# Exactly the licences this project actually needs. A longer list is not
# safer — it is a longer list of things you have stopped checking.
# Unicode-3.0: unicode-ident, through wasm-bindgen's macros (chapter 8).
allow = ["Apache-2.0", "GPL-3.0-or-later", "MIT", "Unicode-3.0"]

[bans]
multiple-versions = "warn"

# Every feature's dependencies, not only the default build's: an optional
# dependency is still shipped by whoever turns it on.
[graph]
all-features = true
```

## Try it

Type a name and press Enter. A blank line greets the world.

<!-- bower repo="hello-playbook" repl="cargo run -q --example repl" -->

```text
> Ada
Hello, Ada!
>
Hello, world!
```

The two exchanges above are not a picture of a session. `bower verify` builds
this step, runs `cargo run -q --example repl`, types `Ada` and an empty line
into it, and fails the book if the replies are not these. The prompt under them
is the same `Session`, compiled to WebAssembly from this step's tree and
running in your browser. In the epub and the PDF there is nothing to type into,
so the transcript is all there is.
