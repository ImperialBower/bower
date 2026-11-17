# The REPL control in plain words

> A front door to this folder for anyone who has not read bower's code or
> its design documents.
>
> - The five DECON epics and the vectors are the precise version.
> - This page tells the same story without the precision, then defines the
>   words the epics lean on.
> - Go to [`MANIFEST.md`](MANIFEST.md) once this page makes sense.

## What bower is

- Bower turns a technical book into a working code repository.
- The book is a set of Markdown chapters.
- Some code blocks carry an HTML comment, a **directive**, that tells bower
  where the block's text goes: this block is the file `examples/pkio.rs`;
  that one appends to `Cargo.toml`; this one copies a file from the book's
  `code/` folder.
- Bower collects those blocks in reading order into numbered **steps**.
  Each step is a complete snapshot of the repository.
- Each step carries a **claim** the author made about it: the code
  compiles, or its tests fail on purpose, or it does not compile.
- `bower verify` rebuilds every step and checks every claim.
- The same chapters are published as an HTML site, an epub and a PDF.
- The book cannot drift from the code, because the code is the book.

## What the REPL control adds

- Most blocks in a book show code, or show what a command printed. Neither
  lets the reader give the code their own input. The REPL control does.
- The author writes a short conversation with the program the chapter has
  built, in a fenced block: lines the author typed, each starting with a
  prompt, and the lines the program answered.
- Bower does three things with that conversation:
  1. **Checks it.** Builds the step's repository, runs the program, types
     the same lines into it, and compares what comes back with what the
     book says comes back. A difference fails the book, at that block.
  2. **Prints it.** On paper (epub, PDF) the conversation appears as a text
     listing, the same lines.
  3. **Brings it to life.** In the HTML page, the conversation appears with
     a prompt under it. The reader types a line; the chapter's own program
     answers in the browser. It is the same program, compiled to
     WebAssembly from the same step, and it is first fed the printed
     conversation, so it starts in the state the page shows.
- "REPL" is the generic name for a read-evaluate-print loop. It does not
  mean a Rust REPL here: no compiler runs in the page. The reader is talking
  to whatever command language the chapter's program understands.

## One block, start to finish

[rust4failures ch01a](../../../books/rust4failures/src/1stPerspective/ch01a-scratch.md)
builds a tiny program, `pkio`, that reads a line and answers
`Your cards: <line>`. At the end of the chapter the author writes:

````markdown
<!-- bower repo="rust4failures" repl="cargo run -q --example pkio" prompt="hand>" -->

```text
```
````

That is a transcript block with an empty transcript. What happens to it,
moment by moment, with the epic that covers each:

**The author's side ([DECON-01](DECON-01_Session_Seam.md))**

- Earlier in the chapter, the author wrote a `Session` type with one
  method, `eval`: it takes a line and returns a reply, and does nothing
  else. No reading, no printing.
- They also wrote `pkio`, a loop that reads stdin and calls `eval`.
- And a few lines of configuration so the same `Session` compiles to
  WebAssembly.
- Bower wrote none of this. It relies on the shape, and DECON-01 says what
  the shape has to be.

**Planning ([DECON-02](DECON-02_Transcript_Block.md))**

- Bower reads the directive:
  - `repl="…"`: this block is a transcript, and this is the command that
    runs the program.
  - `prompt="hand>"`: input lines in the transcript start with `hand>`.
  - No `step=`: the block attaches to the nearest step of `rust4failures`
    above it. That is step 005, `command_line_pkio`, where `pkio` was added.
- Bower checks that the step claims to compile (it does), and that the
  transcript does not begin with a reply (it is empty, so it cannot).
- It records the block in the book's plan file,
  [`bower.lock`](../../../books/rust4failures/bower.lock):

```
005 command_line_pkio expect=pass anchor=src/1stPerspective/ch01a-scratch.md:124 files=examples/pkio.rs
    repl "cargo run -q --example pkio" at=src/1stPerspective/ch01a-scratch.md:172
```

- The `:172` is stale. The block has since moved to line 187, and
  re-planning the book (`make failures-plan`) refreshes it.
- Nothing is added to the repository. A transcript is about the code; it is
  not part of the code.

**Verifying ([DECON-03](DECON-03_Transcript_Verification.md))**

- `bower verify` rebuilds step 005 in a scratch directory and runs
  `cargo check` and `cargo test`, as for every step.
- For a transcript with exchanges it would also run
  `cargo run -q --example pkio`, type the inputs in, and compare the output
  with the replies.
- This transcript has no exchanges: nothing to type, nothing to compare. It
  is skipped.

**Publishing HTML ([DECON-04](DECON-04_Module_Build.md))**

- The book's [`bower.toml`](../../../books/rust4failures/bower.toml) names a
  build command for `rust4failures`:

```toml
repl_build = "wasm-pack build --target web --no-typescript --no-pack --out-dir {out} -- --features wasm"
```

- Bower writes step 005's files to a fresh directory and runs that command
  there.
- It copies what the command wrote into the published site under
  `repl/rust4failures/005/`, with the main JavaScript file copied a second
  time under the fixed name `session.js`.
- It looks inside that file for a `class Session` and refuses the publish
  if there is none.
- It ships its own small script as `repl/repl.js`.

**Rendering ([DECON-05](DECON-05_Page_Control.md))**

- In the HTML, the fenced block is replaced by a caption naming the
  commands a reader would type, `` $> `git checkout step-005-command_line_pkio` ``
  and `` $> `cargo run -q --example pkio` ``, and then:

```html
<div class="bower-repl" data-module="../repl/rust4failures/005/session.js" data-prompt="hand&gt;">
<pre class="bower-repl-log"></pre>
</div>
<script type="module" src="../repl/repl.js"></script>
```

- On paper the block becomes an empty text listing under the same caption.

**In the browser ([DECON-05](DECON-05_Page_Control.md))**

- `repl.js` finds that `<div>`, loads the module, and creates a `Session`.
- It replays any input lines in the log into it (none here), then adds a
  prompt labelled `hand>`.
- The reader types `AS KD` and presses Enter. The page appends
  `hand> AS KD` and, from the WebAssembly `Session`, `Your cards: AS KD`.
- If the module cannot load (scripts off, the page opened from disk, a
  plain `mdbook build` with no bower), the reader sees the transcript and
  no prompt. That is what paper shows.

## A transcript with lines in it

[hello-playbook ch08](../../../books/hello-playbook/src/ch08-talk-to-it.md)
shows the non-empty case. Its program greets people:

````markdown
<!-- bower repo="hello-playbook" repl="cargo run -q --example repl" -->

```text
> Ada
Hello, Ada!
>
Hello, world!
```
````

- No `prompt=`, so the prompt is `>`.
- Two lines start with `>`, so there are two **inputs**: `Ada`, and the
  empty line. The other two lines are **replies**.
- Each input and the replies under it form an **exchange**.
- At verify, bower runs `cargo run -q --example repl`, types `Ada`, Enter,
  Enter, closes the input, and expects the program to print `Hello, Ada!`
  then `Hello, world!` and nothing else.
- In the browser, the page first feeds `Ada` and the empty line to a fresh
  `Session`, throws those replies away, and then shows the prompt. The
  greeter is now in the state the page shows, and the reader continues from
  there.
- The input rule is exact and has one trap:
  - A line is an input only if it is the prompt alone, or the prompt, one
    space, and text.
  - `>Ada` is a reply line. So is `>` when the prompt is `hand>`.
  - This matters because programs do print `>` sometimes.

## The words

| Word | What it means here |
|---|---|
| **bower** | The tool. It plans a book, verifies it, and publishes it. |
| **book** | A folder of Markdown chapters plus a `bower.toml`. Bower builds one or more code repositories from it. |
| **repo** | One code repository a book builds. A directive names it with `repo="…"`. |
| **step** | One numbered snapshot of a repo, built from the blocks up to that point. Each has an id (`command_line_pkio`) and a sequence number (`005`). |
| **tree** | The files of a repo at one step. |
| **claim** (`expect`) | What the author says is true at a step: `pass` (compiles, tests pass), `test_fail` (compiles, tests fail on purpose), `compile_fail`, or `none`. |
| **directive** | An HTML comment, `<!-- bower … -->`, that tells bower what the next fenced block is. |
| **fence** | A fenced code block: the lines between ```` ``` ```` markers. |
| **transcript block** | A directive with `repl="<command>"` followed by a fence. |
| **transcript** | The lines inside that fence: the conversation. |
| **command** | The program that runs the step's session, as the directive names it (`cargo run -q --example pkio`). |
| **prompt** | The marker at the start of an input line. `>` by default; `prompt="hand>"` changes it. The page shows the same marker. |
| **input line, reply line** | An input line is exactly the prompt, or the prompt, one space, and text. Every other transcript line is a reply line. |
| **exchange** | One input and the reply lines that follow it, up to the next input. |
| **fed input, expected output** | What verify types into the program (the inputs, one per line) and what the program must print (every reply line, in order). |
| **bind, bound step** | A transcript block belongs to one step: the one `step="…"` names, or else the nearest earlier step of its repo. That is its bound step. |
| **refusal** | An error bower reports at a block's line. It stops the plan. |
| **plan, lock** | What bower works out from the book: steps, their files, their claims, their outputs and transcripts. Its text form is `bower.lock`, written to be reviewed in a diff. |
| **session** | The book's `Session` type: created fresh, then `eval(line) → reply`, with no reading or printing. |
| **the seam** | The session's `eval`, seen as the one place every driver goes through. |
| **driver** | Anything that feeds lines to a session: the terminal program, the verifier through it, or the page. |
| **native driver** | The terminal program the book ships (`pkio`, `repl`): reads stdin, prints replies. |
| **verify, verdict** | `bower verify` checks every claim and every transcript. Each transcript gets a verdict: matches, drifted, not recorded, could not run, timed out, or unjudged. |
| **drift** | A reply that is not what the program printed. Reported at the block, by reply-line number. |
| **normalize** | Cleaning program output before comparing: CRLF to LF, colour codes removed, trailing spaces trimmed, outer blank lines dropped, machine paths scrubbed. |
| **elision** | The line `[...]` in a transcript: "zero or more lines go here". |
| **scratch directory** | A temporary directory where bower rebuilds a step to run commands in it. |
| **`repl_build`** | The per-repo command in `bower.toml` that compiles a step's tree to a browser module. `{out}` is where it must write. |
| **module** | The browser build of a step: WebAssembly plus JavaScript glue, published under `repl/<repo>/<seq>/`, with the entry file also named `session.js`. |
| **entry** | The JavaScript file the page imports: the first `.js` in the build output by name, not counting `*_bg.js`. |
| **control** | What a transcript block becomes in the HTML page: the log and the prompt. |
| **log** | The `<pre>` inside a control holding the transcript, and later the reader's lines and the replies. |
| **client** | `repl.js`, bower's own script, published once per site and loaded once per chapter. It turns each `<div class="bower-repl">` into a live control. |
| **replay** | On page load, feeding the transcript's input lines to a fresh session so it is in the state the page shows. |
| **echo** | The line the page appends when the reader submits: the prompt, a space, and what they typed. |
| **fallback** | A control with no live session: the transcript, and no prompt. |
| **caption** | The lines above a control: `` $> `git checkout <tag>` `` (when the repo has a remote), then `` $> `<command>` ``. |
| **golden vector** | A JSON file under `vectors/` recording what the original bower produced for a given input. Made by running the code, never by hand. |
| **normative, informative** | A normative rule or vector must be matched by a rebuild. An informative one records what the original did, defects included, and a rebuild may differ. |
| **spec decision, SD-NN** | A recorded choice between two readings, with the reason. Most arise where the code and its design document disagree; the pack follows the code and says so. |
| **DECON** | The prefix of these epics, from "deconstruct": the pack was made by taking the original apart. |
| **EPIC-25** | The original design document for this control, [`docs/EPIC-25_Repl.md`](../../EPIC-25_Repl.md). The DECON epics describe what was built; EPIC-25 describes what was intended, and its corrigenda record the differences. |

## How to read a DECON epic

Every epic has the same sections, in the same order.

- **How it works** (the opening quote): which commit the code excerpts come
  from, and where the vectors come from.
- **In plain words**: the short version of the whole epic.
- **Context**: what this slice is, and what it leaves to other epics.
- **Status**: a table of parts. Every row says *Planned* because the table
  tracks a rebuild, not the original.
- **Goals**: what the slice is for.
- **Scope**: the numbered rules. This is the part a rebuild must match.
- **Domain map**: each word of the slice, its required behavior, and the
  vector that proves it.
- **Design**: a sketch of the flow, and the reasons behind the rules (the
  *Why* paragraphs).
- **How bower does it**: a walkthrough of the original code, with excerpts,
  in the order a block moves through it.
- **Perspectives**: who may do what. Author, book operator, reader,
  verifier.
- **Work Items**: the order to build it in, phase by phase. Each item names
  the vector cases it should pass.
- **Test Plan**: Given/When/Then examples, each naming its vector case.
- **Not specified**: what a rebuild may choose freely.
- **Spec decisions**: places where the code and its design document
  disagree, or where the pack had to decide what counts. Each says which
  option was taken and why, and which vectors are therefore informative.
- **Verification**: what done means: the vector files a rebuild must
  reproduce.
- **Dependencies**: which epics come before and after this one.
- **Code references**: links into the original source at line anchors,
  pinned to one commit.

## Where to go next

- [`MANIFEST.md`](MANIFEST.md): the index. Reading order, what each epic
  covers, what is out of scope, and every spec decision in one table.
- [`vectors/README.md`](vectors/README.md): how the vector files are laid
  out and how to use them.
- [`APPENDIX_Engineering_Constraints.md`](APPENDIX_Engineering_Constraints.md):
  how the original was built and tested, and what it assumes about its
  platform.
- [`docs/EPIC-25_Repl.md`](../../EPIC-25_Repl.md): the original design.
- [`bower-spec.md` § 17.2](../../../bower-spec.md#L988-L1028): the contract
  in one page, as bower's own spec states it.
