# The Cell

You and your AI opponent will be locked inside a cell built from the
[Rust](https://www.rust-lang.org/) programming language.

## Why Rust?

Because it's difficult, and cruel, and the programmers who code in it are all
assholes. Naturally, since I am an asshole, it's my favorite language.

Seriously, though: because of its strict nature, it's the perfect antidote to
the AI vibe sludge coming out these days. Rust doesn't let anything slide.
Other languages let you get away with things, and the bill comes due in
production, at 3 a.m., on a holiday weekend. Rust sends the bill before the
code ever runs:

- **The compiler** refuses to build code whose types don't line up, and it
  explains itself better than any compiler you've ever used.
- **Clippy**, the linter, has hundreds of opinions about how Rust *ought* to
  be written, and in pedantic mode, it shares all of them.
- **rustfmt** settles every formatting argument, for everyone, forever.
- **rustdoc** compiles and runs the examples in your documentation, and checks
  that every link in it points at something that exists.

Each of those is a judge. Put them all in a CI workflow with warnings turned
into errors, and you get a cell that nobody, human or machine, can talk their
way out of.

## Why `Hello, World!`?

The problem is simple: `Hello, World!`. Yes,
[Hello, motherfucking World!](https://en.wikipedia.org/wiki/%22Hello,_World!%22_program):
the most overused programming exercise on the planet, beaten so hard it's
turned into the finest McRib-worthy
[pink slime](https://en.wikipedia.org/wiki/Pink_slime).

That's the point. There's no algorithm to get lost in, and no domain to
learn. Everybody knows what the program should do, so every bit of your
attention goes to *how* it's broken. And there's a lot of broken packed into
thirty-three lines.

## Where it came from

The kata started life as
[The World's Simplest Kata](https://github.com/devplaybooks/rust_worlds_simplest_kata):
a quick way to check that a new Rust setup could build, test, lint, and
format. Break a few things on purpose, and it doubles as a tour of every gate
a Rust project should have. Break a few more, and it's a cage match.

> ✍️ **EDITOR:** The history. When you wrote the original, why, and when it
> turned into Hell in a Cell. If it has been used in workshops, trainings, or
> interviews, tell a story about how people did.

## Katas

A [kata](https://en.wikipedia.org/wiki/Kata_(programming)) is a small
exercise, meant to be repeated until the moves are automatic. The word comes
from martial arts, where a kata is a choreographed sequence practiced alone
until it's reflex.

This kata is less *practice form* and more *sparring partner*: you fight it
once, it beats you up a little, and you come out knowing where your guard is
low.

> ✍️ **EDITOR:** Optional: a nod to Dave Thomas's code katas and the software
> craftsmanship crowd, or your own history with katas.
