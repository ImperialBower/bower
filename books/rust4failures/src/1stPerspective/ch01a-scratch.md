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

But, wait a minute. Why are we skipping ahead of ourselves and using a custom library when we haven't even rolled our own? Let's
throw away clap and do it ourselves first.

There are two ways you can approach command line input. The simplest way is to just read the value in from the arguments
passed into the program like this:

<!-- bower repo="rust4failures" step="command_line_pk" file="examples/pkenv.rs" msg="Adding basic env input" part="includes" -->

```rust
use std::env;
```

The Rust Standard Library, or `std` is going to be a significant source of the power behind your coding. The Rust core
group is insanely well thought out, and a lot of their decisions have been learning from the mistakes of the brave 
pioneers that went before them. 

> ASIDE: One of my favorite programming books is [Joshua Bloch's Effective Java](https://www.oreilly.com/library/view/effective-java-3rd/9780134686097/)
> The frankness with which he goes over the mistakes they made early on when developing libraries for the language had a
> profound effect on me. 

The `std` library is going to be your [bat utility belt](https://en.wikipedia.org/wiki/Batman's_utility_belt) throughout
your journey as a Rust developer. 

> ASIDE: IDK why I am always using militaristic references when I talk about code. Clearly it's some sort of trauma 
> response to feelings of inferiority I had as a child, but there you have it. And let's be real... Batman was a 
> significant part of the problem. His families hording of wealth, and exploitation of the masses of Gotham City
> is a bit reason why there was so much crime in the city in the first place. Rather than seeing that his trauma was fueled
> by the very greed his family lived by, he decided to double down on their dark path of militaristic expansion, and
> exploitation creating a toxic cycle of exploitation. The fact that he personally profited by the people criminals
> he put in Arkam Asylum is a clear sign of just how broken he was as a person. Superman had nothing to gain from his
> actions but a personal feeling of satisfaction. Bruce Wayne, however, was a bottonless pit of unfullfillable need
> that stands as the warning symbol of our times.

I will confess that in my early days as a developer, I spent a lot of time studying the core documentation of the 
languages I was programming in. Yes, I was one of those assholes that read the Monster Manual and the D&D Dungeon
Master's Guide even though I was just a player. You can't find a better collection of free online reading material
than what is available for Rust developers.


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
