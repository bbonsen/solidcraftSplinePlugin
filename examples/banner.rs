//! The README banner (1280 × 720, 16:9): `cargo run --release --example banner -- out.svg`.
//!
//! A small 3D scene of parts as the plugin cuts them (splined shafts, a splined hub and a Hirth
//! ring), each built from the plugin's own geometry: the 2D plans are turned into outlines by
//! tracing where material remains, then extruded.

#[allow(dead_code)]
#[path = "preview.rs"]
mod preview;
#[allow(dead_code)]
#[path = "hirth_preview.rs"]
mod hirth_view;

use solidcraft_spline::geom::{Curve, Kind, P, Spec, plan};
use solidcraft_spline::hirth::{self, HirthSpec};
use std::f64::consts::TAU;
use std::fmt::Write;

type V = [f64; 3];

const W: f64 = 1280.0;
const H: f64 = 720.0;

/// The loops of a cut stage as closed polylines.
fn loops(curves: &[Curve]) -> Vec<Vec<P>> {
    let mut out: Vec<Vec<P>> = Vec::new();
    let mut last: Option<P> = None;
    for c in curves {
        if let Curve::Circle { center, radius } = c {
            out.push((0..180).map(|i| {
                let a = TAU * i as f64 / 180.0;
                [center[0] + radius * a.cos(), center[1] + radius * a.sin()]
            }).collect());
            last = None;
            continue;
        }
        let pts = match c {
            Curve::Line(p) | Curve::Spline { points: p, .. } => p.clone(),
            Curve::Arc { start, through, end } => preview::arc_points(*start, *through, *end),
            Curve::Circle { .. } => unreachable!(),
        };
        if last != Some(c.first()) || out.is_empty() {
            out.push(Vec::new());
        }
        out.last_mut().unwrap().extend(pts);
        last = Some(c.last());
        if matches!(c, Curve::Spline { periodic: true, .. }) {
            last = None;
        }
    }
    out
}

fn inside(loops: &[Vec<P>], p: P) -> bool {
    // Even-odd over all loops of one stage, as the sketch profile is.
    let mut odd = false;
    for l in loops {
        let n = l.len();
        for i in 0..n {
            let (a, b) = (l[i], l[(i + 1) % n]);
            if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
                odd = !odd;
            }
        }
    }
    odd
}

/// The boundary radius at each angle where material starts (`from_inside` false: walking out from
/// a hole) or ends (walking out from solid). The profiles are star-shaped about the axis.
fn trace(stages: &[Vec<Vec<P>>], stock: f64, from_solid: bool, n: usize) -> Vec<P> {
    let solid = |p: P| (p[0] * p[0] + p[1] * p[1]).sqrt() < stock && !stages.iter().any(|s| inside(s, p));
    (0..n)
        .map(|i| {
            let a = TAU * i as f64 / n as f64;
            let at = |r: f64| [r * a.cos(), r * a.sin()];
            let (mut lo, mut hi) = (0.2, 0.2);
            while hi < stock + 1.0 && solid(at(hi)) == from_solid {
                lo = hi;
                hi += 0.15;
            }
            for _ in 0..30 {
                let m = 0.5 * (lo + hi);
                if solid(at(m)) == from_solid { lo = m } else { hi = m }
            }
            at(0.5 * (lo + hi))
        })
        .collect()
}

struct Face {
    rings: Vec<Vec<V>>,
    rgb: [f64; 3],
    cap: bool,
}

struct Object {
    faces: Vec<Face>,
    at: V,
    radius: f64,
}

fn extrude(outer: &[P], hole: Option<&[P]>, height: f64, rgb: [f64; 3], at: V) -> Object {
    let p3 = |p: P, z: f64| [at[0] + p[0], at[1] + p[1], at[2] + z];
    let mut faces = Vec::new();
    let mut walls = |ring: &[P], inward: bool| {
        let n = ring.len();
        for i in 0..n {
            let (a, b) = (ring[i], ring[(i + 1) % n]);
            let q = if inward { [p3(b, height), p3(b, 0.0), p3(a, 0.0), p3(a, height)] } else { [p3(a, height), p3(a, 0.0), p3(b, 0.0), p3(b, height)] };
            faces.push(Face { rings: vec![q.to_vec()], rgb, cap: false });
        }
    };
    walls(outer, false);
    if let Some(h) = hole {
        walls(h, true);
    }
    let mut rings = vec![outer.iter().map(|p| p3(*p, height)).collect::<Vec<_>>()];
    if let Some(h) = hole {
        rings.push(h.iter().map(|p| p3(*p, height)).collect());
    }
    faces.push(Face { rings, rgb, cap: true });
    let radius = outer.iter().map(|p| (p[0] * p[0] + p[1] * p[1]).sqrt()).fold(0.0, f64::max);
    Object { faces, at, radius }
}

fn shaft(spec: Spec, height: f64, rgb: [f64; 3], at: V) -> Object {
    let p = plan(&spec, None, Some(13.0)).unwrap();
    let stages: Vec<_> = p.stages.iter().map(|s| loops(&s.curves)).collect();
    let outline = trace(&stages, 13.0, true, 1440);
    extrude(&outline, None, height, rgb, at)
}

fn hub(spec: Spec, outer: f64, height: f64, rgb: [f64; 3], at: V) -> Object {
    let p = plan(&Spec { internal: true, ..spec }, None, Some(13.0)).unwrap();
    let stages: Vec<_> = p.stages.iter().map(|s| loops(&s.curves)).collect();
    let hole = trace(&stages, outer, false, 1440);
    let rim: Vec<P> = (0..360).map(|i| {
        let a = TAU * i as f64 / 360.0;
        [outer * a.cos(), outer * a.sin()]
    }).collect();
    extrude(&rim, Some(&hole), height, rgb, at)
}

fn hirth_ring(rgb: [f64; 3], at: V) -> Object {
    let p = hirth::plan(&HirthSpec { teeth: 16, outer: 46.0, inner: 26.0, flank_angle: 60.0, rotation: 0.0 }).unwrap();
    let thick = 12.0;
    let faces = hirth_view::part(&p, thick, rgb, &|r, t, z| [at[0] + r * t.cos(), at[1] + r * t.sin(), at[2] + thick + z]);
    Object { faces: faces.into_iter().map(|f| Face { rings: vec![f.pts], rgb: f.rgb, cap: false }).collect(), at, radius: 23.0 }
}

struct Camera {
    az: f64,
    el: f64,
    scale: f64,
    ox: f64,
    oy: f64,
}

impl Camera {
    /// Screen x, screen y and depth (larger is farther).
    fn view(&self, p: V) -> (f64, f64, f64) {
        let (ca, sa, ce, se) = (self.az.cos(), self.az.sin(), self.el.cos(), self.el.sin());
        let u = p[0] * ca - p[1] * sa;
        let v = p[0] * sa + p[1] * ca;
        (self.ox + u * self.scale, self.oy - (v * se + p[2] * ce) * self.scale, v * ce - p[2] * se)
    }
    fn to_viewer(&self) -> V {
        norm([-self.az.sin() * self.el.cos(), -self.az.cos() * self.el.cos(), self.el.sin()])
    }
}

fn norm(a: V) -> V {
    let l = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt().max(1e-12);
    [a[0] / l, a[1] / l, a[2] / l]
}

fn normal(pts: &[V]) -> V {
    // Newell's method: robust for any planar polygon.
    let mut n = [0.0; 3];
    for i in 0..pts.len() {
        let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
        n[0] += (a[1] - b[1]) * (a[2] + b[2]);
        n[1] += (a[2] - b[2]) * (a[0] + b[0]);
        n[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    norm(n)
}

fn hex(rgb: [f64; 3], k: f64) -> String {
    let c: Vec<u8> = rgb.iter().map(|v| (v * k * 255.0).round().clamp(0.0, 255.0) as u8).collect();
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

fn draw(svg: &mut String, cam: &Camera, objects: &[Object]) {
    let eye = cam.to_viewer();
    let light = norm([-0.5, -0.35, 0.85]);
    // Soft contact shadows first, then the objects from the back to the front.
    for o in objects {
        let ring: String = (0..48).map(|i| {
            let a = TAU * i as f64 / 48.0;
            let (x, y, _) = cam.view([o.at[0] + 1.15 * o.radius * a.cos() + 3.0, o.at[1] + 1.15 * o.radius * a.sin() + 2.0, o.at[2]]);
            format!("{}{x:.1} {y:.1}", if i == 0 { "M" } else { " L" })
        }).collect();
        writeln!(svg, r##"<path d="{ring} Z" fill="#1c3550" opacity="0.16" filter="url(#soft)"/>"##).unwrap();
    }
    let mut order: Vec<&Object> = objects.iter().collect();
    order.sort_by(|a, b| cam.view(b.at).2.total_cmp(&cam.view(a.at).2));
    for o in order {
        let mut drawn: Vec<(f64, String)> = Vec::new();
        for f in &o.faces {
            let n = normal(&f.rings[0]);
            let facing = n[0] * eye[0] + n[1] * eye[1] + n[2] * eye[2];
            if facing <= 0.0 {
                continue;
            }
            let lit = (n[0] * light[0] + n[1] * light[1] + n[2] * light[2]).max(0.0);
            // A touch of rim light on faces turned away from the key light keeps the sides readable.
            let k = 0.5 + 0.5 * lit + 0.12 * (1.0 - facing).powi(2);
            let col = hex(f.rgb, k);
            let mut d = String::new();
            let mut depth = 0.0;
            let mut count = 0.0;
            for ring in &f.rings {
                for (i, p) in ring.iter().enumerate() {
                    let (x, y, z) = cam.view(*p);
                    depth += z;
                    count += 1.0;
                    write!(d, "{}{x:.2} {y:.2}", if i == 0 { "M" } else { " L" }).unwrap();
                }
                d.push_str(" Z ");
            }
            let path = if f.cap {
                format!(r#"<path d="{d}" fill="{col}" fill-rule="evenodd" stroke="{}" stroke-width="1" stroke-linejoin="round"/>"#, hex(f.rgb, 0.55))
            } else {
                format!(r#"<path d="{d}" fill="{col}" stroke="{col}" stroke-width="0.7" stroke-linejoin="round"/>"#)
            };
            // Seen from above, a top face is never hidden by its own part's walls: draw it last.
            drawn.push((if f.cap { f64::NEG_INFINITY } else { depth / count }, path));
        }
        drawn.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, p) in drawn {
            svg.push_str(&p);
            svg.push('\n');
        }
    }
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "banner.svg".into());
    let steel = [0.80, 0.86, 0.92];
    let blue = [0.66, 0.82, 0.96];
    let deep = [0.52, 0.70, 0.88];
    let objects = vec![
        hirth_ring(deep, [-34.0, 44.0, 0.0]),
        shaft(Spec { kind: Kind::Polygon, count: 3, minor: Some(21.0), major: Some(25.0), ..Spec::default() }, 20.0, steel, [18.0, 46.0, 0.0]),
        shaft(Spec { kind: Kind::Lobed, count: 6, minor: Some(17.0), major: Some(24.0), ..Spec::default() }, 16.0, blue, [54.0, 34.0, 0.0]),
        hub(Spec { kind: Kind::Involute, count: 20, module: 1.0, ..Spec::default() }, 19.0, 12.0, blue, [-56.0, 4.0, 0.0]),
        shaft(Spec { kind: Kind::Involute, count: 20, module: 1.0, ..Spec::default() }, 30.0, steel, [-12.0, 8.0, 0.0]),
        shaft(Spec { kind: Kind::Serration, count: 28, minor: Some(22.4), major: Some(24.0), ..Spec::default() }, 22.0, deep, [26.0, 4.0, 0.0]),
        shaft(Spec { kind: Kind::StraightSided, count: 6, minor: Some(23.0), major: Some(26.0), width: 6.0, ..Spec::default() }, 18.0, steel, [-30.0, -32.0, 0.0]),
        shaft(Spec { kind: Kind::RoundedPolygon, count: 6, minor: Some(20.0), corner_radius: 1.5, ..Spec::default() }, 12.0, blue, [10.0, -34.0, 0.0]),
    ];
    let cam = Camera { az: 0.5, el: 0.78, scale: 4.75, ox: 910.0, oy: 408.0 };

    let mut svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}" font-family="Helvetica, Arial, sans-serif">
<defs>
  <pattern id="minor" width="20" height="20" patternUnits="userSpaceOnUse"><path d="M20 0 L0 0 L0 20" fill="none" stroke="#d3dfeb" stroke-width="1"/></pattern>
  <pattern id="major" width="100" height="100" patternUnits="userSpaceOnUse"><rect width="100" height="100" fill="url(#minor)"/><path d="M100 0 L0 0 L0 100" fill="none" stroke="#b9cbdd" stroke-width="1.3"/></pattern>
  <radialGradient id="glow" cx="0.72" cy="0.55" r="0.6"><stop offset="0" stop-color="#ffffff" stop-opacity="0.7"/><stop offset="1" stop-color="#ffffff" stop-opacity="0"/></radialGradient>
  <linearGradient id="fade" x1="0" x2="1"><stop offset="0" stop-color="#f3f7fb"/><stop offset="0.42" stop-color="#f3f7fb" stop-opacity="0.85"/><stop offset="0.6" stop-color="#f3f7fb" stop-opacity="0"/></linearGradient>
  <filter id="soft" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="7"/></filter>
</defs>
<rect width="{W}" height="{H}" fill="#eef3f8"/>
<rect width="{W}" height="{H}" fill="url(#major)"/>
<rect width="{W}" height="{H}" fill="url(#glow)"/>
<rect width="{W}" height="{H}" fill="url(#fade)"/>
"##
    );
    draw(&mut svg, &cam, &objects);
    // The words, on the quiet side of the grid.
    svg.push_str(r##"<g fill="#1d3249" transform="translate(0 40)">
  <rect x="84" y="196" width="10" height="10" fill="#328bd3" transform="rotate(45 89 201)"/>
  <text x="108" y="207" font-size="21" font-weight="700" letter-spacing="4.5" fill="#236ead">SOLIDCRAFT PLUGIN</text>
  <text x="80" y="300" font-size="94" font-weight="800" letter-spacing="-2">Spline</text>
  <text x="80" y="394" font-size="94" font-weight="800" letter-spacing="-2" fill="#328bd3">Design</text>
  <path d="M84 430 L120 430 L130 420 L140 430 L150 420 L160 430 L170 420 L180 430 L216 430" fill="none" stroke="#328bd3" stroke-width="4" stroke-linejoin="round" stroke-linecap="round"/>
  <text x="82" y="478" font-size="23" fill="#4a5f75">Involute · straight-sided · serration</text>
  <text x="82" y="510" font-size="23" fill="#4a5f75">polygon · lobed · Hirth joints</text>
</g>
</svg>
"##);
    std::fs::write(&out, svg).expect("write the SVG");
    println!("wrote {out}");
}
