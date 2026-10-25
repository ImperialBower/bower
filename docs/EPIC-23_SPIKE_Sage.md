# EPIC-23: Sage — ways to put checked mathematics in a book that is read three times (SPIKE)

## Summary

- **Builds:** a gallery, in the sample book, of seven ways to put SageMath
  into a bower book — from hand-typed formulas, through a Sage cell whose
  printed result `bower verify` checks and `--record` writes, to a cell the
  reader can edit on the page — each rendered to HTML, epub and PDF and
  scored on one card.
- **Why:** a bower book's code is checked against a real compiler, but every
  number in its prose is typed by hand. The probabilities essay
  (`docs/2_Probabilities_1_Table.md`) carries 990, 1,712,304 and ±0.6 points
  with nothing behind them. The poker books will carry hundreds of such
  numbers. "Controlled failing" for code should have a sibling for
  mathematics: a claim on the page that the build recomputes, and that fails
  the build when it stops being true.
- **Shape:** the kernel never sees a Sage cell. A ```` ```sage ```` fence with
  no directive is ordinary content to `bower-core` (`block.rs:107-111`), as
  EPIC-21's ```` ```bowery ```` fence is. The `bower` crate gains a `sage`
  module behind a default-on feature: it finds each cell and its
  ```` ```sage-out ```` result fence, runs the chapter's cells in one Sage
  process, judges the recording with the `[...]` elision `output="run"`
  already uses (`bower-core/src/capture.rs:195`), and hands `render::chapter`
  a replacement per fence per target. A result can be text, LaTeX that the
  page typesets, or a file under `src/figures/sage/` that is the figure.
- **Proves it:** an "Appendix: the arithmetic" in `hello-playbook` computes
  the short-SHA collision bound, the poker counts from the essay, and the
  Monte Carlo error curve, three ways each. Change a recorded number and
  `bower verify` fails naming the chapter and line; `--record` puts it back.
  `bower.lock` and every step SHA are unchanged. `make sage-check` is green on
  a path-filtered CI lane that has Sage installed.
- **Status:** Planned. Filed 25 October 2026 on `main` at `544dca3`. Nothing
  built. Sage is not installed on the authoring machine.

---

## Context

### What a bower book can check today, and what it cannot

A step's code is verified against a real compiler, and what a program prints
is recorded and checked: `output="run" run="…"` runs a command in the step's
tree (`bower/src/verify.rs:498-514`), normalises the text
(`bower-core/src/capture.rs:19-34`), and judges it against the fence with
`[...]` standing for lines that vary (`capture.rs:173`, `:195-255`).
`bower verify --record` rewrites a fence that is empty or has drifted
(`bower/src/record.rs:31-46`, `capture.rs:308-357`). That machinery is
cargo-shaped in places — `normalize` rules 4–7 drop cargo status lines, thread
ids and test timings — but rules 1–3 and 8 (CRLF, ANSI, path scrub, tidy) and
the elision are language-neutral.

Mathematics has none of this. No `book.toml` enables `mathjax-support` or
`mdbook-katex`; the only trace is the stock `{{#if mathjax_support}}` block in
`books/rust4failures/theme/index.hbs:51-54`, inactive. `bower/src` has no
`math`, `katex` or `mathjax`. The PDF pipeline runs pandoc to Typst
(`bower/src/publish.rs:1285-1310`) and the epub runs pandoc to epub
(`:944-966`); whether either carries `$…$` through is untested. A number in
prose is a number the author typed.

### The two patterns this spike stands on

**EPIC-18, figures.** The image link is the figure: every picture is a
markdown image under `src/figures/<method>/`, carried to every target by the
one path bower already has (`publish.rs:815-821`), with interaction layered
on in HTML by a script the book owns (`theme/figures.js:146-165`). Sources
live outside `src/`, outputs inside, both committed, and `make figures-check`
proves the committed outputs are what the sources make
(`books/hello-playbook/figures/compare.sh:14-25`). A path-filtered lane
(`.github/workflows/figures.yml`) runs the tools `make ayce` does not need.
The twelve criteria (`docs/EPIC-18_SPIKE_Figures.md:190-205`) and the rule
that an off-book method is a result, not an omission (`:223-227`), are reused
here.

**EPIC-21, the ```` ```bowery ```` block.** A fence with no directive stays
invisible to the kernel; the `bower` crate finds it with `render.rs`'s own
fence scan (`fence_info`, `bower/src/render.rs:309-311`), checks it before
rendering, and `render::chapter` substitutes a per-target replacement. The
preprocessor (`bower/src/mdbook_bower.rs:70`), `run_verify`
(`bower/src/main.rs:499`) and `run_publish` (`:967`) all call the finder right
after `resolve`. Without the feature the fence copies through, which is what
`make minimal` checks. A generated asset becomes a `RenderAsset`
(`publish.rs:486-493`) with bytes instead of a path. That design is Planned,
not shipped; this EPIC shares its `render::chapter` hook and lands whichever
of the two goes first.

### Why not a directive

The directive grammar describes changes to a repository tree and binds every
other block — outputs, exercises, play cells — to a step of a repo
(`bower-core/src/plan.rs:331-347`). An output block may only run under
`Pass | TestFail` (`directive.rs:158-163`). A Sage cell belongs to the
chapter, not to any repository: the sample book's repo is a Rust crate and
should not gain `.sage` files so that the appendix can count combinations.
One method here (S2) does exactly that, as a measurement of what works with
no bower change at all. The rest keep the kernel's zero-dependency boundary
(`make purity`) untouched.

### Sage, 25 October 2026

Not installed. `which sage` is empty; `python3` 3.13.7, `jupyter`, `typst`,
`mdbook` 0.4.52, `conda` and `docker` are present. The routes, from the
search done for this EPIC: `conda-forge` ships `sage` 10.9 for macOS arm64
(the installation guide's `conda create -n sage sage python=3.11`);
`passagemath` is a pip-installable fork with wheels for Python 3.11–3.14 on
macOS and Linux; the `sagemath/sagemath` Docker image runs `sage
script.sage` headless (on Apple silicon with `--platform linux/amd64`); the
`3-manifolds/Sage_macOS` app is a self-contained binary. Which one the
laptop and CI use is Phase 0's first measurement. Sage is GPLv3; it runs at
build time and nothing of it ships in a book.

SageMathCell (`sagecell.sagemath.org/static/embedded_sagecell.js`,
`sagecell.makeSagecell({inputLocation: ".sage"})`) turns a `<div
class="sage"><script type="text/x-sage">…</script></div>` into a cell the
reader edits and runs against their server, `@interact` included. It is
network at read time and a third party's uptime, which is why it is a method
to score, not the default.

### What this EPIC does not do

- **No change to `bower-core`.** The kernel never learns the word `sage`.
  The plan, the lock, every step SHA and `make purity` are unchanged, and a
  test asserts it.
- **No `--target ipynb`.** Spec § 15's notebook target and `notebook="play"`
  cells (`plan.rs:73-81`, bound but never rendered or executed by anything
  in `bower/`) stay as they are. S7 measures a Sage kernel off-book.
- **No Python play cells, no `lang` key.** `docs/bower-ideas.md` Part F
  question 1 stays open.
- **No self-hosted SageMathCell.** S6 uses the public server; hosting one
  is `DESIGN_Forges.md` territory.
- **No book but `hello-playbook`.** The poker books are why this matters;
  they are not a work item, an exit criterion, or a status row. Where a
  poker book would use a method, the appendix row says so in one line.
- **No typesetting engine of bower's own.** Math reaches the page through
  mdBook's MathJax switch and pandoc's math writers, whatever they turn out
  to do; S1 records what that is.

---

## Status

| Component | Status |
|---|---|
| Phase 0 — Sage on the laptop and in CI, `check-dependencies`, `sage.yml`, licence note | Planned |
| Phase 1 — S1 typed math on three targets, measured | Planned |
| Phase 2 — S2 the script is a step, measured in a throwaway book | Planned |
| Phase 3 — S3 `bower/src/sage.rs`: find, pair, run, judge, record | Planned |
| Phase 4 — S4 `latex` results and S5 `file` results | Planned |
| Phase 5 — S6 the live cell, `theme/sage.js` | Planned |
| Phase 6 — "Appendix: the arithmetic" in `hello-playbook` | Planned |
| Phase 7 — S7 off-book: a Sage kernel for the notebook target | Planned |
| Phase 8 — Scorecard, the call, BACKLOG and README | Planned |

---

## Goals

- Make a **number on the page** a thing the build **recomputes**, the way a
  step's code is a thing the build recompiles.
- Keep the **kernel pure**: Sage is an edge concern of the `bower` crate,
  behind a feature, found by the fence scan the edge already has.
- Reuse the **recording discipline** readers of EPIC-11 already know:
  empty fence, `--record` fills it, `[...]` elides what varies, drift fails
  `verify` with a chapter and a line.
- Draw a **computed figure** by the EPIC-18 rule: the image link is the
  figure, and the committed SVG is proven equal to what the cell makes.
- Let the HTML reader **edit and rerun** a cell without making epub, PDF,
  `file://` or script-off readers lose anything.
- Score every method on **one card**, and say which one a bower book should
  reach for first.

## Scope

### The Things

| Thing | What it is |
|---|---|
| **Cell** | A ```` ```sage ```` fence in a chapter, with no directive. Its code is Sage, preparsed (so `^` is power and `2/3` is a rational). |
| **Result** | The ```` ```sage-out ```` fence that follows a cell, with only blank lines between. Its info string names the kind: `sage-out` (text), `sage-out latex`, or `sage-out file=figures/sage/<name>.svg`. |
| **Session** | One Sage process per chapter. Cells run in document order and share state, so a later cell may use what an earlier one defined. |
| **Recording** | The result fence's body: what the cell printed, normalised, with `[...]` for lines that vary. Empty means not recorded yet. |
| **Runner** | The command that runs a session, from `[sage]` in `bower.toml`. Default `sage {file}`; a Docker form mounts `{dir}`. |
| **Verdict** | Per result: `Matches`, `NotRecorded`, `Drifted`, `TimedOut`, `CouldNotRun` — the `OutputResult` vocabulary (`verify.rs:79-102`). |

### The Business Requirements

- A cell with no result fence is an error with a chapter and a line
  (`SageResultMissing`). A result fence with no cell before it is an error
  (`SageResultOrphan`). An info string that is none of the three kinds is an
  error (`SageResultKind`).
- `bower verify` runs every session and judges every result. A `Drifted`,
  `NotRecorded`, `TimedOut` or `CouldNotRun` result counts into verify's exit
  status exactly as a drifted output does (`main.rs:499`, the count at the
  end of `run_verify`).
- `bower verify --record` fills empty result fences and rewrites drifted
  ones, through `capture::rewrite` (`capture.rs:308`). A fence whose `[...]`
  trim still matches is left alone (`record.rs:31-46`).
- A `latex` result is judged as text and rendered as display math. A `file`
  result is judged by bytes: the file the session wrote in its scratch
  directory must equal the committed file under `src/`; `--record` copies it
  in. The committed file is the figure, linked by an ordinary image.
- A cell that raises does not stop the session. The traceback's last line is
  its printed result, so "this raises" is recordable the way `compile_fail`
  output is. Exit status is not a claim (run-output design, decision 4).
- The runner is whitespace-split, no shell (decision 6). It is subject to
  the `[sage] timeout`, default the verifier's ten minutes
  (`verify.rs:303`).
- Nothing in the plan or the lock moves. `site_fingerprint`
  (`publish.rs:1027-1059`) already hashes the chapter text, every file under
  `src/`, and `theme/`, so a changed cell, a regenerated figure or an edited
  `sage.js` is a stale site without a change here.
- `make minimal` builds `bower` without the `sage` feature; then every
  `sage` and `sage-out` fence copies through as a code block.

### The seven methods

| | Method | Author writes | Sage runs | Checked by `verify` |
|---|---|---|---|---|
| **S1** | Typed math | `$…$` and `\[…\]` by hand | never | no |
| **S2** | The script is a step | a `.sage` file as a tree block, then `output="run" run="sage …"` | in the step's tree, by today's `run_program` | yes, today |
| **S3** | The checked cell | ```` ```sage ```` + ```` ```sage-out ```` | one session per chapter, by `sage.rs` | yes |
| **S4** | Computed typesetting | S3 with `sage-out latex`; the cell prints `latex(expr)` | as S3 | yes |
| **S5** | Sage draws the figure | S3 with `sage-out file=…`; the cell saves an SVG; an image link shows it | as S3 | yes, by bytes |
| **S6** | The live cell | S3 plus `theme/sage.js` | on sagecell.sagemath.org, when the reader presses Evaluate | the recording is, the edit is not |
| **S7** | The notebook | a `notebook="play"` cell with a Sage fence | a Sage Jupyter kernel in Docker | off-book |

### The criteria

EPIC-18's card, with three added for mathematics.

| # | Criterion | How measured |
|---|---|---|
| C2 | Network at read time | request log from `file://` and `localhost` |
| C3 | New build tools | names not in `bin/check-dependencies` today, and which tier |
| C4 | Script off | what the HTML page shows with JavaScript disabled |
| C5 | One source | can the number in prose and the number Sage computes drift? |
| C6 | Paper | what pandoc and Typst dropped, from a `check.sh` probe of the epub and PDF text |
| C7 | Truth | computed by Sage at build, or typed by the author? |
| C11 | Sample-book proof | can `hello-playbook` carry it without a poker engine? |
| C12 | Author effort | lines written for a *second* cell of the same kind, and minutes |
| C13 | Checked | does `bower verify` fail when the page and the computation disagree? |
| C14 | Editable | can the reader change the input and see a new output, and where? |
| C15 | Build cost | seconds added to `bower verify` for the appendix, on the laptop and in CI |

### Rules

- **The recording is the claim.** What the page shows is what the fence
  holds, and the fence is what Sage printed, or `[...]`. No method may
  render a number that is not in the chapter text.
- **One session per chapter, cells in order.** State carries forward. A cell
  that needs a clean slate says so in its own code.
- **Determinism is the author's.** A cell that samples calls
  `set_random_seed(…)` or elides with `[...]`. Sage's version is pinned in
  `[sage] version` and probed like the toolchain (`verify.rs:361-392`);
  a mismatch is `CouldNotRun` with the two versions named.
- **The image link is the figure** (EPIC-18). An S5 result is an SVG under
  `src/figures/sage/`, linked by markdown, carried by `book_assets`.
- **No method edits chapters 1–7, `bower-core`, the plan, or the lock.**
- **Off-book is a result, not an omission.** S7 is measured in
  `docs/spikes/sage/s7/` and gets its row, with the reason.

---

## Domain map

| Domain concept | Code construct | Status |
|---|---|---|
| A fence the kernel ignores | `bower-core/src/block.rs:107-111` | ✅ exists |
| Finding fences at the edge | `render.rs::fence_info` (`:309-311`) | ✅ exists |
| Cell, Result, kind | `sage::Cell`, `sage::Result`, `sage::Kind` | ❌ new |
| Session, Runner | `sage::Session`, `sage::Runner` | ❌ new |
| Normalise, elide, judge | `capture::normalize`, `ELISION`, `drift` | ✅ reuse |
| Record | `record::recordings`, `capture::rewrite` | ✅ reuse, generalised over a result source |
| Verdict | `verify::OutputResult` | ✅ reuse |
| Per-target replacement | `render::chapter(…, &Renders)` | 🟡 EPIC-21 designs it; whichever lands first |
| Computed figure proven equal | `figures/compare.sh` pattern | ✅ pattern; the check moves into `verify` for S5 |
| Typeset math on three targets | `mathjax-support`, pandoc `--mathml`, Typst math | ❌ unmeasured |
| Live cell | `theme/sage.js`, SageMathCell | ❌ new, book-owned |
| Sage in CI | `.github/workflows/sage.yml` | ❌ new, modelled on `figures.yml` |

---

## Design

### `bower.toml`

```toml
[sage]
# How a chapter's session is run. Whitespace-split, no shell. `{file}` is
# the generated driver, `{dir}` the scratch directory it sits in. Absent
# means the default below.
command = "sage {file}"
# A Docker form, for a machine with no Sage:
# command = "docker run --rm --platform linux/amd64 -v {dir}:/work -w /work sagemath/sagemath sage {file}"
# Probed with `sage --version` before any session; a mismatch is CouldNotRun.
version = "10.9"
# Seconds per session. Absent means the verifier's default, ten minutes.
timeout = 120
```

The table is top-level, not per repo: a cell has no repository. `BookConfig`
(`bower/src/config.rs`) gains `sage: Option<SageConfig>`. A book with no
`[sage]` table and no `sage` fences pays nothing; a book with fences and no
Sage on the path gets `CouldNotRun` on every result, naming the command.

### `bower/src/sage.rs` (feature `sage`, default on)

```rust
/// What a result fence claims to hold.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    Text,
    Latex,
    File { rel: String },   // relative to src/, e.g. "figures/sage/birthday.svg"
}

/// One ```sage fence and the ```sage-out fence that follows it.
pub struct Cell {
    pub chapter: String,      // src-relative chapter path
    pub line: usize,          // the sage fence's opening line, 1-based
    pub code: Vec<String>,
    pub result_line: usize,   // the sage-out fence's opening line
    pub kind: Kind,
    pub info: String,         // the author's info string, kept on rewrite
    pub recorded: Vec<String>,  // tidied; empty means not recorded
}

pub struct Problem { pub chapter: String, pub line: usize, pub problem: ProblemKind }
pub enum ProblemKind { ResultMissing, ResultOrphan, ResultKind(String), FileOutsideSrc(String) }

/// Every cell in the book, in reading order, or every problem.
pub struct Cells(pub Vec<Cell>);
impl Cells {
    pub fn find(chapters: &[(String, String)]) -> Result<Self, Vec<Problem>>;
    pub fn by_chapter(&self) -> Vec<(&str, Vec<&Cell>)>;
}

/// The driver script for one chapter: every cell, in order, each wrapped so
/// that a raising cell prints its traceback's last line and the next cell
/// still runs. Pure: text in, text out.
pub struct Session<'a> { pub chapter: &'a str, pub cells: Vec<&'a Cell> }
impl Session<'_> {
    pub const SENTINEL: &'static str = "\u{1e}bower-sage-cell ";
    pub fn driver(&self) -> String;
    /// Split one process's output back into per-cell outputs by sentinel.
    pub fn split(&self, output: &str) -> Vec<String>;
}

/// Runs sessions. The only part of this module that touches a process.
pub struct Runner { pub command: Vec<String>, pub timeout: Duration, pub version: Option<String> }
impl Runner {
    pub fn from_config(cfg: Option<&SageConfig>) -> Self;
    pub fn probe(&self) -> Result<String, String>;              // `sage --version`
    pub fn run(&self, session: &Session, scratch: &Path) -> Run; // Run { per_cell: Vec<String>, files: Vec<(String, Vec<u8>)>, timed_out: bool }
}

/// One result, judged.
pub struct Judged<'a> { pub cell: &'a Cell, pub result: OutputResult }
impl Cell {
    pub fn judge(&self, live: &str, files: &[(String, Vec<u8>)], src: &Path, scrub: &Scrub) -> OutputResult;
}

/// What `render::chapter` substitutes, per target. (chapter, line) -> String.
pub struct Renders(BTreeMap<(String, usize), String>);
impl Renders {
    pub fn for_target(cells: &Cells, target: Target) -> Self;
}
```

**The driver.** For each cell, in order:

```python
print("\x1ebower-sage-cell 3")
try:
    exec(preparse(r'''<cell code>'''), globals())
except Exception as e:
    print(type(e).__name__ + ": " + str(e))
```

`preparse` is Sage's own, so `2^10` and `1/3` mean what they mean at the
Sage prompt. `exec` into `globals()` is what carries state between cells.
Whether this is faithful to running the same lines in a `.sage` file is
Phase 3's first test, with the alternative — writing the cells as a plain
`.sage` file and inserting `print` sentinels between them, no wrapping — kept
if `exec` changes any semantics that matter.

**Judging.** `Text` and `Latex`: `capture::normalize` with the step scrub
built for the scratch directory (`verify.rs:164-190`), then `drift`. `File`:
the session ran with the scratch directory as its working directory; the
named file must exist there and equal `src/<rel>` byte for byte. Missing
is `NotRecorded`; different is `Drifted` with a one-line diff summary
(sizes and first differing offset), since `Drift` is line-shaped and an SVG
is not. `FileOutsideSrc` is refused at find time, by the same path rule
`traversal.rs` pins for `file=`.

**Recording.** `record::recordings` today takes `&[VerifyReport]` and
returns `Recording { chapter, directive_line, info, lines }`. It gains a
second source: a judged cell's `result_line` stands where the directive line
stood, and `capture::rewrite` is already keyed on a line and an info string.
A `File` recording is a byte copy into `src/<rel>`, not a fence rewrite, and
`--record` prints the path it wrote.

### Wiring

- `run_verify` (`main.rs:499`) calls `Cells::find` after `resolve`, prints
  every `Problem` and fails as the preprocessor does for EPIC-21; then, after
  the step sweep, runs one `Session` per chapter through the `Runner`,
  judges, and counts non-`Matches` verdicts into its exit status. Sessions
  run after steps, serially: Sage startup dominates and the pool
  (`verify.rs:538-584`) is shaped for trees.
- `mdbook_bower::preprocess` (`mdbook_bower.rs:70`) and `run_publish`
  (`main.rs:967`) call `Cells::find` and `Renders::for_target`, and pass the
  renders to `render::chapter`. They never run Sage: rendering shows the
  recording, which is the claim.
- `bower verify --list` (run-output design § 6.4) lists every cell as
  `sage <chapter>:<line> <kind>`.
- Without the feature, `Renders` is empty and the fences copy through.

### The rendered page

A `Text` cell, HTML:

```html
<pre><code class="language-python">n = 10^4
N(1 - exp(-n^2 / (2 * 16^7)))</code></pre>
<span class="sage-result"><sub>sage · cell 2 of 5 · appendix-arithmetic.md</sub></span>
<pre><code class="language-text">0.169887…</code></pre>
```

`language-python` is the nearest highlighter mdBook ships; the caption says
`sage`. A `Latex` cell renders its recording inside `\[ … \]` on its own
paragraph, so mdBook's MathJax (`mathjax-support = true` in `book.toml`,
added by Phase 1) and pandoc's math writers both see display math. A `File`
cell renders its code and caption only; the image link beside it is the
figure, exactly as EPIC-18's appendix does it. epub and PDF render the same
markdown with the caption as plain text.

### S6 — `theme/sage.js`, book-owned

```js
// books/hello-playbook/theme/sage.js — finds every .sage-cell on the page,
// adds one "Evaluate here" button per cell, and on the first press loads
// embedded_sagecell.js from sagecell.sagemath.org and calls
// sagecell.makeSagecell({ inputLocation: ".sage-live", evalButtonText: "Evaluate" }).
// Nothing loads until the reader asks; script off, file://, or a failed
// load leaves the recorded result exactly as rendered.
```

The page's recorded result stays above the live cell, so the reader can see
what the book claims and what their edit gives. This is spec § 17's posture:
bower injects nothing, the book owns the script, and `site_fingerprint`
already hashes `theme/` (`publish.rs:834-852`). The HTML render marks the
code block with `class="sage-cell"` and a `data-cell` index for the script to
find; that is the only thing bower does for S6.

### S7 — off-book

`docs/spikes/sage/s7/` reuses the `bower-jupyter` spike's Docker and
`nbconvert --execute` shape (`docs/spikes/bower-jupyter/bower-ipynb-poc/`)
with the `sagemath/sagemath` image's Jupyter kernel in place of the pkcore
wheel: one chapter, its cells as code cells, executed headless. It records
what a `.ipynb` target would need from the kernel (a `lang`-free play cell
whose fence is `sage`), and whether the Sage kernel in Docker is a thing CI
can run in under a minute. It does not touch `bower/`.

### The appendix

`books/hello-playbook/src/appendix-arithmetic.md`, listed after the figures
appendix in `SUMMARY.md`. Three computations, each shown by the methods that
can show it:

1. **Short SHAs.** Git shows seven hex digits. The chance two of *n* commits
   share one is the birthday bound, `1 - exp(-n^2 / (2 * 16^7))`. S1 types
   the formula; S3 prints it for *n* = 1,000 and 10,000; S4 prints
   `latex(solve(... == 1/2, n))` for the *n* at which it reaches one half;
   S5 plots it from 0 to 50,000; S6 lets the reader try their own repo's
   count. This is the one computation the book itself has a stake in:
   `bower` writes a tag per step, and the generated repo grows one commit
   per step forever.
2. **The poker counts.** `binomial(52, 2)` = 1,326 hands, `binomial(48, 5)`
   = 1,712,304 heads-up preflop boards, and the 990 runouts of a flop with
   two known hands, from `docs/2_Probabilities_1_Table.md`. S3 only. Not
   about Rust; here because these are the numbers the poker books will carry
   and the essay typed by hand.
3. **Monte Carlo error.** The standard error of an equity estimate near
   one half, `sqrt(p (1 - p) / n)`, for *n* = 25,000; S3 prints it, S5 plots
   `1 / sqrt(n)` against the essay's 0.32 and 0.7 points. A seeded
   `random()` sample with `[...]` for the sampled lines shows the elision.

Each section ends with its scorecard row; the card is at the end, as in the
figures appendix (`appendix-figures.md:1-25`).

---

## Work Items

### Phase 0 — Sage on the laptop and in CI

- [ ] **0a.** Install Sage one way and record the way, the version, and the
  time to `sage -c 'print(1)'` cold and warm, in
  `docs/spikes/sage/INSTALL.md`. Candidates in order: conda-forge `sage`
  10.9; `passagemath-standard` in a venv; the `sagemath/sagemath` image.
  The first that runs `preparse` and `plot(...).save("x.svg")` wins.
- [ ] **0b.** `bin/check-dependencies`: add `sage` to the `optional` tier
  (`:18-25`) with the install hint from 0a and the note "make sage-check".
- [ ] **0c.** `.github/workflows/sage.yml`, modelled on `figures.yml`
  (path-filtered on `books/hello-playbook/src/appendix-arithmetic.md`,
  `books/hello-playbook/src/figures/sage/**`, `books/hello-playbook/theme/sage.*`,
  `bower/src/sage.rs`, the workflow, `Makefile`): installs Sage the 0a way,
  runs `make sage-check`. Record the job's wall time in the scorecard (C15).
- [ ] **0d.** `Makefile`: `sage-check` (`bower verify` on the sample book,
  which runs the sessions once Phase 3 lands; until then, the 0a probe) and
  `sage-record` (`bower verify --record`). Document both in `make help`.
- [ ] **0e.** One paragraph in `README.md` § The invariants, pending Phase 8:
  "A number the book computes is a number the build recomputes."
- [ ] **0f.** Licence note in the appendix's credits: Sage is GPLv3 and runs
  at build; SageMathCell's script is loaded from its server by the reader's
  choice; neither ships in the book.

### Phase 1 — S1, typed math on three targets

- [ ] **1a.** `books/hello-playbook/book.toml`: `[output.html] mathjax-support = true`.
  Record what mdBook's MathJax renders for `\( \)` and `\[ \]`, and whether
  `$…$` is left alone (mdBook's rule), in the appendix.
- [ ] **1b.** `bower publish --target epub` and `--target pdf` on a chapter
  with `\[ … \]`: record what pandoc's epub writer emits (MathML, or an
  image, or the raw TeX) and what Typst shows. If pandoc needs `--mathml`
  for the epub, add it to `PandocRenderer` (`publish.rs:944-966`) and test
  that an epub without math is byte-identical before and after.
- [ ] **1c.** `docs/spikes/sage/check.sh`: the EPIC-18 probe, generalised —
  extract the epub's and the PDF's text and grep for each expected number
  and formula fragment. This is C6 for every later method.
- [ ] **1d.** Test: `bower/tests/publish.rs` gains
  `render_plan__math_reaches_epub_and_pdf_markdown` (pandoc-gated,
  `#[ignore]` like its neighbours).

### Phase 2 — S2, the script is a step, measured

- [ ] **2a.** A throwaway book in `bower/tests/sage.rs`, in the shape of
  `run_outputs.rs:74-206`: one step that creates `birthday.sage`, one
  `output="run" run="sage birthday.sage"` block. Gated on `sage` on the path
  (`#[ignore]` with a one-line reason, run by `make sage-check`).
- [ ] **2b.** Record in the scorecard what it costs: the generated repo gains
  a `.sage` file (C11: "yes, but the repo is no longer only a crate"), the
  cell code is shown as a file, `step_env` (`verify.rs:773-791`) sets cargo
  variables Sage ignores, and the run is gated on the step's verdict being
  `Upheld`. No bower change.

### Phase 3 — S3, the checked cell

- [ ] **3a.** `bower/Cargo.toml`: feature `sage`, in `default`. No new
  dependency. `make minimal` stays `--no-default-features`.
- [ ] **3b.** `sage::Cells::find` over `render.rs`'s `fence_info`, with the
  three problems. Tests: `find__pairs_a_cell_with_the_fence_after_it`,
  `find__blank_lines_between_are_allowed_prose_is_not`,
  `find__a_cell_without_a_result_is_ResultMissing`,
  `find__a_result_without_a_cell_is_ResultOrphan`,
  `find__an_unknown_kind_is_ResultKind`,
  `find__a_file_outside_src_is_refused`.
- [ ] **3c.** `sage::Session::driver` and `split`. Tests:
  `driver__wraps_each_cell_and_prints_its_sentinel`,
  `split__returns_one_output_per_cell_in_order`,
  `split__a_cell_that_printed_nothing_is_empty_not_missing`. Then the
  fidelity test against a real Sage, `#[ignore]`d: the same three lines as a
  `.sage` file and as a driver print the same text, for `^`, `1/3`, and a
  name defined in an earlier cell.
- [ ] **3d.** `sage::Runner::run` on the pattern of `verify::run`
  (`:796-882`): whitespace-split, own process group, poll, kill on timeout;
  working directory is the scratch directory; `{file}` and `{dir}`
  substituted. `probe` compares `sage --version` with `[sage] version`.
- [ ] **3e.** `Cell::judge` for `Text`: `normalize` + `drift`. Tests reuse
  `bower-testkit`'s textures shape: a recording with `[...]` matches a live
  run with varying middle lines; a changed digit is `Drifted` with the line.
- [ ] **3f.** `run_verify` wiring and exit status; `--record` through
  `record::recordings` generalised, and `--list`. Integration test in
  `bower/tests/sage.rs` (gated): a book with one cell and an empty result
  fence is `NotRecorded`; `--record` fills it; a second `verify` is
  `Matches`; editing the number is `Drifted` naming chapter and line.
- [ ] **3g.** `render::chapter` with `&Renders`, HTML/epub/pdf forms as in
  § Design; `bower/tests/preprocessor.rs` gains
  `sage_cell_renders_code_caption_and_recording`.
- [ ] **3h.** The invariant test: `bower plan` on the sample book before and
  after the appendix is added is byte-identical, and `make purity` is green.
  (`bower-core` has no diff in this EPIC; `git diff --stat bower-core` is the
  proof, in Verification.)

### Phase 4 — S4 and S5

- [ ] **4a.** `Kind::Latex`: rendered inside `\[ … \]`; judged as text.
  Test: a recording of `latex(sqrt(2))` renders to `\[\sqrt{2}\]` in all
  three target markdowns.
- [ ] **4b.** `Kind::File`: judged by bytes against `src/<rel>`; `--record`
  copies. Tests: `judge__file_missing_in_scratch_is_NotRecorded`,
  `judge__file_differs_is_Drifted_with_sizes`,
  `record__file_is_copied_under_src`.
- [ ] **4c.** SVG determinism, measured: does `plot(...).save("x.svg")`
  write a date or random ids (matplotlib does by default)? If so, the
  appendix cell passes whatever Sage's `save` accepts to suppress them, and
  the scorecard records the lines it cost (C12). If nothing suppresses
  them, `File` results gain a normalisation step for the SVG `<metadata>`
  block and `id="…"` attributes, listed in Design before it is written.
- [ ] **4d.** `publish.rs`: nothing. The file is under `src/`, so
  `book_assets` (`:815-821`) carries it, `rebase_asset_links` (`:569`)
  rebases the link, and `site_fingerprint` hashes it. Test that this is so:
  `book_assets__lists_sage_figures` beside `:2325`.

### Phase 5 — S6, the live cell

- [ ] **5a.** `theme/sage.js` and `theme/sage.css` in `hello-playbook`,
  added to `book.toml`'s `additional-js` / `additional-css`. Nothing is
  fetched until the reader presses the button; with the fetch failed, the
  button says so and the page is unchanged.
- [ ] **5b.** The HTML render adds `class="sage-cell" data-cell="N"` to the
  code block (3g). That is the whole of bower's part.
- [ ] **5c.** Measure C2 from `file://` (the script loads from a third
  party; record whether the browser allows it from `file://`), C4, C14, and
  the bytes loaded on the first press (C1).
- [ ] **5d.** `make table-shot`-style proof is out of scope; a Playwright
  check is EPIC-20's tooling and not reused here. The measurement is by hand
  and recorded in the appendix with the date.

### Phase 6 — The appendix

- [ ] **6a.** `appendix-arithmetic.md` with the three computations and
  every method's section, listed in `SUMMARY.md` after the figures appendix.
  `make plan` shows no lock change.
- [ ] **6b.** `bower verify --record` on the sample book fills every result;
  commit the recordings and `src/figures/sage/*.svg`.
- [ ] **6c.** `make book`, `make epub`, `make pdf`, then `check.sh` (1c):
  every expected number is in the epub and PDF text; the figures are
  present. Record C6.
- [ ] **6d.** The scorecard rows, with C12 measured by writing the second
  cell of each kind and timing it.

### Phase 7 — S7, off-book

- [ ] **7a.** `docs/spikes/sage/s7/`: the appendix's cells as a notebook
  against the `sagemath/sagemath` kernel, executed with `nbconvert
  --execute` in Docker, as the jupyter spike does. Record image size, cold
  start, and run time.
- [ ] **7b.** One paragraph in the appendix's S7 row: what `--target ipynb`
  would need from the kernel for a Sage fence (nothing: `PlayCell.info`
  already carries the fence language, `plan.rs:73-81`), and what it would
  need from the edge.

### Phase 8 — Scorecard and the call

- [ ] **8a.** The full card in the appendix and in this EPIC
  (§ Scorecard), fifteen criteria by seven methods.
- [ ] **8b.** The recommendation, in the form EPIC-18 used: which method the
  sample book keeps, which the poker books should reach for, and what moves
  from this spike into a Sage EPIC proper (the `Renders` hook shared with
  EPIC-21, the `File` normalisation if 4c needed it, the notebook kernel).
- [ ] **8c.** `BACKLOG.md` § Next up gains the row; `README.md` gains the
  invariant (0e) and `sage` in the dependency list.

---

## Test Plan

- `find__*` (3b) — the pairing rules and the three problems, with chapter
  and line.
- `driver__*`, `split__*` (3c) — the driver is a pure function of the cells
  and the split is its inverse over the sentinel.
- `driver_matches_a_plain_sage_file` (3c, gated) — the `exec(preparse(…))`
  wrapper does not change what Sage prints.
- `judge__*` (3e, 4b) — `Matches` / `NotRecorded` / `Drifted` for text and
  for bytes; `[...]` works for a Sage result exactly as for a cargo one.
- `bower/tests/sage.rs` (3f, gated on `sage`) — the hero's journey:
  unrecorded → recorded → matches → drifted, with the exit status and the
  message at each step; the timeout; no shell (`run_outputs.rs:187`'s test,
  repeated for a session).
- `sage_cell_renders_code_caption_and_recording` (3g) — the preprocessor's
  HTML; `render_plan__sage_fences_copy_through_without_the_feature`.
- `render_plan__math_reaches_epub_and_pdf_markdown` (1d, pandoc-gated).
- `book_assets__lists_sage_figures` (4d).
- `plan_is_unchanged_by_the_appendix` (3h) — the lock text before and after.
- `bower-testkit`: nothing. The kernel is untouched, and the corpus proves
  the kernel.

## Key Files

| File | Role |
|---|---|
| `bower/src/sage.rs` | new: `Kind`, `Cell`, `Cells`, `Session`, `Runner`, `Renders`, judging |
| `bower/src/config.rs` | `[sage]` table → `SageConfig { command, version, timeout }` |
| `bower/src/main.rs` | `run_verify` (`:499`), `record_outputs` (`:361`), `run_publish` (`:967`) call the finder and the runner |
| `bower/src/mdbook_bower.rs` | `preprocess` (`:70`) passes renders to `render::chapter` |
| `bower/src/render.rs` | `chapter` gains `&Renders`; `fence_info` (`:309`) reused |
| `bower/src/record.rs` | `recordings` (`:31`) gains the cell source |
| `bower/src/publish.rs` | 1b only: `--mathml` for the epub if measured necessary |
| `bower/Cargo.toml` | feature `sage` in `default` |
| `books/hello-playbook/src/appendix-arithmetic.md` | the proof |
| `books/hello-playbook/src/figures/sage/*.svg` | S5 outputs, committed |
| `books/hello-playbook/theme/sage.js`, `sage.css` | S6, book-owned |
| `books/hello-playbook/book.toml` | `mathjax-support`, the theme files |
| `books/hello-playbook/bower.toml` | `[sage]` |
| `bin/check-dependencies` | `sage`, optional tier |
| `.github/workflows/sage.yml` | the lane |
| `Makefile` | `sage-check`, `sage-record` |
| `docs/spikes/sage/` | `INSTALL.md`, `check.sh`, `s7/` |

## Reuse (do NOT recreate)

- `bower-core/src/capture.rs:19-34` `normalize`, `:173` `ELISION`,
  `:195-255` `drift`, `:308-357` `rewrite`, `:363` `tidy` — the whole
  recording discipline. A Sage result is an output with a different source.
- `bower/src/verify.rs:79-102` `OutputResult` — the verdict vocabulary;
  `:164-190` `scrub_for`; `:796-882` `run` — the process model to copy for
  `Runner::run` (or to generalise over a working directory, if small).
- `bower/src/record.rs:31-53` — recording selection and application.
- `bower/src/render.rs:309-311` `fence_info`, `:167-200` `push_header`,
  `:476-507` `output_caption` — the fence scan and the caption shape.
- `bower/src/publish.rs:815-821` `book_assets`, `:569` `rebase_asset_links`,
  `:1027-1059` `site_fingerprint` — carry and fingerprint the SVGs for free.
- `bower/tests/run_outputs.rs:74-206` — the throwaway-book test shape.
- `books/hello-playbook/figures/compare.sh`, `.github/workflows/figures.yml`
  — the proof-by-regeneration pattern and the path-filtered lane.
- `docs/spikes/bower-jupyter/bower-ipynb-poc/` — Docker + `nbconvert
  --execute`, for S7.
- EPIC-21's `Renders` and `render::chapter` hook — shared; do not write two.

## Compatibility

- **Preserves** `bower-core`'s public API and zero dependencies; every plan,
  lock and step SHA of every book; `bower.toml` files without `[sage]`;
  `make minimal`; the epub and PDF of a book with no math (1b asserts
  byte-identity if `--mathml` is added).
- **Adds** `sage` / `sage-out` fences with a meaning in the `bower` crate
  only; `[sage]` in `bower.toml`; one optional tool; one CI lane.
- **Breaks** nothing. A book that already has a ```` ```sage ```` fence for
  display gains a `ResultMissing` error on the next `verify`; none exists in
  this repo's three books.

## Dependencies

- **Blocks:** a Sage EPIC proper (the call in 8b); the poker books'
  arithmetic; `--target ipynb` for Sage fences (S7's findings).
- **Built on:** EPIC-11 (recordings, `normalize`, `[...]`); the run-output
  design (`output="run"`, decisions 4, 6, 7); EPIC-18 (the figure rule,
  `compare.sh`, the lane, the card); EPIC-19 (`theme/` in the fingerprint).
- **Related:** EPIC-21 (the shared `Renders` hook; whichever lands first
  carries it); EPIC-13 (an exercise whose answer is a number is a cell with
  a hidden recording — not here); spec § 15 and § 17; `docs/bower-ideas.md`
  Part F question 1 (play-cell language).

## Verification

```bash
make ayce                                    # unchanged gates: purity, minimal, plan, lint, docs
git diff --stat main -- bower-core           # must be empty
cargo run -q -p bower -- --book books/hello-playbook plan | diff - <(git show main:books/hello-playbook/bower.lock)  # unchanged lock
make sage-check                              # bower verify: every cell Matches
cargo test -p bower --test sage -- --ignored # the gated hero's journey, with sage on PATH
make book epub pdf && docs/spikes/sage/check.sh books/hello-playbook   # C6: numbers and figures on paper
sed -i '' 's/1,712,304/1,712,305/' books/hello-playbook/src/appendix-arithmetic.md && make sage-check; git checkout -- books/hello-playbook/src/appendix-arithmetic.md  # must fail, naming the line
```

Exit criteria:

1. Every result fence in the appendix is `Matches`; one changed digit makes
   `bower verify` fail naming the chapter and line, and `--record` restores
   it.
2. `bower-core` has no diff; `bower.lock` and every step SHA are unchanged;
   `make purity` and `make minimal` are green.
3. Each of the three computations is shown by its methods in HTML, epub and
   PDF, and `check.sh` finds every expected number on paper.
4. The scorecard has fifteen criteria by seven methods, each cell a
   measurement with a date, and § Scorecard below carries the call.
5. `sage.yml` is green on the PR; `make ayce` needs no Sage.

---

## Scorecard

Filled by Phase 8. Until then every cell is a measurement not yet taken.

| | S1 typed | S2 step | S3 cell | S4 latex | S5 figure | S6 live | S7 notebook |
|---|---|---|---|---|---|---|---|
| C2 Network at read | | | | | | | |
| C3 New tools | | | | | | | |
| C4 Script off | | | | | | | |
| C5 One source | | | | | | | |
| C6 Paper | | | | | | | |
| C7 Truth | | | | | | | |
| C11 Sample-book | | | | | | | |
| C12 Author effort | | | | | | | |
| C13 Checked | | | | | | | |
| C14 Editable | | | | | | | |
| C15 Build cost | | | | | | | |

## Open questions

1. **One session per chapter, or per cell?** Per chapter is cheaper (Sage
   starts in seconds) and lets cells build on each other; per cell is
   independent and parallel. Phase 0's startup measurement decides whether
   the cost of per-cell is bearable; the design assumes per chapter.
2. **Is `exec(preparse(…))` faithful?** 3c measures. If not, the driver is
   a plain `.sage` file with sentinel prints, and a raising cell ends the
   session (later cells `NotRecorded`), which is honest if less kind.
3. **Does pandoc carry display math to the epub and to Typst unaided?**
   1b measures. The design assumes `--mathml` for the epub and native math
   for Typst.
4. **SVG determinism.** 4c measures what `save` writes. A normalisation
   step is the fallback, and would be the first place a `File` result is
   judged by anything but bytes.
5. **Version drift.** Sage 10.9 today; a recording of a float may change
   under 10.10. Is `[sage] version` a hard pin (`CouldNotRun`) or a warning
   with the two versions named? The design says hard pin, as `toolchain` is.
6. **`sage` on CI.** conda-forge install time, the Docker image's pull
   size (and `linux/amd64` on an arm runner), or a cached environment: 0c
   records the lane's wall time and the card carries it (C15).
7. **Where the result lives.** In the chapter, as a fence (this design), or
   in a sidecar file the fence names? A fence keeps the claim on the page
   and in the diff; a sidecar keeps a 200-line table out of the chapter.
   Decide after 6b shows how big the appendix's recordings are.
8. **Should an exercise answer be a cell?** EPIC-13's `reveal="never"` and
   a cell whose recording is hidden are the same shape. Not here; noted for
   the Sage EPIC proper.
