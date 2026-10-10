//! EPIC-18 M7: the sample book's two figures, drawn as SVG text.
//!
//! One function per figure. The native `main` calls them to write the static
//! files paper reads; the wasm build calls the same functions in the browser,
//! so the picture on screen and the picture on paper cannot drift.

use std::collections::BTreeMap;

use serde::Deserialize;

/// `gate.json`: the gate and what it depends on, chapter by chapter.
#[derive(Debug, Deserialize)]
pub struct Gate {
    pub root: GateNode,
    pub nodes: Vec<GateNode>,
    pub states: Vec<String>,
}

/// One box in the gate. `from` is the first chapter it appears in.
#[derive(Debug, Deserialize)]
pub struct GateNode {
    pub id: String,
    pub detail: String,
    #[serde(default)]
    pub from: Option<String>,
}

/// `ranges.json`: 169 starting hands and a weight per view.
#[derive(Debug, Deserialize)]
pub struct Ranges {
    pub ranks: String,
    pub views: Vec<View>,
    pub cells: Vec<Cell>,
}

/// One chip: `btn` / "BTN open".
#[derive(Debug, Deserialize)]
pub struct View {
    pub id: String,
    pub label: String,
}

/// One cell, in row-major order over `ranks`.
#[derive(Debug, Deserialize)]
pub struct Cell {
    pub hand: String,
    pub combos: u32,
    pub weights: BTreeMap<String, f64>,
}

/// Horizontal pitch of the gate's dependency row: a 100-wide box and a gap.
const W_GAP: i32 = 130;

impl Gate {
    /// The nodes present at `chapter`: each from its `from` chapter onward.
    /// An unknown chapter has none — the root stands alone.
    #[must_use]
    pub fn at(&self, chapter: &str) -> Vec<&GateNode> {
        let index = |s: &str| self.states.iter().position(|x| x == s);
        let Some(now) = index(chapter) else {
            return Vec::new();
        };
        self.nodes
            .iter()
            .filter(|n| n.from.as_deref().and_then(index).is_some_and(|i| i <= now))
            .collect()
    }
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// The fixture holds only 0, 0.5 and 1. Written as fixed strings so native
/// and wasm builds cannot format a float two ways.
fn weight(w: f64) -> &'static str {
    if w >= 1.0 {
        "1"
    } else if w > 0.0 {
        "0.5"
    } else {
        "0"
    }
}

/// One box of the gate: where it sits, how wide, and its two colours.
struct Shape<'a> {
    class: &'a str,
    x: i32,
    y: i32,
    width: i32,
    fill: &'a str,
    ink: &'a str,
}

fn node(out: &mut String, n: &GateNode, b: &Shape<'_>) {
    out.push_str(&format!(
        "  <g class=\"{class}\" data-node=\"{id}\" data-detail=\"{detail}\">\n    <rect x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"40\" rx=\"6\" fill=\"{fill}\" stroke=\"#2d3748\"/>\n    <text x=\"{cx}\" y=\"{ty}\" text-anchor=\"middle\" font-family=\"sans-serif\" font-size=\"14\" fill=\"{ink}\">{id}</text>\n  </g>\n",
        class = b.class,
        id = esc(&n.id),
        detail = esc(&n.detail),
        x = b.x,
        y = b.y,
        w = b.width,
        fill = b.fill,
        ink = b.ink,
        cx = b.x + b.width / 2,
        ty = b.y + 25,
    ));
}

/// The gate at `chapter`, as M3 draws it by hand.
#[must_use]
pub fn gate(gate: &Gate, chapter: &str) -> String {
    let nodes = gate.at(chapter);
    let n = i32::try_from(nodes.len()).unwrap_or(0);
    let w = (n * W_GAP + 30).max(300);
    let row = n * W_GAP - 30;
    let start = (w - row) / 2;
    let mid = w / 2;
    let deps: Vec<&str> = nodes.iter().map(|n| n.id.as_str()).collect();
    let mut s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} 190\" width=\"{w}\" height=\"190\" class=\"pk-figure\" data-figure=\"gate\" data-state=\"{st}\" data-states=\"{states}\" role=\"img\" aria-label=\"The gate at {st}: {root} depends on {deps}\">\n",
        st = esc(chapter),
        states = esc(&gate.states.join(" ")),
        root = esc(&gate.root.id),
        deps = esc(&deps.join(", ")),
    );
    for k in 0..n {
        let cx = start + k * W_GAP + 50;
        s.push_str(&format!(
            "  <line class=\"edge\" x1=\"{mid}\" y1=\"60\" x2=\"{cx}\" y2=\"130\" stroke=\"#718096\" stroke-width=\"2\"/>\n"
        ));
    }
    let root = Shape {
        class: "node root",
        x: mid - 60,
        y: 20,
        width: 120,
        fill: "#2d3748",
        ink: "#ffffff",
    };
    node(&mut s, &gate.root, &root);
    for (k, child) in (0..).zip(&nodes) {
        let b = Shape {
            class: "node",
            x: start + k * W_GAP,
            y: 130,
            width: 100,
            fill: "#edf2f7",
            ink: "#1a202c",
        };
        node(&mut s, child, &b);
    }
    s.push_str("</svg>\n");
    s
}

/// The 13×13 grid at `view`, with `hover` outlined when given.
#[must_use]
pub fn range_grid(ranges: &Ranges, view: &str, hover: Option<&str>) -> String {
    let (full, half) = if view == "bb" {
        ("#b7791f", "#f6e05e")
    } else {
        ("#2f855a", "#9ae6b4")
    };
    let label = ranges
        .views
        .iter()
        .find(|v| v.id == view)
        .map_or(view, |v| v.label.as_str());
    let states: Vec<&str> = ranges.views.iter().map(|v| v.id.as_str()).collect();
    let mut s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 388 388\" width=\"388\" height=\"388\" class=\"pk-figure\" data-figure=\"grid\" data-state=\"{v}\" data-states=\"{st}\" role=\"img\" aria-label=\"Hand range grid, {l}\">\n",
        v = esc(view),
        st = esc(&states.join(" ")),
        l = esc(label),
    );
    for (k, c) in (0_i32..).zip(&ranges.cells) {
        let (x, y) = (30 * (k % 13), 30 * (k / 13));
        let w = weight(c.weights.get(view).copied().unwrap_or(0.0));
        let fill = match w {
            "1" => full,
            "0.5" => half,
            _ => "#edf2f7",
        };
        let ink = if w == "1" { "#ffffff" } else { "#1a202c" };
        let outline = if hover == Some(c.hand.as_str()) {
            " stroke=\"#1a202c\" stroke-width=\"2\""
        } else {
            ""
        };
        s.push_str(&format!(
            "  <g class=\"cell\" data-hand=\"{h}\" data-combos=\"{n}\" data-weight=\"{w}\">\n    <rect x=\"{x}\" y=\"{y}\" width=\"28\" height=\"28\" rx=\"3\" fill=\"{fill}\"{outline}/>\n    <text x=\"{tx}\" y=\"{ty}\" text-anchor=\"middle\" font-family=\"sans-serif\" font-size=\"9\" fill=\"{ink}\">{h}</text>\n  </g>\n",
            h = esc(&c.hand),
            n = c.combos,
            tx = x + 14,
            ty = y + 18,
        ));
    }
    s.push_str("</svg>\n");
    s
}

/// The browser's entry points: the same functions, behind JSON strings.
/// Bad JSON draws nothing; the page keeps the picture it has.
#[cfg(target_arch = "wasm32")]
mod web {
    use wasm_bindgen::prelude::wasm_bindgen;

    #[wasm_bindgen]
    #[must_use]
    pub fn gate_svg(gate_json: &str, chapter: &str) -> String {
        serde_json::from_str::<super::Gate>(gate_json)
            .map(|g| super::gate(&g, chapter))
            .unwrap_or_default()
    }

    #[wasm_bindgen]
    #[must_use]
    pub fn range_grid_svg(ranges_json: &str, view: &str, hover: Option<String>) -> String {
        serde_json::from_str::<super::Ranges>(ranges_json)
            .map(|r| super::range_grid(&r, view, hover.as_deref()))
            .unwrap_or_default()
    }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod tests {
    use super::*;

    fn fixture_gate() -> Gate {
        serde_json::from_str(include_str!("../../gate.json")).unwrap()
    }

    fn fixture_ranges() -> Ranges {
        serde_json::from_str(include_str!("../../ranges.json")).unwrap()
    }

    #[test]
    fn gate__reproduces_the_authored_m3_svgs() {
        // M3 was drawn by hand; M7 draws it from data. Same bytes, so the
        // scorecard compares methods, not pictures.
        let g = fixture_gate();
        assert_eq!(gate(&g, "ch02"), include_str!("../../m3/gate-ch02.svg"));
        assert_eq!(gate(&g, "ch03"), include_str!("../../m3/gate-ch03.svg"));
        assert_eq!(gate(&g, "ch05"), include_str!("../../m3/gate-ch05.svg"));
    }

    #[test]
    fn range_grid__reproduces_the_m3_grids() {
        let r = fixture_ranges();
        assert_eq!(
            range_grid(&r, "btn", None),
            include_str!("../../m3/grid-btn.svg")
        );
        assert_eq!(
            range_grid(&r, "bb", None),
            include_str!("../../m3/grid-bb.svg")
        );
    }

    #[test]
    fn range_grid__hover_outlines_one_cell_only() {
        let r = fixture_ranges();
        let svg = range_grid(&r, "btn", Some("AKs"));
        assert_eq!(svg.matches("stroke=\"#1a202c\"").count(), 1);
        assert!(svg.contains("data-hand=\"AKs\""));
    }

    #[test]
    fn gate__an_unknown_chapter_draws_the_root_alone() {
        let svg = gate(&fixture_gate(), "ch99");
        assert!(svg.contains("data-node=\"ayce\""));
        assert!(!svg.contains("data-node=\"build\""));
    }

    #[test]
    fn detail_text_is_escaped() {
        let g: Gate = serde_json::from_str(
            r#"{"root":{"id":"a","detail":"x < y & \"z\""},"nodes":[],"states":["s"]}"#,
        )
        .unwrap();
        assert!(gate(&g, "s").contains("x &lt; y &amp; &quot;z&quot;"));
    }
}
