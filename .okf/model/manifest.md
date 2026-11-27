---
type: Domain Concept
title: The step manifest — .bower/steps
description: STEPS.md's machine-readable twin in a generated repository's final tree; what bower-follow reads instead of bower.toml.
tags: [model, kernel, reader, epic-14]
timestamp: '2026-11-26T00:00:00Z'
---

# What it is

A line-oriented text file at `.bower/steps`, written beside `STEPS.md` into the
**final tree only** (so it moves only the last commit's SHA). `bower-core`
writes it (`Manifest::of`, `Manifest::text`) and reads it (`Manifest::parse`):
a `String` in, a value out, no format crate.

# Shape

```
format 1
book "hello-playbook"
repo "hello-playbook"
site "https://…"
check "cargo check"
verify "cargo test"
given-file "tests/"
given-region "tests"

000 scaffolding
011 test-that-fails tag=step-011-test-that-fails expect=test_fail line=main chapter=src/ch04….md anchor=step-test-that-fails url=… given=src/lib.rs msg="…"
    exercise answer=test-that-passes reveal=fold test=greets task="Make the test pass"
```

Values are bare when one plain token, `{:?}`-quoted otherwise, so a `|` in a
subject survives (the weakness of scraping `STEPS.md`). An unknown `format` is
refused with "upgrade bower-follow". `format 1` is the shared line-format
convention (seam S4) the media sheet, edition manifest and `media.lock` follow.

# Hands-on split

Per step, every file it touches is **given** (each write matches a `given`
path pattern or region), **yours** (none does), or **mixed** (some do).
`HandsOn::classify` computes it from the plan's `touches`, so the author's
`verify --hands-on` and the reader's `next --hands-on` cannot disagree. The
hands-on tree is the parent's tree with only the given files laid over it
(`HandsOn::tree`, `HandsOn::attempt`). Testkit properties 18 and 19 pin both.

The given set is `[repos.X.follow] given` in `bower.toml`, defaulting to
`Cargo.toml`, `Cargo.lock`, `tests/`, `benches/`, and the region `tests`.

# Related

* [bower-follow](/commands/follow.md) — its reader.
* [Exercise](exercise.md) — `answer`, `tests`, and `reveal` come from it.
* [Branch](branch.md) — `line=` decides what "next" means.
