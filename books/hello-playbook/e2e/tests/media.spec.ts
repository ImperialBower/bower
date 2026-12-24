// EPIC-26 item 16 — the proof that a recording plays from its heading.
//
// The book is ../media-book, small and the test's own: copied out, given a WAV
// of tones, and published by the bower that `make hello-e2e` just built. The
// sample book's narration is its author's to record, so it is not used here.
import { test, expect, type Page } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import { cpSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import type { AddressInfo } from 'node:net';
import type { Server } from 'node:http';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
// @ts-expect-error — plain JavaScript, no types.
import { serve } from '../serve.mjs';

const here = path.dirname(fileURLToPath(import.meta.url));
const BIN = path.resolve(here, '..', '..', '..', '..', 'target', 'debug');

let work: string;
let server: Server;
let base: string;

/** `seconds` of a quiet tone: 8 kHz, 8-bit, mono. */
function wav(seconds: number): Buffer {
  const rate = 8000;
  const n = rate * seconds;
  const head = Buffer.alloc(44);
  head.write('RIFF', 0);
  head.writeUInt32LE(36 + n, 4);
  head.write('WAVEfmt ', 8);
  head.writeUInt32LE(16, 16);
  head.writeUInt16LE(1, 20);
  head.writeUInt16LE(1, 22);
  head.writeUInt32LE(rate, 24);
  head.writeUInt32LE(rate, 28);
  head.writeUInt16LE(1, 32);
  head.writeUInt16LE(8, 34);
  head.write('data', 36);
  head.writeUInt32LE(n, 40);
  const tone = Buffer.from(Array.from({ length: n }, (_, i) => 128 + Math.round(8 * Math.sin(i / 3))));
  return Buffer.concat([head, tone]);
}

test.beforeAll(async () => {
  work = mkdtempSync(path.join(tmpdir(), 'bower-media-e2e-'));
  const book = path.join(work, 'book');
  cpSync(path.resolve(here, '..', 'media-book'), book, { recursive: true });
  mkdirSync(path.join(book, 'media', 'files'), { recursive: true });
  writeFileSync(path.join(book, 'media', 'files', 'read aloud.wav'), wav(6));
  writeFileSync(path.join(book, 'media', 'files', 'two.wav'), wav(2));
  writeFileSync(path.join(book, 'media', 'files', 'hello.mp4'), 'not a video');
  const site = path.join(work, 'site');
  execFileSync(path.join(BIN, 'bower'), ['--book', book, 'publish', '--target', 'html', '-o', site], {
    env: { ...process.env, PATH: `${BIN}${path.delimiter}${process.env.PATH}` },
    stdio: 'pipe',
  });
  server = await serve(site, 0);
  base = `http://127.0.0.1:${(server.address() as AddressInfo).port}/`;
});

test.afterAll(() => {
  server?.closeAllConnections();
  server?.close();
  if (work) rmSync(work, { recursive: true, force: true });
});

const button = (page: Page, title: string) => page.getByRole('button', { name: `Listen: ${title}` });
const player = (page: Page) => page.getByRole('region', { name: 'Recording' });
const position = (page: Page) => player(page).getByRole('slider', { name: 'Position in this section' });

test('a press on a heading plays that section, and stops where the next one starts', async ({ page }) => {
  const thrown: string[] = [];
  page.on('pageerror', (e) => thrown.push(e.message));
  await page.goto(`${base}one.html`);
  await expect(player(page)).toBeHidden();
  await expect(page.locator('main .bower-play')).toHaveCount(3);
  // In the heading, not in its link; and the heading keeps its id.
  await expect(page.locator('h2#two-seconds-in > button.bower-play')).toHaveCount(1);

  await button(page, 'Two seconds in').click();
  await expect(player(page)).toContainText('Two seconds in');
  await expect(player(page).getByRole('button', { name: 'Pause' })).toBeVisible();
  await expect(page.locator('h2#two-seconds-in')).toHaveClass(/bower-playing/);
  // Two seconds long: it stops itself, at its own end.
  await expect(player(page).getByRole('button', { name: 'Play' })).toBeVisible({ timeout: 10_000 });
  const at = Number(await position(page).inputValue());
  expect(at).toBeGreaterThan(1.9);
  expect(at).toBeLessThan(2.1);
  await expect(page.locator('.bower-playing')).toHaveCount(0);
  expect(thrown).toEqual([]);
});

test('an arrow key on the scrub bar moves the bar, not the book', async ({ page }) => {
  await page.goto(`${base}one.html`);
  await button(page, 'One').click();
  await player(page).getByRole('button', { name: 'Pause' }).click();
  await position(page).focus();
  const before = Number(await position(page).inputValue());
  await page.keyboard.press('ArrowRight');
  await expect.poll(async () => Number(await position(page).inputValue())).toBeGreaterThan(before);
  expect(page.url()).toBe(`${base}one.html`);
});

test('?play puts a section one press away, and never starts by itself', async ({ page }) => {
  await page.goto(`${base}home.html`);
  await expect(page.locator('main')).toContainText('4 of 5 sections');
  await page.getByRole('link', { name: 'Start listening' }).click();
  await expect(page).toHaveURL(`${base}one.html?play#one`);
  // From another page, as from an epub: a new `#` alone would not load it.
  await page.goto(`${base}home.html`);
  await page.goto(`${base}one.html?play#the-last-word`);
  await expect(player(page)).toContainText('The last word');
  await page.waitForTimeout(500);
  expect(Number(await position(page).inputValue())).toBe(0);
  await player(page).getByRole('button', { name: 'Play' }).click();
  await expect.poll(async () => Number(await position(page).inputValue())).toBeGreaterThan(0.2);
});

test('speed and position are kept for this book', async ({ page }) => {
  await page.goto(`${base}one.html`);
  await button(page, 'Two seconds in').click();
  await player(page).getByLabel('Speed').selectOption('0.75');
  await expect.poll(async () => Number(await position(page).inputValue())).toBeGreaterThan(0.4);
  await player(page).getByRole('button', { name: 'Pause' }).click();
  const left = Number(await position(page).inputValue());
  await page.reload();
  await expect(player(page)).toContainText('Two seconds in');
  await expect(player(page).getByLabel('Speed')).toHaveValue('0.75');
  await expect.poll(async () => Math.abs(Number(await position(page).inputValue()) - left)).toBeLessThan(0.2);
  await player(page).getByRole('button', { name: 'Close' }).click();
  await page.reload();
  await expect(player(page)).toBeHidden();
});

test('a chapter in a directory finds its recording', async ({ page }) => {
  await page.goto(`${base}sub/two.html`);
  await button(page, 'Two').click();
  await expect.poll(async () => Number(await position(page).inputValue())).toBeGreaterThan(0.2);
});

test('the print page and the sidebar show no controls', async ({ page }) => {
  await page.goto(`${base}one.html`);
  await expect(button(page, 'One')).toBeVisible();
  await expect(page.locator('nav').filter({ hasText: 'Listen' })).toHaveCount(0);
  // mdBook opens the print dialog as the page loads.
  await page.addInitScript(() => { window.print = () => {}; });
  await page.goto(`${base}print.html`);
  await expect(page.locator('.bower-play, .bower-listen, .bower-video')).toHaveCount(0);
});

test('with script off, the control is a link to the file at its start', async ({ browser }) => {
  const context = await browser.newContext({ javaScriptEnabled: false });
  const page = await context.newPage();
  await page.goto(`${base}one.html`);
  const link = page.locator('h2#two-seconds-in + .bower-listen a');
  await expect(link).toHaveAttribute('href', 'media/files/read%20aloud.wav#t=2,4');
  await context.close();
});
