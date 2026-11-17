# DECON-03: Transcript Verification

> **How it works.** This epic explains one slice of bower's REPL control,
> working from the code. The excerpts are quoted from commit [`b96cad9`](https://github.com/ImperialBower/bower/commit/b96cad90dccf662e9e5db0f3582e7b6fc571742a), with
> `// …` marking cuts and some calls reflowed onto fewer lines. Links point
> to the files in this repo, with line anchors. The golden vectors under
> `vectors/` are what that code produces.

## In plain words

- `bower verify` is the command that proves a book's claims. For every step
  it rebuilds the repository in a scratch directory and runs the repo's
  check and test commands.
- This epic adds one thing. For every transcript with at least one
  exchange, it also:
  1. runs the transcript's command in that same directory;
  2. types the inputs into it;
  3. compares what the program printed with the replies written in the
     book.
- The output and the replies must match line for line, after some
  cleaning: Windows line endings, color codes, trailing spaces and
  machine-specific paths are stripped.
- A line `[...]` in the book stands for any number of lines.
- The verdicts:
  - **matches**: they agree.
  - **drifted**: they differ. The report points at the block and names the
    first reply line that differs, showing what the book says and what the
    program said.
  - **not recorded**: the transcript has inputs but no replies.
  - **could not run**: the program would not start.
  - **timed out**: it ran past the time limit.
  - **unjudged**: the step's own check already failed, so the transcript
    was never tried.
- Two rules surprise people:
  - A transcript with no exchanges, like ch01a's, is not run and gets no
    verdict. There is nothing to type.
  - `--record` mode, which fills empty output blocks with what a program
    printed, never fills a transcript. The author places the replies
    between the inputs by hand, because only the author knows where one
    reply ends and the next input begins.

## Context

The book's verifier rebuilds every step's repository in a scratch directory
and runs the repo's commands there to check the step's claim (`pass`,
`test_fail`, and so on). It also checks each recorded output block against
what its command prints now. A transcript is checked the same way, with one
addition: the command gets the transcript's inputs on its standard input.

This is what makes the transcript true. The page shows it before the reader
types anything ([DECON-05](DECON-05_Page_Control.md)), and paper prints it. If it no longer matches the
step's own program, the book fails at the block's line.

This epic does **not** cover how steps are built, how a step's claim is
judged, or the complete output normalizer, which is shared with output blocks.
It specifies what a transcript adds and the parts of normalization a
transcript relies on.

## Status

| Component | Status |
|---|---|
| Feed inputs, then close stdin | Planned |
| Compare replies against normalized output, with elision | Planned |
| Verdicts: matches, drifted, not recorded, could not run, timed out, unjudged | Planned |
| Empty transcripts are not run | Planned |
| Record mode never writes a transcript | Planned |

## Goals

- Make every non-empty transcript a **checked expectation** of its step's
  program.
- Report drift **where the author must fix it**: at the block, naming the
  first reply line that differs.
- Keep a broken command or a hung program **contained** to the block, so one
  typo does not stop the rest of the verification run.

## Scope

1. **Which transcripts.** Every transcript with at least one exchange, at
   every verified step. A transcript with no exchanges is not run and gets no
   verdict.
2. **Only where the claim held.** The command runs only if the step's claim
   was upheld. Otherwise the transcript's verdict is **unjudged**, and the
   step itself is already reported broken.
3. **How it runs.** In the step's rebuilt tree, with the same environment,
   toolchain pin, and time limit as the step's own commands. The command is
   split on whitespace and run directly, with no shell. Its standard input is
   the fed input ([DECON-02](DECON-02_Transcript_Block.md)), and the stream is then closed. Standard output
   and standard error are merged in the order they were written.
4. **Normalization.** The merged output is normalized as for any recorded run
   output. A transcript relies on at least these rules: CRLF becomes LF,
   terminal color codes are removed, trailing whitespace is trimmed from each
   line, leading and trailing blank lines are dropped, and machine-specific
   paths (the scratch tree, the build directory, the package-manager home)
   are scrubbed.
5. **Comparison.** The expected output (every reply line, flattened) is
   compared with the normalized output as one stream, not exchange by
   exchange ([SD-05](#sd-05)). Without an elision line they must be equal line for
   line. A recorded line that is exactly `[...]` stands for zero or more live
   lines ([SD-06](#sd-06)). The pieces between elisions must appear in order. A piece
   with no elision before it must start the output, and a piece with none
   after it must end it.
6. **Verdicts.**
   - **matches**: passes.
   - **drifted**: fails. The verdict gives the 1-based index into the
     expected reply lines, the recorded line there, and the live line there.
     The recorded line is `null` when the expectation ended first, and the
     live line is `null` when the output ended first.
   - **not recorded**: the transcript has inputs but no reply lines at all.
     Fails.
   - **could not run**: the program could not be started. Fails, and is
     reported at the block.
   - **timed out**: the program ran past the time limit and was killed, along
     with anything it started. Fails.
   - **unjudged**: see rule 2.
7. **Location.** Every verdict points at the directive's `chapter:line`, and
   says it is a transcript rather than an output block.
8. **Record mode.** The verifier's mode that writes live output back into
   empty output blocks never writes into a transcript. Only the author can
   place replies between inputs. So a record run still judges every
   transcript, and still reports and fails on one that drifted or is not
   recorded.

## Domain map

| Concept | Required behavior | Vectors |
|---|---|---|
| Fed run | Inputs on stdin, then closed; merged streams | [`judging.json`](vectors/transcript-verification/judging.json) (`stderr-interleaved`, `program-ignores-stdin`) |
| Normalized output | As rule 4 | [`judging.json`](vectors/transcript-verification/judging.json) (`trailing-whitespace-and-ansi`, each case's `live`) |
| Comparison | Whole stream, with elision | [`judging.json`](vectors/transcript-verification/judging.json) (`matches`, `elision-in-transcript`) |
| Drift | First differing reply line, with both sides | [`judging.json`](vectors/transcript-verification/judging.json) (`reply-drifts`, `missing-reply`, `extra-reply-line`) |
| Not recorded | Inputs without replies | [`judging.json`](vectors/transcript-verification/judging.json) (`inputs-without-replies`) |
| Could not run | Program absent | [`judging.json`](vectors/transcript-verification/judging.json) (`program-missing`) |
| Timed out | Past the repo time limit | [`judging.json`](vectors/transcript-verification/judging.json) (`timeout`) |
| Unjudged | Step claim broken | [`judging.json`](vectors/transcript-verification/judging.json) (`step-claim-broken`) |
| Not run | Empty transcript | [`judging.json`](vectors/transcript-verification/judging.json) (`empty-transcript-not-run`: `transcripts` is `[]`) |

All paths are under `vectors/transcript-verification/`. Each [`judging.json`](vectors/transcript-verification/judging.json)
case carries `chapter` (the book text, with a shell script as the step's
program), `repo_config` (the repo's settings, where `check` and `verify` are
the step's own commands and `timeout` is in seconds), `step_claim` (the
step's verdict: `upheld` or `broken`), and `transcripts`. Each transcript
entry has `at`, `live` (the normalized output, empty when not run), and
`result` (`kind`, plus `reply_line`, `recorded` and `live` for a drift).

## Design

```
step claim upheld? ──no──► unjudged
        │yes
transcript empty? ──yes──► (no verdict)
        │no
run command in tree, stdin = fed input, closed
        │
started? ──no──► could not run
finished in time? ──no──► timed out
        │
normalize output ──► compare with expected replies
                         │
           no replies recorded ──► not recorded
           equal (with elision) ──► matches
           otherwise ──► drifted(reply_line, recorded, live)
```

**Why stdin is closed after the inputs.** The native driver exits at end of
input ([DECON-01](DECON-01_Session_Seam.md)). Closing the stream is what ends the conversation, so a
correct driver always finishes, and a program that ignores its input is
judged on what it printed anyway.

**Why stdin is written while output is read.** A program may answer before it
has read everything. If the verifier wrote all the input first, a chatty
program could fill its output pipe and block, and the two would wait on each
other.

**Why one stream and not one exchange at a time.** The program is a single
process with a single output stream, and nothing in that stream marks where
one reply ends. Splitting it per exchange would require the program to print
separators that it does not print in the terminal.

## How bower does it

This slice is in [`bower/src/verify.rs`](../../../bower/src/verify.rs), the side-effecting verifier. It
builds no new machinery: a transcript becomes a `run` output that has stdin,
and then the ordinary output judge takes over.

**1. Each step's run feeds its non-empty transcripts**
([`verify.rs`](../../../bower/src/verify.rs#L778-L788)). This happens after the
step's own `check`/`verify` has produced its `verdict`, in the same tree
with the same environment. The `filter` is [SD-07](#sd-07): an empty transcript, like
[ch01a](../../../books/rust4failures/src/1stPerspective/ch01a-scratch.md)'s, never gets here.

```rust
for cell in step.repls.iter().filter(|c| !c.exchanges().is_empty()) {
    let fed = Fed {
        verdict: &verdict,
        tree_dir,
        target_dir,
        env: &env,
        timeout: bench.timeout,
        scrub: &scrub,
    };
    outputs.push(fed.judge(cell)?);
}
```

**2. `Fed::judge` disguises the transcript as a run output**
([`verify.rs`](../../../bower/src/verify.rs#L364-L398)). The "recorded lines"
are the flattened replies, and the program only runs when the step's claim
held:

```rust
let quoted = CapturedOutput {
    loc: cell.loc.clone(),
    capture: Capture::Run,
    run: Some(cell.command.clone()),
    info: cell.info.clone(),
    lines: cell.expected(),          // every reply line, inputs removed
};
let ran = match self.verdict {
    Verdict::Upheld => match Program::run(
        &cell.command, self.tree_dir, self.target_dir, self.env, self.timeout,
        Some(&cell.stdin()),         // every input, one per line
    ) {
        Ok(outcome) => Some(outcome),
        Err(VerifyError::Io { source, .. }) => {
            return Ok(OutputVerdict { /* … */ result: OutputResult::CouldNotRun(source.to_string()), repl: true });
        }
        Err(e) => return Err(e),
    },
    _ => None,                       // claim broken: judged below as Unjudged
};
let mut judged = Verifier::judge_output(&quoted, self.verdict, ran.as_ref(), self.scrub);
judged.repl = true;
```

Because the replies are compared as one list, there is no exchange-level
alignment. That is [SD-05](#sd-05), and it is why a drift reports a *reply line*.

**3. `Program::run` is where stdin matters**
([`verify.rs`](../../../bower/src/verify.rs#L412-L516)). It is the same runner
every step command uses, with an optional stdin:

```rust
let mut parts = command.split_whitespace();       // no shell
// …
// One pipe for both streams, so the text keeps the order it was written in.
let (mut reader, writer) = std::io::pipe().map_err(io)?;
let mut cmd = Command::new(program);
cmd.args(parts)
    .current_dir(dir)
    .env("CARGO_TARGET_DIR", target_dir)
    .env_remove("RUSTUP_TOOLCHAIN")
    .envs(env.iter().map(|(k, v)| (*k, v.as_str())))
    .stdin(if stdin.is_some() { Stdio::piped() } else { Stdio::null() })
    .stdout(writer.try_clone().map_err(io)?)
    .stderr(writer);
#[cfg(unix)]
std::os::unix::process::CommandExt::process_group(&mut cmd, 0);
let mut child = cmd.spawn().map_err(io)?;
// Fed from its own thread, so a program that answers before it has read
// everything cannot fill its output pipe while this side is still writing.
let feeder = child.stdin.take().zip(stdin).map(|(mut pipe, text)| {
    let bytes = text.as_bytes().to_vec();
    std::thread::spawn(move || {
        let _ = std::io::Write::write_all(&mut pipe, &bytes);
    })
});
```

The feeder thread owns the pipe. When it finishes writing, the pipe is
dropped, which closes stdin, and that ends `pkio`'s `read_line` loop with
`0`. The timeout loop below it kills the whole process group
(`kill_group`), so `cargo run` and the program it started both die.

**4. `Verifier::judge_output` and the shared comparison decide**
([`verify.rs`](../../../bower/src/verify.rs#L545-L585)):

```rust
let (Verdict::Upheld, Some(outcome)) = (verdict, ran) else {
    return OutputVerdict { /* … */ result: OutputResult::Unjudged, /* … */ };
};
if outcome.timed_out {
    return OutputVerdict { /* … */ result: OutputResult::TimedOut, /* … */ };
}
let live = Recorded::normalize(&outcome.output, scrub);
let result = if recorded.lines.is_empty() {
    OutputResult::NotRecorded
} else {
    Recorded::drift(&recorded.lines, &live)
        .map_or(OutputResult::Matches, OutputResult::Drifted)
};
```

`Recorded::normalize` ([`bower-core/src/capture.rs`](../../../bower-core/src/capture.rs#L61-L75))
is the output-block normalizer. Its rule 4 drops cargo's `Compiling …` and
`Running …` lines, and that is why `cargo run -q` noise never reaches a
transcript comparison. `Recorded::drift` ([`capture.rs`](../../../bower-core/src/capture.rs#L200))
is where `[...]` gets its meaning ([SD-06](#sd-06)). `ELISION` is defined at
[`capture.rs`](../../../bower-core/src/capture.rs#L38).

**5. `--record` skips transcripts**
([`bower/src/record.rs`](../../../bower/src/record.rs#L29-L43)):

```rust
.filter(|(_, o)| {
    !o.repl
        && matches!(o.result, OutputResult::NotRecorded | OutputResult::Drifted(_))
})
```

**6. The report words it as a transcript, even after `--record`**
([`bower/src/main.rs`](../../../bower/src/main.rs#L696-L717)). After a record
run, the report drops every output block, which recording fixed, and keeps
every transcript, which recording never touches (rule 8). The call is
reflowed onto fewer lines here:

```rust
/// (drifted, not recorded). After `--record` (`recorded`), only REPL
/// transcripts, which recording never writes.
fn print_output_problems(reports: &[VerifyReport], recorded: bool) -> (usize, usize) {
    let (mut drifted, mut unrecorded) = (0, 0);
    for (v, o) in reports
        .iter()
        .flat_map(VerifyReport::outputs)
        .filter(|(_, o)| !recorded || o.repl)
    {
        // …
        if o.repl {
            eprintln!(
                "\n{}: the {} transcript of step `{}` has drifted, at reply line {}.",
                o.loc, Self::label(o), v.id, d.line
            );
        }
```

## Perspectives

| Perspective | May | Must not | Boundary invariant |
|---|---|---|---|
| Verifier | Run each transcript's program in a scratch tree; report verdicts | Write into a transcript; change any tree, commit or chapter | Observation never mutates the book or its repositories |
| Author | Read the drift report and edit the transcript or the session | Get record mode to write replies for them | Only the author places replies |
| Book operator | Set the time limit, toolchain and step commands | Exempt a transcript from checking | A non-empty transcript is always judged where its step runs |
| Reader | N/A for this slice | | |
| Performant *(lens)* | | | One extra program run per non-empty transcript per verified step. Informative ([SD-01](MANIFEST.md#spec-decisions-index)) |

## Work Items

### Phase 0: The run

- [ ] **0a.** Run a command in a tree with given stdin, merged ordered
  output, and a time limit that kills the whole process group. Pass
  `stderr-interleaved`, `program-ignores-stdin`, `timeout`, and
  `program-missing`.

### Phase 1: The judgment

- [ ] **1a.** Normalize, then compare with elision. Pass `matches`,
  `elision-in-transcript`, and `trailing-whitespace-and-ansi`.
- [ ] **1b.** Drift reporting. Pass `reply-drifts`, `missing-reply`, and
  `extra-reply-line`.
- [ ] **1c.** Not recorded, unjudged, and not run. Pass
  `inputs-without-replies`, `step-claim-broken`, and
  `empty-transcript-not-run`.

### Phase 2: Integration

- [ ] **2a.** Transcript verdicts count toward the verification run's
  pass/fail, are reported at the block, and are marked as transcripts.
- [ ] **2b.** Record mode skips transcripts. Test: an empty-reply transcript
  is still empty after a record run, and a drifted transcript still fails
  the record run.

## Test Plan

- **Given** a greeter and the transcript `> Ada` / `Hello, Ada!` / `>` /
  `Hello, world!`, **then** the verdict is matches (`matches`).
- **Given** `> Grace` / `Hi, Grace!` where the program says `Hello, Grace!`,
  **then** the verdict is drifted at reply line 2, recorded `Hi, Grace!`,
  live `Hello, Grace!` (`reply-drifts`).
- **Given** a reply line the program never prints, **then** the verdict is
  drifted with live `null` (`extra-reply-line`).
- **Given** `one` / `[...]` / `three` against `one two three`, **then** the
  verdict is matches (`elision-in-transcript`).
- **Given** a step whose check fails, **then** the transcript is unjudged
  and its program never runs (`step-claim-broken`).
- **Given** a one-second limit and a program that sleeps five, **then** the
  verdict is timed out (`timeout`).
- **Given** an empty transcript, **then** there is no verdict at all
  (`empty-transcript-not-run`). This is the rust4failures ch01a case.

## Not specified (implementer's choice)

- Process and thread mechanics, including how stdin is fed concurrently.
- Whether transcripts run in parallel with other steps.
- The report's wording and layout, provided it names the block's location,
  the reply-line index, and both lines.
- How "could not run" carries the system's reason.

## Spec decisions

> <a id="sd-05"></a>**Spec decision SD-05:** Are replies compared as one stream or per
> exchange? **Options:** one stream / per exchange. **Chosen:** one stream,
> because the program has one output and no reply boundaries. As a
> consequence, a drift is located by its index among the reply lines, not by
> a fence line or an exchange. This is pinned by [`judging.json`](vectors/transcript-verification/judging.json).

> <a id="sd-06"></a>**Spec decision SD-06:** Does the elision line `[...]` work inside a
> transcript? **Options:** honor it as output blocks do / refuse it.
> **Chosen:** honor it, because the original does (`elision-in-transcript`).
> The source repo's own design document says replies are compared "with no
> elision", so a wildcard cannot hide drift. The built code shares the
> output-block comparison and honors `[...]`. A rebuild follows the code.
> Tightening this is a later product decision, not a regeneration choice.

> <a id="sd-07"></a>**Spec decision SD-07:** Is an empty transcript run, for example to prove
> the program starts? **Options:** not run / run with empty input.
> **Chosen:** not run, with no verdict. An empty transcript records nothing,
> so there is nothing to compare. The step's own claim already proves the
> code compiles. This is pinned by `empty-transcript-not-run`.

## Verification

Any implementation must reproduce [`vectors/transcript-verification/judging.json`](vectors/transcript-verification/judging.json):

1. For every case, `step_claim` and every transcript's `at`, `live` and
   `result` are deep-equal. Cases are independent and carry their own book
   and configuration. The step programs are POSIX `sh` scripts. A rebuild
   runs them with whatever starts a program by name on its platform.
2. Record mode leaves every transcript unchanged, and a record run still
   fails on a drifted transcript (prose criterion; no vector).
3. Any verdict other than matches fails the verification run.

## Dependencies

**Builds on:** [DECON-01](DECON-01_Session_Seam.md) (the native driver), [DECON-02](DECON-02_Transcript_Block.md) (fed input, expected
output, binding). **Blocks:** none. [DECON-05](DECON-05_Page_Control.md) relies on transcripts having
been checked, but does not call this.

## Code references

At [`b96cad9`](https://github.com/ImperialBower/bower/commit/b96cad90dccf662e9e5db0f3582e7b6fc571742a):

- Which transcripts are fed (empty ones filtered out): [`bower/src/verify.rs`](../../../bower/src/verify.rs#L778-L788).
- `Fed` and `Fed::judge`: [`verify.rs`](../../../bower/src/verify.rs#L349-L399).
- `Program::run` (whitespace split, stdin feeder thread, merged pipe, process
  group, timeout): [`verify.rs`](../../../bower/src/verify.rs#L403-L516).
- `Verifier::judge_output`: [`verify.rs`](../../../bower/src/verify.rs#L545-L585).
  `OutputResult`: [`verify.rs`](../../../bower/src/verify.rs#L59-L82).
  `OutputVerdict::repl`: [`verify.rs`](../../../bower/src/verify.rs#L94-L97).
- `Recorded::normalize`, `ELISION` and `Recorded::drift`: [`bower-core/src/capture.rs`](../../../bower-core/src/capture.rs#L61-L75),
  [`capture.rs`](../../../bower-core/src/capture.rs#L38),
  [`capture.rs`](../../../bower-core/src/capture.rs#L200-L258).
- `--record` skips transcripts: [`bower/src/record.rs`](../../../bower/src/record.rs#L29-L43).
- Report lines: [`bower/src/main.rs`](../../../bower/src/main.rs#L648-L652),
  [`main.rs`](../../../bower/src/main.rs#L696-L717).
- Tests: [`verify.rs`](../../../bower/src/verify.rs#L1754-L1824),
  [`bower/tests/verification.rs`](../../../bower/tests/verification.rs#L301-L302),
  and `record__a_drifted_transcript_still_fails` in
  [`bower/tests/run_outputs.rs`](../../../bower/tests/run_outputs.rs#L87-L108).
- Design history: [`docs/EPIC-25_Repl.md`](../../EPIC-25_Repl.md), Design § Verification
  ("no elision") and corrigendum 7.
