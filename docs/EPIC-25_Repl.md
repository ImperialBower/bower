# EPIC-25: Command REPL Control (REPL)

## Summary

- **Builds:** a REPL control. The reader types a line into a prompt in the
  HTML book, the chapter's own Rust code answers it in the browser, and the
  reply joins a transcript.
- **Why:** bower's controls showed finished code and fixed outputs. A reader
  could not give the code their own input.
- **Shape:** one pure seam, `Session::eval(&mut self, line: &str) -> String`,
  driven by a terminal shell and a `wasm-bindgen` export. A `repl` directive
  binds a transcript fence to a step, and `bower verify` replays it.
- **Proves it:** `hello-playbook` ch08 answers a name typed into the page, and
  `bower verify` fails on a changed reply.
- **Status:** Shipped 1 November 2026, merged as PR #23 (`d134f24`). Work item
  18, the scripted browser check, landed 25 November 2026 as `make hello-e2e`.

---

## Actions

*Checked 25 November 2026 at `1bef5a7`.*

1. ~~**Work item 18, the scripted browser check.**~~ Done 25 November 2026:
   `make hello-e2e`, run by `slow.yml` (corrigendum 11).
2. **Debt: replies are judged with `[...]` elision**, which this EPIC rules
   out ([`TECHNICAL_DEBT.md`](TECHNICAL_DEBT.md) § Deep review, 11 November
   2026).
3. **Set the bundle-size budget.** Risk 2 asked for the sample's size and a
   budget before a second book adopted the control. *Rust for Failures* ch01a
   has used it since 3 November 2026, and neither figure is recorded here.

---

## Context

### What a reader can do with code today

- **Look at it.** Every tree block renders with a header and line-anchored
  links (EPIC-03, `bower/src/render.rs:202`).
- **See a recorded result.** Output blocks show what the step printed, and
  `bower verify` judges them (`bower/src/verify.rs:121`, EPIC-11).
- **Play a table.** The one control that takes input is the `bowery` table
  (EPIC-21, spec § 17.1, `bower-spec.md:926`). It is a poker engine from
  another repo, not the chapter's code.
- **Play cells** (spec § 15.1, `bower-spec.md:763`) are parsed and bound to
  steps (`bower-core/src/directive.rs:327`, `bower-core/src/block.rs:61`).
  Nothing renders them live: they wait on `--target ipynb`, which is not
  built (BACKLOG § Next up).

No control lets the reader drive the code the chapter just wrote.

### The pieces that already exist

- **A step binding with no tree.** A play cell attaches to the nearest
  preceding step and refuses tree keys (`PlayCellUnbound`,
  `PlayCellUnknownStep`, `PlayCellConflictingKeys`,
  `bower-core/src/lib.rs:189-196`). A REPL needs the same binding.
- **A render-layer replacement.** EPIC-21 swaps a fence for an element per
  target through `Renders` (`bower/src/render.rs:400`), keyed by chapter and
  fence line, built in `mdbook_bower.rs:92-101`. The kernel never learns the
  word.
- **A tree to run commands in.** `verify::run_tree`
  (`bower/src/verify.rs:361`) materializes a step and runs the book's
  `check`/`verify` commands with the pinned toolchain.
- **wasm in the sample book.** `make figures` already uses `wasm-pack`
  (`Makefile:92`), and spike M6 (`docs/spikes/figures/m6-wasm-js/`) put Rust
  in the page through `wasm-bindgen`.
- **The wrapper is book content.** Spec § 15.2 (`bower-spec.md:788`): bower
  generates no binding code. The same holds here. The `Session`, its shells,
  and its `#[wasm_bindgen]` lines are blocks in the book.
- **Prior art.** `docs/ANALYSIS-Interactive_Code_Prior_Art_and_Techniques.md:38,51`
  names this rung: wasm-bindgen exports with a small console, "readers mutate
  calls, not code".

### This is not a Rust REPL

No compiler runs anywhere, in the browser or on a server. The example crate
defines its own small command language and ships as wasm with the book. That
rules out evcxr, the playground, rubri and rubrc
(`docs/ANALYSIS-…:32-33`).

### What this EPIC does not do

- **Compile reader-typed Rust.** See above.
- **History, tab completion, multi-line input** in the page control.
- **Share a `Session`** across controls or across page loads.
- **A shared command parser.** Bower ships no tokenizer or dispatcher. Each
  example owns its grammar, per § 15.2.
- **Rust for Failures.** The feature is proven on `hello-playbook` only. A
  chapter of that book can adopt the control later, as book work.
- **Move free functions.** `block.rs`, `render.rs` and `verify.rs` hold free
  functions today. New code goes in `impl` blocks; existing ones stay.

---

## Status

| Component | Status |
|---|---|
| `Session` / `eval` convention, documented in the spec | **Complete** (spec § 17.2) |
| `repl` directive key, bound to a step like an output block | **Complete** (`ReplCell`, `bower-core/src/plan.rs`) |
| Transcript fence parsed into `(input, reply)` pairs | **Complete** (`ReplCell::exchanges`) |
| `bower verify` replays each transcript through the native shell | **Complete** (`Fed::judge`, `bower/src/verify.rs`) |
| `repl_build` key: wasm built from the bound step's tree at publish | **Complete** (`Repl::build`, `bower/src/repl.rs`) |
| HTML render: live prompt + transcript, one `Session` per control | **Complete** (`ReplAt`, `bower/src/render.rs`; `bower/src/repl.js`) |
| epub / PDF render: the checked transcript as text | **Complete** |
| `hello-playbook` chapter 8: a name-only greeter, native and in the page | **Complete** (`books/hello-playbook/src/ch08-talk-to-it.md`) |
| Scripted browser check in `slow.yml` | **Complete** (`make hello-e2e`, `books/hello-playbook/e2e/`; corrigendum 11) |

---

## Goals

- Give the reader a **prompt** in the page that the **chapter's own code**
  answers.
- Keep that code behind **one seam**, `eval`, so the terminal and the page
  cannot drift apart.
- Make the transcript an **expectation**: what the page shows before the
  reader types is checked by `bower verify`, like any output block.
- Keep **paper honest**: the epub and the PDF print the checked transcript.
- Change **nothing** for a book without `repl`: same lock, trees, SHAs and
  pages.

## Scope

1. **The seam.** An example crate exports `Session` with `Session::new()`
   (or `Default`) and `eval(&mut self, line: &str) -> String`. `eval` does
   no I/O: no `std::io`, no browser types, no async. Bad input returns a
   reply and never panics.
2. **The native shell** is a `bin` target that reads stdin line by line,
   prints one reply per line, and exits on EOF or `quit`. It uses the same
   `Session`; no parsing lives in the shell.
3. **The wasm shell** is the same crate behind a `wasm` feature:
   `#[wasm_bindgen]` on `Session`, `new` and `eval`, built for
   `wasm32-unknown-unknown`.
4. **The directive.** `<!-- bower repo="r" repl="name" -->` above a
   ```` ```repl ```` fence. `name` is the crate's `bin` target. The block
   binds to the nearest preceding step of `r`, or to `step="id"`. Tree keys
   are refused, as for play cells.
5. **The transcript.** The fence holds lines `> input` followed by the reply
   lines, up to the next `> ` line. An empty fence is legal: the page opens
   on a bare prompt and paper prints a note saying so. `prompt="hand>"`
   replaces `>` as the input marker and as the control's prompt, so the
   page can show the native shell's own prompt.
6. **Verification.** `bower verify` materializes the bound step, runs
   `cargo run -q --bin <name>` with every input on stdin, and compares each
   reply with the transcript. A mismatch is a broken step, reported at the
   fence's line.
7. **The build.** `[repos.r] repl_build` in `bower.toml` is the command that
   builds the bound tree to wasm, with `{out}` for the output directory.
   Bower runs it at `publish --target html` and in the preprocessor. Its
   output is a generated asset; it never touches `src/`.
8. **One module per tree.** Controls bound to steps with the same tree hash
   share one wasm module. Each control creates its own `Session`.
9. **Fallbacks.** HTML with script off, `print.html`, `file://` where wasm
   cannot load, the epub and the PDF all show the transcript as a code block.

---

## Domain map

| Domain concept | Code construct | Status |
|---|---|---|
| The example's state | `Session` (book content) | ❌ |
| One reader line in, one reply out | `Session::eval` (book content) | ❌ |
| A step the reader can talk to | `repl` directive, bound like `PlayCell` (`bower-core/src/lib.rs:52`) | 🟡 binding exists for play cells |
| What the page shows before typing | `Transcript` (`bower`) | ❌ |
| The transcript is true | `verify` replay through the native shell | ❌ |
| The page swaps a fence for a control | `Renders` (`bower/src/render.rs:400`) | ✅ for `bowery`; ❌ for `repl` |

---

## Design

### The seam, as book content

The chapter writes this, as ordinary tree blocks. Bower never generates it.

```rust
// src/session.rs
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
#[derive(Default)]
pub struct Session {
    greeted: usize,
}

#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
impl Session {
    #[cfg_attr(feature = "wasm", wasm_bindgen(constructor))]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// One line in, one reply out. No I/O.
    pub fn eval(&mut self, line: &str) -> String {
        // parse the line, update state, format a reply
    }
}
```

```rust
// src/bin/repl.rs
use hello_playbook::Session;

fn main() -> std::io::Result<()> {
    let mut s = Session::new();
    for line in std::io::stdin().lines() {
        let line = line?;
        if line.trim() == "quit" {
            break;
        }
        println!("{}", s.eval(&line));
    }
    Ok(())
}
```

**Why `String`, not `Result<String, String>`.** Both shells print whatever
comes back, and the transcript compares text. A `Result` would let the page
style errors, but it doubles the shells for a cosmetic gain. Revisit if a
chapter needs it; the seam can grow a second method without breaking the
first.

**Why the example owns its grammar.** A shared bower parser would be
generated machinery in the reader's repo, which § 15.2 rules out. A
`split_whitespace` and a `match` is a few lines, and it is the chapter's
lesson.

### The directive

`bower-core/src/directive.rs`: one field beside `notebook`
(`bower-core/src/directive.rs:207`):

```rust
/// `repl="bin"` — a command prompt bound to a step (EPIC-25). Not repo
/// content: the fence is a transcript the reader continues.
pub repl: Option<String>,
```

`bower-core/src/block.rs`: `Block` gains `repl: Option<String>` beside
`play` (`bower-core/src/block.rs:61`). The plan binds a REPL block the way it
binds a play cell, with the same three refusals, and records it:

```rust
pub struct ReplCell {
    pub loc: Location,
    pub repo: String,
    pub step: StepId,
    pub bin: String,
    pub transcript: Vec<String>,
}
```

`BookPlan` gains `repls: Vec<ReplCell>`. The lock does not change: a REPL
writes no tree.

**Why a directive, not a bare fence like `bowery`.** A `bowery` fence names
everything it needs in its own YAML. A REPL needs a step, and steps are the
kernel's. Reusing the play-cell binding gives "nearest preceding step" and
its errors for free; a bare fence would rebuild them in the render layer.

### The transcript

`bower/src/repl.rs` (new, feature `repl`, default on):

```rust
/// A REPL fence's lines as exchanges.
pub struct Transcript {
    pub exchanges: Vec<Exchange>,
}

pub struct Exchange {
    pub input: String,
    pub reply: Vec<String>,
    /// The fence line of the `> ` line, for error reports.
    pub line: usize,
}

impl Transcript {
    pub fn parse(lines: &[String]) -> Result<Self, TranscriptError> { … }
}
```

A reply line before the first `> ` is `TranscriptError::ReplyBeforeInput`.

### Verification

`bower/src/repl.rs`:

```rust
pub struct ReplCheck;

impl ReplCheck {
    /// Run the bound tree's `bin` with every input on stdin; compare.
    pub fn run(cell: &ReplCell, tree_dir: &Path, opts: &RunOpts) -> ReplVerdict { … }
}
```

It reuses `run_tree`'s toolchain pinning and scrubbing
(`bower/src/verify.rs:164,361`). Replies are compared line for line after
trailing-whitespace trim, with no elision: a REPL reply is short, and a
wildcard would hide the drift this check exists to catch. A mismatch prints
the input, the expected and the actual reply, at `chapter:line`.

### The build

`bower/src/config.rs` gains `repl_build: Option<String>` on a repo. The
sample book's value:

```toml
repl_build = "wasm-pack build --target web --no-typescript --out-dir {out} -- --features wasm"
```

`bower/src/repl.rs`:

```rust
pub struct ReplModules;

impl ReplModules {
    /// Build one module per distinct tree among the book's REPL cells.
    /// Output: `repl/<tree-hash>/` under the render's generated assets.
    pub fn build(plan: &BookPlan, config: &BookConfig, work: &Path) -> Result<Vec<RenderAsset>, ReplError> { … }
}
```

A book with REPL cells and no `repl_build` fails, naming the repo. A build
whose output has no `Session` export fails, naming the module.

### The page

The fence becomes:

```html
<div class="bower-repl" data-module="repl/<hash>/hello_playbook.js">
  <pre class="bower-repl-log">… the checked transcript …</pre>
  <form><label>&gt; <input autocomplete="off" spellcheck="false"></label></form>
</div>
```

A small `repl.js`, injected once per chapter that has a REPL, imports the
module, creates `new Session()` per `.bower-repl`, replays the transcript's
inputs into it so its state matches the page, then appends each Enter's
input and reply to the log and scrolls it. If the import fails, the input is
removed and the transcript stays. The script is plain ES, no dependencies,
keyboard-only, and the input is full width on a phone.

### Paper

epub and PDF print the transcript as a ```` ```text ```` block, and one line
pointing at the live page at `[book] site`, as EPIC-21 does for a table.

---

## Work Items

> Ticked 17 November 2026 from the corrigendum's Phase status summary; the
> boxes were left open when PR #23 (`d134f24`) merged. Item 18 was
> ticked 25 November 2026 (corrigendum 11). Six items were built differently from their wording:
> 0c was dropped, with no `repl` feature (corrigendum 4); 3 has its own
> `Repl*` errors and binds as an output block (2); 6 is `Fed::judge` (7);
> 9 does not fail on a missing `repl_build` (5); 10 builds one module per
> step (6); 17's SHA claim excludes `step-025` (8).


### Phase 0 — Prerequisites

- [x] **0a.** `make` is green at `23d872b`, so any red is this EPIC's.
- [x] **0b.** `rustup target add wasm32-unknown-unknown` and `wasm-pack` in
  CI's setup, checked with an empty `RUSTUP_HOME` (fresh-rustup trap).
- [x] **0c.** `repl` feature in `bower/Cargo.toml` beside `tables`
  (`bower/Cargo.toml:27-35`), default on. `make minimal` builds without it.

### Phase 1 — Kernel: the directive and its binding

- [x] **1.** `Directive::repl` and its parser arm
  (`bower-core/src/directive.rs:207,327`). Test `parse__repl_key_is_read`.
- [x] **2.** `Block::repl`; tree keys refused as for play cells
  (`bower-core/src/block.rs:597,644`).
- [x] **3.** `ReplCell` and `BookPlan::repls`, bound by the play-cell
  binder. Refusals reuse `PlayCellUnbound`, `PlayCellUnknownStep`,
  `PlayCellConflictingKeys`, or gain `Repl*` twins if the messages must
  differ.
- [x] **4.** `cargo test -p bower-core && make purity`.

### Phase 2 — Transcript and verification

- [x] **5.** `Transcript::parse`. Tests in Test Plan.
- [x] **6.** `ReplCheck::run` on `run_tree`'s machinery
  (`bower/src/verify.rs:361`); verdicts counted into `VerifyReport`
  (`bower/src/verify.rs:211`).
- [x] **7.** Testkit fixture: a two-step repo whose `Session` changes a
  reply between steps; one transcript passes at step 1 and fails at step 2.
- [x] **8.** `make`.

### Phase 3 — Build and render

- [x] **9.** `repl_build` in `bower/src/config.rs`; missing key with REPL
  cells is an error.
- [x] **10.** `ReplModules::build`, one module per tree hash; assets
  hashed into `site_fingerprint` (`bower/src/publish.rs:1105`).
- [x] **11.** HTML: `Renders` entries for REPL fences
  (`bower/src/render.rs:400`), wired in `mdbook_bower.rs:92-101`; `repl.js`
  injected once per chapter.
- [x] **12.** epub/PDF: the transcript as text plus the site line.
- [x] **13.** `make`.

### Phase 4 — The sample book

- [x] **14.** `books/hello-playbook/src/ch08-talk-to-it.md`, listed after
  ch07 in `SUMMARY.md` (Part III). Steps: `session` (`src/session.rs`,
  `greet <name>`, `count`, `help`, unknown-command reply, unit tests over
  `eval`), `repl-bin` (`src/bin/repl.rs`), `repl-wasm` (`wasm` feature,
  `crate-type = ["rlib", "cdylib"]`, `wasm-bindgen` dependency).
- [x] **15.** `deny.toml` in the template admits `wasm-bindgen`'s tree, so
  ch05's supply-chain gate stays green on the new steps.
- [x] **16.** Two REPL fences: one bound to `repl-bin` with a transcript the
  native shell proves, one bound to `repl-wasm` that the page runs live.
- [x] **17.** `make plan`: the lock gains ch08's steps; every earlier entry
  is unchanged. `make slow` and `make ship-hello` dry run: the 35 existing
  refs keep their SHAs.
- [x] **18.** A Playwright check (beside `make bowery-e2e`'s pattern): type
  `greet Ada`, see `Hello, Ada!`; two controls on the page keep separate
  counts. Built against the chapter as written (corrigendum 11).

### Phase 5 — Docs

- [x] **19.** Spec: § 17.2 "The REPL control", beside § 17.1
  (`bower-spec.md:926`); § 3.2 key table gains `repl`.
- [x] **20.** BACKLOG: move to § In flight, then § Recently completed.

---

## Test Plan

Kernel (`bower-core`):

- `parse__repl_key_is_read`: `repl="repl"` lands in `Directive::repl`.
- `plan__repl_binds_to_nearest_preceding_step`.
- `plan__repl_with_explicit_step_binds_there`.
- `plan__repl_before_any_step_is_unbound`.
- `plan__repl_with_file_key_is_refused`.
- `plan__repl_does_not_change_the_lock`: a book with and without a REPL
  fence plans to the same lock text.

`bower`:

- `transcript__pairs_inputs_with_replies`.
- `transcript__multi_line_reply_is_kept_together`.
- `transcript__reply_before_input_is_refused`.
- `transcript__empty_fence_is_legal`.
- `repl_check__matching_replies_pass` (testkit fixture, step 1).
- `repl_check__changed_reply_fails_at_the_input_line` (step 2).
- `repl_modules__same_tree_builds_once`.
- `repl_modules__missing_repl_build_is_an_error`.
- `render__repl_fence_becomes_a_control_in_html`.
- `render__repl_fence_is_text_in_epub`.
- `render__book_without_repl_is_byte_identical`.

Sample book (book content, run by `make slow`):

- `session::eval` unit tests: `greet Ada`, `count`, empty line, unknown
  command, a 10 KB line. None panic.
- wasm smoke: `wasm-pack test --node` calls `eval("greet Ada")`.
- Playwright: Phase 4, item 18.

## Key Files

| File | Role |
|---|---|
| `bower-core/src/directive.rs` | the `repl` key |
| `bower-core/src/block.rs` | `Block::repl`, tree keys refused |
| `bower-core/src/plan.rs` | `ReplCell`, `BookPlan::repls`, binding |
| `bower/src/repl.rs` | `Transcript`, `ReplCheck`, `ReplModules`, renders |
| `bower/src/config.rs` | `repl_build` |
| `bower/src/verify.rs` | REPL verdicts in the report |
| `bower/src/mdbook_bower.rs` | wiring the renders |
| `bower-spec.md` | § 3.2, § 17.2 |
| `books/hello-playbook/src/ch08-talk-to-it.md` | the proof |

## Reuse (do NOT recreate)

- Play-cell binding and its three errors: `PlayCell`
  (`bower-core/src/plan.rs:88`), the binder (`bower-core/src/plan.rs:403`),
  the errors (`bower-core/src/lib.rs:189-196`), and the tree-key refusal
  (`bower-core/src/block.rs:597,644`).
- `Renders` (`bower/src/render.rs:400`) and the `tables` wiring in
  `bower/src/mdbook_bower.rs:92-101`: the replacement path for a fence.
- `verify::run_tree` and `scrub_for` (`bower/src/verify.rs:164,361`):
  toolchain pinning, scrubbing, timeouts.
- `site_fingerprint` (`bower/src/publish.rs:1105`): stale-site detection
  for the built modules.
- `docs/spikes/figures/m6-wasm-js/`: the `wasm-bindgen` + ES-module loading
  pattern, already measured.

## Compatibility

- **Preserves:** every book without `repl`. Same lock, trees, SHAs, pages.
  `hello-playbook`'s first seven chapters replay unchanged; ch08 adds steps
  after them.
- **Adds:** one directive key, `Block::repl`, `ReplCell`,
  `BookPlan::repls`, a `repl` feature, a `repl_build` config key, and a
  generated asset directory.
- **Breaks:** struct literals of `Block` and `BookPlan` in tests gain the new
  fields. Both are `bower-core` public types: a minor-version change, noted
  in the CHANGELOG.
- **Free functions:** new code is in `impl` blocks (`Transcript`,
  `ReplCheck`, `ReplModules`). Existing free functions in the touched files
  stay.

## Dependencies

- **Blocks:** nothing.
- **Built on:** EPIC-03 (preprocessor), EPIC-11 (output verdicts in
  `verify`), EPIC-21 (fence replacement per target), spec § 15.1 play-cell
  binding.
- **Related:** idea A2 (`docs/bower-ideas.md:121`): this is the web track's
  first control without a WIT world. EPIC-15 (scrubber, another in-page
  widget). `--target ipynb`: a REPL cell could render there as a Python
  shell over a PyO3 `Session` later.

## Risks and open questions

1. **Readers expect a Rust REPL.** The prompt is `>` and the chapter names
   the vocabulary before the control. `help` is part of the sample grammar.
2. **Bundle size.** One module per tree hash. Record the sample's size in
   the corrigendum and set a budget before a second book adopts the control.
3. **wasm-bindgen in the reader's repo.** It joins the dependency tree the
   book's supply-chain chapter audits. That is honest, and it costs a
   `deny.toml` edit (Phase 4, item 15).
4. **Build time.** `repl_build` runs a release wasm build per distinct tree.
   If `make slow` grows past its budget, cache by tree hash in the work dir.
5. **Replay on load.** Re-running the transcript into a fresh `Session`
   keeps the page and the state in step, but a slow `eval` delays the
   prompt. Acceptable for a command language; noted for a future evaluator.

## Future extensions

- History and tab completion, behind a second seam:
  `complete(&self, partial: &str) -> Vec<String>`.
- Multi-line input for examples with block syntax.
- Styled errors, if a chapter needs them, via a second method beside `eval`.
- A REPL cell in `--target ipynb`.
- A richer evaluator behind the same seam.

## Verification

```bash
make                     # fmt, build, test, lint, docs, purity
make minimal             # bower with no default features, so without repl
make plan && git diff books/hello-playbook/bower.lock   # only ch08 entries added
make slow                # mdBook build, verify sweep incl. transcript replay
make book                # eyeball ch08: two prompts, separate state
make ship-hello          # dry run: the 35 existing refs keep their SHAs
```

Exit criteria:

1. A reader types into a REPL control in the published `hello-playbook`
   ch08 and gets replies from the chapter's own `Session`.
2. The same `Session` runs unchanged in the native shell and in wasm.
3. `bower verify` fails a step whose `eval` no longer gives the
   transcript's reply, at the fence's line.
4. The epub and the PDF print the checked transcript.
5. Every earlier `hello-playbook` SHA is unchanged; `make` is green;
   `bower-core` still has zero dependencies.

---

*Folded from "Epic: Command REPL control for Bower" (1 November 2026). Changes
from that draft: the sample is `hello-playbook`, not the Rust for Failures
prelude; the transcript became a checked expectation and the paper fallback;
`String` was chosen over `Result`; the grammar stays per example; a
`repl_build` command replaces the draft's "existing wasm-pack pipeline",
which bower does not have.*

---

## Implementation corrigendum

Built 1 November 2026 on `78d7d17`. `make ayce` (826 tests) and `make slow`
are green; the replayed sample repo passes its own `make`.

### 1. The directive names a command, not a binary

The design had `repl="bin"`. Built: `repl="cargo run -q --example repl"`,
the same shape as `run=` on an `output="run"` block, so a book can drive any
program. The kernel normalizes whitespace as it does for `run=`.

### 2. Binding follows output blocks, and errors are the REPL's own

Built on the output-block rule rather than the play cell's: five new
variants, `ReplUnbound`, `ReplUnknownStep`, `ReplConflictingKeys`,
`ReplNeverRuns` and `ReplReplyBeforeInput` (`bower-core/src/lib.rs`), each
with a testkit fixture (`ReplFixtures::broken`). `ReplNeverRuns` uses
`Capture::Run.runs_under`, so a transcript may bind to a `test_fail` step,
as a run output may.

### 3. The lock records transcripts

The design said the lock would not change. It does, for books that use the
key: `repl "<command>" at=<loc>` and the transcript line by line, as output
blocks are recorded, so a reworded reply shows up in review.

### 4. No `repl` feature

The design gated the render behind a `repl` feature. It needs no new
dependency (only `std::process` and string building), so it is always on, and
`make minimal` is unaffected.

### 5. `repl_build` absent means transcript only

The design had a missing `repl_build` fail the build. Built: the control
renders without a module and degrades to its transcript, the same fallback as
`file://` and plain `mdbook build`. A book that wants a live prompt sets the
key; a book that only wants checked transcripts does not need wasm-pack.

### 6. Modules per step, not per tree hash

Modules land at `repl/<repo>/<seq>/`, one per step with a REPL block, with
the build's JS entry copied to `session.js`. The seq, not the step id, keeps a
book from naming a path. Deduplication by tree hash was not needed for one
sample.

### 7. `verify` judges a transcript as a run output

`Program::run` gained an optional stdin; `Fed::judge` feeds the inputs and
judges the replies with `judge_output`, so drift, timeout and "could not
start" are reported as they are for outputs. `OutputVerdict::repl` keeps
`--record` off transcripts and words the report for them.

### 8. The SHA claim was wrong about the merge step

The design said the 35 existing refs keep their SHAs. Steps 001–024, both
branches and every chapter-end tag but ch07's keep them. `step-025` (and
`ch07-…-end`, the same commit) moves because `STEPS.md` and `PULLS.md` are
written into the last commit only, and 025 is no longer last. Any step
appended to a book does this. `determinism.rs`'s blast-radius test now counts
ch08's steps among the merge's descendants.

### 9. Supply chain: the gate now sees optional dependencies

`cargo deny` in the sample checked only the default build, so it never saw
`wasm-bindgen`. Chapter 8 adds `[graph] all-features = true` to `deny.toml`,
and with it `Unicode-3.0` (`unicode-ident`, through `syn`). Without the
licence the gate fails; with it the scan is clean.

### 10. Browser check by hand

The page was driven with Playwright on 1 November 2026: the transcript
replays, `Grace` answers `Hello, Grace!`, focus stays in the input, no console
errors. Not yet a scripted `make` target; hello-playbook has no node harness
the way Rust for Failures' `make bowery-e2e` does.

### 11. The browser check, scripted (25 November 2026)

`make hello-e2e` renders the sample book (`make book`) and runs Playwright
from `books/hello-playbook/e2e/`, a harness of its own: `package.json`
pinning `@playwright/test` 1.64.1, `playwright.config.ts`, and a copy of
*Rust for Failures*' `serve.mjs`, so neither the check nor `make serve-hello`
reaches into that book any more. `slow.yml` runs it after `make slow`, in
place of the bare `make book`.

Item 18's wording predates the chapter. ch08's `Session` has no `greet` or
`count` command and keeps no state, so there are no counts to keep apart.
What the check asserts instead (`e2e/tests/repl.spec.ts`):

- **ch08**: the transcript replays without changing the log; `Grace` is
  answered `Hello, Grace!` and a blank line `Hello, world!`; the input clears
  and keeps focus; no console errors; every request goes to one origin.
- **ch08 from `file://`**: the transcript stays and no prompt is added.
- **ch09, two controls on one page, two modules**: a long name panics the
  first, which prints the panic's message and closes its prompt; the second
  still answers the same name with its refusal, then `Hello, Grace!`. This is
  what "separate counts" was for: each control holds its own `Session`.

`prompt="…"` (`64c697b`) is not driven: no chapter of the sample sets it.

### Phase status summary

| Phase | Status | Notes |
|---|---|---|
| 0 (prerequisites) | Shipped | no feature flag (item 4); the wasm target comes from the sample's `rust-toolchain.toml` |
| 1 (kernel) | Shipped | items 1–3 |
| 2 (transcript, verify) | Shipped | item 7 |
| 3 (build, render) | Shipped | items 5, 6 |
| 4 (sample book) | Shipped | items 8–11; Playwright added 25 November 2026 |
| 5 (docs) | Shipped | spec § 3.2 row, § 17.2 |

### Compatibility, as built

New public fields: `Directive::repl`, `Block::repl`, `PlannedStep::repls`,
`RepoConfig::repl_build`, `OutputVerdict::repl`, `MdBookRenderer::extra`.
Struct literals of those types must add them. New public items:
`ReplCell`, `Exchange`, five `BowerError` variants, `bower::repl::Repl`. No
public function moved.

### Pre-existing debt

`render.rs`, `verify.rs`, `plan.rs` and `block.rs` still hold free
functions. New code is in `impl` blocks (`ReplCell`, `Program`, `Fed`,
`ReplAt`, `Repl`); `verify::run` stays a free function that now delegates to
`Program::run`.
