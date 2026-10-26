// EPIC-21 Phase 4a — the proof, against the rendered book.
//
// bower turns each ```bowery block into a <bowery-table> holding its checked
// config and a still. Served over http, the still becomes the table: the
// prelude replays The Hand, strictly, from the first event to the record's
// river, and "Why Rust" replays it again, lets the reader take Daniel
// Negreanu's seat and call, and deals the river the record dealt. Nothing is
// asked of any other origin. From a file, the still is what the reader gets.
import { test, expect, type Page } from '@playwright/test';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const BOOK = path.resolve(here, '..', '..', 'book');
const PRELUDE = 'prelude/ch00a-introduction.html';
const WHY_RUST = 'prelude/ch00c-why_rust.html';

/** Every origin the page asks anything of. */
function origins(page: Page): Set<string> {
  const seen = new Set<string>();
  page.on('request', (r) => seen.add(new URL(r.url()).origin));
  return seen;
}

/** The table is live: the element drew its own SVG in its shadow root. */
async function live(page: Page) {
  const table = page.locator('bowery-table');
  await expect(table).toHaveCount(1);
  await table.scrollIntoViewIfNeeded();
  await page.waitForFunction(() => !!document.querySelector('bowery-table')?.shadowRoot?.querySelector('svg'), null, {
    timeout: 30_000,
  });
  return table;
}

/** The board's cards, as the live SVG shows them. */
async function board(page: Page): Promise<string[]> {
  return page.evaluate(() => {
    const svg = document.querySelector('bowery-table')!.shadowRoot!.querySelector('svg')!;
    return [...svg.querySelectorAll('g.board [data-card]')].map((c) => (c as SVGGElement).dataset.card!);
  });
}

/** The seat the live SVG marks to act, or null. */
async function toAct(page: Page): Promise<string | null> {
  return page.evaluate(() => {
    const svg = document.querySelector('bowery-table')!.shadowRoot!.querySelector('svg')!;
    return (svg.querySelector('g.seat.to-act') as SVGGElement | null)?.dataset.seat ?? null;
  });
}

test('the prelude: The Hand replays from the first event to the river, and cannot be changed, from one origin', async ({ page, baseURL }) => {
  const seen = origins(page);
  await page.goto(PRELUDE);
  const table = await live(page);
  const bar = table.locator('.bar');

  // A strict replay opens at the start: no cards on the board.
  expect(await board(page)).toHaveLength(0);
  await bar.getByRole('button', { name: 'last' }).click();
  expect(await board(page)).toEqual(['9♣', '6♦', '5♥', '5♠', '8♠']);

  // Nothing to take over and nothing to act on: the hand already happened.
  await expect(bar.getByRole('button', { name: 'Take this seat' })).toHaveCount(0);
  await expect(bar.getByRole('button', { name: /^(Check|Call|Fold)/ })).toHaveCount(0);

  expect([...seen]).toEqual([new URL(baseURL!).origin]);
});

test('Why Rust: The Hand steps from the flop to the turn, the reader takes seat 4, calls, and the river is 8♠', async ({ page, baseURL }) => {
  const seen = origins(page);
  await page.goto(WHY_RUST);
  const table = await live(page);
  const bar = table.locator('.bar');

  // `start: flop`: the table opens with three cards out.
  expect(await board(page)).toHaveLength(3);

  // On the record to the turn, until Hansen has bet and Negreanu is to act.
  for (let step = 0; step < 40; step += 1) {
    if ((await board(page)).length === 4 && (await toAct(page)) === '4') break;
    await bar.getByRole('button', { name: 'next' }).click();
  }
  expect(await board(page)).toHaveLength(4);
  expect(await toAct(page)).toBe('4');

  await bar.locator('select').selectOption('4');
  await bar.getByRole('button', { name: 'Take this seat' }).click();
  await bar.getByRole('button', { name: /^Call/ }).click();

  // The river comes by itself or on ▶; either way it is the record's card.
  await expect.poll(async () => {
    const next = bar.getByRole('button', { name: 'next' });
    if ((await board(page)).length < 5 && (await next.count())) await next.click({ timeout: 2_000 }).catch(() => {});
    return board(page);
  }, { timeout: 30_000, intervals: [250] }).toHaveLength(5);
  expect((await board(page))[4]).toBe('8♠');

  expect([...seen]).toEqual([new URL(baseURL!).origin]);
});

test('file://: the module is refused and each table keeps its still', async ({ browser }) => {
  const ctx = await browser.newContext();
  const page = await ctx.newPage();
  for (const chapter of [PRELUDE, WHY_RUST]) {
    await page.goto('file://' + path.join(BOOK, chapter));
    const table = page.locator('bowery-table');
    await expect(table).toHaveCount(1);
    await expect(table.locator(':scope > svg[role="img"]')).toHaveCount(1);
  }
  await ctx.close();
});
