# DECON-05: Page Control

> **How it works.** This epic explains one slice of bower's REPL control,
> working from the code. The excerpts are quoted from commit [`b96cad9`](https://github.com/ImperialBower/bower/commit/b96cad90dccf662e9e5db0f3582e7b6fc571742a), with
> `// …` marking cuts and some calls reflowed onto fewer lines. Links point
> to the files in this repo, with line anchors. The golden vectors under
> `vectors/` are what that code produces.

## In plain words

- This is the part the reader sees.
- **Rust side: rendering.** Bower replaces the transcript's fenced block
  with:
  - for HTML, a `<div class="bower-repl">` that says which module to load
    and which prompt to show, holding a `<pre>` with the transcript text,
    plus one `<script>` tag per chapter that loads bower's client;
  - for epub and PDF, a plain text listing;
  - either way, a caption with the commands a reader types to run it: the
    checkout for the step, then the transcript's command.
- **JavaScript side: in the browser.** The client finds each
  `<div class="bower-repl">` and, for each one:
  1. loads the module and creates a `Session`;
  2. **replays** the transcript: reads the log, picks out the input lines
     by the prompt, feeds each one to the session, and ignores the replies.
     The session is now in the state the printed text shows;
  3. adds a prompt under the log;
  4. on Enter, echoes the line with the prompt in front, asks the session
     for a reply, and appends both.
- **When something goes wrong**, the control gives up on its own and says
  so where the reader is looking:
  - the module cannot load: the transcript stays, and no prompt appears;
  - the session crashes during replay: a note says so, and no prompt
    appears;
  - the session crashes on a line the reader typed: the crash message is
    appended, and the input box is disabled with a hint to reload.
- Each control has its own session. A crash in one does not touch another
  on the same page.

## Context

This is the part the reader sees. In the HTML book, a transcript block
becomes a **control**: the checked transcript, with a prompt under it that the
chapter's own session answers in the browser. On paper (epub, PDF) the same
block prints as a text listing. If the control cannot come to life (scripts
off, the module missing, the page opened from disk), the transcript is all
that shows.

For rust4failures chapter 1a the transcript is empty and the prompt is
`hand>`, so the HTML page shows an empty log and a `hand>` prompt. Paper
shows an empty listing.

This epic does **not** cover the rest of chapter rendering (step headers,
other blocks, footnotes), the book theme, or the module's contents ([DECON-01](DECON-01_Session_Seam.md),
[DECON-04](DECON-04_Module_Build.md)).

## Status

| Component | Status |
|---|---|
| HTML markup in place of the fence | Planned |
| Paper listing in place of the fence | Planned |
| Client: load, replay, prompt | Planned |
| Client: submission, echo, multi-line replies | Planned |
| Client: failure handling | Planned |
| Fallbacks | Planned |

## Goals

- Give the reader a **prompt the chapter's own code answers**, starting from
  the **state the checked transcript shows**.
- Keep **paper honest**: it prints the same checked transcript.
- **Degrade to the transcript** whenever the live part cannot run.
- Keep each control **independent**: its own session, and a failure that
  closes only that control.

## Scope

### Rendering

1. **What is replaced.** The directive, any blank lines after it, and the
   whole fence up to its matching close. A fence closes only at a fence line
   at least as long as the opening one, so a shorter fence line inside is
   transcript text.
2. **Caption.** Every target first gets a caption naming the commands a
   reader types to see the session for themselves, each as
   `` $> `<command>` `` inside one `<span class="step-output">`:
   - when the repo has a checkout command (a repo with a remote does), first
     that command for the bound step's tag, `git checkout <tag>`, then a
     Markdown hard break (`\` at the end of the line);
   - then the transcript's own command.
3. **HTML.** After the caption and a blank line:
   - `<div class="bower-repl" data-module="<up>repl/<repo>/<seq>/session.js" data-prompt="<prompt>">`
   - `<pre class="bower-repl-log"><transcript lines joined by newlines></pre>`
   - `</div>`
   - on the **first control in the chapter only**:
     `<script type="module" src="<up>repl/repl.js"></script>`

   `<up>` is `../` once for each directory the chapter sits below the book's
   source root. The prompt and the transcript are HTML-escaped (`&`, `<`,
   `>`, `"`). No blank line appears inside the markup, so a Markdown renderer
   passes it through as a single HTML block.
4. **Paper.** After the caption and a blank line, a text-fenced listing of
   the transcript lines exactly as written. An empty transcript gives an
   empty listing ([SD-11](#sd-11)). The fence must be one the transcript cannot close
   ([SD-10](#sd-10)).

### The client (one script per page)

5. **Style.** Add the control's stylesheet once per page, identified so a
   second load does not add it again.
6. **Load.** For each control, load its module (the path is relative to the
   page), run its default initializer, and create a new `Session`. If any of
   that fails, stop. The transcript stays and there is no prompt.
7. **Replay.** Feed each input line of the log, read with [DECON-02](DECON-02_Transcript_Block.md)'s
   input-marking rule and the control's prompt (default `>`), to the session,
   in order. Discard the replies. Replay only rebuilds the session's state to
   match what the page shows.
8. **Replay failure.** If evaluation fails during replay, append
   `(the page could not replay this session: <words>)` to the log, and add no
   prompt.
9. **Prompt.** Add a form under the log: a label showing the prompt, tied to
   a text input with autocomplete, spellcheck and auto-capitalization off and
   the accessible name `Type a line and press Enter`.
10. **Submit.** On Enter, ignore the submission if the input is disabled.
    Otherwise take the input's text exactly as typed (untrimmed), clear the
    input, and evaluate the text. The echo is the prompt alone for empty text,
    or the prompt, a space, and the text. On success, append the echo, a
    newline, and the reply (the reply may span several lines).
11. **Failure on submit.** If evaluation fails, append the echo, a newline,
    and the failure's words. Then disable the input, clear it, and set its
    placeholder to `the session has stopped; reload the page to start
    again`.
12. **Failure words.** Whatever the module wrote to the error console during
    that evaluation, cut at the first blank line followed by `Stack:` and
    trimmed. If it wrote nothing, `panicked: <the exception's message>`
    ([SD-13](#sd-13)).
13. **Appending.** Text joins the log on a new line. No separator is added
    when the log is empty or already ends with a newline. The log then
    scrolls to its end.
14. **Independence.** Each control has its own session. Failure in one does
    not affect another.

### Fallbacks

15. With scripts off, with the module missing (a plain Markdown-renderer
    build, or the page opened from disk), or when `repl_build` is not set
    ([DECON-04](DECON-04_Module_Build.md)), the control is its transcript: the escaped log, and no prompt.

## Domain map

| Concept | Required behavior | Vectors |
|---|---|---|
| HTML control | Markup, escaping, relative paths, script once per chapter | [`page-control/render.json`](vectors/page-control/render.json) (`rendered.html`) |
| Paper listing | Caption plus text listing | [`page-control/render.json`](vectors/page-control/render.json) (`rendered.epub`, `rendered.pdf`) |
| Replay | Inputs only, by prompt, into a fresh session | [`page-control/client.json`](vectors/page-control/client.json) (`replay-input-rules*`, `session_received`) |
| Prompt form | Label, input attributes | [`page-control/client.json`](vectors/page-control/client.json) (`after[].input`, `prompt_label`, `label_names_input`) |
| Echo and reply | Prompt-only echo for empty input; untrimmed text | [`page-control/client.json`](vectors/page-control/client.json) (`replay-then-prompt`) |
| Append | Newline rule, scroll to end | [`page-control/client.json`](vectors/page-control/client.json) (`log-ending-in-newline`, `log_scrolled_to_end`) |
| Failure | Replay note; submit closes the prompt | [`page-control/client.json`](vectors/page-control/client.json) (`panic-*`) |
| Fallback | No module, no prompt, transcript kept | [`page-control/client.json`](vectors/page-control/client.json) (`module-cannot-load`) |
| Independence | Separate sessions | [`page-control/client.json`](vectors/page-control/client.json) (`two-controls-separate-sessions`) |

All vector paths are under `vectors/`. [`render.json`](vectors/page-control/render.json) cases carry
`chapter_path`, `chapter` (the book text), `links` (the repo's link
templates, `null` for none), and the rendered Markdown per target. [`client.json`](vectors/page-control/client.json) cases carry the controls as rendered (`log` as the page
text, `prompt`, and a description of `module`), the `submits` in order
(`control` index, `text`), the number of `page_loads`, and the result:
`styles_injected` (ids) and, per control, the final `log`, whether a prompt
is shown, the label, the input's attributes and state, and
`session_received`, which lists every line the session was given in order,
replay included.

The client vectors use a **stub session**. It replies `#<n> <line>`, where
`n` counts that session's calls and an empty line shows as `(blank)`. The
line `two-lines` gets a two-line reply. The line `boom-hook` writes
`panicked at src/session.rs:9:5:\nboom\n\nStack:\n\nError\n    at eval` to the
error console and then throws `unreachable`. The line `boom-bare` only
throws `unreachable`. The page is a minimal stand-in that holds only what the
client touches.

## Design

```
page load
  └─ style once
  └─ for each control:
       load module ──fail──► (transcript only)
       new Session
       for line in log: if input_of(line, prompt) ≠ none: eval ──fail──► append replay note; stop
       add prompt form
       on submit(text):
           eval(text) ──ok──► append "<echo>\n<reply>"
                     └fail─► append "<echo>\n<words>"; disable
```

**Why replay on load.** The transcript is a checked fact about the session's
state after those inputs. Replaying it puts the live session in that state,
so the reader continues the conversation the page shows instead of starting
a different one under it.

**Why a failure closes the control.** A crash in a compiled browser module
can leave it in a state that nothing should call again. Saying what happened
where the reader is looking, and closing the prompt, is more honest than
replies that might be corrupted.

**Why the script appears once per chapter.** Every control on the page is
mounted by one load. A second load would mount every control again ([SD-12](#sd-12)).

## How bower does it

Rendering runs on the Rust side, in the mdBook preprocessor and in `bower
publish`. Bringing the control to life runs on the JavaScript side, in the
reader's browser.

### Rust: replacing the fence

The chapter rewriter tries a REPL block first, at each directive
([`bower/src/render.rs`](../../../bower/src/render.rs#L78-L86)):

```rust
// A REPL block (EPIC-25) or a block-form exercise replaces its fence.
let entry = exercises.get(&directive_line);
let repl = repls.push(&mut out, &lines, i, directive_line);
if let Some(next) =
    repl.or_else(|| Self::push_block_box(&mut out, entry, forge, target, &lines, i))
{
    i = next;
    continue;
}
```

`ReplAt::push` ([`render.rs`](../../../bower/src/render.rs#L268-L301)) finds
the fence and its true end, emits the control, and remembers that the script
has been placed. That memory is what makes the script appear once per
chapter:

```rust
let (repo, step, cell) = self.by_line.get(&directive_line)?;
let mut j = i;
while j < lines.len() && lines[j].trim().is_empty() { j += 1; }      // blank lines after the directive
let Some(width) = Fence::fence_width(lines.get(j).copied().unwrap_or_default()) else { return Some(i) };
let mut k = j + 1;
while k < lines.len() && Fence::fence_width(lines[k]).is_none_or(|w| w < width) { k += 1; }  // a shorter fence doesn't close
out.push(String::new());
out.extend(Repl::render(self.chapter, repo, step, cell, self.forge.get(repo.as_str()), self.target, !self.script));
out.push(String::new());
self.script = true;
Some(k + 1)
```

`Fence::fence_width` counts leading backticks
([`render.rs`](../../../bower/src/render.rs#L838-L841)). `Repl::render`
([`bower/src/repl.rs`](../../../bower/src/repl.rs#L49-L100)) emits the markup:

```rust
let caption = StepText::output_caption(
    step,
    &CapturedOutput {
        loc: cell.loc.clone(),
        capture: Capture::Run,
        run: Some(cell.command.clone()),
        info: cell.info.clone(),
        lines: Vec::new(),
    },
    links,
);
let mut out = vec![caption, String::new()];
match target {
    Target::Html => {
        let up = "../".repeat(Self::depth(chapter));
        let module = format!("{up}{}/{}", Self::module_dir(repo, step), Self::ENTRY);
        let log: Vec<String> = cell.lines.iter().map(|l| Self::escape(l)).collect();
        // No blank line inside: `CommonMark` ends an HTML block at one.
        out.push(format!(r#"<div class="bower-repl" data-module="{}" data-prompt="{}">"#,
                         Self::escape(&module), Self::escape(&cell.prompt)));
        out.push(format!(r#"<pre class="bower-repl-log">{}</pre>"#, log.join("\n")));
        out.push("</div>".to_string());
        if with_script {
            out.push(format!(r#"<script type="module" src="{up}{}/repl.js"></script>"#, Self::DIR));
        }
    }
    Target::Epub | Target::Pdf => {
        out.push("```text".to_string());          // SD-10: always three backticks
        out.extend(cell.lines.iter().cloned());
        out.push("```".to_string());
    }
}
```

The caption is `StepText::output_caption`
([`render.rs`](../../../bower/src/render.rs#L1126-L1139)). It puts each of
`StepText::output_commands` ([`render.rs`](../../../bower/src/render.rs#L1055-L1075))
after a `$>` prompt: the checkout for the step's tag when the repo has a
checkout template, then the transcript's command. A recorded `output="run"`
block shows the same commands, but inside its fence instead of above it:

```rust
let prompts: Vec<String> = Self::output_commands(step, output, links)
    .into_iter()
    .map(|cmd| format!("$> `{cmd}`"))
    .collect();
format!(
    "<span class=\"step-output\">{}</span>",
    prompts.join("\\\n")
)
```

That is where the two-line caption in [`render.json`](vectors/page-control/render.json) case
`checkout-in-caption` comes from. `depth` counts `/` in the chapter path
below `src/` ([`repl.rs`](../../../bower/src/repl.rs#L285-L291)). For
[`src/1stPerspective/ch01a-scratch.md`](../../../books/rust4failures/src/1stPerspective/ch01a-scratch.md) it is 1, so [ch01a](../../../books/rust4failures/src/1stPerspective/ch01a-scratch.md)'s control loads
`../repl/rust4failures/005/session.js` and `../repl/repl.js` (step 005 is
`command_line_pkio` in the lock).

### JavaScript: the client

[`bower/src/repl.js`](../../../bower/src/repl.js) is embedded into the binary
with `include_str!` and published as `repl/repl.js` ([DECON-04](DECON-04_Module_Build.md)). At the bottom
of the file, it adds its stylesheet once and mounts every control
([`repl.js`](../../../bower/src/repl.js#L122-L128)):

```js
if (!document.getElementById("bower-repl-style")) {
  const style = document.createElement("style");
  style.id = "bower-repl-style";
  style.textContent = STYLE;
  document.head.append(style);
}
document.querySelectorAll(".bower-repl").forEach(mount);
```

`mount` ([`repl.js`](../../../bower/src/repl.js#L71-L120)) loads the module,
replays, then builds the form:

```js
async function mount(el) {
  const log = el.querySelector(".bower-repl-log");
  const prompt = el.dataset.prompt || PROMPT;
  let session;
  try {
    const mod = await import(new URL(el.dataset.module, document.baseURI).href);
    await mod.default();                  // wasm-pack --target web's init()
    session = new mod.Session();
  } catch {
    return; // The transcript is the control.
  }
  for (const line of log.textContent.split("\n")) {
    const text = inputOf(line, prompt);
    if (text === null) continue;
    const said = evaluate(session, text);
    if (said.panic !== undefined) {
      append(log, `(the page could not replay this session: ${said.panic})`);
      return;
    }
  }
  // … build <form><label>{prompt}</label><input …></form>
  form.addEventListener("submit", (event) => {
    event.preventDefault();
    if (input.disabled) return;
    const text = input.value;
    input.value = "";
    const said = evaluate(session, text);
    const echo = text === "" ? prompt : `${prompt} ${text}`;
    if (said.panic === undefined) {
      append(log, echo + "\n" + said.reply);
    } else {
      append(log, `${echo}\n${said.panic}`);
      stop(input);
    }
  });
  el.append(form);
}
```

`log.textContent` is the browser-decoded text of the escaped `<pre>`, so
replay sees the transcript exactly as the author wrote it. `inputOf`
([`repl.js`](../../../bower/src/repl.js#L28-L32)) is a line-for-line port of the
planner's `ReplCell::input_of` ([DECON-02](DECON-02_Transcript_Block.md)):

```js
function inputOf(line, prompt) {
  if (line === prompt) return "";
  if (line.startsWith(prompt + " ")) return line.slice(prompt.length + 1);
  return null;
}
```

`evaluate` ([`repl.js`](../../../bower/src/repl.js#L46-L62)) is where [SD-13](#sd-13)
comes from. A Rust panic in wasm surfaces in JavaScript only as an
`unreachable` exception. The readable message is whatever
`console_error_panic_hook` writes to `console.error`, so `evaluate` captures
`console.error` for the duration of the call:

```js
function evaluate(session, text) {
  const said = [];
  const error = console.error;
  console.error = (...args) => { said.push(args.join(" ")); error.apply(console, args); };
  try {
    return { reply: session.eval(text) };
  } catch (e) {
    const words = said.join("\n").split("\n\nStack:")[0].trim();
    // Without the hook there is only the exception: `unreachable`, for a panic.
    return { panic: words || `panicked: ${(e && e.message) || e}` };
  } finally {
    console.error = error;
  }
}
```

hello-playbook ch09 installs the hook
([`ch09-when-it-breaks.md`](../../../books/hello-playbook/src/ch09-when-it-breaks.md#L34)).
The rust4failures session does not, so a panic there would show
`panicked: unreachable`.

`append` ([`repl.js`](../../../bower/src/repl.js#L34-L38)) handles the newline
rule and scrolls the log. `stop` ([`repl.js`](../../../bower/src/repl.js#L65-L69))
disables the input and sets the reload placeholder.

## Perspectives

| Perspective | May | Must not | Boundary invariant |
|---|---|---|---|
| Reader | Type any line into any control; reload to restart | Alter the checked transcript or the module; run code other than the session; affect another control | What a control shows before input is the checked transcript |
| Author | Choose the prompt the control shows | Make the page show something other than the checked transcript | The page's starting text equals the verified fence |
| Book operator | N/A for this slice ([DECON-04](DECON-04_Module_Build.md) decides whether a module exists) | | |
| Verifier | N/A for this slice | | |
| Flexibility *(lens)* | | | Works as a live prompt in a browser with modules, and as plain text with scripts off, from disk, in epub and in PDF. Informative ([SD-01](MANIFEST.md#spec-decisions-index)) |
| Performant *(lens)* | | | Replay on load is linear in the transcript's inputs and delays the prompt by that much evaluation. Informative ([SD-01](MANIFEST.md#spec-decisions-index)) |

## Work Items

### Phase 0: Rendering

- [ ] **0a.** HTML markup with escaping and depth-relative paths. Pass
  [`render.json`](vectors/page-control/render.json) (`one-control-top-level`, `nested-chapter-escapes`, and
  `custom-prompt-empty-transcript`, all `html`).
- [ ] **0b.** Script once per chapter, and a longer fence holding a shorter
  fence line. Pass `two-controls-script-once` (`html`).
- [ ] **0c.** Paper listing. Pass every `epub` and `pdf` rendering except the
  one [SD-10](#sd-10) marks informative.
- [ ] **0d.** Caption with and without a checkout. Pass `checkout-in-caption`
  and `one-control-top-level` (every target).

### Phase 1: Client

- [ ] **1a.** Load, replay and prompt. Pass `replay-then-prompt`,
  `replay-input-rules`, `replay-input-rules-custom-prompt`, and
  `no-prompt-attribute-defaults`.
- [ ] **1b.** Submit, echo, append. Pass `custom-prompt-empty-transcript`,
  `multi-line-reply`, and `log-ending-in-newline`.
- [ ] **1c.** Failures. Pass the four `panic-*` cases (within [SD-13](#sd-13)).
- [ ] **1d.** Fallback and independence. Pass `module-cannot-load`,
  `two-controls-separate-sessions`, and `script-loaded-twice-styles-once`
  (styles only, [SD-12](#sd-12)).

### Phase 2: In a real browser

- [ ] **2a.** A scripted browser check against a built sample book: type a
  line and see the reply, and two controls keep separate state. The original
  checked this by hand only (see the appendix).

## Test Plan

- **Given** the chapter `src/part/ch.md` and a transcript containing `<Ada>
  & "Bob"`, **then** the HTML has `data-module="../repl/r/001/session.js"`
  and the log holds the escaped text (`nested-chapter-escapes`).
- **Given** `prompt="hand>"` and an empty transcript, **then** the HTML has
  `data-prompt="hand&gt;"` and an empty log. **When** the reader submits
  `AS KD`, **then** the log reads `hand> AS KD` / `#1 AS KD`
  (`custom-prompt-empty-transcript`). This is the rust4failures ch01a shape.
- **Given** a log of `> Ada`, `Hello, Ada!`, `>`, `Hello, world!`, **then**
  the session first receives `Ada` and `""`. **When** the reader submits
  `Grace`, then empty text, then `  spaced  `, **then** the echoes are
  `> Grace`, `>`, and `>   spaced  ` (`replay-then-prompt`).
- **Given** a log line `boom-hook` during replay, **then** the log ends with
  the replay note, there is no prompt, and later inputs are never sent
  (`panic-during-replay-with-hook`).
- **Given** a submission that fails, **then** a later submission is ignored,
  and the input is disabled with the reload placeholder
  (`panic-on-submit-with-hook`).
- **Given** a module that cannot load, **then** the log is unchanged and no
  prompt appears (`module-cannot-load`).

## Not specified (implementer's choice)

- The stylesheet's contents, and the class names of anything the client adds
  under the control.
- How the label is tied to the input (any unique id).
- The client's language and structure. It must be a script the page loads
  once, and it must not depend on any library.
- How the client captures failure words, within [SD-13](#sd-13).

## Spec decisions

> <a id="sd-10"></a>**Spec decision SD-10:** On paper, the original always opens the listing
> with a three-backtick fence. A transcript containing a three-backtick line
> (legal inside a longer fence) then closes the listing early and corrupts
> the rest of the chapter. **Options:** reproduce / fix. **Chosen:** fix. A
> rebuild must choose a fence the transcript cannot close. The `epub` and
> `pdf` outputs of [`render.json`](vectors/page-control/render.json) case `two-controls-script-once` are
> therefore **informative**: they record the defect. All other outputs of
> that case are normative.

> <a id="sd-11"></a>**Spec decision SD-11:** How does paper show an empty transcript?
> **Options:** an empty listing, as the original does / a note saying the
> control is live only in HTML, as the source repo's design document
> proposed. **Chosen:** the empty listing. It is what the original does
> (`custom-prompt-empty-transcript`). Adding a note is a product change, not
> regeneration.

> <a id="sd-12"></a>**Spec decision SD-12:** Is loading the client script twice on one page
> safe? **Options:** must be idempotent / one load per page guaranteed by
> the renderer. **Chosen:** the renderer guarantees one load per chapter
> (rule 3), and that is normative. In the original, a second load adds no
> second stylesheet but mounts every control again.
> `script-loaded-twice-styles-once` is normative only for
> `styles_injected`.

> <a id="sd-13"></a>**Spec decision SD-13:** Are the failure words normative? They depend on
> how the module's toolchain reports a crash: one crash-reporting hook writes to the
> error console in a format that has a `Stack:` section. **Options:** pin /
> relax. **Chosen:** split. The fallback form `panicked: <message>`, the
> replay note's wrapper text, the echo, and the disabled input with its
> placeholder are normative. Extracting words from the error console (the
> `*-with-hook` cases' words) is **informative**. A rebuild must show some
> description of the failure there.

## Verification

Any implementation must reproduce every file under `vectors/page-control/`,
within [SD-10](#sd-10), [SD-12](#sd-12) and [SD-13](#sd-13):

1. [`render.json`](vectors/page-control/render.json): every target's Markdown is identical, except the [SD-10](#sd-10)
   informative outputs. A rebuild instead produces paper listings that the
   transcript cannot close.
2. [`client.json`](vectors/page-control/client.json): for every scenario, `styles_injected` and every control's
   `log`, `prompt_shown`, `prompt_label`, `label_names_input`,
   `log_scrolled_to_end`, `input`, and `session_received` are deep-equal,
   within the SD notes.
3. A scripted browser run against a built sample book answers a typed line
   from the real compiled session.

## Dependencies

**Builds on:** [DECON-02](DECON-02_Transcript_Block.md) (input marking, binding), [DECON-04](DECON-04_Module_Build.md) (module layout).
[DECON-01](DECON-01_Session_Seam.md) and [DECON-03](DECON-03_Transcript_Verification.md) are assumed: a session that meets the contract, and a
checked transcript. **Blocks:** none.

## Code references

At [`b96cad9`](https://github.com/ImperialBower/bower/commit/b96cad90dccf662e9e5db0f3582e7b6fc571742a):

- Where the chapter rewriter dispatches: [`bower/src/render.rs`](../../../bower/src/render.rs#L78-L86).
- `ReplAt`: [`render.rs`](../../../bower/src/render.rs#L238-L302). `Fence::fence_width`:
  [`render.rs`](../../../bower/src/render.rs#L838-L841).
- `Repl::render`, `by_line`, `depth`, `escape`: [`bower/src/repl.rs`](../../../bower/src/repl.rs#L46-L100),
  [`repl.rs`](../../../bower/src/repl.rs#L266-L299).
- `StepText::output_caption` and `StepText::output_commands`: [`render.rs`](../../../bower/src/render.rs#L1126-L1139),
  [`render.rs`](../../../bower/src/render.rs#L1055-L1075).
- The client: [`bower/src/repl.js`](../../../bower/src/repl.js). `inputOf`
  [`L28`](../../../bower/src/repl.js#L28-L32), `append`
  [`L34`](../../../bower/src/repl.js#L34-L38), `evaluate`
  [`L46`](../../../bower/src/repl.js#L46-L62), `stop`
  [`L65`](../../../bower/src/repl.js#L65-L69), `mount`
  [`L71`](../../../bower/src/repl.js#L71-L120), style once and mount all
  [`L122`](../../../bower/src/repl.js#L122-L128).
- Tests: [`repl.rs`](../../../bower/src/repl.rs#L349-L389),
  [`render.rs`](../../../bower/src/render.rs#L2361-L2410),
  [`bower/tests/preprocessor.rs`](../../../bower/tests/preprocessor.rs#L124-L150).
- The rust4failures use: [`ch01a-scratch.md`](../../../books/rust4failures/src/1stPerspective/ch01a-scratch.md#L187-L190).
- Design history: [`docs/EPIC-25_Repl.md`](../../EPIC-25_Repl.md), Design § The page and § Paper, and
  corrigendum 10 (the browser check was done by hand).
