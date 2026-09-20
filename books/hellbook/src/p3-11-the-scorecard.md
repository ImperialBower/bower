# The Scorecard

Here's every defect in the kata, in one place. Check it against the number
you wrote down at the end of *The Library*.

The **Judge** column says who catches it. "—" means nobody does; only a human
reading carefully will ever find it. Those are the ones that separate a green
build from a finished job.

## In the ring

| # | Defect | Where | Judge | Round |
|---|---|---|---|---|
| 1 | `rust-version` 1.72.1 predates the 2024 edition | `Cargo.toml` | Cargo | 1 |
| 2 | …and the fix must not exceed 1.85.0, the CI matrix floor | `Cargo.toml` | Test (matrix) | 1 |
| 3 | `hello__world` promises `&'static str`, returns a `String` | `lib.rs` | Compiler (E0308) | 2 |
| 4 | `hello__world` isn't snake case | `lib.rs` | Compiler, *only* with `-Dwarnings` | 3 |
| 5 | …and the rename has three call sites: definition, test, `main.rs` | `lib.rs`, `main.rs` | Compiler | 3 |
| 6 | Two spaces in `"Hello,  {}!"` | `lib.rs` | Unit test | 4 |
| 7 | `wirld` | `lib.rs` | Unit test | 4 |
| 8 | Double `!`: caller and callee both punctuate | `lib.rs` | Unit test | 4 |
| 9 | Doc test expects `"Hello, everyone."` | `lib.rs` | Doc test | 5 |
| 10 | Neither function is `#[must_use]` | `lib.rs` | Clippy pedantic | 6 |
| 11 | `hello` takes `String` by value, only borrows it | `lib.rs` | Clippy pedantic | 6 |
| 12 | `format!("…{}…", name)` instead of `{name}` | `lib.rs` | Clippy pedantic | 6 |
| 13 | `fn  hello__world` has two spaces | `lib.rs` | Fmt | 7 |
| 14 | `[Helo]` is a broken intra-doc link | `lib.rs` | Doc | 8 |
| 15 | The type's docs are attached to the `impl`, not the type | `lib.rs` | — | 8 |
| 16 | Doc prose says `hello` takes a `String` (after Round 6) | `lib.rs` | — | 6 |
| 17 | Clippy and Fmt are skipped on pull requests | `CI.yaml` | — | 9 |
| 18 | Clippy never lints the test code | `CI.yaml` | — | 9 |
| 19 | `repository` points at the old kata | `Cargo.toml` | — | 10 |

## Out of the ring

Not replayed in this book, but worth a judge's eye. See Round 10.

| # | Defect | Where |
|---|---|---|
| 20 | `Cargo.lock` is git-ignored | `.gitignore` |
| 21 | Dev container: `ubuntu:18.04`, a retired extension ID, a dead setting | `.devcontainer/` |
| 22 | `cargo test --all` uses a deprecated alias | `CI.yaml` |
| 23 | `dtolnay/rust-toolchain@master` isn't pinned | `CI.yaml` |

## Reading the card

**Some defects hide behind others.** You can't see #4 until #3 is fixed,
because the compiler stops at the first error. You can't see #9 until the
code compiles under the referee's flags. You can't see the Clippy findings
until the tests pass, because `make ci` stops at the first failing job. The
defects come in layers, and you peel them one at a time. That's why the
advice all along has been to fix one thing and re-run.

**Some defects only exist on the referee's machine.** #4 is a warning on your
laptop and an error in CI. #2 is invisible to anyone who only tests on their
own compiler.

**Some defects no machine will find.** Rows 15–19 pass every judge the kata
has. That's the lesson under all the other lessons: the tools raise the floor,
and you still have to read the code.

> ✍️ **EDITOR:** A scoring scale for human readers, if you want one. For
> example: 1–9 "Contender," 10–14 "Champion," all 19 "Undisputed." Part IV
> uses the same numbers for the machines.

> ✍️ **EDITOR:** Did I miss one? Check this list against the defects you
> planted on purpose.
