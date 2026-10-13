# Run Outputs Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Let a book record what a *program* prints — `<!-- bower … output="run" run="cargo run -q --example card_gemini" -->` — and have `bower verify` run it at the bound step and hold the fence to it, exactly as it already does for `output="check"` and `output="verify"`.

**Architecture:** The kernel (`bower-core`) learns one new `Capture` variant, `Run`, and carries the command as an opaque string beside it (`run: Option<String>` on `Directive`, `Block`, `CapturedOutput`). The CLI (`bower`) runs that command in the step's scratch tree after `check`/`verify`, judges it with the existing `normalize` + `drift`, reports a new `OutputResult::TimedOut`, and shows the command in the rendered caption. The sample book proves it on an existing step without changing any tree.

**Tech Stack:** Rust 2024, workspace pinned to 1.98.1; `bower-core` (zero deps), `bower` (CLI, `gix`), `bower-testkit` (fixtures, coverage, proptest); integration tests drive `CARGO_BIN_EXE_bower`.

**Spec:** `docs/superpowers/specs/2026-10-12-run-output-design.md` — read it first; § 7.1 was revised while planning (no new hello-playbook step).

## Global Constraints

- **No state-changing git commands, ever** (user's global rule). Every "Commit" step below means: stop and print the exact `git add … && git commit -m "…"` for the user to run. Do not run it.
- The gate before every hand-off is `make` (fmt, build, test, pedantic clippy, `rustdoc -D warnings`), not just `cargo test`. Also `cargo fmt --all --check`.
- A public item's doc comment must not intra-doc-link (`[`name`]`) a private item — write plain `` `name` ``.
- `bower-core` stays pure: no I/O, no new dependencies (`cargo tree -p bower-core -e normal` prints one line).
- Test names are `subject__behaviour`; test modules already `#[allow(non_snake_case)]`.
- `books/hello-playbook` gains **no step and no tree change**: `HELLO_PLAYBOOK_TAGS` (`bower-testkit/src/fixtures.rs:37`) must not change, and every step SHA must stay the same.
- Directive values cannot contain `"` (the parser ends a value at the next quote), so a run command cannot carry quoted arguments. That is accepted, not worked around.
- A run command is spawned like `check`/`verify`: whitespace-split, **no shell** (`bower/src/verify.rs:672`).
- Exit status of a run command is **not** judged; only what it printed.

## Review Focus

1. **A command with shell syntax** (`run="sh deal.sh | wc -l"`) — a reader would expect a pipe; Bower spawns it literally and the fence must hold `deal.sh`'s output, not a line count. Pinned in Task 3 (`run__no_shell_means_a_pipe_is_an_argument`).
2. **A command naming a program that does not exist** — expect `verify` to fail and name the program, not panic or blame the book's claim. Pinned in Task 3 (`run__a_missing_program_is_named`).
3. **A program that never ends** — expect `verify` to fail with a timeout message *even under `--record`*, and the chapter to stay untouched. Pinned in Task 3 (`run__a_hung_program_times_out_and_is_never_recorded`).
4. **A program that reads stdin** — expect it to see EOF and finish, not hang the verifier. Pinned in Task 3 (`run__stdin_is_empty`).
5. **The same command written twice with different spacing on one step** — expect a duplicate error, and the caption to show the single-spaced form. Pinned in Task 2 (`plan__the_same_run_command_twice_is_a_duplicate`) and Task 1 (`extract__run_command_is_whitespace_normalized`).

---

### Task 1: Kernel — `output="run"` and the `run=` key

**Files:**
- Modify: `bower-core/src/directive.rs` (`Capture` at :134-180, `Directive` at :187-226, `parse` at :255-330, `overlaid_on` at :340-370, tests at :484-560)
- Modify: `bower-core/src/block.rs` (`Block` at :27-80, `resolve` at :280-420, tests at :633+)
- Modify: `bower-core/src/lib.rs` (`BowerError` at :190-216, `loc()` arms at :317-321, `Display` at :481-500)
- Modify: `bower/src/verify.rs` (:375 match) and `bower/src/render.rs` (:482 match) — one-line shims so the workspace compiles; Tasks 3 and 4 replace them
- Modify: `bower-testkit/src/fixtures.rs` (`captured_outputs` :402-433, `broken_outputs` :685-708)
- Modify: `bower-testkit/tests/corpus.rs` (`captured_outputs_bind_every_legal_pair` :58+)

`Capture::all()` gaining `Run` makes the testkit's coverage test demand `run×pass` and `run×test_fail`, and two exhaustive matches in `bower` stop compiling — so the fixtures and the shims belong to this task, or `make` is red until Task 3.

**Interfaces:**
- Produces: `Capture::Run` (wire form `"run"`); `Capture::all() -> [Capture; 3]`; `Directive.run: Option<String>`; `Block.run: Option<String>` (whitespace-normalized); `BowerError::RunCommandMissing { loc: Location }`; `BowerError::RunCommandMisplaced { loc: Location }`; corpus coverage including `run×pass` and `run×test_fail`.

- [ ] **Step 1: Write the failing directive tests**

In `bower-core/src/directive.rs`, `mod directive_tests`, add after `parse__output_rejects_any_other_value`:

```rust
    #[test]
    fn parse__output_accepts_run() {
        let line = "<!-- bower repo=\"failers\" output=\"run\" run=\"cargo run -q --example deal\" -->";
        let d = Directive::parse(line, &loc()).unwrap();
        assert_eq!(d.output, Some(Capture::Run));
        assert_eq!(d.run.as_deref(), Some("cargo run -q --example deal"));
    }

    #[test]
    fn runs_under__run_runs_where_verify_runs() {
        assert!(Capture::Run.runs_under(Expect::Pass));
        assert!(Capture::Run.runs_under(Expect::TestFail));
        assert!(!Capture::Run.runs_under(Expect::CompileFail));
        assert!(!Capture::Run.runs_under(Expect::Skip));
    }
```

- [ ] **Step 2: Write the failing block tests**

In `bower-core/src/block.rs` tests, after `extract__output_with_include_is_refused`:

```rust
    #[test]
    fn extract__run_output_keeps_its_command() {
        let src = book(
            "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n<!-- bower repo=\"failers\" output=\"run\" run=\"cargo run -q --example deal\" -->\n```text\nhi\n```\n",
        );
        let (blocks, errors) = extract(&src, &catalog());
        assert!(errors.is_empty(), "{errors}");
        let b = &blocks[1];
        assert_eq!(b.output, Some(Capture::Run));
        assert_eq!(b.run.as_deref(), Some("cargo run -q --example deal"));
        assert_eq!(b.op, Op::Prose);
    }

    #[test]
    fn extract__run_command_is_whitespace_normalized() {
        // `run()` splits on whitespace anyway; one spelling means duplicates
        // compare equal and the caption shows what a reader would type.
        let src = book(
            "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n<!-- bower repo=\"failers\" output=\"run\" run=\"  cargo   run  -q \" -->\n```text\n```\n",
        );
        let (blocks, errors) = extract(&src, &catalog());
        assert!(errors.is_empty(), "{errors}");
        assert_eq!(blocks[1].run.as_deref(), Some("cargo run -q"));
    }

    #[test]
    fn extract__run_output_without_a_command_is_refused() {
        for keys in ["", "run=\"\"", "run=\"   \""] {
            let src = book(&format!(
                "<!-- bower repo=\"failers\" output=\"run\" {keys} -->\n```text\nx\n```\n"
            ));
            let (blocks, errors) = extract(&src, &catalog());
            assert!(blocks.is_empty(), "{keys}");
            assert!(
                errors
                    .0
                    .iter()
                    .any(|e| matches!(e, BowerError::RunCommandMissing { .. })),
                "{keys}: {errors}"
            );
        }
    }

    #[test]
    fn extract__run_key_anywhere_else_is_refused() {
        for directive in [
            "<!-- bower repo=\"failers\" file=\"a.rs\" run=\"x\" -->",
            "<!-- bower repo=\"failers\" output=\"check\" run=\"x\" -->",
            "<!-- bower repo=\"failers\" exercise=\"Try\" run=\"x\" -->",
        ] {
            let src = book(&format!("{directive}\n```text\nx\n```\n"));
            let (_, errors) = extract(&src, &catalog());
            assert!(
                errors
                    .0
                    .iter()
                    .any(|e| matches!(e, BowerError::RunCommandMisplaced { .. })),
                "{directive}: {errors}"
            );
        }
    }
```

- [ ] **Step 3: Run to verify they fail**

Run: `cargo test -p bower-core run`
Expected: compile errors — no variant `Capture::Run`, no field `run`, no variants `RunCommandMissing` / `RunCommandMisplaced`.

- [ ] **Step 4: Implement `Capture::Run`**

In `bower-core/src/directive.rs`, replace the `Capture` enum and its impls' bodies:

```rust
/// Whose output an `output="…"` block records: the repo's `check` command,
/// its `verify` command, as `bower.toml` names them (EPIC-11 Decision 2), or a
/// program the block names itself with `run="…"`.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Capture {
    Check,
    Verify,
    /// The command is the block's own `run="…"`, carried beside the capture
    /// rather than inside it so `Capture` stays `Copy`.
    Run,
}

impl Capture {
    /// Every capture, for coverage reporting in the testkit.
    #[must_use]
    pub fn all() -> [Capture; 3] {
        [Self::Check, Self::Verify, Self::Run]
    }

    /// Does the verifier run this capture's command at a step that claims
    /// `expect`? `check` runs unless the step is skipped; `verify` and `run`
    /// run only when the check must pass. A fence the verifier could never
    /// fill is a typo, and `plan` says so (`BowerError::OutputNeverRuns`).
    #[must_use]
    pub fn runs_under(self, expect: Expect) -> bool {
        match self {
            Self::Check => expect != Expect::Skip,
            Self::Verify | Self::Run => matches!(expect, Expect::Pass | Expect::TestFail),
        }
    }
}
```

In `impl Display for Capture` add the arm `Self::Run => "run",`; in `impl FromStr for Capture` add `"run" => Ok(Self::Run),`.

- [ ] **Step 5: Implement the `run` key**

In `struct Directive`, after `output`:

```rust
    /// `run="…"` — the program an `output="run"` fence records, as typed at a
    /// shell prompt. Split on whitespace when run; no shell.
    pub run: Option<String>,
```

In `parse`, after the `"output" => …` arm: `"run" => d.run = Some(value),`

In `overlaid_on`, after `output:`: `run: self.run.clone().or_else(|| defaults.run.clone()),`

- [ ] **Step 6: Add the two errors**

In `bower-core/src/lib.rs`, after `OutputNeverRuns { … }`:

```rust
    /// `output="run"` without a `run="…"` command, or with a blank one.
    RunCommandMissing { loc: Location },
    /// `run="…"` on a block that is not `output="run"`: the command has no
    /// fence to record into.
    RunCommandMisplaced { loc: Location },
```

Add `| Self::RunCommandMissing { loc } | Self::RunCommandMisplaced { loc }` to the `loc()` arm list beside `Self::OutputNeverRuns { loc, .. }`. In `Display`, after the `OutputNeverRuns` arm:

```rust
            Self::RunCommandMissing { loc } => write!(
                f,
                "{loc}: output=\"run\" needs run=\"<command>\": the program whose output the fence records"
            ),
            Self::RunCommandMisplaced { loc } => write!(
                f,
                "{loc}: run=\"…\" belongs only on an output=\"run\" block"
            ),
```

If the compiler reports another exhaustive `match` on `BowerError`, add the two variants there beside `OutputNeverRuns`.

- [ ] **Step 7: Validate and carry `run` in `block.rs`**

In `struct Block`, after `output`:

```rust
    /// `run="…"` on an `output="run"` block, whitespace-normalized: one space
    /// between words, none at the ends.
    pub run: Option<String>,
```

In `resolve`, directly after the `for name in [&directive.branch, &directive.merge]` loop and before `if output.is_some() {`:

```rust
    // `run=` is the command an `output="run"` fence records, and nothing else.
    if output == Some(Capture::Run) {
        if directive.run.as_deref().is_none_or(|r| r.trim().is_empty()) {
            errors.push(BowerError::RunCommandMissing { loc: loc.clone() });
        }
    } else if directive.run.is_some() {
        errors.push(BowerError::RunCommandMisplaced { loc: loc.clone() });
    }
```

In the `Some(Block { … })` literal, after `output,`:

```rust
        run: directive
            .run
            .map(|r| r.split_whitespace().collect::<Vec<_>>().join(" ")),
```

Then `cargo build -p bower-core --all-targets`; add `run: None` to any other `Block { … }` or `Directive { … }` literal the compiler names (the `overlaid_on__self_wins_defaults_fill` test builds `Directive` with `..` or a full literal — fix it if full).

- [ ] **Step 8: Run kernel tests**

Run: `cargo test -p bower-core`
Expected: PASS, including the six new tests and the existing `Capture::all()` round-trip at `directive.rs:551`.

- [ ] **Step 9: Shim the two exhaustive matches in `bower`**

Run: `cargo build --workspace --all-targets`
Expected: two `non-exhaustive patterns: Capture::Run not covered` errors.

In `bower/src/verify.rs` `run_step`, in the `let ran = match o.capture {` match, add:

```rust
                // Run by Task 3; until then a run output is never judged.
                Capture::Run => None,
```

In `bower/src/render.rs` `output_caption`, in the `let command = match output.capture {` match, add:

```rust
        // Named by Task 4, from the block's own `run=`.
        Capture::Run => "",
```

Run: `cargo build --workspace --all-targets` — builds.

- [ ] **Step 10: See the coverage gap**

Run: `cargo test -p bower-testkit --test corpus`
Expected: FAIL — `missing_capture_expects` lists `run×pass` and `run×test_fail`.

- [ ] **Step 11: Add run outputs to `captured_outputs`**

In the chapter text of `captured_outputs()` (`bower-testkit/src/fixtures.rs`), directly after green's `output="check"` block (the `"```text\n```\n\n",` line following it), insert:

```rust
                "<!-- bower repo=\"failers\" output=\"run\" run=\"cargo run -q --example answer\" -->\n",
                "```text\n42\n```\n\n",
```

and directly after red's `output="check"` block (before red's `output="verify"`), insert:

```rust
                "<!-- bower repo=\"failers\" output=\"run\" run=\"cargo run -q --example answer\" -->\n",
                "```text\n41\n```\n\n",
```

Change the fixture doc comment's first sentence to: "Every legal `capture × expect` pair, bound both ways: `check` on a green step and its `verify` reaching back by `step=` from the end of the chapter, a `run` on the green step, `check` on a `compile_fail` step, and `check`, `run` and `verify` on a `test_fail` step."

- [ ] **Step 12: Add the broken fixtures**

At the end of the `vec![…]` in `broken_outputs()`:

```rust
        single(
            "RunCommandMissing",
            "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n<!-- bower repo=\"failers\" output=\"run\" -->\n```text\n```\n",
        ),
        single(
            "RunCommandMisplaced",
            "<!-- bower repo=\"failers\" file=\"a.rs\" run=\"cargo run -q\" -->\n```rust\nx\n```\n",
        ),
```

Change its doc comment to: "Errors raised by output blocks: binding, a key of another kind of block, a second block for one capture (for `run`, one command), a capture the verifier never runs, and a `run=` command missing or misplaced."

- [ ] **Step 13: Update the corpus assertions**

In `bower-testkit/tests/corpus.rs` `captured_outputs_bind_every_legal_pair`:

```rust
    assert_eq!(
        captures("green"),
        vec![Capture::Check, Capture::Run, Capture::Verify]
    );
    assert_eq!(captures("broken"), vec![Capture::Check]);
    assert_eq!(
        captures("red"),
        vec![Capture::Check, Capture::Run, Capture::Verify]
    );
```

Leave every other assertion as is; if one indexes `outputs[n]` past the inserted run output, re-point it at the same block.

- [ ] **Step 14: Gate and commit**

Run: `cargo test -p bower-testkit && make`
Expected: green — `corpus` finds `RunCommandMissing` and `RunCommandMisplaced` by Debug name, and coverage is complete.

Print for the user:

```bash
git add bower-core/src/directive.rs bower-core/src/block.rs bower-core/src/lib.rs bower/src/verify.rs bower/src/render.rs bower-testkit/src/fixtures.rs bower-testkit/tests/corpus.rs
git commit -m "bower-core: output=\"run\" and the run= key"
```

---

### Task 2: Kernel — binding, duplicates, and the lock

**Files:**
- Modify: `bower-core/src/plan.rs` (`CapturedOutput` :86-95, `bind_outputs` :470-518, `lock_text` output lines :556-561, tests :868+)
- Modify: `bower-core/src/lib.rs` (`OutputDuplicate` variant and its `Display` arm)
- Modify: `bower/src/verify.rs` (test helper `recorded()` at :1020 — add `run: None` so the workspace compiles)
- Modify: `bower-testkit/tests/corpus.rs` (one assertion on the fixture's run command)

**Interfaces:**
- Consumes: `Block.run`, `Capture::Run` (Task 1).
- Produces: `CapturedOutput.run: Option<String>` (`Some` iff `capture == Capture::Run`); `BowerError::OutputDuplicate { loc, step, capture, run: Option<String> }`; lock line `    output run "<command>" at=<loc>`.

- [ ] **Step 1: Write the failing plan tests**

In `bower-core/src/plan.rs` tests, after `plan__duplicate_capture_is_reported_at_the_second`:

```rust
    #[test]
    fn plan__run_outputs_bind_one_per_command() {
        let book = one(concat!(
            "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n",
            "<!-- bower repo=\"failers\" output=\"run\" run=\"cargo run -q --example deal\" -->\n```text\nhand\n```\n",
            "<!-- bower repo=\"failers\" output=\"run\" run=\"cargo run -q --example shuffle\" -->\n```text\n```\n",
        ));
        let p = plan(&book, &catalog()).unwrap();
        let outs = &p.repo("failers").unwrap().steps[0].outputs;
        assert_eq!(outs.len(), 2);
        assert!(outs.iter().all(|o| o.capture == Capture::Run));
        assert_eq!(outs[0].run.as_deref(), Some("cargo run -q --example deal"));
        assert_eq!(outs[0].lines, vec!["hand".to_string()]);
        assert_eq!(outs[1].run.as_deref(), Some("cargo run -q --example shuffle"));
    }

    #[test]
    fn plan__check_and_verify_outputs_carry_no_command() {
        let p = output_plan();
        for s in &p.repo("failers").unwrap().steps {
            assert!(s.outputs.iter().all(|o| o.run.is_none()));
        }
    }

    #[test]
    fn plan__the_same_run_command_twice_is_a_duplicate() {
        let book = one(concat!(
            "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n", // 1-4
            "<!-- bower repo=\"failers\" output=\"run\" run=\"cargo run -q\" -->\n```text\n```\n", // 5-7
            "<!-- bower repo=\"failers\" output=\"run\" run=\"cargo  run -q\" -->\n```text\n```\n", // 8-10
        ));
        let errs = plan(&book, &catalog()).unwrap_err();
        assert_eq!(errs.len(), 1, "{errs}");
        assert!(
            matches!(
                &errs.0[0],
                BowerError::OutputDuplicate { loc, capture: Capture::Run, run: Some(r), .. }
                    if loc.line == 8 && r == "cargo run -q"
            ),
            "{errs}"
        );
        assert!(errs.to_string().contains("for `cargo run -q`"), "{errs}");
    }

    #[test]
    fn plan__run_output_on_compile_fail_never_runs() {
        let book = one(concat!(
            "<!-- bower repo=\"failers\" file=\"a.rs\" expect=\"compile_fail\" -->\n```rust\nx\n```\n",
            "<!-- bower repo=\"failers\" output=\"run\" run=\"cargo run -q\" -->\n```text\n```\n",
        ));
        let errs = plan(&book, &catalog()).unwrap_err();
        assert!(
            matches!(
                &errs.0[0],
                BowerError::OutputNeverRuns { capture: Capture::Run, expect: Expect::CompileFail, .. }
            ),
            "{errs}"
        );
    }

    #[test]
    fn lock_text__names_a_run_outputs_command() {
        let book = one(concat!(
            "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n",
            "<!-- bower repo=\"failers\" output=\"run\" run=\"cargo run -q\" -->\n```text\nhi\n```\n",
        ));
        let lock = lock_text(&plan(&book, &catalog()).unwrap());
        assert!(
            lock.contains("    output run \"cargo run -q\" at=ch.md:5\n    > hi\n"),
            "{lock}"
        );
    }
```

- [ ] **Step 2: Run to verify they fail**

Run: `cargo test -p bower-core plan__run lock_text__ plan__check_and_verify plan__the_same`
Expected: compile error — no field `run` on `CapturedOutput` / `OutputDuplicate`.

- [ ] **Step 3: Implement**

`CapturedOutput`, after `capture`:

```rust
    /// The command of an `output="run"` block; `None` for `check` and
    /// `verify`, whose commands live in `bower.toml`.
    pub run: Option<String>,
```

`OutputDuplicate` in `lib.rs` becomes:

```rust
    /// A step already has an output block for this capture — for `run`, for
    /// this command; reported at the second one.
    OutputDuplicate {
        loc: Location,
        step: String,
        capture: Capture,
        run: Option<String>,
    },
```

and its `Display` arm becomes two:

```rust
            Self::OutputDuplicate {
                loc,
                step,
                capture,
                run: Some(command),
            } => write!(
                f,
                "{loc}: step `{step}` already has an output=\"{capture}\" block for `{command}`"
            ),
            Self::OutputDuplicate {
                loc,
                step,
                capture,
                run: None,
            } => write!(
                f,
                "{loc}: step `{step}` already has an output=\"{capture}\" block"
            ),
```

In `bind_outputs`, replace the duplicate check and the push:

```rust
        if step
            .outputs
            .iter()
            .any(|o| o.capture == capture && o.run == b.run)
        {
            errors.push(BowerError::OutputDuplicate {
                loc: b.loc.clone(),
                step: step.id.0.clone(),
                capture,
                run: b.run.clone(),
            });
            continue;
        }
        step.outputs.push(CapturedOutput {
            loc: b.loc.clone(),
            capture,
            run: b.run.clone(),
            info: b.content.info.clone(),
            lines: capture::tidy(&b.content.lines),
        });
```

Update the doc comment of `bind_outputs`: "…so a duplicate — the same capture, and for `run` the same command — is reported at the second one."

In `lock_text`, replace the `output` line:

```rust
            for o in &s.outputs {
                match &o.run {
                    Some(command) => {
                        let _ = writeln!(out, "    output {} {command:?} at={}", o.capture, o.loc);
                    }
                    None => {
                        let _ = writeln!(out, "    output {} at={}", o.capture, o.loc);
                    }
                }
                for line in &o.lines {
                    let _ = writeln!(out, "    > {line}");
                }
            }
```

In `bower/src/verify.rs` test helper `recorded()`, add `run: None,` after `capture: Capture::Check,`.

- [ ] **Step 4: Run tests**

Run: `cargo test -p bower-core && cargo build --workspace --all-targets`
Expected: PASS; workspace builds.

- [ ] **Step 5: Confirm the sample book's lock does not move**

Run: `cargo run -q -p bower -- --book books/hello-playbook plan && git diff --exit-code books/hello-playbook/bower.lock`
Expected: exit 0 — no run outputs exist yet, so the lock is byte-identical.

- [ ] **Step 6: Pin the fixture's command in the corpus**

In `bower-testkit/tests/corpus.rs` `captured_outputs_bind_every_legal_pair`, after the three `captures(…)` assertions Task 1 wrote:

```rust
    let green = steps.iter().find(|s| s.id.0 == "green").unwrap();
    assert_eq!(
        green.outputs[1].run.as_deref(),
        Some("cargo run -q --example answer")
    );
```

Run: `cargo test -p bower-testkit` — PASS.

- [ ] **Step 7: Gate and commit**

Run: `make` — green.

```bash
git add bower-core/src/plan.rs bower-core/src/lib.rs bower/src/verify.rs bower-testkit/tests/corpus.rs
git commit -m "bower-core: bind run outputs, one per command, and lock them"
```

---

### Task 3: CLI — run the program, judge it, report it

**Files:**
- Modify: `bower/src/verify.rs` (`OutputResult` :79-90, `OutputVerdict` :93-101, `judge_output` :106-133, `run_step` :356-386, unit tests :1020+)
- Modify: `bower/src/main.rs` (imports :32, verify tail :445-463, `print_rows` :466-485, `print_output_problems` :529-566)
- Modify: `bower/src/record.rs` (test helper `report()` :103-122 — add `run: None`)
- Create: `bower/tests/run_outputs.rs`

**Interfaces:**
- Consumes: `CapturedOutput.run`, `Capture::Run`.
- Produces: `OutputResult::TimedOut`; `OutputVerdict.run: Option<String>`; stdout row `… output=run    <loc> $ <command>`; stderr messages naming a run output by its command in backticks.

- [ ] **Step 1: Write the failing unit tests**

In `bower/src/verify.rs` tests, after `output__an_empty_fence_is_not_recorded_and_fails`:

```rust
    #[test]
    fn output__a_run_that_timed_out_is_its_own_result() {
        let mut hung = printed("Deck created with 52 cards.\n");
        hung.timed_out = true;
        let v = judge_output(
            &recorded(&["Deck created with 52 cards."]),
            &Verdict::Upheld,
            Some(&hung),
            &Scrub::default(),
        );
        assert_eq!(v.result, OutputResult::TimedOut);
        assert!(v.live.is_empty());
    }

    #[test]
    fn output__carries_its_run_command() {
        let mut o = recorded(&["hi"]);
        o.capture = Capture::Run;
        o.run = Some("cargo run -q".to_string());
        let v = judge_output(&o, &Verdict::Upheld, Some(&printed("hi\n")), &Scrub::default());
        assert_eq!(v.result, OutputResult::Matches);
        assert_eq!(v.run.as_deref(), Some("cargo run -q"));
    }
```

- [ ] **Step 2: Write the failing integration tests**

Create `bower/tests/run_outputs.rs`:

````rust
//! `output="run"`: what a program prints, verified.
//!
//! Throwaway books in a temp directory, with `check` and `verify` set to
//! `true` and the programs written as `sh` scripts, so no case here waits on a
//! compiler. The one case that is about Cargo examples is at the end of this file.

#![allow(non_snake_case, clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn scratch(case: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("bower-run-{case}"));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

/// A one-chapter book feeding repo `deck`. `repo_extra` lands under
/// `[repos.deck]`, after `check` and `verify`.
fn book(dir: &Path, repo_extra: &str, chapter: &str) {
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(
        dir.join("bower.toml"),
        format!(
            "[book]\nepoch = 2026-09-01T00:00:00Z\n\n\
             [identity]\nname = \"T\"\nemail = \"t@example.invalid\"\n\n\
             [repos.deck]\ncheck = \"true\"\nverify = \"true\"\n{repo_extra}"
        ),
    )
    .unwrap();
    std::fs::write(
        dir.join("src").join("SUMMARY.md"),
        "# Summary\n\n- [Deal](ch01.md)\n",
    )
    .unwrap();
    std::fs::write(dir.join("src").join("ch01.md"), chapter).unwrap();
}

/// A step `deal` writing `deal.sh` with `script`, then one run output.
fn chapter(script: &str, run: &str, fence: &str) -> String {
    format!(
        "# Deal\n\n\
         <!-- bower repo=\"deck\" step=\"deal\" file=\"deal.sh\" -->\n\n\
         ```sh\n{script}```\n\n\
         <!-- bower repo=\"deck\" output=\"run\" run=\"{run}\" -->\n\n\
         ```text\n{fence}```\n"
    )
}

fn verify(book: &Path, work: &Path, extra: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_bower"))
        .arg("--book")
        .arg(book)
        .arg("verify")
        .arg("--work")
        .arg(work)
        .args(extra)
        .output()
        .expect("the bower binary must run")
}

fn texts(out: &Output) -> (String, String) {
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

const DEAL: &str = "echo \"Deck created with 52 cards.\"\necho \"Card 1: $$\"\necho \"Remaining cards in deck: 51\"\n";

#[test]
fn run__an_elided_recording_holds() {
    let root = scratch("holds");
    book(
        &root.join("b"),
        "",
        &chapter(
            DEAL,
            "sh deal.sh",
            "Deck created with 52 cards.\n[...]\nRemaining cards in deck: 51\n",
        ),
    );
    let out = verify(&root.join("b"), &root.join("w"), &[]);
    let (stdout, stderr) = texts(&out);
    assert!(out.status.success(), "{stdout}\n{stderr}");
    assert!(stdout.contains("ok   output=run"), "{stdout}");
    assert!(stdout.contains("$ sh deal.sh"), "{stdout}");
    assert!(stdout.contains("every claim holds"), "{stdout}");
}

#[test]
fn run__drift_fails_and_names_the_command() {
    let root = scratch("drift");
    book(
        &root.join("b"),
        "",
        &chapter(
            DEAL,
            "sh deal.sh",
            "Deck created with 52 cards.\n[...]\nRemaining cards in deck: 50\n",
        ),
    );
    let out = verify(&root.join("b"), &root.join("w"), &[]);
    let (stdout, stderr) = texts(&out);
    assert!(!out.status.success(), "{stdout}");
    assert!(stdout.contains("drft output=run"), "{stdout}");
    assert!(
        stderr.contains("the `sh deal.sh` output of step `deal` has drifted"),
        "{stderr}"
    );
    assert!(stderr.contains("if the program is right"), "{stderr}");
}

#[test]
fn run__exit_status_is_not_a_claim() {
    let root = scratch("exit");
    book(
        &root.join("b"),
        "",
        &chapter("echo dealt\nexit 3\n", "sh deal.sh", "dealt\n"),
    );
    let out = verify(&root.join("b"), &root.join("w"), &[]);
    let (stdout, stderr) = texts(&out);
    assert!(out.status.success(), "{stdout}\n{stderr}");
}

#[test]
fn run__a_broken_claim_leaves_the_run_unjudged() {
    // `verify = "true"` passes, so a `test_fail` claim is false.
    let root = scratch("unjudged");
    let text = chapter(DEAL, "sh deal.sh", "not what it prints\n")
        .replace("file=\"deal.sh\"", "file=\"deal.sh\" expect=\"test_fail\"");
    book(&root.join("b"), "", &text);
    let out = verify(&root.join("b"), &root.join("w"), &[]);
    let (stdout, stderr) = texts(&out);
    assert!(!out.status.success(), "{stdout}");
    assert!(stdout.contains("skip output=run"), "{stdout}");
    assert!(!stderr.contains("has drifted"), "{stderr}");
}

#[test]
fn run__record_fills_an_empty_fence() {
    let root = scratch("record");
    let b = root.join("b");
    book(
        &b,
        "",
        &chapter("echo \"Deck created with 52 cards.\"\n", "sh deal.sh", ""),
    );
    let out = verify(&b, &root.join("w"), &["--record"]);
    let (stdout, stderr) = texts(&out);
    assert!(out.status.success(), "{stdout}\n{stderr}");
    let ch = std::fs::read_to_string(b.join("src").join("ch01.md")).unwrap();
    assert!(
        ch.contains("```text\nDeck created with 52 cards.\n```"),
        "{ch}"
    );
    let again = verify(&b, &root.join("w"), &[]);
    assert!(again.status.success(), "{}", texts(&again).1);
}

#[test]
fn run__a_hung_program_times_out_and_is_never_recorded() {
    let root = scratch("timeout");
    let b = root.join("b");
    book(
        &b,
        "timeout = 1\n",
        &chapter("echo started\nexec sleep 30\n", "sh deal.sh", ""),
    );
    let before = std::fs::read_to_string(b.join("src").join("ch01.md")).unwrap();
    for extra in [&[][..], &["--record"][..]] {
        let out = verify(&b, &root.join("w"), extra);
        let (stdout, stderr) = texts(&out);
        assert!(!out.status.success(), "{extra:?}: {stdout}");
        assert!(stdout.contains("time output=run"), "{stdout}");
        assert!(stderr.contains("ran past the timeout"), "{stderr}");
    }
    let after = std::fs::read_to_string(b.join("src").join("ch01.md")).unwrap();
    assert_eq!(before, after, "a timed-out run must never be recorded");
}

#[test]
fn run__no_shell_means_a_pipe_is_an_argument() {
    // `sh deal.sh | wc -l` runs `sh` with arguments `deal.sh`, `|`, `wc`,
    // `-l`: the script's own output, not a line count.
    let root = scratch("noshell");
    book(
        &root.join("b"),
        "",
        &chapter(
            "echo \"Deck created with 52 cards.\"\n",
            "sh deal.sh | wc -l",
            "Deck created with 52 cards.\n",
        ),
    );
    let out = verify(&root.join("b"), &root.join("w"), &[]);
    let (stdout, stderr) = texts(&out);
    assert!(out.status.success(), "{stdout}\n{stderr}");
}

#[test]
fn run__a_missing_program_is_named() {
    let root = scratch("missing");
    book(
        &root.join("b"),
        "",
        &chapter("echo hi\n", "no-such-program-bower", "hi\n"),
    );
    let out = verify(&root.join("b"), &root.join("w"), &[]);
    let (stdout, stderr) = texts(&out);
    assert!(!out.status.success(), "{stdout}");
    assert!(stderr.contains("no-such-program-bower"), "{stderr}");
}

#[test]
fn run__stdin_is_empty() {
    let root = scratch("stdin");
    book(
        &root.join("b"),
        "timeout = 5\n",
        &chapter("read line\necho \"got:$line\"\n", "sh deal.sh", "got:\n"),
    );
    let out = verify(&root.join("b"), &root.join("w"), &[]);
    let (stdout, stderr) = texts(&out);
    assert!(out.status.success(), "{stdout}\n{stderr}");
}
````

- [ ] **Step 3: Run to verify they fail**

Run: `cargo test -p bower --lib output__ && cargo test -p bower --test run_outputs`
Expected: the unit tests fail to compile (no `OutputResult::TimedOut`, no field `run`); the integration tests fail — verify runs no run commands yet, so outputs stay unjudged/never recorded and the row lacks `$ sh deal.sh`.

- [ ] **Step 4: Implement the verdict types**

In `OutputResult`, after `Unjudged`:

```rust
    /// The output's program ran past its deadline and was killed, so there is
    /// nothing to compare. Only a run output gets here: a `check` or `verify`
    /// that times out breaks the step's claim, and its outputs are `Unjudged`.
    /// Fails `verify`; never recorded.
    TimedOut,
```

In `OutputVerdict`, after `capture`:

```rust
    /// The command of an `output="run"` block, for the report.
    pub run: Option<String>,
```

In `judge_output`, add `run: recorded.run.clone(),` to both `OutputVerdict { … }` literals, and directly after the `let … else { … };` early return:

```rust
    if outcome.timed_out {
        return OutputVerdict {
            loc: recorded.loc.clone(),
            capture: recorded.capture,
            run: recorded.run.clone(),
            live: Vec::new(),
            result: OutputResult::TimedOut,
        };
    }
```

- [ ] **Step 5: Run the program in `run_step`**

Replace the `let outputs = step.outputs.iter().map(…).collect();` statement in `run_step` — including the Task 1 shim `Capture::Run => None` — with:

```rust
    let mut outputs = Vec::with_capacity(step.outputs.len());
    for o in &step.outputs {
        let program = run_program(o, &verdict, tree_dir, target_dir, &env, bench.timeout)?;
        let ran = match o.capture {
            Capture::Check => Some(&check),
            Capture::Verify => verify.as_ref(),
            Capture::Run => program.as_ref(),
        };
        outputs.push(judge_output(o, &verdict, ran, &scrub));
    }
```

and add, after `run_step`:

```rust
/// A run output's program, run in the step's tree with everything the step's
/// own commands had: environment, toolchain, target directory, timeout. Only
/// where the claim held — a broken step's outputs are not judged, so running
/// its program would be work nobody reads. `None` for `check` and `verify`.
fn run_program(
    output: &CapturedOutput,
    verdict: &Verdict,
    tree_dir: &Path,
    target_dir: &Path,
    env: &[(&str, String)],
    timeout: Duration,
) -> Result<Option<Outcome>, VerifyError> {
    match (verdict, output.run.as_deref()) {
        (Verdict::Upheld, Some(command)) => {
            run(command, tree_dir, target_dir, env, timeout).map(Some)
        }
        _ => Ok(None),
    }
}
```

Add `CapturedOutput` is already imported via the prelude `use` at the top of `verify.rs`; confirm it is. In `bower/src/record.rs`'s test `report()`, add `run: None,` after `capture: Capture::Check,`.

- [ ] **Step 6: Report run outputs in `main.rs`**

Add `OutputVerdict` to `use bower::verify::{…}`. Add:

```rust
/// How a report names an output: its capture, or a run output's command.
fn label(o: &OutputVerdict) -> String {
    match &o.run {
        Some(command) => format!("`{command}`"),
        None => format!("`{}`", o.capture),
    }
}
```

In `print_rows`, the inner loop becomes:

```rust
        for o in &v.outputs {
            let mark = match &o.result {
                OutputResult::Matches => "ok  ",
                OutputResult::Drifted(_) => "drft",
                OutputResult::NotRecorded => "todo",
                OutputResult::Unjudged => "skip",
                OutputResult::TimedOut => "time",
            };
            let command = o
                .run
                .as_deref()
                .map(|c| format!(" $ {c}"))
                .unwrap_or_default();
            println!("       {mark} output={:<6} {}{command}", o.capture, o.loc);
        }
```

In `print_output_problems`: change both messages from `"\n{}: the `{}` output of step `{}` …", o.loc, o.capture, v.id` to `"\n{}: the {} output of step `{}` …", o.loc, label(o), v.id`; replace `eprintln!("    if the compiler is right, run: {record}");` with:

```rust
                let who = if o.run.is_some() { "program" } else { "compiler" };
                eprintln!("    if the {who} is right, run: {record}");
```

and make the last arm `OutputResult::Matches | OutputResult::Unjudged | OutputResult::TimedOut => {}`. Add after it:

```rust
/// Every run output whose program ran past the timeout; returns how many.
/// Reported with or without `--record`: there is nothing to record.
fn print_timeouts(reports: &[VerifyReport]) -> usize {
    let mut count = 0;
    for report in reports {
        for (v, o) in report.outputs() {
            if o.result != OutputResult::TimedOut {
                continue;
            }
            count += 1;
            eprintln!(
                "\n{}: the {} output of step `{}` ran past the timeout and was killed.",
                o.loc,
                label(o),
                v.id
            );
            eprintln!(
                "    make the program finish, or raise `timeout` under [repos.{}] in bower.toml",
                report.repo
            );
        }
    }
    count
}
```

Then, in the verify tail:

```rust
    let (drifted, unrecorded) = if record {
        (0, 0)
    } else {
        print_output_problems(&reports)
    };
    let timed_out = print_timeouts(&reports);
    if broken_total + drifted + unrecorded + timed_out == 0 {
        println!("\nevery claim holds");
        return ExitCode::SUCCESS;
    }
```

and before the final `ExitCode::FAILURE`:

```rust
    if timed_out > 0 {
        eprintln!("{timed_out} program(s) ran past the timeout");
    }
```

If the compiler names another exhaustive `match` on `OutputResult` (e.g. in `status.rs`), add `TimedOut` beside `Unjudged` there.

- [ ] **Step 7: Run tests**

Run: `cargo test -p bower --lib && cargo test -p bower --test run_outputs && cargo test -p bower --test verification`
Expected: PASS. `verification` proves the existing drift wording still holds (it asserts on chapter name, line, both sides and the record command, not on the `` `check` `` label).

- [ ] **Step 8: Gate and commit**

Run: `make` — green.

```bash
git add bower/src/verify.rs bower/src/main.rs bower/src/record.rs bower/tests/run_outputs.rs
git commit -m "bower verify: run output=\"run\" programs and judge what they print"
```

---

### Task 4: Caption, the Cargo-examples case, and the sample book

**Files:**
- Modify: `bower/src/render.rs` (`output_caption` :476-500; tests near `tiny_plan` :921)
- Modify: `bower/tests/run_outputs.rs` (add the Cargo-examples tests)
- Modify: `books/hello-playbook/src/ch01-a-repo-that-builds.md` (:40-55, `hello-runs`)
- Modify: `books/hello-playbook/bower.toml` (`[repos.hello-playbook]`)
- Modify (generated): `books/hello-playbook/bower.lock`

**Interfaces:**
- Consumes: `CapturedOutput.run`; everything from Task 3.

- [ ] **Step 1: Write the failing caption test**

In `bower/src/render.rs` tests, after `tiny_plan`:

```rust
    #[test]
    fn output_caption__shows_a_run_outputs_own_command() {
        let text = concat!(
            "<!-- bower repo=\"r\" step=\"first\" file=\"src/lib.rs\" -->\n```rust\nx\n```\n",
            "<!-- bower repo=\"r\" output=\"run\" run=\"cargo run -q --example card_gemini\" -->\n```text\nhi\n```\n",
        );
        let p = tiny_plan(text);
        let step = &p.repo("r").unwrap().steps[0];
        let caption = output_caption(step, &step.outputs[0], "r", None);
        assert!(
            caption.contains("$ cargo run -q --example card_gemini · step 001 of r"),
            "{caption}"
        );
    }
```

Run: `cargo test -p bower --lib output_caption__`
Expected: FAIL — the Task 1 shim maps `Capture::Run` to `""`, so the caption reads `$  · step 001 of r`.

- [ ] **Step 2: Implement the caption**

In `output_caption`, the `command` match becomes (replacing the Task 1 shim):

```rust
    let command = match output.capture {
        Capture::Check => links
            .and_then(|l| l.check.as_deref())
            .unwrap_or(DEFAULT_CHECK),
        Capture::Verify => links
            .and_then(|l| l.verify.as_deref())
            .unwrap_or(DEFAULT_VERIFY),
        // `plan` refuses an `output="run"` block without its command.
        Capture::Run => output.run.as_deref().unwrap_or_default(),
    };
```

Run: `cargo test -p bower --lib output_caption__` — PASS.

- [ ] **Step 3: Write the Cargo-examples tests**

Append to `bower/tests/run_outputs.rs`:

````rust
/// The case the feature exists for: a Cargo example that does not compile,
/// fixed, then run. Real cargo, two tiny builds.
fn cards_chapter() -> String {
    let broken = "#[derive(Clone, Copy)]\nenum Suit { Clubs, Spades }\n\nfn symbol(s: Suit) -> char {\n    match s {\n        Suit.Clubs => '♣',\n        Suit.Spades => '♠',\n    }\n}\n\nfn main() {\n    println!(\"{}{}\", symbol(Suit::Clubs), symbol(Suit::Spades));\n}\n";
    let fixed = broken.replace("Suit.", "Suit::");
    format!(
        "# Cards\n\n\
         <!-- bower repo=\"deck\" step=\"crate\" file=\"Cargo.toml\" -->\n\n\
         ```toml\n[package]\nname = \"deck\"\nversion = \"0.1.0\"\nedition = \"2024\"\n```\n\n\
         <!-- bower repo=\"deck\" step=\"crate\" file=\"src/lib.rs\" -->\n\n\
         ```rust\n//! A deck.\n```\n\n\
         <!-- bower repo=\"deck\" step=\"gemini\" file=\"examples/card.rs\" expect=\"compile_fail\" -->\n\n\
         ```rust\n{broken}```\n\n\
         <!-- bower repo=\"deck\" output=\"check\" -->\n\n\
         ```text\n[...]\nerror: expected a pattern, found an expression\n[...]\n```\n\n\
         <!-- bower repo=\"deck\" step=\"fixed\" file=\"examples/card.rs\" op=\"replace\" -->\n\n\
         ```rust\n{fixed}```\n\n\
         <!-- bower repo=\"deck\" output=\"run\" run=\"cargo run -q --example card\" -->\n\n\
         ```text\n♣♠\n```\n"
    )
}

/// `book()` with real cargo commands instead of `true`.
fn cargo_book(dir: &Path, check: &str) {
    book(dir, "", &cards_chapter());
    let toml = std::fs::read_to_string(dir.join("bower.toml"))
        .unwrap()
        .replace("check = \"true\"", &format!("check = \"{check}\""))
        .replace("verify = \"true\"", "verify = \"cargo test\"");
    std::fs::write(dir.join("bower.toml"), toml).unwrap();
}

#[test]
fn examples__all_targets_catches_the_broken_one_and_runs_the_fix() {
    let root = scratch("examples-all-targets");
    cargo_book(&root.join("b"), "cargo check --all-targets");
    let out = verify(&root.join("b"), &root.join("w"), &[]);
    let (stdout, stderr) = texts(&out);
    assert!(out.status.success(), "{stdout}\n{stderr}");
    assert!(stdout.contains("$ cargo run -q --example card"), "{stdout}");
}

#[test]
fn examples__plain_cargo_check_misses_the_broken_one() {
    // Plain `cargo check` skips `examples/`; `cargo test` builds them. The
    // `compile_fail` claim is then reported false — loud, which is why books
    // with examples set `--all-targets` (spec § 5).
    let root = scratch("examples-plain-check");
    cargo_book(&root.join("b"), "cargo check");
    let out = verify(&root.join("b"), &root.join("w"), &["--step", "gemini"]);
    let (stdout, stderr) = texts(&out);
    assert!(!out.status.success(), "{stdout}");
    assert!(
        stderr.contains("step `gemini` claims `compile_fail`, but"),
        "{stderr}"
    );
}
````

Run: `cargo test -p bower --test run_outputs examples__`
Expected: PASS (Tasks 1–3 already built the machinery; these pin the examples story). If the first one fails on the `check` fence, print the live output (`--record` on a copy) and confirm rustc's wording on the default toolchain before touching the fence.

- [ ] **Step 3b: Capture the sample book's tag SHAs before touching it**

```bash
cargo run -q -p bower -- --book books/hello-playbook build -o target/hello-before
git -C target/hello-before for-each-ref --format='%(refname) %(*objectname)' refs/tags > target/tags-before.txt
```

(Read-only for this repo: `bower build` writes a separate repository under `target/`.)

- [ ] **Step 4: Convert `hello-runs` into a verified run output**

In `books/hello-playbook/src/ch01-a-repo-that-builds.md`, replace everything from the line after the `hello-runs` directive to the end of the file with:

````markdown

This step writes no files. `op="none"` declares a commit that exists only to
mark a moment in the narrative — here, the moment you can first run the thing.
Run it, and this is what it prints:

<!-- bower repo="hello-playbook" output="run" run="cargo run -q" -->

```text
Hello, world!
```

That fence is not code in the repository. Its directive says `output="run"`:
the fence holds what `cargo run -q` printed at this step, and `bower verify`
runs the program again and fails the day the two disagree. The caption above
the fence, with the command in it, comes from the same directive. A fence with
no `<!-- bower … -->` comment above it is ignored entirely; only directives
make code, or claims about it.
````

- [ ] **Step 5: Pin the toolchain for the newly recording step**

In `books/hello-playbook/bower.toml`, under `[repos.hello-playbook]`, after `verify = "cargo test"`:

```toml
# The compiler for every step whose tree has no rust-toolchain.toml of its
# own — the steps before chapter 3 writes one. Chapter 1 records what
# `cargo run` prints, so which compiler builds it is part of the book. The
# same pin the `toolchain` step writes.
toolchain = "1.95.0"
```

- [ ] **Step 6: Regenerate the lock and verify the step**

Run: `make plan && git diff books/hello-playbook/bower.lock`
Expected: the diff only **adds** two lines under `002 hello-runs`:

```text
    output run "cargo run -q" at=src/ch01-a-repo-that-builds.md:48
    > Hello, world!
```

(the line number is wherever the output directive landed). No step line changes.

Run: `cargo run -q -p bower -- --book books/hello-playbook verify --step hello-runs`
Expected: `ok   output=run … $ cargo run -q`, `every claim holds`, and **no** "pins no toolchain" warning.

- [ ] **Step 7: Prove no SHA moved**

Step 3b captured the baseline. Now:

```bash
cargo run -q -p bower -- --book books/hello-playbook build -o target/hello-after
git -C target/hello-after for-each-ref --format='%(refname) %(*objectname)' refs/tags > target/tags-after.txt
diff target/tags-before.txt target/tags-after.txt
```

Expected: `diff` prints nothing — every tag peels to the same commit. No tree changed, and output blocks never touch a tree. If a SHA moved, stop: something other than the output block changed the plan.

- [ ] **Step 8: Gate and commit**

Run: `make && make slow`
Expected: green; `make slow`'s verify sweep and real `mdbook build` include the new caption.

```bash
git add bower/src/render.rs bower/tests/run_outputs.rs books/hello-playbook/src/ch01-a-repo-that-builds.md books/hello-playbook/bower.toml books/hello-playbook/bower.lock
git commit -m "hello-playbook: chapter 1's cargo run output is verified, not pasted"
```

---

### Task 5: Docs

**Files:**
- Modify: `README.md` (§ "Recorded output", :254-275)
- Modify: `bower-spec.md` (`output` row, :137)
- Modify: `BACKLOG.md` (migration item under "In flight", :48-62)
- Modify: `docs/superpowers/specs/2026-10-12-run-output-design.md` (Status line)

- [ ] **Step 1: README**

After the paragraph ending "…a link for each error code." in "### Recorded output", insert:

````markdown
A step can also show what a *program* prints. `output="run"` names the command
on the block itself:

````markdown
<!-- bower repo="hello-playbook" output="run" run="cargo run -q" -->
```text
Hello, world!
```
````

`bower verify` runs it in the step's tree after `check` and `verify`, where
the step's claim holds, and compares exactly as above: `[...]` elides lines
that change between runs, such as a shuffled hand. The exit status is not part
of the claim, so a program that panics on purpose can be quoted. The command is
split on spaces and run without a shell. A program still running at the
`timeout` fails `verify` and is never recorded.

`cargo check` does not build `examples/`. A book that writes Cargo examples
sets `check = "cargo check --all-targets"`, so an example that is meant not to
compile is caught by `check` and not, later and for the wrong reason, by
`cargo test`. Design: `docs/superpowers/specs/2026-10-12-run-output-design.md`.
````

- [ ] **Step 2: Spec row**

In `bower-spec.md` line 137, change the `output` row's description to:

```markdown
| `output` | no | — | `check` \| `verify` \| `run`: the fence holds what that command printed at the bound step, normalized — for `run`, the program named by `run="…"`. `bower verify` compares; `bower verify --record` writes. A `[...]` line elides. See `docs/EPIC-11_Diagnostics.md` and `docs/superpowers/specs/2026-10-12-run-output-design.md` |
| `run` | with `output="run"` | — | The command whose output an `output="run"` fence records, e.g. `cargo run -q --example deal`. Whitespace-split, no shell. Only valid on an `output="run"` block |
```

- [ ] **Step 3: Backlog**

In `BACKLOG.md`'s Rust for Failures migration bullet, append one sentence:

```markdown
  Ch02 (`1stPerspective/ch02-cards.md`) is next: Gemini's `card_gemini.rs`
  as a `compile_fail` Cargo example, the `::` fix, and its dealt hand as an
  `output="run"` with the cards elided — set `check = "cargo check
  --all-targets"` first (`docs/superpowers/specs/2026-10-12-run-output-design.md`
  § 7.3).
```

- [ ] **Step 4: Spec status**

In the spec's header, change `**Status:** approved design, not yet implemented` to `**Status:** implemented (plan: docs/superpowers/plans/2026-10-12-run-output.md)`.

- [ ] **Step 5: Gate and commit**

Run: `make` — green.

```bash
git add README.md bower-spec.md BACKLOG.md docs/superpowers/specs/2026-10-12-run-output-design.md docs/superpowers/plans/2026-10-12-run-output.md
git commit -m "docs: output=\"run\" — README, spec table, backlog"
```

---

## After the plan

Rust for Failures ch02 (spec § 7.3) is **book work, not part of this plan** (EPICs and feature plans use hello-playbook only). Once this ships, it is three directives and a `bower.toml` line in `books/rust4failures/`, followed by `bower verify --record --step card-gemini-fixed` and a hand trim of the five `Card n:` lines to `[...]`.
