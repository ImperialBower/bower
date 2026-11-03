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

<!-- bower repo="rust4failures" step="command_line_pkio" file="examples/pkio.rs" msg="Creating example repl" part="includes" -->
