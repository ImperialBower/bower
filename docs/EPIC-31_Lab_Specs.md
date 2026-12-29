# EPIC-31: Lab specs — the trainers' browser tests, run against any page (LAB)

> **Moved 28 December 2026.** Both games were moved into
> [`pktoy`](https://github.com/ImperialBower/pktoy). The lab contract is
> `pktoy/tests/leduc/LAB.md`, and the Playwright projects are `leduc-page` and
> `leduc-embedded`. The Kuhn half, still open, is now work in `pktoy`: its
> specs are in `tests/kuhn/`, and it can use Leduc's `lab.ts` by path. The
> text below keeps the old names and paths.

*Names: pkkuhn-web and pkleduc-web were renamed `pktoy-kuhn` and
`pktoy-leduc` on 26 December 2026 (pkdocs
[`theory-book-concept.md`](https://github.com/ImperialBower/pkdocs/blob/main/concepts/theory-book-concept.md)
§ 0). This document cites them by the names they had at the commits it read.*

## Summary

- **Builds:** a `lab` fixture in pkkuhn-web and pkleduc-web. Every spec
  reaches the page through it: where the page is, how its random numbers are
  fixed, and where each part is. A second target, the same trainer inside a
  host page, proves the specs no longer assume the page they were written for.
- **Why:** the theory book must keep the trainers' interactivity
  (`theory-book-concept.md` § 5). The 182 browser tests are the only written
  statement of that interactivity, and they are tied to one page: 110
  `page.goto` calls, 62 and 44 selectors written into the specs, and
  `Math.random` replaced in a call order only that page has.
- **Shape:** `tests/lab.ts` (the fixture and the `Driver` interface),
  `tests/parts.ts` (part name → selector), `LAB_URL` and `LAB_DRIVER` read by
  `playwright.config.ts`, and an `embedded` Playwright project beside the
  existing one.
- **Proves it:** `npx playwright test --list` still reports 135 and 47 per
  project; both projects are green; no `*.spec.ts` holds a selector string or
  a `page.goto`; `git diff` shows `www/` untouched.
- **Status:** Built in pktoy-leduc, 27 December 2026 (§ As built).
  pktoy-kuhn (Phase 2, and its half of 3 to 5) is not started.

---

## Actions

*Checked 25 December 2026 at pkkuhn-web `64c4b2d`, pkleduc-web `eea9582`.*

1. **Phase 0, the baseline.** Run both suites as they are and record the
   result. This EPIC was drafted in a sandbox with no `wasm-pack` and no
   `wasm32` target, so the counts below are from `--list`, not from a run.
2. **Phase 1, pkleduc-web first.** It is the smaller suite and already has the
   verbs (`open`, `dealAs`, `act`, `expectScore`).
3. **Phase 2, pkkuhn-web.** Three times the tests and almost all of the
   `page.goto` calls.
4. **Phases 3–5** add the second target, write the contract down, and say how
   another repository runs the specs.

Open questions 1–4 do not block Phases 0–3.

---

## Context

### What the two suites are today

| | pkkuhn-web 0.3.1 | pkleduc-web 0.2.0 |
|---|---|---|
| Tests (`playwright test --list`) | 135 in 7 files | 47 in 4 files |
| Spec and helper lines | 1,805 | 534 |
| Distinct selectors in `tests/` | 62 | 44 |
| `page.goto` | 110 (109 are `'/'`) | 1, in `helpers.ts` `open` |
| `mockRandom` calls in specs | 52 | 1 direct; the rest go through `dealAs` (28 calls) |
| `waitForTimeout` | 0 | 4 |
| `@playwright/test` | `^1.48.0` | `^1.59.1` |
| CI | `.github/workflows/playwright.yml` | `.github/workflows/test.yml`, job `playwright` |

Both `playwright.config.ts` files are byte-identical: `baseURL:
'http://localhost:8080'`, one `chromium` project, and a `webServer` that runs
`python3 -m http.server 8080` with `cwd` set to `www`.

### What ties a spec to its page

1. **The address.** `page.goto('/')` assumes the trainer is the site root.
2. **Selectors.** Ids and classes are written into the specs: `#btn-deal` 56
   times in pkkuhn-web, then `.btn-bet`, `.btn-check`, `#strategy-wrap`,
   `#cfr-wrap`. Two trainers on one page would both own `#btn-deal`.
3. **Random numbers.** `mockRandom` replaces `Math.random` before the page
   loads (`pkkuhn-web/tests/helpers.ts:26-35`,
   `pkleduc-web/tests/helpers.ts:35-40`). The values are meaningful only in
   the order the page asks for them:
   - Kuhn: the deal (`www/index.html:1330`), then each AI action (`:1266`,
     `:1294`). `DEALS` maps a number to a deal (`helpers.ts:7-14`).
   - Leduc: the deal (`www/index.html:976`), each opponent action (`:1015`),
     and the public card (`:990`). `rand.deal`, `rand.reveal`, `rand.open` and
     `rand.facingBet` compute the numbers (`helpers.ts:10-32`).
4. **Time.** The pages pause on purpose: `AI_THINK_MS = 700`
   (`pkkuhn-web/www/index.html:865`), `THINK_MS = 700`
   (`pkleduc-web/www/index.html:554`), `PACE_MS = 40`
   (`pkleduc-web/www/worker.js:9`). Specs wait on state, except four
   `waitForTimeout` calls that prove nothing happens (`controls.spec.ts:27`,
   `training.spec.ts:44`, `:46`, `:61`), and one test that replaces
   `window.setTimeout` to play fifty hands fast (`game.spec.ts:129-132`).
5. **The whole page.** The phone-fit tests measure
   `document.documentElement.scrollWidth` (`mobile.spec.ts:22-26`,
   `controls.spec.ts:96`). On a book page that also measures the book's own
   chrome.
6. **Browser storage.** The rules panel opens on the first visit only, by a
   `localStorage` key (`pkleduc-web/www/index.html:559`, `:1081-1082`).
7. **The worker's address.** One test breaks training by aborting
   `**/worker.js` (`training.spec.ts:79`).

### What the book's labs will look like

A lab page in the book is several elements sharing one game state
(`theory-book-concept.md` § 5). The nearest thing that exists is
`<bowery-table>`: an open shadow root (`bowery/js/bowery.js:171`), read from
outside by reaching into `shadowRoot` (`bowery/tests/e2e/helpers.ts:24-29`),
and proven in a rendered book by a spec that waits for the element to draw
its own SVG (`bower/books/rust4failures/bowery/e2e/book.spec.ts:26-34`).
bowery's randomness is a `seed:` in the config (`bowery/src/config.rs:76`),
not a replaced `Math.random`.

### What this EPIC does not do

- **No change to either page.** `www/index.html` and `www/worker.js` are not
  edited. The specs change; what they test does not.
- **No new tests and no dropped tests.** 135 and 47, before and after.
- **No lab elements.** The figures crate, the shared session and the book are
  later work. This EPIC makes the specs ready for them.
- **No merge of the two suites.** Each repository keeps its own.
- **No move to the generic `Cfr<KuhnGame>`** in pkkuhn-web
  (`theory-book-concept.md` § 9 question 5).

---

## Status

| Component | Status |
|---|---|
| Phase 0 — Baseline run and the count guard | **Complete** in pktoy-leduc; pktoy-kuhn open |
| Phase 1 — pkleduc-web: `lab.ts`, `parts.ts`, specs moved | **Complete** (27 December 2026) |
| Phase 2 — pkkuhn-web: `lab.ts`, `parts.ts`, specs moved | Planned |
| Phase 3 — The `embedded` target in both | **Complete** in pktoy-leduc; pktoy-kuhn open |
| Phase 4 — `LAB.md`, the contract | **Complete** in pktoy-leduc; pktoy-kuhn open |
| Phase 5 — Run from another repository; docs | **Complete** in pktoy-leduc; pktoy-kuhn open |

---

## Goals

- Make the specs a statement of **what a lab does**, with nothing in them
  about where the lab is or how it is built.
- Keep **every test**: the port is proven by the same counts passing.
- Prove **independence from the page** with a second target now, before the
  book's labs exist.
- Write the **lab contract** once, where the figures crate can read it as a
  requirement.

## Scope

### The Things

| Thing | What it is |
|---|---|
| **Lab** | A page, or part of one, that is one game's whole trainer. |
| **Part** | A named piece of a lab a spec reads or presses: `deal`, `card-p0`, `strategy`, `train`. |
| **Driver** | How a spec reaches one lab: its address, how its random numbers are fixed, where each part is, how wide it is. |
| **Target** | A lab plus its driver. One Playwright project per target. |
| **Contract** | What any lab must do for these specs to pass: the parts, the order it asks for random numbers, its pauses, what it stores. |

### Rules

- A spec imports `test` and `expect` from `./lab`, never from
  `@playwright/test`.
- A spec names parts. Only a driver holds a selector.
- A spec opens the lab with `lab.open()`. Only a driver calls `page.goto`.
- Random numbers go through `lab.random(values)`, called before `open`. A lab
  asks for them in the order the contract gives.
- A spec waits on state. A timed wait is allowed only to prove that nothing
  happens, and it goes through `lab.quiet(ms)` so the four of them are
  findable.
- Fit is measured on the lab, with `lab.overflow()`, not on the document.

---

## Design

### `tests/lab.ts`

```ts
export interface Driver {
  /** Go to the lab and wait until its deal part is enabled. */
  open(page: Page): Promise<void>;
  /** Where every part is looked for: the page, a frame, or an element. */
  root(page: Page): Page | FrameLocator | Locator;
  /** The selector for a part, relative to root. */
  selector(part: PartName): string;
  /** Fix the lab's random numbers. Called before open. */
  random(page: Page, values: number[]): Promise<void>;
  /** Pixels the lab is wider than the space it has. */
  overflow(page: Page): Promise<number>;
}
```

`lab` is a Playwright fixture built from the driver the project names:
`lab.open()`, `lab.part(name)` (a `Locator`), `lab.random(values)`,
`lab.overflow()`, `lab.quiet(ms)`, and for Leduc `lab.firstVisit()` (clears
the stored key), `lab.breakWorker()` and `lab.noPauses()`.

The existing verbs stay and sit on top: `waitForBoot` and `waitForTurn` in
pkkuhn-web; `open`, `dealAs`, `act` and `expectScore` in pkleduc-web; `DEALS`
and `rand.*` unchanged.

### `tests/parts.ts`

One table per repository, part name to selector, for the `page` driver:
`deal: '#btn-deal'`, and so on for the 62 and 44. The names are the ids with
the `#` dropped where that reads well, so the diff in the specs is mechanical.

### Targets

| Project | Address | Root | Why |
|---|---|---|---|
| `page` | `LAB_URL`, default `/www/` | the page | Today's trainer. |
| `embedded` | `/tests/host/embedded.html` | the frame | The trainer inside a host page with a heading above it, text below it and a 750 px column. |

The `webServer` moves its `cwd` from `www` to the repository root so that one
server serves both. That alone moves the trainer off `/`.

The `embedded` host holds the unchanged trainer in an `<iframe>`. A frame is
not a shadow root, but it forces the same discipline: no spec may call
`page.locator` directly, and fit is not the document's.

`LAB_DRIVER` names a driver module by path, so a repository that does not
hold these specs can supply its own.

---

## Work Items

### Phase 0 — Baseline

- 0a. Run both suites at the commits above; record pass counts and time.
- 0b. `make test-count`: compare `playwright test --list`'s total with a
  committed number (135, 47). Run it in CI before the suite.

### Phase 1 — pkleduc-web

- 1a. `tests/parts.ts` with the 44 selectors.
- 1b. `tests/lab.ts`: `Driver`, the `page` driver, the fixture.
- 1c. `helpers.ts`: `open`, `dealAs`, `act`, `expectScore` take `lab`.
- 1d. Move `controls`, `game`, `grid`, `training` specs onto `lab`.
- 1e. The four timed waits become `lab.quiet`; `game.spec.ts:129-132` becomes
  `lab.noPauses()`; `training.spec.ts:79` becomes `lab.breakWorker()`.

### Phase 2 — pkkuhn-web

- 2a. `tests/parts.ts` with the 62 selectors.
- 2b. `tests/lab.ts`, shared shape with Phase 1's.
- 2c. The 109 `page.goto('/')` become `lab.open()`; the 52 `mockRandom`
  calls become `lab.random`.
- 2d. Move the seven spec files. `mobile.spec.ts`'s `hasHorizontalOverflow`
  becomes `lab.overflow()`.
- 2e. Bring `@playwright/test` to pkleduc-web's `^1.59.1`.

### Phase 3 — The second target

- 3a. `tests/host/embedded.html` in each repository.
- 3b. The `frame` driver; the `embedded` project.
- 3c. `webServer.cwd` to the repository root; `LAB_URL` default `/www/`.
- 3d. CI runs both projects.

### Phase 4 — The contract

- 4a. `LAB.md` in each repository: the parts, the random order (§ Context
  item 3), the pauses, the stored key, the worker.
- 4b. A test that every name in `parts.ts` is in `LAB.md` and the reverse.

### Phase 5 — From another repository

- 5a. `LAB_URL` and `LAB_DRIVER` documented with a worked command.
- 5b. README, CHANGELOG.

---

## Test Plan

- The count guard (0b) holds at 135 and 47 per project.
- Both projects pass in CI in each repository.
- `grep` finds no `'#`, no `'.` selector literal and no `page.goto` in any
  `*.spec.ts`.
- `git diff --stat <base> -- www/` is empty.
- With `parts.ts`'s `deal` entry changed to a wrong selector, every test
  fails at `lab.open()`, naming the part.

## Key Files

| File | Repository | Change |
|---|---|---|
| `tests/lab.ts` | both | New |
| `tests/parts.ts` | both | New |
| `tests/host/embedded.html` | both | New |
| `LAB.md` | both | New |
| `tests/helpers.ts` | both | Verbs take `lab` |
| `tests/*.spec.ts` | both | Selectors and `goto` out |
| `playwright.config.ts` | both | Two projects, `LAB_URL`, `LAB_DRIVER`, `cwd` |
| `Makefile` | both | `test-count` |
| `.github/workflows/playwright.yml`, `test.yml` | one each | Count guard, both projects |

## Reuse (do NOT recreate)

- `DEALS`, `mockRandom`, `waitForBoot`, `waitForTurn`
  (`pkkuhn-web/tests/helpers.ts`).
- `rand.deal`, `rand.reveal`, `rand.open`, `rand.facingBet`, `dealAs`, `act`,
  `expectScore` (`pkleduc-web/tests/helpers.ts`).
- The way bowery reads an element from outside
  (`bowery/tests/e2e/helpers.ts:24-29`), as the model for an element driver.
- The book-level proof's shape (`bower/books/rust4failures/bowery/e2e/`).

## Compatibility

- The pages do not change, so the deployed trainers do not change.
- `make test` keeps its meaning. `npx playwright test` now runs two projects.
- A contributor's local server on port 8080 now serves the repository root.

## Dependencies

None new. `@playwright/test` is already in both.

## Verification

```sh
# Each repository
make build
make test-count                       # 135 or 47, per project
npx playwright test --project=page
npx playwright test --project=embedded

# Nothing about the page is left in a spec
! grep -nE "page\.goto|['\"\`][#.][a-z]" tests/*.spec.ts

# The pages are untouched
git diff --stat <base> -- www/
```

---

## As built: pktoy-leduc

27 December 2026, from `61645a0`. `www/` is unchanged. The baseline was 114
tests, all passing: 48 for the trainer (one more than this EPIC counted) and 66
for the math page, which is newer than this EPIC. Now 164 pass: 48 on `page`,
48 on `embedded`, 66 on `math` and 2 on `contract`.

Where it differs from the design:

1. **The math page is not a lab.** Its spec keeps its own selectors and
   addresses, and runs as its own project, `math`. Only its addresses changed.
2. **The tests have their own server,** on port 8081, open to this machine
   only. It serves the whole repository, `.git` included. `make serve` keeps
   port 8080 and still serves only `www/`. A server that is already running is
   never reused, since it could be another page repository's.
3. **A fourth project, `contract`,** opens no browser. It holds 4b's check, and
   the check that no lab spec has a selector, a `goto` or a timed wait.
4. **No `lab.firstVisit()`.** Each test starts with empty storage, so the
   first `lab.open()` is the first visit and the second is not.
5. **`lab.option()` and `lab.selector()`** are new: one choice in a list, and
   the one test that must run its code inside the lab.

Checked, beyond the suite: a wrong `deal` selector fails at `lab.open()` and
names the part; a page 500 px wide fails all 8 phone tests; a missing test or a
part missing from `LAB.md` fails; and the 19 game tests pass on the live site
through `LAB_URL` and a `LAB_DRIVER` of its own.

## Open questions

1. **Where do the specs live once the labs move?** Here, run by the book
   through `LAB_URL` and `LAB_DRIVER`, or in the figures crate.
2. **Is a frame a fair stand-in for elements?** It forces the root rule. It
   does not test a shared session or shadow roots. An element driver comes
   with the figures crate.
3. **Random numbers: a sequence or a seed?** The specs' sequences say "the
   opponent folds here". A seed cannot say that. The contract keeps the
   sequence, so a lab element must take its random numbers from a source the
   page can replace.
4. **Do the standalone trainers stay** once the book's labs pass these specs?
