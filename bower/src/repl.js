// The REPL control (EPIC-25): a prompt over the chapter's own `Session`,
// compiled to wasm. Bower writes this file beside the modules it builds.
//
// The transcript in the page is checked by `bower verify`. This script replays
// its inputs into a fresh `Session`, so the state the reader continues from is
// the state the transcript shows, then adds a prompt under it. Whatever fails
// here — no module on `file://`, no wasm, script off — the transcript stays.

const STYLE = `
.bower-repl { border: 1px solid var(--quote-border, #ccc); border-radius: 4px; margin: 1em 0; }
.bower-repl-log { margin: 0; max-height: 20em; overflow: auto; white-space: pre-wrap; }
.bower-repl form { display: flex; gap: 0.5em; align-items: baseline; padding: 0.4em 0.8em;
  border-top: 1px solid var(--quote-border, #ccc); font-family: var(--mono-font, monospace); }
.bower-repl form:focus-within { outline: 2px solid var(--links, #4183c4); outline-offset: -2px; }
.bower-repl input { flex: 1; min-width: 0; font: inherit; color: inherit;
  background: transparent; border: none; outline: none; }
`;

const PROMPT = ">";

/** The input on `line`, if it is one: `>` alone, or `> ` and the text. */
function inputOf(line) {
  if (line === PROMPT) return "";
  if (line.startsWith(PROMPT + " ")) return line.slice(PROMPT.length + 1);
  return null;
}

function append(log, text) {
  const now = log.textContent;
  log.textContent = now + (now === "" || now.endsWith("\n") ? "" : "\n") + text;
  log.scrollTop = log.scrollHeight;
}

async function mount(el) {
  const log = el.querySelector(".bower-repl-log");
  let session;
  try {
    const mod = await import(new URL(el.dataset.module, document.baseURI).href);
    await mod.default();
    session = new mod.Session();
  } catch {
    return; // The transcript is the control.
  }
  for (const line of log.textContent.split("\n")) {
    const input = inputOf(line);
    if (input !== null) session.eval(input);
  }

  const form = document.createElement("form");
  const label = document.createElement("label");
  label.textContent = PROMPT;
  const input = document.createElement("input");
  input.type = "text";
  input.autocomplete = "off";
  input.spellcheck = false;
  input.setAttribute("autocapitalize", "off");
  input.setAttribute("aria-label", "Type a line and press Enter");
  label.htmlFor = input.id = `bower-repl-${Math.random().toString(36).slice(2)}`;
  form.append(label, input);
  form.addEventListener("submit", (event) => {
    event.preventDefault();
    const text = input.value;
    input.value = "";
    append(log, (text === "" ? PROMPT : `${PROMPT} ${text}`) + "\n" + session.eval(text));
  });
  el.append(form);
}

if (!document.getElementById("bower-repl-style")) {
  const style = document.createElement("style");
  style.id = "bower-repl-style";
  style.textContent = STYLE;
  document.head.append(style);
}
document.querySelectorAll(".bower-repl").forEach(mount);
