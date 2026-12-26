# Backlog

> Refreshed 13 September 2026, after EPIC-11 (captured diagnostics) merged as
> PR #5 (`d8f24a4`). Nine EPICs closed: replay, verification, the mdBook
> preprocessor, status, push, publish (html + epub), PDF via Typst, the site
> branch, and captured diagnostics. Three unnumbered pieces of work landed on top:
> covers, a verify defect fix, and releases. `hello-playbook` is live at
> <https://github.com/abstecker/hello-playbook> with its book served from
> `gh-pages`.
> 
> Filed 9 September 2026: [a design for self-hosted
> forges](docs/DESIGN_Forges.md) — one Forgejo container per book, so a
> generated repo, its releases, its site, and its CI can exist with GitHub
> out of the loop.
> 
> Filed 10 September 2026: two EPICs with spikes behind them —
> [EPIC-09 Branches](docs/EPIC-09_Branches.md) and
> [EPIC-10 Voice](docs/EPIC-10_Voice.md) — a Jupyter proof of concept for
> `--target ipynb`, and [a concept doc of 23 enhancement
> ideas](docs/bower-ideas.md), folded in below under § Ideas.
> Items marked 🤖 were proposed by automation — review before acting on them.
> Debt detail lives in [`docs/TECHNICAL_DEBT.md`](docs/TECHNICAL_DEBT.md).
> Re-checked 14 September 2026: EPIC-09 is shipped — slice 1 in PR #6, slice
> 2 in PR #7, the post-merge review's three fixes in PR #8. The same day, every
> EPIC was cut loose from *Rust for Failures*: an EPIC is proven on
> `hello-playbook` alone, and neither `make build` nor CI builds the real book.
> Its former EPIC work items are under § In flight.
> 
> Re-checked 15 September 2026 against EPIC-09 (PR #10 open,
> `docs/epic-09-followups`): nothing in the EPIC is unfinished. What it left
> out is under § Deferred from EPIC-09, its Forgejo question is
> `DESIGN_Forges.md` § 11 question 5, and its thirteen open debt items are
> summarized under § Known gaps.
> 
> 18 September 2026: Fixed tech-debt item 9 (branch names unescaped in link
> templates) — `branch_link` now escapes both link text and URL sides. Twelve
> EPIC-09 debt items remain open; see [`docs/TECHNICAL_DEBT.md`](docs/TECHNICAL_DEBT.md).
> 
> 18 September 2026, later: `bower verify` runs steps on four workers
> (`1715314`, fixed in `d2f04c6`), which closes the *no parallel
> verification* gap. The sample book went from 28–32 s to 15–17 s. Three 🤖
> notes on the worker pool are in the debt doc. Later that day `verify` gained
> a per-command `timeout` (default ten minutes), `--jobs N`, and a stop on the
> first error. That closed the timeout finding and two of the three notes.

> 18 October 2026: EPIC-19 Phase 3 — `site_fingerprint` now covers
> `book.toml` and `theme/**` (`publish::theme_assets`), the gap EPIC-18
> deferred. Every book's site will report stale once; a push clears it.

> 26 October 2026, at `33bbc52`: EPIC-22 (branch reports) shipped as PRs
> #18 and #19 with tags added — moved to § Recently completed; its doc header
> still says *Planned*. Parts (EPIC-17, PR #12) and the figures spike
> (EPIC-18, PR #14) are merged, so they left § Next up. EPIC-23 (Sage spike)
> filed 25 October, added below. The `REJECTED_` drafts are out of
> *Rust for Failures*' `SUMMARY.md`, so that 🤖 check is closed. No open
> issues or PRs. Workspace is 0.2.0.

> 10 November 2026, at `aabeeea`: EPIC-24 (parts, PR #21) and EPIC-25 (the
> REPL control, PR #23) shipped — moved to § Recently completed. Four
> unnumbered features landed with them: `show_region_markers` and the
> whole-file hover (PR #22), a REPL panic shown in the page (`d871ce0`),
> `op="copy"` reading its source from the book (`df98587`), and `prompt=` on
> a REPL block (`64c697b`). All three books now end on a `FOOTNOTES.md` page;
> the sample book's tests were updated for it the same day. No `TODO`/`FIXME`
> markers in code; no open issues or PRs. The 🤖 sweep found ~380
> module-level free functions against the house rule — see § Known gaps.

> 11 November 2026, at `135df1e`: three EPICs filed as one arc —
> [EPIC-26 section media](docs/EPIC-26_Section_Media.md),
> [EPIC-27 media hosting](docs/EPIC-27_Media_Hosting.md) and
> [EPIC-28 the book's home and the imprint](docs/EPIC-28_Book_Home.md) — all
> Planned, nothing built; added under § Next up. `e6dc4f9` cleared the free
> functions from `record`. Still no `TODO`/`FIXME` in code, no open issues.

> 11 November 2026, later, at `e1e7737`: each EPIC in § Order and seams now
> carries an "Alignment, 11 November 2026" section naming its place in the
> order and its seams (12, 14, 15, 16, 26, 28; 13 and 27 needed none). The
> seams are written down; none is resolved — each is decided by whichever
> EPIC ships first. No new code markers, issues or PRs.

> 15 November 2026, at `f9727f5`: **EPIC-28 Part A shipped** (Phases 1–3,
> `2124a9c`, `03d1f23`, `30c2d41`) — `hello-playbook` opens on its home page
> and its site is relocatable. That resolves seam S5: the generated-block seam
> is `Renders::push_generated`, which EPIC-12's `index=` and EPIC-16's errata
> reuse. Part B (the imprint) stays Planned, after EPIC-27. Three gaps from
> its corrigenda are now in the debt doc (§ From EPIC-28 Part A), one a real
> defect: `404.html` is unstyled on any project site. Also landed, unnumbered:
> output captions show the checkout and run commands a reader types
> (`ddfa294`), recorded output fences open with the commands that printed
> them (`38ae7fa`), stripping an empty region leaves no stray blank lines
> (`6c586aa`), and two of the 11 November review's findings closed
> (`1075186`). *Rust for Failures* gained `linenos` fences, `make
> failures-record`, and a `ship-failures` that records before verifying.
> 875 tests pass. Still no `TODO`/`FIXME` in code, no open issues or PRs.

> 16 November 2026, later: **EPIC-12 (back matter) is built**, Phases 0–5 —
> moved to § Recently completed. The reader track's next is EPIC-13. Its open
> questions are decided (corrigenda 12–16). An index over a step id two
> repos share is refused. Lints are keys beside error codes. Template files
> stay out of the file index. A future `bower new` (spec § 13 M3) must
> scaffold `appendix-back-matter.md`. Only the play index (Phase 6) is left,
> waiting on `--target ipynb`.

> 16 November 2026, at `253710d`: **the free-function sweep is done.**
> `b6f2118` and `253710d` moved every remaining module-level fn into an
> `impl` block across all three crates and their tests; the breaking moves
> are listed under `CHANGELOG.md` § Unreleased, the first CHANGELOG entry
> this repo has. Eight kernel functions stay one release as `#[deprecated]`
> wrappers — a new 🤖 debt item tracks dropping them. Also landed:
> `404.html` served from the site's path (`d9a1317`, which closes one of
> EPIC-28 Part A's three gaps) and `make slow` putting `target/debug` on
> `PATH` (`0f450e8`), after CI's newer mdBook refused a missing
> preprocessor. 878 tests pass. Still no `TODO`/`FIXME` in code, no open
> issues or PRs.

> 17 November 2026, at `b6d9c2b`: **EPIC-12 merged as PR #24**, with its
> open questions decided in `12f4135`: an index over a step id two repos
> share is refused (`IndexSharedStepId`), and `deny`/`forbid` lints are keys
> beside error codes (`[links] lint` points `clippy::` lints at clippy's
> index). The PDF step-anchor 🤖 finding is closed by it. `d7e5d69` refreshed
> the REPL deconstruct pack. Two small gaps from its corrigenda are in the
> debt doc (§ From EPIC-12). Next on the reader track: EPIC-13. Still no
> `TODO`/`FIXME` in code, no open issues or PRs.

> 17 November 2026, later: **EPIC-13 (strict exercises) is built**, Phases
> 0–5, uncommitted — moved to § Recently completed. `tests=`, `solution=` and
> `reveal="never"` work. ch04's exercise names its test, and ch09 ends on a
> hidden solution (steps 031–032), so `hello-playbook`'s SHAs move from step
> 011 on. Next on the reader track is EPIC-14, which EPIC-13 unblocks. 989
> tests pass; `make ayce` and `make slow` are green.

> 24 November 2026, at `0943067`: **EPIC-13 merged as PR #25** (`c6d6e78`);
> its doc header still says *uncommitted*. Since then, unnumbered: the Aikido
> scan's `copy_tree` finding led to symlinks in the staged site being refused
> (`a037f4d`; the predictable staging directory it surfaced is under § Known
> gaps), third-party GitHub Actions pinned to hashes with Dependabot watching
> them (PR #26, PR #27), mdbook-katex 0.10 for mdBook 0.5 (`49d6582`,
> `413a89c`), and `make bowery-browser` (`5a2885b`). Workspace is 0.2.2; the
> newest tag is still `v0.1.2`, so the eight `#[deprecated]` wrappers have not
> yet had their release. Still no `TODO`/`FIXME` in code, no open issues or
> PRs. Next on the reader track is EPIC-14; EPIC-26 can start beside it.

> 25 November 2026, at `07cc457`: two gaps closed and merged — the site now
> stages in a private random `TempDir` (PR #28, `4d4fe3a`), which also closes
> the duplicate 🤖 finding in the deep review, and `make hello-e2e` scripts
> the REPL's browser check (PR #29, `812c296`, EPIC-25 item 18). Its sibling
> 🤖 finding is still open: the site commit honours the user's global git
> config (`gpgsign`, `hooksPath`, `excludesFile`). Still no `TODO`/`FIXME`
> in code, no open issues or PRs; newest tag is still `v0.1.2`. Next on the
> reader track is EPIC-14; EPIC-26 can start beside it.

> 27 November 2026, at `20b44de` on `feat/epic-14-follow`: **EPIC-14
> (`bower follow`) is built**, all five phases. Phases 0–3 are committed
> (`7c99a44`, `c9c356c`, `5157e28`, `20b44de`); Phase 4 (`check --at`,
> stale-clone notes, `bower follow`, "Follow along" in `STEPS.md`) is in the
> working tree, uncommitted. No PR yet. Moved to § In flight. Five decided
> limits from its corrigenda are in the debt doc (§ From EPIC-14). Its seven
> open questions stay open; 1 and 2 now have evidence (the sample book has
> 20 trivial hands-on steps). 1087 tests pass. Still no `TODO`/`FIXME` in
> code, no open issues or PRs; newest tag is still `v0.1.2`. After the merge,
> the reader track's next is EPIC-15; the media track's EPIC-26 is unblocked.

> 27 November 2026, later, at `e08a62f`: **EPIC-14 merged as PR #30** —
> moved to § Recently completed; its doc header still says *Built*. Before
> the merge, a `/code-review` found one defect and eight nits; all nine were
> fixed test first (`ee75bd9`, `6d1af1d`). The defect: an empty
> `[repos.X.follow]` table dropped the default given set. CI then failed on
> a test that commits without a git identity (`0cdea5a`). 1092 tests pass.
> Still no `TODO`/`FIXME` in code, no open issues or PRs; newest tag is
> still `v0.1.2` (workspace 0.2.2). Both tracks are now open: EPIC-15 (the
> scrubber) on the reader track, EPIC-26 (section media) on the media track.

> 30 November 2026, at `d542f9d`: **an Aikido scan (28 November) filed 52
> issues.** Two EPICs answer them: [EPIC-29 untrusted
> books](docs/EPIC-29_Untrusted_Books.md), now in progress, and [EPIC-30 the
> sandbox runner](docs/EPIC-30_Sandbox_Runner.md), planned and blocked on
> EPIC-29 Phase 5. Both are under § In flight and § Next up.
>
> - **PR #31** (`bd286e0`) carried the CI fixes (downloads checked against a
>   sha256, no persisted checkout credentials), the `.git` path, repo-name
>   and `reveal="never"` fixes, and Phase 1: a book may not contain a
>   symbolic link.
> - **PR #32** (`5f81e92`) carried Phase 2: each run gets a private scratch
>   directory, and cargo's build output goes to a per-user cache.
>
> Of the 52: 26 fixed, 1 documented, 8 dismissed as false positives, 14 open
> in Phases 3–6, and 3 blocked upstream (`rand`, `heapless`). Every issue and
> what fixed it is in [`docs/SECURITY_Aikido_Findings.md`](docs/SECURITY_Aikido_Findings.md).
>
> Workspace 0.2.3; newest tag still `v0.1.2`. Still no `TODO`/`FIXME` in
> code, and no open issues or PRs. The security track runs beside the
> reader track (EPIC-15) and the media track (EPIC-26).

> 6 December 2026, at `63eee72`: no code has changed since `d542f9d`.
> `148682c` updated the EPIC-13, 14 and 29 headers, and PR #33 (Dependabot)
> bumped the two pinned Actions in `ci.yml`, `slow.yml` and `figures.yml`.
> EPIC-29 Phase 3 has not started (3a–3e unticked). The newest tag is still
> `v0.1.2` against workspace 0.2.3, so the eight `#[deprecated]` wrappers
> are still waiting for their release. There are no `TODO`/`FIXME` markers
> in code, no open issues and no open PRs.

> 6 December 2026, later, at `2ad2694`: **EPIC-29 Phase 3 merged as PR #34**
> (`04cbc81`). Its EPIC header, Status row and Actions, and the Aikido
> ledger's § Open rows, said *built, uncommitted* until corrected later the
> same day. Aikido, re-read the
> same day, lists 19 open issues on `bower`:
>
> - **Resolved by hand:** all 21 Phase 1–2 pentest findings and the three
>   fixed at `630d24e`. None of them is listed any more.
> - **Fixed on `main`, still open in Aikido:** the four Phase 3 pentest
>   findings (1156678547, 1156678535, 1156678545, 1156678555) and SAST
>   1155714228. They need resolving by hand, citing `04cbc81`.
> - **Item 3e:** SAST 1155714190 and 1242969051 were ignored later the same
>   day, with EPIC-29 3e as the reason.
> - **New, critical, SAST 1271006222:** "path traversal" at
>   `bower/src/push.rs:715`, the `read_dir` in `PushPlan::collect_assets`.
>   Very likely a false positive: `dir` comes from `PushPlan::assets_dir`,
>   which resolves through `BookPath`, and the walk refuses links. But
>   `assets_dir` falls back to an unchecked `book_root.join(rel)` when the
>   path is missing (`push.rs:759`) — see the 🤖 note in the debt doc.
>   Triage before ignoring it.
> - **New, low:** AIKIDO-2026-202739 in `pin-project-lite` 0.2.17
>   (1321753677, and 1321753683 in the m6 spike's lock). Dev-only, through
>   `rstest` → `futures-util`. `cargo update -p pin-project-lite` takes it
>   to 0.2.19; unlike `rand` and `heapless`, it is not blocked upstream.
>
> Workspace 0.2.3; newest tag still `v0.1.2`. No `TODO`/`FIXME` in code, no
> open issues or PRs.

> 6 December 2026, later still, at `4c88d7b`: **EPIC-29 Phase 4 is on
> `main`**, committed straight to it and pushed with no PR (`4c88d7b`:
> `bower::display::Shown` escapes control characters in `status`, the push
> plan, `LoadError` and the marker refusal). `3dd9195` fixed both issues
> Aikido filed after the scan: release assets are re-checked and staged just
> before the upload (SAST 1271006222), and `pin-project-lite` is 0.2.19. Both
> commit messages say *uncommitted*; EPIC-29 and the Aikido ledger were
> corrected the same day (Phase 4 Complete; ledger 35 fixed, 3 open). Aikido
> has not rescanned since `3dd9195` and still lists 17 issues on `bower`,
> nine of them fixed findings awaiting hand resolution (§ In flight). 1157
> tests pass. Workspace 0.2.3; newest tag still `v0.1.2`. No `TODO`/`FIXME`
> in code, no open issues or PRs.

> 23 December 2026, at `a6b7a93`: **EPIC-29 (untrusted books) and EPIC-30
> (the sandbox runner) shipped** — moved to § Recently completed. EPIC-29's
> Phases 5–6 merged as PRs #38, #39 and #40; EPIC-30 as PRs #41 and #43. The
> security track is down to Aikido bookkeeping and one unmerged branch,
> `deps/gix-0.91`, which clears five new `gix` advisories (§ In flight). Four
> debt items EPIC-29 had already fixed are closed, and § From EPIC-30 is new
> in the debt doc. 1295 tests pass; CI and `slow` are green on `main`.
> Workspace 0.2.3; newest tag still `v0.1.2`. No `TODO`/`FIXME` in code, no
> open issues or PRs. Next on the media track is EPIC-26; on the reader track,
> EPIC-15.

> 23 December 2026, later, at `ab1f7fd`: **`gix` 0.91 is on `main`**
> (`471c43f`, merged with no PR), so the security track has only Aikido
> bookkeeping left. The five `gix` advisories should close on Aikido's next
> rescan; `rand` 0.9 is the only one still blocked upstream.

> 23 December 2026, last, at `1ba0971`: **bowery 0.4, pkcore 0.25 and Rust
> 1.100.1 merged as PR #44**; CI, `slow` and `figures` are green on `main`.
> pkcore and bowery now use `rand` 0.10, so `rand` 0.9 comes in only through
> `proptest`, for tests. **EPIC-26 (section media) is built but tabled** on the
> branch `epic-26-section-media` (`e3ad3db`), so EPIC-27 and what follows it
> wait. Next on the reader track is EPIC-15. Workspace 0.2.3; newest tag still
> `v0.1.2`. No `TODO`/`FIXME` in code, no open issues or PRs.

> 24 December 2026, at `4f8025c`: three defects closed since the last note.
> PR #45 (`c6dc443`) made the site commit ignore the user's git config and put
> `bower.toml` in the site fingerprint, so every published site reports stale
> once, until its next push. `4f8025c`, straight to `main`, lets `bower push`
> recover a remote left on a stepping stone. 1306 tests pass; CI and `slow`
> are green on `main`. Workspace 0.2.3; newest tag still `v0.1.2`. No
> `TODO`/`FIXME` in code, no open issues or PRs.

> 24 December 2026, later, at `8c73f57`: **0.3.0 is released** (`1668eba`,
> tag `v0.3.0`, GitHub release up), the first tag since `v0.1.2`. That starts
> the clock on the eight `#[deprecated]` wrappers: they can go in the next
> release. The tag sits on `77d4e8a`, so it holds two late sandbox fixes
> (`cf7cef9` joins stdout and stderr inside the container; `77d4e8a` builds
> the image for the engine's own platform). `make release-notes` and `make release` are
> new. All three published books were last built by bower 0.2.3 (§ In
> flight). 1306 tests pass; CI, `slow` and `figures` are green on `main`. No
> `TODO`/`FIXME` in code, no open issues or PRs. No `GOALS.md`.

## In flight

- 🤖 **The published books are still on bower 0.2.3.** `hello-playbook`,
  `rust4failures` and `hellbook` were last pushed on 24 December 2026, before
  the release, and their `main` says `Generated-By: bower v0.2.3`. Nothing is
  broken. The next build with 0.3.0 gives every commit a new hash and the push
  moves every branch and tag ([`CHANGELOG.md`](CHANGELOG.md) § 0.3.0), so
  choose when to take that. `make ship-hello`, `ship-failures` and `ship-hell`
  are the dry runs.

- **Aikido loose ends.** 1156678557 and 1156678481 are resolved (24 December
  2026), which closes the pentest and EPIC-30 item 6c. Aikido has not
  rescanned since `gix` 0.91: after the next rescan, check that the five
  `gix` advisories, `heapless` and `bumpalo` (3.20.4 since 24 December)
  closed. The ledger is
  [`docs/SECURITY_Aikido_Findings.md`](docs/SECURITY_Aikido_Findings.md).

- **EPIC-26, section media: built, tabled 23 December 2026.** On the branch
  `epic-26-section-media` (`e3ad3db`), pushed, no PR. Left: item 15, the
  author's own recording of `hello-playbook` chapter 1. The branch forked
  before PR #44 and conflicts with `main` in `CHANGELOG.md`.

- **Migration — *Rust for Failures*** (spec § 11 Phase 5). The book lives in
  `books/rust4failures/`, beside the sample, and publishes both its code and
  its rendered site to `abstecker/rust4failures`. `SUMMARY.md` lists
  `ch01-local_development.md` (five steps, one a declared `compile_fail`) and
  `ch02-cicd.md` (one step), all verified against a real compiler
  (`make failures`, run by hand — no gate and no EPIC depends on this book),
  with `toolchain = "1.98.1"` pinned since EPIC-11.
  *23 December 2026:* ch02 and `ch03-rank.md` are both listed, and the book
  plans cleanly with eleven steps (`make failures` was not re-run).
  As of 14 September 2026 `ch03-rank.md` did not resolve:
  it edits a `mods` region of `src/lib.rs` and a `dev-dependencies` region of
  `Cargo.toml` that the rewritten ch01 no longer creates, and its `pass` steps
  sit on ch01's still-failing kata. Book work that EPICs used to carry, now
  the book's own: the `from-char` branch and PR (was EPIC-09 4b), a failure
  index (was EPIC-12 5b), and a hidden solution if the chapter map wants one
  (dropped from EPIC-13 5b). Next is the chapter map — the teaching order over
  `pkcore`'s `DIARY.md`, which is deliberately not the order the work was done
  in. Ch02 (`1stPerspective/ch02-cards.md`) is next: Gemini's `card_gemini.rs`
  as a `compile_fail` Cargo example, the `::` fix, and its dealt hand as an
  `output="run"` with the cards elided — set `check = "cargo check
  --all-targets"` first (`docs/superpowers/specs/2026-10-12-run-output-design.md`
  § 7.3).
  Since 25 October: `SUMMARY.md` lists `ch01a-scratch.md` ("Command Line",
  a clap scratch chapter, prose only so far) between ch01 and Cards, and the
  prelude's table replays The Hand. `prelude/ch00e-the_plan.md:46` still ends
  on `TODO: More about the project plan` — the one `TODO` in the repo, and it
  is prose, not code; `ch00e` is not in `SUMMARY.md` yet.
  Since 3 November: ch01a carries a live `pkio` REPL (EPIC-25's control),
  its `Session` lives in the book's own `code/` crate, kept out of bower's
  workspace (`a486b1f`), and is copied onto the page with `op="copy"`.
  🤖 *Branch report:* `BRANCH_REPORT.md` lists tags on the remote that no
  current chapter makes (`ch01-worlds_simplest_kata-end`, `ch02-init-end`,
  `step-001-cargo-new`, …) — left behind by earlier plans, and pushed tags
  are never pruned. The `FAIL` rows checked are declared `compile_fail` /
  `test_fail` steps; the report does not know a step's expected outcome. Both are in
  [`docs/TECHNICAL_DEBT.md`](docs/TECHNICAL_DEBT.md) § Branch report.
- **Hell in a Cell — `books/hellbook/`** (PR #13, 19 September 2026). Four
  parts; the kata replayed, and Part IV's Copilot, Fable and ChatGPT
  contender chapters each replayed on its own branch with a PR. The Gemini
  chapter (`p4-05-gemini.md`) is in `SUMMARY.md` but is still two
  `✍️ EDITOR:` placeholders (untouched since 19 September), so it is the one
  contender not replayed. *23 December 2026:* 44 `EDITOR:` placeholders remain
  in 24 files, the verdict chapter among them. This backlog never
  tracked the book before, so its finish line is not written down anywhere. `make hell`, `ship-hell`,
  `branch-report-hell`.

## Next up — not started

| Work | Source | Note |
|---|---|---|
| **Media hosting** | [`docs/EPIC-27_Media_Hosting.md`](docs/EPIC-27_Media_Hosting.md) | After EPIC-26. A `MediaHost` beside `Forge`, content-addressed keys, `media.lock`, `[media]` in `bower.toml`; `bower push` uploads first and `status` reports `MediaDrift`. Tested end to end against a directory store. Keeps audio out of `gh-pages`. |
| **The imprint (EPIC-28 Part B)** | [`docs/EPIC-28_Book_Home.md`](docs/EPIC-28_Book_Home.md) | Spec § 13 M4. Part A (the home page) shipped 11 November 2026. Part B — `imprint.toml`, a catalog fold, `bower imprint build/status/push` — puts all three books under one root, after EPIC-27. Sets each book's `MdBookRenderer::site_path` to its path under the imprint (corrigendum 5). |
| **`--target ipynb`** | spec § 15 | The fourth publishing target. Needs play cells, which nothing renders yet. A Python proof of concept at `docs/spikes/bower-jupyter/bower-ipynb-poc/` renders one chapter to a notebook and verifies it headless, against the `pkcore.py` wheel, not a book-grown `bindings/` crate. It exercises the three play-cell plan errors and `expect="raises"` (open question 8). |
| **The scrubber** | [`docs/EPIC-15_Scrubber.md`](docs/EPIC-15_Scrubber.md) | Idea A3. About 11 KB of JSON per repo, and a widget under 16 KB with no dependencies, in the HTML book only. It is the project's first JavaScript. The reverse line map the idea assumed does not exist, so the kernel gains a line diff. Shares EPIC-12's file history. Eight phases; six open questions. |
| **Editions** | [`docs/EPIC-16_Editions.md`](docs/EPIC-16_Editions.md) | Spec § 13 M2 with ideas B1, B3, B4 and C4. `bower edition cut` writes one file that is both the pin and the verification receipt. Adds `edition-<id>/…` step tags that never move, and releases that only ever gain files. Owns `[book] version`. Found that today's `--clobber` and `push --force --tags` would overwrite a frozen edition. B4's toolchain board and B1's DOIs are deferred. Six phases; eight open questions. |
| **Sage (spike)** | [`docs/EPIC-23_SPIKE_Sage.md`](docs/EPIC-23_SPIKE_Sage.md) | Filed 25 October 2026, nothing built. Seven ways to put SageMath in a book, from hand-typed formulas to an editable cell, scored on one card in an "Appendix: the arithmetic" of `hello-playbook`. A ```` ```sage ```` fence is plain content to the kernel, as ```` ```bowery ```` is; a default-on `sage` module in `bower` runs a chapter's cells and judges ```` ```sage-out ```` with `output="run"`'s `[...]` elision. Target: the hand-typed numbers in `docs/2_Probabilities_1_Table.md`. |
| **Figures** | EPIC-18 § Recommendation | Not yet written. Promote M3's SVG contract and `figures.js` to the documented way a bower book draws; ~~hash `theme/` into the site fingerprint~~ (done, EPIC-19 Phase 3, 18 October 2026); one tab stop per figure, arrow keys inside (717 stops on the appendix page now); decide whether M4's per-target embed is worth building; ~~start the poker drawing crate beside pkcore~~ (bowery's `draw` is that crate: EPIC-20, and bower links it for the table stills since EPIC-21). |
| **Authoring bridges** | spec § 14 | Obsidian and Scrivener. Explicitly scoped only after Phase 5. |
| **Forges** | [`docs/DESIGN_Forges.md`](docs/DESIGN_Forges.md) | A `forgejo` `Forge` kind, named forges in `bower.toml`, per-forge link templates and rendering, and `bower forge up/down/status` over a three-service compose file. Also the first way to test the `Forge` trait end to end — the known gap below. Design written, not scheduled; five open questions of its own (§ 11), one of them EPIC-09's: whether Forgejo marks a PR merged when main is pushed past it. |
| **Voice** | [`docs/EPIC-10_Voice.md`](docs/EPIC-10_Voice.md) | The book as the source of truth for the ear: `<!-- voice … -->` cues in the prose, a `bower-voice` kernel beside `bower-core` that folds them into a narrator's script, a breakdown, and a palette fit (which characters a narrator can reach, and which two collide). Spike at `docs/spikes/bower-voice-spike/` — 41 tests, three mutations caught. Filed 10 September 2026; Phase 1 not started; five open questions (§ Open questions). |

### Order and seams: EPIC-12 to 16 and EPIC-26 to 28

Aligned 11 November 2026. There are two tracks, and they meet at editions.

| # | EPIC | After | Why here |
|---|---|---|---|
| 1 | ~~**28 Part A**, the home page~~ | — | **Shipped 11 November 2026.** Its relocatable-site test guards every link the later EPICs add. Built the generated-block seam (S5). |
| 2 | ~~**12**, back matter~~ | — | **Merged 17 November 2026** as PR #24 (`b6d9c2b`). `FileBiography` is ready for EPIC-15; the PDF has step labels, so print links work. |
| 3 | ~~**13**, exercises~~ | — | **Merged 17 November 2026** as PR #25 (`c6d6e78`). Unblocks 14; its `reveal="never"` binds 15. |
| 4 | **26**, section media | — | **Built, tabled 23 December 2026** on `epic-26-section-media`, not merged. Takes `digest` into the kernel (S1). |
| 5 | ~~**14**, `bower follow`~~ | 13 | **Merged 27 November 2026** as PR #30 (`e08a62f`). Set the `.bower/steps` `format 1` convention, so EPIC-26's media sheet cites a shipped format (S4). |
| 6 | **27**, media hosting | 26 | Content-addressed keys are what let an edition pin its recordings. |
| 7 | **16**, editions | 26, 27 | Pins text and media together. Decides S2. |
| 8 | **15**, the scrubber | 12, 13 | Reuses 12's fold; respects `reveal="never"`. |
| 9 | **28 Part B**, the imprint | 27 | Shared `[media]` needs 27. |

Seams. Each one is the same thing planned twice, or a rule one EPIC breaks for another. Each now has a line in every EPIC it touches (`e1e7737`):

- **S1 — `digest` moves into the kernel twice.** EPIC-16 (Status row "`digest` moved in") and EPIC-26 (Kernel row) both promote `publish.rs`'s FNV-1a `digest`. The first one to ship moves it; the other reuses it. EPIC-26's section digest is also what EPIC-16's errata ask ("what changed since X"), so errata could be reported per section.
- **S2 — A frozen epub links to a living page.** EPIC-26's epub and PDF "listen" line links to the hosted HTML page. EPIC-16's `TagScope` makes the epub and PDF frozen and the HTML living, so an edition's epub would play whatever was recorded *later*. EPIC-16 has to scope the listen link too, either to an edition URL or to EPIC-27's never-overwritten key.
- **S3 — Page scripts have two conventions.** EPIC-15 still says it writes "the project's first JavaScript" and plans `bower/assets/scrubber.js`. Since then `repl.js` has shipped as `bower/src/repl.js` + `include_str!` (`bower/src/repl.rs:31`), and EPIC-26's `media.js` copies that. EPIC-15 should copy it too.
- **S4 — One line format, four files.** *Resolved by EPIC-14: `.bower/steps` shipped first and set the `format 1` header and parse convention (`bower_core::follow::Manifest`).* The other three follow it: the media sheet (EPIC-26), `EditionManifest` (EPIC-16) and `media.lock` (EPIC-27).
- **S5 — Generated blocks.** *Resolved by EPIC-28 Part A: the seam is
  `Renders::push_generated` (EPIC-28 corrigendum 2).* These go through the same seam, `render::chapter` (`bower/src/render.rs:24`, reached by the preprocessor): `home=` (EPIC-28), `index=` (EPIC-12), EPIC-16's errata chapter and EPIC-26's proposed media index (a fourth EPIC-12 index). EPIC-12 assumes it builds that seam. With 28A first, it reuses it instead.

## Ideas — not yet EPICs

From [`docs/bower-ideas.md`](docs/bower-ideas.md) (concept doc 0.1, 10
September 2026). Nothing there is a commitment. Its admission rule: every idea
is a pure function of what the kernel already computes, or adds at most one
annotation key. The doc was drafted as if only Phase 1 were built. Read its
"Attaches to" column against what has shipped since.

Ranks 1–7 of its shortlist are now EPICs. EPIC-11 has shipped; the rest are
Planned. Each EPIC records where the idea met shipped code and changed shape:

| Rank | Idea | EPIC |
|---|---|---|
| 1 | **A1** captured diagnostics | [EPIC-11](docs/EPIC-11_Diagnostics.md) — shipped |
| 2 | **A9** generated back matter | [EPIC-12](docs/EPIC-12_Back_Matter.md) — built |
| 3 | **A4 + A5** exercises and `bower follow` | [EPIC-13](docs/EPIC-13_Exercises.md) — built; [EPIC-14](docs/EPIC-14_Follow.md) — built |
| 4 | **A3** the scrubber | [EPIC-15](docs/EPIC-15_Scrubber.md) |
| 5 | **A6** verified alternate branches | [EPIC-09](docs/EPIC-09_Branches.md) |
| 6–7 | **B1 + B3 + B4 + C4** permalinks, errata, toolchain board, receipt | [EPIC-16](docs/EPIC-16_Editions.md). B1's DOIs and B4's board are deferred inside it. |

The rest stay ideas:

| Rank | Idea | Where it lands here |
|---|---|---|
| 8 | **A2** wasm components in the browser | Answers open question 9 by going around pyodide. |
| 9–14 | B5 slides and workshops, B2 verified translations, C1 + C2 other authors and a PR bot, C3 classroom, A7/A8/B6/B7/C5/C7, C6 hosted | Wait for their trigger (a talk date, a translator, a second author). A8 is half done: the PDF and epub ship, the margin tags and QR codes do not. |

The doc's Part F carries eight open questions of its own. Q7 is the big one:
is Bower-for-others a goal, or a side effect?

### Other ideas

- [ ] **Look over an untrusted book before running it.** `verify` and
  `publish` run the book's own code, and the README now says to run them only
  on a book you trust (added 21 November 2026, after an Aikido finding on
  `verify.rs`'s `Program::run`). Nothing helps you decide whether to trust one.
  Two parts:
  - **`bower inspect`**, which runs nothing. It lists what `verify` and
    `publish` would execute, built from what the kernel already parses:
    - every distinct command: `bower.toml`'s `check` and `verify`, REPL
      transcript commands, and `repl_build`;
    - every step that adds or changes a `build.rs`, a `proc-macro` crate, a
      script under `bin/`, or a `git`/`path` dependency or `[patch]` in a
      `Cargo.toml`;
    - every step that changes `rust-toolchain.toml`.

    The output is readable to a person, and it exits non-zero on a fixed list
    of findings so CI can gate on it.
  - ~~**`verify --sandbox`**~~ — shipped 23 December 2026 as EPIC-30's
    `bower verify --runner sandbox`. Only `bower inspect` is left. Was: runs the same commands in a container: no
    network after the dependencies are fetched, the step's tree mounted
    read-only except `target/`, and the process group's timeout kept. Docker or
    Podman, chosen the way `need` chooses `pandoc`.

  The trigger is idea **C1 + C2** above (other authors and a PR bot): a bot
  that verifies a contributor's pull request runs that contributor's code.

### Deferred from EPIC-09

What [EPIC-09](docs/EPIC-09_Branches.md) left out on purpose, each waiting for
a chapter that needs it. Any of them is an EPIC of its own when it comes, proven
on `hello-playbook`.

| Deferred | Today | Trigger, and what it costs |
|---|---|---|
| **Branches off branches** | `FromNotOnMain`: `from=` must name a main step (Decision 19) | A chapter that forks an experiment from an experiment. The fold generalises — main becomes one more `BranchState` — so the cost is in the lock and the render, not the kernel. |
| **Merges into branches** | `MergeOnBranch`: a merge sits on main (Decision 19) | A chapter that folds one branch into another before main. Lifts with the one above. |
| **Rebases** | Not modelled; a branch's parents are fixed plan values | A chapter about rewriting history. Every SHA after the rebase point moves, so replay's blast-radius golden needs a rebase case. |
| **Closing a PR without merging** | An abandoned branch's PR stays open (open question 3, Decision 25) | A chapter that needs "reviewed, declined" — a *Failures* story. Likely a `pr_state="closed"` key; cheap now that Decision 8 stands. |
| **Review comments as book content** | Not modelled (open question 4) | A real chapter that teaches through a PR conversation. A second body of prose the book must own. |
| **Merging on the forge** | Bower makes every merge commit itself, deterministically (Decision 8) | Probably never: a forge-side merge commit cannot be byte-reproducible. Revisit only if a forge refuses to mark a PR merged by a plain push — see the Forgejo question in [`DESIGN_Forges.md`](docs/DESIGN_Forges.md) § 11. |

## Spikes

Throwaway code that settled a design before an EPIC was written. None is a
workspace member, so `make ayce` never sees them.

| Spike | Behind | State |
|---|---|---|
| [`docs/spikes/bower-voice-spike/`](docs/spikes/bower-voice-spike/) | EPIC-10 | 41 tests green. Promoted, not copied, into `bower-voice/` in Phase 1. |
| [`docs/spikes/bower-jupyter/bower-ipynb-poc/`](docs/spikes/bower-jupyter/bower-ipynb-poc/) | `--target ipynb` | Python and Docker. Not run in this refresh — it needs `pkcore.py` and Jupyter. |
| [`docs/spikes/pr-remote/`](docs/spikes/pr-remote/) | EPIC-09 slice 2 | Two runs against `abstecker/bower-sandbox`, 14 September 2026, settled open questions 1 and 2 for GitHub. The EPIC shipped; the spike stays as the harness for the Forgejo half of question 1, but `run.sh` speaks only `gh`, so a Forgejo run needs its own client first. |
| [`docs/spikes/figures/`](docs/spikes/figures/) | EPIC-18 | `check.sh` (the paper probe), `SCORECARD.md`, and the two off-book methods: `m1-iframe/` (README and Playwright screenshot script) and `m6-wasm-js/` (pkcore in wasm; `cargo test` green, with pkcore's 42s/42o gap pinned). Excluded from the workspace. |

## Known gaps

Carried from the EPIC corrigenda. Detail and file references in
[`docs/TECHNICAL_DEBT.md`](docs/TECHNICAL_DEBT.md).

- [ ] Dependency advisories blocked upstream: `smallvec` 1.15 (through `gix`), `bit-vec` 0.8 (tests only, through `proptest`), and `rand` 0.9, now only through `proptest` (tests only; `pkcore` and `bowery` moved to `rand` 0.10 in PR #44). `heapless` 0.8 left the tree with `gix` 0.91 on 23 December 2026
- [ ] EPIC-29 and EPIC-30 left decided limits ([`docs/TECHNICAL_DEBT.md`](docs/TECHNICAL_DEBT.md) § From EPIC-29, § From EPIC-30). Worst: `repl_build` still runs a book's code on the host at render time, and docker has never been tested as the sandbox engine
- [ ] `bower verify` does not run the book's own gate — the defect it found was caught by eye, not by the tool
- [ ] `GitHubForge` is untested, releases included — every `gh` and `git push` call is the acknowledged last inch. It has now cost two real defects (the lease, and the garbled release refusal); `push_ref_args` and `push_refs_args` (which replaced `push_branch_args` in EPIC-09 slice 2) are the first pieces pulled out into something testable
- [ ] Play cells (spec § 15) are neither rendered nor verified
- [x] ~~The site staging directory is `temp_dir()/bower-site-<pid>`.~~ Fixed 25 November 2026: a random `0700` `TempDir`, removed on every exit (`ForgeCli::stage_site`). Was: On a shared `/tmp`, another local user can create it first and read or add to what `bower push` publishes. Use a random `0700` directory and clean it up on failure too ([`docs/TECHNICAL_DEBT.md`](docs/TECHNICAL_DEBT.md) § From the Aikido scan, 21 November 2026)
- [x] ~~The REPL control's browser side has no scripted check.~~ Fixed 25 November 2026: `make hello-e2e` (`books/hello-playbook/e2e/`), run by `slow.yml`, drives ch08's and ch09's prompts (EPIC-25 corrigendum 11)
- [ ] 🤖 Eight `#[deprecated]` kernel wrappers (`plan`, `lock_text`, `drift`, `error_codes`, `normalize`, `rewrite`, `tidy`, `show_marker`) left by the free-function sweep shipped in 0.3.0 (24 December 2026) and must go in the next release. ~~~380 module-level free functions~~ — cleared 16 November 2026 (`b6f2118`, `253710d`)
- [ ] Exercises have no place to *discuss* a reader's answer — a per-exercise link to a Discussion or similar (exercises spec § 2). Narrowed 26 November 2026: *judging* one is built — `bower-follow check` on the reader's machine, and `check --at <step>` in their fork's CI (EPIC-14). A place to discuss one waits on `bower-ideas.md` Part F Q8
- [x] ~~Exercises cannot carry a hidden solution the book does not print~~ — closed 17 November 2026 by EPIC-13's `solution=` and `reveal="never"`
- [ ] Nothing reports whether a *published artifact* is current — `status` covers the lock, the repo, and the site, but not the PDF or epub
- [ ] An SVG epub cover is legal but unevenly supported; no reader has been tested
- [ ] EPIC-14 left five decided limits ([`docs/TECHNICAL_DEBT.md`](docs/TECHNICAL_DEBT.md) § From EPIC-14): a mixed step is refused by `next --hands-on` (open question 1), `bower-follow check` has no timeout (matters for `check --at` in CI), commands split on whitespace, recovery without the state file lands at the start step, and staleness is checked on main-line steps only
- [ ] 🤖 Two notes on the verify worker pool: Ctrl-C no longer reaches a running step (the price of the timeout's process group), and old work directories keep a stale `target/`
- [ ] 🤖 Twenty-two items from the 11 November 2026 deep review ([`docs/TECHNICAL_DEBT.md`](docs/TECHNICAL_DEBT.md) § Deep review, 11 November 2026); two closed the same day (`--record` over a drifted REPL transcript, and `op="copy"`/`hand:` symlinks). ~~the site fingerprint ignores `bower.toml`~~ and ~~the site commit uses the user's global git config~~ closed 23 December 2026. 20 are open. Worst open: REPL replies are judged with `[...]` elision, which EPIC-25 rules out
- [ ] 🤖 Eight open findings from the 15 September 2026 deep review ([`docs/TECHNICAL_DEBT.md`](docs/TECHNICAL_DEBT.md) § Automated review findings). The timeout finding closed 18 September; `verify --record` rewriting chapters in place closed 10 November (staged, then renamed)
- [ ] EPIC-28 Part A left three ([`docs/TECHNICAL_DEBT.md`](docs/TECHNICAL_DEBT.md) § From EPIC-28 Part A); two are open: a home page can link a PDF that was never built, and suffix chapters list under the last part. ~~`404.html` is unstyled on any project site~~ — fixed 15 November 2026: `bower publish` passes `[book] site`'s path to mdBook as `site-url`; a push of `hello-playbook` puts it live
- [ ] EPIC-09 left thirteen debt items. ~~A push interrupted while main stands on a stepping stone leaves the remote failing the marker gate for good~~, closed 24 December 2026. One can still strand a live repository: the gate reads `STEPS.md` from the forge's default branch rather than `main`. Most of the rest are edges no book reaches yet: an all-branch book, a branch named like a `-end` tag, unescaped `|` and `)` in branch names and PR titles, and one mistake reported twice. One is nearly free since slice 2: naming remote branches the book dropped, because `schedule` already reads every remote head.

## Open questions — decisions, not code

From `bower-spec.md` § 12. Six are closed (gix, failure-only snapshots, crate
names, repo layout, repo CI, block library); these four are not.

| # | Question |
|---|---|
| 7 | Wheel distribution for notebooks |
| 8 | `expect` for play cells — the Jupyter POC tried `expect="raises"` and it works |
| 9 | JupyterLite / pyodide — idea A2 proposes going around it with wasm |
| 10 | `devenv.nix` — hand-authored per repo, or derived? |

Decided 4 September 2026: **(4)** yes, generated repos get GitHub Actions that
re-verify on push; **(6)** the block library is core, not an extension.

**(2)** was decided 4 September as one repo per book and **reversed 5
September**: every book's source lives in this workspace under `books/`.
Standing up the first real book settled it by trying the other answer first.
Generated repos are unaffected — each book still publishes to its own GitHub
repository. See `bower-spec.md` § 12.

## Recently fixed

- **One failed Pages call left a site unserved for good.** `bower push`
  enabled Pages only for a site branch that run had created. So if the branch
  push worked and the `gh api` call after it failed, every later push found
  the branch already there and never tried again. Nothing reported it either:
  the dry run's `pages` line was gated the same way. That is the "pushed but
  never served" defect of 5 September, reached through a partial failure.
  Fixed 15 September 2026: the plan reads Pages once the gates pass. It
  enables Pages for a new branch as before, or for an existing one Pages is
  not serving yet, and the dry run says which. A branch that is already served
  gets no extra call. Found by the deep automated review.

- **A `site_branch` git read as an option could delete the remote's refs.**
  `site_branch` was never validated, and the site push passed it to `git push`
  as a bare argument. With `site_branch = "--mirror"`, that became a mirror
  push, which deleted every branch and tag the site did not carry. Found by the
  deep automated review and reproduced against a local bare repository. Fixed
  15 September 2026 with two guards: `bower push` refuses any site branch name
  a chapter's own branch could not have, before any forge call, and the site
  push names the branch only inside a `HEAD:refs/heads/<branch>` refspec.

- **A book could render with every directive still on the page.** mdBook 0.5
  renamed the top-level key of the preprocessor envelope from `sections` to
  `items`. `bower::mdbook` read only `sections`, so under 0.5 it found no
  chapters, handed the book straight back, and mdBook reported a successful
  build of a book whose directives had never been applied — no error anywhere,
  on either side. Fixed 7 September 2026: both names are read, newest first,
  and the 0.5 envelope shape is a unit test rather than a version to keep up
  with. The `#[ignore]`d preprocessor test is what caught it, which is the
  argument for running the slow lanes in CI.

- **Two `#[ignore]`d publish tests had rotted.** They opened
  `hello-playbook.epub` and `hello-playbook.pdf`; an artifact has carried the
  book's version in its name since `[book] version` landed, so the files were
  `hello-playbook_0.1.0.epub` and `.pdf` and the tests failed on the one thing
  that had not gone wrong. Fixed 7 September 2026: they ask `artifact_name`
  what the file is called instead of repeating the answer.

- **A pushed site branch was not a served site.** `bower push` created and
  force-pushed `gh-pages` and stopped there, so on a repository nobody had
  configured by hand GitHub kept its `build_type: "workflow"` default, pointed
  at `main`, and never built once. Everything the tool said was true — the
  branch really was published, `status` really was in sync — while the URL
  404'd indefinitely. Fixed 5 September 2026: `Forge::enable_pages` points
  Pages at the site branch and requests the one build that the branch push
  could not trigger, but only for a branch that run created, and never on a
  repository already serving something. The decision is pure and tested;
  only the `gh api` call is the last inch.

- **`bower push` could publish a repository once and never again.** The branch
  push ran `git push --force-with-lease <url> main:main`. A bare
  `--force-with-lease` compares against a *remote-tracking* ref, and a push to
  a URL has none, so git answered `stale info` and refused — every push after
  a repository's first one, which is the only kind that matters, since a
  generated repo is republished whenever the book changes. The first push to an
  empty remote succeeded, which is why `hello-playbook` shipped and nothing
  looked wrong. Fixed 5 September 2026: `remote_head` reads the branch with
  `git ls-remote` and the lease carries that value explicitly. Still a lease —
  a remote that moved between the read and the push is still refused, proven
  against a local bare repository before the change was written.

- **The book's name changed with the spelling of its path.** `book_name` took
  the book root's last path segment, and `--book` defaults to `.`, which has no
  last segment. Running Bower from inside a book — the normal way — fell back
  instead, and the five call sites do not pass the same fallback: `STEPS.md`
  got the target repo's name and `.bower-site` got the literal `"book"`, so
  `status` called the site stale forever. Invisible in `hello-playbook`, whose
  directory and target repo share one name; found 5 September 2026 on the first
  real Phase 5 book, where they differ. Fixed by normalizing the root with
  `std::path::absolute` before naming it — no filesystem access, so an
  unrendered book still has a name and a symlinked one keeps the name the
  reader typed.

- **`bower verify` blamed the book for its own scratch tree.** The default
  `--work target/bower-verify` sat inside the book's cargo workspace, so cargo
  refused every step's tree and all twenty true claims reported false. No test
  saw it: every test passed `--work` explicitly. Fixed 3 September 2026 — the
  default moved under the system temp directory, and a nested work directory now
  stops with a named error instead of judging the book.

- **[DEFECT: three review findings](docs/DEFECT_Review_Findings.md)** — the
  scaffolding was deleted at step 1 (every generated repo shipped with no
  licence), `verify --step` failed on multi-repo books, and the `show=` key was
  ignored at render time.

- **[DEFECT: path traversal](docs/DEFECT_Path_Traversal.md)** — book-controlled
  `file="…"` and `SUMMARY.md` links reached `Path::join` unvalidated. Found in
  review, reproduced against the real binary, fixed at the I/O boundary, and
  covered by eleven tests.

## Recently completed

- **bowery 0.4, pkcore 0.25, Rust 1.100.1** (23 December 2026, PR #44) — in a
  table a reader plays, the big blind now moves one player per hand. *Rust for
  Failures* vendors the `v0.4.0` browser build.
- **[EPIC-30 — the sandbox runner](docs/EPIC-30_Sandbox_Runner.md)** (23
  December 2026, PRs #41 and #43) — `bower verify --runner sandbox` and
  `bower branch-report` run a book's commands in a rootless podman or docker
  container: no network, no host files, resource limits. The image is built
  locally with `make sandbox-image` and never pulled. `make slow` proves it
  against hostile refs. `verify`'s default is still `host`.
- **[EPIC-29 — untrusted books](docs/EPIC-29_Untrusted_Books.md)** (19
  December 2026, PRs #31, #32, #34, #38–#40, and `4c88d7b`) — the answer to
  the Aikido pentest: links refused in a book, private scratch, a clean child
  environment, terminal-safe display, the `Runner` seam, a sealed site, a
  hostile-book fixture, and [`SECURITY.md`](SECURITY.md).
- **[EPIC-14 — `bower follow`](docs/EPIC-14_Follow.md)** (built 26
  November 2026, merged as PR #30, `e08a62f`) — a reader's CLI for a
  generated repo. Every repo's final tree carries `.bower/steps`, and the
  verification matrix moved into `bower-core` (`Verdict`), so `bower verify`
  and the reader judge alike. `bower-follow` (`start`, `where`, `diff`,
  `next`, `next --hands-on`, `check`, `check --at`) depends on `bower-core`
  alone and has no network code; `bower follow` hands over to it.
  `bower verify --hands-on` reports which steps are real exercises (on the
  sample book: 7 exercises, 20 trivial, 5 reading). Seven open questions
  stay open; five decided limits are in the debt doc.
- **[EPIC-13 — strict exercises](docs/EPIC-13_Exercises.md)** (built 17
  November 2026, merged as PR #25, `c6d6e78`) — `tests=` names the tests a `test_fail`
  exercise hands the reader. Verify upholds the step only if exactly those
  fail, and the answer only if each passes; the plan refuses a misspelled or
  deleted test. `solution=` names a distant answer, and `reveal="never"`
  keeps it off every page. Strict exercises carry `Bower-Exercise-Tests`,
  `Bower-Solution` and `Bower-Solves` trailers, the repo-side contract
  EPIC-14 reads.
- **[EPIC-12 — generated back matter](docs/EPIC-12_Back_Matter.md)**
  (built 16 November 2026, merged as PR #24, `b6d9c2b`) — `index="failures|steps|files"` puts a failure index,
  a step index and a file index where the author places them, in all three
  targets, through EPIC-28's `Renders` seam. The failure index reads rustc
  codes, `deny`/`forbid` lints and failing tests from EPIC-11's
  recordings, then lists the failures by code or lint. Every file gets its created/changed/deleted history from a tree
  diff against its first parent. Off the site, step anchors are now pandoc
  spans, so the PDF has labels to link to. The PDF rows give page numbers.
  `hello-playbook` gained `Appendix: back matter`. Phase 6, the play index,
  waits on `--target ipynb`.

- **[EPIC-28 Part A — the book's home page](docs/EPIC-28_Book_Home.md)**
  (11 November 2026, `2124a9c`, `03d1f23`, `30c2d41`) — a `home="…"`
  directive and `HomeBlock` in the kernel; four blocks (cover, editions,
  contents, narration) through `Renders::push_generated`; `hello-playbook`
  opens on `home.md`, and `make slow` checks the site has no absolute
  self-links. Part B (the imprint) is under § Next up.
- **Output captions** (`ddfa294`, `38ae7fa`) — a recorded output's caption
  shows the checkout and run commands a reader types, and the fence opens
  with the commands that printed it.
- **[EPIC-25 — the REPL control](docs/EPIC-25_Repl.md)** (1 November 2026,
  PR #23) — `repl="<command>"` binds a transcript to a step; `bower verify`
  feeds its inputs to the step's program and judges the replies; HTML gets a
  live prompt over a wasm `Session` built with `repl_build`; paper gets the
  transcript. Proven in `hello-playbook` ch08–09. Followed by a panic shown
  in place of a reply (`d871ce0`) and `prompt="…"` (`64c697b`). The scripted
  browser check followed 25 November 2026 (`make hello-e2e`).
- **`op="copy"`** (3 November 2026, `df98587`) — a block's file is read from
  the book (`src=`) rather than the fence, so a crate the book owns can reach
  the generated repo without living on the page.
- **Hover and `show_region_markers`** (1 November 2026, PR #22) — a repo can
  hide region markers on the page that it strips from the repository, and a
  partial block offers its whole file on hover (`theme/whole-file.js`).
- **[EPIC-24 — `part="name"`](docs/EPIC-24_Parts.md)** (31 October 2026,
  PR #21) — one file written as several fences; `hello-playbook` ch04's
  `src/lib.rs` is two parts, every replayed SHA unchanged.
- **[EPIC-22 — branch reports](docs/EPIC-22_Branch_Reports.md)** (25
  October 2026, PR #18; tags in PR #19) — `bower branch-report --out …`
  lists every branch and tag on a book's remote, annotated tags peeled, and
  runs the book's own `check` then `verify` on each tree; site branches are
  skipped. `make branch-report-hello`, `-failures`, `-hell`.
  `books/rust4failures/BRANCH_REPORT.md` is the first one.
- **[EPIC-18 — figures (spike)](docs/EPIC-18_SPIKE_Figures.md)** (10 October
  2026, PR #14) — five drawing methods in the sample book's "Appendix:
  figures", scored on twelve criteria. Recommends M3 for the sample book and
  M7, fed by pkcore, for the poker books. Its follow-up is the *Figures* row
  under § Next up.
- **[EPIC-17 — parts](docs/EPIC-17_Chapter_Grouping.md)** (19 September
  2026, PR #12) — `# Part` titles reach the epub's table of contents and the
  PDF. Open questions 2, 3 and 5 stay open, none blocking.
- **[EPIC-21 — the `bowery` block](docs/EPIC-21_Bowery_Block.md)** (25
  October 2026) — a chapter writes a ```` ```bowery ```` fence holding a
  table config in YAML, and bower checks it against pkcore's and bowery's
  rules in `build`, `verify`, `publish` and the preprocessor, printing every
  problem as `chapter:line: …` (pkcore's pre-DEFECT_040 The Hand: seven
  findings, Seats, Result and Money). HTML gets a live `<bowery-table>` with
  the still inline; the epub and PDF get the still, drawn by bowery's own
  renderer as a generated asset. *Rust for Failures* has two: the prelude's
  table against eight bots, and The Hand in "Why Rust", where the reader
  takes Negreanu's seat. The book vendors bowery `v0.3.0` (`bowery.lock`,
  `make bowery-fetch`, `bowery-check`, `bowery-e2e`), which must be the
  release bower links. EPIC-19's book side is retired. The workspace moved
  to Rust 1.99.0. No kernel, planner or `bower.lock` change.
- **[EPIC-20 — bowery](docs/EPIC-20_Bowery.md)** (22–25 October 2026, in
  the `bowery` repo: `v0.1.0`, `v0.2.0`, `v0.3.0`) — one poker table
  control, configured not compiled: a Rust kernel (config, check, game,
  frame, SVG) that bower links, and the `<bowery-table>` browser build that
  books vendor.
- **[EPIC-19 — the table in the page](docs/EPIC-19_Table.md)** (18–19
  October 2026, `547bac1`, `a863dda`, `2ee38da` + the v0.2.2 bump) — a reader
  of the HTML *Rust for Failures* presses Deal in the prelude and plays a hand
  against pkcore's eight bots, from the book's own origin and nothing else;
  the epub and PDF carry a 2× still of the same table. Upstream, pkarena0-web
  grew `<pk-table>` (v0.2.1) and fixed its seats for a narrow host (v0.2.2);
  the book vendors the release by tag and digest (`play/pkarena.lock`,
  `make table-fetch`, `table-check`, `table-shot`, `table-e2e`), and
  `theme/table.js` upgrades an ordinary picture in HTML only. The one bower
  change: `site_fingerprint` hashes `theme/**` and `book.toml`.
- **Parallel verification** (18 September 2026, `1715314` + `d2f04c6`) —
  four workers, each with its own target directory, results in document
  order, and the toolchain probe run one at a time. About 2× on the sample
  book. The first commit's workers held the queue lock for a whole step, so
  they took turns; a review caught it before the branch merged. Then:
  `timeout = <seconds>` per repo (a killed step is broken, whatever it
  claimed), `--jobs N` (default: cores, at most four), and a stop on the
  first error.
- **[EPIC-09 — branches, merges, and pull requests, slice 2](docs/EPIC-09_Branches.md)**
  (14 September 2026, PR #7; review fixes in PR #8) — `bower push` puts every
  declared pull request on the forge through a pure schedule the dry run
  prints: branches and main's first move in one atomic push, a merged branch's
  PR opened on a stepping stone and merged by the push of main, open PRs
  edited when their digest differs, merged and closed PRs left alone, fork PRs
  never touched, and main put back on its head if a push stops on a stone.
  Live on `abstecker/hello-playbook`: `feat/greet-many`'s PR merged by Bower's
  merge commit, `try/shout`'s left open, and a second push opens nothing.
- **[EPIC-09 — branches, merges, and pull requests, slice 1](docs/EPIC-09_Branches.md)**
  (13 September 2026, `feat/branches`) — four directive keys (`branch=`,
  `from=`, `merge=`, `pr=`), a per-line fold, `MergeConflict` at region
  granularity, branch refs and `Bower-Line`/`Bower-Merges` trailers, `PULLS.md`,
  branch drift in `status`, the footer's branch and compare links, a merge's
  own `step-meta` line, and `bower push` publishing every branch with its own
  lease. The sample book's `ch07-try-it-on-a-branch.md` carries one unmerged
  branch and one two-parent merge. Slice 2 (the forge's pull requests) followed
  the next day.
- **[EPIC-11 — captured diagnostics](docs/EPIC-11_Diagnostics.md)** (12 September 2026, merged as PR #5) — 9/9 components. `output="check"|"verify"` records what the compiler said as book content; `verify` fails on drift, `--record` writes it, `[...]` trims it. Found and fixed: `verify` under `make` ignored every tree's toolchain pin.
- **Releases** (3 September 2026) — `bower push` hangs a GitHub release off
  `[book] version` and attaches every `.pdf`/`.epub` in the repo's `assets`
  directory. Decided locally, published last, refused when half-configured.
  Never yet run against real GitHub.
- **Covers** (3 September 2026) — `cover.svg` plus optional `cover.png`,
  composed into one self-contained SVG before either renderer sees it, so the
  epub and the PDF cannot show different covers. The sample book gained an
  `Appendix: credits` chapter carrying its cover photograph's CC BY-SA 3.0
  attribution.
- **`make ship-hello` / `make ship-hello-execute`** (3 September 2026) — the
  whole sample-book sequence, split so `--execute` is written down once.
- **[EPIC-01 — replay](docs/EPIC-01_Replay.md)** — 11/11 components. Deterministic git replay, tags, trailers, `STEPS.md`.
- **[EPIC-02 — verification](docs/EPIC-02_Verification.md)** — 8/8 components. `bower verify` against a real compiler.
- **[EPIC-03 — the mdBook preprocessor](docs/EPIC-03_Preprocessor.md)** — 10/10 components. Directives stripped, display markers applied, anchors and line-anchored footers injected.
- **[EPIC-04 — `bower status`](docs/EPIC-04_Status.md)** — 5/5 components. Book ⇄ lock ⇄ repo drift, named and exit-coded.
- **[EPIC-05 — `bower push`](docs/EPIC-05_Push.md)** — 6/6 components. Publishing, behind a guard with no override.
- **[EPIC-06 — `bower publish`](docs/EPIC-06_Publish.md)** — 9/9 components. One render plan, two targets: mdBook HTML and a pandoc epub.
- **[EPIC-07 — `--target pdf`](docs/EPIC-07_Pdf.md)** — 6/6 components. Typst, chosen by measurement; the PDF is byte-identical across runs.
- **[EPIC-08 — the site branch](docs/EPIC-08_Site.md)** — 6/6 components. `bower push` ships the rendered book, gated like the code branch, and `status` catches a stale site.
- **The sample book** — `books/hello-playbook/`, nine chapters, two appendices and a footnotes page, thirty steps.

## Health

| Signal | State |
|---|---|
| Tests | 1306 passing, 0 failing, 37 ignored (`cargo test --workspace`, 24 December 2026 at `8c73f57`) |
| Slow lanes | 37 `#[ignore]`d; `slow.yml` green on `main` 24 December 2026 at `8c73f57` |
| Clippy | 0 warnings, pedantic, `--all-features` (by CI) |
| Kernel purity | `cargo tree -p bower-core -e normal` prints one line |
| Code markers | none in code. One prose `TODO` in *Rust for Failures* (`prelude/ch00e-the_plan.md:46`) |
| Stale docs | EPIC-15's Actions still say it is blocked on EPIC-13, which merged 17 November 2026. EPIC-26's header on `main` says *Nothing built*; it is built on its branch. EPIC-29's Actions list Aikido findings the ledger now counts as closed. |
| Leftover branches | 🤖 `tag-report` (local and remote; its work merged as PR #19) and `docs-epic-headers` (local, one doc commit from 30 November 2026, since overtaken) look safe to delete. `stash@{0}` ("cards", 8 October 2026) holds an old edit of `ch02-cards.md`; look before dropping it |
| Free functions | none outside `fn main`, tests and eight `#[deprecated]` wrappers (16 November 2026) |
| Open GitHub issues | none |
| `make ayce` | not run in this refresh; its lanes are green in CI at `8c73f57` |
| CI | GitHub Actions: `ci.yml` (the `ayce` lanes, in parallel) on every push and PR; `slow.yml` (the `#[ignore]`d lanes and the sample book rendered) on `main`, weekly, and on demand |
