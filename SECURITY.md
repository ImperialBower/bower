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
| Running a book's commands | `Runner` (`HostRunner`, `SandboxRunner`) | One seam for every book command. Each is killed with all it started at its timeout, with its output capped. What else it can do depends on the runner: see [Running book code](#running-book-code). |
| Text a book or remote controls | `Shown` | Shown on the terminal with C0, DEL and C1 control characters as visible escapes (`\x1b`), so a title cannot move the cursor, recolour the terminal or retitle the window. |
| Pushing | `ForgeCli` | `git push` runs with `core.hooksPath=/dev/null` and `--no-verify`, so a hook planted in the output repository does not run. |
| The published site | `SiteSeal` | A SHA-256 of every file in a rendered site, recorded at render in the per-user cache. `bower status` and the push plan refuse a site that changed since, and the staged copy is checked again just before the push. |

## Running book code

A book's `check` and `verify` are programs its author chose, and `cargo
check` alone runs every `build.rs` and proc macro in the tree. Which runner
runs them decides what they can reach:

| | `host` | `sandbox` |
|---|---|---|
| Runs as | you, on this machine | a container, started by podman or docker |
| Files | everything you can read or write | writes only its tree, its cargo target and a temporary `/tmp` and home; reads the image and the toolchain and crate caches |
| Network | yours | none |
| Variables | `ChildEnv`'s allowlist, and those the book's `env` names | the same, less the paths the image sets for itself |
| Limits | the timeout | the timeout, 4 GB of memory, one CPU, 512 processes |
| Default for | `bower verify` | `bower branch-report` |

**CI should verify pull requests with `bower verify --runner sandbox`**, or
`BOWER_RUNNER=sandbox`. So should anyone verifying a book they do not trust.
It needs podman or docker, and the image from `make sandbox-image`. Without
them bower refuses; it never falls back to the host. `bower.toml` cannot
choose the runner or the image.

What the sandbox does not cover:

- **The fetch.** Toolchains and crates are downloaded first, in a second
  container that has the network. It runs only `rustup` and `cargo fetch`,
  on a copy of the tree's manifests with no code and no cargo config.
- **Variables the book asks for.** Those named by `[repos.X] env` enter the
  container. With no network a command cannot send them out, but it can print
  them, and a CI log may be public. Give such a job no secrets.
- **`repl_build`**, which `bower publish` and the mdBook preprocessor run at
  render time. It always runs on the host.
- **The kernel.** A container shares it, so a kernel or container-engine
  flaw is a way out. podman runs without root; docker's daemon runs as root
  unless you set it up rootless, and bower says so when it uses docker.

## What bower does not promise

- **A book's own commands run on the host by default.** `bower verify` runs the
  book's `check` and `verify` commands, which is what a book is for.
  `ChildEnv` takes the operator's secrets out of their environment, but
  the commands can still read and write anything the operator can.
  Verify books you do not trust with `--runner sandbox`, and render them in
  a container or a throwaway machine.
- **Fetched code runs on the host only when asked.** `bower branch-report`
  runs fetched refs in the sandbox unless given `--run-fetched-code`, and
  `bin/check-branches --remote` refuses without `CHECK_BRANCHES_RUN=1`. With
  either, the fetched code runs on the host, as above.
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
- **One hostile ref per trick** (`bower_testkit::hostile::HostileRef`): a
  probe for host files, variables and the network, a fork bomb, a toolchain
  the ref supplies, and a credential provider. `bower/tests/sandbox.rs` runs
  each in the sandbox, on Linux, in the `slow` workflow.
- **A regression test per finding**, each written to fail before its fix.
  `bower/tests/traversal.rs` holds the first, from
  [`docs/DEFECT_Path_Traversal.md`](docs/DEFECT_Path_Traversal.md).
- **Every Aikido finding** filed against `main` on 28 November 2026, and
  what was done about it, is in
  [`docs/SECURITY_Aikido_Findings.md`](docs/SECURITY_Aikido_Findings.md).
