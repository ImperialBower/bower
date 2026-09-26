# Laser Swords

One of my favorite aspect of Star Wars lore is the relationship between a Jedi, and their light saber.
The highest compliment Darth Vader could give to his son was
[this simple statement of fact](https://www.youtube.com/watch?v=WDnoczxzQyg): "I see you have constructed a new light
saber." Their tools were sacred. Building them, mastering them was a rite of passage... a matter of life and death.

Mastery is the relationship between a person and their tools. For my mother's father, who
helped put the first man on the moon, it was his protractor, compass and slide rule. For my father's
father, who was a card shark, master salesman, state senator, and mob researcher, it was a deck of cards, his mastery
of cross referencing media stories long before the internet, and his ability to make you feel like the most important
person in the room.

~~How rarely do we think about the consequences of our creations from that perspective.\? We are divorced from the
frustrated single mother just trying to schedule a doctor's appointment for her child, or the family trusting
the "autonomous" driving software to take them home safely. We live in the age of disruption... the golden age of grift. 
The software written by the giants before us in the mainframes of our global financial systems still powers the world. 
Their creators aren't billionaries because their created a tool to look at pictures of cats on a computer, or suckered 
states into giving them carbon credits for their gas powered "climate saving" electric vehicles, and yet every single
cent of these "titans" of silicon valley owns their fortunes to those before them that built the digital highways
that enable their hubris. They are the ultimate "welfare queens" hoovering up every last cent of capital on the
planet.~~ 

~~The man who invented the spreadsheet mainly got a footnote on wikipedia for his creation
of the single most utilitarian software application of all time.~~

In starting this journey together, I am going to share my love of the craft. I want to show you how the tools  of
our chosen path are the foundation that underpins everything. You can chose the path of our age, and let the coding
agents do the work for you. They will leave you weak; another clone in a vaste army of replacable clones that cant hit
the side of a barn, let alone rescue a princess, and are only their to make the powerful project the illusion of strength.
Cannon fodder in a world where humanity's value towards humanity has never been lower. 

Yet while it feels like everyone is telling you to cut corners, to get rich quick, to make that bet on the stars, the
value of craft has never been higher. You see, the secret to beating the odds in a market based world, you need to
clock where everyone is headed, and go in the opposite direction.

I'm not advocating that you ignore the chaotic innovations that are generative pre-trained transformers like Code
Claudette and Chat Gipity. What I am advocating is that you don't become their bitch. If you don't understand 
the underlying why of the droids you're having do your bidding, it's you that's the droid. Replaceable. Expendible.

~~When I interview candidates for jobs, it frustrates my colleges from HR, and also many of my more tech savy 
coworkers. I look at their resume, and simply ask them about their tool stacks. I see you're a Java developer.
How do you test your code? Unit? Which version do you prefer? Angular and React. Why would you recommend one
over the other to a client? What Python package manager is your preference? It's amazing how quickly you can
tell that the light saber they are presenting as their own is borrowed. Every once in a very rare while do you
get to have a real indepth discussion about~~ 

# The First Perspective

When I meditate on systems, of the the first ways I try to visualize them is through perspectives. A bank through
customers, tellers, and payment processors; a 

If it's a bank, it's through customers, and bank tellers, and payment processors, and regulators, and a miriad number of
other systems that interact with it. 

One of the reasons I
like poker so much as the foundational domain for this work is that it has all of the perspectives
spelled out plainly if you care to notice.

While there are perspectives to the domain we will be working with, there are also perspectives
in software systems. We build things that run on servers. Those servers are interacted with by 
clients. Those servers are monitored by platforms and engineers. The data they create, process, 
and use are stored in databases. 

None of those perspectives matter at all without the first perspective: you. That means being able
to run code and develop it. Here's my setup: 

- macOS 26.7 on Apple Silicon
- [Oh My Zsh](https://ohmyz.sh/)
- [JetBrains RustRover](https://www.jetbrains.com/rust/), [VSCode](https://code.visualstudio.com/) & [Neovim](https://neovim.io/)
- [Rustup](https://rustup.rs/) & [Cargo](https://doc.rust-lang.org/cargo/)

## Let's go

First thing we're going to do is create a new Rust project. One of the things that I really love about
the language is how easy they make it to manage projects. Languages like Python are a hellscape.
[Uv](https://docs.astral.sh/uv/), [Poetry](https://python-poetry.org/),
[Hatch](https://hatch.pypa.io/latest/), [PDM](https://pdm-project.org/en/latest/),
[pip](https://pip.pypa.io/en/stable/); gang, I love ya, but come on. I just got myself acclimated to 
Poetry when uv became all the rage. 

Rust removed all the uncertainty. Install Rust with [Rustup](https://rustup.rs/). Manage your projects
with [Cargo](https://doc.rust-lang.org/cargo/).

```shell
cargo new rust4failures --lib
```

You'll notice that we're using the [lib flag](https://doc.rust-lang.org/cargo/commands/cargo-new.html#option-cargo-new---lib).
By default, `cargo` will create a repo with a main file, but when I am doing domain exploration like
this, I like to start off with a library that I can use in different contexts. 

Let's go over what we get out of the box.

## `Cargo.toml`

This is the [dramatis personae](https://en.wikipedia.org/wiki/Dramatis_personae) of any Rust project. As we work through
things it will fill with a cast of supporting characters as we add things like unit tests, examples, and support for
[web assembly](https://en.wikipedia.org/wiki/WebAssembly).

<!-- bower repo="rust4failures" step="cargo-init" file="Cargo.toml" msg="init" -->

```toml
[package]
name = "rust4failures"
version = "0.1.0"
edition = "2024"

[dependencies]
```

## `.gitignore`

These are the files that we don't want committed to our git repo. A while ago on a PR I was chastized for adding a 
bunch of IDE config folders saying that it was best practice to place them in a global gitignore file, so here's
[mine](https://gist.github.com/folkengine/ce01eb4b6f8a5bd26c926725b9a12778). 

I just want to take a moment to thank all the jerks pointing out when I was being a newb. This is the way.

<!-- bower repo="rust4failures" step="cargo-init" file=".gitignore" msg="init" -->

```shell
/target
```

## `src/lib.rs`

This is Grand Central Station for our library. Right now it's just a function and a dream, but some day... 

<!-- bower repo="rust4failures" step="cargo-init" file="src/lib.rs" msg="init" -->

```rust
pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
```

## Let's make it our own.

Now that we have the project initialized, let's add some customizations to, shall we say, "harden" things. 

## `rust-toolchain.toml`

First thing we're going to do is add a new file to the repo: the
[rustup toolchain file](https://rust-lang.github.io/rustup/overrides.html#the-toolchain-file). The great thing about
this is that you don't have to remember to install the two main components we will be working with, clippy and rustfmt.

<!-- bower repo="rust4failures" step="clippy-pendantic" file="rust-toolchain.toml" msg="adding rust-toolchain.toml" -->

```toml
[toolchain]
channel = "1.94.1"
components = ["clippy", "rustfmt"]
```

##### Release Channel

Rather than setting `channel` to one of the release channels of
[stable, beta, or nightly](https://doc.rust-lang.org/book/appendix-07-nightly-rust.html#choo-choo-release-channels-and-riding-the-trains),
we are going to specify an exact version of the toolchain. This is because

1. Later on, when we add linting, new lints can get added, and we don't want to accidentally break the build.
2. It's a trauma response to having one too many times where a slight difference in versions of a language created brutal nasty bugs.

##### Components

Next, we're adding two rustup components that are essential to my Rust development. 

###### `rustfmt`

Having solid consistent formatting will save you so much time dealing with pull requests when 
you have teams of more than one developers. While I love to listen to developers debate about
[tabs vs. spaces](https://www.youtube.com/watch?v=oRva7UxGQDw), my personal opinion is that 
I don't give a shit. Pick one and move on. 

Luckily, Rust makes all that drama go away with [rustfmt](https://rust-lang.github.io/rustfmt/?version=v1.10.0&search=).

###### `clippy`

Rust's [Clippy linter](https://doc.rust-lang.org/clippy/index.html) is the best in the business. And since I'm insane, I like to [dial it up to 11](https://en.wikipedia.org/wiki/Up_to_eleven) with
the [pedantic setting](https://doc.rust-lang.org/clippy/lints.html#pedantic).
![Spinal_Tap_-_Up_to_Eleven.jpg](images/Spinal_Tap_-_Up_to_Eleven.jpg)

## `Cargo.toml`

Here's our updated `Cargo.toml`:

<!-- bower repo="rust4failures" step="clippy-pendantic" file="Cargo.toml" op="replace" msg="Set clippy linting to pedantic" -->

```toml
[package]
name = "rust4failures"
version = "0.1.0"
rust-version = "1.94.1"
edition = "2024"

[dependencies]

# bower:begin dev-dependencies
# bower:end dev-dependencies
[lints.clippy]
pedantic = { level = "warn", priority = -1 }
expect_used = "warn"
unwrap_used = "warn"
upper_case_acronyms = "allow"
```

### `rust-version`

`1.94.1` is what's the latest at the time of this writing. Maybe, we'll update it. Maybe we won't.

### `[lints.clippy]`

When I started working on this project, lints were set at the top of the primary file in the project, like this:

```rust
#![warn(clippy::pedantic)]

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
```

Since Rust 1.74.0, the preferred method of setting lints is in the project's `Cargo.toml` file. One big benefit
of this is that applies to all of the crates in the project, if you have more than one. 

Let's break down the lint settings. 

### Pedantic Linting

First off, the pedantic lint. Here's what the [clippy docs](https://doc.rust-lang.org/clippy/lints.html#pedantic) says about it: 

> This lint group is for Clippy power users that want an in depth check of their code.

Yes! [I'm have the power 💪!](https://www.youtube.com/watch?v=hzrsG1NE2CQ) Let's go!

The reason I've set `priority = -1` is to make sure that these lints go first, so that if I override any of them, such
as `upper_case_acronyms`, I am sure that my settings hold. Since the linting doesn't ensure a specific order without
a priority setting, this is how you lock it in. 

### Upper Case Acronyms

This is a selfish stylistic thing with me. I just like the look of `Card::SIX_SPADES, Card::SEVEN_SPADES` a lot more
than `Card::SixSpades, Card::SevenSpades`. Maybe that's the old C programmer in me. 

### Expect and Unwrap

Finally, this is probably the most important Rust lint that you an set, and TBH, I am surprised that it isn't a part
of the pedantic lints: `expect_used` and `unwrap_used`. Here's why:

On [November 18, 2025 Cloudflare's engineering team](https://blog.cloudflare.com/18-november-2025-outage/) released the
following code update:

```rust
/// Fetch edge features based on `input` struct into [`Features`] buffer.
pub fn fetch_features(
    &mut self,
    input: &dyn BotsInput,
    features: &mut Features,
) -> Result<(), (ErrorFlags, i32)> {
    // update features checksum (lower 32 bits) and copy edge feature names
    features.checksum &= 0xFFFF_FFFF_0000_0000;
    features.checksum |= u64::from(self.config.checksum);
    let (feature_values, _) = features
        .append_with_names(&self.config.feature_names)
        .unwrap();
```

It brought down a significant portion of the internet. Can you spot why? If you're like me, as soon as you looked over
this code you let out a cackle of pure glee. _Nooooooo, not that?!!!!_

---

See, unwrap() has this wonderfully nasty habit of crashing your programs when something returns `Err` or `None`. This
is why you never ever ever ever use `unwrap()` like this and why as soon as I saw this error, and went through all
my rust libraries and made sure there weren't any of them hiding in my code.

TBH, whomever wrote this code is a real boss. I know they're probably really embarassed by it, but it takes a real king
to bring down the internet with a single line of code. I remember the time I DDOSed my own startup when I had our email
servers email me whenever an error was seen on the site. 

Failure is a gift, and this example didn't just teach the coder a valuable lesson, it taught an entire planet of Rust
developers, while giving us all a good laugh. 

I do have one exception to this lint: I don't enforce it in tests. I want my bad tests to fail hard, and I want it to 
be as easy as possible to get the the meat of what we are testing. 

