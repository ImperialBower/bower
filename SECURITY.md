# Security

## Reporting a vulnerability

Please do not open a public issue. Report it privately through the
repository's **Security** tab, under **Report a vulnerability**. Say what a
hostile book, branch or user can do, and how to reproduce it. A book that
shows it is the best report.

## Threat model

**A book is untrusted input.** People clone a book in order to contribute
to it, and CI runs `bower verify` on pull requests. bower's whole purpose is
processing books it did not write. So every path, title, repo name and
file in a book is treated as written by someone hostile.

Three parties can be hostile:

- **A book**, or a pull request against one: its `bower.toml`, its
  `SUMMARY.md`, its chapters, and every file under it.
- **A fetched ref.** `bower branch-report` and `bin/check-branches` read
  branches from a remote, which anyone who can push there controls.
- **Another local user** on a shared machine, who can read or write
  predictable paths in a shared temp directory.

The operator is trusted: the person who runs bower, their shell, their
`HOME`, the directories they pass as `--book`, `-o` and `--work`, and the
remotes they configure.

## The boundaries

Each guard is one type, and every route through bower that crosses its
boundary goes through it. They were built in EPIC-29
([`docs/EPIC-29_Untrusted_Books.md`](docs/EPIC-29_Untrusted_Books.md)).

| Boundary | Guard | What it guarantees |
|---|---|---|
| A path a book names | `Materialize::check_path` | No empty, absolute, drive-prefixed or backslashed path, no `..`, and nothing under `.git`. Checked before any tree is written. |
| Reading a file a book names | `BookPath` | Every part of the path below the book's root is looked at without following links; a symlink anywhere is refused, wherever it points. A file swapped between the check and the read is caught by its device and inode (Unix). |
| Walking a book's directories | `BookTree` | Never follows a symlink. A link is an error that names it, so a link out cannot be copied in and a link cycle cannot recurse. |
| A repo's output directory | `BookConfig::is_plain_repo_name` | A `[repos.<name>]` key is one plain path component, so `out.join(name)` stays under `out`. |
| Temporary files | `Scratch`, `UserCache` | Scratch directories have random names, mode `0700`, and are created in one step that fails if the path exists. The per-user cache is created `0700` and refused if any part is a link, another user's, or open to group or others. |
| The environment of a book's commands | `ChildEnv` | `check`, `verify`, run-output and REPL commands start from an empty environment, plus `ChildEnv::KEEP` (`PATH`, `HOME`, `USER`, `LANG`, `LC_*`, `TERM`, `TMPDIR`, `RUSTUP_HOME`, `CARGO_HOME`) and the names the book's `[repos.X] env` lists. The operator's tokens are not passed on. |
| Running a book's commands | `Runner` (`HostRunner`) | One seam for every book command. Each runs in its own process group, killed with all it started at its timeout, with its output capped. |
| Text a book or remote controls | `Shown` | Shown on the terminal with C0, DEL and C1 control characters as visible escapes (`\x1b`), so a title cannot move the cursor, recolour the terminal or retitle the window. |
| Pushing | `ForgeCli` | `git push` runs with `core.hooksPath=/dev/null` and `--no-verify`, so a hook planted in the output repository does not run. |
| The published site | `SiteSeal` | A SHA-256 of every file in a rendered site, recorded at render in the per-user cache. `bower status` and the push plan refuse a site that changed since, and the staged copy is checked again just before the push. |

## What bower does not promise

- **A book's own commands run on the host.** `bower verify` runs the
  book's `check` and `verify` commands, which is what a book is for.
  `ChildEnv` takes the operator's secrets out of their environment, but
  the commands can still read and write anything the operator can.
  Verify books you do not trust in a container or a throwaway machine.
  EPIC-30 ([`docs/EPIC-30_Sandbox_Runner.md`](docs/EPIC-30_Sandbox_Runner.md))
  plans a sandboxed `Runner`.
- **Fetched code runs only when asked.** `bower branch-report` runs
  nothing fetched without `--run-fetched-code`, and `bin/check-branches
  --remote` refuses without `CHECK_BRANCHES_RUN=1`. With either, the
  fetched code runs on the host, as above.
- **An explicit `--work` is the caller's to secure.** A directory others
  can write lets them plant a link that bower's cleanup follows. The
  default, a `Scratch`, is safe.
- **A site must be rendered and pushed by the same user on the same
  machine.** A site with no seal is refused until it is rendered again.
- **Windows.** The link, inode and ownership checks are the Unix ones. On
  Windows a link is still refused, but a file swapped mid-read is not
  caught and the cache directory is not checked for ownership.

Known limits that are not decided ones are in
[`docs/TECHNICAL_DEBT.md`](docs/TECHNICAL_DEBT.md).

## How it is proven

- **One hostile book per trick** (`bower_testkit::hostile`): a link out of
  the book, a link cycle, a `.git` path, control bytes in a `SUMMARY`
  title, and a repo named `..`. `bower/tests/hostile_book.rs` runs `build`,
  `verify`, `status` and `publish` against each. Each command refuses the
  book or has nothing to refuse, prints no raw control byte, and changes
  nothing outside its own output directory.
- **A regression test per finding**, each written to fail before its fix.
  `bower/tests/traversal.rs` holds the first, from
  [`docs/DEFECT_Path_Traversal.md`](docs/DEFECT_Path_Traversal.md).
- **Every Aikido finding** filed against `main` on 28 November 2026, and
  what was done about it, is in
  [`docs/SECURITY_Aikido_Findings.md`](docs/SECURITY_Aikido_Findings.md).
