# Appendix: Engineering Constraints

> How the REPL control was built, tested and tuned, as background to the
> code walkthroughs in [DECON-01](DECON-01_Session_Seam.md) to [DECON-05](DECON-05_Page_Control.md).

## In plain words

- This is the "how it was built" background:
  - how the original is layered;
  - which toolchain it needs;
  - which tests exist, and which do not;
  - what the control costs at verify time, at publish time, and on page
    load.
- None of it is a rule a rebuild has to follow. The rules are in the epics.
- Read it to know what the original assumed, so that a rebuild on another
  platform or in another language knows what it has to replace.

## The original's shape

- **Two layers.** A pure planning core (no I/O and no dependencies, checked
  by a `purity` gate) reads the directive, binds the block, splits
  exchanges, and writes the plan text ([DECON-02](DECON-02_Transcript_Block.md)). An outer layer with side
  effects runs programs ([DECON-03](DECON-03_Transcript_Verification.md)), runs builds ([DECON-04](DECON-04_Module_Build.md)), and renders
  ([DECON-05](DECON-05_Page_Control.md)). The REPL control added nothing to the core's dependencies.
- **No feature flag.** The control needs only process spawning and string
  building, so it is always compiled in. The design proposed a flag, but the
  implementation dropped it.
- **One client script, no dependencies.** The in-page client is about 130
  lines of plain ES-module JavaScript, embedded in the tool's binary and
  written next to the modules at publish time.
- **No binding code generated.** The session, its native driver, and its
  browser export attributes are all book content. The tool only runs the
  book's build command.

## Toolchain and platform

- Written in Rust, edition 2024, pinned to compiler 1.99.0 for the tool
  itself. Each book pins its own compiler for its steps (rust4failures uses
  1.98.1, and its `rust-toolchain.toml` step adds the
  `wasm32-unknown-unknown` target).
- The sample books build their browser modules with `wasm-pack build
  --target web --no-typescript [--no-pack] --out-dir {out} -- --features
  wasm`, over `wasm-bindgen` 0.2, which is an optional dependency behind a
  `wasm` feature.
- Process control assumes a Unix-like system. A timed-out program is killed
  together with its whole process group, using the system `kill` command.
- Default time limit per command: 600 seconds, configurable per repo.

## Testing posture

- Unit tests cover the core's binding and splitting, the outer layer's
  rendering and build collection (with a `sh` script standing in for the
  browser toolchain), and the fed-run verdicts (with a `sh` greeter).
- Integration tests render the hello-playbook sample through the Markdown
  preprocessor and count the controls and their module paths.
- The slow lane (`make slow`, run in CI by `slow.yml`) replays the sample
  books and runs the transcript checks against the real compiled programs.
- **No scripted browser test.** The in-page client was checked by hand in a
  real browser on 1 November 2026. The pack's [`client.json`](vectors/page-control/client.json) vectors come from
  running the original script against a minimal stand-in page under Node.
  They cover the script's logic, not a real browser's layout, focus or
  module loading.

## Performance posture

- Verification adds one program run per non-empty transcript per verified
  step. The run shares the step's build cache.
- Publishing HTML adds one full browser build per step that has a bound
  transcript block. Identical trees are not deduplicated (the design proposed
  that, and it was not needed for one sample). Builds run one after another.
- On page load each control replays its transcript before showing the prompt,
  so the cost is linear in the number of inputs.
- No benchmarks exist for this subsystem.

## Known gaps in the original (as of the pinned commit)

- On paper, a transcript containing a three-backtick line breaks the
  listing ([SD-10](DECON-05_Page_Control.md#sd-10)).
- The reply-before-input refusal names `> ` even when a custom prompt is set
  ([SD-03](DECON-02_Transcript_Block.md#sd-03)).
- The plan record does not include the prompt ([SD-04](DECON-02_Transcript_Block.md#sd-04)).
- rust4failures' committed [`bower.lock`](../../../books/rust4failures/bower.lock) places the [ch01a](../../../books/rust4failures/src/1stPerspective/ch01a-scratch.md) REPL block at line
  172. The chapter now has it at line 187. Re-planning that book
  (`make failures-plan`) refreshes the lock.
