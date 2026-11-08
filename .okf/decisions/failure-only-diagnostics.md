---
type: Decision
title: compile_fail asserts failure, not a diagnostic snapshot
description: Decided 2026-09-01 (EPIC-02) — verify asserts the check command fails without matching a stored pattern; amended 2026-09-11 by EPIC-11, which lets a book opt in to recorded, checked compiler output.
tags: [decision, verification, testing, amended]
timestamp: '2026-11-07T00:00:00Z'
---

# The question

Should a `compile_fail` [expectation](/model/expectation.md) also match the
compiler's stderr against a stored pattern, trybuild-style?

# The decision

**Failure-only.** Recorded in EPIC-02, 1 September 2026.

[`bower verify`](/commands/verify.md) asserts that the check command fails, and
captures its stderr for the failure report. It matches nothing.

# Why

Snapshots remain a plausible opt-in — nothing in the verifier's shape prevents
adding them later — but **no book has yet needed the stronger claim.** The
decision is explicitly reversible, and was made on the grounds of demand rather
than principle.

# The tension it leaves open

The spec's own argument for verification is that "the day a new rustc changes
the diagnostic, the build tells you before a reader does". Failure-only
verification catches a step that *stops failing*; it does not catch a step that
fails for a **different reason** than the chapter's prose describes.

That gap is acknowledged, and the reader-side answer is a different lever
entirely: pinning the toolchain per edition, so a `compile_fail` step keeps
failing *for the stated reason* years later. See
[reader environments](/roadmap/reader-environments.md).

# Amended — 11 September 2026, by EPIC-11

The opt-in arrived. The spec's §12 Q3 records the decision as "amended by
EPIC-11": a book may now put an `output="check"` or `output="verify"` block
after a step, holding the normalized compiler output, and `bower verify`
fails when the live output drifts from it (`--record` rewrites drifted
fences). See [captured output](/model/captured-output.md). EPIC-11 shipped in
PR #5 (`d8f24a4`).

The default is unchanged: an `expect=compile_fail` step **without** an output
block still asserts only that the check fails. The amendment closes the
"fails for a different reason" gap for the steps whose prose depends on the
exact diagnostic, and nowhere else. `output="run"` later extended the same
mechanism to what a program prints — see
[run outputs](/decisions/run-output-rules.md).

# Citations

[1] [`bower-spec.md` §12 Q3, §16.1](/references/bower-spec.md), `docs/EPIC-02_Verification.md`
[2] `docs/EPIC-11_Diagnostics.md` § Corrigendum
