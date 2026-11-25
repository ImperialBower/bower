// EPIC-25 item 18 — the proof, against the rendered sample book.
//
// bower turns ch08's transcript fence into a `.bower-repl` control: the
// checked transcript, and a module built from the bound step's tree. Served
// over http, repl.js replays the transcript into a fresh `Session` and adds a
// prompt under it. The reader's line goes to the chapter's own `eval`, compiled
// to wasm, and the reply joins the log. Nothing is asked of any other origin.
import { test, expect, type Page } from '@playwright/test';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const BOOK = path.resolve(here, '..', '..', 'book');

const CHAPTER = 'ch08-talk-to-it.html';

/** The transcript `bower verify` checks, as the page prints it. */
const TRANSCRIPT = '> Ada\nHello, Ada!\n>\nHello, world!';

/** Every origin the page asks anything of. */
function origins(page: Page): Set<string> {
  const seen = new Set<string>();
  page.on('request', (r) => seen.add(new URL(r.url()).origin));
  return seen;
}

/** Everything the page said on the console at error level, or threw. */
function errors(page: Page): string[] {
  const said: string[] = [];
  page.on('console', (m) => m.type() === 'error' && said.push(m.text()));
  page.on('pageerror', (e) => said.push(e.message));
  return said;
}

/** The `nth` of `count` controls, once repl.js has mounted its module and added its prompt. */
async function live(page: Page, nth = 0, count = 1) {
  const controls = page.locator('.bower-repl');
  await expect(controls).toHaveCount(count);
  const repl = controls.nth(nth);
  const input = repl.getByRole('textbox', { name: 'Type a line and press Enter' });
  await expect(input).toBeEnabled({ timeout: 30_000 });
  return { log: repl.locator('.bower-repl-log'), input };
}

const LONG = 'Hubert Blaine Wolfeschlegelsteinhausenbergerdorff Sr.';

test('ch08: the transcript replays, and a typed name is answered by the wasm Session, from one origin', async ({ page, baseURL }) => {
  const seen = origins(page);
  const said = errors(page);
  await page.goto(CHAPTER);
  const { log, input } = await live(page);

  // Replaying the transcript adds nothing to it: the page starts where verify left it.
  await expect(log).toHaveText(TRANSCRIPT);

  await input.fill('Grace');
  await input.press('Enter');
  await expect(log).toHaveText(`${TRANSCRIPT}\n> Grace\nHello, Grace!`);
  await expect(input).toHaveValue('');
  await expect(input).toBeFocused();

  // A blank line greets the world, as the transcript says it does.
  await input.press('Enter');
  await expect(log).toHaveText(`${TRANSCRIPT}\n> Grace\nHello, Grace!\n>\nHello, world!`);

  expect(said).toEqual([]);
  expect([...seen]).toEqual([new URL(baseURL!).origin]);
});

test('ch08: from a file, the transcript is the control', async ({ page }) => {
  // No origin, no module: repl.js leaves the checked transcript and adds no prompt.
  await page.goto(pathToFileURL(path.join(BOOK, CHAPTER)).href);
  const repl = page.locator('.bower-repl');
  await expect(repl.locator('.bower-repl-log')).toHaveText(TRANSCRIPT);
  // Give a failed import time to settle before asserting nothing was added.
  await page.waitForLoadState('load');
  await page.waitForTimeout(500);
  await expect(repl.locator('input')).toHaveCount(0);
});

test('ch09: a panic closes its own prompt and says why; the other control on the page still answers', async ({ page }) => {
  const said = errors(page);
  await page.goto('ch09-when-it-breaks.html');
  // Two controls, two steps, two modules: the one that panics, and the fix.
  const panics = await live(page, 0, 2);
  const fixed = await live(page, 1, 2);
  await expect(panics.log).toHaveText('> Ada\nHello, Ada!');

  await panics.input.fill(LONG);
  await panics.input.press('Enter');
  // The panic's own words, kept by console_error_panic_hook, where the reply would be.
  await expect(panics.log).toContainText(`> ${LONG}\n`);
  await expect(panics.log).toContainText('is longer than the 40 this greeter takes');
  await expect(panics.input).toBeDisabled();
  await expect(panics.input).toHaveAttribute('placeholder', /reload the page/);

  // A separate Session in a separate module: the panic did not reach it.
  const before = await fixed.log.textContent();
  await fixed.input.fill(LONG);
  await fixed.input.press('Enter');
  await expect(fixed.log).toHaveText(`${before}\n> ${LONG}\nThat name is 53 characters; the most this greeter takes is 40.`);
  await fixed.input.fill('Grace');
  await fixed.input.press('Enter');
  await expect(fixed.log).toContainText('> Grace\nHello, Grace!');
  await expect(fixed.input).toBeEnabled();

  // The panic's message is the only error the page reports.
  expect(said.length).toBeGreaterThan(0);
  expect(said.every((m) => /longer than the 40|unreachable/.test(m))).toBe(true);
});
