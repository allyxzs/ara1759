//! Deterministic tatami throw-arc chart of the demo plan.
use crate::nucleo::{analyze, demo_input};

pub fn grafico_svg() -> String {
    let r = analyze(demo_input());
    let vals = &r.hero_values;
    let mx = *vals.iter().max().unwrap_or(&1).max(&1) as f64;
    let sub = r.metrics.iter().map(|(k, v)| format!("{} {}", k, v)).collect::<Vec<_>>().join(" · ");
    let mut s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 760 420\"><rect width=\"760\" height=\"420\" rx=\"24\" fill=\"#161204\"/><text x=\"36\" y=\"52\" font-family=\"sans-serif\" font-size=\"26\" font-weight=\"700\" fill=\"#fefce8\">ARA 1759 — Judo Throw Notebook</text><text x=\"36\" y=\"90\" font-family=\"sans-serif\" font-size=\"16\" fill=\"#d8c690\">{}</text>",
        sub);
    // Tatami mat with one throw arc per planned item.
    s += &format!("<rect x=\"60\" y=\"130\" width=\"640\" height=\"220\" rx=\"14\" fill=\"none\" stroke=\"#facc15\" stroke-width=\"3\" opacity=\"0.65\"/>");
    s += &format!("<rect x=\"240\" y=\"170\" width=\"280\" height=\"140\" fill=\"none\" stroke=\"#facc15\" stroke-width=\"2\" stroke-dasharray=\"7 8\" opacity=\"0.5\"/>");
    let n = vals.len().max(1);
    for (i, v) in vals.iter().enumerate() {
        let x = 95.0 + i as f64 * 560.0 / (n.saturating_sub(1).max(1)) as f64;
        let h = 45.0 + 120.0 * (*v as f64 / mx);
        s += &format!(
            "<path d=\"M{:.0} 330 Q {:.0} {:.0} {:.0} 330\" fill=\"none\" stroke=\"#facc15\" stroke-width=\"5\" stroke-linecap=\"round\" opacity=\"{:.2}\"/><circle cx=\"{:.0}\" cy=\"330\" r=\"6\" fill=\"#fefce8\"/>",
            x, x + 26.0, 330.0 - h, x + 52.0, 0.45 + 0.55 * (i + 1) as f64 / n as f64, x);
    }
    s += &format!("<text x=\"36\" y=\"392\" font-family=\"sans-serif\" font-size=\"15\" fill=\"#d8c690\">arc height = difficulty · ukemi before every throw</text></svg>\n");
    s
}
