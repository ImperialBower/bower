# Run outputs — what the program prints, verified

**Status:** implemented (plan: `docs/superpowers/plans/2026-10-12-run-output.md`)
**Date:** 2026-10-12
**Repo:** `ImperialBower/bower`
**Relates to:** `bower-spec.md` Draft 0.2 (§ 3.2 the directive, § 6
verification); EPIC-11 Diagnostics (`output="check"|"verify"`, `[...]`
elision, `--record`)

---

## 1. Purpose

A book can already quote what the **compiler** says (`output="check"`) and
what the **tests** say (`output="verify"`), and `bower verify` holds both
quotes to the truth. It cannot quote what the **program** says. A chapter that
writes `examples/card_gemini.rs` and wants to show

```text
$ cargo run -q --example card_gemini
Deck created with 52 cards.
Deck shuffled.
...
```

has to paste that output by hand, and nothing checks it.

A **run output** closes that gap: an output block whose command the author
names on the block itself. `verify` runs it in the step's tree and compares,
exactly as it does for `check` and `verify`. `--record` fills it.

The first user is *Rust for Failures* ch02, which embeds Cargo examples taken
from `pkcore/examples`. Per the EPIC rule, the feature is proved on
`books/hello-playbook`; the Rust for Failures chapter is book work that uses
it afterwards (§ 7).

## 2. Non-goals

- **Arguments or stdin from the book.** The command string is the whole
  invocation. A program that needs input takes it in the command
  (`cargo run -q --example deal -- 5`), or not at all.
- **Judging exit status.** A run output asserts what was printed, not how the
  process ended. A panicking example is a legitimate lesson.
- **Taming nondeterminism.** Output that changes between runs is elided with
  the existing whole-line `[...]` (EPIC-11 Decision 5). No partial-line
  wildcards, no "display only, never compared" mode.
- **Cargo knowledge in the kernel.** `bower-core` stores the command as an
  opaque string. Nothing parses `--example`.
- **Compile-checking examples.** That is configuration (§ 5), not code.

## 3. Authoring

One new value of the existing `output` key, and one new key that goes with it.
Directives stay single-line:

````markdown
<!-- bower repo="hello-playbook" output="run" run="cargo run -q --example hello" -->

```text
Hello, playbook!
```
````

- `output="run"` **requires** `run="<command>"`.
- `run=` is **only** valid on an `output="run"` block.
- The block binds to a step exactly as other output blocks do: the preceding
  step in book order, or the one named by `step=`.
- One step may carry several run outputs, one per distinct command — a step
  that adds two examples can show both.

Nondeterministic lines are elided with `[...]`:

```text
Deck created with 52 cards.
Deck shuffled.

Dealing a standard 5-card poker hand:
[...]

Remaining cards in deck: 47
```

`-q` is the author's choice, not Bower's. Both streams are interleaved, but
`normalize` (EPIC-11 rule 4) already drops cargo's `Compiling …` / `Finished …`
/ `Running …` status lines, so a recording without `-q` holds the same text.
`-q` keeps the caption honest: it is what the reader should type to see what
the fence shows.

## 4. Kernel (`bower-core`)

### 4.1 `Capture`

`Capture` gains a unit variant, `Run`. It stays `Copy`, and `Capture::all()`
returns all three, so testkit coverage picks it up without special cases.

- Wire form: `run` (`Display` / `FromStr`).
- `runs_under`: `Run` runs under `Pass | TestFail` — the same as `Verify`. A
  run block on a `compile_fail` or `none` step is the existing
  `OutputNeverRuns` error.

### 4.2 The command

The command is **not** inside the variant. It travels beside it, the way
`region=` travels beside `op="region"`:

- `Directive` gains `run: Option<String>`, parsed from `run=`.
- `CapturedOutput` gains `run: Option<String>` — `Some` exactly when
  `capture == Capture::Run`, enforced by `plan`.

### 4.3 Errors

Two new `BowerError` variants, each with a location, each a fixture:

| Variant | When |
|---|---|
| `RunCommandMissing { loc }` | `output="run"` without `run=`, or with `run=""` |
| `RunCommandMisplaced { loc }` | `run=` on any block that is not `output="run"` — a tree block, an exercise, `output="check"` |

`OutputDuplicate` is keyed on the pair `(capture, run)` instead of `capture`
alone: two `check` blocks on one step are still a duplicate; two run blocks
with different commands are not; two with the same command are.

`OutputDuplicate`'s message names the command when the capture is `Run`.

### 4.4 Plan dump

`plan`'s text dump prints `output run "<command>" at=<loc>` for run outputs,
so the plan stays a complete, diffable statement of what `verify` will run.

## 5. Examples get compile-checked — configuration, not code

`cargo check` with no flags checks the library and binaries, **not**
`examples/`. `cargo test` does build examples. So with today's defaults a
broken example passes `check`, fails `verify`, and a `compile_fail` claim on
it is reported as broken ("tests failed") — loud, but for the wrong reason.

A book that teaches examples sets, in `bower.toml`:

```toml
check = "cargo check --all-targets"
```

`--all-targets` also checks tests and benches, so a test that does not compile
becomes a check failure — the honest reading of `compile_fail` anyway.

`DEFAULT_CHECK` does **not** change: books without examples gain nothing and
would re-record every `output="check"` fence whose header line differs. The
docs (README "Building", the directive reference) say when to add the flag.

## 6. Verify and record (`bower` CLI)

### 6.1 Running

In `run_step` (`bower/src/verify.rs`), after `check` and — when it runs —
`verify`:

- For each of the step's outputs with `capture == Run`, in document order, run
  its command with `run()` in the step's tree: same environment
  (`step_env`), toolchain, target directory, timeout, and the same `run()`
  helper the repo commands use. That helper splits on whitespace and spawns
  the program directly — **no shell**: no quoting, pipes, redirects, or
  `$VAR` expansion, exactly as for `check` and `verify` today.
- Only when the step's claim was **upheld**. A broken claim leaves its run
  outputs `Unjudged`, as `judge_output` already does for check/verify.
- A run that times out gets a new `OutputResult::TimedOut`, which fails
  `verify` and is never recorded. (`Unjudged` does not fail `verify`, so it
  cannot stand in: a hung example would otherwise pass silently.) It does not
  change the step's verdict.
- Exit status is ignored (§ 2).
- A program that cannot be started at all (no such program, a script that is
  not executable) gets `OutputResult::CouldNotRun(reason)`, reported at the
  block with the command — not a verifier error, which would abort every
  other step and name no location. Fails `verify`; never recorded. *(Added
  after the final review.)*

The step's `Verdict` is unchanged by run outputs: it remains a statement about
`expect`. A run output's drift is reported as an `OutputResult`, as check and
verify drift already are, and fails `verify` the same way.

### 6.2 Recording

`bower verify --record` writes run fences exactly as it writes check fences:
normalized and scrubbed output, the author's info string kept, and only fences
that are empty or have drifted (`record::recordings`). A fence whose `[...]`
trim still matches is left alone.

For nondeterministic output that means a two-pass workflow: the first
`--record` writes one concrete run (say, five specific cards); the author then
replaces the varying lines with `[...]` by hand, and from then on the fence
matches and is never rewritten. A later `--record` after real drift rewrites
the whole fence with concrete lines again, and the trim is redone by hand —
the same rule check fences already live under.

### 6.3 Rendering

`output_caption` (`bower/src/render.rs`) shows the block's own command:
`$ cargo run -q --example card_gemini · step 012 of rust4failures`. Error-code
links still apply to whatever the output contains.

`mdbook-bower` strips the directive as it does every other; `run=` never
reaches the page except through the caption.

### 6.4 CLI listing

The `verify` report's per-output lines print the command for run outputs, so
`output=run` lines on one step can be told apart.

## 7. Proof and first use

### 7.1 hello-playbook (the EPIC's proof)

*Revised while planning (2026-10-12).* hello-playbook gains **no new step and
no tree change**: its tag list is hard-coded in the testkit
(`HELLO_PLAYBOOK_TAGS`) and published to `abstecker/hello-playbook`, so a new
step would renumber and rewrite every tag after it.

- Chapter 1's `hello-runs` step (`op="none"`, "cargo run prints the greeting")
  already shows `$ cargo run` / `Hello, world!` in a fence with **no
  directive** — exactly the unverified paste this feature exists to replace.
  That fence becomes `output="run" run="cargo run -q"`, and the prose that
  says "Bower ignores it" is rewritten.
- `books/hello-playbook/bower.toml` gains `toolchain = "1.95.0"` (the pin its
  own `toolchain` step writes later), so the newly recording step is pinned
  and `verify` does not print the unpinned-toolchain warning.
- `check` stays `cargo check`: the sample book has no `examples/`.
- The examples path itself — a broken example caught by
  `cargo check --all-targets`, then run with `cargo run -q --example` — is
  proved by an integration test that builds a throwaway book in a temp
  directory (`bower/tests/run_outputs.rs`), not by the sample book.
- `make slow`'s verify sweep and the real `mdbook build` cover the chapter.

### 7.2 Testkit

- Fixtures for `RunCommandMissing`, `RunCommandMisplaced`, a same-command
  `OutputDuplicate`, and a valid step with two run outputs of different
  commands.
- `Capture::all()` includes `Run`; the coverage report must show `run×pass`
  and `run×test_fail` covered and nothing uncovered.
- Generators: unchanged. They draw no output blocks of any capture today;
  adding run outputs alone would be scope the spec does not need.

### 7.3 Rust for Failures ch02 (book work, after the feature ships)

In `books/rust4failures/src/1stPerspective/ch02-cards.md`:

1. `card-gemini` — `examples/card_gemini.rs` as Gemini wrote it,
   `expect="compile_fail"`, followed by an `output="check"` fence quoting the
   `expected a pattern, found an expression` error (with `[...]`). Optionally
   an exercise: "Make it compile".
2. `card-gemini-fixed` — `op="replace"`, `Suit.Clubs` → `Suit::Clubs` and
   `Rank.Two` → `Rank::Two` throughout.
3. On the fixed step, `output="run" run="cargo run -q --example card_gemini"`,
   the five `Card n:` lines elided with `[...]`.

`books/rust4failures/bower.toml`: `check = "cargo check --all-targets"`.

## 8. Tests

Kernel (unit, `bower-core`):

- `parse__output_accepts_run`; `parse__run_key_is_parsed`.
- `runs_under`: `Run` under `Pass`, `TestFail`; not under `CompileFail`, `Skip`.
- `plan`: each error in § 4.3 with its line; two distinct run commands on one
  step both bind, in document order; `CapturedOutput.run` is `Some` iff `Run`.

CLI (`bower/tests/run_outputs.rs`, throwaway books; `sh` scripts for speed,
real cargo for the one examples case):

- A step with a run output whose recording matches → upheld, `Matches`.
- Same, recording edited → `Drifted` at the right line; `verify` fails.
- A recording with `[...]` over varying lines → `Matches`.
- A run whose program exits non-zero after printing → still `Matches`.
- A run output on a step whose claim is broken → `Unjudged`.
- A run that outlives the timeout → `TimedOut`; `verify` fails; `--record`
  writes nothing.
- A run command with quotes or a pipe is spawned literally (no shell) — the
  test pins the behaviour so it cannot change by accident.
- `--record` fills an empty run fence; a second `verify` passes.

Render (`bower/tests/preprocessor.rs`): the caption shows the block's command.

## 9. Decisions

1. **Command on the block, not in `bower.toml`.** The command sits next to the
   output it produced, the caption shows the reader what to type, and adding
   an example needs no config edit. Named commands in `bower.toml` and a
   cargo-aware `example=` shorthand were considered and rejected.
2. **Elide, don't seed.** The Rust for Failures example keeps Gemini's
   clock-seeded shuffle; its varying lines are `[...]`. The book shows the
   program as written, not a version altered to be testable.
3. **Unit variant plus a field**, not `Capture::Run(String)`: keeps `Capture`
   `Copy` and `Capture::all()` meaningful for coverage.
4. **Exit status is not a claim.** The step's `expect` already states whether
   the code builds and its tests pass; a run output only states what was
   printed.
5. **`DEFAULT_CHECK` stays `cargo check`.** `--all-targets` is opt-in per book.
6. **No shell.** A run command is spawned the way `check` and `verify` are:
   whitespace-split, no `sh -c`. One execution model for every command Bower
   runs; a book that needs a pipeline writes a script into its tree and runs
   that.
7. **A timeout fails `verify`.** New `OutputResult::TimedOut` rather than
   reusing `Unjudged`, which passes.
