# Aikido findings: what was found and what was done

This is a ledger of every issue Aikido filed against `bower`
([repository 3867811](https://app.aikido.dev/repositories/3867811)) in its
scan of `main` on 28 November 2026. For each issue it records what was
wrong, what fixed it, and where the fix landed.

- **Threat model:** a book is untrusted input
  ([`SECURITY.md`](../SECURITY.md) § Threat model). People clone books to
  contribute to them, and CI runs `bower verify` on pull requests.
- **Plan for the remaining work:**
  [EPIC-29](EPIC-29_Untrusted_Books.md) (hardening against untrusted books)
  and [EPIC-30](EPIC-30_Sandbox_Runner.md) (a sandbox for fetched code).
- **Keeping it current:** when a fix merges, move its rows to **Fixed**,
  name the PR, and add a section under [§ Fixes by PR](#fixes-by-pr).

## Status

*As of 24 December 2026, `main` at `4f8025c`.*

| Outcome | Count |
|---|---|
| **Fixed** | 38 |
| **Documented**, `--help` only, by design | 1 |
| **Dismissed** in Aikido (false positive or by design) | 11 |
| **Open** in Aikido | 0 |
| **Blocked upstream** (dependency advisories) | 2 |
| **Total**, from the 28 November scan | 52 |

Issues filed after the 28 November scan are not counted above; see
[§ Filed since the scan](#filed-since-the-scan).

AI pentest findings do not close on a rescan. Once a fix is on `main`, resolve
each finding by hand in Aikido, citing the commit (EPIC-29 § Actions). This
ledger records the fix, not Aikido's state.

| PR | Merged | Commits | Findings |
|---|---|---|---|
| [#31](https://github.com/ImperialBower/bower/pull/31) | 29 November 2026 | `49504f9`, `630d24e`, `444c507` | 20 fixed |
| [#32](https://github.com/ImperialBower/bower/pull/32) | 30 November 2026 | `6686215` | 6 fixed, 1 documented |
| [#34](https://github.com/ImperialBower/bower/pull/34) | 6 December 2026 | `04cbc81` | 5 fixed, 2 dismissed |
| none, direct to `main` | 6 December 2026 | `4c88d7b` | 4 fixed |
| [#39](https://github.com/ImperialBower/bower/pull/39) | 19 December 2026 | `46422a8` | 1 fixed |
| [#43](https://github.com/ImperialBower/bower/pull/43) | 23 December 2026 | `9a20459` | 1 fixed, 1 dismissed |

---

## Ledger

Every issue, by ID. Links go to the issue in Aikido.

### Fixed

| Aikido ID | Type | Sev | Finding | Fix | PR |
|---|---|---|---|---|---|
| [1155699671](https://app.aikido.dev/issues/single/1155699671?groupId=179505) | CI | — | Download without an integrity check | sha256 check | #31 |
| [1155699711](https://app.aikido.dev/issues/single/1155699711?groupId=179505) | CI | — | Download without an integrity check (`slow.yml:102`) | sha256 check | #31 |
| [1155699736](https://app.aikido.dev/issues/single/1155699736?groupId=179505) | CI | — | Download without an integrity check | sha256 check | #31 |
| [1155699612](https://app.aikido.dev/issues/single/1155699612?groupId=179505) | CI | — | `checkout` persists credentials (`figures.yml:49`) | `persist-credentials: false` | #31 |
| [1155699634](https://app.aikido.dev/issues/single/1155699634?groupId=179505) | CI | — | `checkout` persists credentials | `persist-credentials: false` | #31 |
| [1212291028](https://app.aikido.dev/issues/single/1212291028?groupId=179505) | CI | — | `checkout` persists credentials (`ci.yml:88`) | `persist-credentials: false` | #31 |
| [1156678556](https://app.aikido.dev/issues/single/1156678556?groupId=179505) | pentest | 72 | Book installs `.git/hooks` | `.git` paths refused | #31 |
| [1156678516](https://app.aikido.dev/issues/single/1156678516?groupId=179505) | pentest | 72 | Repo name deletes outside `out` | Plain repo names only | #31 |
| [1156678493](https://app.aikido.dev/issues/single/1156678493?groupId=179505) | pentest | 52 | `reveal="never"` leaks prose | Every block hidden | #31 |
| [1156678526](https://app.aikido.dev/issues/single/1156678526?groupId=179505) | pentest | 72 | Release assets escape the book | `BookPath` | #31 |
| [1156678533](https://app.aikido.dev/issues/single/1156678533?groupId=179505) | pentest | 71 | Symlinked assets published | `BookTree`, links refused | #31 |
| [1156678544](https://app.aikido.dev/issues/single/1156678544?groupId=179505) | pentest | 68 | Repo `template` paths escape | `Materialize::template` | #31 |
| [1156678541](https://app.aikido.dev/issues/single/1156678541?groupId=179505) | pentest | 68 | Site walkers follow symlinks | `refuse_links`, `BookTree` | #31 |
| [1156678486](https://app.aikido.dev/issues/single/1156678486?groupId=179505) | pentest | 67 | `verify --record` writes through a symlinked parent | `BookPath` | #31 |
| [1156678512](https://app.aikido.dev/issues/single/1156678512?groupId=179505) | pentest | 62 | Symlinked cover artwork | `BookPath` | #31 |
| [1156678525](https://app.aikido.dev/issues/single/1156678525?groupId=179505) | pentest | 58 | Chapter read follows symlinks | `BookPath` | #31 |
| [1156678536](https://app.aikido.dev/issues/single/1156678536?groupId=179505) | pentest | 55 | `BookFile::read` check-then-use race | Device and inode check | #31 |
| [1156678506](https://app.aikido.dev/issues/single/1156678506?groupId=179505) | pentest | 51 | Symlink cycle hangs `branch-report` | `BookTree` | #31 |
| [1156678515](https://app.aikido.dev/issues/single/1156678515?groupId=179505) | pentest | 45 | Symlinked `template.typ` | `BookPath` | #31 |
| [1156678507](https://app.aikido.dev/issues/single/1156678507?groupId=179505) | pentest | 43 | Chapter suggestions walk symlinks | `BookTree` | #31 |
| [1156678504](https://app.aikido.dev/issues/single/1156678504?groupId=179505) | pentest | 72 | Predictable verifier workspace | `Scratch` | #32 |
| [1156678490](https://app.aikido.dev/issues/single/1156678490?groupId=179505) | pentest | 62 | Cover output paths overwritable | Write, then rename | #32 |
| [1156678546](https://app.aikido.dev/issues/single/1156678546?groupId=179505) | pentest | 58 | Default scratch path redirectable | `Scratch`, `UserCache` | #32 |
| [1156678549](https://app.aikido.dev/issues/single/1156678549?groupId=179505) | pentest | 52 | `check-branches` predictable scratch | `mktemp -d` | #32 |
| [1156678491](https://app.aikido.dev/issues/single/1156678491?groupId=179505) | pentest | 46 | Scratch readable by other users | `0700` directories | #32 |
| [1156678497](https://app.aikido.dev/issues/single/1156678497?groupId=179505) | pentest | 43 | Staging file readable before chmod | `create_new`, `0600` | #32 |
| [1156678535](https://app.aikido.dev/issues/single/1156678535?groupId=179505) | pentest | 72 | Output repo's hooks run on push | Hooks off for `push` | #34 |
| [1155714228](https://app.aikido.dev/issues/single/1155714228?groupId=179505) | SAST | 70 | `Command` from a string, `verify.rs:515` | `ChildEnv` | #34 |
| [1156678547](https://app.aikido.dev/issues/single/1156678547?groupId=179505) | pentest | 65 | Book commands inherit the environment | `ChildEnv` | #34 |
| [1156678545](https://app.aikido.dev/issues/single/1156678545?groupId=179505) | pentest | 38 | Escaped child blocks past the timeout | Bounded output read | #34 |
| [1156678555](https://app.aikido.dev/issues/single/1156678555?groupId=179505) | pentest | 32 | `branch-report` has no resource limits | `Limits`, one deadline | #34 |
| [1156678498](https://app.aikido.dev/issues/single/1156678498?groupId=179505) | pentest | 32 | Control bytes in `bower status` | `Shown` | `4c88d7b` |
| [1156678519](https://app.aikido.dev/issues/single/1156678519?groupId=179505) | pentest | 30 | Control bytes in PR titles | `Shown` | `4c88d7b` |
| [1156678484](https://app.aikido.dev/issues/single/1156678484?groupId=179505) | pentest | 28 | Control bytes in `SUMMARY` links | `Shown` | `4c88d7b` |
| [1156678488](https://app.aikido.dev/issues/single/1156678488?groupId=179505) | pentest | 27 | Control bytes in remote marker text | `Shown` | `4c88d7b` |
| [1156678557](https://app.aikido.dev/issues/single/1156678557?groupId=179505) | pentest | 80 | `branch-report` runs fetched code | `SandboxRunner` | #43 |
| [1156678481](https://app.aikido.dev/issues/single/1156678481?groupId=179505) | pentest | 52 | Site published after a marker-only check | Site seal, checked by `status`, the push plan and the staged copy | #39 |
| [1155692379](https://app.aikido.dev/issues/single/1155692379?groupId=179505) | dependency | 35 | AIKIDO-2025-10808, `heapless` 0.8 | Gone from the tree with `gix` 0.91 | — |

### Documented

| Aikido ID | Type | Sev | Finding | What was done | PR |
|---|---|---|---|---|---|
| [1156678500](https://app.aikido.dev/issues/single/1156678500?groupId=179505) | pentest | 62 | Shared `--work` redirects cleanup | `--help` says an explicit `--work` is the caller's to secure | #32 |

### Dismissed in Aikido

The first eight were ignored on 28 November 2026, the next two on
6 December 2026 (EPIC-29 item 3e), the last on 23 December 2026 (EPIC-30
item 6c). The reason below is the one recorded on
the issue.

| Aikido ID | Type | Finding | Reason |
|---|---|---|---|
| [1155714040](https://app.aikido.dev/issues/single/1155714040?groupId=179505) | SAST | Path traversal, `forge.rs:1243` | `ForgeCli::copy_tree` walks bower's own rendered site, not user input. Each entry is one `read_dir` name, and it refuses links via `DirEntry::file_type`. |
| [1155713922](https://app.aikido.dev/issues/single/1155713922?groupId=179505) | SAST | Unescaped `{{{ content }}}`, `index.hbs` | mdBook's own theme. The value is the chapter HTML mdBook renders, which is HTML by design, on a static site. |
| [1155713962](https://app.aikido.dev/issues/single/1155713962?groupId=179505) | SAST | Unescaped `{{{live_reload_endpoint}}}`, `index.hbs` | A constant mdBook sets only under `mdbook serve`. |
| [1155714001](https://app.aikido.dev/issues/single/1155714001?groupId=179505) | SAST | Unescaped `{{{fragment_map}}}`, `index.hbs` | A JSON redirect map mdBook generates from `book.toml` at build time. |
| [1155713778](https://app.aikido.dev/issues/single/1155713778?groupId=179505) | SAST | SSRF, `pk_figures.js` | wasm-bindgen glue fetching its own `.wasm` in the reader's browser. There is no server to forge requests from. |
| [1155713876](https://app.aikido.dev/issues/single/1155713876?groupId=179505) | SAST | SSRF, `bowery_wasm.js` | The same: wasm-bindgen glue on a static site. |
| [1155713818](https://app.aikido.dev/issues/single/1155713818?groupId=179505) | SAST | SSRF, `figures.js` | Runs in the reader's browser and fetches the book's own SVG figures. No server-side request. |
| [1155713734](https://app.aikido.dev/issues/single/1155713734?groupId=179505) | SAST | File inclusion, `check-m7.mjs` | A dev/CI check script that reads SVGs by names hard-coded in the script. It is never deployed. |
| [1155714190](https://app.aikido.dev/issues/single/1155714190?groupId=179505) | SAST | `Command` from a string, `publish.rs:1150` | False positive. `Publish::tool_present` runs `<tool> --version`, and its only caller, `Publish::need`, passes the constants `pandoc`, `mdbook` and `typst`. |
| [1242969051](https://app.aikido.dev/issues/single/1242969051?groupId=179505) | SAST | `Command` from a string, `bower-follow/src/run.rs:47` | By design. `bower-follow` runs the commands of a repo the reader cloned, on their own machine: the same trust as typing `cargo test` in it. `bower verify`, which runs other people's books, clears the environment with `ChildEnv`. |
| [1156678505](https://app.aikido.dev/issues/single/1156678505?groupId=179505) | pentest | `check-branches` runs fetched code | Runs this repo's own branches; opt-in via `CHECK_BRANCHES_RUN=1`; out of scope for EPIC-30. |

### Open

None from the 28 November scan. The last one, 1156678481, was resolved by
hand; recorded 24 December 2026.

### Filed since the scan

Found by later scans of `main`; not part of the 52.

| Aikido ID | Type | Sev | Finding | State |
|---|---|---|---|---|
| [1271006222](https://app.aikido.dev/issues/single/1271006222?groupId=179505) | SAST | 90 | Path traversal, `push.rs:715` (`PushPlan::collect_assets`) | Fixed at `3dd9195`. The flagged `read_dir` itself is safe (`dir` comes from `BookPath`, and the walk refuses links), but the files it listed were uploaded by path after the git push, so a file or directory swapped for a link in between was uploaded through it. `ReleasePush::stage` now copies each asset into a private `Scratch` just before the upload, re-read through `BookPath`. The SAST rule will likely still flag the line; if it does, ignore it citing `3dd9195`. |
| [1321753677](https://app.aikido.dev/issues/single/1321753677?groupId=179505), [1321753683](https://app.aikido.dev/issues/single/1321753683?groupId=179505) | dependency | 25 | AIKIDO-2026-202739, `pin-project-lite` 0.2.17 | Fixed at `3dd9195`: 0.2.19 in both lock files. Dev-only, through `rstest` → `futures-util`. Should close on a rescan. |
| [1534616694](https://app.aikido.dev/issues/single/1534616694?groupId=179505) | dependency | 73 | GHSA-q54r-jf2p-rfr2, `gix` 0.87.1 | Fixed by the `gix` 0.91 upgrade, 23 December 2026: `gix` 0.91.0. Should close on a rescan. |
| [1357453687](https://app.aikido.dev/issues/single/1357453687?groupId=179505) | dependency | 70 | GHSA-6p9q-f2xg-6pr5, `gix-fs` 0.22.1 | Fixed by the `gix` 0.91 upgrade, 23 December 2026: `gix-fs` 1.0.0. Should close on a rescan. |
| [1357453706](https://app.aikido.dev/issues/single/1357453706?groupId=179505) | dependency | 65 | GHSA-xw69-xv93-5fjv, `gix-fs` 0.22.1 | Fixed by the `gix` 0.91 upgrade, 23 December 2026: `gix-fs` 1.0.0. Should close on a rescan. |
| [1357453666](https://app.aikido.dev/issues/single/1357453666?groupId=179505) | dependency | 55 | GHSA-989c-xj77-266r, `gix-commitgraph` 0.39.0 | Fixed by the `gix` 0.91 upgrade, 23 December 2026: `gix-commitgraph` 0.43.0. Should close on a rescan. |
| [1357453731](https://app.aikido.dev/issues/single/1357453731?groupId=179505) | dependency | 25 | GHSA-pmpw-wwcm-r8rc, `gix-mailmap` 0.34.1 | Fixed by the `gix` 0.91 upgrade, 23 December 2026: `gix-mailmap` 0.36.2. Should close on a rescan. |
| [1502368002](https://app.aikido.dev/issues/single/1502368002?groupId=179505) | SAST | 70 | Command injection, `runner.rs:84` (`HostRunner::run`) | Ignored 24 December 2026, by design: running the book's own command is the job. No shell, and a cleaned environment; `--runner sandbox` contains it. |
| [1534618926](https://app.aikido.dev/issues/single/1534618926?groupId=179505) | IaC | 65 | `sandbox/Dockerfile` sets no user | Ignored 24 December 2026: bower starts the image as the calling user (`--userns keep-id` or `--user`), with all capabilities dropped (`SandboxRunner::run_args`). |
| [1534623095](https://app.aikido.dev/issues/single/1534623095?groupId=179505) | SAST | 60 | Path traversal, `bower-testkit/src/hostile.rs:74` | Ignored 24 December 2026: the test fixture plants links on purpose. |
| [1357453634](https://app.aikido.dev/issues/single/1357453634?groupId=179505), [1357453754](https://app.aikido.dev/issues/single/1357453754?groupId=179505), [1357453775](https://app.aikido.dev/issues/single/1357453775?groupId=179505) | dependency | 20 | GHSA-j7wg-xg3h-2pr6, `bumpalo` 3.20.3 | Fixed 24 December 2026: 3.20.4 in all three lock files. Should close on a rescan. |
| [1357453610](https://app.aikido.dev/issues/single/1357453610?groupId=179505) | dependency | 20 | CVE-2026-68510, `bit-vec` 0.8.0 | Blocked upstream: only through `proptest`, for tests. |
| [1427596520](https://app.aikido.dev/issues/single/1427596520?groupId=179505) | dependency | 20 | GHSA-95wf-3g22-8397, `smallvec` 1.15.2 | Blocked upstream: through `gix`, so it ships in `bower`. The only fix Aikido lists is 2.0.0-rc.2. |

### Blocked upstream

These dependency advisories are for transitive dependencies. bower cannot
bump them itself.

| Aikido ID | Advisory | Comes in through |
|---|---|---|
| [1155693397](https://app.aikido.dev/issues/single/1155693397?groupId=179505) | AIKIDO-2026-875754, `rand` 0.9 | `proptest`, for tests (`pkcore` and `bowery` left it in PR #44) |
| [1155693448](https://app.aikido.dev/issues/single/1155693448?groupId=179505) | AIKIDO-2026-875754, `rand` 0.9 | the `m6-wasm-js` spike's own lock file, through its `pkcore` 0.15.2; never shipped |

---

## Fixes by PR

### PR #31: CI, book-controlled paths, symbolic links

#### CI supply chain (`49504f9`)

**Downloads run without an integrity check:**
1155699671, 1155699711, 1155699736.

- **Defect:** `slow.yml` downloaded typst, pandoc and the Libertinus fonts
  with `curl` and used them unchecked. A compromised release or mirror would
  run inside CI.
- **Fix:**
  - **typst:** CI resolves the latest tag with `gh release view`, then
    checks the archive against the sha256 GitHub publishes for that release
    asset. It fails if there is no digest.
  - **pandoc 3.11 and Libertinus 7.051:** pinned to a known sha256. The
    Libertinus release predates GitHub's asset digests.
  - The changed steps run under `set -euo pipefail`.

**`actions/checkout` persists credentials:**
1155699612, 1155699634, 1212291028.

- **Defect:** by default, `actions/checkout` writes the job token into
  `.git/config`. Any later step could read it, including a book command or a
  build script.
- **Fix:** `persist-credentials: false` on all 7 checkouts in `ci.yml`,
  `figures.yml` and `slow.yml`.

#### Book-controlled paths and prose (`630d24e`)

**A book can install git hooks in the generated repository** (1156678556)

- **Defect:** `file=".git/hooks/pre-commit"` passed
  `Materialize::check_path`. So `bower build` or `bower verify` would write
  an executable hook that runs on the output repository's next git command.
- **Fix:** `check_path` refuses any `.git` path component, in any case.

**A repo name can delete outside the output directory** (1156678516)

- **Defect:** `[repos.<name>]` became a directory under `-o` without a
  check. A name such as `..`, or one containing `/`, reached the
  clean-and-rebuild step.
- **Fix:** `BookConfig::checked` accepts only plain names
  (`[A-Za-z0-9][A-Za-z0-9._-]*`); any other name is `ConfigError::RepoName`
  at load. `Cli::repo_dir` is the one place that builds the path.

**`reveal="never"` leaks prose** (1156678493)

- **Defect:** only the first block of a never-revealed answer was hidden.
  Later blocks reached the rendered book.
- **Fix:** `PlannedStep::block_locs` records every block, and `render.rs`
  hides all of them.

#### Symbolic links in a book (`444c507`, EPIC-29 Phase 1)

**Rule:** a book may not contain a symbolic link, wherever it points
(EPIC-29 decision Q1). Three pieces enforce it, the first two in
`bower/src/materialize.rs`:

- **`BookPath::resolve`** checks the path lexically, then runs
  `symlink_metadata` on every component and refuses any link.
  `BookPath::read` compares the file's device and inode with what `resolve`
  saw, so a file swapped for a link in between is refused.
- **`BookTree::files`** walks with `DirEntry::file_type`, which never
  follows a link, and refuses any link it finds. A link cycle can no longer
  loop forever.
- **`BookLoader::refuse_links`** walks `src/` and `theme/` on every load,
  the mdBook preprocessor's included. This is what stops mdBook copying a
  linked file into the HTML site.

| Finding | Defect | Fix |
|---|---|---|
| 1156678526 | `bower push` release assets: `assets` was joined to the book root unchecked, and `is_file()` follows links. A `.pdf` or `.epub` link uploaded any readable file. | `PushPlan::assets_dir` resolves through `BookPath`; `collect_assets` refuses a link with a release-asset name. Either one blocks the plan. |
| 1156678533 | `publish` copied linked assets out of the book. | `collect_assets_into` does not recurse through links. It lists them so that `AssetSource::read` and `copy_assets` refuse them. `copy_assets` reads and writes instead of using `fs::copy`, which follows links. |
| 1156678544 | The repo `template` directory was read without confinement. | `Materialize::template` replaces three copies (replay, verify, repl) and uses `BookTree` and `BookPath`. |
| 1156678541 | Site walkers followed links into files outside the site. | `refuse_links` checks before mdBook runs; the publish walk uses `BookTree`. |
| 1156678486 | `verify --record` wrote through a symlinked chapter parent. | `ChapterWriter::write` resolves each path through `BookPath` before staging. |
| 1156678512 | Linked cover artwork was read and embedded. | `load_cover` reads through `BookPath`. |
| 1156678525 | A `SUMMARY.md` chapter link was followed out of the book. | Chapters are read through `BookPath`. |
| 1156678536 | `BookFile::read` canonicalized and then read, so a swap in between bypassed the check. | It delegates to `BookPath`, whose device and inode check catches the swap. |
| 1156678506 | A link cycle in a fetched branch hung `branch-report`. | `read_dir_recursive` uses `BookTree`, which returns an error instead. |
| 1156678515 | A linked `template.typ` bypassed confinement. | `run_publish` reads it through `BookPath` before any target runs. |
| 1156678507 | Missing-chapter suggestions walked directory links. | The suggestions walk `src/` with `BookTree`. |

**Breaking:**

- A book with any symbolic link under `src/` or `theme/` no longer loads.
- `bower status` and `branch-report` refuse links in the trees they read.

**Tests:** 23 new tests, each asserting a refusal. Three of them are CLI
tests in `bower/tests/traversal.rs`.

### PR #32: private scratch (`6686215`, EPIC-29 Phase 2)

**The pattern:** bower wrote to fixed, guessable paths in the shared temp
directory. Another local user could create that path first, as their own
directory or as a link, and use it to:

- read the trees under test;
- tamper with what bower built or published;
- redirect bower's writes and deletes.

**The new module, `bower/src/scratch.rs`:**

- **`Scratch`** is a per-run directory with a random name and mode `0700`.
  It is removed on drop unless it is kept.
- **`UserCache::dir`** returns a per-user cache directory:
  `$XDG_CACHE_HOME/bower`, `~/Library/Caches/bower` on macOS, or
  `~/.cache/bower`.
  - It creates each directory with mode `0700`.
  - It refuses a directory that is a link, belongs to another user, or is
    writable by group or others.
  - If the cache is unusable, `verify` builds cold in the scratch.
- **Shared use:** `ForgeCli::stage_site`, the HTML REPL build and
  `examples/decon_repl.rs` use `Scratch` too.

| Finding | Defect | Fix |
|---|---|---|
| 1156678504 | `bower verify` without `--work` used `$TMPDIR/bower-verify/<book>`, so another user could read or plant files in the trees under test. | A fresh `Scratch` for each run. It is removed on success; on failure it is kept and its path printed. `Verifier::default_work_dir` is gone. |
| 1156678546 | A link planted at the default scratch path redirected writes and cleanup. | The name is random and the directory is created exclusively. The cargo cache moved to `UserCache`, which refuses a link. |
| 1156678491 | Scratch and cargo target directories were created with the default umask, so other users could read them. | `Scratch` and `UserCache` directories are created with mode `0700`. The new `Verifier::cache_dir` keeps the trees and the build cache apart. |
| 1156678549 | `bin/check-branches` used `$TMPDIR/bower-check-branches`. | `mktemp -d` for each run. It is removed when every branch passes and kept with its logs on failure. `CHECK_BRANCHES_DIR` still names your own directory. |
| 1156678490 | The cover was written with `fs::write` to the fixed names `.cover.svg` and `cover.svg`, so a planted link was written through. | It is written to a `NamedTempFile` and renamed over the target, which replaces a link instead of following it. |
| 1156678497 | The `verify --record` staging file was readable until the chapter's mode was applied, and an existing file at that name was followed. | It is opened with `create_new(true)` and mode `0600`. bower refuses anything already at that name and leaves it alone. |
| 1156678500 | A `--work` directory that others can write to lets them redirect bower's cleanup. | Documentation only, by design: `--help` says an explicit `--work` is the caller's to secure. The default case is covered by `Scratch`. |

**Breaking (library API):**

- `Verifier` has a new `cache_dir` field.
- `Verifier::default_work_dir` is removed.
- A defaulted `bower verify` no longer reuses the previous run's trees.
  Cargo output stays warm in the cache.

**Tests:** 9 new tests.

- 6 in `scratch.rs`.
- 1 in `publish.rs`:
  `cover_write__replaces_a_planted_symlink_instead_of_writing_through_it`.
- 2 in `record.rs`: `record__staging_file_is_never_world_readable` and
  `record__refuses_a_link_at_the_staging_name_and_leaves_it`.

The three regression tests outside `scratch.rs` were each seen failing on
the old code.

### PR #34: child processes (`04cbc81`, EPIC-29 Phase 3)

**The pattern:** a command a book or a fetched branch controls ran with
everything the operator's shell had, and bower trusted what it found in the
output repo and in a fetched remote.

**The new module, `bower/src/child_env.rs`:** `ChildEnv::apply` clears a
book command's environment and puts back only the allowlist (decision Q3):
`PATH`, `HOME`, `USER`, `LANG`, `LC_*`, `TERM`, `TMPDIR`, `RUSTUP_HOME`,
`CARGO_HOME`. A book that needs more names the variables, never their
values, in the new `[repos.X] env` key.

| Finding | Defect | Fix |
|---|---|---|
| 1156678547 | A book's `check` and `verify` inherited the operator's whole environment, tokens included. | `ChildEnv`, plus `[repos.X] env` for the names a book needs. A name holding `=` or a NUL, or an empty one, is a load error. |
| 1155714228 | SAST: `Command` built from a book's string (`verify.rs:515`). | The same `ChildEnv`. The command is still the book's by design; what it can see is now bounded. A SAST rescan may still flag the line, since `Command::new` stays. |
| 1156678535 | `git push` in the output repo ran that repo's hooks and config. | `ForgeCli::git_in` rewrites every `push` with `-c core.hooksPath=/dev/null` and `--no-verify`, so all four push sites are covered. |
| 1156678545 | A child that left a daemon holding the output pipe blocked `verify` past its timeout. | The reader thread's join is bounded: after a kill, bower reads for `OUTPUT_GRACE` (2 s) more and marks cut-off output with a `bower:` line. |
| 1156678555 | `branch-report` had no limit on refs, tree size or run time. | `Limits::DEFAULT`: 200 refs per remote, 50,000 files and 512 MiB per tree, and one 4-hour deadline for the whole run. Size is read with `git ls-tree -r -l` before `git archive` runs. `git fetch` itself is still unbounded. |

**Follow-up, 6 December 2026, not yet committed:** checked against
Aikido's remediation text, two fixes were partial.

- **1156678535:** hooks off was not enough. A planted `core.sshCommand` in
  the output repository's `.git/config` still ran on push, and
  `url.*.insteadOf` redirected the push to another repository. `git_in` now
  refuses a repository whose config sets any key `git init` does not write
  (`ForgeCli::foreign_config`).
- **1156678555:** captured output was unbounded. `bower verify` now keeps
  16 MiB of a command's output and drops the rest. `git fetch` is still
  unbounded.

Resolve these two in Aikido only once the follow-up is on `main`.

**Dismissed (item 3e):** 1155714190 and 1242969051, in Aikido on
6 December 2026; see [§ Dismissed in Aikido](#dismissed-in-aikido).

**Breaking:** a book command that relied on an inherited variable outside
the allowlist must name it in `[repos.X] env`.

**Tests:** 1144 pass, up from 1127. The 3a, 3b and 3c tests were each seen
failing on an assertion first: the variable leaked, the hook ran, and the
run hung for 20 s.

### `4c88d7b`: terminal-safe display (EPIC-29 Phase 4, no PR)

**The pattern:** text a book or a remote controls was printed to the
operator's terminal as it was, so control bytes in it could move the
cursor, rewrite earlier lines or send OSC sequences.

**The new module, `bower/src/display.rs`:** `Shown` prints every
`char::is_control` character as a visible escape (`\n`, `\r`, `\t`, `\xNN`,
and `\u{NN}` for the C1 controls U+0080–U+009F) and leaves all other text
alone.

| Finding | Defect | Fix |
|---|---|---|
| 1156678498 | `bower status` printed file names, tags, branches and lock lines raw. | `Shown` in `StatusReport::diff` and `list`, the site digests included. |
| 1156678519 | A book's PR titles reached the terminal raw. | `Shown` in the push plan: PR titles, branch names, and the "PR not opened" reason. |
| 1156678484 | `SUMMARY.md` link text reached the terminal raw through `LoadError`. | `Shown` on every `LoadError` field: links, suggestions, part titles, refused paths and their reasons. |
| 1156678488 | A remote marker's book name was printed raw in the refusal. | Escaped where the message is built, `PushPlan::marker_verdict`. |

**Not covered:** Unicode bidirectional overrides and line separators, a
literal backslash, and paths printed with `.display()` elsewhere. See
`docs/TECHNICAL_DEBT.md` § From EPIC-29.

**Tests:** 1157 pass, up from 1148. The four finding tests were seen
failing with `Shown` printing its text raw.

### PR #43: the sandbox runner (`9a20459`, EPIC-30)

| Finding | Defect | Fix |
|---|---|---|
| 1156678557 | `branch-report` ran a fetched ref's `check` and `verify` on the operator's machine, with their files and network. | Each ref runs in a rootless container with no network, no host files and process limits (`SandboxRunner`). `--run-fetched-code` is the opt-in to the host. |

**Tests:** `bower/tests/sandbox.rs` runs four hostile refs in the sandbox,
on Linux in the `slow` workflow.
