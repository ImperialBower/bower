//! EPIC-18 M6 (off-book): the range grid with its combo counts computed by
//! pkcore instead of typed into `ranges.json`.

use std::str::FromStr;

use pkcore::analysis::gto::combo::Combo;
use pkcore::analysis::gto::twos::Twos;
use wasm_bindgen::prelude::*;

const TYPED: &str = include_str!("../../../../../books/hello-playbook/figures/ranges.json");

/// `ranges.json` with every `combos` replaced by the number of two-card hands
/// pkcore enumerates for that hand name.
///
/// # Panics
///
/// If the embedded fixture does not parse, or pkcore cannot read a hand name.
#[wasm_bindgen]
#[must_use]
pub fn range_grid_json() -> String {
    let mut ranges: serde_json::Value = serde_json::from_str(TYPED).expect("ranges.json parses");
    for cell in ranges["cells"]
        .as_array_mut()
        .expect("ranges.json has cells")
    {
        let hand = cell["hand"].as_str().expect("every cell names its hand");
        cell["combos"] = combos(hand).into();
    }
    ranges.to_string()
}

/// The grid for one view, drawn by M7's function from pkcore's counts.
///
/// # Panics
///
/// As [`range_grid_json`].
#[wasm_bindgen]
#[must_use]
pub fn range_grid_svg_engine(view: &str) -> String {
    let ranges: pk_figures::Ranges =
        serde_json::from_str(&range_grid_json()).expect("engine JSON parses");
    pk_figures::range_grid(&ranges, view, None)
}

/// How many two-card hands `hand` (`AA`, `AKs`, `AKo`) stands for: pkcore
/// enumerates the cards, so 6 / 4 / 12 is an answer here, not an input.
fn combos(hand: &str) -> usize {
    let combo =
        Combo::from_str(hand).unwrap_or_else(|e| panic!("pkcore cannot read {hand}: {e:?}"));
    Twos::from(combo).len()
}

#[cfg(test)]
#[allow(non_snake_case)]
mod tests {
    use super::*;

    /// Hands pkcore 0.15 counts wrong: `From<Combo> for Twos` has no arm for
    /// them and falls through to an empty `Twos`. The `range!` macros for them
    /// exist; the match arms do not. When pkcore gains them, this test fails
    /// and the entry goes.
    const PKCORE_GAPS: [&str; 2] = ["42s", "42o"];

    #[test]
    fn engine_combos_match_the_typed_ones() {
        // Where pkcore and the typed fixture disagree, one of them is wrong —
        // and it is not always the fixture.
        let engine: serde_json::Value = serde_json::from_str(&range_grid_json()).unwrap();
        let typed: serde_json::Value = serde_json::from_str(TYPED).unwrap();
        let (engine, typed) = (
            engine["cells"].as_array().unwrap(),
            typed["cells"].as_array().unwrap(),
        );
        assert_eq!(engine.len(), 169);
        for (e, t) in engine.iter().zip(typed) {
            assert_eq!(e["hand"], t["hand"]);
            let hand = t["hand"].as_str().unwrap();
            if PKCORE_GAPS.contains(&hand) {
                assert_eq!(
                    e["combos"], 0,
                    "pkcore now counts {hand}: drop it from PKCORE_GAPS"
                );
            } else {
                assert_eq!(e["combos"], t["combos"], "{hand}");
            }
        }
    }

    #[test]
    fn range_grid_svg_engine__draws_169_cells() {
        let svg = range_grid_svg_engine("btn");
        assert_eq!(svg.matches("class=\"cell\"").count(), 169);
    }
}
