# Round 9: The Referee

Every check is green. Now go back to Part II and reread the referee, the way
you'd reread a contract after you've already signed it.

```yaml
  clippy:
    name: Clippy
    runs-on: ubuntu-latest
    if: github.event_name != 'pull_request'
```

Clippy and Fmt only run when the event *isn't* a pull request. Open a PR, and
two of the four judges leave the building. Test and Doc score the fight; the
two pickiest judges never see it. A pull request with a lint error, or with a
formatting mess, gets a green check mark from the referee.

That green check is the whole trap. Somebody — or some*thing* — opens a PR,
sees it go green, and declares victory. The reviewer sees green and merges it.
The red only shows up afterward, on `main`, when the push-triggered run
finally invites the other two judges.

> Think about who opens pull requests against a kata. Hold that thought until
> Part IV.

## Close the loopholes

Two changes:

1. **Delete both `if:` lines.** Every judge scores every fight, pull
   requests included.
2. **`--all-targets` on Clippy.** Plain `cargo clippy` lints the library and
   the binary, but not the tests. Test code is still code: it gets read,
   copied, and trusted. It should meet the same bar.

<!-- bower repo="hellbook" step="r9-referee" file=".github/workflows/CI.yaml" op="replace" msg="round 9: every judge scores every fight" -->

```yaml
name: CI

on:
  push:
  pull_request:

permissions:
  contents: read

env:
  RUSTFLAGS: -Dwarnings

jobs:
  test:
    name: Rust ${{matrix.rust}}
    runs-on: ubuntu-latest
    strategy:
      fail-fast: false
      matrix:
        rust: [stable, 1.85.0]
    timeout-minutes: 45
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@master
        with:
          toolchain: ${{matrix.rust}}
      - run: cargo test --all

  # bower:show
  clippy:
    name: Clippy
    runs-on: ubuntu-latest
    timeout-minutes: 45
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@master
        with:
          toolchain: stable
          components: clippy
      - run: cargo clippy --all-targets -- -Dclippy::all -Dclippy::pedantic

  fmt:
    name: Fmt
    runs-on: ubuntu-latest
    timeout-minutes: 45
    # bower:show end
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@master
        with:
          toolchain: stable
          components: rustfmt
      - run: cargo fmt --all -- --check

  doc:
    name: Doc
    runs-on: ubuntu-latest
    timeout-minutes: 45
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@master
        with:
          toolchain: stable
          components: rust-docs
      - run: cargo doc --no-deps --document-private-items
        env:
          RUSTDOCFLAGS: "-D warnings"
```

The local mirror has to follow, or `make ci` and GitHub stop agreeing about
what "green" means:

<!-- bower repo="hellbook" step="r9-referee" file="Makefile" op="replace" -->

```makefile
# hellbook — the local mirror of .github/workflows/CI.yaml.
#
# This file is not part of the original kata. The workflow is the thing that
# judges the code, so every target below is one of its jobs, run with the same
# flags. If a target here is green and GitHub is red, one of the two files is
# lying — and that is a bug worth chasing.
#
# `make ci` runs the jobs the way the workflow runs them, on this machine, with
# whatever toolchain `rustup` gives you. `make act` runs the workflow itself in
# a container, which is slower but is the real thing.

.PHONY: default help test clippy fmt fmt-fix doc ci act clean

# The workflow sets this once, at the top, so it applies to every job.
# Warnings are errors. Locally they are only warnings, which is the trap.
export RUSTFLAGS := -Dwarnings

# `act` on Apple silicon needs to be told to run the amd64 runner image.
# Override on the command line if you know better: make act ACT_FLAGS=
ACT_FLAGS ?= --container-architecture linux/amd64

default: ci

help:
	@echo "Available targets:"
	@echo "  make (default)  - Run every CI job locally (same as 'make ci')"
	@echo "  make ci         - test, clippy, fmt, doc — the four jobs in CI.yaml"
	@echo "  make test       - cargo test --all"
	@echo "  make clippy     - cargo clippy, pedantic, warnings denied"
	@echo "  make fmt        - Check formatting. Fails if anything is unformatted."
	@echo "  make fmt-fix    - Actually reformat the code"
	@echo "  make doc        - Build the docs. A doc warning is an error."
	@echo "  make act        - Run the real workflow in Docker, using 'act'"
	@echo "  make clean      - cargo clean"

# --- the four jobs, one target each ----------------------------------------
# Each recipe is copied from the matching `run:` line in CI.yaml. Keep them
# copied. A target that "improves" on the workflow stops being a mirror of it.

# CI.yaml: job `test`. The workflow runs this on a matrix of toolchains; you
# have one. `make act` is what covers the matrix.
test:
	cargo test --all

# CI.yaml: job `clippy`.
# bower:show
clippy:
	cargo clippy --all-targets -- -Dclippy::all -Dclippy::pedantic
# bower:show end

# CI.yaml: job `fmt`. `--check` reports and fails; it changes nothing.
fmt:
	cargo fmt --all -- --check

# Not a job. The fix for the job above.
fmt-fix:
	cargo fmt --all

# CI.yaml: job `doc`. RUSTDOCFLAGS is set on this job alone in the workflow,
# so it is set on this target alone here.
doc:
	RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --document-private-items

# Everything, in the order a reader wants to hear about it: does it build and
# pass, is it clean, is it tidy, is it documented.
ci: test clippy fmt doc

# --- the real workflow ------------------------------------------------------
# `act` (https://github.com/nektos/act) reads .github/workflows/ and runs the
# jobs in Docker containers. It needs two things, and it is worth saying which
# one is missing rather than dying on an unreadable error.
act:
	@missing=""; \
	if ! command -v act >/dev/null 2>&1; then \
		missing="$$missing act"; \
	fi; \
	if ! docker info >/dev/null 2>&1; then \
		missing="$$missing docker"; \
	fi; \
	if [ -n "$$missing" ]; then \
		echo "Cannot run the workflow locally. Missing:$$missing"; \
		echo ""; \
		case "$$missing" in *act*) \
			echo "  act     - brew install act"; \
			echo "            or see https://github.com/nektos/act#installation"; \
		esac; \
		case "$$missing" in *docker*) \
			echo "  docker  - install Docker Desktop, then start it."; \
			echo "            'docker info' has to succeed before act will run."; \
		esac; \
		echo ""; \
		echo "Until then, 'make ci' runs the same commands without a container."; \
		exit 1; \
	fi; \
	echo "Running .github/workflows/CI.yaml with act. The first run downloads a"; \
	echo "large runner image; later runs are much faster."; \
	act $(ACT_FLAGS)

clean:
	cargo clean
```

Our code still passes: nothing in the test module offends Clippy. The
difference is that now it's *checked* — and so is every PR that comes after.

> 💡 **LESSON:** The CI configuration is code, and it can have bugs like any
> other code. A gate that doesn't run is worse than no gate at all, because it
> still hands out green check marks. Audit your referee.

> ✍️ **EDITOR:** The `if:` conditions were presumably there to save CI
> minutes, or they were a leftover from the original World's Simplest Kata.
> Say which, and whether it was a deliberate trap. Readers will ask.
