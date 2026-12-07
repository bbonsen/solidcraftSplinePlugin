//! Draws one tile per profile type, as the finished part, in a landscape grid:
//! `cargo run --example overview -- out.svg`. The README's first picture.

#[allow(dead_code)]
#[path = "preview.rs"]
mod preview;
#[allow(dead_code)]
#[path = "hirth_preview.rs"]
mod hirth_view;

use solidcraft_spline::geom::{Kind, Spec, plan};
use solidcraft_spline::hirth::{self, HirthSpec};
use std::fmt::Write;

// SolidCraft's icon palette: active fill and edge, ink for text.
const FILL: &str = "#b9ddf8";
const EDGE: &str = "#236ead";
const INK: &str = "#34465b";

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "overview.svg".into());
    let tiles: Vec<(&str, &str, Option<Spec>)> = vec![
        ("Involute", "ISO 4156 / DIN 5480", Some(Spec { kind: Kind::Involute, count: 20, module: 1.0, ..Spec::default() })),
        ("Straight-sided", "ISO 14, 6 × 23 × 26", Some(Spec { kind: Kind::StraightSided, count: 6, minor: Some(23.0), major: Some(26.0), width: 6.0, ..Spec::default() })),
        ("Serration", "straight flanks, 90°", Some(Spec { kind: Kind::Serration, count: 28, minor: Some(22.4), major: Some(24.0), ..Spec::default() })),
        ("Polygon", "P3G / P4C style", Some(Spec { kind: Kind::Polygon, count: 3, minor: Some(21.0), major: Some(25.0), ..Spec::default() })),
        ("Rounded polygon", "square, hex…", Some(Spec { kind: Kind::RoundedPolygon, count: 6, minor: Some(20.0), corner_radius: 1.5, ..Spec::default() })),
        ("Lobed", "hexalobular", Some(Spec { kind: Kind::Lobed, count: 6, minor: Some(17.0), major: Some(24.0), ..Spec::default() })),
        ("Internal", "any type, in a hub or bore", Some(Spec { kind: Kind::Involute, count: 20, module: 1.0, internal: true, ..Spec::default() })),
        ("Hirth joint", "face teeth", None),
    ];
    let (cols, cell_w, cell_h) = (4usize, 250.0, 250.0);
    let rows = tiles.len().div_ceil(cols);
    let (w, h) = (cell_w * cols as f64, cell_h * rows as f64);
    let s = 6.6; // px per mm for the 2D tiles; the stock is Ø26
    let mut svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" font-family="Helvetica, Arial, sans-serif"><rect width="100%" height="100%" fill="#ffffff"/>
"##
    );
    for (i, (title, sub, spec)) in tiles.iter().enumerate() {
        let (x0, y0) = (cell_w * (i % cols) as f64, cell_h * (i / cols) as f64);
        let (cx, cy) = (x0 + cell_w / 2.0, y0 + 106.0);
        match spec {
            Some(spec) => {
                let p = plan(spec, None, Some(13.0)).unwrap_or_else(|e| panic!("{title}: {e}"));
                // The finished part: the stock with every cut masked out. The cut outlines, drawn
                // twice as wide under the same mask, leave a crisp edge only where material remains.
                let stock = 13.0 * s;
                let cuts: String = p.stages.iter().map(|st| format!(r##"<path d="{}" fill="#000" fill-rule="evenodd"/>"##, preview::path(&st.curves, s, cx, cy))).collect();
                let edges: String = p.stages.iter().map(|st| format!(r#"<path d="{}" fill="none" stroke="{EDGE}" stroke-width="3" stroke-linejoin="round"/>"#, preview::path(&st.curves, s, cx, cy))).collect();
                writeln!(svg, r##"<mask id="m{i}"><rect x="{x0}" y="{y0}" width="{cell_w}" height="{cell_h}" fill="#fff"/>{cuts}</mask>"##).unwrap();
                writeln!(svg, r#"<clipPath id="c{i}"><circle cx="{cx}" cy="{cy}" r="{stock}"/></clipPath>"#).unwrap();
                writeln!(svg, r#"<g mask="url(#m{i})" clip-path="url(#c{i})"><circle cx="{cx}" cy="{cy}" r="{stock}" fill="{FILL}" stroke="{EDGE}" stroke-width="1.5"/>{edges}</g>"#).unwrap();
            }
            None => {
                let p = hirth::plan(&HirthSpec { teeth: 18, outer: 60.0, inner: 34.0, flank_angle: 60.0, rotation: 0.0 }).unwrap();
                let blue = [0.72, 0.85, 0.97];
                let faces = hirth_view::part(&p, 9.0, blue, &|r, t, z| [r * t.cos(), r * t.sin(), z]);
                hirth_view::render(&mut svg, &faces, 0.35, 0.62, 3.0, cx, cy + 6.0);
            }
        }
        writeln!(svg, r#"<text x="{cx}" y="{}" text-anchor="middle" font-size="17" font-weight="600" fill="{INK}">{title}</text>"#, y0 + 216.0).unwrap();
        writeln!(svg, r#"<text x="{cx}" y="{}" text-anchor="middle" font-size="13" fill="{INK}" fill-opacity="0.75">{sub}</text>"#, y0 + 235.0).unwrap();
    }
    svg.push_str("</svg>\n");
    std::fs::write(&out, svg).expect("write the SVG");
    println!("wrote {out}");
}
