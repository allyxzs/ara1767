//! Deterministic SVG chart of the demo weekly split.
use crate::nucleo::{build, demo_input};
pub fn grafico_svg() -> String {
    let r = build(demo_input());
    let vals = [r.tactics, r.openings, r.endgame, r.games];
    let labels = ["Tactics", "Openings", "Endgames", "Games"];
    let mx = vals.iter().cloned().fold(1.0f64, f64::max);
    let mut bars = String::new();
    for (i, (v, lab)) in vals.iter().zip(labels.iter()).enumerate() {
        let h = 220.0 * v / mx;
        let x = 70 + i * 165;
        bars += &format!("<rect x=\"{}\" y=\"{:.0}\" width=\"105\" height=\"{:.0}\" rx=\"14\" fill=\"#f87171\" opacity=\"{:.2}\"/>", x, 300.0 - h, h, 0.45 + 0.16 * i as f64);
        bars += &format!("<text x=\"{}\" y=\"332\" text-anchor=\"middle\" fill=\"#e7edf7\" font-size=\"16\">{}</text>", x + 52, lab);
        bars += &format!("<text x=\"{}\" y=\"{:.0}\" text-anchor=\"middle\" fill=\"#ffffff\" font-size=\"18\" font-weight=\"bold\">{:.0} min</text>", x + 52, 286.0 - h, v);
    }
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 720 370\"><rect width=\"720\" height=\"370\" fill=\"#0a0d14\"/><text x=\"40\" y=\"46\" fill=\"#f3f6fb\" font-size=\"24\" font-weight=\"bold\">ARA 1767 — weekly training split</text>{}</svg>\n", bars)
}
