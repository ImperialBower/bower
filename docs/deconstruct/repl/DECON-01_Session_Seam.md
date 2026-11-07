# DECON-01: The Session Seam

> **How it works.** This epic explains one slice of bower's REPL control,
> working from the code. The excerpts are quoted from commit [`5a9a04d`](https://github.com/ImperialBower/bower/commit/5a9a04d370905d2e34d1cd906d6da15b8ebe0f9d), with
> `// …` marking cuts. Links point to the files in this repo, with line
> anchors. The golden vectors under `vectors/` are what that code produces.

## In plain words

- The chapter's program has to be written one particular way for the rest
  of this pack to work.
- All of its "what do I say back?" logic sits in one place, a **session**:
  given one line of text, it returns one reply, and does nothing else. No
  reading, no printing, no clock.
- Everything that wants a conversation with the program wraps that session:
  - the terminal program, in a read-print loop;
  - the verifier, by feeding lines to the terminal program;
  - the web page, behind a prompt.
- All three go through the same `eval`, so they cannot answer the same line
  differently. That one shared point is the **seam**.
- Bower writes none of this. The author writes the session, the terminal
  loop, and the lines that export the session to the browser, as ordinary
  code blocks in the chapter. Bower relies on their shape.
- This epic spells out the shape: what a rebuilt bower may assume, and what
  a book must supply.
- Easy to miss:
  - When the terminal program's input is piped in rather than typed, it
    must print nothing but replies. No prompt, no banner. The verifier
    compares everything printed.
  - Bad input should get a reply (`that is not a card`), not a crash. A
    crash in the browser closes the prompt.

## Context

A book chapter can let the reader type at the code the chapter just built.
For that to work, the chapter's code must meet a contract: a **session** that
takes one line and returns one reply, with no input or output of its own.
Every driver of the session (a terminal loop, the verifier, the page) relies on
that contract, so they cannot answer the same line differently.

The session belongs to the book, not to the tool. The tool generates none of
it: not the session, not its drivers, not the attributes that export it to the
browser. This epic specifies the contract the tool assumes, so that a rebuilt
tool knows what it may rely on and a rebuilt sample book knows what to supply.

This epic does **not** cover:

- any particular command language. Each book owns its grammar.
- how the tool checks or embeds a transcript ([DECON-02](DECON-02_Transcript_Block.md) to [DECON-05](DECON-05_Page_Control.md)).
- compiling reader-typed source code. The control is not a language REPL, and
  no compiler runs in the page or on a server.

## Status

| Component | Status |
|---|---|
| Session contract: create, then evaluate one line at a time | Planned |
| Native driver contract: stdin lines in, one reply per line out | Planned |
| Browser module contract: an export named `Session` | Planned |
| Sample books' checked transcripts reproduce | Planned |

## Goals

- Put the chapter's interactive behavior behind **one seam**, so the terminal,
  the verifier and the page cannot drift apart.
- Keep the seam **pure**: no reading, no printing, no clock, no browser types.
- Make bad input a **reply**, never a crash, in the common case. When the
  session does crash, the page control handles it ([DECON-05](DECON-05_Page_Control.md)).

## Scope

1. **Create.** A new session takes no arguments and starts from a fixed
   initial state.
2. **Evaluate.** `eval(line) → reply` takes one line of text and returns one
   text reply. It may change the session's state. The reply may contain
   newlines, and each one starts another output line.
3. **No I/O.** Evaluation does not read input, print, touch files or the
   network, or wait. Everything it says, it returns.
4. **Determinism.** The same sequence of lines, given to a fresh session,
   gives the same sequence of replies. The page depends on this when it
   replays a checked transcript into a fresh session ([DECON-05](DECON-05_Page_Control.md)).
5. **Native driver.** A program the book ships reads its standard input one
   line at a time, evaluates each line, prints each reply on its own line, and
   exits at end of input. It must print nothing else on its output streams when
   its input is not a terminal: no prompt and no banner, because the verifier
   compares everything printed ([DECON-03](DECON-03_Transcript_Verification.md)). A prompt shown only to a person at a
   terminal is allowed.
6. **Browser module.** Built for the browser, the same session is reachable
   from a script module that has a default initializer and exports a
   constructor named exactly `Session` with an `eval` method. The build step
   refuses a module that does not export `Session` ([DECON-04](DECON-04_Module_Build.md)).
7. **One reply per input in practice.** Verification compares all replies
   against all output as one stream ([SD-05](DECON-03_Transcript_Verification.md#sd-05)). A driver that prints zero or two
   lines for an input still passes if the totals line up. The contract asks for
   one reply per input, and the transcript shows each reply under its input.

## Domain map

| Concept | Required behavior | Vectors |
|---|---|---|
| Session | Fresh state; `eval(line) → reply`; deterministic over a line sequence | [`vectors/session-seam/sample-transcripts.json`](vectors/session-seam/sample-transcripts.json) |
| Exchange | One input line and the reply lines that answer it | [`vectors/session-seam/sample-transcripts.json`](vectors/session-seam/sample-transcripts.json) (`exchanges`) |
| Native driver | Lines in on stdin; replies out; silent apart from replies when piped | [`vectors/session-seam/sample-transcripts.json`](vectors/session-seam/sample-transcripts.json) (`stdin`, `expected_output`) |
| Sample: greeter | `Ada` → `Hello, Ada!`; blank → `Hello, world!`; a name over 40 characters gets a refusal *reply* | [`vectors/session-seam/sample-transcripts.json`](vectors/session-seam/sample-transcripts.json) (hello-playbook) |
| Sample: hand echo | an empty transcript under the prompt `hand>` | [`vectors/session-seam/sample-transcripts.json`](vectors/session-seam/sample-transcripts.json) (rust4failures) |

[`sample-transcripts.json`](vectors/session-seam/sample-transcripts.json) fields: per book, each transcript's `repo`, `step`,
`at` (chapter:line), `command`, `prompt`, `exchanges` (`input`, `reply`
lines), `stdin` (the inputs, each followed by a newline), and
`expected_output` (every reply line, in order).

## Design

The seam is the only thing that knows the command language. All three
drivers wrap the same seam:

```
            ┌───────────── terminal loop (book code) ── stdin/stdout
session ────┼───────────── verifier: feeds a transcript's inputs (DECON-03)
 eval()     └───────────── page control: replay, then prompt (DECON-05)
```

**Why a text reply and not a success-or-error value.** Every driver prints
whatever comes back, and the transcript compares text. A structured result
would add a second path to every driver only to change how an error looks.

**Why the drivers stay thin.** If parsing lived in the terminal loop, the page
would need its own copy, and the copies would drift. With the parsing in the
seam, a transcript checked against the native driver also describes the page.

**The sample sessions.** The two sample books show the range. The
hello-playbook greeter keeps state and refuses long names with a reply. The
rust4failures hand echo is stateless and replies `Your cards: <line,
trimmed>`. Its transcript is empty, so its page opens on a bare `hand>`
prompt.

## How bower does it

Bower does not implement the seam. The book does, as ordinary chapter blocks,
and bower only relies on its shape. Here is the rust4failures session, which
[ch01a](../../../books/rust4failures/src/1stPerspective/ch01a-scratch.md) copies into the generated repo as `src/session.rs`
([`books/rust4failures/code/session.rs`](../../../books/rust4failures/code/session.rs#L7-L25)):

```rust
/// A conversation about the cards in your hand.
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
#[derive(Debug, Default)]
pub struct Session;

#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
impl Session {
    /// A new conversation.
    #[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen(constructor))]
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Answer one line. No reading, no printing.
    pub fn eval(&mut self, line: &str) -> String {
        format!("Your cards: {}", line.trim())
    }
}
```

The `cfg_attr` lines are how one type serves both drivers. Without the `wasm`
feature they compile to nothing, so the crate is plain Rust and the native
driver links it. With the feature, `wasm_bindgen` exports `Session`, its
constructor, and `eval` to JavaScript. That export is the `class Session`
that [DECON-04](DECON-04_Module_Build.md) checks for. The same chapter turns the feature on in
[`ch01a-scratch.md`](../../../books/rust4failures/src/1stPerspective/ch01a-scratch.md#L120-L128):

```toml
[lib]
crate-type = ["rlib", "cdylib"]

[features]
wasm = ["dep:wasm-bindgen"]

[dependencies.wasm-bindgen]
version = "0.2"
optional = true
```

The native driver is the `pkio` example, from the same chapter
([`ch01a-scratch.md`](../../../books/rust4failures/src/1stPerspective/ch01a-scratch.md#L159-L189)).
Its comments are shortened here:

```rust
fn main() -> io::Result<()> {
    let mut session = Session::new();
    // Only a person at a terminal needs a prompt. When the input is piped in,
    // a prompt is just noise in the output.
    let interactive = io::stdin().is_terminal();

    loop {
        if interactive {
            print!("hand> ");
            io::stdout().flush()?;
        }
        let mut input = String::new();
        // `read_line` returns how many bytes it read. Zero means the input is
        // over: Ctrl-D at a terminal.
        if io::stdin().read_line(&mut input)? == 0 {
            return Ok(());
        }
        println!("{}", session.eval(&input));
    }
}
```

Scope rule 5 is visible here. `is_terminal()` keeps `hand> ` out of the output
when `bower verify` pipes inputs in ([DECON-03](DECON-03_Transcript_Verification.md)), and end of input ends the loop.
The prompt the driver prints is the one the directive names
(`prompt="hand>"`, [DECON-02](DECON-02_Transcript_Block.md)), so the page looks like the terminal.

The hello-playbook greeter is the stateful example. Its transcripts are in
[`ch08-talk-to-it.md`](../../../books/hello-playbook/src/ch08-talk-to-it.md#L225-L232)
and [`ch09-when-it-breaks.md`](../../../books/hello-playbook/src/ch09-when-it-breaks.md#L175-L184).
Ch09 also shows how a crash looks in the page ([DECON-05](DECON-05_Page_Control.md)).

## Perspectives

| Perspective | May | Must not | Boundary invariant |
|---|---|---|---|
| Author | Define the command language, the session's state, and every reply | Hand drivers different logic | The seam is the single source of every reply |
| Reader | Send any line, including empty or very long ones | Change the code the session runs | A line the grammar rejects gets a reply; the session stays usable |
| Book operator | N/A for this slice | | |
| Verifier | N/A for this slice (see [DECON-03](DECON-03_Transcript_Verification.md)) | | |

## Work Items

### Phase 0: The contract as tests

- [ ] **0a.** A test session (a greeter is enough) with unit tests over
  `eval`: a name, a blank line, an unknown command, and a 10 KB line. None
  of them crash.
- [ ] **0b.** Determinism: two fresh sessions given the same line sequence
  return the same replies.

### Phase 1: The drivers

- [ ] **1a.** A native driver: stdin lines in, replies out, silent when
  piped. Feed it `stdin` from each case in [`sample-transcripts.json`](vectors/session-seam/sample-transcripts.json) and the
  output is `expected_output`.
- [ ] **1b.** A browser build of the same session that exports `Session`.

## Test Plan

- **Given** the hello-playbook greeter, **when** it is fed `Ada\n\n`,
  **then** it prints `Hello, Ada!` then `Hello, world!`
  ([`sample-transcripts.json`](vectors/session-seam/sample-transcripts.json), step `repl-wasm`).
- **Given** a fresh greeter, **when** it is fed `Ada`, the 49-character name,
  then `Grace`, **then** the second reply is a refusal sentence and the third
  is `Hello, Grace!`. A refusal leaves the session usable (`long-names-reply`).
- **Given** the rust4failures transcript, **then** it has zero exchanges and
  the prompt `hand>` (`command_line_pkio`).

## Not specified (implementer's choice)

- The language the session is written in, and how it reaches the browser.
  Any toolchain will do if it produces a module that exports `Session`.
- The session's internal state representation.
- Whether the native driver has a quit word, or any prompt at a terminal.
- Whether the native driver is a binary, an example, or a script. The book
  names the command ([DECON-02](DECON-02_Transcript_Block.md)).

## Spec decisions

> <a id="sd-02"></a>**Spec decision SD-02:** Does the seam return plain text, or a structured
> success-or-error value? **Options:** text / structured. **Chosen:** text,
> because every driver prints the reply and every check compares text. A
> second method can be added later without breaking the first.

## Verification

Any implementation must reproduce every file under `vectors/session-seam/`:

1. Planning both sample books yields exactly the transcripts in
   [`sample-transcripts.json`](vectors/session-seam/sample-transcripts.json). This also exercises [DECON-02](DECON-02_Transcript_Block.md).
2. Feeding each transcript's `stdin` to that book's native driver prints its
   `expected_output`, which is the [DECON-03](DECON-03_Transcript_Verification.md) check.
3. The session's unit tests cover a bad line and an oversized line without a
   crash.

## Dependencies

**Builds on:** none. **Blocks:** [DECON-03](DECON-03_Transcript_Verification.md), [DECON-04](DECON-04_Module_Build.md), [DECON-05](DECON-05_Page_Control.md).

## Code references

At [`5a9a04d`](https://github.com/ImperialBower/bower/commit/5a9a04d370905d2e34d1cd906d6da15b8ebe0f9d):

- The contract as bower states it: [`bower-spec.md` § 17.2](../../../bower-spec.md#L988-L1028),
  and [`docs/EPIC-25_Repl.md`](../../EPIC-25_Repl.md), Scope 1-3.
- Bower generates no binding code: [`bower/src/repl.rs`](../../../bower/src/repl.rs#L9-L11).
- The rust4failures session: [`books/rust4failures/code/session.rs`](../../../books/rust4failures/code/session.rs#L7-L25).
  It is copied into the repo by the `pkio_session` step of
  [`ch01a-scratch.md`](../../../books/rust4failures/src/1stPerspective/ch01a-scratch.md#L100-L108).
- The `wasm` feature and `cdylib` crate type: [`ch01a-scratch.md`](../../../books/rust4failures/src/1stPerspective/ch01a-scratch.md#L120-L128).
- The native driver, which prompts only at a terminal: [`ch01a-scratch.md`](../../../books/rust4failures/src/1stPerspective/ch01a-scratch.md#L146-L189).
- The greeter samples: [`ch08-talk-to-it.md`](../../../books/hello-playbook/src/ch08-talk-to-it.md#L225-L232),
  [`ch09-when-it-breaks.md`](../../../books/hello-playbook/src/ch09-when-it-breaks.md#L83-L88)
  and [`ch09-when-it-breaks.md`](../../../books/hello-playbook/src/ch09-when-it-breaks.md#L175-L184).
