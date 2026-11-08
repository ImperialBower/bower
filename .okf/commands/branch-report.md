---
type: CLI Command
title: bower branch-report
description: Fetches every branch and tag on a book's published remote and reports whether each committed tree still passes the book's own check and verify commands. Read-only.
tags: [command, verification, github, report]
timestamp: '2026-11-07T00:00:00Z'
---

# Usage

```
bower --book <DIR> branch-report [--repo <NAME>] [-o|--out <PATH>] [--work <DIR>]
```

`--out` defaults to `BRANCH_REPORT.md`. With one repo selected it is written
there; with several, `--out` names a directory and each repo's report is
written inside it as `<name>-BRANCH_REPORT.md`. Naming a `--repo` with no
`github` key is an error; left unset, repos without one are skipped silently.

# The question it answers

Does what a reader can fetch still build? [`bower verify`](/commands/verify.md)
proves the book's claims against trees computed from the book; nothing re-checked
the *published* branches — `hello-playbook`'s `try/shout` and `feat/greet-many`,
`hellbook`'s contender branches, every step tag — after they were pushed, and
none of them with the book's own referee (`make ci` for `hellbook`, not plain
`cargo test`).

# What it does

1. Requires `gh` (`GitHubForge::preflight`) and lists every remote **branch and
   tag** (`RefKind::Branch | Tag`).
2. Fetches each by full ref into one scratch **bare** repository per remote —
   so a shared-history pack is fetched once — then exports the tip's tree with
   `git archive | tar -x -m`. A real fetch, because GitHub's git server
   disables `git-upload-archive`, so `git archive --remote` is refused outright.
3. Runs the repo's `check`, then `verify` (defaults `cargo check` / `cargo
   test`), with the same toolchain probe and timeout as `bower verify`, and its
   own `target-NNN` directory per ref.
4. Writes one row per ref: name, kind, the SHA actually tested, and
   `PASS` / `FAIL` / `-` for each command.

The repo's `site_branch` is never fetched or run — `SKIP (site branch)`, counted
as neither pass nor fail, since `cargo check` on rendered HTML would turn every
real book's report permanently red.

# Exit status and scratch

Non-zero if the remote cannot be listed, or any ref errors or fails. The default
`--work` is a fresh, unpredictable directory under the system temp directory,
removed when the run succeeds and kept (its path printed) when it fails, so a
failure can be inspected.

# The make targets

```
make branch-report-hello      # books/hello-playbook/BRANCH_REPORT.md
make branch-report-failures   # books/rust4failures/BRANCH_REPORT.md
make branch-report-hell       # books/hellbook/BRANCH_REPORT.md
```

Its local sibling is `bin/check-branches`, which does the same for bower's own
branches — see [CI lanes](/operations/ci-lanes.md).

A report is also how stale remote refs show up: pushes never prune tags, so
`rust4failures`'s report still lists step tags from earlier plans.

# Citations

[1] `bower/src/branch_report.rs`, `bower/src/main.rs` (`BranchReport`), `Makefile`
[2] `docs/EPIC-22_Branch_Reports.md` (its header still reads "Planned"; the code shipped in PRs #18 and #19), `books/rust4failures/BRANCH_REPORT.md`
