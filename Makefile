.PHONY: open bowery-fetch bowery-check bowery-browser bowery-e2e hello-browser hello-e2e default help check-dependencies clean fmt fmt-check build test lint security-scan docs ayce purity follow-light minimal plan slow book epub pdf figures figures-check serve-hello ship-hello ship-hello-execute branch-report-hello failures-book failures-epub failures-pdf serve-failures failures-plan failures-record failures ship-failures ship-failures-execute branch-report-failures hell-plan hell-record hell-book hell-epub hell-pdf hell ship-hell ship-hell-execute branch-report-hell sandbox-image release-notes release
default: help

help:  ## self-documenting: every target has a '## comment' printed here
	@grep -E '^[a-zA-Z0-9_-]+:.*?## .*$$' $(MAKEFILE_LIST) | awk 'BEGIN {FS = ":.*?## "}; {printf "  make %-20s %s\n", $$1, $$2}'

open: ## open the repo's website (its origin remote on GitHub) in the default browser
	@url=$$(git remote get-url origin | sed -E 's#^git@([^:]+):#https://\1/#; s#\.git$$##'); \
	echo "opening $$url"; \
	if command -v open >/dev/null 2>&1; then open "$$url"; else xdg-open "$$url"; fi

check-dependencies: ## assert every external tool this repo needs is installed
	./bin/check-dependencies

clean: ## remove build artifacts
	cargo clean
	rm -rf books/*/book
	rm -rf books/*/published

fmt: ## format all sources
	cargo fmt --all

build: ## compile/build
	cargo build --workspace --all-features
	@$(MAKE) --no-print-directory minimal
	@$(MAKE) --no-print-directory plan

test: ## run all tests
	cargo test --workspace --all-features

lint: ## static analysis at the pedantic end
	cargo clippy --workspace --all-targets --all-features -- -D warnings
	@$(MAKE) --no-print-directory purity
	@$(MAKE) --no-print-directory follow-light

security-scan: ## dependency vulnerability scan
	./bin/security-scan

docs: ## build docs, fail on warnings
	RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps

ayce: check-dependencies clean fmt build test lint security-scan docs ## all-you-can-eat: full pre-push sweep

# ---------------------------------------------------------------------------
# Extra targets. The seven contract targets above never change; these are this
# project's own invariants, folded into `build` and `lint` so that a plain
# `make ayce` runs them without altering the contract. `check-dependencies` is
# the exception: it is a gate rather than a step, and runs first so a missing
# tool is named in a second instead of surfacing as a test failure minutes in.
# ---------------------------------------------------------------------------

fmt-check: ## the same formatter as `fmt`, asked instead of told — for CI
	cargo fmt --all --check

purity: ## assert bower-core still has zero dependencies
	@n=$$(cargo tree -p bower-core -e normal | wc -l | tr -d ' '); \
	if [ "$$n" != "1" ]; then \
		echo "kernel purity broken: bower-core has dependencies"; \
		cargo tree -p bower-core -e normal; \
		exit 1; \
	fi; \
	echo "purity: bower-core has no dependencies"

follow-light: ## assert bower-follow depends on bower-core and nothing else
	@deps=$$(cargo tree -p bower-follow -e normal --prefix none | sed 's/ v.*//' | sort -u | tr '\n' ' '); \
	if [ "$$deps" != "bower-core bower-follow " ]; then \
		echo "bower-follow is no longer light: it depends on more than bower-core"; \
		cargo tree -p bower-follow -e normal; \
		exit 1; \
	fi; \
	echo "follow-light: bower-follow depends on bower-core alone"

minimal: ## assert the CLI builds without the preprocessor feature
	cargo build -p bower --no-default-features

plan: ## regenerate the sample book's lock, so an edited chapter never leaves a stale anchor behind
	cargo run -q -p bower -- --book books/hello-playbook plan

slow: ## the #[ignore]d lanes: the verify sweep, a real mdbook build, the hands-on and follow loops, and the sandbox (needs podman and `make sandbox-image`)
	cargo test -p bower --test verification -- --ignored
	cargo build -p bower --all-features
	PATH="$(CURDIR)/target/debug:$$PATH" cargo test -p bower --test preprocessor -- --ignored
	PATH="$(CURDIR)/target/debug:$$PATH" cargo test -p bower --test publish -- --ignored
	cargo test -p bower --lib -- --ignored
	cargo test -p bower --test runner_choice -- --ignored --test-threads=1
	cargo test -p bower --test sandbox -- --ignored --test-threads=1
	cargo test -p bower --test hands_on -- --ignored
	cargo test -p bower-follow --test follow -- --ignored

# The book's GitHub repo, read from the `github =` key of its bower.toml, so
# each ship-*-execute target ends with a link to what it just pushed.
repo_url = https://github.com/$(shell sed -n 's/^github *= *"\(.*\)"/\1/p' $(1)/bower.toml | head -n 1)

HELLO     := books/hello-playbook
HELLO_OUT := target/hello-playbook

book: ## render the sample book as HTML
	./bin/check-book-tools books/hello-playbook
	cargo build -p bower --all-features
	PATH="$(CURDIR)/target/debug:$$PATH" cargo run -q -p bower -- \
		--book books/hello-playbook publish --target html -o books/hello-playbook/book

# The sample book's own dependency-free server, the one its browser proof uses
# (SERVE_PORT is set beside serve-failures, below). Ctrl-C stops it.
HELLO_E2E := $(HELLO)/e2e

serve-hello: book ## render the sample book as HTML and serve it on localhost:3000 (needs node; SERVE_PORT=n to move it)
	node $(HELLO_E2E)/serve.mjs $(SERVE_PORT) $(HELLO)/book

# The browser proof of ch08's REPL (EPIC-25 item 18), the same shape as
# `bowery-e2e`: Playwright lives under e2e/ only (not a dependency of bower),
# `npm ci` runs once per lockfile change, and the browser is installed before
# the book is rendered, so a missing one is caught before a long build.
$(HELLO_E2E)/node_modules/.package-lock.json: $(HELLO_E2E)/package-lock.json
	cd $(HELLO_E2E) && npm ci --no-fund --no-audit

hello-browser: $(HELLO_E2E)/node_modules/.package-lock.json ## install the headless Chromium the sample book's Playwright needs, if missing
	cd $(HELLO_E2E) && npx playwright install --only-shell chromium

hello-e2e: hello-browser book ## the proof: ch08's REPL answers a typed line in the rendered sample book, from one origin
	cd $(HELLO_E2E) && npx playwright test

epub: ## render the sample book as an epub (needs pandoc)
	cargo run -q -p bower -- --book $(HELLO) publish --target epub -o $(HELLO)/published

pdf: ## render the sample book as a PDF (needs pandoc and typst)
	cargo run -q -p bower -- --book $(HELLO) publish --target pdf -o $(HELLO)/published

FIGURES := $(HELLO)/figures

figures: ## regenerate the sample book's figures (needs node, mmdc, wasm-pack — optional in check-dependencies)
	$(FIGURES)/build.sh $(HELLO)/src/figures --wasm

figures-check: ## prove the committed figures are what their sources make (EPIC-18)
	$(FIGURES)/compare.sh

# ---------------------------------------------------------------------------
# Shipping the sample book.
#
# Split in two on purpose. `ship-hello` does every step that can be undone and
# stops at a dry run; `ship-hello-execute` is the only place `--execute` is
# written down. A force-push should have to be asked for by name.
# ---------------------------------------------------------------------------

# `epub` and `pdf` are prerequisites of the *dry run*, not just the real push:
# a preview that cannot see the release it would publish is not a preview. They
# need pandoc and typst, which is the price of shipping downloads.
ship-hello: book epub pdf ## build, verify and render the sample book, then report what a push would do
	cargo run -q -p bower -- --book $(HELLO) build -o $(HELLO_OUT)
	cargo run -q -p bower -- --book $(HELLO) verify
	cargo run -q -p bower -- --book $(HELLO) status -o $(HELLO_OUT)
	cargo run -q -p bower -- --book $(HELLO) push   -o $(HELLO_OUT)
	@echo
	@echo "dry run only. to publish: make ship-hello-execute"

ship-hello-execute: ship-hello ## the same, then push the repo, its site, and a release
	cargo run -q -p bower -- --book $(HELLO) push -o $(HELLO_OUT) --execute
	@echo
	@echo "repo: $(call repo_url,$(HELLO))"

# hello-playbook's report runs each fetched ref in the sandbox, bower's
# default (EPIC-30): it needs podman or docker and `make sandbox-image`. The
# failures and hell targets still pass --run-fetched-code: those remotes are
# the operator's own (EPIC-29 Phase 5), and hellbook's `make ci` needs more
# than the image holds.
branch-report-hello: ## report every branch and tag on hello-playbook's remote, sandboxed
	cargo run -q -p bower -- --book $(HELLO) branch-report --out $(HELLO)/BRANCH_REPORT.md

# The sandbox image (EPIC-30), tagged with the workspace version so bower can
# name the one it expects. podman first, docker if podman is absent;
# BOWER_SANDBOX_ENGINE=<podman|docker> picks one, as it does for bower itself.
# The build names the engine's own platform, because podman otherwise reuses a
# local copy of the pinned base whatever its architecture, and an emulated
# image puts a platform warning in every command's output.
SANDBOX_VERSION := $(shell sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
SANDBOX_ENGINE  := $(or $(BOWER_SANDBOX_ENGINE),$(shell command -v podman >/dev/null 2>&1 && echo podman || { command -v docker >/dev/null 2>&1 && echo docker; }))

sandbox-image: ## build the sandbox image, bower-sandbox:<version>, with podman (or docker)
	@case "$(SANDBOX_ENGINE)" in \
		podman) ;; \
		docker) echo "sandbox-image: building with docker, whose daemon runs as root unless set up rootless" ;; \
		"") echo "sandbox-image: needs podman (brew install podman) or docker"; exit 1 ;; \
		*) echo "sandbox-image: BOWER_SANDBOX_ENGINE must be podman or docker, not '$(SANDBOX_ENGINE)'"; exit 1 ;; \
	esac
	@case "$(SANDBOX_ENGINE)" in \
		podman) platform=$$(podman info --format '{{.Host.OS}}/{{.Host.Arch}}') ;; \
		*) platform=$$(docker version --format '{{.Server.Os}}/{{.Server.Arch}}') ;; \
	esac || exit 1; \
	set -x; $(SANDBOX_ENGINE) build --platform "$$platform" --tag bower-sandbox:$(SANDBOX_VERSION) sandbox

# The text of a GitHub release: CHANGELOG.md's section for RELEASE, by default
# the workspace version. GitHub shows every line break in a release, so wrapped
# lines are joined. Fails when the section is missing or empty.
RELEASE ?= $(SANDBOX_VERSION)

release-notes: ## print a version's changelog section, for a GitHub release (RELEASE=<version>)
	@awk -v version="$(RELEASE)" ' \
		function flush() { if (line != "") print line; line = "" } \
		/^## /          { wanted = ($$2 == version); next } \
		!wanted         { next } \
		/^ *```/        { flush(); fenced = !fenced; print; next } \
		fenced          { print; next } \
		/^ *$$/         { flush(); if (found) print ""; next } \
		                { found = 1 } \
		/^#/            { flush(); print; next } \
		/^ *([-*]|[0-9]+\.) / { flush(); line = $$0; next } \
		line == ""      { line = $$0; next } \
		                { sub(/^ +/, ""); line = line " " $$0 } \
		END { flush(); if (!found) { print "release-notes: CHANGELOG.md has no section for " version > "/dev/stderr"; exit 1 } } \
	' CHANGELOG.md

# Publishes, so it refuses unless main is checked out and v<RELEASE> is a tag on
# origin with no GitHub release yet. It never makes or moves a tag. A failed
# lookup is not taken for "no release": only gh's own "release not found" is.
release: ## create the GitHub release for a version already tagged on origin, quoting its changelog section
	@set -eu; tag="v$(RELEASE)"; \
	branch=$$(git branch --show-current); \
	if [ "$$branch" != main ]; then echo "release: on '$${branch:-a detached HEAD}', not main" >&2; exit 1; fi; \
	found=$$(git ls-remote origin "refs/tags/$$tag"); \
	if [ -z "$$found" ]; then echo "release: origin has no tag $$tag; push it first" >&2; exit 1; fi; \
	if seen=$$(gh release view "$$tag" --json url --jq .url 2>&1); then echo "release: $$tag is already released: $$seen" >&2; exit 1; fi; \
	if [ "$$seen" != "release not found" ]; then echo "release: cannot tell whether $$tag is released: $$seen" >&2; exit 1; fi; \
	notes=$$($(MAKE) -s --no-print-directory release-notes RELEASE="$(RELEASE)"); \
	gh release create "$$tag" --verify-tag --title "$$tag" --notes "$$notes"

# ---------------------------------------------------------------------------
# Rust for Failures — the real book (spec § 11 Phase 5).
#
# Same shape as the sample above, and for the same reason: source in `books/`,
# generated code in `target/`, and one GitHub repository receiving both the
# code and, on `gh-pages`, the rendered book.
#
# Standalone on purpose: nothing in `ayce`, `build` or CI reaches these
# targets. The book is work in progress, and its state must never decide
# whether bower's own gate is green — `hello-playbook` is the book that does.
# ---------------------------------------------------------------------------

R4F     := books/rust4failures
R4F_OUT := target/rust4failures

failures-book: ## render Rust for Failures as HTML
	./bin/check-book-tools $(R4F)
	cargo build -p bower --all-features
	PATH="$(CURDIR)/target/debug:$$PATH" cargo run -q -p bower -- \
		--book $(R4F) publish --target html -o $(R4F)/book

failures-epub: ## render Rust for Failures as an epub (needs pandoc)
	cargo run -q -p bower -- --book $(R4F) publish --target epub -o $(R4F)/published

failures-pdf: ## render Rust for Failures as a PDF (needs pandoc and typst)
	cargo run -q -p bower -- --book $(R4F) publish --target pdf -o $(R4F)/published

# Over http, not file://: the tables (EPIC-21) load only from an origin. The
# server is bowery/serve.mjs, the one the proof uses — node only, no npm
# install. Ctrl-C stops it; `make serve-failures SERVE_PORT=4000` moves it.
SERVE_PORT ?= 3000
BOWERY := $(R4F)/bowery

serve-failures: failures-book ## render Rust for Failures as HTML and serve it on localhost:3000 (needs node; SERVE_PORT=n to move it)
	node $(BOWERY)/serve.mjs $(SERVE_PORT) $(R4F)/book

# The tables in the page (EPIC-21): the pinned bowery release's browser build
# under src/bowery/, fetched by tag and checked by digest, and the same
# release as the bowery crate bower links. `failures` runs the check first,
# so a drifted bundle or a version split is caught before a render.
bowery-fetch: ## download the bowery build bowery/bowery.lock names into src/bowery/ and rewrite the lock
	$(BOWERY)/fetch.sh

bowery-check: ## prove src/bowery/ is byte for byte what bowery/bowery.lock names, and the release bower links
	$(BOWERY)/check.sh

# The proof needs Playwright, which lives under bowery/ only (not a dependency
# of bower); `npm ci` runs once per lockfile change.
$(BOWERY)/node_modules/.package-lock.json: $(BOWERY)/package-lock.json
	cd $(BOWERY) && npm ci --no-fund --no-audit

# Each Playwright release pins its own browser build, so an `npm ci` that moves
# Playwright leaves the cached browser behind and every test fails at launch.
# `install` fetches only what is missing (a no-op otherwise), and runs before
# the book build so a missing browser is caught before a long render, not after.
bowery-browser: $(BOWERY)/node_modules/.package-lock.json ## install the headless Chromium the bowery proof's Playwright needs, if missing
	cd $(BOWERY) && npx playwright install --only-shell chromium

bowery-e2e: bowery-browser failures-book ## the proof: both tables play in the rendered book, from one origin
	cd $(BOWERY) && npx playwright test

failures-plan: ## regenerate the Rust for Failures lock after editing a chapter
	cargo run -q -p bower -- --book $(R4F) plan

failures-record: ## replay Rust for Failures and rewrite every recorded output that drifted
	cargo run -q -p bower -- --book $(R4F) verify --record

failures: bowery-check failures-book ## build, verify and render Rust for Failures, then report drift
	cargo run -q -p bower -- --book $(R4F) build -o $(R4F_OUT)
	cargo run -q -p bower -- --book $(R4F) verify
	cargo run -q -p bower -- --book $(R4F) status -o $(R4F_OUT)

# Shipping re-plans first, so chapter edits that only move anchors refresh
# the lock instead of failing `status`, then records, so every output fence
# holds what its program prints now (`--record` rewrites the lock itself).
# `make failures` still reports drift.
ship-failures: failures-plan failures-record failures failures-epub failures-pdf ## the whole book, then report what a push would do
	cargo run -q -p bower -- --book $(R4F) push -o $(R4F_OUT)
	@echo
	@echo "dry run only. to publish: make ship-failures-execute"

ship-failures-execute: ship-failures ## the same, then push the repo, its site, and a release
	cargo run -q -p bower -- --book $(R4F) push -o $(R4F_OUT) --execute
	@echo
	@echo "repo: $(call repo_url,$(R4F))"

branch-report-failures: ## report every branch and tag on rust4failures's remote
	cargo run -q -p bower -- --book $(R4F) branch-report --run-fetched-code --out $(R4F)/BRANCH_REPORT.md

# ---------------------------------------------------------------------------
# Hell in a Cell: Rust Edition — the kata book.
#
# The same shape as Rust for Failures, and standalone for the same reason:
# nothing in `ayce`, `build` or CI reaches these targets. Its repo's `verify`
# is `make ci` inside each replayed tree, so `hell` needs `make` on PATH as
# well as the pinned toolchain's clippy and rustfmt.
# ---------------------------------------------------------------------------

HELL     := books/hellbook
HELL_OUT := target/hellbook
# The book's `verify` runs `make ci` in each replayed tree. Run from here, that
# inner make would see this make's MAKELEVEL and print `make[1]: ***` where the
# recorded outputs say `make: ***`. Clearing it makes `make hell` and a bare
# `bower verify` print the same thing.
HELL_BOWER := env -u MAKELEVEL -u MAKEFLAGS -u MFLAGS cargo run -q -p bower -- --book $(HELL)

hell-plan: ## regenerate the Hell in a Cell lock after editing a chapter
	$(HELL_BOWER) plan

hell-record: ## replay Hell in a Cell and rewrite every recorded compiler output that drifted
	$(HELL_BOWER) verify --record

hell-book: ## render Hell in a Cell as HTML
	./bin/check-book-tools $(HELL)
	cargo build -p bower --all-features
	PATH="$(CURDIR)/target/debug:$$PATH" cargo run -q -p bower -- \
		--book $(HELL) publish --target html -o $(HELL)/book

hell-epub: ## render Hell in a Cell as an epub (needs pandoc)
	$(HELL_BOWER) publish --target epub -o $(HELL)/published

hell-pdf: ## render Hell in a Cell as a PDF (needs pandoc and typst)
	$(HELL_BOWER) publish --target pdf -o $(HELL)/published

hell: hell-book ## build, verify and render Hell in a Cell, then report drift
	$(HELL_BOWER) build -o $(HELL_OUT)
	$(HELL_BOWER) verify
	$(HELL_BOWER) status -o $(HELL_OUT)

ship-hell: hell hell-epub hell-pdf ## the whole book, then report what a push would do
	$(HELL_BOWER) push -o $(HELL_OUT)
	@echo
	@echo "dry run only. to publish: make ship-hell-execute"

ship-hell-execute: ship-hell ## the same, then push the repo, its site, and a release
	$(HELL_BOWER) push -o $(HELL_OUT) --execute
	@echo
	@echo "repo: $(call repo_url,$(HELL))"

branch-report-hell: ## report every branch and tag on hellbook's remote (runs make ci per branch)
	$(HELL_BOWER) branch-report --run-fetched-code --out $(HELL)/BRANCH_REPORT.md
