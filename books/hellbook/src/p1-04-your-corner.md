# Your Corner

Every fighter needs a corner: somebody with a towel, a bucket, and a plan.
Yours is a Rust toolchain, a fork of the kata, and a way to run the referee's
checks before the referee does.

## Install Rust

➔ TL;DR: go to [rustup.rs](https://rustup.rs/) and do what it says.

Rust has the best tooling ecosystem of any programming language in the world.
If you've ever banged your head against the wall managing Python virtual
environments, or lost yourself in a sea of `gcc` flags, Rust will feel like a
cool ocean breeze. One installer, `rustup`, manages compilers, and one tool,
`cargo`, builds, tests, lints, formats, and documents your code.

```console
$ rustc --version
rustc 1.98.1 (…)
$ cargo --version
cargo 1.98.1 (…)
```

Your version will probably be newer than this. That's fine; it's even the
point of one of the rounds.

Add the two components the referee uses, if `rustup` didn't already install
them:

```console
$ rustup component add clippy rustfmt
```

## Fork it

If you have a GitHub account:

1. Fork [the kata](https://github.com/devplaybooks/hell_in_a_cell_kata_rust_edition).
2. Open the **Actions** tab on your fork and enable workflows. GitHub turns
   them off on forks by default, which is a sensible precaution: GitHub
   Actions has become a popular
   [attack vector](https://docs.github.com/en/actions/security-for-github-actions/security-guides/security-hardening-for-github-actions),
   so always look at what a workflow runs before you let it.
3. Clone your fork.

If you don't mess with those giganto corporations, man: download the code as a
zip, and use the Makefile below as your referee. You'll miss one part of the
lesson, the part where your laptop and the referee disagree, but you'll get
the rest.

No local setup at all? The kata ships a `.devcontainer`, so a GitHub
Codespace will give you an editor and a terminal in the browser.

> ✍️ **EDITOR:** Has the dev container been tried recently? See Round 10
> before recommending it.

## Your own referee

The kata's `HINTS.md` lists your four friends:

```console
$ cargo test
$ cargo clippy
$ cargo fmt
$ cargo doc
```

Close, but not quite what the referee runs. The referee uses different flags,
and one environment variable changes everything. So here's a `Makefile` that
runs each CI job the way the workflow does. It isn't part of the original
kata. It's the first thing I'd add to any repo, and it's the first commit in
this book's companion repository:

<!-- bower repo="hellbook" step="corner" file="Makefile" expect="none" msg="corner: make ci mirrors the workflow" -->

```makefile
# bower:show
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
# bower:show end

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
clippy:
	cargo clippy -- -Dclippy::all -Dclippy::pedantic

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
# bower:show
ci: test clippy fmt doc
# bower:show end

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

`make ci` runs all four jobs, stopping at the first failure. That's the
command every "what the referee says" block in Part III comes from.

`make act` goes further: [act](https://github.com/nektos/act) runs the actual
workflow file in Docker containers, the closest you can get to GitHub without
pushing.

> 🥊 **CORNER ADVICE:** Look at the line that says `export RUSTFLAGS`. Then run
> plain `cargo build` and `make ci` on the kata and compare what they say.
> That difference is a whole round.

> ✍️ **EDITOR:** Editor and IDE setup: RustRover, VS Code with
> rust-analyzer, Zed, Helix, whatever you actually use. Keep it short; the
> reader should be fighting within ten minutes of opening this chapter.
