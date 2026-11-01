# Interactive Code in Bower Books: Prior Art and Techniques

Oct 31, 2026 · @Christoph

## Two separable asks

The ask contains two things: showing code *as it is being written* (a time axis) and letting the reader *run* it in the page (an execution surface). They are separable, and nothing in the prior art does both for a compiled language.

Bower is unusually well placed for both. Every `PlannedStep` already carries a materialised tree, a tag, an expectation, and (since EPIC-11) captured diagnostics. The current controls, the `bowery` table and the planned scrubber (EPIC-15), already follow the §17 posture: the picture is the embed, and script upgrades it in place.

## Prior art: code that evolves with the prose

The closest UI precedent is Code Hike's scrollycoding; the closest model precedent is literate-git. Neither runs anything in the page.

| Project | What it does | What transfers to Bower | What does not |
| --- | --- | --- | --- |
| [Code Hike scrollycoding](https://deepwiki.com/code-hike/codehike/3-core-features) | Prose steps beside one code pane that mutates as the reader scrolls; `!focus` / `!mark` annotations pull the eye to the lines a paragraph is about | The authoring model: step → focused region maps onto the directive's `BlockDisplay::ranges` | The implementation: React/MDX, not mdBook |
| [Shiki Magic Move](https://www.github.com/shikijs/shiki-magic-move) | Animates between two code states: tokenise both with Shiki, diff with diff-match-patch, keep token identity across unchanged ranges, FLIP-animate moves, fade enters and leaves ([how it works](https://joyofcode.xyz/how-shiki-magic-move-works)) | The animation layer the scrubber lacks: slide from step N to N+1 and watch `rank.rs` grow rather than jump; a vanilla renderer exists | Nothing; it is framework-agnostic |
| [literate-git](https://www.github.com/bennorth/literate-git) | Hierarchical git history rendered as one HTML document: `<` / `>` step through commits, `+` expands a section into sub-commits, RESULT opens the app at that commit, SOURCE opens the tree | The navigation vocabulary; the nearest thing to Bower's replay | Derives the book from the history, so it cannot carry expectations or diagnostics; stops at diffs |
| [git-tutor](https://github.com/lesnitsky/git-tutor) | Commit messages are the prose, commits are the code; emits one Markdown file | The flattened form of the same idea | Same limits as literate-git |
| [TutorialKit](https://blog.stackblitz.com/posts/announcing-tutorialkit/) (StackBlitz) | Lesson = file set per step, run in the browser, file tree + editor + terminal + preview, "show me the answer" | The reader experience is the bar to measure a Rust version against | WebContainers: Node only, commercially licensed |
| [Learnable Programming](https://worrydream.com/LearnableProgramming) (Victor) | The theory: show the state, show the time, let the reader scrub | The design principles behind a scrubber | — |
| [Execute Program](https://www.executeprogram.com/why-ep) | Every example executes, no setup | Commercial proof that it changes retention | Only languages the browser runs natively |

## Prior art: running Rust in the page

Four routes exist today. Only one, precompiling per step, is paid for by CI rather than by the reader.

| Route | Examples | Where it runs | Limits today | Status |
| --- | --- | --- | --- | --- |
| A. Remote compile | mdBook `rust,editable` via play.rust-lang.org; [Aquascope](https://www.github.com/cognitive-engineering-lab/aquascope) and the [Brown Rust Book](https://rust-book.cs.brown.edu/) (pinned nightly on a server, embedded with `mdbook-aquascope`); [Codapi](https://antonz.org/in-browser-code-playgrounds/) runs Python/PHP/Ruby/Lua/SQLite in-browser via WASI but falls back to a server for Rust | A server you run forever | Public playground: single file, top-100 crates only | Mature |
| B. Interpret in the browser (Miri → wasm) | [rubri](https://github.com/lyonsyonii/rubri) wraps Miri compiled to WASI in a Web Worker on [browser\_wasi\_shim](https://github.com/bjorn3/browser_wasi_shim/blob/main/README.md?plain=1); [LiveCodes](https://dev.livecodes.io/docs/languages/rust-wasm) ships it as its Rust runtime (Rust 1.79 build) | Browser, no server | Single file, no crates, UB checks disabled, "pretty slow" (2000 prints ≈ 2–3 s), large sysroot download | Proof of concept; usable for a function, not a chapter |
| C. Compile in the browser (rustc → wasm) | [rubrc](https://github.com/oligamiq/rubrc): rustc + cargo + LLVM + rust-analyzer as wasm modules in a worker, Monaco and xterm, emits `wasm32-wasip1` executables; built on bjorn3's upstream work ([rust-lang/rust#130899](https://github.com/rust-lang/rust/pull/130899)) | Browser, no server | No external dependencies, no proc macros, serialised invocations, needs COOP/COEP headers (GitHub Pages cannot set them without a service-worker workaround), 12–61 s per workflow | Pre-release v2; watch, don't build on it |
| D. Precompile per step, ship the artefact | The m6 spike and the `bowery` table already do this | CI builds, browser runs | Reader mutates calls, not code | Proven in this repo |

Route D has three flavours worth distinguishing:

- *wasm-bindgen exports plus a JS console* (m6's pattern). The "REPL" is JavaScript calling Rust.
- *WIT component plus jco* (idea A2). The same thing with a typed boundary that grows in the book like the bindings crate in §15.2 ([jco](https://component-model.bytecodealliance.org/language-support/building-a-simple-component/javascript.html)).
- *The step's test binary itself.* `cargo test --target wasm32-wasip1` yields a libtest executable that runs single-threaded under browser\_wasi\_shim; it needs only stdout, args and a clock. The reader presses "run" at step 011 and watches the real test fail, then at 012 pass. For *Rust for Failures* this is arguably the control, not the REPL: the failure is the content.

A fifth, oblique option: [ink!'s playground](https://github.com/use-ink/ink-playground/blob/main/ARCHITECTURE.md) runs rust-analyzer in the browser against a pre-extracted crate graph (`change.json`) for hover types, completions and squiggles, with no compiler at all. That gives the "it feels like my editor" layer cheaply, and Bower can emit the crate graph per step because it has the tree. [evcxr-wasm](https://github.com/JJJHolscher/evcxr-wasm) and the [Rhai playground](https://github.com/rhaiscript/playground) are smaller variants: the first compiles notebook cells to wasm with wasm-pack, the second embeds a Rust-hosted scripting language so the REPL is Rhai, not Rust.

## Techniques mapped onto Bower

Nobody in the lists above can do this: at every step Bower knows the whole tree, knows what the step claims (`expect`), and has already recorded what the toolchain said. That makes a progressive ladder available where each rung is honest and the lower rungs cost nothing at read time.

1. **Recorded replay (free).** A "run" control that prints the EPIC-11 captured diagnostics for that step into a terminal pane. Deterministic replay means the recording *is* the output. Label it as recorded. It works on `file://`, in an epub with script, and everywhere §17's "picture is the embed" posture cares about.
2. **Time axis (cheap).** The scrubber (EPIC-15) plus Magic Move between consecutive step trees, with the directive's ranges as the focus region. `diff::lines` (Myers) is already in the EPIC; token-level diff is a front-end concern on top of it.
3. **Live tests (moderate, CI-paid).** Per-step `wasm32-wasip1` test binaries, deduplicated by tree hash so unchanged crates do not re-ship, probably only for steps whose expectation is a failure or a flip. Size is the risk: a libtest binary with std is a few hundred KB to a couple of MB. Decide the budget before the first chapter.
4. **Live library (A2).** The chapter-end WIT world via jco, or wasm-bindgen exports, with a small JS console. Readers mutate calls, not code.
5. **Editable code (expensive).** Only here does the reader change Rust and recompile. Realistic today only via route A (a playground or Codapi box of your own, pinned to the step's tree) or route B for single-function play cells. Route C in a year or two.

Two notes from the repo:

- The m6 spike's `entropy` / getrandom problem on `wasm32-unknown-unknown` does not apply on `wasm32-wasip1`, which has `random_get`. One more reason to prefer WASI for the test-binary route.
- §15.4's open question 9 (pyodide cannot load PyO3 wheels) is sidestepped entirely by rungs 3 and 4, which is what A2 predicted.

**Recommended first prototype:** rung 3 on `hello-playbook`. One failing-then-passing step, one wasm test binary, browser\_wasi\_shim, a "run tests" button. It is a weekend-sized spike, and it tests the size budget and the `file://` story at the same time.

## Sources

- [Code Hike core features](https://deepwiki.com/code-hike/codehike/3-core-features)
- [shiki-magic-move](https://www.github.com/shikijs/shiki-magic-move) · [How Shiki Magic Move works](https://joyofcode.xyz/how-shiki-magic-move-works)
- [literate-git](https://www.github.com/bennorth/literate-git) · [git-tutor](https://github.com/lesnitsky/git-tutor)
- [Announcing TutorialKit](https://blog.stackblitz.com/posts/announcing-tutorialkit/)
- [Learnable Programming](https://worrydream.com/LearnableProgramming) · [Execute Program: why](https://www.executeprogram.com/why-ep)
- [Aquascope](https://www.github.com/cognitive-engineering-lab/aquascope) · [Brown Rust Book](https://rust-book.cs.brown.edu/) · [Profiling Programming Language Learning (arXiv)](https://arxiv.org/abs/2401.01257)
- [In-browser code playgrounds (Codapi)](https://antonz.org/in-browser-code-playgrounds/)
- [rubri: Miri in the browser](https://github.com/lyonsyonii/rubri) · [LiveCodes Rust (wasm)](https://dev.livecodes.io/docs/languages/rust-wasm)
- [rubrc: Rust compiler in the browser](https://github.com/oligamiq/rubrc) · [rust-lang/rust#130899](https://github.com/rust-lang/rust/pull/130899) · [browser\_wasi\_shim](https://github.com/bjorn3/browser_wasi_shim/blob/main/README.md?plain=1)
- [ink-playground architecture (rust-analyzer in wasm)](https://github.com/use-ink/ink-playground/blob/main/ARCHITECTURE.md)
- [evcxr-wasm](https://github.com/JJJHolscher/evcxr-wasm)
- [jco / Component Model JS tooling](https://component-model.bytecodealliance.org/language-support/building-a-simple-component/javascript.html)
- [Rhai playground](https://github.com/rhaiscript/playground)
- Repo: `bower-spec.md` §15, §17; `docs/bower-ideas.md` A2, A3; `docs/EPIC-15_Scrubber.md`; `docs/spikes/figures/m6-wasm-js/README.md`
