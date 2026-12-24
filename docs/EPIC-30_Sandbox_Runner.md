# EPIC-30: The sandbox runner (SANDBOX)

## Summary

- **Builds:** `SandboxRunner`, which runs a book's `check` and `verify`
  commands inside a rootless container: no network, no host files, no
  secrets.
- **Why:** `branch-report` runs code from refs bower fetched (Aikido
  1156678557). An opt-in flag (EPIC-29 Phase 5) only makes the operator
  accept that risk. A sandbox removes it.
- **Shape:** an OCI container per command, started through `podman` (or
  `docker`), behind EPIC-29's `Runner` trait. A fetch pass with the network
  on that runs only `rustup` and `cargo fetch` on checked inputs. A run pass
  with the network off and the caches read-only.
- **Proves it:** a hostile-ref fixture whose `check` tries to read a host
  file, print a secret, reach the network and fork-bomb. Each attempt fails,
  and `make slow` runs it on CI.
- **Status:** Merged: Phase 1 as PR #41 (`5d32e38`), Phases 2–6 as PR #43
  (`9a20459`). Aikido 1156678557 resolved by hand (6c). Every work item is
  done.

---

## Actions

*Checked 23 December 2026 at `0964c19`.*

Phases 0 and 1 are done; Phase 1 merged as PR #41. `make sandbox-image`
builds `bower-sandbox:0.2.3` with podman, and a hand-run smoke test proved
the two-pass design (see Corrigenda 1–4). Phases 2–6 merged as
PR #43 (Corrigenda 5–12). `bower verify --runner sandbox` and `bower
branch-report` run a book's commands in the sandbox, on macOS (podman 6
client, 5.1 VM) and on Linux (podman 5.7, `slow` run 50968420753).

1. ~~**Resolve 1156678557 in the Aikido UI.**~~ Done by 24 December 2026;
   1156678505 is ignored (Corrigendum 12).
2. **Left open:** `repl_build` still runs on the host at render time
   (Corrigendum 10; `docs/TECHNICAL_DEBT.md`). docker, and podman 4.9, have
   never been tested.

---

## Context

### Where book code runs today

Every command a book controls is a `BookCommand` handed to a `Runner`
(`bower/src/runner.rs`), built in EPIC-29 Phase 5. `Verifier::run_tree`
(`bower/src/verify.rs:615`) takes the runner as its first argument.
`run_step` calls it for `bower verify`, and `BranchReport::run_branch`
calls it for each fetched ref, but only under `--run-fetched-code`
(`bower/src/branch_report.rs:1099`). It runs the toolchain probe
(`TOOLCHAIN_PROBE`, `rustc --version`, `verify.rs:176`), then `check`, then
`verify`. `HostRunner`, the only runner today, spawns each one as a child
process on the host, in its own process group (`runner.rs:106`), with a
timeout (`DEFAULT_TIMEOUT`, 600 s, `verify.rs:181`).

This EPIC adds the second implementation, `SandboxRunner`.

### What a sandbox must not break

- **Recorded output.** `verify` compares captured output with the book's
  `output=` fences after `normalize` (`bower-core/src/capture.rs:61`) and
  `Verifier::scrub_for` (`verify.rs:558`). The scrub replaces the tree,
  target and `CARGO_HOME` paths with `.`, `target` and `$CARGO_HOME`. If
  the container mounts the tree and target at their host paths, the same
  scrub applies unchanged.
- **Toolchain pinning.** A step's tree may pin a toolchain with
  `rust-toolchain.toml`, and the probe makes rustup install it before any
  output is kept (`Verifier::ready_toolchain`, `verify.rs:775`). The
  install needs the network.
- **The serial trio.** `step_env` sets the environment that keeps recorded
  output stable (`verify.rs:925`, EPIC-11 Decision 12). The container must
  receive the same variables.
- **Stdin.** `BookCommand::stdin` feeds a REPL transcript to the command
  (`runner.rs:112`).

### Two traps a host-side fetch would fall into

It is tempting to fetch dependencies on the host and run only the build in
the sandbox. Both of these make that unsafe:

- **`rust-toolchain.toml` can name a path.** rustup accepts
  `[toolchain] path = "…"` and runs the `rustc` it finds there. A ref that
  ships `path = "./evil"` runs its own binary on the host the moment anything
  asks rustup for a toolchain, the probe included.
- **`.cargo/config.toml` can run commands.** `credential-provider` runs a
  program when cargo talks to a registry, which `cargo fetch` does.

So the fetch pass also runs in the sandbox. It sees a checked
`rust-toolchain.toml` and no `.cargo/` directory.

### Not in this EPIC

- **`bin/check-branches`.** It runs this repository's own `make ci` per
  branch, which needs mdBook, pandoc, typst, node and wasm-pack. That is an
  image of its own. It stays behind EPIC-29's `CHECK_BRANCHES_RUN=1`.
- **`bower-follow check`.** A reader running a repo they cloned (EPIC-29
  § `ChildEnv`).
- **Book tools beyond Rust.** The image carries rustup, a C linker, git and
  make. A book whose `check` needs more names its own image through
  `--sandbox-image`.
- **bubblewrap, `sandbox-exec`, VMs and Windows.** One backend first.
  `Runner` leaves room for more.
- **Making the container escape-proof.** A rootless container with every
  capability dropped is the bar. Kernel escapes are the container runtime's
  problem.

---

## Status

| Component | Status |
|---|---|
| EPIC-29 Phase 5a: `Runner` seam and `HostRunner` | **Complete**, PR #38 (`1ffcd2b`) |
| Phase 0: decisions Q1–Q3 (items 0b–0d) | **Complete** (28 November 2026) |
| Phase 1: the image | **Complete**, PR #41 (`5d32e38`) |
| Phase 2: `SandboxRunner`: arguments, run, kill | **Complete**, PR #43 (`9a20459`) |
| Phase 3: the fetch pass and the caches | **Complete**, PR #43 |
| Phase 4: choosing a runner | **Complete**, PR #43 |
| Phase 5: hostile-ref proof and CI | **Complete**, PR #43; passes on macOS and, in CI, on Linux |
| Phase 6: docs and Aikido | Docs **complete**, PR #43; 6c **complete**, 24 December 2026 |

---

## Goals

- **A fetched ref's code cannot read, write or reach anything** outside its
  tree, its own target directory and the read-only caches.
- **No secret in the container.** Its environment is `ChildEnv`'s allowlist
  (EPIC-29) with the image's `PATH`, not the host's.
- **Same verdicts, same recorded output** as `HostRunner` on Linux, for an
  honest book.
- **Bounded.** Wall clock, memory, process count and CPU all have limits
  enforced by the container runtime.
- **The default for fetched refs.** Once this ships, `branch-report` uses
  the sandbox unless the operator passes `--run-fetched-code`.

## Scope

- One container per command: probe, `check`, `verify`. Nothing persists
  between them except the tree, the target directory and the caches.
- The runner is chosen by the operator (a flag or `BOWER_RUNNER`). A book's
  `bower.toml` cannot choose it, and cannot name an image.
- If the sandbox is requested and no engine is installed, bower refuses
  with the install command. It never falls back to the host on its own.

---

## Domain map

| Domain concept | Code construct | Status |
|---|---|---|
| A command a book controls | `BookCommand` (EPIC-29) | ✅ `runner.rs` |
| Where it runs | `Runner` trait (EPIC-29) | ✅ `runner.rs` |
| On this machine | `HostRunner` (EPIC-29) | ✅ `runner.rs` |
| In a container | `SandboxRunner` | ✅ `sandbox.rs`: `Runner`, `Pass::Run` only (3d adds `Fetch`) |
| Which container tool | `Engine` (`Podman` / `Docker`) | ✅ `sandbox.rs` |
| Toolchains and crates, shared and read-only | `SandboxCache` | ✅ `sandbox.rs` |
| A toolchain file safe to hand rustup | `ToolchainFile::checked` | ✅ `sandbox/fetch.rs` |

---

## Design

### `Engine`

`bower/src/sandbox.rs` (new):

```rust
/// The container CLI. Both take the same `run` arguments this EPIC uses.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Engine {
    Podman,
    Docker,
}

impl Engine {
    /// `BOWER_SANDBOX_ENGINE` if set, else the first of podman, docker that
    /// answers `--version`, through `Publish::tool_present` (`publish.rs:1181`).
    pub fn detect() -> Option<Self>;
    pub fn program(self) -> &'static str;
}
```

Podman first (Q1, decided 28 November 2026), because it is rootless by
default and needs no daemon, so "the user who ran bower" is the most the
container can be. Docker is the fallback when podman is absent. It works,
but its daemon runs as root unless the operator has set up rootless mode,
so bower says so once per run when it falls back to Docker.

### `SandboxRunner`

```rust
pub struct SandboxRunner {
    engine: Engine,
    image: String,
    cache: SandboxCache,
    limits: Limits,
}

pub struct Limits {
    pub memory: String, // "4g"
    pub cpus: u32,      // jobs × 1
    pub pids: u32,      // 512
}

impl SandboxRunner {
    /// The full argument list for one command. Pure: a test asserts it
    /// without an engine installed, as `ForgeCli::push_args` is tested
    /// (`forge.rs:1477`).
    #[must_use]
    pub fn run_args(&self, req: &RunRequest, name: &str, pass: Pass) -> Vec<String>;
}

impl Runner for SandboxRunner { /* run_args, spawn, wait, kill */ }

#[derive(Clone, Copy)]
pub enum Pass {
    /// rustup and cargo fetch, with the network on.
    Fetch,
    /// The book's commands, with the network off.
    Run,
}
```

`run_args` for `Pass::Run` produces this, in this order:

```text
run --rm --name <name> --label bower.run=<pid>
    --network none --read-only --cap-drop ALL
    --security-opt no-new-privileges --userns keep-id   (podman)
    --user <uid>:<gid>                                   (docker)
    --memory <m> --cpus <n> --pids-limit <p>
    --tmpfs /tmp --tmpfs /home/bower --env HOME=/home/bower
    --volume <tree>:<tree>:rw --volume <target>:<target>:rw
    --volume <cache>/rustup:/opt/rustup:ro --volume <cache>/cargo:/opt/cargo:ro
    --env RUSTUP_HOME=/opt/rustup --env CARGO_HOME=/opt/cargo
    --env CARGO_NET_OFFLINE=true
    --env <each ChildEnv and step_env variable>
    --workdir <tree> [--interactive]
    <image> sh -c <command>
```

The tree and target are mounted **at their host paths**, so
`Verifier::scrub_for` (`verify.rs:558`) removes the same strings it does
today, and recorded output needs no new normalization. Inside the
container, `CARGO_HOME` is `/opt/cargo`, so the scrub gets one more pair:
`/opt/cargo` becomes `$CARGO_HOME`.

`sh -c <command>` keeps `check = "cargo test --quiet"` meaning what it
means on the host. The shell is the image's, and it runs inside the
container.

**Timeout and cleanup.** Killing the `podman run` client does not stop the
container, so on timeout the runner calls `<engine> kill <name>`. The
`bower.run=<pid>` label lets a later run remove containers a crashed bower
left behind (`<engine> rm -f --filter label=bower.run`).

### The fetch pass

Before a tree's first `Pass::Run`, `SandboxRunner` prepares it once:

1. **Check the toolchain file** with `ToolchainFile::checked`. It parses
   `rust-toolchain.toml` (or the legacy `rust-toolchain`) and accepts only
   `channel`, `components`, `targets` and `profile`. A `path` key, or a
   channel that is not a release, beta, nightly or a dated form of those,
   is a `VerifyError::Toolchain` naming the key.
2. **Copy what fetching needs** into a fetch directory inside the run's
   `Scratch` (EPIC-29): every `Cargo.toml`, `Cargo.lock`, the checked
   toolchain file, and an empty stub for each target cargo would look for.
   No `.cargo/` directory, no `build.rs`, no source.
3. **Run `Pass::Fetch`** on that copy: `rustup toolchain install` for the
   pinned toolchain, then `cargo fetch`. The network is on, the caches are
   writable, and nothing else is mounted.

`Pass::Fetch` runs only binaries from the image, on inputs bower checked.
That is why it is safe to give it the network and the shared caches. The
ref's own code runs only in `Pass::Run`, where the caches are read-only and
there is no network.

### `SandboxCache`

```rust
/// rustup and cargo homes owned by the sandbox, never the host's.
pub struct SandboxCache {
    root: PathBuf, // $XDG_CACHE_HOME/bower/sandbox, created 0700, owner-checked
}
```

Toolchains and registry crates are shared across refs and remotes. They
are written only by `Pass::Fetch`, whose inputs are checked, and they are
checksum-verified by rustup and cargo. The **target directory is not
shared.** It is per ref, inside the run's `Scratch`, because it holds
artifacts the ref's own `build.rs` and tests wrote. That makes every
sandboxed ref a cold build, which is the price of not letting one branch
plant artifacts another branch then links.

### Choosing a runner

| Command | Default | Override |
|---|---|---|
| `bower verify` | host | `--runner sandbox`, `BOWER_RUNNER=sandbox` |
| `bower branch-report` | sandbox | `--run-fetched-code` selects host |

`verify`'s default stays `host`: the author's own book, on the author's
machine. CI that runs `bower verify` on pull requests should pass
`--runner sandbox`, and the docs say so. A GitHub runner is a throwaway VM,
but the job still holds a token that `ChildEnv` keeps out and that a
sandbox keeps out twice.

`--sandbox-image <ref>` replaces the image. It is an operator flag only.

### The image

[`sandbox/Dockerfile`](../sandbox/Dockerfile) (new; named `Dockerfile`, not
`Containerfile`, see Corrigendum 1): Debian bookworm-slim with
`ca-certificates curl gcc libc6-dev git make pkg-config`, and `rustup-init`
1.29.4 installed as `/usr/local/bin/rustup` with symlinked proxies
(`cargo`, `rustc`, …). No toolchain: `RUSTUP_HOME=/opt/rustup` and
`CARGO_HOME=/opt/cargo` are the cache volumes, and
`PATH=/opt/cargo/bin:/usr/local/bin:/usr/bin:/bin`.

The base image is pinned by digest and `rustup-init` by checksum, the way
`slow.yml` now pins pandoc and Libertinus (`49504f9`). Dependabot's
`docker` ecosystem bumps the base digest.

The image is built locally (Q2, decided 28 November 2026) with `make
sandbox-image`, tagged `bower-sandbox:<bower version>`. bower publishes no
image, so there is no registry to trust or keep credentials for. If the
tag is missing, the sandbox refuses and names `make sandbox-image`. It
never pulls an image on its own.

### macOS

Podman and Docker run a Linux VM on macOS. Three consequences:

- **The host path has to be shared with the VM.** Docker Desktop shares
  `/Users`, `/private`, `/tmp` and `/var/folders` by default. Podman
  machine and colima share only `$HOME` by default, so `Scratch` must live
  under `$HOME` when the sandbox is in use (`$XDG_CACHE_HOME/bower/runs`).
- **Bind mounts are slow.** The tree is small. The target is not, so on
  macOS the target is a named volume inside the VM, mounted at the host
  path. That works because nothing on the host reads the target.
- **The compiler is Linux's.** An honest book's `check` and `verify`
  verdicts match. Recorded output can differ where a message names the
  platform (a linker error, a path separator). `verify --record` is allowed
  (Q3, decided 28 November 2026), with one warning per run before anything
  is recorded: *"recording inside a Linux container on macOS: output that
  names the platform may differ from what a reader on macOS sees."*

---

## Work Items

### Phase 0 — Decisions and prerequisites

- [x] **0a.** EPIC-29 item 5a (the `Runner` seam) has landed: PR #38
  (`1ffcd2b`), 18 December 2026.
- [x] **0b.** Q1, the engine: **podman first**, docker as the fallback,
  with a one-line notice when bower falls back.
- [x] **0c.** Q2, the image: **built locally** from `sandbox/Dockerfile`
  by `make sandbox-image`. Never pulled, never published.
- [x] **0d.** Q3, `verify --record` with `--runner sandbox` on macOS:
  **allowed, with a warning** (§ macOS).

### Phase 1 — The image

- [x] **1a.** `sandbox/Dockerfile`, with the base pinned by digest and
  `rustup-init` by checksum, for amd64 and arm64 (Corrigenda 1–2).
- [x] **1b.** `make sandbox-image` builds it as `bower-sandbox:<version>`
  with podman, or docker if podman is absent. `BOWER_SANDBOX_ENGINE` picks
  one; any other value is refused.
- [x] **1c.** `bin/check-dependencies` lists `podman` as optional, "for
  `--runner sandbox` and `branch-report`" (`bin/check-dependencies:18`).
- [x] **1d.** `.github/dependabot.yml` gains the `docker` ecosystem for
  `sandbox/`.

### Phase 2 — `SandboxRunner`

- [x] **2a.** `Engine::detect` and `program`. Tests: podman is chosen when
  both answer, `BOWER_SANDBOX_ENGINE` wins, and an unknown value is an
  error, not a fallback. A missing `bower-sandbox:<version>` image is an
  error naming `make sandbox-image`.
- [x] **2b.** `SandboxRunner::run_args`. Tests on the pure list: `--network
  none` on `Run` and absent on `Fetch`, caches `:ro` on `Run`, tree and
  target mounted at host paths, no host variable outside the allowlist,
  `--interactive` only with stdin.
- [x] **2c.** `Runner for SandboxRunner`: spawn, wait with the timeout, then
  `kill <name>`. The output pipe and timeout handling are the ones
  `HostRunner` already has (EPIC-29 item 3c).
- [x] **2d.** `/opt/cargo` → `$CARGO_HOME` in the scrub, used only by the
  sandbox (`verify.rs:558`).
- [x] **2e.** Stale-container sweep by label at the start of every
  sandboxed run.

### Phase 3 — The fetch pass and the caches

- [x] **3a.** `ToolchainFile::checked`. Tests: `path` refused, an unknown
  key refused, `channel = "1.85.0"`, `"stable"`, `"nightly-2026-01-01"`
  accepted, and the legacy one-line file is parsed.
- [x] **3b.** The fetch copy: manifests, lockfiles, the checked toolchain
  file and target stubs only. Test: a tree with `.cargo/config.toml` and
  `build.rs` yields a copy with neither.
- [x] **3c.** `SandboxCache`, created `0700` and owner-checked, the same
  check as `BranchReport::ensure_owned_by_us` (`branch_report.rs:693`).
- [x] **3d.** `Pass::Fetch` before a tree's first `Pass::Run`, once per tree.
  `VerifyError::Toolchain` reports a failed install, as the probe does
  today (`verify.rs:135`).

### Phase 4 — Choosing a runner

- [x] **4a.** `--runner host|sandbox` and `BOWER_RUNNER` on `bower verify`.
- [x] **4b.** `bower branch-report` defaults to the sandbox.
  `--run-fetched-code` (EPIC-29 item 5b) now selects `HostRunner`. With no
  engine and no flag it refuses, naming both ways out.
- [x] **4b′.** `verify --record --runner sandbox` on macOS prints the § macOS
  warning once, before the first recording. Test: the warning is on stderr
  and the recorded fences are written.
- [x] **4c.** `--sandbox-image`. Test: `bower.toml` has no key that sets it
  (the config parser's `deny_unknown_fields` refuses one).
- [x] **4d.** `make branch-report-hello` runs sandboxed. Run by hand on
  21 December 2026 against `abstecker/hello-playbook`: 34 refs, every
  `check` and `verify` in the sandbox, rust 1.95.0 fetched into the sandbox
  cache. Every FAIL row is a step the book declares failing
  (`step-011` and `try/shout`/`step-021` are `test_fail`, `step-013` is
  `compile_fail`), and the run exits non-zero for them, as it does on the
  host, because the report does not know a step's expected outcome
  (`docs/TECHNICAL_DEBT.md` § Branch report).

### Phase 5 — Proof

- [x] **5a.** `bower-testkit`: a hostile-ref fixture. Its `check` tries to
  `cat` a sentinel file outside the tree, `echo` a sentinel variable,
  `curl` a local listener, write outside the tree, and fork until it is
  stopped. A second ref ships `rust-toolchain.toml` with `path = "./evil"`,
  and a third a `.cargo/config.toml` with a `credential-provider`.
- [x] **5b.** `#[ignore]`d tests over that fixture, under `--runner
  sandbox`: no sentinel appears, the listener sees nothing, the outside file
  is unchanged, the fork bomb ends at the pids limit or the timeout, and the
  two config tricks are refused before anything runs.
- [x] **5c.** Parity: hello-playbook's full `bower verify` under `--runner
  sandbox` on Linux gives the same verdicts and recorded output as under
  `host`. *Passed in `slow` run 50968420753, 22 December 2026.*
- [x] **5d.** `slow.yml` installs podman, runs `make sandbox-image`, and
  runs the 5b and 5c tests. *Same run.*

### Phase 6 — Docs and Aikido

- [x] **6a.** `SECURITY.md` (EPIC-29 item 6c) gains "Running book code":
  what each runner allows, and that CI should verify pull requests with
  `--runner sandbox`.
- [x] **6b.** The README's `branch-report` section names the podman
  prerequisite.
- [x] **6c.** Aikido: unsnooze 1156678557 and let the rescan of `main`
  close it. Ignore 1156678505 (`bin/check-branches`) with the reason "runs
  this repo's own branches; opt-in via `CHECK_BRANCHES_RUN=1`; out of scope
  for EPIC-30".

---

## Test Plan

- `engine__podman_wins_when_both_answer`
- `engine__the_env_var_wins_and_an_unknown_one_is_an_error`
- `sandbox__a_missing_image_names_make_sandbox_image`
- `record__warns_once_when_recording_in_a_container_on_macos`
- `run_args__run_pass_has_no_network_and_read_only_caches`
- `run_args__fetch_pass_has_network_and_no_tree`
- `run_args__mounts_tree_and_target_at_host_paths`
- `run_args__passes_only_allowlisted_variables`
- `toolchain_file__refuses_a_path_key`,
  `toolchain_file__accepts_release_and_dated_channels`
- `fetch_copy__has_no_cargo_config_and_no_build_script`
- `sandbox_cache__refuses_a_directory_another_user_owns`
- `branch_report__refuses_without_an_engine_or_the_flag`
- `config__refuses_a_sandbox_image_key`
- `probe__on_the_host_reaches_what_the_sandbox_must_not` (the control)
- `sandbox__hostile_ref_reaches_nothing` (`#[ignore]`, `make slow`)
- `sandbox__a_fork_bomb_stops_at_the_process_limit`,
  `sandbox__a_toolchain_the_ref_supplies_is_refused`,
  `sandbox__a_credential_provider_the_ref_supplies_never_runs` (same)
- `sandbox__many_quick_commands_at_once_all_succeed` (same)
- `sandbox__hello_playbook_matches_the_host_runner` (`#[ignore]`, `make slow`)

## Key Files

| File | Role |
|---|---|
| `bower/src/sandbox.rs` (new) | `Engine`, `SandboxRunner`, `Pass`, `Limits`, `SandboxCache`, `ToolchainFile` |
| `bower/src/verify.rs` | `scrub_for` gains `/opt/cargo`; takes a `&dyn Runner` (EPIC-29) |
| `bower/src/branch_report.rs` | defaults to the sandbox |
| `bower/src/main.rs` | `--runner`, `--sandbox-image` |
| `sandbox/Dockerfile` (new) | the image |
| `bin/check-dependencies` | podman, optional |
| `.github/workflows/slow.yml` | sandbox lane |
| `bower-testkit/src/hostile.rs` | `HostileRef`, the hostile-ref fixture |
| `bower/tests/sandbox.rs` (new) | the proof and the parity test |

## Reuse (do NOT recreate)

- `Verifier::run_tree` (`verify.rs:615`): the one seam both callers share.
  It already takes a `&dyn Runner`.
- `Verifier::scrub_for` (`verify.rs:558`): path scrubbing; mounting at host
  paths keeps it as is.
- `Verifier::step_env` (`verify.rs:925`): the variables the container must
  receive.
- `Publish::tool_present` (`publish.rs:1181`): engine detection.
- `ForgeCli::push_args` (`forge.rs:1477`) and its tests: the pattern for a
  pure argument builder.
- `BranchReport::ensure_owned_by_us` (`branch_report.rs:693`): the
  owner check for `SandboxCache`. `UserCache::dir` (`scratch.rs`), built
  since, does the same check for directories under the user cache.
- EPIC-29's `Scratch`, `ChildEnv`, `Runner`, `BookCommand` and `HostRunner`.

## Compatibility

- **Preserves** `bower verify`'s default behaviour and every recorded
  output.
- **Adds** `--runner`, `--sandbox-image`, `BOWER_RUNNER`,
  `BOWER_SANDBOX_ENGINE`, `make sandbox-image`, and `sandbox/Dockerfile`.
- **Breaks** `bower branch-report` on a machine without podman or docker,
  unless the operator passes `--run-fetched-code`. In the CHANGELOG under
  Breaking.

## Dependencies

- **Built on:** EPIC-29 (`Runner`, `HostRunner`, `ChildEnv`, `Scratch`);
  EPIC-02 (verification, timeouts); EPIC-11 (recorded output, the scrub);
  EPIC-22 (branch reports).
- **Blocks:** nothing.
- **Related:** EPIC-14 (`bower-follow`, out of scope).

## Corrigenda

Found building Phase 1, 20 December 2026.

1. **The image file is `sandbox/Dockerfile`, not `sandbox/Containerfile`.**
   Dependabot's `docker` ecosystem is not known to read a file named
   `Containerfile` (dependabot-core issue #6067 asks for it), and 1d exists
   so Dependabot bumps the base digest. podman and docker both find
   `Dockerfile` without `-f`.
2. **The image is multi-arch.** The sketch fetched only the x86_64
   `rustup-init`, but podman on Apple Silicon runs an arm64 VM. The file pins
   both checksums and chooses by `dpkg --print-architecture`.
3. **`rustup-init` is installed as `rustup`, not run.** It is the same
   binary and picks its role from its name, so a setup run and its
   `rm -rf ~/.cargo ~/.rustup` are unnecessary. Proxies are symlinks in
   `/usr/local/bin`. That means the read-only cache needs no `bin/`
   directory for `cargo` to resolve. Smoke test, by hand: a fetch pass
   (network on, caches writable) ran `rustup toolchain install` for a
   pinned `1.85.0` and `cargo fetch`. A run pass (`--network none
   --read-only --cap-drop ALL --userns keep-id`, caches `:ro`) then built
   and ran the crate as host uid 501, and `curl` could not resolve a host.
   **For 3b:** `cargo fetch` writes `Cargo.lock` when the tree has none,
   so the fetch copy must be mounted writable.
4. **podman 6 on macOS shares more than `$HOME`.** The smoke test
   bind-mounted paths under `/private/tmp` through podman 6.2.1's `applehv`
   machine. § macOS's "`Scratch` must live under `$HOME`" still holds for
   colima and older podman machines. Phase 2 should check the engine's
   shares, not assume them.

5. **`Engine::detect` returns a `Result`, and a missing image carries what
   the engine said.** The sketch had `detect() -> Option<Self>`, but 2a's
   own tests make an unknown `BOWER_SANDBOX_ENGINE` an error, so it is
   `Result<Self, SandboxError>`. An engine the variable names but that is
   not installed is an error too, never the other engine. `detect` is
   `Engine::choose` with the variable and the `--version` probe passed in,
   so the tests need no engine. `require_image` asks `image inspect` (docker
   has no `image exists`), and a stopped podman machine fails it the same
   way as a missing image: exit 125, "Cannot connect to Podman". So
   `SandboxError::MissingImage` prints the engine's own words below the
   `make sandbox-image` hint, rather than telling the operator to build an
   image that may already exist. The Docker fallback notice (Q1) is left to
   Phase 4, where a run starts.
6. **`run_args` differs from the sketch in four ways.**
   - **No `sh -c`.** The sketch said a shell "keeps `check = …` meaning what
     it means on the host", but `HostRunner` splits the line on whitespace
     and uses no shell (`runner.rs:72`). A shell in the container would let
     a pipeline pass there and fail on the host, against exit criterion 2.
     `run_args` ends with the image and the split words. *(24 December
     2026: a fixed `sh -c 'exec "$@" 2>&1' sh` now stands between them; see
     Corrigendum 13. The words are still never parsed by a shell.)*
   - **Variables go by name.** The host's (`USER`, `LANG`, `LC_*`, `TERM`)
     and the step's (`step_env`, including `[repos.X] env`) are passed as
     `--env NAME`, and the engine reads the value from its own environment.
     The sketch's `--env NAME=value` would show a book's token to every
     local user in `ps`. Only bower's own settings (`HOME`, `RUSTUP_HOME`,
     `CARGO_HOME`, `CARGO_NET_OFFLINE`, `CARGO_TARGET_DIR`) carry a value,
     and they come after the forwarded names, so a book naming
     `CARGO_HOME` cannot override them. `PATH`, `HOME`, `TMPDIR`,
     `RUSTUP_HOME` and `CARGO_HOME` (`SandboxRunner::IMAGE_OWNS`) are never
     forwarded, from the host or the book. That the last `--env` wins is
     docker's and podman's documented behaviour, not yet checked against a
     running engine: 5c's parity run is where it shows.
   - **`CARGO_TARGET_DIR` is set.** The sketch mounted the target but did
     not point cargo at it; `HostRunner` sets it.
   - **`Pass::Fetch` mounts no target** and leaves the network on. Its
     caches are `:rw`, and the tree it mounts is the fetch copy (3b).
   `SandboxCache::at` takes its root as given; 3c adds the `0700` creation
   and owner check. The macOS named target volume (§ macOS) is not in
   `run_args` yet.
7. **2c, as built.** `HostRunner`'s pipe, input feed, deadline and output
   limit moved into `HostRunner::supervise`, which both runners call, and
   which now also returns the exit code. `SandboxRunner::run`:
   - refuses an empty line before the engine starts, since an empty
     argument list would run the image's own command;
   - refuses a tree, target or cache path that is not UTF-8 or holds a `:`
     (`SandboxError::UnsafePath`);
   - names each container `bower-<pid>-<n>`;
   - sets the step's values on the engine's process, which keeps the
     operator's environment, because podman and docker need
     `CONTAINER_HOST`, `DOCKER_HOST` and `XDG_RUNTIME_DIR`;
   - on timeout runs `<engine> kill <name>`, gives the client 10 s to see
     the container go and remove it, then kills the client's process group.
     Each step is bounded, so a wedged engine cannot hang bower.

   Exit status 125 is `SandboxError::EngineFailed`, inside
   `VerifyError::Sandbox`: the engine failed, so the output is not the
   book's. A command that exits 125 by itself reads the same way, and that
   fails closed, as an error rather than a pass. Checked against podman
   6.2.1 on macOS: the last `--env` for a name wins (Corrigendum 6's open
   point), paths under `/var/folders` mount, and the timeout leaves no
   container behind. docker's `--user` gid comes from
   `UserCache::my_ids`, the group of a file bower just created, which on
   macOS is the temp directory's.
8. **2d and 2e, as built.**
   - **2d goes through the runner.** `Runner::cargo_home` says where
     cargo's home is in the command's output: the host's by default
     (`Verifier::cargo_home`), `/opt/cargo` for `SandboxRunner`. `verify`
     builds the scrub from the runner's, so `/opt/cargo` becomes
     `$CARGO_HOME` only under the sandbox, and on the host it stays a plain
     path. The host's own cargo home is not scrubbed under the sandbox,
     because nothing inside the container can print it.
   - **2e removes only a dead bower's containers.** The sketch's
     `rm -f --filter label=bower.run` would also remove the containers of
     another bower running at the same time. `SandboxRunner::sweep` lists
     `{{.ID}} {{.Label "bower.run"}}` (podman's `ps` has no
     `index .Labels`; `.Label` works on both engines) and removes a
     container only if its owner is not this process and `ps -p` finds no
     such process. `ps -p` is used rather than `kill -0`, which says no for
     another user's process on a shared docker daemon. An id that is not
     alphanumeric, or a line with no numeric owner, is skipped, and `rm`
     gets `--` before the ids. Nothing calls `sweep` yet: Phase 4's
     runner choice is where a sandboxed run starts.
9. **Phase 3, as built** (`bower/src/sandbox/fetch.rs`, `SandboxRunner::prepare`).
   - **A refused toolchain file is `SandboxError::ToolchainFile`**, naming
     the file and the problem. It isn't `VerifyError::Toolchain`, whose
     message says rustup failed. The repo's `toolchain` key from
     `bower.toml` (it reaches the runner as `RUSTUP_TOOLCHAIN`) is held to
     the same channel rule. Component and target names must be letters,
     digits, `-`, `_` and `.`, and must not start with `-`. When both files
     exist, both are checked and the legacy `rust-toolchain` is used, as
     rustup uses it. The copy gets `rust-toolchain.toml` written from the
     checked values, never the book's bytes.
   - **The fetch copy's "stubs" are an empty file for every `.rs` file**
     except `build.rs`. It skips every directory starting with `.`, the
     top-level `target`, and every link.
   - **"Once per tree" is once per fetch copy digest.** verify reuses tree
     directories, and a later step can add a dependency, so `prepare`
     fetches whenever the copy (manifests, lockfiles, the toolchain file
     and the stubs' names) or the repo channel is new. A step that edits
     only source does not fetch. A `Cargo.lock` that the run pass writes
     into the tree causes one more fetch, which finds everything cached.
     The memo's lock is held across a fetch, so two workers never run
     rustup on one cache at once. Two bower processes still can, as they
     can on the host.
   - **The commands.** `rustup toolchain install --no-self-update`, given
     the repo's channel when the tree pins none, then `cargo fetch`. The
     flag is needed because rustup otherwise checks it can write to
     `/usr/local/bin` after an install, which fails on the read-only root
     (found live). A tree that pins nothing installs `stable` and makes it
     the default, because the image has none. A tree with no `Cargo.toml`
     fetches no crates, and needs no fetch at all if it pins nothing. A
     failed rustup step is `VerifyError::Toolchain`. A failed `cargo fetch`
     is `SandboxError::FetchFailed`, so a network error does not read as
     the book's failure.
   - **`SandboxCache::open`** is `<cache>/bower/sandbox` from
     `UserCache::dir`, which applies the owner, mode and link check
     (`UserCache::private_dir`) to each component, and then the same check
     to `rustup` and `cargo`.
10. **Phase 4, as built.**
    - **Sandboxed runs never share cargo targets with host runs.** Without
      `--work`, `verify` keeps targets warm in the per-user cache. A target
      the sandbox wrote holds build scripts the book's code chose, and a
      later host run would execute them, a way out of the sandbox. So the
      sandbox's targets live in `<cache>/bower/sandbox-verify/<book>`, or
      `<work>/sandbox` under an explicit `--work`
      (`RunnerKind::verify_cache`, `RunnerKind::work_targets`).
    - **The run pass creates the target directory** before mounting it.
      Cargo makes it lazily, but podman will not mount a directory that
      does not exist yet. The first live `verify --runner sandbox` found
      this.
    - **`SandboxRunner::ready`** does, once per run: check the image
      reference, `Engine::detect`, `require_image`, `SandboxCache::open`,
      `SandboxRunner::new`, then `sweep`. An image that is empty or starts
      with `-` is `SandboxError::BadImage`, since the engine would read it
      as an option. Every failure is printed with
      `SandboxRunner::refusal`, which names the one other way forward
      (`--runner host` for `verify`, `--run-fetched-code` for
      `branch-report`). Nothing falls back to the host on its own.
      `branch-report` chooses its runner before the scratch directory and
      the forge, so a run that cannot run fetched code safely touches
      nothing.
    - **`--sandbox-image`** on `verify` is refused when the run is on the
      host; on `branch-report` it conflicts with `--run-fetched-code`.
      `BOWER_RUNNER` applies to `verify` only. A parser test pins that
      `bower.toml` cannot set `runner` or `sandbox_image` in `[book]` or
      `[repos.X]`.
    - **The docker notice is printed whenever docker runs the sandbox**,
      not only when it was a fallback, as `make sandbox-image` does. The
      macOS recording warning is printed at the start of the run, before
      any step, so it comes before the first recording.
    - **`make branch-report-failures` and `branch-report-hell` keep
      `--run-fetched-code`.** 4d names hello alone, and hellbook's `make
      ci` needs more than the image holds.
    - **Not done in Phase 4.** `repl_build` (`repl.rs`, at render time)
      still runs on the host: the sandbox covers `verify` and
      `branch-report`, the two commands this EPIC names. The § macOS named
      target volume and Corrigendum 4's share check are not built, and each
      container gets one CPU (`Limits::default`).

11. **Phase 5, as built.**
    - **Podman loses starts, and Phase 2 read that as the book's failure.**
      With four containers starting at once (`verify`'s workers), podman
      5.1.1 in the macOS VM failed about one start in twenty with exit
      **126**, not 125: crun could not write `ping_group_range`, or the
      container was gone before podman read its status. Its client also
      dropped a request once (125). So `engine_failed` also takes 126 when
      podman's own message is the last line, and `SandboxRunner::retrying`
      starts the command again, up to five times. All starts share the
      command's one timeout, so a ref that fakes such a message gains no
      time, and it ends in an error, never a pass.
    - **The sweep reads the owner from the container's name**, not from
      `{{.Label}}` as Phase 2's corrigendum describes: podman 4.9, Ubuntu 24.04's,
      has no `.Label` in `ps`. The label is still the filter.
    - **The two config tricks end differently.** The toolchain `path` is
      refused by bower before any container starts. The
      `credential-provider` is not refused: the fetch copy leaves
      `.cargo/config.toml` out, so `cargo fetch`, the only pass with a
      network, fails on an unknown registry. The provider never runs.
    - **The attacks are proven to work.** The probe also runs on the host,
      where it reads, overwrites and connects; and a plain container with a
      network reaches the listener before the sandboxed one fails to.
      The fork bomb never runs on the host, and stops itself at 2000.

12. **A rescan does not close 1156678557** (item 6c). It is an AI pentest
    finding, and those stay open until resolved by hand in the Aikido UI
    (EPIC-29 § Actions, item 7). On 23 December 2026 it was unsnoozed, and
    1156678505 was ignored with 6c's reason. 1156678557 was then resolved by
    hand, recorded here on 24 December 2026.
13. **The two streams are joined inside the container** (24 December 2026).
    The engine carries stdout and stderr apart, and bower joined them again
    outside, so a line of cargo's stderr could land inside a libtest result
    line. `slow` run 51613301112 failed that way: `yell_raises_the_voice`
    "never ran". `SandboxRunner::ONE_STREAM` now starts each command through
    `/bin/sh -c 'exec "$@" 2>&1' sh`, so an image given to `--sandbox-image`
    must have `/bin/sh`. Test:
    `sandbox__output_keeps_its_lines_whole_and_in_order`.
14. **`make sandbox-image` names the platform** (24 December 2026). Without
    `--platform`, podman reused a local amd64 copy of the pinned base on an
    arm64 Mac and built an emulated image. The target now asks the engine for
    its own platform and passes it, and stops if the engine does not answer.

## Verification

```bash
cargo test --workspace
make lint docs
make sandbox-image
cargo test -p bower -- --ignored sandbox__ --test-threads=1   # needs podman or docker
make branch-report-hello                     # sandboxed by default
```

Exit criteria:

1. Every hostile-ref attempt in 5a fails under `--runner sandbox`, and the
   test that says so runs in `make slow` on CI.
2. hello-playbook verifies with identical verdicts and recorded output
   under `host` and `sandbox` on Linux.
3. `bower branch-report` never runs a fetched ref on the host unless
   `--run-fetched-code` was passed.
4. Aikido 1156678557 is resolved by hand (Corrigendum 12), and 1156678505 is ignored with
   the reason in 6c.
