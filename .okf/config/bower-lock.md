---
type: Configuration
title: bower.lock
description: The resolved plan as human-readable text, checked in so reordering shows up in review — written by the kernel, and never parsed.
tags: [config, lock, determinism]
timestamp: '2026-11-07T00:00:00Z'
---

# What it is

A generated, human-readable manifest of the resolved [plan](/model/plan.md): one
line per [step](/model/step.md), grouped by repo. It lives at the book root and
**is checked in**, so that reordering appears in diffs and code review rather
than as a silent history rewrite.

# The grammar

One line per step:

```
{seq:03} {id} expect={expect} anchor={chapter}:{line} files={comma,joined}[ play={n}][ {line suffix}]
```

The line suffix is empty for a main-line step, so a straight-line book's lock is
what it always was. A [branch](/model/branch.md) step adds
` line={branch} parents={n,…}`; a merge step adds ` parents={n,…} merges={branch}`.

Then, indented under the step, whatever it carries:

```
    exercise form={form} answer={answer} task={task:?}
    | {detail}
    output {check|verify} at={chapter}:{line}
    output run "{command}" at={chapter}:{line}
    > {recorded line}
    repl "{command}" at={chapter}:{line}
    | {transcript line}
```

Every recorded [output](/model/captured-output.md) line and every
[REPL](/model/repl.md) transcript line is in the lock, so rewording one shows up
in review as a lock diff as well as a chapter diff.

After a repo's steps, only for a repo that has branches:

```
[{repo}.branches]
{name} from={seq:03} head={seq:03} merged={seq:03|no}[ pr={title:?} state={state}]
    | {PR body line}
```

# A real fragment

```
# bower.lock — generated; review, don't edit

[hello-playbook]
001 cargo-init expect=pass anchor=src/ch01-a-repo-that-builds.md:8 files=Cargo.toml,src/main.rs
002 hello-runs expect=pass anchor=src/ch01-a-repo-that-builds.md:42 files=
    output run "cargo run -q" at=src/ch01-a-repo-that-builds.md:48
    > Hello, world!
…
021 shout expect=test_fail anchor=src/ch07-try-it-on-a-branch.md:10 files=src/lib.rs line=try/shout parents=020
…
025 merge-greet-many expect=pass anchor=src/ch07-try-it-on-a-branch.md:115 files= parents=024,023 merges=feat/greet-many
…

[hello-playbook.branches]
try/shout from=020 head=021 merged=no pr="Shout the greeting" state=open
    | Louder is not better when the tests pin the exact words. Left open, on
    | purpose: this is the attempt that did not work.
feat/greet-many from=020 head=023 merged=025 pr="Greet many names at once" state=merged
```

`files=` is empty for a step that writes no file — a step can exist to carry a
commit message alone.

# Written by the kernel; never parsed

`lock_text()` lives in `bower-core/src/plan.rs` and is **the only definition of
this format.** There is no parser anywhere in the codebase.

[`bower status`](/commands/status.md) compares *rendered text* against the file
on disk, as a line-set difference. That is deliberate: a parser would be a
second definition of the format, free to disagree with the writer. Comparing
rendered output means the two can never drift.

# The anchor is a line number — so prose edits invalidate it

`anchor=src/ch01-a-repo-that-builds.md:8` is a chapter line. Insert a paragraph
above a directive and every anchor below it moves, making the lock stale.

That is the report working correctly, not a defect. The remedy is
[`bower plan`](/commands/plan.md), which `make plan` runs for `hello-playbook` as
part of `make build` so a sweep never leaves a stale anchor behind. The other
books are outside that sweep: `make hell-plan` re-plans `hellbook`, and
`rust4failures` has no plan target — run `bower plan` on it by hand. Only
`plan` and `verify --record` write the lock; `build` never does.

# Citations

[1] `bower-core/src/plan.rs` (`lock_text`, `line_suffix`), `bower/src/status.rs`, `books/hello-playbook/bower.lock`
[2] [`bower-spec.md` §4](/references/bower-spec.md)
