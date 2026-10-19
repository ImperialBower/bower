// EPIC-19 Phase 5 — the proof, against the rendered book.
//
// The picture is the embed: served over http with script on, the prelude's
// still of the table becomes the table (one origin, a hand to its end, the
// badge naming the pinned tag); script off or from a file, the picture and
// its link are what the reader gets.
import { test, expect } from '@playwright/test';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const BOOK = path.resolve(here, '..', '..', 'book');
const PAGE = 'prelude/ch00a-introduction.html';
const LIVE_SITE = 'https://imperialbower.github.io/pkarena0-web/';
const lockTag = /^tag *= *"([^"]+)"/m.exec(readFileSync(path.join(here, '..', 'pkarena.lock'), 'utf8'))![1];

test('served: the picture becomes the table, a hand plays out, and nothing leaves the origin', async ({ page, baseURL }) => {
  const origins = new Set<string>();
  page.on('request', r => origins.add(new URL(r.url()).origin));

  await page.goto(PAGE);
  const table = page.locator('pk-table');
  await expect(table).toHaveCount(1);
  await expect(table.locator('img[src*="play/table.png"]')).toHaveCount(1); // rule 3: the picture stays inside
  await expect(table).toHaveAttribute('data-phase', 'idle'); // rule 2: nothing loaded before Deal

  await page.evaluate(() => {
    (window as any).__over = 0;
    document.addEventListener('pk-table:hand-over', () => { (window as any).__over++; });
  });
  await table.evaluate(el => el.setAttribute('delay', '0'));
  await table.locator('button[data-act="deal"]').click();

  await expect(table.locator('.pk-badge')).toHaveText(`pkarena0-web ${lockTag}`); // rule 8
  await expect(table).toHaveAttribute('data-phase', /BotsActing|WaitingForHuman|HandComplete|SessionOver/);

  // Our turn: check or call when offered, else the first action — never Raise.
  await expect.poll(async () => {
    if ((await table.getAttribute('data-phase')) === 'WaitingForHuman') {
      const row = table.locator('button[data-act]');
      const safe = row.filter({ hasText: /^(check|call)/i });
      const btn = (await safe.count()) ? safe.first() : row.first();
      await btn.click({ timeout: 2_000 }).catch(() => {});
    }
    return page.evaluate(() => (window as any).__over as number);
  }, { timeout: 90_000, intervals: [100] }).toBeGreaterThan(0);

  expect([...origins]).toEqual([new URL(baseURL!).origin]); // rule 4
});

test('script off: the picture and its link, and no table', async ({ browser, baseURL }) => {
  const ctx = await browser.newContext({ javaScriptEnabled: false, baseURL });
  const page = await ctx.newPage();
  await page.goto(PAGE);
  await expect(page.locator('pk-table')).toHaveCount(0);
  await expect(page.locator('img[src*="play/table.png"]')).toHaveCount(1);
  await expect(page.locator(`a[href="${LIVE_SITE}"]`).first()).toBeVisible();
  await ctx.close();
});

test('file://: the import is refused and the picture stays', async ({ browser }) => {
  const ctx = await browser.newContext();
  const page = await ctx.newPage();
  await page.goto('file://' + path.join(BOOK, PAGE));
  await expect(page.locator('img[src*="play/table.png"]')).toHaveCount(1);
  await expect(page.locator('pk-table')).toHaveCount(0); // the upgrade gave the picture back
  await expect(page.locator(`a[href="${LIVE_SITE}"]`).first()).toBeVisible();
  await ctx.close();
});
