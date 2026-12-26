# Technical Debt

> Maintained by the `/backlog` skill. Items tagged 🤖 were proposed by automated
> review — review and edit them; they are suggestions, not facts.
>
> Created 1 September 2026 at `b3def07`. Re-checked 13 September 2026 at
> `d8f24a4`: EPIC-11 closed two 🤖 findings; the other four were re-read against
> the code and still stand. Re-checked 15 September 2026 at `f765897` against
> EPIC-09: PR #8 closed one more of its items (a branch off main's last
> step); the thirteen still open were re-read against the code and stand.
> The same day, the first deep automated review ran over the whole workspace
> and added thirteen 🤖 findings. Two were fixed the same day (a `site_branch`
> that git reads as `--mirror`, reproduced first; and a Pages enable never
> retried); eleven are open.
> Re-checked 18 September 2026 at `d2f04c6`: verification is parallel now
> (`1715314`, fixed in `d2f04c6` after a review found its workers still took
> turns), which closes the sequential-verification item. Three 🤖 notes on the
> new worker pool were added, and the line references into `verify.rs` were
> refreshed. Later the same day, `verify` gained a per-command timeout,
> `--jobs`, and a stop on the first error, which closed the timeout finding
> and two of the three worker-pool notes. The third is narrowed to the stale
> `target/`, and a new note records what the timeout costs Ctrl-C.
> Last substantive refresh 5 September 2026, after
> the first real Phase 5 book, which turned up four defects before it served a
> single page — the book-name fallback, a garbled refusal message, a
> `--force-with-lease` that could never push twice, and a site branch that was
> pushed but never served. All four are fixed.
>
> Re-checked 26 October 2026 at `33bbc52`: EPIC-22's `bower branch-report`
> (PRs #18, #19) added two 🤖 notes from its first real report. Nothing else
> was re-read against the code; the deep review was not re-run.
>
> Re-checked 10 November 2026 at `aabeeea`, after EPIC-24 and EPIC-25: still
> no code markers. Two 🤖 notes added under § Sweep, 10 November 2026 — the
> REPL control's unscripted browser check, and the free-function count. No
> other item was re-read against the code; the deep review was not re-run.
>
> 11 November 2026 at `0f14e80`: the deep review re-ran over the whole
> workspace — twenty-seven new 🤖 items under § Deep review, 11 November
> 2026, and new evidence on `ConflictingRepoInStep` (it cannot fire). Older
> items were not re-read.
>
> Re-checked 24 November 2026 at `0943067`: still no code markers. Nothing
> new since § From the Aikido scan, 21 November 2026; older items were not
> re-read and the deep review was not re-run.
>
> Re-checked 27 November 2026 at `20b44de` plus EPIC-14 Phase 4 in the
> working tree: still no code markers. Added § From EPIC-14, five decided
> limits from its corrigenda. Older items were not re-read and the deep
> review was not re-run.
>
> 27 November 2026, later, at `e08a62f` (EPIC-14 merged as PR #30): its
> pre-merge `/code-review` found nine items, all fixed before the merge, so
> none is recorded here. One of them narrowed the recovery item below. Still
> no code markers.
>
> Re-checked 30 November 2026 at `d542f9d`, after EPIC-29 Phases 1–2 (PRs
> #31, #32). Added § From EPIC-29: four decided limits from its corrigenda
> and scope. The Aikido scan itself is tracked in
> [`SECURITY_Aikido_Findings.md`](SECURITY_Aikido_Findings.md), not here.
> Two older items now overlap planned EPIC-29 work and say so:
> - the site commit and the user's global git config (Phase 3b);
> - the stale `target/` in old work directories (Phase 2 made the whole
>   directory stale).
>
> Still no code markers. Older items were not re-read, and the deep review
> was not re-run.
>
> Re-checked 6 December 2026 at `2ad2694`, after EPIC-29 Phase 3 (PR #34).
> Added two Phase 3 limits to § From EPIC-29, and one 🤖 note under
> § Aikido triage, 6 December 2026, from a new SAST finding. Still no code
> markers. Older items were not re-read, and the deep review was not re-run.
>
> Re-checked 6 December 2026 at `4c88d7b`, after EPIC-29 Phase 4 and the
> `3dd9195` fixes. Their limits were already written in by those commits
> (§ From EPIC-29, § Aikido triage). The `gh release upload` path that
> `3dd9195` split into `main.rs` is still run by no test; the older release
> item covers it. Still no code markers. Older items were not re-read, and
> the deep review was not re-run.
>
> Re-checked 23 December 2026 at `a6b7a93`, after EPIC-29 and EPIC-30
> shipped. Four symlink and timeout items that EPIC-29 fixed are closed, each
> re-read against the code. Added § From EPIC-30. The site-commit, `repl_build`
> and `test_fail` items were narrowed. Other older items were not re-read, and
> the deep review was not re-run.
>
> Re-checked 23 December 2026 at `1ba0971`, after PR #44 (bowery 0.4, pkcore
> 0.25, Rust 1.100.1): nothing new, and still no code markers. The site-commit
> and `bower.toml` fingerprint items were re-read, then fixed the same day. Other items
> were not re-read, and the deep review was not re-run. EPIC-26's six limits
> are on its unmerged branch, `epic-26-section-media`.
>
> Re-checked 24 December 2026 at `4f8025c`: the stepping-stone item is closed.
> 89 items are open, and there are still no code markers. Five were re-read
> against the code and stand: `jobs == 0`, packed refs in `status`, `nest_svg`,
> `check_fonts`, and two regions with one name. Other items were not re-read,
> and the deep review was not re-run.
>
> Re-checked 24 December 2026, later, at `8c73f57`, after the 0.3.0 release:
> no new items, 89 still open, no code markers. The `#[deprecated]` wrappers
> can go now that 0.3.0 is tagged. Other items were not re-read, and the deep
> review was not re-run.
>
> There are **no `TODO`, `FIXME`, `HACK`, or `XXX` markers anywhere in this
> codebase**, so nothing here came from a code comment. (The one `TODO` in the
> repo is book prose — `books/rust4failures/src/prelude/ch00e-the_plan.md:46` —
> tracked in `BACKLOG.md`, not here.) Most items were written
> down deliberately in an EPIC corrigendum at the moment the shortcut was taken;
> the rest were found by `make ayce`.

## Tracked debt

- [x] ~~**`bower verify`'s default work directory was inside the workspace.**~~
  Closed 3 September 2026. `--work` defaulted to `target/bower-verify`, which
  put the scratch cargo package inside the book's own workspace; cargo refused
  to build it and all twenty of the sample book's true claims reported false.
  The default now lives under the system temp directory, keyed by book, and a
  nested work directory stops with a named error rather than judging the book
  (`bower/src/verify.rs`, `default_work_dir` and `nested_workspace`).

- [ ] **`bower verify` does not run the book's own gate.**
  `books/hello-playbook/bower.toml` declares `check = "cargo check"` and
  `verify = "cargo test"`. Neither runs `cargo fmt --check` or clippy, so the
  generated repo can fail `make ayce` while every step verifies clean. This is
  not hypothetical: it happened, and was caught by eye rather than by the tool
  (EPIC-02 corrigendum items 4 and 5). The obvious fix — point `verify` at
  `make ayce` — does not work, because the `Makefile` does not exist until step
  3 and `make audit` needs `cargo-audit` and `cargo-deny` installed. Likely
  shape: a list of verify commands per step range, or a `verify_from = "<step>"`
  key.

- [x] ~~**Multi-repo books are untested.**~~ Closed 2 September 2026 by
  `bower/tests/multi_repo.rs`. The gap was hiding a real bug — see
  `docs/DEFECT_Review_Findings.md` item 2.

- [ ] **The push gate identifies a book by its directory basename.**
  `replay::book_name` is `book_root.file_name()`, so two books in different
  directories that happen to share a basename would each pass the other's
  `STEPS.md` marker check in `bower push`. Narrow, but the gate is the one place
  in this project where a wrong answer costs somebody else's repository. A
  stronger identity — a `book_id` in `bower.toml`, or the `github` remote itself
  — would close it. Flagged by review, not yet verified.

- [ ] **`bower push` does not consider lock drift.**
  `plan_push` refuses an unbuilt or stale *repository*, but ignores a stale
  `bower.lock`. What gets pushed is still correct, because `repo_drift` compares
  against the current plan — so this is a warning worth printing rather than a
  bug. Flagged by review, not yet verified.

- [ ] **The preprocessor has never seen a `README.md` chapter.**
  mdBook treats `README.md` specially, rendering it as `index.html`.
  `mdbook::chapter_path` prefixes whatever `path` the JSON carries with `src/`,
  and `trailers::html_name` maps `.md` to `.html` — neither knows about that
  rename, so a book with a `README.md` chapter may produce a `Book-Url` that
  404s. No current book has one. Flagged by review, not yet verified.

- [x] ~~**Verification is sequential.**~~ Closed 18 September 2026
  (`1715314`, `d2f04c6`). `run_steps` (`bower/src/verify.rs`) runs steps on
  four `std::thread::scope` workers, each with its own `tree-NNN` per step and
  its own `target-N`. Every step builds the same package name, so one shared
  target directory would let a step run another step's binary. Results come
  back in document order, so the first error reported is still the first
  step's. The toolchain probe runs under a lock, so two workers never race
  one rustup install. The first cut held the queue's lock across each step,
  so its workers took turns; a review caught it. Measured on the sample book:
  28–32 s on `main` to 15–17 s, not the 4–5× the first commit predicted. Four
  cargo builds at once compete for the same cores. The old "twenty steps in
  16 seconds" figure did not hold for the current book either.

- [x] ~~**No stderr snapshots for `compile_fail`.**~~ Closed 12 September 2026
  by EPIC-11. A book records what the compiler said in an `output="check"` or
  `output="verify"` fence; `bower verify` compares its normalized text and
  `--record` writes it (`bower-core/src/capture.rs`, `bower/src/record.rs`).
  Grounding it found that `bower verify` under `make` ignored every tree's
  toolchain pin, because rustup's cargo proxy exports `RUSTUP_TOOLCHAIN` to its
  children; `run` now removes it.

- [ ] **File modes are inferred from a shebang.**
  The kernel does not model file modes — `FileBody` is text or bytes
  (`bower-core/src/tree.rs:15`) — so `bower/src/materialize.rs` marks a file
  executable when it starts `#!`. That covers `bin/security-scan` and nothing
  else. A book needing an executable without a shebang has no way to say so;
  the honest fix is a `mode=` directive key in the kernel, not a longer
  heuristic (EPIC-01 corrigendum item 2).

- [ ] **The `template/` directory has no test.**
  `books/hello-playbook/template/` is applied as step 0 by
  `bower/src/replay.rs`, and `bower verify` overlays it before checking a step
  — but nothing asserts its contents. A licence file deleted by accident would
  be noticed by nobody.

- [x] ~~**The epub elision rendering is designed but unbuilt.**~~ Closed
  2 September 2026 by EPIC-06: `bower publish --target epub` renders it, and the
  comment now carries the `full file:` link spec § 3.4 asked for.

- [ ] **One copyleft crate in the dependency tree.**
  `uluru` (MPL-2.0) arrives through `gix-pack` → `gix`, and is the only
  non-permissive licence in a workspace that is otherwise MIT OR Apache-2.0.
  MPL-2.0 is weak, file-level copyleft: using `uluru` unmodified as a dependency
  does not affect this workspace's own terms; modifying its files would. It is
  allowed explicitly in `deny.toml` with that reasoning written beside it, so it
  is a decision rather than an accident. Revisit if `gix` is ever swapped for
  `git2` (EPIC-01 corrigendum) or if a downstream consumer forbids copyleft
  outright.

- [ ] **`GitHubForge` is untested.**
  `bower/src/forge.rs`'s real implementation — every `gh api` call, both
  `git push` invocations, and now `publish_release`'s `gh release view` /
  `create` / `upload --clobber` — is executed by no test. This is the
  acknowledged last inch of EPIC-05: the *decisions* are tested against
  `FakeForge`, and the pure parts that could be extracted (`remote_url`,
  `state_from`, `is_not_found`, `release_absent`) were. What remains untested is
  the shelling-out itself, and it cannot be covered without a network and a
  repository we are willing to destroy.

  `bower push --execute` **has** now been run for real — `hello-playbook` is
  live with its `gh-pages` site — but the release path has not. The first
  `make ship-hello-execute` carrying a release will be its first real exercise,
  and `gh release view`'s "not found" wording is the one string that decides
  between creating a release and clobbering one.

- [x] ~~**`bower push` ships a site branch but never turns Pages on.**~~
  Closed 5 September 2026, the same day it was found. `Forge::enable_pages`
  runs after a site branch this run *created*, decides with the pure
  `pages_action`, and reports what it did. The rule it enforces is "never take
  a served site away from its owner": no Pages at all is created, Pages that
  has never built is repointed (the state a real repository was found in),
  Pages already pointed here is only asked to build, and a repository serving
  anything else is left alone and said so. Twelve tests, two of them driven by
  the exact API bodies GitHub returned before and after the manual fix. The
  original write-up follows, because the reasoning is why the shape is what it
  is.

  ~~Original:~~
  `push_site` creates and force-pushes `gh-pages`, and stops there. Nothing
  calls `PUT /repos/{repo}/pages`, so on a repository that has never served a
  site GitHub keeps whatever default it had and the URL in `[book] site` returns
  a 404. The failure is silent in the worst way: `bower push` reports
  `site  gh-pages — 46 files`, `status` reports `site  in sync`, and every
  claim the tool makes is true — the branch really is published — while the
  page a reader visits does not exist.

  Found 5 September 2026 on `folkengine/rust4failures`, the first site branch
  pushed to a repository nobody had configured by hand. GitHub reported
  `build_type: "workflow"` and `source.branch: "main"`: waiting on an Actions
  workflow that was never written, and pointed at the wrong branch regardless.
  `abstecker/hello-playbook` never showed it because its Pages settings were
  switched on manually before Bower ever pushed to it.

  Shape of the fix: when `push_site` creates the branch — the
  `RemoteState::Absent` arm it already distinguishes — follow it with
  `PUT /repos/{repo}/pages` carrying `build_type: "legacy"` and
  `source: {branch: <site_branch>, path: "/"}`. Only on create: a repository
  whose Pages are already configured, perhaps deliberately to a workflow, must
  not be reconfigured underneath its owner. A `409` saying Pages already exist
  is a success, not an error. The dry run should say `pages  will enable` so
  the one step that reaches outside git is visible before it happens.

  **Enabling is not sufficient**, and this is the half that is easy to miss.
  Pages builds on a *push* to its source branch. Bower pushes the branch and
  only then could configure Pages, so the push that would have triggered the
  build has already happened and no build is ever queued: `GET /pages` reports
  the right `build_type` and the right `source.branch`, `builds` is `[]`, and
  the URL 404s indefinitely. Verified 5 September 2026 on
  `folkengine/rust4failures` — correct settings, zero builds, and a live site
  one `POST /repos/{repo}/pages/builds` later. So the create path is: push the
  branch, `PUT /pages`, then `POST /pages/builds` once. Subsequent pushes need
  none of it, because by then a push to `gh-pages` is an event Pages listens
  for.

  Two smaller things belong with it. `bower status` cannot currently tell
  "branch pushed" from "site served", so it says `in sync` about a 404; a
  `GET /repos/{repo}/pages` reading `status` and `source.branch` would let it
  say "site branch pushed, but Pages serves `main`" instead. And this is one more reason the `GitHubForge` gap above keeps costing: the decision (enable
  or leave alone) is pure and testable against `FakeForge`, and only the `gh
  api` call itself is the last inch.

- [ ] **Nothing reports whether a published artifact is current.**
  `bower status` names lock, repo, and site drift. It says nothing about the
  `.pdf` and `.epub` in a book's `assets` directory, so a hand-run
  `bower push --execute` can attach an artifact rendered from an older book.
  Mitigated, not fixed: `make clean` wipes `books/*/published`, and
  `make ship-hello` re-renders both before it previews. The honest fix is an
  `ArtifactDrift` beside `SiteDrift`, digesting the same fingerprint the site
  marker already uses.

- [ ] **The epub cover is an SVG, and no reader has been tested.**
  `publish::compose_cover` always emits SVG, and pandoc embeds it as
  `EPUB/media/file0.svg`. That is legal EPUB 3 and renders in Apple Books and
  Calibre; Kindle and older EPUB 2 readers handle SVG covers unevenly, and none
  has been checked. A raster fallback — rendering the composed SVG to PNG when
  a raster cover is wanted — needs either a rasterizer dependency or a shell out
  to one, which is why it was not done.
  Since EPIC-21 the table stills share the risk: each ```` ```bowery ````
  block reaches the epub as an SVG (`EPUB/media/fileN.svg`), with no raster
  fallback, and has been looked at in Apple Books' engine only through the
  PDF and HTML.

- [x] **`theme/` and `book.toml` were outside the site fingerprint.**
  Found by EPIC-18 (its "Where each piece belongs"), closed by EPIC-19
  Phase 3 on 18 October 2026: `publish::theme_assets` lists `book.toml` and
  every file under `theme/`, and `site_assets` folds them in after the `src/`
  assets. Four tests under `theme_assets__` / `site_assets__`. Consequence:
  every book with a `theme/` reports its site stale exactly once after this
  lands; one `bower push` clears it.

- [ ] **A book's cover is outside every drift check.**
  Editing `cover.svg` or `cover.png` changes the epub and the PDF and nothing
  else. `site_fingerprint` covers the HTML render only, and correctly so — but
  it means no command anywhere will tell you the published artifacts no longer
  match the cover on disk. Subsumed by the artifact-drift item above.

- [x] ~~**Symlinks in a `template/` directory are followed.**~~ Closed by
  EPIC-29 Phase 1 (`444c507`, PR #31): `Materialize::template` resolves the
  directory through `BookPath` and walks it with `BookTree`, which refuses any
  link. Test: `build_refuses_a_symlinked_template_directory`. Was:
  A book cannot create a symlink — the kernel has no op for it — but
  `materialize::read_dir_recursive` follows one it finds while reading a
  configured `template/`, so a symlinked file would be copied by content into
  every generated repo. Related to `docs/DEFECT_Path_Traversal.md`, and out of
  scope for that fix.

- [ ] **Path case is not normalized.**
  On a case-insensitive filesystem, `SRC/lib.rs` and `src/lib.rs` are one file
  but two `TreeState` keys. Not an escape; a way for two steps to collide
  without anyone noticing.

- [ ] **The site's fingerprint is coarser than the render.**
  `publish::site_fingerprint` hashes the lock plus every chapter's *source*, so
  a change that renders identically — a trailing space, a reworded HTML comment
  — reports the site stale. Deliberate: a false "stale" costs one re-render, a
  false "in sync" serves the wrong book at HTTP 200. Digesting the *rendered*
  markdown instead would be exact, but `status` would have to render, and
  `status` is the one command that touches nothing outside the machine.

- [ ] **A PR's description renders as a plain fence.**
  The block form's fence is printed as a `markdown` code block, not as a
  styled box like an exercise's detail (`bower/src/render.rs`, `chapter`).
  Known at slice 1's design (EPIC-09); a styled box is cosmetic, not a
  correctness gap.

- [ ] **`status` cannot see a moved branch.**
  Branches are compared by name, as tags already are (EPIC-09 Decision 17); a
  branch ref pointing at the wrong commit reads as in sync until a rebuild.
  "Moved" would need the expected SHA, and that needs a replay, which
  `status` never does.

- [ ] **Remote branches the book dropped are never deleted.**
  `bower push` leaves a branch the plan no longer names on the forge, by
  design — Bower never deletes — but nothing reports it either. A dry run
  that named a remote branch absent from the plan would close this. Cheaper
  since slice 2: `schedule` (`bower/src/schedule.rs`) already receives every
  remote head, so the difference against the plan's branches is data in hand,
  and only the dry-run line is left to write.

- [ ] **The push gate reads `STEPS.md` from the repository's default branch,
  not from `main`, the branch it force-pushes.** `read_steps_md`
  (`bower/src/forge.rs`) trusts whatever the forge currently calls default.
  EPIC-09 slice 2 (Decision 26) closes the gap for a fresh remote — main is
  pushed first and the schedule then sets it as the default branch — but a
  repository whose owner chose another default before Bower ever pushed to it
  is still read there. Reading `?ref=main` explicitly would harden it against
  that case.

- [ ] **`|` in a PR title or branch name breaks the `PULLS.md` table**, as it
  already does `STEPS.md` rows (`bower/src/trailers.rs`, `pulls_md`). Same
  shape as the existing 🤖 finding on `STEPS.md` below; EPIC-14 Phase 0's
  machine-readable twin would close both at once rather than escaping `|` in
  two hand-written table writers.

- [ ] **A book whose steps are all on branches, with no scaffolding, leaves
  HEAD unborn.** `bower build` prints the empty-tree id as HEAD
  (`bower/src/replay.rs`, `run`) rather than refusing or naming the gap. No
  current book does this — every book's step 0 is scaffolding on main — so it
  is a theoretical edge, not yet a defect.

- [ ] **Some single mistakes in a book still produce two errors.**
  A failed branch block is re-applied at its merge, so one bad block reports
  once where it happened and again at the merge that replays it; a refused
  branch step's displays resolve against main, so a rendering error can
  follow a plan error that already named the real problem
  (`bower-core/src/branch.rs`). Each error is true on its own terms, but a
  reader fixing a chapter sees two messages for one mistake.

- [ ] **A PR block silently ignores keys that belong to other blocks.**
  `resolve`'s `pr_block` arm only checks that a fence is present; unlike the
  `output` and play-cell arms beside it, it never refuses `exercise=`,
  `merge=`, or `from=` on a PR block — those keys are parsed and then simply
  never read for that block, rather than raising `OutputConflictingKeys` or
  `PlayCellConflictingKeys`'s equivalent (`bower-core/src/block.rs`).

- [x] ~~**A branch forked from main's last step shows `STEPS.md`/`PULLS.md` as
  deleted in its diff against main.**~~ Closed 14 September 2026 in PR #8
  (`215da7a`, EPIC-09 slice 2 corrigendum item 15). `Replayer::run` now lays
  the generated files into the last main step's tree and into every branch
  step descended from it (`carries_generated`, `bower/src/replay.rs`); every
  existing SHA is unchanged. Test:
  `replay__a_branch_off_the_last_main_step_changes_only_its_own_files`.

- [x] ~~**Branch names are substituted into link templates unescaped.**~~ Closed
  18 September 2026 (`f0f5cbd`). `branch_link` now calls `escape_link_text()` for
  the link text and `encode_url_unsafe()` for the URL, protecting against `)`/`#`/`]`
  and other unsafe characters. Added three test cases covering `)`, `#`, and `]`.
  (`bower/src/render.rs:386-415`)

- [ ] **A branch named like a `<chapter>-end` tag makes `git checkout`
  ambiguous.** `chapter_ends` names its tags `<stem>-end`; `branch_name_problem`
  refuses `main`, `HEAD`, and `step-`, but nothing refuses a branch whose name
  collides with a chapter-end tag a book will also create.

- [x] ~~**`report_push`'s forwarding of branches to `Forge::push` is covered
  only by the compiler.**~~ Closed 14 September 2026, EPIC-09 slice 2.
  `Forge::push` and the bare forwarding it named are gone: `execute`
  (`bower/src/push.rs`) is a testable library function now, and runs a real
  `Schedule` through `FakeForge` in tests
  (`execute__runs_moves_in_order_and_chains_main_leases` and its neighbors);
  `report_push` calls it by its fully qualified path (`bower/src/main.rs`).

- [ ] **No golden pins a straight-line book's SHAs.** Decision 13's promise —
  that a book without branches replays to the SHAs it always did — is
  guarded by structural tests (parents, trailers, lock text) and a one-time
  manual comparison at EPIC-09's own review, not by a committed golden SHA a
  future change could diff against.

- [x] ~~**A push interrupted while main stands on a stepping stone leaves it
  there, with no put-back.**~~ Closed 24 December 2026, test first
  (`plan__a_remote_left_on_a_stone_is_ours_and_moves_on_to_its_head` and its
  neighbors in `bower/src/push.rs`). A stone carries no `STEPS.md`, so every
  later push was refused as "not generated by this tool". The gate now also
  passes a remote whose main is exactly the commit of one of the book's
  stones in the built repository (`PushPlan::left_on_a_stone`), and the push
  moves main on to its head. What is left: if the book or the bower version
  changed after the interrupted push, in a way that moves the stone's SHA,
  the push is still refused, and the refusal says to build the same sources
  with the same bower version first.

- [ ] **A book whose steps are all on branches never pushes main.** The
  kernel admits a plan with branch steps and no main step
  (`replay::last_main_seq` is `None`), and `schedule` (`bower/src/schedule.rs`)
  then has no head to move main to: such a book's push never pushes main nor
  sets the default branch — only the branches, their PRs, and the tags. On a
  fresh remote the forge picks the default itself (likely the first branch
  pushed), and since no tree carries `STEPS.md` without a main step
  (`replay::final_blobs`), the next push is refused by the marker gate. Checked in EPIC-09 slice 2's final review against a two-step,
  one-branch plan; no current book does this (every book's first step is on
  main), and it pairs with the unborn-HEAD item above.

### From EPIC-28 Part A (home page), 11 November 2026

Added by the 15 November 2026 `/backlog` refresh from the EPIC's own
corrigenda ([`EPIC-28_Book_Home.md`](EPIC-28_Book_Home.md) § Corrigenda 4, 5, 7).

- [x] ~~**`404.html` loads its CSS from the domain root on a project site.**~~
  Closed 15 November 2026, test first
  (`a_site_render_serves_its_404_page_from_the_site_path` in
  `bower/tests/publish.rs`, `#[ignore]`d with the other mdBook lanes, and
  three `site_path__*` unit tests). mdBook writes `<base href>` from
  `[output.html] site-url` (default `/`), so under `/hello-playbook/` the 404
  page was unstyled. `bower publish --target html` now passes the path of
  `[book] site` to mdBook as `MDBOOK_OUTPUT__HTML__SITE_URL`
  (`MdBookRenderer::site_path`), so `book.toml` stays relocatable. A plain
  `mdbook build` still writes `/`, which is what
  `site_has_no_absolute_self_links` expects. Part B's imprint sets
  `site_path` per book to the book's path under the imprint.
- [ ] **The home page's `editions` block can link a PDF that was never
  built.** Downloads are named by `artifact_name(title, version, …)`, not
  found in `assets` (gitignored, and rendered after the HTML). A book that
  declares `assets` and never renders a PDF links one that 404s.
- [ ] **The `contents` block lists suffix chapters under the last part.**
  `BookSource` does not record `SUMMARY.md`'s `---` separator, so "Appendix:
  credits" sits under Part III. mdBook's sidebar draws it apart. Left as is
  by choice.

### From EPIC-12 (back matter), 16 November 2026

Added by the 17 November 2026 `/backlog` refresh from the EPIC's own
corrigenda ([`EPIC-12_Back_Matter.md`](EPIC-12_Back_Matter.md) § Corrigenda 13–16, § Phase 6).

- [ ] **No book records a lint failure.** `Recorded::failure_lints` is proven
  only on clippy output pasted from this repo's `make ayce`; no sample-book
  step fails on a `deny` lint, so the "By error code or lint" table's lint
  rows are never rendered end to end (corrigendum 16).
- [ ] **rustc lints in the failure index are plain text.** Only `clippy::`
  lints get a `[links] lint` URL; a rustc lint's page depends on its default
  level, which the output does not say (corrigendum 15). Left as is by choice.
- [ ] **The play index (Phase 6) is unbuilt**, gated on `--target ipynb`.

### From EPIC-13 (strict exercises), 17 November 2026

Decided limits, from the EPIC's corrigenda 4, 6 and 7
([`EPIC-13_Exercises.md`](EPIC-13_Exercises.md) § Corrigenda).

- [ ] **`tests=` cannot name a macro-generated test.** `rstest`, `test_case`
  and `proptest!` make names no `fn` defines, so `TreeState::defines_fn`
  refuses them as `ExerciseTestAbsent` (`bower-core/src/tree.rs`). Lift it
  when a chapter needs one: an escape key, or skip the check for a name with
  a case suffix.
- [ ] **Only libtest's output is read.** A `verify` command of `cargo nextest`
  or `make test` makes every strict exercise `Broken`
  (`Verifier::named_tests_verdict`). Open question 2 suggests a declared
  `test_format` per repo.
- [ ] **Plain exercises may share an answer; strict ones may not.** Rule 6 is
  scoped to strict exercises to keep existing books unchanged, so `solves`
  names only the first of two plain exercises answered by one step.

### From the Aikido scan, 21 November 2026

The scan flagged `ForgeCli::copy_tree` for path traversal. That was a false
alarm, but it led to a real fix: symlinks in the staged site are now refused,
not followed. Looking at the same code turned up this item.

- [x] ~~**The site staging directory has a predictable name.**~~ Closed 25
  November 2026, test first: `ForgeCli::stage_site` makes a `tempfile::TempDir`
  with mode `0700`, so a planted path is never reused and the copy is removed
  on every exit (four `stage_site__*` tests in `bower/src/forge.rs`). Was: `push_tree`
  stages into `std::env::temp_dir().join("bower-site-<pid>")`
  (`bower/src/forge.rs`, `GitHubForge::push_tree`), and that tree is
  force-pushed to a public Pages branch. Where `temp_dir()` is shared between
  users (`/tmp` on Linux), another local user can create that path first, as a
  directory they control or as a symlink, in the gap between
  `remove_dir_all` and `copy_tree`'s `create_dir_all`. They could then read
  the staged site or add files to it before `git add -A`. On macOS
  `temp_dir()` belongs to each user, so the exposure there is small. The fix:
  create a directory with a random name and mode `0700` atomically (a
  `tempfile::TempDir`, or a `create_dir` retry loop with a random suffix that
  fails if the path exists), and remove it on every exit path, not only on
  success. Today an early `?` leaves the staging copy behind.

### From EPIC-14 (`bower follow`), 26 November 2026

Decided limits, from the EPIC's corrigenda (Phase 2 items 2 and 4, Phase 3
item 1, Phase 4 items 2–3) and open question 1
([`EPIC-14_Follow.md`](EPIC-14_Follow.md) § Corrigenda).

- [ ] **A *mixed* step is refused by `next --hands-on`.** A step that writes
  a given region and a held-back region of one file cannot be split from two
  tags. Lifting it needs the kernel to ship a hands-on tree per step (a ref
  namespace or blobs in the manifest) — open question 1. Until then it is an
  authoring rule.
- [ ] **`bower-follow check` has no timeout.** `ProcessRunner` leaves
  interruption to the reader, unlike `bower verify`'s per-command
  `timeout`. In a fork's CI (`check --at`) a hung step runs until the job's
  own limit.
- [ ] **`ProcessRunner` splits commands on whitespace** and starts them
  without a shell, the rule `bower verify` already has, so a `check`/`verify`
  command with a quoted argument cannot be written for either.
- [ ] **Recovery without the state file finds where the reader *started*.**
  `next` never commits, so `HEAD` stays at the start step; a reader who
  loses `.git/bower-follow` is placed back there, not where they were.
  Narrowed 27 November 2026: on a dirty tree the note no longer claims that
  is where they are; it points at `diff` and `start --restart --from`.
- [ ] **Staleness is checked on main-line steps only.** A rebuilt book whose
  branch tags moved is not reported stale to a reader on that branch.

### From EPIC-29 (untrusted books), 30 November 2026

Decided limits from EPIC-29's scope and its "Phase 1 as built" and "Phase 2
as built" sections ([`EPIC-29_Untrusted_Books.md`](EPIC-29_Untrusted_Books.md)).
These are choices, not oversights. The open Aikido findings are in
[`SECURITY_Aikido_Findings.md`](SECURITY_Aikido_Findings.md) § Open.

- [ ] **Two guards are Unix only.** `BookPath`'s device and inode
  comparison and `UserCache`'s owner and mode checks are `cfg(unix)`. On
  Windows a link is still refused by `symlink_metadata`, but a file swapped
  between `resolve` and `read` is not caught, and the cache directory is not
  checked for ownership. EPIC-29 § Not in this EPIC puts Windows out of
  scope.
- [ ] **An explicit `--work` is the caller's to secure.** Aikido
  1156678500 was answered in `--help` only. A `--work` directory that others
  can write lets them plant a link that bower's cleanup follows. The
  default, a `Scratch`, is safe.
- [ ] **`read_dir_recursive` refuses links in trees bower did not author.**
  It refuses them in `bower status`'s read of the output repo and in
  `branch-report`'s fetched tree, which are not book directories. Today
  neither ever holds a link that bower wrote. A book whose generated repo
  legitimately needs a link (a `node_modules/.bin`, for example) would
  fail there.
- [ ] **A symlinked `template.typ` fails every `bower publish`,** not just
  PDF. The check runs before the per-target code, to keep `run_publish`
  under clippy's 100-line limit.
- [ ] **`git fetch` is not bounded** (Phase 3 as built). `branch-report`'s
  deadline is checked before each fetch, not during it, so a remote can
  still serve a huge or a slow pack. Captured command output is capped at
  16 MiB since 6 December 2026; `branch-report`'s own `git` output
  (`ls-tree` of a big tree) is not.
- [ ] **An output repository is checked by its config, not rebuilt.**
  `ForgeCli::check_config` refuses a `.git/config` with any key outside
  `ForgeCli::INIT_KEYS`, which closes the planted-config route of Aikido
  1156678535. Other `.git` contents (`info/`, `objects/info/alternates`)
  are not checked, and the operator's global and system config still apply
  by design. Aikido's stronger suggestion, pushing from a repository the
  same run created, is not built.
- [ ] **`Shown` escapes controls, not every confusing character**
  (Phase 4 as built). Unicode bidirectional overrides (U+202E and kin) and
  line separators (U+2028, U+2029) pass through, so a file name can still
  be displayed reordered. A literal backslash is not escaped either, so
  `a\nb` and a real newline print the same. And `Shown` covers the sites
  the pentest named plus their neighbours; paths printed with `.display()`
  elsewhere (I/O errors, `verify`'s tree paths) are not routed through it.
  A command's own captured output, which `verify` prints, is the book's
  code talking and is printed as it is by design.
- [ ] **`branch-report`'s limits are constants with no flag.**
  `Limits::DEFAULT`: 200 refs per remote, 50,000 files and 512 MiB per
  tree, 4 hours per run. A larger book cannot raise them.
- [ ] **`bin/check-branches` guards `--remote`, not remote refs**
  (Phase 5 as built). `bin/check-branches origin/x` names a remote branch
  explicitly and still builds it without `CHECK_BRANCHES_RUN=1`. Suggested:
  refuse any argument that resolves under `refs/remotes/` unless the
  variable is set.
- [ ] **`repl_build` always runs on `HostRunner`** (Phase 5 as built). It
  goes through the `Runner` seam but has no way to choose a runner.
  EPIC-30 shipped without one (its Corrigendum 10), so rendering a book with
  a REPL still runs that book's build on the host.
- [ ] **`bower status` and `bower push` open the site seals for every
  book** (Phase 6 as built). `Cli::site_seal` runs before either knows
  whether any repo has a site, so a book with no site still creates
  `<cache>/bower/sites`, empty and `0700`. Harmless, but a read-only
  command should not need to write. `bower/tests/hostile_book.rs` allows
  new empty directories under the cache and no file. The fix passes an
  `Option<&SiteSeal>` to `site_drift` and `plan_push`, which is a breaking
  change to both.

### From EPIC-30 (the sandbox runner), 23 December 2026

Decided limits and untested ground, from the EPIC's Actions and corrigenda
7, 10 and 11 ([`EPIC-30_Sandbox_Runner.md`](EPIC-30_Sandbox_Runner.md)).
`repl_build` on the host is listed under § From EPIC-29.

- [ ] **Only podman 5 and 6 have run the sandbox.** docker, which bower falls
  back to, and podman 4.9 (Ubuntu 24.04's) have never been tested.
- [ ] **The macOS target volume and share check are not built.** The design's
  named volume for the target directory was left out, and nothing checks that
  the engine's VM shares the paths bower mounts.
- [ ] **A sandboxed command gets one CPU, with no flag to change it**
  (`Limits::default`, `bower/src/sandbox.rs`).
- [ ] **A book command that itself exits 125 reads as an engine failure.** It
  fails closed, as an error and never a pass.
- [ ] **`make branch-report-failures` and `branch-report-hell` still use
  `--run-fetched-code`**, so they run fetched code on the host. hellbook's
  `make ci` needs more than the sandbox image holds.

## 🤖 Automated review findings

<!-- Promote good ones up to "Tracked debt", delete the rest. -->

### Aikido triage, 6 December 2026

- [x] 🤖 **`PushPlan::assets_dir` does not check a missing path.** Fixed
  6 December 2026 at `3dd9195`, a different way: what is uploaded is
  re-checked instead. `ReleasePush::stage` copies each asset into a private
  `Scratch` just before the upload, re-read through `BookPath`, which also
  closes the wider window between the plan and the upload. Was: When
  `BookPath::resolve` returns `NotFound`, it returns `book_root.join(rel)`
  unchecked (`bower/src/push.rs:759`). The spelling rules have already run,
  so `..` cannot reach it, but a directory created at that path, or a link
  put there, between the plan and the upload is read without the
  `BookPath` checks. Aikido flagged the `read_dir` that uses it as a
  critical path traversal (SAST 1271006222, `push.rs:715`); the finding
  itself is very likely a false positive. Suggested: return the path
  `resolve` would have built, and have `collect_assets` re-resolve through
  `BookPath` before it reads, then ignore 1271006222 citing EPIC-29 1e.
  (`bower/src/push.rs:752-762`)

### Deep review, 11 November 2026

The whole workspace at `0f14e80`, split four ways as on 15 September
(kernel and testkit; push, forge and branch report; publish, render and the
REPL; replay, verify and `main`), with this file as the do-not-repeat list
and `bower-spec.md` plus the EPICs as the standard. Aimed at what landed
since: parts, `output="run"`, the REPL control, `op="copy"`, the bowery
block, branch reports. Twenty-nine findings came back; every one was
re-read against the cited lines. Two (the REPL reply side, from two
reviewers) are merged into one; one is new evidence on an existing item
(`ConflictingRepoInStep`, above). Nothing was run or reproduced. *Confirmed*
means the mechanism was read in the code; *plausible* means the trigger
was not shown to occur.

**Verdicts that lie**

- [x] 🤖 ~~**`verify --record` says "every claim holds" over a drifted REPL
  transcript.**~~ Closed 11 November 2026, test first
  (`record__a_drifted_transcript_still_fails`): after recording,
  `print_output_problems` still reports the REPL transcripts it could not
  write. With `--record`, `(drifted, unrecorded)` is set to `(0, 0)`
  and the problems are not printed (`bower/src/main.rs:591`), on the
  assumption that recording fixed them. `Recording::from_reports` skips
  `repl` outputs by design (`bower/src/record.rs:38`), so a changed reply is
  neither written nor counted: exit 0 where a plain `verify` fails.
  Suggested: after recording, still count and print the drifted outputs it
  did not write. No test runs `--record` over a REPL cell. *Confirmed.*
- [ ] 🤖 **A REPL transcript is judged with `[...]` elision and untidied
  replies.** EPIC-25 (line 293) says replies are compared "with no elision";
  Decision 7 routed them through `judge_output` → `drift`, so a `[...]` reply
  is a wildcard, and replies are flattened into one list, so a reply under
  the wrong input still matches. `ReplCell::expected()`
  (`bower-core/src/plan.rs:174`) is never `capture::tidy`'d, unlike
  `bind_outputs` (`plan.rs:698`), so a trailing blank line or a trailing
  space an editor strips is permanent drift. Suggested: tidy the reply list's
  ends at plan time; refuse `[...]` in a reply and judge per exchange — or
  write the departure into EPIC-25's corrigendum. *Confirmed.*
- [ ] 🤖 **`Verifier` with `jobs == 0` verifies nothing and passes.**
  `jobs.min(steps.len())` spawns no worker (`bower/src/verify.rs:570`),
  `run_steps` returns no results and the `zip` at 678 yields an empty,
  clean report. The CLI guards `--jobs 1..`; `Verifier::jobs` is a `pub`
  field. Suggested: `jobs.max(1)`, and an error if fewer results than steps
  come back. *Confirmed; library API only.*
- [ ] 🤖 **Any I/O fault while running a program is blamed on the author's
  command.** `Program::run` maps `pipe()`, `try_wait` and reader failures to
  the same `VerifyError::Io` as a failed spawn; `Fed::judge`
  (`verify.rs:856`) and `run_step` turn every `Io` into `CouldNotRun`, worded
  as "split on spaces and started without a shell". Suggested: only
  `NotFound`/`PermissionDenied` at spawn is `CouldNotRun`; the rest is fatal.
  *Confirmed; rare.*
- [ ] 🤖 **`--record` writes by line numbers from a plan that may be
  stale.** Verification takes minutes; `Recording::apply` re-reads the
  chapters afterwards and rewrites at the old line. A chapter saved in
  between gets an unrelated fence rewritten, or nothing, while "recorded n
  output(s)" counts `recs.len()`. `e537dc7` fixed a torn write, not this.
  Suggested: check that `r.line` still holds an `output=` directive, or
  refuse when a chapter's text changed. (`bower/src/main.rs:361`)
  *Plausible.*
- [x] 🤖 ~~**The timeout does not bound the output drain.**~~ Closed by
  EPIC-29 Phase 3 (`04cbc81`, PR #34): the read is bounded, and past the
  deadline it gets only `OUTPUT_GRACE` (2 s) more (`bower/src/runner.rs:180`).
  Was: The deadline is
  polled against `try_wait` only; `drain.join()` (`verify.rs:958`) waits
  without one. A process outside the group (`setsid`, a daemonised helper)
  that inherited the pipe keeps it open and `verify` hangs — the hang the
  timeout exists to stop. Suggested: receive the drain on a channel with a
  grace period; test with `setsid sleep 30 &`. *Plausible.*
- [x] 🤖 ~~**The site fingerprint ignores `bower.toml`.**~~ Closed 23 December 2026,
  test first (`site_assets__a_bower_toml_edit_changes_the_fingerprint`): the
  file's bytes are hashed beside `book.toml`. Every published site reports
  stale once, until its next push. Was: `site_fingerprint`
  (`bower/src/publish.rs:1105`) hashes the lock, chapters, parts and
  `src/**`, `book.toml`, `theme/**`. Editing a link template (`blob`,
  `commit`, `error_code`, …) or `repl_build` changes every footer or the
  shipped wasm, and `status` still calls the site in sync. Suggested: fold
  the link templates and `repl_build` (or the file's bytes) into the
  fingerprint, keeping old fingerprints for unchanged books. *Confirmed.*
- [ ] 🤖 **`status` drift is wrong after `git gc`.** `TagsPacked` fires only
  when no loose tag exists (`bower/src/status.rs:156`); packed tags plus one
  loose one report every packed tag missing. Branches (172–181) have no
  packed-refs check at all. The file walk at 194 reads all of `.git/objects`
  into memory before filtering `.git/` out at 211. Suggested: treat refs as
  unknowable (or parse them) whenever `packed-refs` exists; skip `.git` in
  the walk. *Confirmed.*

**Book input reaching a file, a command or a page**

- [x] 🤖 ~~**`op="copy"` `src=` and a table's `hand:` follow symlinks.**~~
  Closed 11 November 2026, test first: both read through
  `materialize::BookFile::read`, which canonicalises and refuses a path
  that resolves outside the book; a link inside the book still works.
  (`loader__refuses_a_copy_src_that_is_a_symlink_out_of_the_book`,
  `find__a_hand_symlinked_out_of_the_book_is_refused`.) Both
  pass a lexical check (`check_path`, `normal` + `starts_with("src")`), then
  read through `root.join(…)` (`bower/src/loader.rs:180`,
  `bower/src/tables.rs:307`). A symlink in a cloned book
  (`code/x -> ~/.ssh/id_rsa`) is copied into the generated repo and pushed.
  The path is chosen by chapter text, so this is in the scope of
  `DEFECT_Path_Traversal.md` and worse than the open `template/` symlink item.
  Suggested: one helper beside `check_path` that refuses symlinks
  (`symlink_metadata`) or canonicalises and checks the root; a traversal
  test. *Confirmed.*
- [x] 🤖 ~~**`read_dir_recursive` follows symlinks in a fetched tree.**~~
  Closed by EPIC-29 Phase 1 (`444c507`, PR #31): it walks with `BookTree`,
  which refuses a link and leaves out FIFOs, sockets and devices
  (`bower/src/materialize.rs:169`). Was:
  `branch_report::run_branch` (`bower/src/branch_report.rs:712`) walks a tree
  extracted from the remote with `path.is_dir()` + `fs::read`
  (`bower/src/materialize.rs:50`). A dangling link turns the row into
  `ERROR`; a link to `/` reads the machine into memory; a FIFO hangs. Only
  the toolchain files are needed. Suggested: `entry.file_type()`, never
  follow; read only the pin files. *Confirmed.*
- [x] 🤖 ~~**The site push stages in a predictable directory and leaks it.**~~
  Closed 25 November 2026 by PR #28 (`4d4fe3a`, `ForgeCli::stage_site`): the
  same defect as § From the Aikido scan's staging item. Was:
  `temp_dir()/bower-site-<pid>` (`bower/src/forge.rs:842`): on a shared
  `/tmp`, a pre-created `.git/config` or hook runs under `git commit`.
  Every early return before 893 skips the cleanup. `fresh_work_dir`
  (`branch_report.rs:246`) already closes this. Suggested: use it, with a
  drop guard. *Confirmed; exploit plausible.*
- [x] 🤖 ~~**The site commit picks up the user's global git config.**~~ Closed 23 December
  2026, test first (`commit_site__*`): `ForgeCli::commit_site` runs with no
  global or system config, and `git add` is forced. Was:
  `git add -A` honours `core.excludesFile`, so a globally ignored `*.map` or
  `build/` is silently not committed while `count_files` still counts the
  staging dir; `commit.gpgsign` and `core.hooksPath` apply to the
  `bower@invalid` commit (`forge.rs:861–879`). Suggested:
  `-c commit.gpgsign=false -c core.hooksPath=/dev/null -c core.excludesFile=`,
  and count from `git ls-files`. *Confirmed.* Overlaps EPIC-29 item 3b
  (30 November 2026), which plans `--no-verify` and `core.hooksPath=/dev/null`
  for `git push`; do the commit's flags in the same change.
  *23 December 2026:* still open. EPIC-29 gave the push its flags, but
  `push_tree`'s `git add -A` and `git commit` carry none of the three
  (`bower/src/forge.rs:854-870`).
- [ ] 🤖 **A `run=`/`repl=` command reaches inline HTML raw.** The caption
  `format!("$ {command}")` sits inside `<span><sub>…</sub></span>`
  (`bower/src/render.rs:792`), parsed as inline markdown: `<name>` vanishes,
  `a*b*c` becomes emphasis. The branch-name fix's class. Suggested: a code
  span sized to the content, or escape. *Confirmed by reading.*
- [ ] 🤖 **File paths in link URLs are not percent-encoded.** `subst` and
  `full_file_url` (`render.rs:603–619`, `1029`) put `{path}` in raw; a space,
  `)` or `#` in a step file name breaks the link. `branch_link` got
  `encode_url_unsafe`; paths did not. The table's `[Play this table]` link
  (`tables.rs:441–462`) has the same gap for a chapter stem. *Confirmed.*
- [ ] 🤖 **A blank line in a REPL transcript breaks its HTML block.** The
  log is one `<pre>` inside a `<div>` (`bower/src/repl.rs:83`); CommonMark
  ends the block at a blank line, so the rest of the log renders as
  markdown and `repl.js` replays a truncated log. The comment at 76 knows
  the rule. Suggested: escape newlines into an attribute as
  `WholeFile::attr` does. *Plausible — depends on blank reply lines being
  kept.*
- [ ] 🤖 **`rebase_asset_links` is not markdown-aware.** It scans for `](`
  up to the first `)` (`bower/src/publish.rs:634`): an image link shown
  inside a fence is rewritten, `a_(1).png` is cut short, and `[x]: …`
  references and `<img src>` are never rebased. Suggested: skip fences
  (`render::fence_width`), balance parentheses, handle reference lines.
  *Confirmed by reading.*
- [ ] 🤖 **Branch-report failure output can break its fence.** A ` ``` `
  line in compiler or test output closes the ` ```text ` fence
  (`branch_report.rs:978`), and later `###` headings render as prose.
  Suggested: a fence longer than any backtick run in the output. *Plausible.*
- [ ] 🤖 **`read_site_marker` interpolates the branch raw into a URL.**
  `contents/.bower-site?ref={branch}` (`forge.rs:775`); `site_branch_problem`
  allows `& # % ? +`. Suggested: percent-encode or refuse them. *Low.*
- [ ] 🤖 **wasm-bindgen `snippets/` are not copied.** `Repl::collect` keeps
  top-level files only (`repl.rs:226`, `is_file()`); a crate with `inline_js`
  imports `./snippets/…`, the import 404s, and `repl.js:79` falls back to
  the static log without a word. *Plausible.*

**Kernel**

- [ ] 🤖 **`copy_sources` misses an `op="copy"` that arrives by
  `include=`.** It reads only the chapter's own directive
  (`bower-core/src/source.rs:91`); `Block::resolve` later overlays the
  library's `op`/`src`, and `apply_copy` raises `AssetMissing` for a file
  that exists. Suggested: parse include defaults too, or refuse `src` in a
  library default. *Confirmed.*
- [ ] 🤖 **An explicit `step=` equal to an earlier auto id makes a duplicate
  step id.** `group()` (`bower-core/src/step.rs:76`) ignores
  `used_ids.insert`'s result; `by_id`, `order()` and the fold keep the last,
  so `after=`/`from=` resolve ambiguously. The reverse order is handled.
  Suggested: error on the collision, or reserve explicit ids first.
  *Confirmed; rare and silent.*
- [ ] 🤖 **A later part can anchor inside an earlier part's elided tail.**
  The floor (`bower-core/src/plan.rs:357`) is the end of the previous part's
  *shown* span, not its whole fence; with `show=` the next part's
  `find_window` can match a hidden line. Neither property test compares
  ranges. Suggested: floor at the fence's last repo line; a property that
  part ranges increase. *Plausible.*
- [ ] 🤖 **Blank free-text values pass.** Only `part`, `repl` and `prompt`
  refuse `""` (`bower-core/src/directive.rs:321`): `file=""`, `step=""`
  (every such block one step), `exercise=""`, `pr=""` go through; a
  duplicate key is last-wins. Suggested: extend the check; a duplicate-key
  error. *Low.*
- [ ] 🤖 **`ReplReplyBeforeInput` names `> ` whatever `prompt=` says.**
  (`bower-core/src/lib.rs:609`.) Suggested: carry the prompt in the
  variant. *Low.*

**Scratch and coverage**

- [ ] 🤖 **A branch report keeps its scratch directory on every real
  run.** The default `--work` is removed only when nothing FAILs
  (`bower/src/main.rs:268`); *Rust for Failures* always has declared-FAIL
  rows, so one tree and one full `target-NNN` per ref stays in `$TMPDIR`
  each run. Suggested: always delete `target-*`; keep only ERROR trees.
  *Confirmed.*
- [ ] 🤖 **Coverage counts REPL blocks as tree blocks and knows no new
  mechanism.** `absorb` (`bower-testkit/src/coverage.rs:133`) skips play,
  exercise, PR and output blocks but not `repl`; `Mechanism::all()` has no
  Parts, Repl or Copy, so deleting every fixture of those leaves
  `is_complete()` green. *Confirmed.*
- [ ] 🤖 **Untested public behaviour from the new work.** REPL: no CLI test,
  none for `prompt=`, a panic, a timed-out transcript or `--record`.
  `Repl::collect`: dotfiles, subdirectories. `traversal.rs`: no symlink
  case for `op="copy"`. `Verifier::run` with `jobs` 0 or above the step
  count.

### Sweep, 10 November 2026

A `/backlog` sweep, not a code review.

- [x] 🤖 ~~**The REPL control's browser side is checked by hand only.**~~
  Closed 25 November 2026 by `make hello-e2e` (EPIC-25 corrigendum 11); the
  panic message and closed prompt are driven in ch09, `prompt=` is not.
  EPIC-25 corrigendum 10: the live prompt was driven with Playwright once,
  on 1 November. Since then a panic path (`d871ce0`) and `prompt=`
  (`64c697b`) changed the page script, and nothing has driven either in a
  browser. `hello-playbook` has no node harness; *Rust for Failures*' `make
  bowery-e2e` is the shape to copy. Suggested: a `make repl-e2e` lane in
  `slow.yml` that types into ch08's and ch09's prompts and asserts the
  replies, the panic message, and the closed prompt.
- [x] 🤖 ~~**About 380 module-level free functions break the house rule.**~~
  Closed 16 November 2026 by `b6f2118` (`plan.rs`, `render.rs`) and
  `253710d` (every other module, testkit and integration tests included).
  The breaking moves are in `CHANGELOG.md` § 0.3.0 § Breaking; the
  kernel's `plan`, `lock_text`, `drift`, `error_codes`, `normalize`,
  `rewrite`, `tidy` and `show_marker` stay one release as `#[deprecated]`
  wrappers. A `/backlog` re-scan found no free fn outside `fn main`,
  `#[test]`/`#[rstest]` and those wrappers.
- [ ] 🤖 **Drop the `#[deprecated]` kernel wrappers in the release after 0.3.0.**
  The house rule keeps them for one release, and 0.3.0 is the first tagged
  one that has them. Delete them and their prelude re-exports after it, and
  say so under the next release's § Breaking.

### Branch report, 26 October 2026

Read off `books/rust4failures/BRANCH_REPORT.md` (25 October), not a code review.

- [ ] 🤖 **Pushed tags are never pruned.** The remote carries tags no current
  chapter makes — `ch01-worlds_simplest_kata-end`, `ch02-init-end`,
  `step-001-cargo-new`, `step-001-kata` and more — left behind as the plan was
  rewritten. A reader who checks one out gets a tree the book no longer
  describes. It is the tag twin of EPIC-09's *remote branches the book
  dropped* item. Suggested: `bower push` names (or, behind a flag, deletes)
  remote `step-*`/`*-end` tags the lock does not hold; the dry run lists
  them first.
- [ ] 🤖 **`FAIL` does not say whether the failure was declared.** Rows like
  `step-001-kata` and `step-003-from-char-broken` fail `check` because their
  chapters declare `expect="compile_fail"` (`src/old/ch01-local_development.md:95`,
  `src/1stPerspective/ch03-rank.md:84`), and `step-002-kata-compiles` fails
  `verify` as its `test_fail` says — but the report reads the same as a real
  breakage. Suggested: join each tag to its step's `expect=` from the
  plan and print `FAIL (expected)` vs `FAIL`; a branch head has no step, so it
  keeps the plain verdict. (`bower/src/branch_report.rs`)

### Deep review, 15 September 2026

The whole workspace at `f765897`, split four ways (kernel and testkit; push,
forge, and schedule; publish and render; replay, verify, and status), with
this file as the do-not-repeat list and the crates' own contracts as the
standard. Fourteen findings came back and every one was re-checked against the
cited lines. Thirteen are listed; one duplicate was folded into its parent, and
one reviewer's claim (a symlink cycle overflows the stack) was corrected: the
OS's `ELOOP` limit cuts the recursion off. The first item was reproduced
against a local bare repository, and is fixed; so is the second. The other
eleven are open.

- [x] 🤖 ~~**`site_branch` reaches `git push` as a flag, and `--mirror` deletes
  the remote's refs.**~~ Closed 15 September 2026, test first, with two
  guards. `plan_push` refuses a `site_branch` that `branch_name_problem`
  refuses, beside the existing clash check and before any forge call
  (`site_branch_problem`, `bower/src/push.rs`). And `push_tree` names the
  remote branch only in an explicit `HEAD:refs/heads/<branch>` refspec,
  staged on a fixed local branch (`site_push_args`, `bower/src/forge.rs`). The
  refspec was re-run against a local bare repository: `gh-pages` is created and
  replaced as before, and `--mirror` deletes nothing. Tests:
  `plan__a_site_branch_git_would_read_as_an_option_blocks`,
  `site_push_args__name_the_branch_only_inside_a_refspec`. As built, the name
  is checked when a push is planned, not when `bower.toml` loads: only `push`
  uses it, and `build` should not refuse a book over a branch it never
  touches. The original finding follows.

  `[repos.<name>] site_branch` is never validated
  (`bower/src/config.rs:64`); book branches go through `branch_name_problem`,
  which refuses a leading `-`, but the site branch does not. `git init -q -b
  --mirror` accepts the name, so `push_tree` runs `git push --force <url>
  --mirror` (`bower/src/forge.rs:828`). Reproduced 15 September 2026: every
  branch and every tag on the remote was deleted. Only the checked-out branch
  survived, because the remote refused to delete it (GitHub refuses the same
  for the default branch). On GitHub, deleting an open PR's head branch closes
  the PR. `probe_branch` finds `--mirror` absent, so the gate waves it through,
  and `site_branch_clash` (`bower/src/push.rs:699`) checks only `main` and the
  book's own branches. Suggested: run `site_branch` through
  `branch_name_problem` when `bower.toml` loads, and push an explicit refspec
  (`HEAD:refs/heads/<branch>`) so no ref name is ever read as an option.
  (`bower/src/forge.rs:828`)
- [x] 🤖 ~~**A failed `enable_pages` is never retried.**~~ Closed 15 September
  2026, test first. After the gates pass, the plan reads Pages
  (`Forge::pages`, read-only; skipped when the repository does not exist yet)
  and decides with a pure `planned_pages` (`bower/src/push.rs`). A branch this
  run creates gets whatever `pages_action` decides, as before. A branch that
  already exists gets `enable_pages` only while Pages is not serving it
  (`Create` or `Repoint`). A branch Pages already serves gets no call, so a
  steady-state push does not request a second build. `SitePush::pages`
  carries the decision; `publish_site` calls `enable_pages` when it is `Some`,
  and the dry run prints it. Tests:
  `planned_pages__an_existing_branch_is_retried_only_while_pages_is_not_serving_it`,
  `planned_pages__a_new_branch_gets_whatever_pages_action_decides`,
  `plan__an_existing_site_branch_whose_pages_never_took_plans_to_enable_them`,
  `plan__a_site_branch_pages_already_serves_plans_no_pages_call`. Not yet run
  against real GitHub: `GitHubForge::pages` is the existing `pages_state` read.
  The original finding follows.

  `SitePush::create` comes
  from the probe *before* the push (`bower/src/push.rs:775`), and
  `publish_site` calls `enable_pages` only `if s.create`
  (`bower/src/main.rs:817`). If the branch push succeeds and the `gh api` call
  after it fails, the next push finds the branch present with a matching
  marker. `create` is then `false`, Pages is never enabled, and the dry run's
  `pages` line says nothing. That is the closed "site branch pushed but never
  served" defect again, reached through a partial failure. Suggested: decide
  from Pages' own state. Call `enable_pages` on every site push and let
  `pages_action`, which already leaves a served site alone, choose.
  (`bower/src/main.rs:817`)
- [x] 🤖 ~~**`verify --record` rewrites chapters in place, one at a time.**~~
  Closed 10 November 2026, test first. `ChapterWriter::write`
  (`bower/src/record.rs`; `write_chapters` until the same day) writes every changed chapter in full to a hidden
  sibling (`StagedChapter::stage`), and renames them over their chapters only
  once all are written. A failed write removes the staged files and leaves
  every chapter as it was; a kill leaves each chapter old or new, never cut
  short. The rename keeps the chapter's permissions. Tests:
  `chapter_writer__a_failed_chapter_leaves_every_chapter_as_it_was` (failed
  before the fix: the first chapter was already rewritten),
  `chapter_writer__keeps_the_chapters_permissions` (fails without the
  carry-over), `chapter_writer__leaves_only_the_chapters_behind`. Not
  covered: a rename failing after an earlier rename has landed. Same-directory
  renames rarely fail, but that chapter would still be new while the lock is
  old. A symlinked chapter is replaced by a plain file, where before it was
  written through. The original finding follows.

  `write_chapters` runs `std::fs::write` on each changed chapter
  (`bower/src/record.rs:86`): truncate, then write. If it is killed partway,
  the author's chapter is left cut short. If one chapter fails in a
  multi-chapter run, the earlier ones are already rewritten and `bower.lock`
  (written after, `bower/src/main.rs:290`) is not. This is the only code path
  that edits an author's source, and no test covers a failed write. Suggested:
  write each chapter to a sibling temp file and `rename` it into place, and
  add a test where the second of two chapters cannot be written.
  (`bower/src/record.rs:86`)
- [x] 🤖 ~~**`verify` has no timeout.**~~ Closed 18 September 2026, test
  first. `run` (`bower/src/verify.rs`) polls `try_wait` against a deadline,
  set per repo by `timeout = <seconds>` in `bower.toml` (default 600). At
  the deadline it kills the command's whole process group, because killing
  cargo alone would leave its test binary holding the pipe open. The output
  gains a line saying so, and `verdict_for` calls the step broken ("it did not
  finish in time") whatever it claimed. A killed command exits non-zero, and
  `compile_fail` or `test_fail` would otherwise read that as success. Tests:
  `run__a_command_past_its_deadline_is_killed_and_says_so` (fails without
  the process group) and `matrix__a_timeout_upholds_nothing`. The original
  finding follows.

  `run` blocks on `read_to_end` and then
  `wait` (`bower/src/verify.rs:654`). A step whose test loops or deadlocks
  hangs `bower verify` forever, and CI's job timeout never names the step.
  Since 18 September a hung step also holds one of the four workers, and the
  run cannot finish until it does. Suggested: poll `try_wait` against a
  deadline (configurable per book), kill the child, and report a distinct
  timed-out verdict naming the step. (`bower/src/verify.rs:654`)
- [ ] 🤖 **Two regions with one name in one file: the second can never be
  edited.** `apply_region` finds the *first* `begin`/`end` pair for a name
  (`bower-core/src/tree.rs:247`). `nested_region` catches one region inside
  another but not two same-named siblings, so every `op="region"` rewrites
  the first and the second goes stale with no error. Suggested: refuse a
  repeated region name in one file, at the block that wrote it, the way
  `RegionNested` is refused. (`bower-core/src/tree.rs:247`)
- [ ] 🤖 **A display span whose text appears twice in a file links to the
  first copy.** `find_window` returns the first match
  (`bower-core/src/display.rs:241`), so a short span such as `Ok(())` or
  `todo!()` anchors its footer and line links at an earlier occurrence. The
  `line_map_is_exact` property cannot see it, because the text at the wrong
  range is identical. Suggested: search from the block's own position in the
  file, or refuse a span that matches more than once.
  (`bower-core/src/display.rs:241`)
- [ ] 🤖 **A malformed `cover.svg` publishes a blank title band.** `nest_svg`
  returns `""` when it cannot find `<svg` or the end of its start tag
  (`bower/src/publish.rs:281`). `compose_cover` and `load_cover` pass that
  along as `Ok`, so the epub and PDF ship with the title missing and no
  warning. Suggested: return a `Result` and refuse the cover with a named
  `PublishError`. (`bower/src/publish.rs:281`)
- [ ] 🤖 **A block-form exercise ignores `branch=`, `from=`, `merge=`, and
  `pr=`.** The `exercise_block` arm of `resolve` checks only for a fence
  (`bower-core/src/block.rs:373`); the play-cell arm above it refuses line
  keys with `carries_line_keys`. A stray `merge="…"` on an exercise plans
  cleanly and is never read. The same family as the tracked "PR block
  silently ignores keys" item; fix both together. Suggested: refuse line keys
  in the exercise arm, as the play-cell arm does. (`bower-core/src/block.rs:373`)
- [ ] 🤖 **`check_fonts` ignores `typst fonts`' exit status.** Every other
  tool call in `publish.rs` checks `status.success()`; this one reads stdout
  regardless (`bower/src/publish.rs:1161`). A broken `typst` gives empty
  output, and the error then says a font is not installed. Suggested: return
  `PublishError::Failed { what: "typst fonts", … }` when the command fails.
  (`bower/src/publish.rs:1161`)
- [x] 🤖 ~~**The render-asset walk follows symlinks under `src/`.**~~ Closed
  by EPIC-29 Phase 1 (`444c507`, PR #31): the loader refuses any link under
  `src/` or `theme/`, and the walk itself uses `entry.file_type()`
  (`bower/src/publish.rs:1366`). Tests: `plan_refuses_a_symlink_under_src`,
  `loader__refuses_a_symlink_anywhere_under_src_or_theme`. Was:
  `collect_assets_into` recurses on `path.is_dir()`
  (`bower/src/publish.rs:709`), which follows links. A symlink out of `src/`
  pulls outside files into the render directory. A cycle is cut off only by
  the OS's symlink limit (`ELOOP`), after copying its assets dozens of times.
  The same shape as the tracked `template/` symlink item, in a second walker.
  Suggested: skip symlinks via `entry.file_type()`, and share one walker with
  `materialize::read_dir_recursive`. (`bower/src/publish.rs:709`)
- [ ] 🤖 **`report_push`'s sequencing is untested.** The order it enforces
  (create the repository, `execute` the schedule, the site, Pages, then the
  release) and the rule that a failure stops what follows live in private
  functions in `bower/src/main.rs:858`, a file with no test module, always
  handed a real `GitHubForge`. Unlike `execute`, nothing drives it with
  `FakeForge`. Suggested: move it into `push.rs` behind `&dyn Forge` and
  test the order and each short-circuit. (`bower/src/main.rs:858`)
- [ ] 🤖 **`ConflictingRepoInStep` has no fixture and no test.** It is the one
  `BowerError` variant nothing constructs outside its call site
  (`bower-core/src/step.rs:115`), and `corpus.rs` does not require every
  variant to have a broken fixture. Suggested: add a two-repo `broken()`
  fixture, and have the corpus fail when a variant has none.
  (`bower-core/src/step.rs:115`)
  *11 November 2026:* no fixture can reach it. `group()` keys `by_key` on
  `(repo, id)` (`step.rs:76`), so `merge_into` only ever sees one repo and
  the `block.repo != step.repo` branch is dead; one id in two repos makes two
  steps, silently. Either delete the variant or key on id alone. See
  § Deep review, 11 November 2026.
- [ ] 🤖 **`push_tree` reports a file count as `PushOutcome::tags`.**
  (`bower/src/forge.rs:837`). `FakeForge::push_tree` returns `tags: 0`, so
  nothing notices, and the only reader (`bower/src/main.rs:809`) knows the
  trick. Suggested: give the site push its own `files` field.
  (`bower/src/forge.rs:837`)

### Parallel verification, 18 September 2026

Noted while fixing the review findings on `1715314`. None of these is a
defect today. Each is a choice the worker pool made without a book asking
for it.

- [x] 🤖 ~~**The worker count is fixed at four.**~~ Closed 18 September 2026.
  `default_jobs` is `min(4, available_parallelism)`, and `bower verify
  --jobs N` overrides it (at least 1). On the sample book, `--jobs 1` takes
  28 s and `--jobs 4` 16 s.
- [x] 🤖 ~~**A failed step no longer stops the run.**~~ Closed 18 September
  2026, test first. The first step that errors sets a shared flag, and no
  worker takes a new step after it (`run_steps`). Test:
  `run_steps__an_error_stops_the_steps_not_yet_taken`.
- [x] 🤖 ~~**Nothing tests that the steps run concurrently.**~~ Closed
  18 September 2026. `run_steps__two_workers_run_two_steps_at_once` logs
  starts and ends from a fake check command and expects
  `start start end end`. With the old `while let` put back, it fails with
  `start end start end`. `run_steps__one_job_runs_one_step_at_a_time` pins
  the other side.
- [ ] 🤖 **Work directories keep a stale `target/`.** A work directory used
  before 18 September has a `target/` beside the new `target-N`. Nothing
  reads it, and nothing removes it. Harmless beyond disk, and it clears with
  the system temp directory. Suggested: remove it once, the first time a run
  finds it. Changed 30 November 2026 by EPIC-29 Phase 2 (PR #32): a
  defaulted `verify` no longer uses `$TMPDIR/bower-verify/<book>` at all, so
  that whole directory is now left behind, not just its `target/`.
  `target-N` lives in the per-user cache.
- [ ] 🤖 **Ctrl-C no longer reaches a running step.** To make a timeout
  kill the whole command, `run` starts each one in its own process group. A
  terminal sends SIGINT to the foreground group only, so Ctrl-C on `bower
  verify` stops `bower` but not the cargo builds it started. They finish on
  their own, and a hung test keeps running until someone kills it.
  Suggested: catch SIGINT (a signal crate, or a small handler) and kill every
  live group before exiting.

### Grounding EPIC-11 to EPIC-16, 10 September 2026

Found while grounding EPIC-11 to EPIC-16 against the code.
Each was checked against the cited lines. Each EPIC that owns a fix says so.

- [ ] 🤖 **`test_fail` accepts any failing test.** A step is upheld when the
  verify command exits non-zero (`bower/src/verify.rs:554`, `verdict_for`). A
  broken test helper upholds an exercise, and a solution that deletes the
  failing test passes. Suggested: name the tests that must fail. EPIC-13
  Phase 2. (`bower/src/verify.rs:554`) *23 December 2026:* EPIC-13 shipped
  that as `tests=`, which is opt-in. A `test_fail` step without it is still
  upheld by any failure.
- [x] 🤖 ~~**Test output is thrown away.**~~ Closed 12 September 2026 by
  EPIC-11 Phase 0: `Outcome::output` now holds both streams, interleaved in
  the order they were written (`bower/src/verify.rs:48-55`).
- [x] 🤖 ~~**A CI comment promises a check that does not exist.**~~ Closed
  12 September 2026 by EPIC-11: `make failures` in `slow.yml` now verifies the
  recorded `output=` blocks, so the comment at `.github/workflows/slow.yml:130`
  is true as written. Since 14 September 2026 the promise rests on
  `hello-playbook`'s recorded outputs, which `make slow` verifies; CI no
  longer builds *Rust for Failures*.
- [ ] 🤖 **A shipped release can be overwritten.** `release upload --clobber`
  (`bower/src/forge.rs:707-716`) replaces the 0.1.0 PDF with a changed book if
  `[book] version` is not bumped. `release create` has no `--target`
  (`bower/src/forge.rs:718-728`), so GitHub, not Bower, picks the tagged commit.
  And `push --force --tags` (`bower/src/forge.rs:675`) moves every tag.
  Suggested: releases only gain files; name each tag pushed. EPIC-16 Phases 2–3.
  (`bower/src/forge.rs:707`)
- [ ] 🤖 **A `|` in a commit subject breaks its `STEPS.md` row.** The table
  cells are not escaped (`bower/src/trailers.rs:97-103`). Suggested: escape
  `|`. EPIC-14 Phase 0 adds a machine-readable twin instead of parsing the
  table. (`bower/src/trailers.rs:97`)
- [x] ~~🤖 **The PDF has no step anchors.**~~ Closed 17 November 2026 by
  EPIC-12 (PR #24): off the site a step anchor is a pandoc span `[]{#step-<id>}`. The raw `<a id>` from
  `bower/src/render.rs:72` is dropped by pandoc's Typst writer. Nothing links
  to one yet, so nothing breaks; the first link would fail with "label does
  not exist". Suggested: emit a pandoc span `[]{#step-id}`. EPIC-12 Phase 3.
  (`bower/src/render.rs:72`)
