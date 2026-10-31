# The Command Line Perspective - scratch

When I code I like to be able to play with my code. While I am a fanatic about testing, there
is a fundamental weakness in unit testing: all unit tests are self fulfilling prophecies.As a 
developer, you need to convieve it, to create it. The thing is, visualizing things is something
that can be rather challenging for people. We have so many built in preconceived notions, and
compound on top of the the fact that the human brain can be very bad at picturing things it has 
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

But, wait a minute. Why are we skipping ahead to using a custom library when we haven't even rolled our own? Let's
throw away clap and do it ourselves.

There are two ways you can approach command line input. The simplest way is to just read the value in from the arguments
passed into the program like this:

<!-- bower repo="rust4failures" step="command_line_pk" file="examples/pkenv.rs" op="create" msg="Adding basic env input" -->


```rust
use std::env;
```

Commemt 1

```rust
fn main() {
    let args: Vec<String> = env::args().collect();
    let cards = args.get(1).expect("please provide cards");
```

comment 2

```rust
    println!("Your cards: {cards}");
}
```
