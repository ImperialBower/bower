# EPIC-24: One File, Several Fences (PART)

## Summary

- **Builds:** a `part="name"` directive key that lets one block's code be
  written as several fences with prose between them. The fences are joined
  into one write to one file, in one step.
- **Why:** a chapter that wants to walk a reader through a file a few lines at
  a time cannot do it today. Splitting a `create` into a `create` plus
  `append`s in one step is refused, and splitting it across steps needs
  commits whose trees cannot compile. So authors write plain fences, which
  nothing checks.
- **Shape:** the extraction pass in `bower-core` folds a run of part blocks
  into one `Block` before steps are grouped, keeping each part's location and
  line range. The plan then produces one `BlockDisplay` per part, so the
  preprocessor gives each fence its own source-link header without a change
  to how it finds fences.
- **Proves it:** `hello-playbook` ch04's `greet-lib` block for `src/lib.rs` is
  rewritten as two parts. Replay produces the same commit SHAs, and
  `bower.lock` moves only ch04's later line numbers. Kernel tests pin the
  joins and every refusal.
- **Status:** Built, 31 October 2026, on `f5e6789`. Every phase done. The
  lock is identical except ch04's later anchor line numbers (see Exit
  criterion 3); all 35 replayed refs keep their SHAs.

---

## Context

### Why the obvious spellings fail

A tree block's `op` decides how it touches its file
(`bower-core/src/step.rs:241`). `create` and `replace` are whole-file touches;
`append` and `region` are partial. `composes` (`bower-core/src/step.rs:274`)
lets two touches share a file in one step only when neither is whole, and
`check_duplicate_files` (`bower-core/src/step.rs:288`) reports
`DuplicateFileInStep` otherwise. So this step is refused:

````markdown
<!-- bower repo="r" step="s" file="examples/pkenv.rs" -->
```rust
use std::env;
```
<!-- bower repo="r" step="s" file="examples/pkenv.rs" op="append" -->
```rust
fn main() { … }
```
````

Moving the `append` into its own step fails differently: the first step's tree
is `use std::env;` alone, an example with no `main`, so its `verify`
(`cargo test`) cannot build it. A fragment that opens `fn main() {` and leaves
it open is worse. And an `append` before the file exists is `FileNotCreated`
(`bower-core/src/tree.rs:210`).

`include` plus `show=` (spec § 14.3, `bower-spec.md:713`) reuses one block
under several slices. But each `include` directive is its own tree block, so
three of them are three `create`s of one file. Marking the later ones
`op="none"` makes them `Op::Prose`, which the plan skips for display
entirely (`bower-core/src/plan.rs:187`), so they render unchecked.

### How a fence reaches the page today

- `extract` (`bower-core/src/block.rs:82`) scans each chapter in order, and
  `scan_chapter` (`bower-core/src/block.rs:93`) pairs each directive with the
  fence after it (`capture_block`, `bower-core/src/block.rs:196`). `resolve`
  (`bower-core/src/block.rs:276`) then turns the pair into a `Block`
  (`bower-core/src/block.rs:27`), which has one `loc` and one `content`.
- `group` (`bower-core/src/step.rs:69`) merges blocks that share a `step` id.
- The plan folds each step, then runs `display::analyze`
  (`bower-core/src/display.rs:72`) and `display::resolve_ranges`
  (`bower-core/src/display.rs:203`) once per tree block, producing one
  `BlockDisplay` (`bower-core/src/display.rs:50`) per block
  (`bower-core/src/plan.rs:185-199`).
- The preprocessor finds a fence's display by the directive's line number:
  `blocks_by_line` (`bower/src/render.rs:854`) keys every `BlockDisplay` on
  `display.loc.line`. `push_header` (`bower/src/render.rs:202`) prints the
  `footer` (`bower/src/render.rs:428`) above the fence, and `body_lines`
  (`bower/src/render.rs:244`) applies show-marker elision.

That last point carries the design. **If the plan emits one `BlockDisplay` per
part, each carrying its part's own `loc`, the renderer already does the right
thing for every fence.**

### Where this came from

The request came from drafting *Rust for Failures*
(`books/rust4failures/src/1stPerspective/ch01a-scratch.md`, a walk through
`examples/pkenv.rs`). **No bower exit criterion needs that book.** The feature
is proven on `books/hello-playbook` and in kernel tests only.

### What this EPIC does not do

- **Parts across chapters.** A part group lives in one chapter. A file that
  grows across chapters already has `region` and `append`.
- **`include` on a part.** A library block is one fence. Part groups are
  inline only.
- **Non-text ops.** `delete`, `copy`, and `none` write no lines to split.
  Output blocks, play cells, block-form exercises and `pr` blocks are
  `Op::Prose` (`bower-core/src/block.rs:405`) and cannot take `part`.
- **Reordering.** Parts join in document order. There is no `order=` key.
- **Moving free functions.** `block.rs`, `step.rs`, `display.rs`, and `plan.rs`
  already hold free functions (`extract`, `group`, `analyze`, `resolve_ranges`,
  …). This EPIC's new code goes in `impl` blocks and leaves the existing free
  functions alone (see Compatibility).

---

## Status

| Component | Status |
|---|---|
| `part` key parsed on `Directive` | ✅ |
| Bare continuation directive (`<!-- bower part="…" -->`) inherits from its head | ✅ |
| Part groups folded into one `Block` before `step::group` | ✅ |
| Part refusals (orphan, duplicate name, foreign key, non-text op, language mismatch, `include`) | ✅ |
| One `BlockDisplay` per part, ranges anchored in order | ✅ |
| Continuation header: file, range, "part k of n" | ✅ (checkout line after the last part only) |
| Spec § 3.2 key table and § 3.3 text | ✅ (and § 6.1) |
| `hello-playbook` ch04 `greet-lib` split into two parts, SHAs unchanged | ✅; lock changes only in ch04 line numbers after the split |

---

## Goals

- Let an author write **one file as several fences**, with prose between them,
  and have bower treat the fences as **one block**: one write, one step, one
  commit, verified like any other block.
- Give every part fence its own **line-anchored source link**, so a reader on
  part 2 lands on part 2's lines.
- Keep the continuation **cheap to type**: `<!-- bower part="main" -->` and
  nothing else.
- Change **nothing** for a book that does not use `part`: same lock, same
  trees, same SHAs, same rendered pages.

## Scope

1. **Head.** A *head* is a tree block whose directive carries `part="name"`.
   Its op must write text: `create`, `replace`, `append`, or `region`. It
   carries every other key as usual (`repo`, `file`, `step`, `msg`, `expect`,
   `branch`, …).
2. **Continuation.** A *continuation* is a directive whose only keys are
   `part` and, optionally, `show`. It inherits the head's `repo`, `file`, `op`,
   `region`, `step`, `expect`, `hidden`, and line keys. Any other key on a
   continuation is `PartForeignKey`.
3. **Group.** A head and the continuations after it form a *part group*. The
   group ends at the next bower directive that is not a continuation, or at
   the end of the chapter. Prose and plain fences between parts are fine.
4. **Orphan.** A continuation with no open group is `PartWithoutHead`.
5. **Names.** `part` must be non-empty. Two parts with the same name in one
   group are `DuplicatePart`.
6. **Language.** Each part's fence info must have the same first token as the
   head's (`rust` and `rust,ignore` match; `rust` and `toml` do not). A
   mismatch is `PartLanguageMismatch`.
7. **Join.** The group becomes one `Block`: the head's keys, its `loc`,
   `seq_in_book` and `heading`, and its `content.info`. The block's
   `content.lines` are every part's lines, concatenated in document order. The
   tree, the step, and the lock see exactly that block.
8. **Display.** Show markers (`// bower:show …`) work inside a part. A span
   must open and close in the same part: one that does not is the existing
   unclosed or orphan-end marker error, raised per part. `show=` on a part
   filters that part's spans.
9. **Ranges.** Each part's lines are anchored in the materialized file in
   order, each search starting after the previous part's range. A short part
   like a lone `}` cannot bind to an earlier match.
10. **A single part is legal.** A head with no continuation is an ordinary
    block that happens to be named.

---

## Domain map

| Domain concept | Code construct | Status |
|---|---|---|
| A fence the reader sees | `BlockContent` (`bower-core/src/block.rs:17`) | ✅ |
| One write to one file | `Block` (`bower-core/src/block.rs:27`) | ✅ |
| A piece of that write, on its own fence | `Part` | ❌ |
| The pieces as one write | `PartGroup` → one `Block` | ❌ |
| What a fence shows and where it lands | `BlockDisplay` (`bower-core/src/display.rs:50`) | ✅, one per block; ❌ one per part |
| A fence's header | `footer` (`bower/src/render.rs:428`) | ✅; 🟡 no "part k of n" |

---

## Design

### The key

`bower-core/src/directive.rs`: one new field and one parser arm, beside `show`
(`bower-core/src/directive.rs:204`, arm at `:300`):

```rust
pub struct Directive {
    // …
    /// `part="name"` — this fence is one piece of a block written as
    /// several fences (EPIC-24). On a tree block it opens a part group; alone
    /// (with at most `show`) it continues the open one.
    pub part: Option<String>,
}
```

`overlaid_on` (`bower-core/src/directive.rs:354`) does not carry `part`: an
`include` with `part` is refused (Scope, "What this EPIC does not do").

### `Part` and the joined `Block`

`bower-core/src/block.rs`: `Block` gains one field. An ordinary block has an
empty `parts`; nothing that ignores it changes behavior.

```rust
/// One fence of a block written in parts: where its directive sits, and which
/// of the block's `content.lines` it holds.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Part {
    pub name: String,
    pub loc: Location,
    pub info: String,
    /// Half-open range into the joined block's `content.lines`.
    pub lines: std::ops::Range<usize>,
    pub show: Option<String>,
}

pub struct Block {
    // …
    /// Empty for an ordinary block. For a block written in parts, one entry
    /// per fence in document order; `content.lines` is their concatenation.
    pub parts: Vec<Part>,
}

impl Block {
    /// The block as each part's fence: the same keys, that part's `loc`,
    /// `info`, `show`, and lines. An ordinary block yields itself.
    #[must_use]
    pub fn fences(&self) -> Vec<Block> { … }
}
```

**Why fold early, in extraction, rather than teach steps about parts?** The
whole point is that parts are *one* write. Folding before `step::group` means
`touches`, `composes`, the tree fold, the lock, branches and merges never
learn the word. The alternative, a new `TouchKind::Part` that composes with
itself, would spread the concept into `step.rs`, `tree.rs`, and the merge
conflict check (EPIC-09 Decision 4) for no gain.

### Folding the group

`scan_chapter` (`bower-core/src/block.rs:93`) already walks a chapter's
directives in order. It gains an open-group slot. A head opens it. A
continuation is resolved against the head's directive (head keys overlaid,
then the continuation's `show`) and pushed onto it. Any other directive, or
the end of the chapter, closes it. Closing hands the head block and its
continuations to:

```rust
/// Folds a run of part fences into the one block they write.
pub(crate) struct PartGroup;

impl PartGroup {
    /// Join `head` and `rest` into one block, or report why not.
    /// Refusals: duplicate name, language mismatch.
    pub(crate) fn join(head: Block, rest: Vec<(Part, Vec<String>)>, errors: &mut Errors) -> Block { … }
}
```

`seq_in_book` advances once per group, not per part, so a book's step order is
the same whether a block is split or not.

### One display per part

`bower-core/src/plan.rs:185-199` changes from "one `BlockDisplay` per tree
block" to "one per fence":

```rust
for b in &s.blocks {
    if matches!(b.op, Op::Prose | Op::Delete | Op::Copy) {
        continue;
    }
    let mut floor = 0;
    for fence in b.fences() {
        let mut d = display::analyze(&fence, &mut errors);
        display::resolve_ranges_from(&mut d, &materialized, keep, &s.id.0, floor, &mut errors);
        floor = d.ranges.iter().flatten().map(|r| r.end).max().unwrap_or(floor);
        displays.push(d);
    }
}
```

`resolve_ranges_from` is today's `resolve_ranges`
(`bower-core/src/display.rs:203`) with a starting line for `find_window`
(`bower-core/src/display.rs:241`). `resolve_ranges` stays as the `floor = 0`
case. Each `BlockDisplay` carries its part's `loc`, so `blocks_by_line`
(`bower/src/render.rs:854`) finds every part fence with no change.

### The header on a continuation

Three full headers stacked down a page repeat the step number, the diff link,
and the browse link three times. A continuation's header names only the file,
its own range, and its place:

```text
💾 examples/pkenv.rs · L3–L5 · part 2 of 3
```

The head keeps today's full header. `BlockDisplay` gains
`part: Option<(usize, usize)>` (index, count), set by the plan, and `footer`
(`bower/src/render.rs:428`) branches on it. This is Phase 3 and optional:
Phase 2 alone renders correct, if repetitive, headers.

### Errors

Four new `BowerError` variants (`bower-core/src/lib.rs:71`), each carrying the
continuation's `loc`, with `Display` arms beside `UnknownShowSpan`
(`bower-core/src/lib.rs:447`):

```rust
/// A `part` continuation with no head before it in the chapter.
PartWithoutHead { loc: Location, name: String },
/// Two parts of one group share a name.
DuplicatePart { loc: Location, name: String },
/// A continuation carried a key other than `part` or `show`, or a head
/// carried `part` on an op that writes no text, or with `include`.
PartForeignKey { loc: Location, key: String },
/// A part's fence language differs from its head's.
PartLanguageMismatch { loc: Location, head: String, part: String },
```

---

## Work Items

### Phase 0 — Prerequisites

- [ ] **0a.** Confirm `make` is green at `38f0f00` before starting, so any red
  is this EPIC's.

### Phase 1 — Parse and fold (kernel)

- [ ] **1.** `Directive::part` and its parser arm
  (`bower-core/src/directive.rs:204,300`). Test
  `parse__part_key_is_read`.
- [ ] **2.** `Part`, `Block::parts`, `Block::fences`
  (`bower-core/src/block.rs:27`). Every existing `Block` literal in the
  kernel's and testkit's tests gains `parts: Vec::new()`.
- [ ] **3.** Open-group slot in `scan_chapter`
  (`bower-core/src/block.rs:93`). Continuation detection: a directive whose
  keys are exactly `part` (+ optional `show`).
- [ ] **4.** `PartGroup::join`. Tests in Test Plan, kernel section.
- [ ] **5.** The four error variants and their `Display` arms
  (`bower-core/src/lib.rs:71,447`).
- [ ] **6.** Testkit: a part-group fixture and every refusal as a fixture
  (`bower-testkit`, beside the existing error-case fixtures). Property test:
  splitting any create block's lines at any cut points into a part group
  yields the same plan, ignoring `Block::parts` and the display list.
- [ ] **7.** `cargo test -p bower-core && cargo test -p bower-testkit && make purity`.

### Phase 2 — One display per part

- [ ] **8.** `display::resolve_ranges_from` with a floor
  (`bower-core/src/display.rs:203,241`). Test
  `resolve_ranges_from__skips_matches_before_the_floor`.
- [ ] **9.** Plan loop over `Block::fences`
  (`bower-core/src/plan.rs:185-199`). Test
  `plan__part_group_yields_one_display_per_fence_in_order`.
- [ ] **10.** Preprocessor test: a chapter with a three-part head renders three
  fences, each with a header whose range is its own
  (`bower/src/render.rs`, beside `footer__names_the_file_and_line_range` at
  `:1261`).
- [ ] **11.** `make`.

### Phase 3 — Continuation header

- [ ] **12.** `BlockDisplay::part` set by the plan. `footer` short form for a
  continuation (`bower/src/render.rs:428`). Tests
  `footer__continuation_names_file_range_and_place` and
  `footer__head_of_a_part_group_is_unchanged`.
- [ ] **13.** `make`.

### Phase 4 — Spec and sample book

- [ ] **14.** `bower-spec.md` § 3.2: `part` row in the key table
  (`bower-spec.md:122-142`). § 3.3: a third paragraph after `append`
  (`bower-spec.md:178`) naming parts as the in-chapter split. § 6.1: the four
  refusals (`bower-spec.md:389-396`).
- [ ] **15.** `books/hello-playbook/src/ch04-tests-and-failing-on-purpose.md`:
  split `greet-lib`'s `src/lib.rs` block (`:10-24`) into
  `part="header"` (doc comment, `mods` markers), the existing paragraph about
  the `mods` region (`:26-29`) moved between, and `part="greet"`.
- [ ] **16.** `make plan`. `git diff books/hello-playbook/bower.lock` changes
  only the line numbers of ch04's anchors after the split.
- [ ] **17.** `make slow` (real mdBook build, 25-step verify sweep) and
  `make ship-hello` dry run: same tags, same SHAs as before the split.
- [ ] **18.** `make`.

---

## Test Plan

Kernel (`bower-core`):

- `parse__part_key_is_read`: `part="x"` lands in `Directive::part`.
- `extract__part_group_joins_into_one_block`: head + two continuations →
  one `Block`, three `Part`s, lines concatenated in order, head's `loc`.
- `extract__continuation_inherits_head_keys`: a bare continuation's fence
  lands in the head's file, step, and op.
- `extract__group_ends_at_the_next_directive`: a non-part directive between
  parts closes the group; the continuation after it is `PartWithoutHead`.
- `extract__continuation_without_head_is_refused`: `PartWithoutHead`.
- `extract__duplicate_part_name_is_refused`: `DuplicatePart`.
- `extract__continuation_with_tree_key_is_refused`: `file=` on a
  continuation → `PartForeignKey { key: "file" }`.
- `extract__part_on_delete_is_refused`: `PartForeignKey { key: "part" }`.
- `extract__part_with_include_is_refused`: likewise.
- `extract__part_language_mismatch_is_refused`: `rust` head, `toml` part.
- `extract__parts_do_not_cross_chapters`: a continuation first in chapter 2
  after a head in chapter 1 is `PartWithoutHead`.
- `group__part_group_is_one_touch`: a three-part `create` in a step with
  another file's `create` raises no `DuplicateFileInStep`.
- `display__show_span_cannot_cross_parts`: a `bower:show` opened in part 1
  and closed in part 2 reports unclosed in part 1 and orphan end in part 2.
- `resolve_ranges_from__skips_matches_before_the_floor`: a part of one `}`
  binds after the previous part, not to an earlier `}`.
- `plan__part_group_yields_one_display_per_fence_in_order`: three displays,
  each `loc` its fence's, ranges contiguous for a `create`.
- Property, testkit: a create block cut into a part group at arbitrary points
  plans to the same lock text and the same tree as the uncut block.

Preprocessor (`bower`):

- `render__each_part_fence_gets_its_own_range`: three fences, three headers,
  three ranges.
- `footer__continuation_names_file_range_and_place` (Phase 3).
- `footer__head_of_a_part_group_is_unchanged` (Phase 3).

## Key Files

| File | Role |
|---|---|
| `bower-core/src/directive.rs` | the `part` key |
| `bower-core/src/block.rs` | `Part`, `Block::parts`, `Block::fences`, group folding in `scan_chapter`, `PartGroup` |
| `bower-core/src/lib.rs` | four new `BowerError` variants |
| `bower-core/src/display.rs` | `resolve_ranges_from` |
| `bower-core/src/plan.rs` | one `BlockDisplay` per fence |
| `bower/src/render.rs` | continuation header (Phase 3) |
| `bower-testkit/` | part fixtures and the split-equivalence property |
| `bower-spec.md` | § 3.2, § 3.3, § 6.1 |
| `books/hello-playbook/src/ch04-tests-and-failing-on-purpose.md` | the proof |

## Reuse (do NOT recreate)

- `capture_block` (`bower-core/src/block.rs:196`): reads each part's fence,
  exactly as for any directive.
- `Directive::overlaid_on` (`bower-core/src/directive.rs:354`): the
  self-wins/defaults-fill merge a continuation needs against its head.
- `display::analyze` (`bower-core/src/display.rs:72`): unchanged, run per
  fence; it already reports unclosed and orphan markers per block.
- `find_window` (`bower-core/src/display.rs:241`): gains a start index, not a
  rewrite.
- `blocks_by_line` (`bower/src/render.rs:854`) and `body_lines`
  (`bower/src/render.rs:244`): already per directive line; they need no
  change for Phase 2.

## Compatibility

- **Preserves:** every book without `part`. Same lock, trees, SHAs and pages.
  `bower.lock` format is unchanged even for books that use `part`: a group is
  one block, so the lock's per-step line (`books/hello-playbook/bower.lock:4`)
  reads the same.
- **Adds:** one directive key, four error variants, `Block::parts`,
  `BlockDisplay::part` (Phase 3).
- **Breaks:** code that builds `Block` or `BlockDisplay` with a struct
  literal (kernel and testkit tests) must add the new fields. Both are
  `bower-core` public types, so this is a minor-version change, noted in the
  CHANGELOG.
- **"Part" names two things.** EPIC-17's book parts (`PartMark`,
  `BookSource::parts`) group chapters; this EPIC's fence parts (`block::Part`,
  `part="…"`) split one block. The two never meet.
- **Free functions:** `block.rs`, `step.rs`, `display.rs`, and `plan.rs`
  contain free functions today. New code here goes in `impl` blocks
  (`PartGroup`, `Block::fences`). `resolve_ranges_from` is a method on
  `BlockDisplay`; the free `resolve_ranges` stays as its `floor = 0` case.
  Moving `resolve_ranges` itself is a separate, breaking change.

## Dependencies

- **Blocks:** nothing.
- **Built on:** EPIC-03 (preprocessor, headers by directive line), spec § 3.4
  display markers and line-anchored links.
- **Related:** EPIC-09 (merges compose touches: untouched, because a part group
  is one touch), EPIC-11 (output blocks: cannot take `part`).

## Verification

```bash
make                     # fmt, build, test, lint, docs, purity
make plan && git diff books/hello-playbook/bower.lock   # only ch04 line numbers move
make slow                # real mdBook build + 25-step verify sweep
make book                # eyeball ch04: two fences, two headers, prose between
make ship-hello          # dry run: tags and SHAs unchanged
```

Exit criteria:

1. A part group in a chapter becomes one block: one write, one step, one
   commit, `cargo test` on that commit's tree as usual.
2. Each part fence renders with a header naming its own line range in the
   generated file.
3. `hello-playbook` with `greet-lib` split into parts replays to the same
   commit SHAs as before. Its `bower.lock` differs only in the line numbers of
   ch04's later anchors: a split adds at least three lines (a closing fence, a
   continuation directive, an opening fence), and the lock records anchors by
   line. Commits name steps by id, never by line, so no SHA moves.
4. Every refusal in Scope is a kernel error with the continuation's chapter
   and line.
5. `make` is green; `bower-core` still has zero dependencies (`make purity`).
