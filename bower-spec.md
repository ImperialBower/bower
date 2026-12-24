# Bower — Design Specification

**Book-driven repository generation and publishing for the ImperialBower books**
Draft 0.2 · 31 August 2026 · ImperialBower

---

## 0. One-paragraph summary

The books — *Rust for Failures: How Controlled Failing Is the Way to Build Solid
Systems* and *Controllability: The Craft of Building Observable Systems* — are the
single source of truth. Code examples live in the book source as annotated fenced
blocks. A Rust CLI (`bower`) parses the annotations, assembles a deterministic
ordered plan per target repository, and replays it as a sequence of git commits —
rebuilding each example repo from scratch, in exactly the order the book teaches
it, with stable links in both directions: every code block in the rendered book
links to the repo state after that step, and every generated commit links back to
the exact section of the book that produced it. Edit an example in chapter 3 and
rerun; the repo recreates itself with the change threaded through every subsequent
commit. Because *Rust for Failures* is a book about controlled failing, steps can
declare an **expected failure** (`compile_fail`, `test_fail`) and the generator
*verifies the failure happens* — the book's thesis, enforced by its own toolchain.
Repos are the first output target; § 13 lays the road toward Bower as a complete
publishing system, and § 14 the authoring bridges to Obsidian and Scrivener.

**The name.** In euchre, the right bower is the card that controls the game.
The book is the right bower here — everything else is derived from it — and
ImperialBower is the house. (One collision to note: `bower` was the name of a
long-dead JavaScript package manager; the crates.io ecosystem is unaffected, but
check crate-name availability — `bower` vs `bower-cli` — before publishing.
Within the org, the binary is `bower` regardless.)

---

## 1. The problem, precisely

Today the book material is littered through pkcore: narrative doc comments (the
"Play Out Saga" in `src/play/game.rs`), `DIARY.md`'s outline of the work in the
order it was done, `docs/LESSONS_LEARNED.md`, the DECON epics, and an epub built
by pandoc over every markdown file in the repo. Three things are missing:

1. **A single home.** Snippets are duplicated between prose and source, and drift.
2. **Replayability.** A reader who wants to *follow along* has no repo that grows
   chapter by chapter. The pedagogical order (`DIARY.md`'s order) is not the git
   history of pkcore, and never will be — pkcore's history is the real, messy one.
3. **Stable cross-references.** There is no way to link "this paragraph" to "this
   exact state of the code" that survives editing the book.

The fix is to invert the relationship: the book stops quoting the repo, and the
repo becomes a *build artifact of the book*.

---

## 2. Core model

### 2.1 Vocabulary

| Term | Meaning |
|---|---|
| **Book** | An mdBook project. One book can feed many repos. |
| **Block** | One annotated fenced code block (or file directive) in a chapter. |
| **Step** | One commit-to-be in one target repo. A step groups one or more blocks. |
| **Plan** | The fully-resolved, ordered list of steps for one repo — a pure value. |
| **Tree state** | The complete file tree of the repo after a step — also a pure value. |
| **Replay** | Turning a plan into an actual git repo, one commit per step. |

### 2.2 The pipeline

```
book source (.md)
      │  parse annotations
      ▼
  Vec<Block> ──group by (repo, step)──▶ Vec<Step> ──order──▶ Plan   (pure)
      │                                                        │
      │                                                        ▼
      │                                              fold: TreeState per step   (pure)
      │                                                        │
      ▼                                                        ▼
 link map (step ⇄ book anchor)                        git replay + verify (I/O)
      │                                                        │
      ▼                                                        ▼
 mdbook-bower preprocessor                        local repo, tags, optional push
 (injects links into rendered book)               (commit trailers link back)
```

Everything left of "git replay" is a **domain kernel**: no I/O, no git, no
serialization in its public API. Input is chapter text; output is a `Plan` and a
sequence of `TreeState`s. This is the crate that gets the exhaustive test suite,
and it is what makes the whole system auditable: given the same book source, the
plan and every tree state are pure functions of it.

---

## 3. Annotation format

### 3.1 Design constraints

- Must be **invisible in every renderer** used today: mdBook HTML, pandoc → epub
  (the existing `build_epub.sh` flow), and plain GitHub markdown preview.
- Must not fight mdBook's own info-string flags (`rust,ignore`, `no_run`) or its
  `#`-hidden-line convention — it should *exploit* them.
- Must be writable by hand mid-sentence while drafting, without breaking flow.

HTML comments satisfy all three. An annotation is an HTML comment immediately
preceding a fenced block, carrying TOML-flavored key-values. The canonical
directive word is `bower`; `bf` is accepted as a short alias for drafting speed.

### 3.2 The directive

```markdown
<!-- bower repo="rust4failures" file="src/rank.rs" -->
```rust
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Rank {
    Ace, King, Queen, Jack, Ten, // …
}
```​
```

Full key set:

| Key | Required | Default | Meaning |
|---|---|---|---|
| `repo` | yes | — | Target repo name, declared in `bower.toml` |
| `file` | yes* | — | Path inside the repo this block writes |
| `op` | no | `create` | `create` \| `replace` \| `region` \| `append` \| `delete` \| `copy` \| `none` |
| `step` | no | auto | Explicit step id for grouping/ordering (see § 4) |
| `msg` | no | derived | Commit message subject for the step |
| `expect` | no | `pass` | `pass` \| `compile_fail` \| `test_fail` \| `none` |
| `region` | with `op="region"` | — | Named region in the file to replace |
| `src` | with `op="copy"` | — | Book-relative path of the file to copy into the tree, e.g. `code/session/lib.rs` (code the book does not show, binary files, fixtures). `bower` and `mdbook-bower` read exactly the files a `src` names, nothing else; one outside the book is refused, one not on disk is `AssetMissing` at the directive. The directive has no fence and renders nothing. `copy` only creates: a later change to that file is a visible block |
| `hidden` | no | `true` | Whether mdBook `#`-hidden lines are included in the repo file |
| `show` | no | all marked | Named display span(s) to render from this block (see § 3.4) |
| `include` | no | — | Pull block content from the block library instead of inline (see § 14.3) |
| `notebook` | no | — | `play`: a live notebook cell, not repo content (see § 15) |
| `exercise` | no | — | A "your turn" task on this step. Alone, with no tree keys, it is a block-form exercise whose fence is the detail. See `docs/superpowers/specs/2026-09-06-exercises-design.md` |
| `tests` | with `exercise` | — | Comma-separated libtest names the reader turns green. The step must be `test_fail`; exactly these tests fail there, and each runs and passes at the solution. A name matches a full path or any `::`-suffix of one. See `docs/EPIC-13_Exercises.md` |
| `solution` | with `exercise` | the next step on the line | The step that answers the exercise. It must descend from the exercise and be `pass` |
| `reveal` | with `exercise` | `fold` | `fold` \| `never`. `never`: the solution is tagged and verified but appears on no page; the box names its tag |
| `output` | no | — | `check` \| `verify` \| `run`: the fence holds what that command printed at the bound step, normalized — for `run`, the program named by `run="…"`. `bower verify` compares; `bower verify --record` writes. A `[...]` line elides. See `docs/EPIC-11_Diagnostics.md` and `docs/superpowers/specs/2026-10-12-run-output-design.md` |
| `run` | with `output="run"` | — | The command whose output an `output="run"` fence records, e.g. `cargo run -q --example deal`. Whitespace-split, no shell. Only valid on an `output="run"` block |
| `branch` | no | — | This step lives on that branch, not on main. See `docs/EPIC-09_Branches.md` |
| `from` | on a branch's first step | the nearest preceding main step | Fork at that main step instead |
| `merge` | no | — | This step merges that branch; blocks on it are the resolution, applied after the branch's changes. `op="none"` for a pure merge |
| `pr` | no | — | Declare a pull request for the branch; the fence is the body (markdown) |
| `part` | no | — | This fence is one piece of a block written as several fences (§ 3.3). On a tree block whose op writes text it opens a part group; alone, as `<!-- bower part="…" -->` with at most `show`, it continues the open one. See `docs/EPIC-24_Parts.md` |
| `repl` | no | — | The fence is a transcript of a session with the bound step's own program: this command, e.g. `cargo run -q --example repl`, its inputs fed on stdin. Lines `> …` (or `>` alone) are input; the lines after one are the reply. Binds like an `output` block; never repo content. See § 17.2 and `docs/EPIC-25_Repl.md` |

*`file` is not required for `op="delete"` steps declared with `paths=[…]`, nor
for pure-narrative steps (`op="none"`) that exist only to carry a commit message
(e.g., a refactoring the book describes but doesn't show in full).

### 3.3 Fragments vs. full files — the two assembly mechanisms

The central tension: the book wants to show 10 lines; the repo needs the whole
compiling file. Two complementary mechanisms:

**Mechanism 1 — mdBook hidden lines.** In a `rust` block, lines starting with
`# ` are hidden by mdBook's renderer but are part of the block. The repo file
gets *all* lines (hidden included, `# ` stripped); the rendered book shows only
the visible ones. One block is then simultaneously the honest full file and the
pedagogical fragment. Fine for small files and a stray line or two.

**Mechanism 2 — named regions.** For files that grow across chapters, the first
`create` establishes region markers as ordinary Rust comments:

```rust
// bower:begin from_char
// bower:end from_char
```

A later block with `op="region" region="from_char"` replaces exactly the text
between the markers, showing the reader *only the new code* while the kernel
computes the full resulting file. Markers are stripped from the final tree by
default (configurable per repo — leaving them in is itself a nice observability
touch for readers browsing the repo). The rendered book shows them only where
the repo keeps them, so a block reads as its commit does; a book that teaches
regions sets `show_region_markers = true` to show them anyway.

Regions may not nest. A region op rewrites everything between its markers, so
an edit to an outer region would rewrite the inner one too — and at a merge,
where distinct regions compose, drop main's edit to it without a conflict. Any
step that leaves one region's markers inside another's is refused at plan time.

`append` covers the common "now add the test module at the bottom" move without
requiring markers.

**Parts** split one write across several fences inside one chapter, with prose
between them — walking a reader through a file a few lines at a time without
a commit whose tree cannot compile. The first fence's directive carries
`part="name"` and every key the block needs; each later fence carries only
`<!-- bower part="name" -->` (and, optionally, its own `show=`) and inherits
the rest. The fences join, in document order, into one block: one write, one
step, one commit. Each fence still renders with its own header and its own line
range, anchored in order so a short part (a lone `}`) lands after the part
before it. A group ends at the next directive that is not a continuation, or
at the end of the chapter; it never crosses chapters, never comes from the
block library, and only `create`, `replace`, `region` and `append` can be split.

### 3.4 Display markers — what the reader sees

Assembly (§ 3.3) decides what ends up in the repo file. **Display markers** are
the independent, orthogonal concern: which part of a block the *rendered book*
shows. The full code is always there — in the block, in the generated repo, and
(in HTML) one click away — but the final build prints only the spans that earn
their place on the page. Inside any block, ordinary comments mark the spans:

```rust
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Rank { /* … established earlier … */ }

// bower:show
impl From<char> for Rank {
    fn from(c: char) -> Self {
        match c {
            'A' | 'a' => Rank::Ace,
            // …
        }
    }
}
// bower:show end
```

Rules:

- **No markers → the whole block renders** (the status quo; small examples pay
  no tax).
- **Any marker present → only marked spans render.** Unmarked code is elided.
- Spans can also be named — `// bower:show begin from_char` … `// bower:show end`
  — so one full-file block can be reused across chapters with a directive key
  `show="from_char"` selecting a different slice each time.
- Display markers are **always stripped** from the generated repo tree (unlike
  region markers, which are configurable) — they are book concerns, not code.

**How elision renders, per target.** In mdBook HTML, elided spans are emitted as
`#`-hidden lines, so the reader gets mdBook's standard eye-toggle: the code is
literally all there in the page, expandable inline. In the pandoc/epub build
(which has no toggle), each elided span collapses to a single comment line —
`// ⋯ 14 lines elided — full file: <link>` — pointing at the real file.

**Line-anchored source links.** Because replay is deterministic, Bower knows
the exact path *and line range* of every displayed span in the generated tree at
that step. The preprocessor footer under each block therefore links both to the
full file at the step's tag and to the precise lines shown, e.g.
`…/blob/step-012-rank-enum/src/rank.rs#L18-L31`. The link target is a template,
so GitHub is the default but not an assumption:

```toml
[repos.rust4failures.links]
blob = "https://github.com/folkengine/rust4failures/blob/{tag}/{path}#L{start}-L{end}"
```

Point it at Codeberg, sourcehut, or a self-hosted forge and every book link
follows. `bower verify` recomputes the line map on every build, so links can
never drift from the code — a stale line anchor is a build error, not a
reader's discovery.

Display markers deliberately overlap with mechanism 1 (`#`-hidden lines): hidden
lines remain fine for a stray line or two, but marking what to *show* scales to
large files where prefixing every boilerplate line with `# ` does not, and it
keeps the block copy-paste-runnable while drafting.

### 3.5 Multi-file steps

One step = one commit, but a commit often touches several files (a new module
plus its `mod` declaration plus `Cargo.toml`). Blocks sharing an explicit
`step` id merge into one step:

```markdown
<!-- bower repo="rust4failures" step="rank-enum" file="src/rank.rs" -->
…block…
<!-- bower repo="rust4failures" step="rank-enum" file="src/lib.rs" op="region" region="mods" -->
…block…
```

Blocks without a `step` id get an auto-generated one and form single-block steps.

### 3.6 Scaffolding

Repo-level boilerplate the book never shows (LICENSE, `.gitignore`, `rustfmt.toml`,
the generated-repo README banner) comes from a template directory declared in
`bower.toml`, applied as step 0 ("Initial commit — scaffolding"). The
generated README states loudly: *this repo is generated from the book; do not
open PRs here; here is the link to the book.* The template is also where the
reader environment lives — `devenv.nix` and its lockfile, § 16 — so every tag
of every generated repo is one command away from a working toolchain.

---

## 4. Ordering

The default order is **document order**: books are read front to back, so steps
are sequenced by (chapter order in `SUMMARY.md`, block position within chapter),
filtered per repo. This makes the common case zero-config. Part titles in
`SUMMARY.md` (mdBook's `# H1`s) group chapters for a reader and take no part in
ordering: a book plans, locks, and replays identically with or without them.

Explicit `step` ids plus an optional `after="step-id"` key handle the exceptions
(a chapter that interleaves two repos, an appendix that patches an early step).
Cycles are a plan-time error. The resolved plan is written to
`bower.lock` — a human-readable manifest of (seq, step id, chapter anchor,
files, expect) per repo — so that reordering shows up in diffs and code review,
not as silent history rewrites.

---

## 5. Replay: from plan to git history

### 5.1 Deterministic commits

Regeneration always starts from an empty tree and replays the full plan
(incremental regeneration is a non-goal — 100 commits of small files is
sub-second work for git). Determinism rules:

- Author and committer are fixed identities from `bower.toml`.
- Timestamps are synthetic: `book_epoch + seq × 1 minute`. Regenerating an
  unchanged book yields **byte-identical SHAs**.
- Commit subject: `msg` if given, else derived from the nearest heading
  (`ch03: Introduce the Rank enum`).

A step on a branch (`branch=`) commits onto `refs/heads/<branch>`, forked from
main's head at the branch's first step or at the step `from=` names. A merge
step (`merge=`) is a commit on main with two parents — main's head and the
branch's — whose tree is the branch's blocks re-applied over main (EPIC-09).
Parents are plan values, so a branch's SHAs are as reproducible as main's.

### 5.2 Commit trailers — repo → book links

Every generated commit carries trailers:

```
ch03: Introduce the Rank enum

Book-Source: rust4failures/src/ch03-ranks.md#step-rank-enum
Book-Url: https://folkengine.github.io/rust4failures/ch03-ranks.html#step-rank-enum
Bower-Step: rust4failures/012
Generated-By: bower v0.x
```

A generated `STEPS.md` at the repo root lists every step with its book link —
the repo's own table of contents back into the book.

A branch commit adds `Bower-Line: <branch>`; a merge adds
`Bower-Merges: <branch>`. A commit on a straight line carries neither, so a
book without branches replays to the SHAs it always did. A repository whose
book declares a pull request (`pr=`) also gets `PULLS.md`.

### 5.3 Tags — book → repo links

SHAs change whenever an earlier step changes, so the book never links to SHAs.
Every step gets an annotated tag `step-012-rank-enum`; every chapter boundary
gets `ch03-end`. Tags are recreated on regeneration; names are stable as long as
step ids are. Branches persist after they are merged, as refs a reader can
check out; `<chapter>-end` tags always point at main. The rendered book links to
`…/rust4failures/tree/step-012-rank-enum` (browse the state) and
`…/rust4failures/commit/step-012-rank-enum` (see the diff — git resolves tags here).

### 5.4 The mdBook preprocessor

`mdbook-bower` (same crate, `preprocessor` feature) runs at book build time:

- strips `bower` directives from output (pandoc/epub ignores them natively);
- applies display markers (§ 3.4): marked spans render, elided code becomes
  toggle-hidden lines in HTML or a linked elision comment in epub;
- injects under each annotated block a small footer:
  *`src/rank.rs` L18–31 · step 12 of rust4failures · [full file] · [view diff] ·
  [browse repo here]* — the file and line links resolved through the `links.blob`
  template against the generated tree;
- injects an anchor `#step-<id>` so commit trailers land on the exact block;
- fails the book build if a directive references an unknown repo or a region
  that doesn't exist yet — book CI catches annotation rot.

### 5.5 Publishing repos

`bower push` force-pushes with lease to the configured GitHub remote
(`<owner>/<repo>`), tags included, and can create the repo via the GitHub
API on first push. Local-only is the default; push is always an explicit flag or
a separate CI job. Generated repos get `archived: false` but a branch protection
exception — they are build artifacts, and force-push is their normal life.

---

## 6. Verification — where the book eats its own cooking

`bower verify` replays the plan and, at each step, runs the repo's
verification command (default `cargo test`, configurable per repo) against the
step's `expect`:

| `expect` | Verifier asserts |
|---|---|
| `pass` (default) | Build and tests succeed at this tree state |
| `compile_fail` | `cargo check` **fails**. An `output="check"` block, if the book has one, must match what it printed (EPIC-11) |
| `test_fail` | Build succeeds, tests **fail**. An `output="verify"` block, if present, records which test and how (EPIC-11) |
| `test_fail` with `exercise` and `tests=` | As above, and the failed tests are **exactly** the named ones, each of which ran. At the solution each named test ran and passed. Read from libtest's `test … ok\|FAILED` lines; output with none is `Broken` (EPIC-13) |
| `none` | Step is skipped (prose-only steps, mid-refactor states) |

This is the load-bearing feature for *Rust for Failures*: the book's controlled
failures are executable claims. A chapter that says "this won't compile, and
here's what the compiler tells you" is verified in CI, and the day a new rustc
changes the diagnostic, the build tells you before a reader does. For
*Controllability*, `verify` doubles as state coverage over the book itself:
every intermediate state a reader can check out is a state the test suite has
visited.

Verification of N steps is embarrassingly parallel (each tree state is
independent); `verify --step <id>` and `--from <id>` support fast local loops.

### 6.1 Failure modes of the tool itself

In keeping with both books, plan-time errors are first-class and exhaustive:
unknown repo, conflicting writes to one file within a step (a whole-file write
sharing the file with anything else, or two region ops on the same region —
distinct regions and appends compose fine), `region` before its markers exist,
one region nested inside another,
`replace` of a file never created, orphaned `after` references, two books
claiming the same repo, and the four ways to misspell a part group (§ 3.3): a
continuation with no head before it in its chapter, two parts of one group
sharing a name, a continuation carrying a key other than `part` or `show` (or
`part` on an op that writes no text, or on an `include`), and a part fenced in
a different language from its head. Every error carries the chapter, line, and step id. The
kernel's error enum *is* a chapter draft for *Rust for Failures*.

---

## 7. Configuration

`bower.toml` at the book root:

```toml
[book]
epoch = 2026-09-01T00:00:00Z          # timestamp base for deterministic SHAs
site  = "https://folkengine.github.io/rust4failures"

[identity]
name  = "folkengine"
email = "bower@folkengine.example"

[repos.rust4failures]
github   = "folkengine/rust4failures"     # optional; enables push
template = "templates/rust4failures"      # step-0 scaffolding
verify   = "cargo test --quiet"
timeout  = 600                            # seconds one check/verify command may run
env      = ["DATABASE_URL"]               # your variables a command may see, by name
keep_region_markers = false
# show_region_markers = true             # the page shows markers the repo strips

[repos.rust4failures-clock]               # a second repo fed by the same book
github = "folkengine/rust4failures-clock"
```

CLI surface:

```
bower plan   [--repo R]        # resolve + print the plan, write bower.lock
bower build  [--repo R] [-o D] # replay into local repo(s)
bower verify [--repo R] [--step S | --from S] [--jobs N]
bower push   [--repo R]        # force-push-with-lease + tags
bower status                   # book ⇄ lock ⇄ local repo drift report
bower publish [--target T]     # render outputs: html | epub | pdf (§ 13)
bower verify --hands-on        # which steps are real exercises for a hands-on reader
bower follow <args>            # execs bower-follow; needs no bower.toml
```

The reader's CLI is its own binary, built from `bower-core` alone, and reads
only what the generated repository carries (`.bower/steps`, EPIC-14):

```
bower-follow start [<url> [<dir>]] [--from S] [--restart]  # branch `follow` at S
bower-follow where                       # step, chapter, book URL, exercise
bower-follow diff  [--stat]              # your tree vs the step's tag
bower-follow next  [--force] [--no-check] [--reveal] [--hands-on]
bower-follow check [--at S]              # the book's verifier on your tree: 0 / 1 / 2
```

---

## 8. Crate layout

Following the domain-kernel pattern:

| Crate | Purity | Contents |
|---|---|---|
| `bower-core` | pure | Directive parser, step grouping, ordering, `Plan`, `TreeState` fold, region + display engines, error enum. No git, no filesystem, no serde in the public API. |
| `bower-testkit` | pure | Generators for annotation textures: minimal book, multi-repo book, region-heavy book, every error case as a fixture. Property tests: replay determinism, region idempotence, plan ordering is total. |
| `bower` (bin) | I/O | CLI, `gix` (or `git2`) replay, verification runner, GitHub push, `mdbook-bower` preprocessor behind a feature. |

The testkit ships the **data textures** for book sources — pathological chapter
orderings, unicode in commit messages, CRLF blocks, nested fences — and a state
coverage report: which (op × expect × mechanism) combinations the fixture corpus
exercises — display-marker textures included (unclosed spans, nested spans,
markers inside strings, a block that is 100% elided). The line-map property
test is the important new one: for every displayed span, the linked line range
in the folded `TreeState` contains exactly that span's text. The tool for the
*Controllability* book gets built the way the *Controllability* book says tools
should be built.

---

## 9. Worked example — validated against real pkcore material

Taking the opening of `DIARY.md` ("EPIC: Display HandRank") as the first chapter
of *Rust for Failures*, the annotation flow for three steps of the `Rank` story:

**Step 1 — the enum (create).** One block, `file="src/rank.rs"`, visible lines
show the enum; hidden `# `-lines carry the derives boilerplate if the prose
hasn't earned them yet. Commit: `ch01: Introduce Rank`.

**Step 2 — `From<char>`, the failing version.** The book shows an intentionally
non-exhaustive match. `op="region" region="from_char"`, `expect="compile_fail"`.
The verifier asserts rustc rejects it — the "controlled failing" beat, enforced.

**Step 3 — the fix plus rstest brute-force tests.** Two blocks sharing
`step="rank-from-char"`: the corrected region, and an `op="append"` test module
using rstest ("TELL THE HEROES STORY" / brute-force testing, per the diary).
Commit: `ch01: Rank::from(char), tested the brute-force way`.

The "Play Out Saga" doc comment in `src/play/game.rs` maps the same way for
*Controllability*: the narrative moves into a chapter, the `PlayOut` trait
refactor becomes a region step over `src/play/game.rs` in a `controllability`
repo, and the "BOOM!!! post PlayOut" state is a tagged, browsable tree instead
of a memory. Both walkthroughs exercised every `op` except `delete`/`copy` and
surfaced one requirement now in § 3.2: prose-only steps (`op="none"`) for
refactors the book narrates without printing — the diary is full of those.

---

## 10. What this deliberately does not do

- **No incremental replay.** Full regeneration every time; determinism makes it
  cheap and removes an entire class of drift bugs.
- **No extraction from pkcore.** pkcore's real history stays untouched; snippets
  migrate *into* book chapters by hand (an editing task, not a tool feature).
  `bower status` can, later, grow a `--grep-source` helper that finds
  book-marked doc comments to migrate.
- **No support for editing generated repos.** They are read-only artifacts;
  the README banner and force-push make that unambiguous.
- **No mdBook lock-in in the kernel.** The parser sees markdown text; the
  preprocessor is one consumer. The pandoc/epub flow keeps working because
  directives are HTML comments.

---

## 11. Build plan

**Phase 1 — kernel.** `bower-core`: parser, plan, tree fold, region + display
engines, error enum. `bower-testkit` alongside, fixtures first.

**Phase 2 — replay.** `build` + `plan` + `bower.lock`, deterministic commits,
tags, trailers, `STEPS.md`. Golden test: byte-identical SHAs across two runs.

**Phase 3 — verify.** The `expect` matrix, per-step verification, parallel runs.
This is the phase that makes the tool worth having.

**Phase 4 — surfaces.** `mdbook-bower` preprocessor (links + anchors +
build-time validation), `push` with GitHub repo creation, `status` drift report.

**Phase 5 — migration.** Stand up the *Rust for Failures* mdBook, move the
DIARY/doc-comment material chapter by chapter, generate `rust4failures` for real.

**Phase 6+ — publishing maturity and authoring bridges.** § 13 and § 14; each
milestone there is scoped only after Phase 5 has produced a real book end to end.

---

## 12. Open questions

1. ~~**gix vs git2** for replay.~~ **Decided: `gix`** (EPIC-01, 1 September 2026).
   Pure Rust, so the supply-chain posture keeps no C library; and deterministic
   commits need direct control of author and committer time, which `gix` gives
   plainly — `SignatureRef::time` is git's own time string, so the offset is
   pinned at `+0000` by hand rather than inherited from a machine. The kernel
   was unaffected, as predicted.
2. ~~**One book per repo of book-source, or one workspace holding both books?**~~
   ~~**Decided: one repo per book** (4 September 2026).~~ **Reversed: one
   workspace** (5 September 2026). Every book's *source* (chapters,
   `bower.toml`, block library) lives in this repository under `books/`, beside
   the sample — *Rust for Failures* at `books/rust4failures/` and
   *Controllability* alongside it when it starts. Standing up the first real
   book settled the question by trying the other answer first: a separate
   source repo duplicates the toolchain, the Makefile, and the `.gitignore`,
   and it puts a version skew between a book and the `bower` that renders it.
   In one workspace a change to the kernel and the chapter that exercises it
   are one commit, and `make failures` is the whole loop.

   This still does not change how a book's *generated* code repos work — that
   was never in question. Each book publishes to its own GitHub repository,
   which receives the code on its default branch and the rendered book on
   `site_branch`. M4 (§ 13) may assume a shared workspace again.
3. ~~**Diagnostic snapshots for `compile_fail`**~~ **Decided: failure-only by
   default; visible opt-in snapshots** (EPIC-02, 1 September 2026; amended by
   EPIC-11, 11 September 2026). `expect` still asserts only *that* a step
   fails. A book that quotes *what* the compiler said puts an `output="check"`
   or `output="verify"` block after the step; `bower verify` compares its
   normalized text and `--record` writes it. The snapshot is book content,
   rendered and diffed in review — never a hidden fixture.
4. ~~**Should generated repos carry GitHub Actions** that re-verify on push, as a
   public badge that every step passes?~~ **Decided: yes** (4 September 2026).
5. ~~**Crate naming on crates.io.**~~ **Checked 2 September 2026: all free.**
   `bower`, `bower-core`, `bower-testkit`, `bower-cli`, `imperial-bower`, and
   `mdbook-bower` all return 404 from the crates.io API — none is registered. No
   rename is needed and the fallbacks are unnecessary. The long-dead JavaScript
   package manager of the same name never occupied this registry. Names are not
   reserved by this check; anyone could take them first. Reserving them is a
   separate, deliberate act of publishing.

6. ~~**Block library: core or extension?**~~ (§ 14.3.) **Decided: core**
   (4 September 2026). The `include` key is a first-class, recommended way to
   write a block, not a fallback reached for only when Scrivener authoring
   needs it — chapters may still mix inline and `include`d blocks freely.
7. **Wheel distribution for notebooks** (§ 15.3): CI-built wheels attached to
   chapter-end tags, a per-book PyPI package, or build-on-install via maturin.
8. **`expect` for play cells** — a Python cell that *should* raise, extending
   the § 6 matrix across the language boundary.
9. **JupyterLite/pyodide** — native PyO3 wheels don't load in the browser
   today; a zero-install playable book is worth tracking maturin's pyodide
   support for.
10. **devenv generation** (§ 16): hand-author `devenv.nix` in each repo
    template, or have Bower derive it from `bower.toml` +
    `rust-toolchain.toml`? And do editions pin nixpkgs per-edition, or share
    one channel per book?

---

## 13. Toward a publishing system

Repos are the first output target, not the last. The same kernel discipline
extends: publishing stays a pure fold from book source to a *render plan*, with
renderers (mdBook, pandoc, a PDF engine) as replaceable I/O at the edges — the
way `TreeState` already relates to git. Maturity ladder, each rung shippable on
its own:

**M0 — this spec.** Generated repos, verified steps, mdBook HTML, the existing
pandoc epub flow untouched.

**M1 — unified targets.** `bower publish --target html|epub|pdf|ipynb` owns the
whole render: one display-marker engine feeding all targets (replacing
`build_epub.sh`), per-target elision rules (§ 3.4), PDF via Typst or LaTeX with
proper code typography, and the Jupyter notebook target (§ 15). The book builds
from one command, and every target agrees about what is shown and what is
linked.

**M2 — editions.** A published edition is a *pinned triple*: book source commit,
`bower.lock`, and the generated repo tags — stamped as `edition-1.0` across
book and repos. Edition tags are never deleted or force-moved, so a reader of
the 1.0 epub follows 1.0 links forever, while `main` moves on. Errata become
first-class: a correction regenerates `main`, and `bower diff --edition 1.0`
emits the reader-facing errata list (which chapters, which steps, what changed)
mechanically rather than by memory.

**M3 — author tooling.** `bower new chapter`, a watch mode that rebuilds book +
plan on save and fails fast on annotation errors, `draft = true` chapters
(verified but excluded from publish), and sample extraction — a free sample is
just a render plan over a subset of chapters, with its repo links pointing at
the full generated repos.

**M4 — the imprint.** Every book's source shares one workspace (§ 12 Q2), so
"the imprint" is that workspace's own furniture: a common `bower.toml` starter
and CI workflow each book inherits and can override, cross-book step links
(*Controllability* citing a *Failures* step by id, resolved within the
workspace rather than across repos), a catalog page built by reading `books/`,
and one `bower publish --all` invocation that rebuilds every book, every
generated repo, every target, verifying the whole estate in a single pass. At this rung Bower is a publishing system that
happens to have started as a repo generator.

What Bower does **not** aspire to: DRM, storefronts, or payment. Leanpub, Gumroad
et al. remain the distribution channel; Bower's job ends at producing verified,
beautiful, deeply cross-linked artifacts.

---

## 14. Authoring bridges: Obsidian and Scrivener

Two very different tools, two very different integration stories. The honest
summary up front: **Obsidian is a natural, cheap, two-way fit; Scrivener is a
one-way street that needs a design accommodation (§ 14.3) to be safe around
code.**

### 14.1 Obsidian — the vault is the book source

Obsidian and Bower already speak the same language: plain markdown files on
disk. The integration is mostly *removing accidental friction*, in three
tiers:

**Tier 1 — works today, zero code.** Open the book source directory as a vault.
`bower` directives are HTML comments — invisible in Obsidian's reading view,
visible and editable in source mode. Fenced blocks, display markers, everything
round-trips because Obsidian never rewrites files it isn't editing.

**Tier 2 — adapters in the preprocessor.** Two Obsidian habits need translating
at build time, not in the vault: wikilinks (`[[ch03-ranks]]` →
mdBook-relative links) and the `SUMMARY.md` mdBook requires — generated from
folder order or a frontmatter `order:` key, so the vault's structure is the
book's structure and `SUMMARY.md` becomes a build artifact. Both are small,
pure functions in `bower-core`; both are also useful to non-Obsidian authors.

**Tier 3 — a Bower plugin (later, optional).** Obsidian plugins are TypeScript
against a stable API, which cuts against the all-Rust instinct — so the plugin
stays thin and dumb: live directive validation (squiggle on an unknown repo or
region), a step badge in the gutter showing `repo/seq`, and a "jump to
generated file" command that opens the `links.blob` URL. All the intelligence
stays in `bower-core`; the plugin can shell out to `bower plan --json`. The
vault's graph view over `[[step-id]]` links is a free visualization of the
book's dependency structure — pleasingly, the same shape as the DECON
MANIFEST's build-order digraph.

### 14.2 Scrivener — compile in, never round-trip

Scrivener's project format is an RTF-based package with an XML index; it is not
a source of truth Bower can parse, and pretending otherwise would put an
irreversible, lossy format at the head of the pipeline. Two integration paths
exist; both treat Scrivener as *upstream drafting*, never as the home of code:

**Path A — the compile pipeline (recommended).** Draft prose in Scrivener;
compile to MultiMarkdown/pandoc-flavored markdown (Scrivener 3's compiler is
good at this); Bower consumes the compiled output as read-only input, merged
with code that never entered Scrivener (§ 14.3). Direction is strictly
Scrivener → Bower; edits flow back by editing in Scrivener and recompiling.

**Path B — external folder sync.** Scrivener's sync-with-external-folder mirrors
the draft as plain-text files that Bower could read directly, giving a loose
two-way loop. It is tempting and fragile: sync conflicts, filename mangling,
and Scrivener's enthusiasm for typographic punctuation make it a poor place for
fenced code. Support it only as a variant of Path A — prose sync, code
elsewhere.

**The hazard to design around:** Scrivener's smart punctuation will silently
turn `"` into `"` inside anything it considers prose, and a single curly quote
in a code block is a compile error two chapters later. The rule, enforced by
`bower verify` refusing unexpected Unicode in code: **code never lives in
Scrivener.** Which motivates:

### 14.3 The block library — code beside the prose, not inside it

An optional indirection that serves both tools (and plain-editor authors): a
block may live in a companion file under the book source instead of inline in
the chapter, referenced by the `include` key:

```markdown
<!-- bower include="blocks/ch01/rank-enum.md" -->
```

The library file holds the directive defaults and the fenced block; the chapter
holds one line. The block library is still *book source* — same directory, same
git history, same single source of truth; this is not a second home for code,
just a second room. What it buys:

- **Scrivener safety**: prose drafts in Scrivener mention blocks by include
  line (easily typed, immune to smart quotes); code is authored in a real
  editor with rust-analyzer.
- **Obsidian ergonomics**: block files are notes; embedding and backlinking
  work on them natively.
- **Reuse**: one block, displayed in two chapters with different `show=` slices,
  without duplication.

Cost: one more level of indirection, and the drafting flow loses "the code is
right there in the prose." Open question 6 decided this as a core
recommendation (4 September 2026), not a Scrivener-only fallback — chapters
may still mix inline and `include`d blocks freely.

### 14.4 What stays true regardless of editor — and of target

The invariant that makes all of this safe: **Bower's contract is with the
markdown on disk, never with the editor.** Obsidian, Scrivener-compiled output,
Zed, or `ed` — the kernel sees text, the plan is a pure function of it, and
`bower verify` is the arbiter no editor can charm. Authoring tools may be
adopted, mixed, and abandoned without a migration. The invariant extends to
§ 15's notebooks: every target is rendered from the same markdown on disk, so
adding a target never forks the book.

---

## 15. The notebook target: playable chapters

Reading about controlled failing is one thing; poking it is another.
`bower publish --target ipynb` emits **one Jupyter notebook per chapter**:
prose becomes markdown cells; each displayed span becomes a fenced, read-only
view of the Rust with its line-anchored source links; and **play cells**
become live Python code cells a reader can run and mutate. The execution
surface is the pkcore.py pattern: a PyO3/maturin binding crate wrapping the
chapter's Rust, imported from a Python kernel.

### 15.1 The play track

A play cell is a new block kind in the book source — Python, annotated, and
never part of any repo tree:

```markdown
<!-- bower repo="rust4failures" notebook="play" -->
```python
from failures import Rank
Rank.from_char("A")   # now break it: what does 'Z' do?
```​
```

Binding: a play cell attaches to the **nearest preceding step** of its repo in
document order — you play with what you just built — or to an explicit
`step="rank-enum"`. Three new plan-time errors cover the failure modes: a play
cell with no step to attach to, a play cell naming a step that doesn't exist,
and a play cell carrying tree-affecting keys (`file`, `op`, `region`, `src`,
`paths`), which is a category confusion the kernel refuses.

Other targets keep their meaning: HTML renders play cells as a "try it" aside
under the step (with a link to the notebook); epub/pdf drop or footnote them
(per-book config). The notebook target renders them live. One source, every
target.

### 15.2 The wrapper is book content, not magic

Bower does **not** generate PyO3 code — auto-generated bindings would be
exactly the kind of unauditable machinery both books argue against. Instead
the binding crate is part of the generated repo and is *authored in the book*
like everything else: the repo template ships a `bindings/` skeleton (pyo3
dependency, maturin metadata, empty `#[pymodule]`), and chapters grow it with
ordinary blocks — `file="bindings/src/lib.rs"`, region ops, the works.

This is deliberate teaching material, not overhead: wrapping a kernel for a
scripting surface is the *Controllability* thesis made concrete (the
observable, controllable surface of a domain kernel), and the wrapper's error
mapping — Rust `Result` to Python exception — is a *Rust for Failures* chapter
waiting to happen. The bindings evolve step by step with everything else and
are visible at every tag.

### 15.3 Pinning and execution

Each chapter's notebook must import exactly the code state that chapter ends
at. The generated first cell installs the wheel for the chapter-end tag:
preferably a CI-built wheel published against the `ch03-end` tag; falling back
to `pip install "git+https://…/rust4failures@ch03-end#subdirectory=bindings"` with
maturin building locally. Regenerating the book regenerates the pin — the
notebook can never drift ahead of or behind its chapter.

`bower verify --target ipynb` executes every notebook against its pinned wheel
(headless, `nbconvert --execute`) in CI: a play cell that errors fails the
build. Whether a play cell can *declare* an expected exception — controlled
failing crossing the language boundary — is open question 10; it is the
natural extension of the § 6 `expect` matrix and probably wants the same
vocabulary.

### 15.4 Scope and alternatives

The kernel work (directive key, play-cell binding, errors, `play_cells` on
planned steps) lands in `bower-core` now; the `.ipynb` renderer and wheel
plumbing are Phase 4 surfaces alongside the mdBook preprocessor. The evcxr
Rust kernel — notebooks in raw Rust, no wrapper — was considered and set
aside as the default: it puts a full Rust toolchain between the reader and
their first keystroke, while the pkcore.py pattern is already proven in this
codebase. It remains viable as a per-book execution mode later. JupyterLite
(browser-only notebooks) currently can't load native PyO3 wheels, but
maturin's experimental pyodide support is worth tracking — a zero-install
playable book would be a real distribution edge.

---

## 16. Reader environments: devenv

The books' promise is "check out any step, run it, and watch it fail on cue."
That promise dies at toolchain friction: the reader who clones
`rust4failures@step-012-rank-enum` needs the *exact* rustc the book was verified
with — a `compile_fail` step is a claim about a specific compiler — plus, for
notebook chapters, Python, maturin, and Jupyter in compatible versions.
"Install these nine things first" is where follow-along readers quit.

### 16.1 The fit

devenv (Nix underneath, declarative on top) matches Bower's whole philosophy:
a `devenv.nix` describing the environment and a `devenv.lock` pinning it,
checked in, versioned, reproducible. `devenv shell` — or automatic entry via
direnv — and the reader is in the environment the book was built and verified
in, at any tag, on any machine Nix runs on.

This extends Bower's pinning discipline one layer down. The book pins the
code (steps, tags, editions § 13 M2); devenv pins what the code *runs on*.
An edition then freezes the toolchain too: readers of the 1.0 epub get the
1.0 rustc forever, which is exactly what keeps a `compile_fail` step failing
*for the stated reason* years later — the reader-side answer to open
question 3's diagnostic-drift problem.

### 16.2 Mechanics

- **Template, step 0.** `devenv.nix` + `devenv.lock` + `.envrc` ship in the
  repo template (§ 3.6), so they exist at every tag from the first commit.
  The Rust version derives from the repo's `rust-toolchain.toml`; repos with
  a `bindings/` crate add Python, maturin, and Jupyter.
- **Environment changes are steps.** Bumping `devenv.lock` or adding a tool
  is an ordinary annotated block — narratable in the book ("we now need
  maturin; here's why"), verified like any other step, visible in the diff.
- **One environment, three audiences.** CI's `bower verify` runs inside the
  same devenv the reader gets, collapsing "works in CI" and "works for the
  reader" into one fact. The books workspace itself gets its own devenv
  (bower, mdBook, pandoc/Typst, maturin) — contributor onboarding is one
  command too.
- **`devenv up` as the playground.** devenv's process runner gives notebook
  chapters a one-liner: it launches Jupyter with the chapter wheel on the
  path (§ 15.3), and can host a `cargo watch` test loop for the follow-along
  reader.

### 16.3 Posture: blessed path, not the only path

Nix is a real ask — smooth on macOS and Linux, WSL2 territory on Windows,
and a conceptual speed bump for readers who just want to see code fail. So
devenv is the *blessed* path, not a gate: the generated README keeps a plain
`rustup` fallback (three lines, honest about version requirements), and a
devcontainer/Codespaces route — generated from the same environment
definition, devenv can export containers — covers the browser-only reader.
The rule mirrors § 14.4: the repo's contract is with its committed files;
devenv is the most faithful way in, never the only one.

---

## 17. Embedded apps: the picture is the embed

A chapter that wants something *running* in the HTML book — a figure that
redraws, a table a reader can play — writes an ordinary image:

```markdown
![A figure that redraws, at the moment the text names](figures/redraw.svg)
```

That image is the whole of what the epub, the PDF, a reader with script off,
and a reader opening `file://` ever see, and it is carried to all of them by
the same rule as any other file under `src/` (§ 13; EPIC-18). A script in
the book's own `theme/`, loaded by `book.toml`'s `additional-js`, finds the
image in the browser and upgrades it in place — and gives up silently when
it cannot. Three consequences:

- **No grammar.** Bower's directives describe steps that change a tree. An
  embed changes nothing in any repository, so the kernel and the planner
  never see it, and `bower.lock` cannot move because a figure learned to
  move.
- **The book owns the script.** `theme/` is the book's, like `step-meta.css`.
  Bower injects nothing and knows nothing about what the script does; a repo
  template may carry a copy.
- **The fingerprint reaches it.** `bower status` compares the published site
  with the book through `site_fingerprint`, which hashes the lock, the
  chapters, the parts, every file under `src/`, and — since EPIC-19 —
  `book.toml` and every file under `theme/`. An edited upgrade script is a
  stale site. The cost is one false "stale" the day a book's `theme/` is
  first hashed.

What the embed *is* — a wasm module, a custom element, a vendored build of
another project pinned by tag and digest — is the book's decision and the
book's tooling. EPIC-18 measured the ways to draw; EPIC-19 was the first
embed that plays.

### 17.1 The one embed bower knows by name: the `bowery` table

The rule above holds for any embed whose configuration is opaque to bower.
It does not hold for a poker table, because a table's whole value is its
config, and a config can be false: pkcore shipped The Hand wrong in seven
ways (pkcore DEFECT_040), and a picture-plus-script embed would have put it
in front of readers unchecked. So one embed is known by name (EPIC-21):

````markdown
```bowery
mode: interactive
hand: ../hands/the_hand.yaml
view: all
seat: 4
start: flop
still: river
```
````

A fence whose info string is exactly `bowery`, with no directive above it,
holds a bowery `Config` in YAML, plus two keys bower consumes: `hand:`, a
YAML file beside the chapter (it must sit under `src/`) that bower reads in,
and `still:`, the moment paper draws (default: the config's `start`; for a
recorded hand with none, its final moment).

- **Checked, located, all at once.** `build`, `verify`, `publish` and the
  preprocessor check every block with bowery's `Checked::new`, which runs
  pkcore's hand rules and bowery's config rules, and fail on any problem,
  printing every one as `chapter:line: …`; a hand finding is placed at the
  `hand:` line and names the file. `verify` counts a false table into its
  exit status and still judges every step.
- **HTML gets the element.** The block becomes `<bowery-table>` with the
  checked config inline and the still inline as its fallback; the
  chapter's first table also loads the module. `base` is chapter-relative,
  so `file://` and a sub-path site resolve; `print.html`, and `file://`,
  keep the still.
- **Paper gets the still.** The epub and PDF print an image bower draws
  with bowery's own renderer (`bowery/<chapter>-<n>.svg`, a generated asset
  that never touches `src/`) and a line linking the live table at `[book]
  site`. Odds are on paper exactly when the page opens with them.
- **One version, two places.** The book vendors the bowery release's
  browser build under `src/bowery/`; its `package.json` version must equal
  the `bowery` crate bower links, or the build fails naming both.
- **The boundary is the render layer.** No directive key, no `Block` kind,
  no planner change, no `bower.lock` change: to the kernel a `bowery` fence
  is ordinary content, which is why § 17's "no grammar" now reads "no
  grammar in the kernel". Without the `tables` feature (`make minimal`) the
  fence is an ordinary code block, byte for byte.

- **What counts as a fence is bower's, not `CommonMark`'s.** A `bowery`
  fence is found the way the kernel finds every fence: three or more
  backticks at the start of a line, indentation ignored. So a ```` ```bowery ````
  shown inside a `~~~` fence, or left inside a multi-line `<!-- … -->`, is
  still checked and replaced, and one indented in a list item loses its
  indentation. Show an example inside a longer backtick fence, which bower
  does skip, and delete a draft table rather than comment it out.

In *Rust for Failures*, `make bowery-fetch` and `make bowery-check` pin and
prove the vendored build, and `make bowery-e2e` plays both of the book's
tables in the rendered HTML.

### 17.2 The REPL control: a transcript the reader continues

A chapter that builds something interactive can let the reader type at it.
The chapter writes the code as ordinary blocks: a `Session` with one method,
`eval(&mut self, line: &str) -> String`, that does no I/O; a terminal shell
over stdin and stdout; and `#[wasm_bindgen]` attributes behind a feature.
Bower generates none of it (§ 15.2). Then a transcript:

````markdown
<!-- bower repo="hello-playbook" repl="cargo run -q --example repl" -->
```text
> Ada
Hello, Ada!
```
````

- **Bound like an output.** The block binds to the nearest preceding step of
  its repo, or to `step="…"`, and carries no tree, line, cell, exercise,
  output or claim key. Its step must compile (`ReplNeverRuns` otherwise).
  It writes nothing, and the lock records it line by line.
- **Checked like an output.** `bower verify` runs the command in the step's
  tree with every input on stdin, and compares what it printed with every
  reply. Drift fails the book at the block's line. `--record` never writes a
  transcript: only the author can place replies between inputs.
- **HTML gets a prompt.** `[repos.<name>] repl_build` is the command that
  builds a step's tree to a wasm module, `{out}` its output directory. At
  `publish --target html` bower runs it in each bound step's tree, refuses
  output that exports no `Session`, and writes the module under
  `repl/<repo>/<seq>/` beside a `repl/repl.js` it ships. The page replays the
  transcript's inputs into a fresh `Session`, then adds a prompt. Without
  `repl_build`, without the module (`file://`, plain `mdbook build`), or with
  script off, the transcript is the control.
- **The prompt is the program's.** Input lines start with `>` unless the
  directive names another: `prompt="hand>"` makes `hand> AS KD` an input,
  and the page's control shows `hand>`. A prompt on any other block is
  refused (`MissingKey repl`).
- **Paper gets the transcript.** The epub and the PDF print it as text.
- **Not a Rust REPL.** No compiler runs in the page. The reader drives the
  chapter's own command language through one seam.

## 18. Section media: recordings bound to the book

A recording of a chapter has three facts the book does not hold: which file
it is, where in the file a section starts, and what the section said on the
day it was recorded. The third goes stale silently. A **media sheet** holds
all three (EPIC-26).

- **A section** is an ATX heading outside any fence or HTML comment, with the
  text down to the next heading of any level. Its id is the anchor mdBook
  gives that heading, a `{#id}` included; bower computes it by mdBook's rule
  and pins the rule against a real build. Text above the first heading belongs
  to no section.
- **The sheet** for `src/x.md` is `media/x.media`, in the line format of
  `.bower/steps` (§ 7): a `format 1` header, `#` comments, one mark per line.

  ```text
  mark  := ("audio" | "video") anchor field*
  anchor := <section id> | "step:" <step id>
  field := file="…" | at=m:ss[.mmm] | at=h:mm:ss[.mmm] | text=<16 hex digits>
         | poster="…" | captions="…"          (the last two: video only)
  ```

  `file`, `poster` and `captions` are plain paths under `media/files/`.
- **A mark ends** where the next mark in the same file starts, in any chapter,
  or at the end of the file. Within one sheet, times in one file increase.
- **`MediaPlan` is its own fold**, over the book and the plan. `plan()` never
  sees a sheet: no lock line, tree, tag or SHA moves because a chapter was
  read aloud. Its errors are located in the sheet: `MediaParse`,
  `MediaBadTime`, `MediaUnknownSection`, `MediaUnknownStep`, `MediaDuplicate`,
  `MediaOutOfOrder`.
- **Staleness.** `text=` is the digest of what a listener could hear: the
  section's source without its directive lines, blank lines and trailing
  spaces. Code stays in. `bower media --record` writes it, and is the author's
  signature: bower cannot hear. A mark without one is *unstamped*, which is
  reported and is not drift. A section with no mark is *unnarrated*, and that
  is not an error.
- **Bower opens no recording**, generates none, and computes no timestamp.
- **The page.** HTML gets a control under each bound heading, a link that
  `media/media.js` turns into a button and one player; a video is a `<video>`.
  Paper gets one line linking to the hosted section, or nothing without
  `site`. The files travel with the site under `media/files/`.

---

*Spec drafted against pkcore @ HEAD 2026-08-31 (DIARY.md, docs/deconstruct,
scripts/build_epub.sh, src/play/game.rs). Draft 0.2: system named Bower;
added display markers (§ 3.4), publishing roadmap (§ 13), authoring bridges
(§ 14); notebook target (§ 15); reader environments via devenv (§ 16); embedded apps (§ 17); section media (§ 18).
**Phase 1 is built**: the `bower` workspace
ships `bower-core` and `bower-testkit` — 73 tests, clippy-pedantic clean, spec
§ 9's rank saga as an executable fixture, § 15 play cells bound in the plan,
full state coverage over (op × expect × mechanism). Next: Phase 2 replay.*
