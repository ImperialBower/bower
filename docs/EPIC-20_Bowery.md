# EPIC-20: bowery — one poker table control, configured not compiled (BOWERY)

## Summary

- **Builds:** `bowery`, a small library that puts a poker table in any web
  page as `<bowery-table>`: a strict replay of a recorded hand, an
  interactive replay where the reader takes over any seat at any moment, or a
  table against pkcore's bots. Seats, names, stacks, blinds, ante, button,
  deck, view and layout all come from a YAML config in the page. Many tables
  can sit on one page. Black on white, about 680 px wide, with three layouts:
  ring, spotlight and ledger.
- **Why:** the EPIC-19 table works, but it cannot be told anything. It is
  pkarena0-web's whole app, trimmed. It always deals a fresh 9-handed game, it
  holds one game per wasm instance in `thread_local!` singletons, and its
  end-of-hand flow loses the showdown. Every change to it is an upstream
  release, a tag, a tarball and a re-vendor. The book wants Hansen–Negreanu on
  the page where it names them, from Daniel's seat, and that has to be a
  markdown edit.
- **Shape:** one Rust crate, `bowery`, built two ways from one source. As an
  **rlib** it is the kernel: config, check (pkcore's `validate`), a `Game` per
  table, a pure `Frame` of what is on screen, and `draw::svg(frame, layout)`.
  As a **cdylib** behind a `wasm` feature it adds one exported struct per table
  and a 300-line custom element. The browser and the printed book draw the
  same SVG from the same function.
- **Proves it:** the eight defects found in EPIC-19's table each become a
  Playwright test against a scripted hand, and all eight pass. A proptest
  asserts that no two boxes in any layout overlap, for every seat count from 2
  to 10 and every widest stack. A page with three tables runs three
  independent games. `bower` links the same crate version and draws the
  epub/PDF still with it (EPIC-21).
- **Status:** Shipped — bowery v0.1.0 on 22 October 2026 (crates.io,
  npm `@imperialbower/bowery` with provenance, GitHub release tarball).
  Phases 0–6 complete. Filed 19 October 2026 on `main` at `c872f7a`, from a
  design conversation the same day. Since then: `v0.2.0` (odds, 24 October)
  and `v0.3.0` (dead cards, the API as methods, 25 October), which bower
  links through EPIC-21. See § Implementation corrigendum.

---

## Context

### The EPIC-19 table, and why it is not the base

EPIC-19 put pkarena0-web's embed in the prelude
(`books/rust4failures/src/prelude/ch00a-introduction.md:118-124`). Read
against what the book now needs, pkarena0-web v0.2.2 has four problems:

1. **One game per instance, nothing configurable.** All state lives in one
   `thread_local!` block of about 18 singletons (pkarena0-web
   `src/lib.rs:69-119`). Multi-instance works only by importing the glue under
   a different URL (`www/js/embed/pk-table.js:121-133`). `init_game(seed)`
   always seats the hero and 8 bots with 10,000 chips each (`src/lib.rs:278`,
   `:298-300`). The seed picks the bots, not the cards. The element has no
   `observedAttributes` (`pk-table.js:40-104`), and `bots` is reserved and
   ignored (`:63-65`).
2. **The end of a hand is lost.** The embed calls `next_hand()` as soon as a
   hand completes and renders the old board and pot with the *next* hand's
   players (`pk-table.js:213-228`). The winner is paid only inside `next_hand`
   (`src/lib.rs:606-610`), which deals the next hand straight away (`:752`,
   `:768`). An all-in preflop deals flop, turn and river in one step, because
   pkcore's session advances streets in a loop
   (`pkcore-0.12.1/src/casino/session.rs:431-446`).
3. **Seats collide.** Each seat is a centred flex column of cards, plate, pill
   and chip (`www/js/table.js:53-73`, `table.css:46`) at a hard-coded
   percentage (`table.js:7-17`). Bets and action tags always stack under the
   plate, whatever side of the table the seat is on (`table.css:83-99`). Hidden
   ones keep their space (`table.js:177`, `:191`, `:222`). All seats share
   `z-index:1`.
4. **Replay is a separate, stateless path.** `replay_snapshot(yaml, hand,
   step)` re-parses the YAML on every call (`src/lib.rs:827`, `:1048`). It ends
   at the last river action, with no showdown and no award (`:937`, `:972`).

The user's screenshots of 19 October 2026 show the results, listed here as
the defects this EPIC must not repeat:

| # | Defect seen | Cause |
|---|---|---|
| D1 | All-in preflop: the board stays five empty slots | 2 — run-out in one step, then `next_hand` |
| D2 | All-in hole cards never turned up | 2 — the next hand's players replace them |
| D3 | "abc won $20,250" while the pot reads $10,250 | 2 — old pot, new stacks |
| D4 | Stale bets ($100, $50) on the felt after the award | 2 — the next hand's blinds |
| D5 | "to call $10,000" and BTN shown after the hand is over | 2 |
| D6 | "GOES ALL-IN $9900" over joker's name; "$50" over "joker" | 3 |
| D7 | FOLD bubbles on top of loose_aggressive's cards | 3 |
| D8 | "POT $0" while $6,550 is in front of players | the pot excludes live bets and nothing says so |

pkarena0-web stays the full app (Play, Arena, Replay, voice, PWA). Only its
**embed build** (its EPIC-56, `docs/EPIC-56_Embed_Build.md` there) is retired
by this EPIC.

### What pkcore gives, and what it must add first

pkcore 0.16.0 (MIT OR Apache-2.0, `rust-version` 1.99.0) reads hand histories
(`src/hand_history.rs:1077`), replays them through `Table`
(`:581`, `:631`), and lets a bot decide from a `TableSnapshot`
(`src/bot/profile.rs:967`; `BotDecider::decide_seeded`,
`src/bot/decider.rs:101`). It does not validate a history. Its replay drops
the ante and believes any call amount. It cannot stand at step *n*. It cannot
start a hand from a chosen deck. pkcore **EPIC-93 Faithful Replay** adds
`validate`, the `Replay` cursor with `Deal`/`Showdown`/`Award` events,
`stacked_deck` and `start_hand_with_deck`. bowery is built on those and does
not re-implement any of them.

EPIC-93 shipped in pkcore **0.17.1** (PR #147, 21 October 2026), and bowery
depends on `pkcore = "0.17.1"` or later. What shipped differs from this
EPIC's first draft in four ways (pkcore `docs/epics/EPIC-93_Faithful_Replay.md`
§ Implementation corrigendum):

- **`Return` is an event.** `ReplayEvent::Return { seat, amount }` hands an
  uncalled excess back before `Showdown`, and `Award` is only chips won. A
  hand nobody contests ends on `Return` with no `Award` (everyone folds to a
  lone big blind). `ReplayEvent` is `#[non_exhaustive]`.
- **The cursor's table holds the hand's remaining deck.** `Replay::table()` at
  any event deals the record's next cards, so a takeover can start from it.
- **Clean means playable.** `validate()` with no findings implies `cursor()`
  succeeds. A record that stops before the hand ends gets a
  `Rule::Incomplete` finding and has no cursor. A chapter that pauses a hand
  at "hero to act" needs a pkcore change first (pkcore `docs/TECHNICAL_DEBT.md`).
- **Omaha results are not checked,** and fixed-limit Hold'em replays without
  the ante. Neither matters to The Hand.

pkcore's own showcase copy of the hand is wrong in seven ways, with the cards
swapped and the wrong winner among them. Its fixture copies are wrong in two
more (pkcore `docs/defects/DEFECT_040_the_hand_yaml.md`). EPIC-93 fixes it
by recording the hand pkcore already plays correctly in
`examples/the_hand.rs:107-245`: eight players from `TestData`, button on
Brunson (seat 0), Hansen seat 3, Negreanu seat 4, with the full line from
Hansen's 2,100 open to Negreanu's river call. bowery's first fixture is that
file, at the broadcast's $300/$600/$100 with Hansen on 287,100 (pkcore
DEFECT_040 § The broadcast's numbers). Negreanu's and the other six stacks
were never published. The file carries labelled estimates (387,100, and
100,000 for each folder). Replacing them later changes only the stack
labels in the 3c golden SVGs, not the pot, the line or the result.

### Prior art in the family

- **pkspectator** renders an all-seeing table for `pkdealer` over SSE
  (`pkspectator/README.md`). It is a server app, not a control.
- **pkcore.js** is `@imperialbower/pkcore` on npm, a napi-rs native addon, not
  wasm (`pkcore.js/README.md`). It sets the scope pattern bowery's npm name
  follows.
- **pkwasm** / pkcore EPIC-86 Browser Bindings is general wasm bindings for
  pkcore: a spike landed, Phases 1–5 are planned. bowery is a UI control that
  binds only what it uses. If EPIC-86 ships first, bowery may depend on it;
  nothing here waits for it.
- **EPIC-18** measured the ways to draw a figure. Its recommendation for the
  poker books is M7, "a Rust drawing crate fed by pkcore natively at build
  time" (`docs/EPIC-18_SPIKE_Figures.md:689-730`). bowery's `draw` module is
  that crate.

### Names (checked 19 October 2026)

| Space | Name | State |
|---|---|---|
| GitHub | `ImperialBower/bowery` | free |
| crates.io | `bowery` | free |
| npm | `bowery` | taken (Bowery.io CLI, v6.0.0, last touched June 2022) |
| npm | `@imperialbower/bowery` | free; matches `@imperialbower/pkcore` |
| HTML | `<bowery-table>` | custom elements need only a hyphen |

### What this EPIC does not do

- It does not touch bower or the book. That is EPIC-21, which consumes this
  EPIC's crate and release.
- It does not change pkarena0-web's app, only retires its embed build. Moving
  pkarena0-web's own table onto bowery is a possible follow-on, not a goal.
- It does not add game variants. Hold'em only (NLHE and FLHE, as pkcore's
  `HandVariant` allows). Omaha and stud tables come later.
- It does not do sound, animation, chip graphics, avatars, themes beyond light
  and dark, or a hand log.
- It does not network. No multi-reader tables, no server.

---

## Status

| Component | Repo | Status |
|---|---|---|
| Phase 0 — repo, numbering, licence, toolchain, release skeleton | bowery, pkcore | **Complete** — bowery `2d23b08`, 21 October 2026: repo `8c9b9e2`; pkcore ROADMAP `38a58bc1` and bowery `docs/EPIC-110_Bowery.md`; `bowery` 0.0.0 on crates.io and `@imperialbower/bowery` 0.0.0 on npm; `make wasm` in `make ayce` and CI |
| Phase 1 — `Config` and `check` | bowery | **Complete** — `70a4716`, 22 October 2026: 20 failing fixtures under `tests/config/`, one rule each; The Hand checks clean; the pre-DEFECT_040 copy fails with exactly {Seats, Result, Money}; CI green on stable, beta and 1.99.0 |
| Phase 2 — `Game`: replay, takeover, bots, next hand | bowery | **Complete** — `6464e67`, 22 October 2026: replay over the cursor, takeover on and off the record, play with seeded bots and `next_hand`; D1–D5 as kernel tests on and off the record. Needed pkcore 0.17.3 (DEFECT_041, found here) |
| Phase 3 — `Frame` and `draw::svg`, three layouts, no-overlap proptest | bowery | **Complete** — `59b5859`, 22 October 2026: `Frame` with the view applied at build time; `geometry::plan` and `geometry__boxes_disjoint`; one renderer for the three layouts; 24 golden SVGs; `bowery-still` |
| Phase 4 — wasm surface and `<bowery-table>` | bowery | **Complete** — `44054c5`, 22 October 2026: `BoweryTable`, `js/bowery.js`, `js/bowery.css`, the demo; wasm 1,295,901 bytes, gate 1,425,491 |
| Phase 5 — Playwright: D1–D8, multi-instance, off-origin zero | bowery | **Complete** — `687574f`, 22 October 2026: 16 tests (D1–D8, three tables, one origin, script off and `file://`); found and fixed a first-frame width bug |
| Phase 6 — release `v0.1.0`: crates.io, npm, tarball; EPIC-56 retired upstream | bowery, pkarena0-web | **Complete** — 22 October 2026: `release.yml` and `scripts/dist.sh` (6a); v0.1.0 on crates.io, npm and GitHub (6b); pkarena0-web EPIC-56 superseded and its embed release removed (6c) |

pkcore EPIC-93 shipped in 0.17.1 (PR #147, 21 October 2026); Phases 1–2
are unblocked. Phase 0's pkcore half (ROADMAP EPIC-110–119) landed in pkcore
`38a58bc1`. bowery takes pkcore 0.17.2, the current release; Phase 1 uses
nothing that changed since 0.17.1.

Phase 1 added four `check` rules this EPIC did not list, because play cannot
start without them: play needs `table.stakes`; every player in play needs a
`stack`; no seat is taken twice; every seat is inside `table.seats`. The
shapes of `Moment`, `TableSetup`, `PlayerSetup` and `Controls`, which the
§ `Config` sketch leaves open, are in bowery's rustdoc (`src/config.rs`).

Phases 2–5 changed this EPIC's sketch in places, each recorded with its
reason in bowery's `docs/EPIC-110_Bowery.md` § Phase notes. The main ones:
`Game::frame` takes the view; `new`, `seek` and `advance` return `Result`;
ring also falls back to ledger where its seats do not fit (9–10 seats below
574 px); one renderer instead of `ring.rs`, `spotlight.rs` and `ledger.rs`;
the glue is `bowery_wasm.js` and `bowery_wasm_bg.wasm`, since the element is
`bowery.js`; `BoweryTable` adds `shuffle(seed)`. Hands that go off the
record are settled by rebuilding them as hand histories for pkcore's cursor,
which needed pkcore 0.17.3 (DEFECT_041: a replayed table now logs the
streets it lays).

---

## Goals

- **Configured, not compiled.** Everything a chapter wants to say about a
  table is in its **config**. A new hand, a different seat or a renamed
  player is a text edit and nothing more.
- **Three modes in one control:** **replay** (strict), **interactive** (replay
  plus taking a seat at any moment), **play** (against bots).
- **Two views:** **all** (every hole card face up, like the TV hole-card cams)
  and **seat** (one player's cards; the rest stay face down until showdown).
- **Three layouts:** **ring** (default), **spotlight**, **ledger**.
- **Many tables per page**, each its own game, sharing one wasm module.
- **One renderer.** The browser and the printed still are the same SVG from
  the same Rust function, so they cannot drift apart.
- **Legible.** High contrast, nothing overlapping, compact enough for a
  680 px column.
- **Honest end of hand.** Every street dealt, cards turned, pot paid, each in
  its own frame, before anything offers a next hand.

## Scope

Rules the control obeys:

1. A config that fails `check` never renders a table. The element shows the
   findings in place, and the fallback picture stays.
2. In **replay**, the frames are exactly the cursor's events
   (pkcore EPIC-93 `ReplayEvent`). The reader can only move between them.
3. In **interactive**, the reader can take any seat that is live at the
   current frame. While their actions match the record, the other seats
   follow the record. The first action that differs takes the hand **off the
   record**: from then on the other seats are bots, and the cards still to
   come are dealt from `HandHistory::stacked_deck`, so the board is the real
   board. **Back to the record** returns to the takeover frame.
4. In **play**, hands continue. Stacks carry over, and the button moves. Hand
   1 is dealt from `deck` if the config gives one; later hands come from a
   seeded shuffle.
5. A hand ends **… → Return → Showdown → Award → (Next hand)**, each step
   present only when it happens: **Return** when a bet went uncalled,
   **Showdown** when two or more seats reach the end, **Award** once per pot
   share won. A hand nobody contests ends on **Return**. The last frame has an
   empty pot and paid stacks, and no live bets remain on the felt. A
   **Return** is captioned as chips taken back, never as a win.
6. The **pot** shown is the pot plus all live bets, labelled `POT`. The chips
   in front of each seat are shown at that seat (fixes D8 by definition).
7. Nothing overlaps anything, at any seat count from 2 to 10, at any width
   from 320 px, in any layout. Below 520 px of element width, **ring** falls
   back to **ledger**.
8. The element fetches nothing outside its `base`. No fonts, no CDN, no
   analytics.

---

## Domain map

| Domain concept | Code construct | Status |
|---|---|---|
| A recorded hand | pkcore `HandHistory` | ✅ pkcore |
| Is the record true? | pkcore `HandHistory::validate` | ✅ pkcore 0.17.1 |
| A moment in a recorded hand | pkcore `Replay` / `ReplayEvent` | ✅ pkcore 0.17.1 |
| The deck that dealt it | pkcore `HandHistory::stacked_deck` | ✅ pkcore 0.17.1 |
| A bot's decision | pkcore `BotProfile::decide` | ✅ pkcore |
| What the author asked for | `bowery::Config` | ❌ |
| One table's game | `bowery::Game` | ❌ |
| What is on screen now | `bowery::Frame` | ❌ |
| How it looks | `bowery::draw::svg(&Frame, Layout, width)` | ❌ |
| The thing in the page | `<bowery-table>` | ❌ |

---

## Design

### The crate

```
bowery/                       ImperialBower/bowery, MIT OR Apache-2.0
  Cargo.toml                  crate-type = ["rlib", "cdylib"]; features: default = [], wasm
  src/lib.rs                  pub mod config, check, game, frame, draw; #[cfg(feature="wasm")] mod wasm
  src/config.rs  check.rs  game.rs  frame.rs
  src/draw/{mod.rs, ring.rs, spotlight.rs, ledger.rs, geometry.rs}
  src/wasm.rs                 the exported struct (feature "wasm" only)
  js/bowery.js                the custom element, ~300 lines, no build step
  js/bowery.css               scoped to the shadow root
  tests/                      rust: fixtures, proptests; e2e/: Playwright
  fixtures/the_hand.yaml      pkcore's, after DEFECT_040, byte for byte
```

pkcore enters as `version = "0.17.1", default-features = false, features =
["hand-histories", "bot-profiles", "equity"]` (pkcore's `make check-wasm`
builds exactly this set). That leaves out `hup-charts` (15.8 MB),
`parallel`, `store`, `persistence` and `terminal`. `equity` stays in.
Without it `BotProfile::decide` falls back to proxy and frequency rolls
(pkcore `src/bot/decider.rs:664`, `src/bot/preflop_equity.rs:259`), and the
bots would play worse than the EPIC-19 table's, which had it on. The rlib with no `wasm` feature has no
wasm-bindgen in its tree, which is what lets `bower` link it (EPIC-21).

The domain-kernel rule holds for everything except `wasm.rs`: no I/O, no
clock, no randomness except a seeded `SmallRng` owned by each `Game`.

### `Config`

```rust
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub mode: Mode,                         // replay | interactive | play
    pub view: Option<View>,                 // all | seat; default: seat in play, all in replay/interactive
    pub seat: Option<u8>,                   // the seat for `view: seat`, and the suggested takeover
    #[serde(default)] pub layout: Layout,   // ring (default) | spotlight | ledger
    pub hand: Option<HandHistory>,          // replay/interactive: the record, inline
    pub start: Option<Moment>,              // where it opens: "preflop" | "flop" | "turn" | "river" | "showdown" | an event index
    pub table: Option<TableSetup>,          // play, or overrides: seats, button, stakes
    #[serde(default)] pub players: Vec<PlayerSetup>,   // seat, name, stack, bot (a profile name)
    pub deck: Option<String>,               // play: a stacked deck for hand 1
    pub seed: Option<u64>,                  // bots and later shuffles; default from the config's hash
    #[serde(default)] pub controls: Controls,          // which toggles the reader sees; defaults by mode
    pub delay_ms: Option<u32>,              // bot pacing; default 700
}
```

The element and `bower` both take this YAML. In v0.1.0 `hand` is always
inline. A page author who wants the config in its own file points the
element's `src` attribute at the whole config, and the element fetches that one
file from `base`'s origin. `bower` inlines a chapter's `hand:` file at build
time, so a book page needs no second request (EPIC-21). A `hand:` URL is a
possible later addition, not v0.1.0.

Seat numbers in `seat` and `players[].seat` are the hand-history format's,
which are **0-based** (pkcore EPIC-93 Open decision 1, 19 October 2026,
recorded there as technical debt). Readers see names, not numbers. In The
Hand, Negreanu is seat 4 and Hansen seat 3 (`TestData::the_hand_seats`).

`seed` defaults to a hash of the config, not to entropy, so a page always
plays the same way twice. A reader who wants a new game presses **Shuffle**
in play mode.

### `check`

```rust
pub fn check(config: &Config) -> Result<Checked, Vec<Problem>>;

pub enum Problem {
    Hand(pkcore::hand_history::Finding),   // EPIC-93, located inside `hand`
    Config { path: String, message: String },
}
```

Config rules: the mode has what it needs (replay needs `hand`); `seat` is
seated; `start` exists in the hand; `players` agree with `hand.players` where
both are given; `deck` parses and has 52 distinct cards; bot names are
pkcore profiles (`src/bot/profile.rs:509`); the seat count is 2–10. `Checked`
is the only way to build a `Game`, so an unchecked config cannot reach the
screen.

### `Game`

```rust
pub struct Game { /* Checked, a pkcore Replay or PokerSession, record: Option<Record>, rng */ }

impl Game {
    pub fn new(checked: Checked) -> Self;
    pub fn frame(&self) -> Frame;
    pub fn moments(&self) -> usize;               // replay length; grows off the record
    pub fn seek(&mut self, i: usize);
    pub fn take_seat(&mut self, seat: u8) -> Result<(), GameError>;
    pub fn back_to_record(&mut self);
    pub fn legal(&self) -> Vec<PlayerAction>;     // for the reader's seat, when it is their turn
    pub fn act(&mut self, a: PlayerAction) -> Result<(), GameError>;
    pub fn advance(&mut self) -> Advance;         // one bot action or one deal; Waiting when it is the reader's turn
    pub fn next_hand(&mut self) -> Result<(), GameError>;   // play mode only, only after the hand's last frame
}
```

Replay and interactive wrap pkcore's `Replay` cursor. Going **off the
record** continues from the cursor's table at that event: since pkcore
0.17.1 its deck is the hand's remaining deck, so the next street is the
record's. `start_hand_with_deck(hand.stacked_deck())` is the same deal from
the start, for a `PokerSession` that plays the hand from preflop. Bots decide
with `BotProfile::decide` (pkcore `src/bot/profile.rs:967`) on the game's own
`SmallRng`. Each `Game` owns all of its state. There are no globals. That is
the whole of the multi-instance design.

`advance` returns one event at a time, never a street run-out, and returns
`Return`, `Showdown` and `Award` as their own steps (pkcore EPIC-93's events, mirrored
off the record). D1–D5 are fixed here, in the kernel, and unit-tested
without a browser.

### `Frame` — what is on screen

```rust
pub struct Frame {
    pub seats: Vec<SeatFrame>,     // name, stack, bet, cards: [CardFace; 2], status: Live|Folded|AllIn|Out, marks: D/SB/BB
    pub board: [Option<Card>; 5],
    pub pot: usize,                // pot plus live bets (Scope 6)
    pub to_act: Option<u8>,
    pub caption: String,           // "River · Hansen bets 205,000"
    pub moment: (usize, usize),    // i of n, for the step bar
    pub result: Option<Vec<Award>>, // won shares only; returned chips are not a result
    pub record: RecordState,       // OnRecord | OffRecord { since } | NotAReplay
}
```

`CardFace` is `Up(Card)`, `Down` or `None`. The `View` is applied when the
frame is built, so a `seat` view never puts a hidden card in the frame. The
DOM cannot leak what the frame does not hold.

### `draw::svg` — one renderer

```rust
pub fn svg(frame: &Frame, layout: Layout, width: u32, theme: Theme) -> String;
```

The output is a deterministic string with no script. Text uses the system
monospace font stack, and every colour is a `fill`/`stroke` attribute, not
CSS. That is EPIC-18's contract for paper, where Typst knows no CSS
(`docs/EPIC-18_SPIKE_Figures.md:283-306`). In the browser the element sets
CSS custom properties that override the attributes, for the dark theme.

The look is the one agreed on 19 October 2026 (mockups in
`docs/EPIC-20_Bowery_mockup.html`; bowery copies it into its own `docs/` at
0a):

- Black on white, 2 px strokes, red only for ♥ and ♦. No felt, gradients,
  glow or shadows.
- Cards are 30 × 42 outlined rectangles with rank over suit. Backs are a
  hatched pattern.
- The seat to act has a yellow fill and a heavy outline. Folded seats are grey
  with their cards removed (not faded, removed).
- Bets sit in a **reserved slot** between the seat and the centre, the same
  slot every time. They are inverted (white on black) for a bet or raise and
  outlined for a call.
- **ring:** an outlined oval, seats on fixed slots *outside* it. The
  geometry is precomputed per seat count 2–10 and is about 300 px tall at any
  count.
- **spotlight:** folded seats collapse into one strip of names on top. Live
  seats split the width around the board. It suits a hand that comes down to
  two players.
- **ledger:** one row per seat (mark, name, cards, stack, action), with the
  board and pot on top. It is the narrow-width fallback.

`geometry.rs` returns every box (seat plates, bet slots, board, pot, caption)
as rectangles before anything is drawn. The proptest checks that rectangles
are disjoint across seat counts, widest stack strings, and longest names
truncated at 16 characters. A layout bug fails `cargo test`, not a reader's
eye.

### The wasm surface

```rust
#[wasm_bindgen]
pub struct BoweryTable { game: Game, layout: Layout, view: View }

#[wasm_bindgen]
impl BoweryTable {
    #[wasm_bindgen(constructor)]
    pub fn new(config_yaml: &str) -> Result<BoweryTable, JsValue>;   // Err carries the Problems as JSON
    pub fn svg(&self, width: u32, dark: bool) -> String;
    pub fn state(&self) -> String;          // JSON: moment, to_act, legal, record, result — for the controls
    pub fn seek(&mut self, i: usize);
    pub fn take_seat(&mut self, seat: u8) -> Result<(), JsValue>;
    pub fn back_to_record(&mut self);
    pub fn act(&mut self, action_json: &str) -> Result<(), JsValue>;
    pub fn advance(&mut self) -> String;    // "acted" | "dealt" | "waiting" | "over"
    pub fn next_hand(&mut self) -> Result<(), JsValue>;
    pub fn set_view(&mut self, view: &str);
    pub fn set_layout(&mut self, layout: &str);
    pub fn version() -> String;
}
```

The surface is one struct, and each element owns one instance of it. JSON
crosses the boundary only for small control state. The table itself crosses
as SVG text.

### `<bowery-table>`

```html
<script type="module" src="bowery/bowery.js"></script>
<bowery-table base="bowery/">
  <script type="application/yaml">
mode: interactive
hand: { …inlined by bower… }
seat: 4
layout: spotlight
start: flop
  </script>
  <svg role="img" aria-label="The Hand on the river: …">…</svg>   <!-- the fallback, kept until ready; an <img> works too -->
</bowery-table>
```

The element contract follows EPIC-19's embed contract (`docs/EPIC-19_Table.md`
§ Element), with these changes:

1. **Lazy, shared, once.** Nothing loads until the element is within one
   screen of the viewport (`IntersectionObserver`). The first element on a
   page instantiates the wasm module. Every later element reuses it and
   constructs its own `BoweryTable`. No `?instance=` trick is needed.
2. **The fallback stays** if the config, the import or the init fails. A
   config problem prints its findings under the picture, `<pre>` and all.
   `file://` gets "this table needs a served page".
3. **Controls** sit in one bar under the SVG: ⏮ ◀ ▶ ⏭ and an i/n readout in
   replay modes; **Take this seat**, **Back to the record** in interactive; the
   reader's legal actions as buttons when it is their turn; **Next hand** and
   **Shuffle** in play; 👁 view and ▦ layout toggles when `controls` allows. The
   keys are ← → Home End.
4. **Attributes:** `base` (where `bowery.js`, the wasm and the css live),
   `src` (a config URL, instead of the inline script). Attributes are read once
   at upgrade; `config` changes reload the table.
5. **Events:** `bowery:ready`, `bowery:moment` (on every frame, with the
   moment index), `bowery:off-record`, `bowery:hand-over`, `bowery:error`. All
   bubble and are composed.
6. **No other origin,** as EPIC-19 rule 4.
7. **Theme:** `dark` follows `prefers-color-scheme`, or mdBook's `.coal`,
   `.navy` and `.ayu` classes on `<html>` when present.
8. **Width:** a `ResizeObserver` redraws at the element's width. Below 520 px,
   ring draws as ledger (Scope 7).

### Release

One tag `vX.Y.Z` publishes three things built from one commit:

- **crates.io** `bowery` (the rlib, for bower);
- **npm** `@imperialbower/bowery`: `bowery.js`, `bowery.css`, the wasm-bindgen
  glue, `bowery_bg.wasm`, licences. jsDelivr and unpkg then serve it to any
  web page with one script tag;
- **GitHub release tarball** `bowery-vX.Y.Z.tar.gz`, the same files plus
  `MANIFEST.sha256`, laid out flat as EPIC-19's contract did. The book vendors
  from it (EPIC-21).

The build profile is `opt-level = "z"`, `lto = true`, `codegen-units = 1`,
then `wasm-opt -Oz`. pkarena0-web's wasm is 2,156,115 bytes with
`equity` and `player-stats` and no size profile at all, and its bundler
refuses anything at or over 2,300,000 bytes
(`scripts/embed-bundle.mjs:19,48-49`). bowery starts with that ceiling. 4a
measures the real build and lowers the gate to the measurement plus 10%,
recorded in the corrigendum.

---

## Work Items

### Phase 0 — Repo, numbering, toolchain

- [x] **0a.** Create `ImperialBower/bowery` from `/dev-playbook rust`
  (MIT OR Apache-2.0, edition 2024, `rust-version` = pkcore's 1.99.0).
- [x] **0b.** pkcore `ROADMAP.md` registers EPIC-110–119 for bowery (pkcore
  EPIC-93 item 0a; landed in pkcore `38a58bc1`). bowery's own EPIC for this work is
  `docs/EPIC-110_Bowery.md` there, a pointer to this one, as pkarena0-web's
  EPIC-56 was to EPIC-19.
- [x] **0c.** Reserve the names: publish `bowery` 0.0.0 to crates.io and
  `@imperialbower/bowery` 0.0.0 to npm, each a placeholder with the README.
- [x] **0d.** CI: `cargo test`, clippy `-D warnings`, `cargo build --target
  wasm32-unknown-unknown --features wasm`, `cargo tree -e normal` with no
  wasm-bindgen when `wasm` is off.

### Phase 1 — Config and check (pkcore EPIC-93 Phase 2, shipped in 0.17.1)

- [x] **1a.** `Config` with serde and `deny_unknown_fields`; round-trip test.
- [x] **1b.** `check`: every config rule, each with a failing fixture under
  `tests/config/`.
- [x] **1c.** `fixtures/the_hand.yaml` checks clean. The pre-DEFECT_040 copy
  (pkcore `tests/defects/validate/DEFECT_040_the_hand_before.yaml`) fails
  with `Problem::Hand` findings whose rules are exactly {Seats, Result,
  Money}, as pkcore's own test asserts. The walk stops at that file's first,
  out-of-order action, so its amount, pot and legality faults are not
  reported there (pkcore EPIC-93 corrigendum).

### Phase 2 — Game (pkcore EPIC-93 Phase 4, shipped in 0.17.1)

- [x] **2a.** Replay mode over the cursor; `frame()` per event.
- [x] **2b.** Interactive: `take_seat`, on- and off-record, `back_to_record`,
  stacked deck. Test: take Negreanu at the flop, call everything, and the
  river is 8♠.
- [x] **2c.** Play: seats, stacks, blinds, ante, deck, bots, `next_hand`,
  button moves, stacks carry over.
- [x] **2d.** D1–D5 as kernel tests, one per defect (all-in preflop: Deal ×3,
  Showdown, Award as separate frames; last frame pot 0; no live bets and no
  `to_act` on the last frame; an all-in the bigger stack loses shows its
  excess as a `Return`, never as a win).

### Phase 3 — Frame and draw

- [x] **3a.** `Frame`, with `View` applied at build time; test: a `seat` view
  frame holds no other seat's cards before showdown.
- [x] **3b.** `geometry.rs` per layout per seat count; the disjoint-boxes
  proptest (D6, D7 at the geometry level).
- [x] **3c.** `draw::svg` for ring, spotlight, ledger; golden SVGs for The
  Hand at preflop, flop, river and award in each layout, light and dark (24
  files), compared byte for byte.
- [x] **3d.** A `bowery-still` example binary: config in, SVG out, for eyeballing.

### Phase 4 — wasm and the element

- [x] **4a.** `BoweryTable` (`src/wasm.rs`); the size profile; measure the
  wasm and set the gate.
- [x] **4b.** `js/bowery.js` and `js/bowery.css` per § `<bowery-table>`.
- [x] **4c.** `demo/index.html`: The Hand in all three modes, a 9-seat play
  table, three tables on one page.

### Phase 5 — The proof

- [x] **5a.** Playwright, one test per D1–D8, each driving a scripted config
  (an all-in preflop for D1–D5; a 9-seat table at 680 px and 360 px, checking
  that no two bounding boxes in the shadow DOM intersect, for D6–D7; a raise
  in front of the pot for D8).
- [x] **5b.** Three tables on one page: act in one, and the other two do not
  change.
- [x] **5c.** Request log: every request's origin is the page's own.
- [x] **5d.** Script off and `file://`: the fallback picture, no errors.

### Phase 6 — Release

- [x] **6a.** `release.yml`: tag → crates.io, npm, tarball with
  `MANIFEST.sha256`; the tag must equal `Cargo.toml` and `package.json`.
- [x] **6b.** `v0.1.0`.
- [x] **6c.** pkarena0-web: mark EPIC-56 superseded by bowery and stop
  attaching `pk-table-*.tar.gz` to releases. Old tags stay.

---

## Test Plan

- `config__*`, `check__*` — every config rule fires alone.
- `game__replay_frames_are_cursor_events` — strict replay is the record.
- `game__take_seat_on_record_then_off` — interactive follows the record
  until it differs.
- `game__takeover_board_is_the_real_board` — the stacked deck.
- `game__d1` … `game__d5` — the end of hand, in the kernel.
- `frame__seat_view_hides_other_cards` — the view cannot leak.
- `geometry__boxes_disjoint` (proptest) — D6, D7, and any future overlap.
- `draw__golden_*` — the look does not drift unreviewed.
- `e2e/d1.spec.ts` … `d8.spec.ts`, `multi.spec.ts`, `origin.spec.ts`,
  `fallback.spec.ts` — in the browser.

## Key Files

| File | Role |
|---|---|
| `bowery/src/config.rs`, `check.rs` | what the author can say, and refusing what is false |
| `bowery/src/game.rs` | one table's game; modes, takeover, bots |
| `bowery/src/frame.rs` | what is on screen, with the view applied |
| `bowery/src/draw/` | the one renderer, three layouts, geometry |
| `bowery/src/wasm.rs` | `BoweryTable`, the only wasm-bindgen code |
| `bowery/js/bowery.js`, `bowery.css` | `<bowery-table>` |
| `bowery/fixtures/the_hand.yaml` | The Hand, after DEFECT_040 |
| `bowery/.github/workflows/release.yml` | three artefacts from one tag |

## Reuse (do NOT recreate)

- pkcore `HandHistory::validate`, `cursor`, `stacked_deck`,
  `start_hand_with_deck` (EPIC-93): bowery calls these and does not
  re-implement them.
- pkcore `BotProfile::decide` (`src/bot/profile.rs:967`) and
  `default_profiles` (`:509`) — the bots.
- EPIC-19's element contract (`docs/EPIC-19_Table.md` § Element): lazy,
  fallback kept, no other origin, events, keyboard. Carried over, with only
  the changes listed here.
- EPIC-18's SVG contract (`docs/EPIC-18_SPIKE_Figures.md:283-306`): fill
  attributes and nothing hidden.
- pkarena0-web `scripts/embed-bundle.mjs:42-54`: the tag-equals-version and
  size gates. Copy the checks, not the string-rewriting bundler (bowery has
  one JS file and needs none).

## Compatibility

- **Adds** a new crate, npm package and element.
- **Retires** pkarena0-web's embed build (EPIC-56) at Phase 6. The book moves
  off it in EPIC-21. Nothing else consumes it (EPIC-19 § Dependencies).
- **Breaks** nothing in pkarena0-web's app.

## Dependencies

- **Blocks:** EPIC-21 (the ```` ```bowery ```` block in bower).
- **Built on:** pkcore EPIC-93 Faithful Replay and DEFECT_040 (shipped in
  pkcore 0.17.1); EPIC-19 (the
  element contract); EPIC-18 (the SVG contract, M7).
- **Related:** pkarena0-web EPIC-56 (retired by this); pkcore EPIC-86 Browser
  Bindings.

## Verification

```bash
# in bowery/
cargo test
cargo clippy --all-targets -- -D warnings
cargo tree -e normal | grep -c wasm-bindgen            # 0 without --features wasm
wasm-pack build --release --target web -- --features wasm
npx playwright test                                    # D1–D8, multi, origin, fallback
cargo run --example bowery-still -- fixtures/the_hand.yaml --layout spotlight --at river > /tmp/river.svg
```

Exit criteria:

1. D1–D8 each have a failing test written first and a passing run at the
   release commit.
2. `geometry__boxes_disjoint` passes for seat counts 2–10 in all three layouts.
3. Three tables on one page are independent (5b).
4. The page makes zero requests to any origin other than its own (5c).
5. `v0.1.0` exists on crates.io, on npm and as a tarball whose
   `MANIFEST.sha256` verifies, all from one commit.
6. The rlib builds with no wasm-bindgen in its normal dependency tree.

---

## Implementation corrigendum

Added 25 October 2026, after `v0.1.0`.

1. **A Phase 7 was added outside this EPIC's scope.** bowery `v0.2.0` added
   odds and outs (a win percent per live seat, an outs bar with one card to
   come) — a feature this EPIC never named. It is tracked only in bowery's
   own `docs/EPIC-110_Bowery.md` § Phase 7, not here, because it postdates
   this EPIC's ship.
2. **Phase 7's percents gap is closed, 2026-10-25.** Its design had accepted
   a known gap: pkcore had no way to mark a folded hand's cards as dead
   rather than merely unknown, so a folded seat's known cards could come
   back as a runout card and skew a live seat's win percent. pkcore shipped
   the fix as `EquityRequest::dead` (pkcore EPIC-123) in `0.18.0`; bowery now
   pins it and passes every folded seat's known cards through it
   (`bowery/src/odds.rs`, bowery EPIC-110 § Phase 7 notes, item 7b).
3. **The outs bar's gap is closed too, 2026-10-25.** The outs bar reads a
   different pkcore path (`Game::turn_case_evals`) that EPIC-123 did not
   extend, so bowery first kept its own by-hand filter there. bowery wrote
   that up on pkcore's side as
   [DEFECT_042](https://github.com/ImperialBower/pkcore/blob/main/docs/defects/DEFECT_042_turn_case_evals_has_no_dead_cards.md).
   pkcore fixed it in `0.19.0` (`Game::with_dead`), and `0.20.0` extended it
   to every street. bowery pins `0.20.0`, passes the folded cards to
   `with_dead` and filters nothing by hand (bowery EPIC-110 § Phase 7 notes,
   item 7c).
4. **The § Design sketches' free functions are methods as of `0.3.0`,
   2026-10-25.** bowery puts every function in an `impl` block. Same
   arguments, same results; bowery `CHANGELOG.md` § Unreleased has the full
   table. The ones this EPIC and EPIC-21 name:

   | This EPIC's sketch | bowery `0.3.0` |
   |---|---|
   | `check(config)` | `check::Checked::new(&config)` |
   | `draw::svg(frame, layout, width, theme)` | `draw::Renderer::svg(frame, layout, width, theme)` |
   | `geometry.rs`'s plan per layout | `draw::geometry::Plan::new(…)` |
   | `bowery::version()` | `bowery::Bowery::version()` |

   `BoweryTable` (§ The wasm surface) and the JavaScript element are
   unchanged. EPIC-21 is aligned to these names.

| Phase | Status |
|---|---|
| 0–6 (this EPIC's scope) | **Complete**, unchanged since `v0.1.0` |
| 7 (bowery EPIC-110 only; not in this EPIC's original scope) | **Complete** — shipped `v0.2.0`; both dead-card fold-ins (percents, outs bar) landed 2026-10-25 |
| The `0.3.0` rename (item 4) | **Complete** — shipped `v0.3.0` 2026-10-25 (crates.io, npm, GitHub release) |
