// Golden-vector dumper for the REPL page control's client (DECON-05).
//
// Runs bower's own `bower/src/repl.js`, unmodified, against a minimal stand-in
// for the page (only what the script touches) and a stub `Session` module,
// and writes what each scenario leaves on the page to
// `docs/deconstruct/repl/vectors/page-control/client.json`. Never edit the vector
// by hand: change the script, then rerun
//
//     node bower/examples/decon_repl_client.mjs [<vectors-dir>]
//
// The Rust half of the pack's vectors is `cargo run -p bower --example decon_repl`.

import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, "../..");
const vectors = resolve(process.argv[2] ?? join(root, "docs/deconstruct/repl/vectors"));
const client = readFileSync(join(root, "bower/src/repl.js"), "utf8");
const scratch = join(tmpdir(), "bower-decon-repl-client");
rmSync(scratch, { recursive: true, force: true });
mkdirSync(scratch, { recursive: true });

// A stub module shaped like wasm-bindgen's `--target web` output: a default
// init function and a `Session` class. Its replies number each call, so a
// vector shows how many calls a session received, and in what order.
// `boom-hook` panics the way a crate with `console_error_panic_hook` does;
// `boom-bare` the way one without it does; `two-lines` replies over two lines.
const STUB = `
export default async function init() {}
export class Session {
  constructor() { this.calls = 0; globalThis.__sessions.push(this.seen = []); }
  eval(line) {
    this.seen.push(line);
    this.calls += 1;
    if (line === "boom-hook") {
      console.error("panicked at src/session.rs:9:5:\\nboom\\n\\nStack:\\n\\nError\\n    at eval");
      throw new Error("unreachable");
    }
    if (line === "boom-bare") throw new Error("unreachable");
    if (line === "two-lines") return "first\\nsecond";
    return "#" + this.calls + " " + (line === "" ? "(blank)" : line);
  }
}
`;
const stubPath = join(scratch, "session.js");
writeFileSync(stubPath, STUB);
const STUB_URL = pathToFileURL(stubPath).href;
const MISSING_URL = pathToFileURL(join(scratch, "nothing-here.js")).href;

/** Just enough of an element for repl.js. */
class El {
  constructor(tag) {
    Object.assign(this, {
      tag, children: [], dataset: {}, textContent: "", listeners: {}, attrs: {},
      disabled: false, value: "", placeholder: "", scrollTop: 0, scrollHeight: 0,
      id: "", htmlFor: "", type: "", autocomplete: "", spellcheck: true,
    });
  }
  append(...c) { this.children.push(...c); }
  setAttribute(k, v) { this.attrs[k] = v; }
  addEventListener(t, f) { this.listeners[t] = f; }
  querySelector(sel) { return sel === ".bower-repl-log" ? this.log : null; }
}

function page(controls) {
  const head = new El("head");
  const els = controls.map((c) => {
    const el = new El("div");
    el.log = new El("pre");
    el.log.textContent = c.log;
    el.children.push(el.log);
    if (c.module !== undefined) el.dataset.module = c.module;
    if (c.prompt !== undefined) el.dataset.prompt = c.prompt;
    return el;
  });
  globalThis.__sessions = [];
  globalThis.document = {
    baseURI: pathToFileURL(scratch + "/").href,
    head,
    createElement: (tag) => new El(tag),
    getElementById: (id) => head.children.find((c) => c.id === id) ?? null,
    querySelectorAll: (sel) => (sel === ".bower-repl" ? els : []),
  };
  return { head, els };
}

const settle = () => new Promise((r) => setTimeout(r, 50));
let run = 0;

async function scenario(name, controls, submits = [], loads = 1) {
  const { head, els } = page(controls);
  const quiet = console.error;
  console.error = () => {}; // the stub's panic words; repl.js re-reads them
  try {
    for (let i = 0; i < loads; i++) {
      run += 1;
      // A fresh evaluation each time: the script runs once per page load.
      await import(`data:text/javascript,${encodeURIComponent(client)}%0A//${run}`);
      await settle();
    }
    for (const [k, text] of submits) {
      const form = els[k].children.find((c) => c.tag === "form");
      if (!form) continue;
      const input = form.children[0].tag === "label" ? form.children[1] : null;
      input.value = text;
      form.listeners.submit({ preventDefault() {} });
    }
  } finally {
    console.error = quiet;
  }
  return {
    name,
    controls: controls.map((c) => ({
      log: c.log,
      prompt: c.prompt ?? null,
      module: c.module === STUB_URL ? "<a module exporting Session>" : c.module === undefined ? null : "<a module that cannot load>",
    })),
    submits: submits.map(([control, text]) => ({ control, text })),
    page_loads: loads,
    styles_injected: head.children.filter((c) => c.tag === "style").map((s) => s.id),
    after: els.map((el, k) => {
      const form = el.children.find((c) => c.tag === "form");
      const label = form?.children.find((c) => c.tag === "label");
      const input = form?.children.find((c) => c.tag === "input");
      return {
        log: el.log.textContent,
        log_scrolled_to_end: el.log.scrollTop === el.log.scrollHeight,
        prompt_shown: form !== undefined,
        prompt_label: label?.textContent ?? null,
        label_names_input: label !== undefined && label.htmlFor !== "" && label.htmlFor === input.id,
        input: input === undefined ? null : {
          type: input.type,
          autocomplete: input.autocomplete,
          spellcheck: input.spellcheck,
          autocapitalize: input.attrs.autocapitalize,
          aria_label: input.attrs["aria-label"],
          disabled: input.disabled,
          value: input.value,
          placeholder: input.placeholder,
        },
        session_received: globalThis.__sessions[k] ?? null,
      };
    }),
  };
}

const S = STUB_URL;
const data = [
  await scenario("replay-then-prompt",
    [{ log: "> Ada\nHello, Ada!\n>\nHello, world!", prompt: ">", module: S }],
    [[0, "Grace"], [0, ""], [0, "  spaced  "]]),
  await scenario("custom-prompt-empty-transcript",
    [{ log: "", prompt: "hand>", module: S }], [[0, "AS KD"]]),
  await scenario("replay-input-rules",
    [{ log: ">\n> \n>x\n> > nested\n > indented\nreply\n>  two", prompt: ">", module: S }]),
  await scenario("replay-input-rules-custom-prompt",
    [{ log: "hand> AS\n> not input\nhand>\nhand>KD", prompt: "hand>", module: S }]),
  await scenario("no-prompt-attribute-defaults",
    [{ log: "> Ada\n#1 Ada", module: S }], [[0, "Bo"]]),
  await scenario("module-cannot-load",
    [{ log: "> Ada\nHello, Ada!", prompt: ">", module: MISSING_URL }], [[0, "Grace"]]),
  await scenario("multi-line-reply",
    [{ log: "", prompt: ">", module: S }], [[0, "two-lines"], [0, "after"]]),
  await scenario("log-ending-in-newline",
    [{ log: "> Ada\n#1 Ada\n", prompt: ">", module: S }], [[0, "Bo"]]),
  await scenario("panic-during-replay-with-hook",
    [{ log: "> Ada\n#1 Ada\n> boom-hook\nboom\n> later", prompt: ">", module: S }]),
  await scenario("panic-during-replay-without-hook",
    [{ log: "> boom-bare", prompt: ">", module: S }]),
  await scenario("panic-on-submit-with-hook",
    [{ log: "", prompt: ">", module: S }], [[0, "Ada"], [0, "boom-hook"], [0, "after"]]),
  await scenario("panic-on-submit-without-hook",
    [{ log: "", prompt: "hand>", module: S }], [[0, "boom-bare"]]),
  await scenario("two-controls-separate-sessions",
    [{ log: "> a\n#1 a", prompt: ">", module: S }, { log: "", prompt: ">", module: S }],
    [[0, "b"], [1, "c"], [0, "d"]]),
  await scenario("script-loaded-twice-styles-once",
    [{ log: "", prompt: ">", module: S }], [], 2),
];

const out = join(vectors, "page-control", "client.json");
mkdirSync(dirname(out), { recursive: true });
writeFileSync(out, JSON.stringify({ epic: "DECON-05", behavior: "client", data }, null, 2) + "\n");
console.log(`wrote ${relative(process.cwd(), out)}`);
