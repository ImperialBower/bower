---
type: Decision
title: The REPL seam is `Session::eval`, and a missing module means a transcript
description: Decided 2026-11-01 (EPIC-25) — the book writes one pure seam returning String, the directive names a command, verify judges a transcript as a run output, and a book without repl_build still gets a checked transcript.
tags: [decision, repl, verification, embeds]
timestamp: '2026-11-07T00:00:00Z'
---

# The question

How does a reader give a chapter's code their own input — in the HTML book,
with no server — while the book still checks what the code answers?

# The decisions

Designed in EPIC-25 and settled in its implementation corrigendum, **built
1 November 2026** (PR #23):

1. **One pure seam, written by the book.** `Session::eval(&mut self, line:
   &str) -> String`: one line in, one reply out, no I/O. Two thin shells drive
   it — a native example over stdin/stdout and a `wasm-bindgen` export. Bower
   never generates it.
2. **`String`, not `Result<String, String>`.** Both shells print whatever
   comes back and the transcript compares text. A `Result` would let the page
   style errors, but doubles the shells for a cosmetic gain. The seam can grow
   a second method later without breaking the first.
3. **The example owns its grammar.** No shared bower parser: that would be
   generated machinery in the reader's repo, which spec §15.2 rules out.
4. **The directive names a command, not a binary.** Designed as
   `repl="bin"`; built as `repl="cargo run -q --example repl"`, the same shape
   as `run=` on a [run output](/decisions/run-output-rules.md).
5. **Binding follows output blocks**, with five errors of the REPL's own
   (`ReplUnbound`, `ReplUnknownStep`, `ReplConflictingKeys`, `ReplNeverRuns`,
   `ReplReplyBeforeInput`). A transcript may bind to a `test_fail` step, as a
   run output may.
6. **The lock records transcripts.** The design said the lock would not
   change; it does, so a reworded reply shows in review.
7. **No `repl` feature.** It needs no new dependency, so it is always on.
8. **`repl_build` absent means transcript only.** The design had a missing
   build command fail the build. Built: the control degrades to its checked
   transcript, the same fallback as `file://` and plain `mdbook build`. A book
   that only wants checked transcripts does not need wasm-pack.
9. **`verify` judges a transcript as a run output** — drift, timeout and
   "could not start" reported the same way; `--record` never writes a
   transcript.

# The alternatives rejected

- **A real Rust REPL** — evcxr, the playground, rubri, rubrc. No compiler runs
  anywhere; the reader drives the chapter's own small command language.
- **Shared sessions, history, tab completion, multi-line input** — out of
  scope.
- **A shared command parser in bower** — decision 3.

# What it left open

The browser check is by hand (Playwright, 1 November 2026); a scripted
`make` target is deferred because `hello-playbook` has no node harness. A
second book should set a size budget for the wasm module before adopting the
control.

# Citations

[1] `docs/EPIC-25_Repl.md` § Design ("The seam, as book content"), § Implementation corrigendum 1–10; PR #23 (`d134f24`)
[2] [`bower-spec.md` §17.2](/references/bower-spec.md); [the REPL control](/model/repl.md)
