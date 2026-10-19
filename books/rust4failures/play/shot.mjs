// make table-shot (EPIC-19): the still of the table — what paper gets, and
// what the page shows before Deal.
//
// Serves the rendered book (../book, from `make failures-book`), opens the
// prelude, presses Deal on the mounted <pk-table> with the theme's own seed,
// waits for the hero's turn so the cards are on the felt, and screenshots the
// element at 2× — EPIC-18 measured that a 2× raster survives paper at 244 ppi.
// A screenshot is not byte-stable, so check.sh asserts only that it exists.
import { chromium } from '@playwright/test';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { serve } from './serve.mjs';

const here = path.dirname(fileURLToPath(import.meta.url));
const BOOK = path.resolve(here, '..', 'book');
const OUT = path.resolve(here, '..', 'src', 'play', 'table.png');
const PORT = 8720;
const PAGE = `http://127.0.0.1:${PORT}/prelude/ch00a-introduction.html`;

const server = await serve(BOOK, PORT);
const browser = await chromium.launch();
try {
  const page = await browser.newPage({ viewport: { width: 1280, height: 1000 }, deviceScaleFactor: 2 });
  await page.goto(PAGE, { waitUntil: 'networkidle' });
  // mdBook's menu bar is sticky and an element screenshot scrolls the element
  // under it; the bar is page chrome, not the figure.
  await page.addStyleTag({ content: '#menu-bar { display: none !important; }' });
  const table = page.locator('pk-table');
  await table.waitFor({ timeout: 10_000 });
  await table.evaluate(el => el.setAttribute('delay', '0'));
  await table.locator('button[data-act="deal"]').click();
  // The hero's turn (cards dealt, bets in), or a hand the bots folded to us.
  await page.waitForSelector('pk-table[data-phase="WaitingForHuman"], pk-table[data-phase="HandComplete"]', { timeout: 60_000 });
  await table.evaluate(el => el.removeAttribute('delay'));
  await table.screenshot({ path: OUT, animations: 'disabled' });
  const phase = await table.getAttribute('data-phase');
  const badge = await table.locator('.pk-badge').textContent();
  console.log(`shot.mjs: ${path.relative(process.cwd(), OUT)} — ${badge}, at ${phase}, 2×`);
} finally {
  await browser.close();
  server.close();
}
