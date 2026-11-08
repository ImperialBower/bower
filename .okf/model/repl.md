---
type: Domain Concept
title: REPL transcript — the control the reader continues
description: A repl="cmd" fence holding a transcript of a session with the bound step's own program, checked by bower verify and turned into a live prompt in the HTML book (EPIC-25).
tags: [model, verification, rendering, interactive]
timestamp: '2026-11-07T00:00:00Z'
---

# What it is

A `repl="…"` directive turns its fence into a **transcript** of a session with
the bound step's own program. From the sample book's ch08:

````markdown
<!-- bower repo="hello-playbook" repl="cargo run -q --example repl" -->
```text
> Ada
Hello, Ada!
>
Hello, world!
```
````

It binds like a [captured output](/model/captured-output.md): an explicit
`step=`, else the nearest preceding code block of the repo. It never touches a
tree and moves no SHA. The kernel's value is
`ReplCell { loc, command, info, lines, prompt }` on `PlannedStep.repls`.

# Inputs and replies

A line is an **input** if it is the prompt alone, or the prompt, a space, and
text. The lines after an input, up to the next one, are the **reply**.
`ReplCell` derives the rest: `exchanges()` pairs them, `stdin()` is every input
one per line, `expected()` is every reply line in order.

The prompt defaults to `>` (`ReplCell::PROMPT`). `prompt="hand>"` makes
`hand> AS KD` an input, and the page's control shows `hand>` — Rust for
Failures' `pkio` session in ch01a uses exactly that (`64c697b`).

# Checked like an output

`bower verify` runs the command in the step's tree with every input on stdin
and compares what it printed with every reply. Drift fails the book at the
block's line. **`--record` never writes a transcript**: the replies are
interleaved with inputs, and only the author can place them.

# The control in the page

In HTML the fence becomes
`<div class="bower-repl" data-module=… data-prompt=…>` above a
`<pre class="bower-repl-log">` transcript. `[repos.<name>] repl_build` in
[`bower.toml`](/config/bower-toml.md) is the command that builds the step's
tree to a wasm module (`{out}` is its output directory); `publish --target html`
runs it in each bound step's tree, refuses output that exports no `Session`,
and writes the module under `repl/<repo>/<seq>/` beside a shipped `repl.js`.
The page replays the transcript's inputs into a fresh `Session`, then adds a
live prompt. If the session panics, the page says so in the log
(`d871ce0`).

Without `repl_build`, without the module (`file://`, plain `mdbook build`), or
with script off, **the transcript is the control**. In the epub and PDF it is
text.

# Bower writes no binding code

The `Session` — `eval(&mut self, line: &str) -> String` — its
`#[wasm_bindgen]` lines, the native `bin` over stdin/stdout, and the build
command are all book content. Bower only binds, checks, and renders. See
[the REPL seam is `Session::eval`](/decisions/repl-seam-is-eval.md).

# Errors

| Error | Rule |
|---|---|
| `ReplUnbound` | No preceding step to attach to. |
| `ReplUnknownStep` | Names a step that does not exist. |
| `ReplConflictingKeys` | Carries a tree key, `notebook`, `output`, `run`, `exercise`, `expect`, `include`, or a line key. |
| `ReplNeverRuns` | The step does not compile: only `pass` and `test_fail` steps run a program. |
| `ReplReplyBeforeInput` | The transcript's first line is not an input. |

A `prompt=` on any other block is `MissingKey { key: "repl" }`.

# In the lock

```
    repl "cargo run -q --example repl" at=src/ch08-talk-to-it.md:225
    | > Ada
    | Hello, Ada!
```

# Citations

[1] `bower-core/src/plan.rs` (`ReplCell`, `Exchange`), `bower-core/src/block.rs`
[2] `bower/src/repl.rs`, `bower/src/repl.js`, `bower/src/verify.rs`, `bower/src/record.rs`
[3] [`bower-spec.md` §17.2](/references/bower-spec.md), `docs/EPIC-25_Repl.md`, commits `d134f24` (PR #23), `d871ce0`, `64c697b`
