---
type: CLI Command
title: bower-follow (and bower follow)
description: The reader's CLI — walk a generated repository step by step on a branch of one's own, and judge one's own tree with the checks that verified the book.
tags: [command, reader, exercise, epic-14]
timestamp: '2026-11-26T00:00:00Z'
---

# Usage

```
bower-follow start [<url> [<dir>]] [--from <step>] [--restart]
bower-follow where
bower-follow diff [--stat]
bower-follow next [--force] [--no-check] [--reveal]
bower-follow next --hands-on [--force] [--no-check]
bower-follow check [--at <step>]
bower follow <same arguments>          # execs bower-follow; needs no bower.toml
```

A step is named by its id, its tag, or its number. `bower-follow` is its own
crate and binary, built from `bower-core` alone (`make follow-light`), so a
reader installs it without `gix` or `clap`:
`cargo install --git https://github.com/ImperialBower/bower bower-follow`.

# What it reads and writes

It reads [the manifest](/model/manifest.md), `.bower/steps`, off `main` — never
off the working tree — and refuses a repo whose `STEPS.md` lacks the marker,
or that predates the manifest. It shells out to the reader's own `git`.

It writes the working tree and one state file, `.git/bower-follow`
(`repo`, `at`, `attempting`). The only ref it moves is `follow`, which `start`
creates. It never commits, fetches, or pushes, and has no network code.

# The verbs

* **start** — clone if given a URL; refuse a dirty tree or an existing
  `follow` without `--restart`; branch `follow` at the step (default: the
  first).
* **where** — step k of n on its line, tag, chapter, book URL, exercise, mode.
* **diff** — the working tree against the target step's tag, new files
  included (a throwaway index; the reader's is untouched). Never against an
  answer the book keeps hidden.
* **next** — the next step on the line: print its diff, write its files
  (exec bit kept), move the position, run `check`. A file the reader changed
  is refused by name unless `--force`. A branch head ends the walk. An
  answer with `reveal="never"` needs `--reveal`.
* **next --hands-on** — write only the next step's *given* files and attempt
  it. A *trivial* step (its claim holds already) is reported and left as
  reading; a *mixed* step is refused by name.
* **check** — the step's claim against the reader's tree, through the
  kernel's `Verdict::judge`, the function `bower verify` uses. On an
  exercise it judges the **answer**. Exit 0 holds, 1 does not, 2 `follow`
  could not run. On the book's own tree a failure means the toolchain
  differs.

# Attempts and acceptance

While the reader attempts a step — after `next --hands-on`, or on an exercise
they have started — `next` accepts a tree that passes `check`: the position
moves to that step and the reader's files stay. A failing attempt is taken
over only with `--force`.

# Recovery and staleness

A lost state file is recovered when `HEAD`'s tree is a step's and a `follow`
branch exists. A main-line tag that is not an ancestor of `main` means the
book was rebuilt after the clone; `follow` prints `git fetch --tags --force`
and fetches nothing.

# In a fork's CI

The state file never leaves `.git`, so CI names the step:

```yaml
on: push
jobs:
  follow:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
        with: { fetch-depth: 0 }   # tags and main: follow reads both
      - run: cargo install --git https://github.com/ImperialBower/bower bower-follow
      - run: bower-follow check --at test-that-fails
```

`check --at` is the lean of EPIC-14 open question 3, not its decision.

# For authors

`bower verify --hands-on` judges every step on the tree a hands-on reader
starts from and reports each as exercise, trivial, mixed, reading, or
unjudged — see [bower verify](verify.md). It reports and never fails.
