# DECON-02: The Transcript Block

> **How it works.** This epic explains one slice of bower's REPL control,
> working from the code. The excerpts are quoted from commit [`b96cad9`](https://github.com/ImperialBower/bower/commit/b96cad90dccf662e9e5db0f3582e7b6fc571742a), with
> `// …` marking cuts. Links point to the files in this repo, with line
> anchors. The golden vectors under `vectors/` are what that code produces.

## In plain words

- This epic is about reading the block the author wrote, before anything
  runs.
- A **transcript block** is an HTML comment carrying `repl="<command>"`,
  followed by a fenced code block holding the conversation.
- Bower works out four things from it:
  1. which lines are inputs and which are the program's replies;
  2. which **step** of the repository the conversation belongs to;
  3. whether the block is acceptable at all;
  4. what to write into the reviewable plan file, so a reviewer sees the
     conversation in a diff.
- **Inputs are marked by the prompt.**
  - By default a line is an input if it is `>` on its own or starts with
    `> `.
  - `prompt="hand>"` changes the marker.
  - Every other line is a reply.
  - Each input, with the replies under it, is an **exchange**.
- From the exchanges bower derives two lists:
  - what to type into the program: the inputs, one per line;
  - what the program must print: every reply line, in order.
- **The block attaches to a step** the same way a recorded-output block
  does:
  - `step="id"` if given;
  - otherwise the nearest step of the same repository above it in the book.
- That step's program must be runnable: the step claims `pass` or
  `test_fail`. A conversation with code that does not compile cannot be
  checked.
- A block that fails any check is refused at its own line, so the author
  sees the error where they wrote it.
- A transcript never adds a file to the repository.

## Context

The tool turns a book into a sequence of **steps**. A step is a numbered
state of a generated code repository, built from the code blocks in the
chapters. A transcript block is a directive comment followed by a fenced
block, and it names the command that runs a step's session. The fence holds a
conversation with that command: lines the reader typed, and the replies.

This epic covers how such a block is read, which step it attaches to, which
blocks are refused, how its lines split into exchanges, and how the
reviewable plan records it. Running the command is [DECON-03](DECON-03_Transcript_Verification.md). Rendering it is
[DECON-05](DECON-05_Page_Control.md).

This epic does **not** cover the general directive grammar (attribute
quoting, the other keys), how steps are formed, or the rest of the plan
format. It assumes a rebuild already has those. It specifies only what the
`repl` and `prompt` keys add.

## Status

| Component | Status |
|---|---|
| `repl` and `prompt` keys read from a directive | Planned |
| Input marking by prompt | Planned |
| Exchanges, fed input, expected output | Planned |
| Binding to a step, and the refusals | Planned |
| Record in the reviewable plan | Planned |

## Goals

- Let an author **bind a conversation to a step** with one directive, the
  same way an output block is bound.
- Make the transcript an **expectation**: a precise split into what was fed
  and what must come back.
- **Refuse early**, at the block's line, anything that could never be checked.
- Leave the generated repositories **untouched**: a transcript is never
  repository content.

## Scope

1. **The directive.** `repl="<command>"` marks a transcript block. It may
   also carry `repo`, `step`, and `prompt`, and nothing else that names a
   tree, a line range, a cell, an output, a run command, an exercise, a claim
   (`expect`), or an include.
2. **The command** must not be blank. Runs of whitespace inside it collapse
   to single spaces.
3. **The prompt** marks input lines. The default is `>`. `prompt="…"` must
   not be blank, and trailing whitespace is dropped (`"hand> "` means
   `hand>`). A `prompt` key on a directive without `repl` is refused.
4. **A fence must follow** the directive. Blank lines may come between them.
5. **Input marking.** A transcript line is an input when it is exactly the
   prompt (the input is empty), or the prompt, one space, and then the input
   text. The input text is everything after that one space, including any
   further leading spaces. Every other line is a reply line, and that includes
   the default `>` under a custom prompt, a line where the prompt is not the
   very first character, and a prompt followed directly by text.
6. **Exchanges.** Each input starts an exchange. The reply lines up to the
   next input belong to it, in order. A reply may be empty, or may span
   several lines. Blank lines and the elision line `[...]` are ordinary reply
   lines at this stage ([DECON-03](DECON-03_Transcript_Verification.md) gives `[...]` its meaning).
7. **The first line.** A non-empty transcript must start with an input. An
   empty fence is legal: no exchanges.
8. **Fed input and expected output.** The fed input is each exchange's input
   followed by a newline, in order. The expected output is every reply line of
   every exchange, in order.
9. **Binding.** With `step="id"`, the block binds to that step of its repo.
   An unknown id is refused. Without `step`, the block binds to the nearest
   step of the **same repo** that comes before it in book order. A step of
   another repo between them does not count. With no such step, the block is
   refused.
10. **The program must run at that step.** The bound step's claim must be
    one under which its code compiles and runs: `pass` or `test_fail`. A
    step that claims `compile_fail` or `none` is refused.
11. **Several blocks** may bind to one step. They keep document order.
12. **No tree effect.** A transcript block adds no file and changes no
    commit, so the generated repository's history is the same with or
    without it.
13. **Reviewable record.** The plan's text form records each bound
    transcript under its step: the command, the block's location, and every
    fence line as written. A reworded reply therefore shows up in review. A
    book without transcripts gets no added lines.

## Domain map

| Concept | Required behavior | Vectors |
|---|---|---|
| Prompt | Default `>`; custom via `prompt`; trailing space dropped | [`vectors/transcript-block/input-marking.json`](vectors/transcript-block/input-marking.json) |
| Input line | Exactly the prompt, or the prompt plus one space plus text | [`vectors/transcript-block/input-marking.json`](vectors/transcript-block/input-marking.json) (`cases[].line` → `input`, `null` for a reply line) |
| Exchange | Input plus following reply lines | [`vectors/transcript-block/exchanges.json`](vectors/transcript-block/exchanges.json) (`exchanges`) |
| Fed input | Inputs, each with a newline | [`vectors/transcript-block/exchanges.json`](vectors/transcript-block/exchanges.json) (`stdin`) |
| Expected output | Every reply line, flattened | [`vectors/transcript-block/exchanges.json`](vectors/transcript-block/exchanges.json) (`expected_output`) |
| Binding | Explicit step, or nearest preceding step of the same repo | [`vectors/transcript-block/binding.json`](vectors/transcript-block/binding.json) (`result.bound`) |
| Refusals | Located at the directive's line | [`vectors/transcript-block/binding.json`](vectors/transcript-block/binding.json) (`result.refused`) |
| Plan record | Command, location, fence lines | [`vectors/transcript-block/lock.json`](vectors/transcript-block/lock.json) |

Notes on the vector fields:

- [`binding.json`](vectors/transcript-block/binding.json) cases carry the whole chapter text and the repo list. A
  `bound` entry gives the repo, step id, step sequence number, the
  directive's `chapter:line`, and the normalized command.
- [`exchanges.json`](vectors/transcript-block/exchanges.json) cases carry the fence body (`fence`), the directive's
  `repl` and `prompt` attributes (`directive`), and the derived fields.

## Design

Reading a transcript block, in order:

```
directive keys ──► key check ──► bind to step ──► claim check ──► first-line check ──► record
   (repl, prompt,     (refuse       (explicit or      (pass /          (input or
    step, repo)        conflicts)    nearest same-     test_fail)       empty)
                                     repo step)
```

Input marking, as pseudocode:

```
input_of(line, prompt):
    if line == prompt:                 return ""
    if line starts with prompt + " ":  return line after that prefix
    return none            # a reply line
```

**Why the binding follows output blocks.** A transcript is a recorded output
with input added to it. It needs a step whose program runs, and the book
already has a rule for that (nearest preceding step, or an explicit one). A
second rule would let the two kinds of block disagree about where they belong.

**Why `test_fail` is allowed.** A step that claims `test_fail` compiles, and
its tests fail on purpose. Its program still runs, so a conversation with it
can still be checked.

**Why a custom prompt changes which lines are input.** The page shows the
native program's own prompt (`hand>`), and the transcript reads like the
terminal session it records. A `>` line under `hand>` is a reply, because a
program may well print `>`.

**Why the plan records fence lines and not exchanges.** Reviewers read the
plan's text diff. The fence as written is what a reviewer would compare with
the chapter.

## How bower does it

All of this slice lives in `bower-core`, the pure planning crate. It has no
I/O and no dependencies. A transcript moves through four places.

**1. The directive parser reads the keys**
([`bower-core/src/directive.rs`](../../../bower-core/src/directive.rs#L433-L442)).
A blank `repl` or `prompt` is a typo, not a value. The prompt loses its
trailing whitespace here, so `prompt="hand> "` and `prompt="hand>"` mean the
same thing:

```rust
// A name or a command: blank is a typo, not a value.
"part" | "repl" | "prompt" if value.trim().is_empty() => {
    errors.push(BowerError::BadValue { loc: loc.clone(), key, value });
}
"part" => d.part = Some(value),
"repl" => d.repl = Some(value),
"prompt" => d.prompt = Some(value.trim_end().to_string()),
```

The command's whitespace is collapsed later, on the way into the `Block`
([`block.rs`](../../../bower-core/src/block.rs#L771-L774)). This is the same
normalization `run=` gets.

**2. Block validation refuses mixed keys**
([`bower-core/src/block.rs`](../../../bower-core/src/block.rs#L660-L684)). A
transcript names its repo, its step and its command, and nothing else:

```rust
// A prompt marks a transcript's inputs; without one it marks nothing.
if directive.prompt.is_some() && !transcript {
    errors.push(BowerError::MissingKey { loc: loc.clone(), key: "repl".to_string() });
}

if transcript {
    // A transcript of the bound step's program. Like an output block it
    // names its step and nothing else.
    if tree_keys
        || play
        || output.is_some()
        || directive.run.is_some()
        || directive.exercise.is_some()
        || directive.expect.is_some()
        || included
        || Self::carries_line_keys(&directive)
    {
        errors.push(BowerError::ReplConflictingKeys { loc: loc.clone() });
    }
    if content.is_none() {
        errors.push(BowerError::DirectiveWithoutBlock { loc: loc.clone() });
    }
}
```

When `prompt` appears without `repl`, the block is not a transcript, so it
also fails the tree-block checks. That is where the extra missing-`file`
refusal in [`binding.json`](vectors/transcript-block/binding.json) (`prompt-without-repl`) comes from.

**3. The planner splits transcripts off and binds them**
([`plan.rs`](../../../bower-core/src/plan.rs#L379-L380), then
[`plan.rs`](../../../bower-core/src/plan.rs#L430)):

```rust
let (repl_blocks, rest): (Vec<_>, Vec<_>) =
    rest.into_iter().partition(|b| b.repl.is_some());
// …
ReplCell::bind_all(&repl_blocks, name, &index, &mut planned, &mut errors);
```

Splitting them off before steps are formed is what gives rule 12 (no tree
effect): a transcript never reaches the code that builds trees. Binding uses
the same `StepIndex::locate` that output blocks use
([`plan.rs`](../../../bower-core/src/plan.rs#L340-L355)). An explicit id is
looked up directly. Otherwise the planner takes the last step of this repo
whose position in the book comes before the block:

```rust
fn locate(&self, explicit: Option<&str>, seq_in_book: usize) -> Result<usize, Unbindable> {
    match explicit {
        Some(id) => self.by_id.get(id).copied()
            .ok_or_else(|| Unbindable::UnknownStep(id.to_string())),
        None => self.by_doc_pos.iter()
            .take_while(|(pos, _)| *pos < seq_in_book)
            .last()
            .map(|&(_, idx)| idx)
            .ok_or(Unbindable::NoPrecedingStep),
    }
}
```

`bind_all` then checks the claim and the first line, and builds the cell
([`plan.rs`](../../../bower-core/src/plan.rs#L190-L239)):

```rust
let step = &mut planned[idx];
if !Capture::Run.runs_under(step.expect) {
    errors.push(BowerError::ReplNeverRuns { loc: b.loc.clone(), step: step.id.0.clone(), expect: step.expect });
    continue;
}
let cell = Self {
    loc: b.loc.clone(),
    command: command.clone(),
    info: b.content.info.clone(),
    lines: b.content.lines.clone(),
    prompt: b.prompt.clone().unwrap_or_else(|| Self::PROMPT.to_string()),
};
if cell.lines.first().is_some_and(|l| cell.input_of(l).is_none()) {
    errors.push(BowerError::ReplReplyBeforeInput { loc: b.loc.clone() });
    continue;
}
step.repls.push(cell);
```

`runs_under` is the rule a step's claim must satisfy before its program runs,
and transcripts share it with `output="run"` blocks
([`directive.rs`](../../../bower-core/src/directive.rs#L158-L163)):

```rust
Self::Verify | Self::Run => matches!(expect, Expect::Pass | Expect::TestFail),
```

**4. `ReplCell` answers the questions everything downstream asks**
([`plan.rs`](../../../bower-core/src/plan.rs#L134-L184)). The cell keeps the
fence lines exactly as written and derives everything else from them on
demand:

```rust
pub const PROMPT: &str = ">";

pub fn input_of<'l>(&self, line: &'l str) -> Option<&'l str> {
    let rest = line.strip_prefix(self.prompt.as_str())?;
    if rest.is_empty() { Some("") } else { rest.strip_prefix(' ') }
}

pub fn exchanges(&self) -> Vec<Exchange> {
    let mut out: Vec<Exchange> = Vec::new();
    for line in &self.lines {
        if let Some(input) = self.input_of(line) {
            out.push(Exchange { input: input.to_string(), reply: Vec::new() });
        } else if let Some(last) = out.last_mut() {
            last.reply.push(line.clone());
        }
    }
    out
}

pub fn stdin(&self) -> String { /* each input + '\n' */ }
pub fn expected(&self) -> Vec<String> {
    self.exchanges().into_iter().flat_map(|e| e.reply).collect()
}
```

`stdin` and `expected` are what [DECON-03](DECON-03_Transcript_Verification.md) feeds and compares. `lines` and
`prompt` are what [DECON-05](DECON-05_Page_Control.md) renders.

**The lock record** ([`plan.rs`](../../../bower-core/src/plan.rs#L782-L787))
writes the command and location, then every fence line. It never writes the
prompt, which is the [SD-04](#sd-04) gap:

```rust
for r in &s.repls {
    let _ = writeln!(out, "    repl {:?} at={}", r.command, r.loc);
    for line in &r.lines {
        let _ = writeln!(out, "    | {line}");
    }
}
```

For [ch01a](../../../books/rust4failures/src/1stPerspective/ch01a-scratch.md) this produces
[`books/rust4failures/bower.lock`](../../../books/rust4failures/bower.lock#L10-L11):
`repl "cargo run -q --example pkio" at=…ch01a-scratch.md:172`, with no `|`
lines because the fence is empty. The `:172` is stale: the chapter has been
edited since `make failures-plan` last ran, and the block is at line 187 at
this commit.

## Perspectives

| Perspective | May | Must not | Boundary invariant |
|---|---|---|---|
| Author | Choose the command, the prompt, the step, and every line of the transcript | Bind a transcript where its program cannot run; put a transcript in a repository's tree | Every accepted transcript is checkable at its step |
| Book operator | N/A for this slice | | |
| Reader | N/A for this slice (reads the rendered result, [DECON-05](DECON-05_Page_Control.md)) | | |
| Verifier | Read the record in the plan | Change it | Planning is a pure function of the book text |

## Work Items

### Phase 0: Keys and marking

- [ ] **0a.** Read `repl` and `prompt`: blank values refused, whitespace in
  the command collapsed, trailing space dropped from the prompt. Proven by
  [`binding.json`](vectors/transcript-block/binding.json) (`blank-repl`, `blank-prompt`) and [`exchanges.json`](vectors/transcript-block/exchanges.json)
  (`command-whitespace-normalized`, `custom-prompt-trailing-space`).
- [ ] **0b.** `input_of`: pass every case in [`input-marking.json`](vectors/transcript-block/input-marking.json).

### Phase 1: Exchanges

- [ ] **1a.** Split a fence into exchanges, fed input, and expected output.
  Pass [`exchanges.json`](vectors/transcript-block/exchanges.json).

### Phase 2: Binding and refusals

- [ ] **2a.** Binding by explicit step and by nearest same-repo step. Pass
  the `bound` cases in [`binding.json`](vectors/transcript-block/binding.json).
- [ ] **2b.** Every refusal, at the directive's line. Pass the `refused`
  cases (see [SD-03](#sd-03) on wording).
- [ ] **2c.** A transcript changes no tree.

### Phase 3: The record

- [ ] **3a.** Record each transcript in the plan's text form. Pass
  [`lock.json`](vectors/transcript-block/lock.json) (see [SD-04](#sd-04)).

## Test Plan

- **Given** the prompt `hand>`, **when** the line is `hand>AS`, **then** it
  is a reply line. **When** it is `hand>  AS`, **then** the input is ` AS`
  ([`input-marking.json`](vectors/transcript-block/input-marking.json)).
- **Given** a transcript of `> quietly`, `> Ada`, `Hello, Ada!`, **then** the
  first exchange has no reply and the fed input is `quietly\nAda\n`
  ([`exchanges.json`](vectors/transcript-block/exchanges.json), `input-without-reply`).
- **Given** two steps of repo `r`, **when** a block follows them with no
  `step`, **then** it binds to the second. **When** it names `step="one"`,
  **then** it binds to the first ([`binding.json`](vectors/transcript-block/binding.json)).
- **Given** a block whose nearest earlier step belongs to repo `q`, **then**
  it binds to the nearest earlier step of its own repo `r`
  (`nearest-step-of-its-own-repo`).
- **Given** a step that claims `compile_fail` or `none`, **then** the block
  is refused. **Given** `test_fail`, **then** it binds.
- **Given** `prompt="hand>"` and a first line `> a`, **then** the block is
  refused as a reply before the first input.
- **Given** a chapter with a transcript, **then** the record lists the
  command, the location, and each fence line. **Given** the same chapter
  without it, **then** the step's record is otherwise identical
  ([`lock.json`](vectors/transcript-block/lock.json)).

## Not specified (implementer's choice)

- The data structures for blocks, exchanges and steps.
- Whether exchanges are computed when planning or on demand.
- How refusals are collected (all at once or first only), provided each
  refused block is reported at its own line.
- The plan record's exact text, within [SD-04](#sd-04).

## Spec decisions

> <a id="sd-03"></a>**Spec decision SD-03:** Is the refusal text normative? **Options:** pin
> the messages / pin the refusal kind and location only. **Chosen:** kind
> and location only. [`binding.json`](vectors/transcript-block/binding.json)'s `refused` strings are **informative**.
> A rebuild must refuse exactly the cases that are refused, at the same
> `chapter:line`. The original has two quirks that show why the text is not
> pinned. The reply-before-input message always names `> `, even under a
> custom prompt (`default-marker-under-custom-prompt`). A `prompt` without
> `repl` also produces a missing-`file` refusal, because the block is then
> read as a tree block (`prompt-without-repl`).

> <a id="sd-04"></a>**Spec decision SD-04:** Is the plan record's exact text normative?
> **Options:** pin / relax to properties. **Chosen:** relax. These properties
> are normative: (a) changing any transcript line, the command, or the
> block's location changes the record; (b) a book without transcripts gets
> no added record lines; (c) the record never affects the generated
> repositories. [`lock.json`](vectors/transcript-block/lock.json) is **informative** about the format. The original
> does not record the prompt itself, only the lines, so changing the prompt
> alone without touching any line would not show. The original also writes a
> blank fence line as `    | `, with a trailing space.

## Verification

Any implementation must reproduce every file under `vectors/transcript-block/`,
within [SD-03](#sd-03) and [SD-04](#sd-04):

1. [`input-marking.json`](vectors/transcript-block/input-marking.json): every case's `input` matches exactly.
2. [`exchanges.json`](vectors/transcript-block/exchanges.json): `prompt`, `command`, `exchanges`, `stdin`, and
   `expected_output` match exactly.
3. [`binding.json`](vectors/transcript-block/binding.json): every `bound` case binds to the same repo, step, sequence
   number and location. Every `refused` case is refused, at the same
   location, with the same number of refusals.
4. [`lock.json`](vectors/transcript-block/lock.json): the properties in [SD-04](#sd-04) hold.

## Dependencies

**Builds on:** [DECON-01](DECON-01_Session_Seam.md) (what a transcript records). **Blocks:** [DECON-03](DECON-03_Transcript_Verification.md),
[DECON-04](DECON-04_Module_Build.md), [DECON-05](DECON-05_Page_Control.md).

## Code references

At [`b96cad9`](https://github.com/ImperialBower/bower/commit/b96cad90dccf662e9e5db0f3582e7b6fc571742a):

- `Directive::repl` and `Directive::prompt`: [`bower-core/src/directive.rs`](../../../bower-core/src/directive.rs#L331-L338).
  Parsing: [`directive.rs`](../../../bower-core/src/directive.rs#L433-L442).
- Block validation (prompt without `repl`, conflicting keys, fence required):
  [`bower-core/src/block.rs`](../../../bower-core/src/block.rs#L660-L684).
  Command normalization: [`block.rs`](../../../bower-core/src/block.rs#L771-L774).
- `ReplCell` and `Exchange`: [`bower-core/src/plan.rs`](../../../bower-core/src/plan.rs#L106-L132).
  `PROMPT`, `input_of`, `exchanges`, `stdin`, `expected`: [`plan.rs`](../../../bower-core/src/plan.rs#L134-L184).
- `bind_all`: [`plan.rs`](../../../bower-core/src/plan.rs#L186-L239). The partition and the call:
  [`plan.rs`](../../../bower-core/src/plan.rs#L379-L380), [`plan.rs`](../../../bower-core/src/plan.rs#L430).
  `StepIndex::locate`: [`plan.rs`](../../../bower-core/src/plan.rs#L340-L355).
- `Capture::runs_under`: [`bower-core/src/directive.rs`](../../../bower-core/src/directive.rs#L158-L163).
- The five `Repl*` error variants: [`bower-core/src/lib.rs`](../../../bower-core/src/lib.rs#L262-L278).
  Their messages: [`lib.rs`](../../../bower-core/src/lib.rs#L639-L657).
- Lock record: [`plan.rs`](../../../bower-core/src/plan.rs#L782-L787).
- Tests: [`plan.rs`](../../../bower-core/src/plan.rs#L1472-L1650), [`directive.rs`](../../../bower-core/src/directive.rs#L653-L684).
- Design history: [`docs/EPIC-25_Repl.md`](../../EPIC-25_Repl.md), corrigenda 1-3. The
  design had the directive name a binary and left the lock unchanged. As
  built, the directive names a command, and the lock records the transcript.
