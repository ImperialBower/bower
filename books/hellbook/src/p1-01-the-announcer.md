# The Announcer

ANNOUNCER:

> *Two programmers walk in, one walks out. Who will triumph...*

`     `💥💥 EXPLOSIONS 💥💥<br>
`     `CUE [Gonna Fly Now, aka the Rocky Theme](https://www.youtube.com/watch?v=_YYmfM2TfUA)

> *the naive young developer, trying to thrive in our cruel technocratic
> society...*

`     `💥💥 LASER SHOW 💥💥<br>
`     `CUE [Flight of the Conchords' Robots](https://youtu.be/2IPAOxrH7Ro?t=86)

> *or Broboto, the Soulless Savage AI Robot, trained by Silicon Valley,
> hellbent on terminating anyone who dares to clutch a keyboard?*

Sure, every sociopathic CEO on the planet is trying to replace you with AI.
But can they? These programming streets are hard, and the defects don't play
by the [Marquess of Queensberry Rules](https://en.wikipedia.org/wiki/Marquess_of_Queensberry_Rules).
Right now, hundreds of thousands of clueless users and vapid script kiddies are
foaming at the mouth to do incredibly stupid and cringeworthy things to any
program released into the wild.

Are you going to run back to mommy's safe warehouse job, or are you going to
step up and take on the AI horde? Do you have what it takes? Do you have the
intestinal fortitude to enter the

```text
██╗  ██╗███████╗██╗     ██╗         ██╗███╗   ██╗     █████╗
██║  ██║██╔════╝██║     ██║         ██║████╗  ██║    ██╔══██╗
███████║█████╗  ██║     ██║         ██║██╔██╗ ██║    ███████║
██╔══██║██╔══╝  ██║     ██║         ██║██║╚██╗██║    ██╔══██║
██║  ██║███████╗███████╗███████╗    ██║██║ ╚████║    ██║  ██║
╚═╝  ╚═╝╚══════╝╚══════╝╚══════╝    ╚═╝╚═╝  ╚═══╝    ╚═╝  ╚═╝

 ██████╗███████╗██╗     ██╗
██╔════╝██╔════╝██║     ██║
██║     █████╗  ██║     ██║
██║     ██╔══╝  ██║     ██║
╚██████╗███████╗███████╗███████╗
 ╚═════╝╚══════╝╚══════╝╚══════╝
```

## What this book is

This is a book about one tiny, broken program, and all the ways it can fail.

It's built around the
[Hell in a Cell Kata](https://github.com/devplaybooks/hell_in_a_cell_kata_rust_edition):
a `Hello, World!` in Rust, deliberately riddled with defects, guarded by a
continuous integration workflow that won't let any of them slide. Your job is
to make the checks go green. The checks don't care about your feelings.

The book comes in four parts:

1. **Before the Bell.** This part. Why the cell, why Rust, the rules of the
   match, and how to set up your corner.
2. **The Kata.** The broken code, file by file, with enough explanation to
   know what each piece is *for*, and no hints about what's wrong with it.
   This is where you put the book down and fight.
3. **The Fight, Round by Round.** The solution, one fix per commit, in the
   order the referee reports the failures. Every intermediate state is real:
   each round is a tagged commit you can check out, and the error message
   printed in each chapter is the one the compiler actually gave, checked
   every time this book is built.
4. **Man vs. Machine.** The same kata, handed to AI coding agents. What they
   fixed, what they missed, and what that tells you about working with them.

> ✍️ **EDITOR:** A paragraph in your own voice about *why* you wrote this.
> The frustration with "AI will replace developers," the "AI vibe sludge,"
> whatever got you to build a kata as a cage match. This is the hook, and it
> should be yours.
