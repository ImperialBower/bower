# DECON-04: Module Build

> **How it works.** This epic explains one slice of bower's REPL control,
> working from the code. The excerpts are quoted from commit [`b96cad9`](https://github.com/ImperialBower/bower/commit/b96cad90dccf662e9e5db0f3582e7b6fc571742a), with
> `// …` marking cuts and some calls reflowed onto fewer lines. Links point
> to the files in this repo, with line anchors. The golden vectors under
> `vectors/` are what that code produces.

## In plain words

- For the page to answer the reader, the chapter's program has to exist in
  a form a browser can run.
- Bower does not know how to compile anyone's code. The book's
  configuration gives it one command per repository, `repl_build`, with
  `{out}` standing for "write your files here".
- When bower publishes the HTML, for every step that has a transcript block
  it:
  1. writes that step's files into a fresh directory;
  2. runs the command there;
  3. copies the output into the site under `repl/<repo>/<step number>/`.
- Two details make that usable by the page:
  - The main JavaScript file the build wrote is copied a second time as
    `session.js`, so the page can refer to a fixed name whatever the
    toolchain called it.
  - Bower looks inside that file for a `class Session` and refuses the
    publish if it is missing. A module without a `Session` would make every
    control on the page fall back to plain text without saying why.
- The build happens **per step**, not once for the latest code. The
  transcript was checked against the step it is attached to, and the page
  replays that transcript into the module on load. A module built from a
  later step could answer differently from the printed text above the
  prompt.
- A repository with no `repl_build`: nothing is built, nothing is refused.
  Its controls show their transcripts and no prompt, which is what a reader
  gets with scripts off.
- Epub and PDF never build anything.

## Context

The page control ([DECON-05](DECON-05_Page_Control.md)) runs the chapter's session in the reader's
browser, so the session has to be compiled into a browser module. The tool
does not know how to compile anyone's code. Each repo's configuration supplies
one command, and the tool runs it in each step's tree that has a transcript,
then publishes what the command wrote next to the HTML book.

This epic does **not** cover how the command compiles anything (that belongs
to the book's toolchain), rendering the control ([DECON-05](DECON-05_Page_Control.md)), or the rest of
the publish pipeline.

## Status

| Component | Status |
|---|---|
| `repl_build` repo setting with `{out}` placeholder | Planned |
| One module per bound step, built in that step's tree | Planned |
| Module layout and entry alias | Planned |
| Refusals: failed build, no script module, no `Session` export | Planned |
| Absent setting means transcript only | Planned |

## Goals

- Build **exactly the code the transcript was checked against**: the bound
  step's tree, not the latest one.
- Keep the tool **agnostic** about how a book compiles to the browser.
- Make a broken build **stop the publish**, at the block that needed it.
- Let a book that wants only checked transcripts **skip the browser
  toolchain** entirely.

## Scope

1. **The setting.** A repo may set `repl_build`, a command template. The
   placeholder `{out}` stands for the directory the command must write to.
2. **When.** Only when publishing HTML. The epub and the PDF build nothing.
3. **Which steps.** Every step of that repo that has at least one transcript
   block bound to it, including a block with an empty transcript. Steps are
   built in step order. Several blocks on one step share one module.
4. **How.** For each step, write the complete tree (the repo's scaffolding
   template, if it has one, plus the step's files) into a fresh scratch
   directory. Create a fresh, empty output directory. Run the command with
   `{out}` replaced by that directory's path, in the tree, with the same
   toolchain pin and time limit the step's own commands use.
5. **Layout.** Each step's module is published under
   `repl/<repo>/<seq>/`, where `<seq>` is the step's sequence number padded
   to three digits. Every regular, non-hidden file the command wrote at the
   top level of the output directory is published there under its own name,
   in name order. The **entry**, the first `.js` file in name order whose name
   does not end in `_bg.js`, is published a second time as `session.js` in
   the same directory. The control always loads that name ([SD-08](#sd-08)).
6. **The client script.** If at least one module was built, the control's
   script is published once at `repl/repl.js`, after all the modules.
7. **Refusals.** Each one stops the publish and is reported at the first
   transcript block bound to the failing step.
   - The command fails. The report names the command (with `{out}`
     substituted) and the tail of its output.
   - The command writes no script module.
   - The entry does not export a `Session` constructor.
8. **No setting.** If a repo sets no `repl_build`, nothing is built for it,
   and nothing is refused. Its controls fall back to their transcripts
   ([SD-09](#sd-09)).
9. **Safe paths.** A repo name that is not safe as a path segment is
   refused. A step id never appears in a published path.

## Domain map

| Concept | Required behavior | Vectors |
|---|---|---|
| Bound step | Has one or more transcript blocks | [`module-build/build.json`](vectors/module-build/build.json) (`module_dirs`) |
| Module directory | `repl/<repo>/<seq, 3 digits>` | [`module-build/build.json`](vectors/module-build/build.json) (`module_dirs[].dir`) |
| Published files | Top-level non-hidden outputs, name order, then `session.js` | [`module-build/build.json`](vectors/module-build/build.json) (`result.order`, `result.published`) |
| Entry alias | First non-`_bg` `.js`, also published as `session.js` | [`module-build/build.json`](vectors/module-build/build.json) (`one-step`) |
| Client script | `repl/repl.js`, once, last | [`module-build/build.json`](vectors/module-build/build.json) (`result.order`) |
| Refusals | At the block, with the reason | [`module-build/build.json`](vectors/module-build/build.json) (`result.refused`) |

All vector paths are under `vectors/`. Each case carries `chapter` (the step
holds a `build.sh` stand-in for a real browser toolchain, which writes fixed
files into `$1`), `repo_config`, `module_dirs`, and `result`. In `published`,
each file maps to its content. The client script appears as the placeholder
`<the shipped client script>`, because its content is [DECON-05](DECON-05_Page_Control.md)'s
specification. In refusal messages, the scratch directory appears as
`<work>`.

## Design

```
for each repo with repl_build:
    for each step with ≥1 transcript block, in step order:
        tree  ← fresh dir ← scaffolding + step files
        out   ← fresh empty dir
        run repl_build[{out} := out] in tree        ── fail ─► refuse at block
        files ← top-level non-hidden files of out, by name
        entry ← first *.js not *_bg.js              ── none ─► refuse
        entry exports Session?                      ── no ───► refuse
        publish files under repl/<repo>/<seq>/, then entry again as session.js
if anything was built: publish repl/repl.js
```

**Why per step and not per latest tree.** The transcript was checked against
the bound step ([DECON-03](DECON-03_Transcript_Verification.md)). A module from any other step could answer
differently from the page's own transcript. When the page replays that
transcript on load ([DECON-05](DECON-05_Page_Control.md)), it would then show the reader a session that
contradicts the checked text.

**Why an alias for the entry.** Browser toolchains name their output after
the package. The control is rendered before anyone looks at what the build
wrote, so the page refers to a fixed name.

**Why the setting is optional.** A book can have checked transcripts on
paper and in HTML without installing a browser toolchain. The control then
shows the transcript and no prompt, which is the same fallback a reader gets
when scripts are off.

## How bower does it

Everything is in [`bower/src/repl.rs`](../../../bower/src/repl.rs), on the unit
struct `Repl`. Its constants carry the layout ([SD-08](#sd-08)):

```rust
pub const DIR: &str = "repl";
pub const SCRIPT: &str = include_str!("repl.js");   // the client, baked into the binary
pub const ENTRY: &str = "session.js";
const EXPORT: &str = "class Session";               // what wasm-bindgen writes in the JS glue

pub fn module_dir(repo: &str, step: &PlannedStep) -> String {
    format!("{}/{repo}/{:03}", Self::DIR, step.seq)
}
```

**1. The publish command asks for modules**
([`bower/src/main.rs`](../../../bower/src/main.rs#L1086-L1093)) and hands them
to the mdBook renderer as extra files:

```rust
// The modules the HTML book's REPL controls load (EPIC-25).
let repl_modules = match bower::repl::Repl::modules_for(target, &resolved, cfg, book_root) {
    Ok(modules) => modules,
    Err(e) => { eprintln!("bower: {e}"); return ExitCode::FAILURE; }
};
// …
Target::Html => Box::new(MdBookRenderer { book_root: book_root.to_path_buf(), extra: repl_modules, /* … */ }),
```

`modules_for` ([`repl.rs`](../../../bower/src/repl.rs#L109-L122)) returns
nothing for `Epub` and `Pdf`. For `Html` it builds under the verifier's
scratch directory.

**2. `build` walks the bound steps**
([`repl.rs`](../../../bower/src/repl.rs#L135-L177)). The two `let … else
continue` lines are SD-09: no repo config or no `repl_build` means skip, not
fail.

```rust
for repo in &plan.repos {
    let name = &repo.repo.0;
    let Some(cfg) = config.repos.get(name) else { continue };
    let Some(command) = cfg.repl_build.as_deref() else { continue };
    let steps: Vec<&PlannedStep> =
        repo.steps.iter().filter(|s| !s.repls.is_empty()).collect();
    if steps.is_empty() { continue; }
    Materialize::check_path(name).map_err(|e| e.to_string())?;
    let scaffolding = /* the repo's `template` dir, if any */;
    for step in steps {
        let mut blobs = scaffolding.clone();
        blobs.extend(Materialize::blobs_of(&step.tree));   // the bound step's own files
        let dir = Self::module_dir(name, step);
        let built = Self::build_one(command, &blobs, cfg, work, &dir)
            .map_err(|why| format!("{}: {why}", step.repls[0].loc))?;   // reported at the first block
        out.extend(built);
    }
}
if !out.is_empty() {
    out.push(RenderAsset {
        rel: format!("{}/repl.js", Self::DIR),
        from: AssetSource::Bytes(Self::SCRIPT.as_bytes().to_vec()),
    });
}
```

The filter `!s.repls.is_empty()` counts empty transcripts too. That is why
[ch01a](../../../books/rust4failures/src/1stPerspective/ch01a-scratch.md)'s `command_line_pkio` step gets a module even though verify never runs
it.

**3. `build_one` runs the book's command in the step's tree**
([`repl.rs`](../../../bower/src/repl.rs#L181-L222)). It reuses the verifier's
`Verifier::run_tree`, so the toolchain pin and the time limit are the ones
`check` gets. The `map_err` wrappers are cut to `?` here:

```rust
Materialize::write_tree_to_disk(&tree, blobs)?;
std::fs::create_dir_all(&built)?;
let cmd = command.replace("{out}", &built.display().to_string());
let ran = Verifier::run_tree(
    &tree,
    &work.join("target"),
    blobs,
    &cmd,
    None,
    cfg.toolchain.as_deref(),
    TOOLCHAIN_PROBE,
    false,
    cfg.timeout.unwrap_or(DEFAULT_TIMEOUT),
)?;
if !ran.check.success {
    let tail: Vec<&str> = ran.check.output.lines().rev().take(12).collect();
    // …
    return Err(format!("repl_build `{cmd}` failed in the bound step's tree:\n    {}", /* tail */));
}
Self::collect(&built, dir)
```

For rust4failures, `command` is the `repl_build` from
[`books/rust4failures/bower.toml`](../../../books/rust4failures/bower.toml#L36-L40):

```toml
repl_build = "wasm-pack build --target web --no-typescript --no-pack --out-dir {out} -- --features wasm"
```

`-- --features wasm` turns on the `cfg_attr(feature = "wasm", …)` lines in
`session.rs` ([DECON-01](DECON-01_Session_Seam.md)). `--target web` makes wasm-pack emit an ES module
with a default `init()` export, which is what the client calls ([DECON-05](DECON-05_Page_Control.md)).

**4. `collect` picks the entry and checks the export**
([`repl.rs`](../../../bower/src/repl.rs#L226-L264)):

```rust
files.sort();
let entry = files.iter()
    .find(|p| p.extension().is_some_and(|x| x == "js") && !p.to_string_lossy().ends_with("_bg.js"))
    .ok_or("repl_build wrote no JS module into {out}")?
    .clone();
let glue = std::fs::read_to_string(&entry)?;
if !glue.contains(Self::EXPORT) {
    return Err(format!("the module repl_build wrote ({}) does not export `Session`", entry.display()));
}
// every non-hidden file under `dir`, then the entry again as `session.js`
```

The export check is a substring search of the generated glue for
`class Session`. wasm-pack names its output after the crate, so for rust4failures
the entry should be `rust4failures.js`, published again as `session.js`. I
inferred that name from wasm-pack's convention and did not observe it in a
build. The
`_bg.js` exclusion skips wasm-bindgen's other glue file when a target emits
one.

## Perspectives

| Perspective | May | Must not | Boundary invariant |
|---|---|---|---|
| Book operator | Choose the build command, toolchain and time limit | Make the tool generate binding code; build from a step other than the bound one | The page's module is always the bound step's code |
| Author | Supply the session and its browser export as book content | Name a published path | Published paths derive from the repo and the step number only |
| Reader | N/A for this slice | | |
| Verifier | N/A for this slice | | |
| Performant *(lens)* | | | One full build per bound step, with no reuse between steps whose trees are identical. Informative ([SD-01](MANIFEST.md#spec-decisions-index)) |

## Work Items

### Phase 0: The setting

- [ ] **0a.** Read `repl_build`. With it absent, nothing is built (pass
  `no-repl-build`). With no bound step, nothing is built (pass
  `no-repl-block`).

### Phase 1: One step

- [ ] **1a.** Write the tree, run the command with `{out}`, and collect the
  files with the entry alias. Pass `one-step`.
- [ ] **1b.** Refusals: pass `build-fails`, `no-js-module`, and
  `no-session-export`.

### Phase 2: Several

- [ ] **2a.** One module per step, shared by that step's blocks. Pass
  `two-blocks-one-step` and `two-bound-steps`.
- [ ] **2b.** Publish the client script once, last.

## Test Plan

- **Given** a step whose build writes `m.js`, `m_bg.js`, `m_bg.wasm`, and
  `.gitignore`, **then** `repl/r/001/` publishes the first three in name
  order, then `session.js` with `m.js`'s content, then `repl/repl.js`, and
  `.gitignore` is skipped (`one-step`).
- **Given** transcripts bound to steps 1 and 3, **then** modules land at
  `repl/r/001` and `repl/r/003`, and the client script appears once
  (`two-bound-steps`).
- **Given** a build that exits nonzero, **then** the publish is refused at
  the block's location, quoting the command and the tail of its output
  (`build-fails`).
- **Given** a build whose only script does not define `Session`, **then**
  the publish is refused (`no-session-export`).
- **Given** no `repl_build`, **then** nothing is built and nothing is
  refused (`no-repl-build`).

## Not specified (implementer's choice)

- How the export check is made. The original searches the entry's text for a
  class declaration named `Session`. Loading the module, or any other method,
  is fine if it accepts and refuses the same cases.
- Where scratch trees and output directories live, and whether they are kept
  between runs.
- Whether builds run in parallel.
- How many lines of a failed build's output the report quotes.

## Spec decisions

> <a id="sd-08"></a>**Spec decision SD-08:** Is the published layout (`repl/<repo>/<seq>/`,
> `session.js`, `repl/repl.js`) normative? **Options:** pin / relax to "one
> addressable module per bound step". **Chosen:** pin. The layout also
> appears in the rendered HTML ([DECON-05](DECON-05_Page_Control.md)). Published books already link to
> these paths, so a rebuild that wants to replace the original has to keep
> them. A rebuild that changes the layout must change both [`build.json`](vectors/module-build/build.json) and
> [`render.json`](vectors/page-control/render.json) together and record the change as a deviation.

> <a id="sd-09"></a>**Spec decision SD-09:** What happens when the HTML book has transcript
> blocks but the repo sets no `repl_build`? **Options:** refuse the publish /
> render transcripts only. **Chosen:** render transcripts only, as the
> original does. The source repo's own design document proposed refusing,
> but the implementation changed that to the fallback. This is pinned by
> `no-repl-build`.

## Verification

Any implementation must reproduce [`vectors/module-build/build.json`](vectors/module-build/build.json):

1. For every case, `module_dirs` is deep-equal.
2. For every successful case, `order` and `published` are deep-equal. The
   client script entry is the [DECON-05](DECON-05_Page_Control.md) script.
3. For every refused case, the build is refused at the same location. The
   message names the cause: a failed command, no module, or no `Session`.
   The message wording is informative, as in [SD-03](DECON-02_Transcript_Block.md#sd-03).

## Dependencies

**Builds on:** [DECON-01](DECON-01_Session_Seam.md) (the `Session` export), [DECON-02](DECON-02_Transcript_Block.md) (which steps have
transcripts). **Blocks:** [DECON-05](DECON-05_Page_Control.md) (the module the control loads).

## Code references

At [`b96cad9`](https://github.com/ImperialBower/bower/commit/b96cad90dccf662e9e5db0f3582e7b6fc571742a):

- `RepoConfig::repl_build`: [`bower/src/config.rs`](../../../bower/src/config.rs#L90-L94).
  The rust4failures value: [`books/rust4failures/bower.toml`](../../../books/rust4failures/bower.toml#L36-L40).
- Constants and `module_dir`: [`bower/src/repl.rs`](../../../bower/src/repl.rs#L25-L44).
- `modules_for` (HTML only): [`repl.rs`](../../../bower/src/repl.rs#L102-L122). The caller:
  [`bower/src/main.rs`](../../../bower/src/main.rs#L1086-L1102).
- `build`: [`repl.rs`](../../../bower/src/repl.rs#L124-L177).
- `build_one`: [`repl.rs`](../../../bower/src/repl.rs#L179-L222).
- `collect`: [`repl.rs`](../../../bower/src/repl.rs#L224-L264).
- `Verifier::run_tree`, which is shared with the verifier: [`bower/src/verify.rs`](../../../bower/src/verify.rs#L649).
- Tests: [`repl.rs`](../../../bower/src/repl.rs#L302-L488).
- Design history: [`docs/EPIC-25_Repl.md`](../../EPIC-25_Repl.md), corrigenda 5 and 6. The design
  had one module per tree hash and a hard failure when `repl_build` is
  missing. As built, there is one module per step, and a missing setting
  falls back to the transcript.
