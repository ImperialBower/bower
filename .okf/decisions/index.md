# Decisions

Questions the project has settled, with the date and the reasoning. These are
the things a reader cannot recover from the code — the code shows what was
chosen, not what was rejected or why.

# Settled

* [gix, not git2, for replay](gix-over-git2.md) - 2026-09-01. Pure Rust, and direct control of commit time.
* [The crates.io names are free — and unreserved](crate-names.md) - 2026-09-02. Checked, not claimed.
* [compile_fail asserts failure, not a diagnostic snapshot](failure-only-diagnostics.md) - 2026-09-01, amended 2026-09-11 by EPIC-11: recorded compiler output is now an opt-in.
* [The block library is core, not a Scrivener fallback](block-library-is-core.md) - 2026-09-04. `include=` is a recommended way to write a block.
* [Generated repositories carry their own CI](generated-repos-carry-ci.md) - 2026-09-04. A public badge that every step passes.
* [One workspace for every book — a reversal](one-workspace-for-books.md) - 2026-09-05. Decided the other way first, then reversed after building something.
* [EPICs are proven on the sample book](epics-use-the-sample-book.md) - 2026-09-14. No EPIC and no gate depends on *Rust for Failures*.
* [Book parts are marks beside the chapter list](book-parts-are-marks.md) - 2026-09-19 (EPIC-17). mdBook's `# H1`, a flat divider on paper, ignored by the planner.
* [How a book draws a figure — M3 and M7](figures-method.md) - 2026-10-10 (EPIC-18). Chosen by a measured gallery, not by argument.
* [Run outputs — command on the block, no shell](run-output-rules.md) - 2026-10-12. Exit status is not a claim; elide, don't seed.
* [The poker table is the one embed bower knows by name — a reversal](embeds-named-by-bower.md) - 2026-10-25 (EPIC-21). Reverses EPIC-19's "bower knows nothing about the embed".
* [The REPL seam is `Session::eval`](repl-seam-is-eval.md) - 2026-11-01 (EPIC-25). One pure seam in the book; no module means a checked transcript.

# Still open

Four of the spec's ten open questions remain unanswered, all in territory that
is not yet built: wheel distribution for notebooks, `expect` for play cells,
JupyterLite/pyodide, and whether `devenv.nix` is hand-authored or derived. See
[the notebook target](/roadmap/notebook-target.md) and
[reader environments](/roadmap/reader-environments.md).
