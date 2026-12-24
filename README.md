# Bower

[![CI](https://github.com/ImperialBower/bower/actions/workflows/ci.yml/badge.svg)](https://github.com/ImperialBower/bower/actions/workflows/ci.yml)
[![slow](https://github.com/ImperialBower/bower/actions/workflows/slow.yml/badge.svg)](https://github.com/ImperialBower/bower/actions/workflows/slow.yml)
[![AI-BOM](https://img.shields.io/badge/AI--BOM-declared-8A2BE2)](AI-BOM.md)

| Book | Source | Repo | Site |
|---|---|---|---|
| *Hello, Playbook* | [`books/hello-playbook`](books/hello-playbook) | [abstecker/hello-playbook](https://github.com/abstecker/hello-playbook) | [read](https://abstecker.github.io/hello-playbook) |
| *Rust for Failures* | [`books/rust4failures`](books/rust4failures) | [abstecker/rust4failures](https://github.com/abstecker/rust4failures) | [read](https://abstecker.github.io/rust4failures) |
| *Hell in a Cell: Rust Edition* | [`books/hellbook`](books/hellbook) | [abstecker/hellbook](https://github.com/abstecker/hellbook) | [read](https://abstecker.github.io/hellbook) |

**Book-driven repository generation and publishing.**

In euchre, the right bower is the card that controls the game. Here the book is
the right bower: annotated code blocks in the book's markdown are the single
source of truth. Bower turns them into deterministic, replayable git
repositories — one commit per teaching step, linked in both directions between
page and code.

This workspace is **Phases 1 to 4** of the [design spec](https://github.com/ImperialBower)
(`bower-spec.md`, Draft 0.2): the kernel, its testkit, replay, verification, the
`mdbook-bower` preprocessor, `status`, and `push`. Phase 5 — migration — is
under way: *Rust for Failures* lives in `books/rust4failures/`, one chapter
so far, and publishes to `abstecker/rust4failures`.

## Crates

| Crate | What it is |
|---|---|
| `bower-core` | The domain kernel. Parses `<!-- bower … -->` directives out of chapter markdown, groups blocks into steps, orders them (document order, bent by `after=`), folds each step into a complete `TreeState`, computes display spans and line-anchored ranges, binds `notebook="play"` cells to their steps, and reports every error in one located pass. Zero dependencies; no I/O or serialization in the public API. |
| `bower` | The CLI. Reads `bower.toml` and the book's `SUMMARY.md`, resolves the plan through the kernel, and replays it into a git repository with `gix` — one commit per step, annotated tags, commit trailers pointing back at the chapter, and a generated `STEPS.md`. Verifies each step's declared `expect` against a real compiler and reports drift between book, lock, and built repo. Two runs of an unchanged book produce identical SHAs. |
| `mdbook-bower` | The mdBook preprocessor, a second binary in the same crate behind the `preprocessor` feature. Strips directives, applies display markers, injects `#step-<id>` anchors, and adds a footer linking each block to its exact lines in the generated repository. A directive naming an unknown repo fails `mdbook build`. A ```` ```bowery ```` fence (the `tables` feature, EPIC-21) becomes a live `<bowery-table>` after its config passes pkcore's and bowery's rules; a false one fails the build with its chapter and line. |
| `bower-follow` | The reader's CLI (EPIC-14). Reads `.bower/steps` off a generated repo's `main` and walks a reader through it on a `follow` branch: `start [<url>] [--from <step>]`, `where`, `diff`, `next` (`--hands-on` to write your own half of a step), and `check` — the book's own verifier on the reader's tree, through the same kernel verdict `bower verify` uses; on an exercise it judges the answer, and `next` accepts a passing tree as yours. Shells out to the reader's own `git`, and depends on `bower-core` alone — `make follow-light` holds it there. |
| `bower-testkit` | The controllability half, per the kernel-testkit pattern: a fixture corpus covering every op, mechanism, and error variant; proptest generators over arbitrary valid books; and a state coverage report over (op × expect × mechanism). |

## The invariants (proven in the test suites)

- **Determinism** — equal book in, byte-identical plan out.
- **Line-map exactness** — every displayed span's `LineRange` covers exactly
  that span's text in the materialized tree.
- **Errors, not surprises** — every broken fixture produces its named error,
  with chapter and line attached.
- **Full state coverage** — the corpus exercises every op, expectation, and
  mechanism, and the report proves it.
- **Replay determinism** — two `bower build` runs of an unchanged book produce
  identical SHAs, and a replay over a dirty directory matches one over an empty
  directory (`bower/tests/determinism.rs`).
- **Declared failures really fail** — `expect="compile_fail"` does not compile;
  `expect="test_fail"` compiles but fails its tests. An untrue expectation fails
  the build, naming chapter and line (`bower/tests/verification.rs`).
- **Drift is visible** — edit a chapter, delete a file, or drop a tag, and
  `bower status` names exactly what changed (`bower/tests/status.rs`).
- **The page links to the code, by line** — every rendered block's footer names
  its file and line range at a tag, and those are the lines the reader just saw
  (`bower/tests/preprocessor.rs`).
- **Every target shows the same thing** — html, epub, and PDF render identically
  except for how an elided span is shown (`bower/tests/publish.rs`).
- **The PDF is reproducible** — two runs of an unchanged book produce identical
  bytes (`pdf_is_byte_identical_across_runs`).
- **A stale site is visible** — edit one paragraph and `bower status` reports
  the rendered book out of date, even when plan, lock, and repo are unchanged
  (`bower/tests/site.rs`).
- **Branches and merges** — `branch=`, `from=`, `merge=`, and `pr=` put steps
  on a branch, merge it with a real two-parent commit, and declare a pull
  request; the abandoned experiment stays in the repository as a branch the
  reader can check out.

## Quick tour

````rust
use bower_core::prelude::*;

let book = BookSource::from_chapters(vec![Chapter::new(
    "ch01.md",
    r#"# Hello

<!-- bower repo="failures" file="src/lib.rs" -->
```rust
pub fn hello() {}
```
"#,
)]);
let catalog = RepoCatalog::from_names(&["failures"]);
let plan = plan(&book, &catalog)?;

let step = &plan.repo("failures").unwrap().steps[0];
assert_eq!(step.tag(), "step-001-ch01-hello");
assert_eq!(step.tree.text("src/lib.rs").unwrap(), "pub fn hello() {}\n");
````

## Developing

```
make ayce      # clean, fmt, build, test, lint, security-scan, docs
make help      # every target, self-documented
make slow      # the #[ignore]d lanes; the sandbox's need podman and `make sandbox-image`
make book      # render the sample book with the preprocessor
```

`make ayce` is the whole gate and the default target. `lint` also asserts the
kernel's purity (`cargo tree -p bower-core -e normal` must print one line) and
that `bower-follow` depends on `bower-core` alone (`make follow-light`), and
`build` also compiles the CLI with `--no-default-features` — both invariants run
on every sweep without changing `ayce`'s prerequisites. If that purity line ever
grows a second row, something crossed a boundary it should not have.

## Building the sample book's repo

```
cargo run -p bower -- --book books/hello-playbook plan
cargo run -p bower -- --book books/hello-playbook build -o /tmp/hello-playbook
cargo run -p bower -- --book books/hello-playbook verify
cargo run -p bower -- --book books/hello-playbook status -o /tmp/hello-playbook
cargo run -p bower -- --book books/hello-playbook push   -o /tmp/hello-playbook
cargo run -p bower -- --book books/hello-playbook publish --target epub -o published
```

`verify` writes each step's tree to a scratch directory and runs the repo's
`check` and `verify` commands against it, comparing what happens to what the
book claimed. It never touches git, so it works before `build` has ever run. The
scratch directory lives outside the book — under the system temp directory by
default, never the book's `target/` — because most Rust books are themselves
cargo workspaces, and cargo refuses to build a package written inside one. When
that happens `verify` says so by name instead of reporting every true claim as
false.

**`verify` and `publish` run the book's code. Only run them on a book you
trust.** The commands come from the book itself: `bower.toml`'s `check` and
`verify`, and each REPL transcript's command. bower splits each one on
whitespace and runs it directly, never through a shell, so a step's text cannot
turn into extra commands. But the program a command names runs with your
permissions, and so does whatever it starts. `cargo test` alone runs every
`build.rs` and test in the step's tree. That is what the book is for, the same
as `make` runs a `Makefile`.

To verify a book from someone else, add `--runner sandbox` (or set
`BOWER_RUNNER=sandbox`). Each command then runs in a container with no network
and none of your files. It needs [podman](https://podman.io), or docker, and an
image you build once with `make sandbox-image`. `publish` has no sandbox:
render such a book in a throwaway VM. [`SECURITY.md`](SECURITY.md) says what
each runner allows.

On either runner, bower limits what a book's command can see. It starts with an
empty environment plus `PATH`, `HOME`, `USER`, `LANG`, `LC_*`, `TERM`,
`TMPDIR`, `RUSTUP_HOME` and `CARGO_HOME`. A token or password in your shell
does not reach it. A book that needs one of your variables names it in
`bower.toml`, as `env = ["DATABASE_URL"]` under its `[repos.X]`: a name, never
a value. `bower push` runs `git push` with hooks turned off, so a hook in the
output repository never runs, and it refuses an output repository whose
`.git/config` sets anything `git init` does not, such as a `core.sshCommand`
or a `url.*.insteadOf`. `bower build` makes a fresh one.

`status` answers the question between the other commands: what here is out of
date? It compares the book against `bower.lock` and against a previously built
repository, names the steps, tags, and files that drifted, and exits non-zero if
any did. An unplanned book and an unbuilt repo are reported as such and are
**not** drift, so it is safe in CI on a fresh checkout.

`push` publishes a built repository — **and its rendered site** — to the `github`
remote its `bower.toml` declares. A book that names a `site_branch` ships its
HTML there in the same command, so code and pages cannot drift apart. It
**reports and changes nothing** unless given `--execute`, and it refuses to
force-push over any repository that does not carry Bower's own `STEPS.md` marker
naming this book. **There is no override** — no flag, no environment variable,
no config key. To adopt an existing repository, push a `STEPS.md` to it by hand
first.

The whole sequence has a name:

```
make ship-hello           # build, verify, render, and report what a push would do
make ship-hello-execute   # the same, then actually push
```

Two targets rather than one flag, so `--execute` is written down in exactly one
place.

### Reporting on the published branches

```
make sandbox-image        # once per bower version; needs podman or docker
make branch-report-hello
```

`bower branch-report` fetches every branch and tag of a book's `github` remote,
runs the book's `check` and `verify` on each, and writes `BRANCH_REPORT.md`.
Whoever can push to that remote chose the code, so each ref runs in the
sandbox: **podman (or docker) and the image from `make sandbox-image` are
required**, and without them the command refuses. On macOS, podman also needs
its VM: `podman machine init` once, then `podman machine start`.
`--run-fetched-code` runs the refs on your machine instead; pass it only for a
remote whose every writer you trust.

### Releases

A book that declares an edition ships its downloads with it:

```toml
[book]
version = "0.1.0"          # the edition; absent means no releases

[repos.hello-playbook]
assets = "published"       # book-relative; where the epub and PDF are rendered
```

`push` then hangs a GitHub release off `v0.1.0` and attaches every `.pdf` and
`.epub` directly inside that directory — not recursively, since the render's own
scratch folders live under the same roof. Re-shipping the same edition replaces
the files rather than failing, which is safe because both artifacts are
byte-reproducible.

Half-configured is an error, not a silence. `assets` without a `version`, or an
`assets` directory holding neither format, refuses the push and says which.

The release is decided locally and published last, after the repository and the
site are really there — a release pointing at an unfetchable tag is worse than
no release.

## Rendering the book

```
make book      # HTML, via mdBook
make epub      # epub, via pandoc
make pdf       # PDF, via pandoc + typst
```

All three go through `bower publish --target …`, which folds the book into one
*render plan* and hands it to a renderer. They share a single display-marker
engine and differ in exactly one rule: mdBook HTML keeps Rust's expandable
hidden lines, and epub — which has no toggle — collapses each elided span to
`// ⋯ 9 lines elided — full file: <url>`.

`html` needs `mdbook-bower` on `PATH`; the book's `book.toml` declares
`[preprocessor.bower]`, so without it the build **fails** rather than rendering a
book whose directives were never applied. `epub` needs `pandoc`; `pdf` needs
`pandoc` and `typst`. Every tool is checked, by name and with its install
command, before anything is written.

The PDF is **byte-identical across runs**: its timestamp is pinned from the same
`bower.toml` epoch that makes commit SHAs reproducible.
`books/hello-playbook/template.typ` sets its typography, and any font it names is
checked against `typst fonts` first, so no font is silently substituted.

### Parts

A part groups chapters under a title. It is written the way mdBook writes
one — an `# H1` in `SUMMARY.md` — so the HTML, which mdBook draws, and the
epub and PDF, which Bower hands to pandoc, always agree about what is a part:

```markdown
# Summary

# Part I: A repo and its gate

- [A repo that builds](ch01-a-repo-that-builds.md)
```

The first H1 is the summary's own title. Each later one opens a part at the
next chapter linked after it, and the epub and the PDF give it a page of its
own. A part title with no chapter under it is refused at load time, by name.
Parts are for readers: they change no plan, lock, tag, or SHA.

### Covers

A book's cover is two files beside its `book.toml`, found by convention exactly
as `template.typ` is:

| File | What it is |
|---|---|
| `cover.svg` | The title band. Required — no `cover.svg`, no cover. |
| `cover.png` / `.jpg` | Artwork, stacked below the band. Optional; without it the band fills the page. |

`publish::compose_cover` stacks them into **one** 1600×2400 SVG, with the artwork
embedded as a `data:` URI so the result is self-contained. Both renderers get
those same bytes — pandoc as `--epub-cover-image`, Typst as a full-bleed first
page — so the epub and the PDF cannot show different covers. The composition is
a pure function, so it is tested with no renderer installed, and deterministic,
so the PDF stays byte-identical.

### Exercises

A step can be a place to stop reading and start typing. Put `exercise="Make
this compile"` on a step's directive, or give the exercise its own directive
with a fenced markdown body of ideas right after the step:

`````markdown
<!-- bower repo="rust4failures" exercise="Make this compile" -->
````markdown
Every `char` needs an answer, not just the card ones.

- Try a lookup table instead of a `match`.
````
`````

The rendered box names the fork link, the clone and checkout commands, and the
command to run — `check` after a `compile_fail`, `verify` otherwise, the same
ones `bower verify` runs. The next step is the answer: in HTML its code folds
behind "Show the answer" (or "Show one way" after a green step); epub and PDF
print it with a note. An exercise can sit on any step but the last, and a step
carries at most one. Design:
`docs/superpowers/specs/2026-09-06-exercises-design.md`.

Three keys make an exercise strict
([`docs/EPIC-13_Exercises.md`](docs/EPIC-13_Exercises.md)).
`tests="greet_ignores_stray_whitespace"` names the tests the reader turns
green, on a `test_fail` step: `bower verify` checks that exactly those fail
there and that each passes at the answer, and a misspelled or deleted test is
refused at plan time. `solution="step-id"` names an answer further on than the
next step. `reveal="never"` keeps that answer off every page; the box gives
its tag, a browse link, and the `git diff` to see it. Strict exercises carry
`Bower-Exercise-Tests`, `Bower-Solution` and `Bower-Solves` trailers in the
generated repo.

### Recorded output

A step that fails on purpose can show what the compiler said, and prove it.
Put an `output` directive after the step, with an empty fence:

````markdown
<!-- bower repo="hello-playbook" output="check" -->
```text
```
````

`bower verify --record` fills the fence with what the repo's `check` (or
`verify`) command printed at that step, with paths, colour, timings, build
chatter and thread IDs taken out. From then on `bower verify` fails the day the
compiler says something else. A line that is exactly `[...]` stands for lines
left out, so a fence can quote only what matters; `--record` keeps that trim
while it still matches. The rendered page gets a caption with the command and a
link for each error code.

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

Which compiler says it matters, so a step runs on its tree's own
`rust-toolchain.toml`, or else on the repo's `toolchain` key in `bower.toml`.
Design: `docs/EPIC-11_Diagnostics.md`.

`bower verify` runs up to four steps at once (`--jobs N` to change it), and
kills any command still running after the repo's `timeout` — ten minutes
unless `bower.toml` sets `timeout = <seconds>`. A step that is killed is
broken, whatever it claimed: a hung test has not failed the way the book
says.

### Media

A chapter can carry its author's recordings: a narration read aloud, a screen
capture of a step. Bower binds them to the book and says when the text has
moved on since. It never makes, opens or judges one.

A *media sheet* sits beside the chapter's path, `media/ch01.media` for
`src/ch01.md`, and holds one line per recorded section or step:

```text
format 1

audio a-repo-that-builds  file="ch01.m4a" at=0:00
audio hi-jeffercodians    file="ch01.m4a" at=1:42
video step:cargo-init     file="cargo-init.mp4" at=0:00 captions="cargo-init.vtt"
```

1. `bower media --init ch01` writes the sheet, every section commented out.
2. Put the recordings in `media/files/`, uncomment a line for each section you
   read, and set where it starts (`m:ss`, `h:mm:ss`, or either with `.mmm`).
   It stops where the next mark in the same file starts.
3. Listen, then sign: `bower media --record` stamps each line with a digest of
   the section's text.
4. `bower media` lists what is narrated, what is not, and what is stale: edited
   since you signed. It exits non-zero on a stale recording. Editing a
   directive is not an edit to the words; editing the code is.

In HTML each recorded heading gets a Listen button and one player at the foot
of the page. Without JavaScript the button is a link to the file at its start.
The epub and the PDF print a line that links to that section of the hosted
book, if `[book] site` is set. A mark for a section or step the chapter does
not have fails the build at the sheet's line. A sheet changes no plan, lock,
tag or SHA. Recordings are git-ignored in this repo (`books/*/media/files/`),
and `bower publish --target html` refuses to ship a page whose file is missing.
Design: [`docs/EPIC-26_Section_Media.md`](docs/EPIC-26_Section_Media.md).

## Security

A book is untrusted input. [`SECURITY.md`](SECURITY.md) has the threat
model, the guards that enforce it, what a book's commands can reach under each
runner, what bower does not promise, and how to report a vulnerability.

## License

MIT OR Apache-2.0.
