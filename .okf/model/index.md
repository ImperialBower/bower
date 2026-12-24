# The domain model

The vocabulary Bower thinks in. These are the pure concepts the
[kernel](/architecture/domain-kernel.md) computes over — no git, no filesystem,
no renderers.

# Input

* [Book source](book.md) - chapters in reading order, book part marks, a block library, and assets — everything the kernel is allowed to see.
* [The bower directive](directive.md) - the HTML comment that binds a fenced block to a file in a target repository.

# Resolution

* [Step](step.md) - one commit-to-be in one repo, grouping one or more blocks.
* [Ordering](ordering.md) - document order by default, bent by `after=`, cycles refused.
* [Plan](plan.md) - the fully-resolved, ordered list of steps — a pure value.
* [Tree state](tree-state.md) - the complete file tree after a step, deterministic by construction.

# What the reader sees

* [Assembly — fragments vs. full files](assembly.md) - hidden lines and named regions, the two ways one block is both fragment and whole file.
* [Display markers and elision](display-markers.md) - which spans render, and the one rule where HTML and epub/PDF differ.
* [Exercise](exercise.md) - a step as a place to stop reading and start typing.
* [Fence parts — one write, several fences](parts.md) - `part="name"` splits one block across fences with prose between; one write, one step, unchanged SHAs.
* [Captured output](captured-output.md) - what `check`, `verify`, or the block's own `run=` program printed at a step, recorded in the book and checked on every verify.
* [REPL transcript](repl.md) - a session with the step's own program: checked by verify, a live prompt in HTML.
* [Back matter](back-matter.md) - `index=` places a generated failure, step, or file index; the rows are a pure fold over the plan.
* [Section media](media.md) - the author's recordings, bound to sections and steps by a sheet, with staleness when the text moves on.
* [Play cell](play-cell.md) - a live Python cell bound to a step, for the notebook target.
* [Branch](branch.md) - a line of history the fold keeps a tree for, forked from main and merged back with a real two-parent commit.
* [The step manifest](manifest.md) - `.bower/steps`: per step its tag, claim, line, URL, exercise, and the given/yours/mixed split a hands-on reader meets.
* [Pull request](pull-request.md) - a plan value first, a forge artifact second: a branch's declared PR, deterministic in the repo whether or not a forge is involved.

# When it goes wrong

* [Expectation — controlled failure as an executable claim](expectation.md) - `pass`, `compile_fail`, `test_fail`, `none`.
* [Errors — located and collected](errors.md) - 72 variants, each carrying its chapter and line.
