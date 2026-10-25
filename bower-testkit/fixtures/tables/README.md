# Fixtures: the ```bowery block (EPIC-21)

A book for `bower/src/tables.rs` and the commands that check blocks: one
repo with one step (`check` and `verify` are `true`), a play table in
`src/ch01-a-table.md` and The Hand in `src/prelude/the-hand.md`. Unit tests
also pass chapters of their own against this root; integration tests copy it
and break it.

- `src/hands/the_hand.yaml`: pkcore's The Hand after DEFECT_040, recorded
  from the engine (pkcore `data/hands/the_hand.yaml` at `f5adebf6`).
- `src/hands/the_hand_before.yaml`: the same hand as it stood before the fix
  (pkcore `tests/defects/validate/DEFECT_040_the_hand_before.yaml` at
  `f5adebf6`). pkcore finds Seats, Result and Money in it.
- `src/bowery/package.json`: the vendored build's manifest. Its `version`
  must equal the `bowery` crate bower links, so it moves with every bowery
  bump, as the book's own copy does.
- `outside.yaml`: a file outside `src/`, which a `hand:` may not name.
