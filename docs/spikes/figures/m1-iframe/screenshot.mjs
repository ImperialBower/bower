// EPIC-18 M1: the iframe's static form is a screenshot.
//
// Playwright is not a dependency of this repo. Run from a scratch directory
// that has it (`npm i playwright@1 && npx playwright install chromium`), with
// this file copied in — an ES module resolves `playwright` from its own path:
//   node screenshot.mjs <url> <out.png>
import { chromium } from "playwright";
const [url, out] = process.argv.slice(2);
const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1280, height: 900 } });
await page.goto(url, { waitUntil: "networkidle" });
await page.screenshot({ path: out, fullPage: true });
await browser.close();
