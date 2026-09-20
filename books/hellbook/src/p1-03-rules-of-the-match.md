# Rules of the Match

## The mission

1. Fork the kata.
2. Make the
   [failing GitHub Actions](https://docs.github.com/en/actions/monitoring-and-troubleshooting-workflows)
   green.
3. ...
4. Profit!

That's it. There's no spec to read and no feature to build. The program
should print `Hello, world!`, and every check in the CI workflow should pass.

## The rules

**Win the way the referee counts.** Green means green on GitHub, on every job,
on every compiler in the matrix. "It works on my machine" is a forfeit.

**No bribing the referee.** Deleting a failing test, sprinkling
`#[allow(...)]` over the lints, or removing a job from the workflow will turn
the checks green. It doesn't count. If a check is *wrong*, you can fix the
check, but you have to be able to explain why it was wrong.

**No outside help, the first time through.** Not a search engine, not a
chatbot, not a friend. The compiler, the tools, and their documentation are
fair game; they're what you'll have on the job. Part IV is where the robots
get their turn.

**Time yourself.** Not to race anyone. Just so that, when you read Part IV,
you have a number to compare with.

## How to read this book

- **Part II is safe.** It walks through the kata's files and explains what
  each piece of Rust is *for*. It doesn't tell you what's broken. Each chapter
  ends with a bit of **🥊 Corner Advice**: a nudge, not an answer.
- **Part III is the spoiler.** Read it after you've finished, or after you've
  truly given up. It fixes one thing per round, in the order the referee
  reports them, and explains both the fix and the wrong fixes that are easy to
  reach for.
- **Part IV is the payoff.** Once you know every defect, you can score the
  machines.

## The companion repository

Every round in Part III is a real commit in the book's companion repository,
generated from the book itself. Each round is tagged, so you can check out the
exact state of the code at any point in the fight:

```console
$ git clone https://github.com/abstecker/hellbook
$ cd hellbook
$ git tag                     # every round, in order
$ git checkout step-004-r2-types
$ make ci                     # see exactly what the chapter shows
```

The compiler output quoted in Part III isn't pasted in by hand. Every time
this book is built, each round is replayed and re-run, and the build fails if
the compiler's message has drifted from what the page says. If a new Rust
release changes a diagnostic, the book finds out before you do.

The AI contenders' attempts live on their own branches in that repository,
one per contender, as they handed them in.

> ✍️ **EDITOR:** Confirm the companion repo's owner and name before
> publishing; `bower.toml` currently says `abstecker/hellbook`. Tag names are
> assigned by step number, so check them against `bower.lock` once the book
> settles.
