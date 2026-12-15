//! Renders a Hirth joint as shaded SVG from the plugin's own geometry (`hirth::plan`):
//! `cargo run --example hirth_preview -- out.svg`.
//!
//! Left: one face as the plugin cuts it. Right: two identical parts, the upper one turned over and
//! by half a pitch, meshed. The surface is rebuilt from the plan exactly as the cuts make it: the
//! tip cone, and per space the ruled loft between the two sections.

use solidcraft_spline::hirth::{HirthPlan, HirthSpec, plan};
use std::f64::consts::PI;
use std::fmt::Write;

pub type V = [f64; 3];

pub struct Face {
    pub pts: Vec<V>,
    pub rgb: [f64; 3],
}

/// The loft section at distance `x` along a space's centre line: (root half width, root height,
/// top half width, top height). The loft is ruled, so the vertices move linearly with `x`.
fn section(p: &HirthPlan, x: f64) -> (f64, f64, f64, f64) {
    let t = (x - p.inner_at) / (p.outer_at - p.inner_at);
    let at = |k: usize, c: usize| p.inner[k][c] + t * (p.outer[k][c] - p.inner[k][c]);
    (at(3, 0), at(3, 1), at(2, 0), at(2, 1))
}

fn cone(p: &HirthPlan, r: f64) -> f64 {
    let (a, b) = (p.cone[0], p.cone[1]);
    (a[1] + (b[1] - a[1]) / (b[0] - a[0]) * (r - a[0])).min(0.0)
}

/// Height of the cut face at radius `r`, `d` radians from a space's centre line.
fn height(p: &HirthPlan, r: f64, d: f64) -> f64 {
    let (x, y) = (r * d.cos(), (r * d.sin()).abs());
    let c = cone(p, r);
    let (yr, hr, yt, ht) = section(p, x);
    if y >= yt {
        return c;
    }
    let floor = if y <= yr { hr } else { hr + (y - yr) / (yt - yr) * (ht - hr) };
    floor.min(c)
}

fn bisect(mut lo: f64, mut hi: f64, f: impl Fn(f64) -> bool) -> f64 {
    // f(lo) is true, f(hi) is false.
    for _ in 0..60 {
        let m = 0.5 * (lo + hi);
        if f(m) { lo = m } else { hi = m }
    }
    0.5 * (lo + hi)
}

/// The face's profile at radius `r` as (angle, height), one revolution, closed by the caller.
fn profile(p: &HirthPlan, r: f64, sub: usize) -> Vec<[f64; 2]> {
    let z = p.teeth as f64;
    let half = PI / z;
    // Where the root ends and where the flank meets the tip cone, as angles from the centre line.
    let root = bisect(0.0, half, |d| {
        let (yr, ..) = section(p, r * d.cos());
        r * d.sin() <= yr
    });
    let top = bisect(root, half, |d| height(p, r, d) < cone(p, r) - 1e-9);
    let mut out = Vec::new();
    for k in 0..p.teeth {
        let a = p.start + 2.0 * PI * k as f64 / z;
        // Space k from its left top edge to its right one, then the tooth tip to the next space.
        let marks = [-top, -root, root, top, 2.0 * half - top];
        for w in marks.windows(2) {
            for i in 0..sub {
                let d = w[0] + (w[1] - w[0]) * i as f64 / sub as f64;
                let rel = if d > half { d - 2.0 * half } else { d };
                out.push([a + d, height(p, r, rel)]);
            }
        }
    }
    out
}

/// Top face, outer and inner walls, and the bottom ring of one part. `map` places a point given
/// as (radius, angle, height).
pub fn part(p: &HirthPlan, thick: f64, rgb: [f64; 3], map: &dyn Fn(f64, f64, f64) -> V) -> Vec<Face> {
    let (ri, ro) = (p.sizes.minor / 2.0, p.sizes.major / 2.0);
    let rings = 10;
    let profiles: Vec<Vec<[f64; 2]>> = (0..=rings)
        .map(|j| profile(p, ri + (ro - ri) * j as f64 / rings as f64, 3))
        .collect();
    let radius = |j: usize| ri + (ro - ri) * j as f64 / rings as f64;
    let n = profiles[0].len();
    let mut faces = Vec::new();
    let mut quad = |pts: [V; 4]| faces.push(Face { pts: pts.to_vec(), rgb });
    for j in 0..rings {
        for i in 0..n {
            let i2 = (i + 1) % n;
            let (a, b) = (profiles[j][i], profiles[j][i2]);
            let (c, d) = (profiles[j + 1][i2], profiles[j + 1][i]);
            quad([map(radius(j), a[0], a[1]), map(radius(j + 1), d[0], d[1]), map(radius(j + 1), c[0], c[1]), map(radius(j), b[0], b[1])]);
        }
    }
    for i in 0..n {
        let i2 = (i + 1) % n;
        let (a, b) = (profiles[rings][i], profiles[rings][i2]);
        quad([map(ro, a[0], a[1]), map(ro, a[0], -thick), map(ro, b[0], -thick), map(ro, b[0], b[1])]);
        let (a, b) = (profiles[0][i], profiles[0][i2]);
        quad([map(ri, b[0], b[1]), map(ri, b[0], -thick), map(ri, a[0], -thick), map(ri, a[0], a[1])]);
        quad([map(ri, a[0], -thick), map(ri, b[0], -thick), map(ro, b[0], -thick), map(ro, a[0], -thick)]);
    }
    faces
}

fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn norm(a: V) -> V {
    let l = dot(a, a).sqrt().max(1e-12);
    [a[0] / l, a[1] / l, a[2] / l]
}

/// Draws the faces with back-face culling, a painter's sort and Lambert shading.
pub fn render(svg: &mut String, faces: &[Face], az: f64, el: f64, scale: f64, ox: f64, oy: f64) {
    let (ca, sa, ce, se) = (az.cos(), az.sin(), el.cos(), el.sin());
    // Camera frame: u to the right, v away from the viewer (horizontal), Z up.
    let view = |p: V| -> (f64, f64, f64) {
        let u = p[0] * ca - p[1] * sa;
        let v = p[0] * sa + p[1] * ca;
        (u, v * se + p[2] * ce, v * ce - p[2] * se)
    };
    let to_viewer = norm([-sa * ce, -ca * ce, se]);
    let light = norm([-0.45, -0.6, 0.9]);
    let mut drawn: Vec<(f64, String)> = Vec::new();
    for f in faces {
        let n = norm(cross(sub(f.pts[1], f.pts[0]), sub(f.pts[2], f.pts[0])));
        let n = if dot(n, n) < 0.5 { norm(cross(sub(f.pts[2], f.pts[1]), sub(f.pts[3], f.pts[1]))) } else { n };
        if dot(n, to_viewer) <= 0.0 {
            continue;
        }
        let shade = 0.42 + 0.58 * dot(n, light).max(0.0);
        let c: Vec<u8> = f.rgb.iter().map(|v| (v * shade * 255.0).round().clamp(0.0, 255.0) as u8).collect();
        let col = format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]);
        let mut d = String::new();
        let mut depth = 0.0;
        for (i, p) in f.pts.iter().enumerate() {
            let (x, y, z) = view(*p);
            depth += z;
            write!(d, "{}{:.2} {:.2}", if i == 0 { "M" } else { " L" }, ox + x * scale, oy - y * scale).unwrap();
        }
        drawn.push((depth / f.pts.len() as f64, format!(r#"<path d="{d} Z" fill="{col}" stroke="{col}" stroke-width="0.6" stroke-linejoin="round"/>"#)));
    }
    drawn.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (_, s) in drawn {
        svg.push_str(&s);
        svg.push('\n');
    }
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "hirth.svg".into());
    let p = plan(&HirthSpec { teeth: 18, outer: 60.0, inner: 34.0, flank_angle: 60.0, rotation: 0.0 }).unwrap();
    // Height of the pitch apex: where the tip cone, extended, meets the axis.
    let (a, b) = (p.cone[0], p.cone[1]);
    let apex = a[1] - (b[1] - a[1]) / (b[0] - a[0]) * a[0];
    let blue = [0.72, 0.85, 0.97];
    let grey = [0.80, 0.84, 0.88];
    let thick = 9.0;
    let polar = |r: f64, t: f64, h: f64| -> V { [r * t.cos(), r * t.sin(), h] };
    let (w, h) = (980.0, 370.0);
    let mut svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}" font-family="Helvetica, Arial, sans-serif" font-size="15">
<rect width="{w}" height="{h}" fill="#ffffff"/>
"##
    );
    // One face, as cut.
    let one = part(&p, thick, blue, &|r, t, z| polar(r, t, z));
    render(&mut svg, &one, 0.35, 0.62, 6.2, 240.0, 160.0);
    // Two identical parts meshed: the upper one is turned over (heights mirrored about the pitch
    // apex, angles mirrored) and turned by half a pitch.
    let turn = PI / p.teeth as f64;
    let mut two = part(&p, thick, blue, &|r, t, z| polar(r, t, z));
    two.extend(part(&p, thick, grey, &|r, t, z| polar(r, -t + turn, 2.0 * apex - z)));
    render(&mut svg, &two, 0.35, 0.3, 6.2, 730.0, 175.0);
    writeln!(svg, r##"<text x="240" y="352" text-anchor="middle" fill="#34465b">Hirth face, 18 teeth, 60° flanks, Ø60 / Ø34</text>"##).unwrap();
    writeln!(svg, r##"<text x="730" y="352" text-anchor="middle" fill="#34465b">Two identical parts, one turned by 180/18 = 10°</text>"##).unwrap();
    svg.push_str("</svg>\n");
    std::fs::write(&out, svg).unwrap();
    println!("wrote {out}");
}
