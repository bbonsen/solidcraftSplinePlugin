//! Hirth joint: radial V-teeth on an end face, whose flanks are planes through one point on the
//! axis (the pitch apex), so the teeth grow in proportion to the radius.
//!
//! Heights are along the axis, measured outward from the selected face (the face is 0, material
//! below). The joint is cut in two steps:
//!
//! 1. **Tip cone:** a revolve cut lowers the face between the inner and outer diameters to the cone
//!    through the pitch apex on which the truncated tooth tips lie. It meets the face at the outer
//!    diameter.
//! 2. **Spaces:** one tooth space is cut by a ruled loft between two cross-sections in planes square
//!    to the space's centre line, one just outside the outer diameter and one just inside the inner.
//!    Every edge of the loft lies in a flank plane, the root plane or the plane above the face, so
//!    the loft's faces are exactly those planes. A circular pattern repeats it.
//!
//! Two identical faces mate when one is turned by half a pitch (`rotation` = 180/z degrees).

use crate::geom::{P, Sizes};
use std::f64::consts::PI;

/// Tooth tips sit at this fraction of the sharp-V half depth above the pitch plane...
pub const TIP: f64 = 0.80;
/// ...and roots this fraction below it, so mating teeth clear each other's roots.
pub const ROOT: f64 = 0.86;

#[derive(Clone, Debug, PartialEq)]
pub struct HirthPlan {
    pub sizes: Sizes,
    /// The tip-cone cut: a closed polygon in (radius, height) for a revolve about the axis.
    pub cone: Vec<P>,
    /// The two loft sections, as closed polygons in their planes: (across, height). Their planes are
    /// square to the space's centre line at these distances from the axis.
    pub outer: Vec<P>,
    pub outer_at: f64,
    pub inner: Vec<P>,
    pub inner_at: f64,
    /// The angle of the first space's centre line, radians.
    pub start: f64,
    pub teeth: u32,
}

/// The right flank of the space centred on angle 0, with the pitch apex at the origin and heights
/// above the pitch plane. `across(x, h)` is the flank's sideways offset in the plane square to the
/// space's centre line at distance `x` from the axis, at height `h`.
#[derive(Clone, Copy, Debug)]
struct Flank {
    phi: f64,
    v: [f64; 3],
}

impl Flank {
    fn new(teeth: u32, flank_angle_deg: f64) -> Flank {
        let phi = -PI / (2.0 * teeth as f64);
        let half = (flank_angle_deg / 2.0).to_radians();
        // Towards the space's centre, square to the pitch line, in the pitch plane.
        let towards = [-phi.sin(), phi.cos()];
        // Up the flank, square to the pitch line, leaning away from the space's centre.
        let v = [-towards[0] * half.sin(), -towards[1] * half.sin(), half.cos()];
        Flank { phi, v }
    }
    /// Sideways offset of the flank at distance `x` along the centre line and height `h`.
    fn across(&self, x: f64, h: f64) -> f64 {
        let b = h / self.v[2];
        let a = (x - b * self.v[0]) / self.phi.cos();
        a * self.phi.sin() + b * self.v[1]
    }
    /// Height of the sharp root (where the two flanks meet) at distance `x`: negative.
    fn root_apex(&self, x: f64) -> f64 {
        let t = self.phi.tan();
        let b = -x * t / (self.v[1] - self.v[0] * t);
        b * self.v[2]
    }
}

pub struct HirthSpec {
    pub teeth: u32,
    pub outer: f64,
    pub inner: f64,
    pub flank_angle: f64,
    pub rotation: f64,
}

pub fn plan(s: &HirthSpec) -> Result<HirthPlan, String> {
    if !(6..=360).contains(&s.teeth) {
        return Err("a Hirth joint needs 6 to 360 teeth".into());
    }
    if !(s.outer.is_finite() && s.outer > 0.0) {
        return Err("a Hirth joint needs its outer diameter (or select the face's outer edge)".into());
    }
    if !(s.inner.is_finite() && s.inner > 0.0 && s.inner < s.outer) {
        return Err("a Hirth joint needs an inner diameter greater than 0 and smaller than the outer diameter".into());
    }
    if !(20.0..=120.0).contains(&s.flank_angle) {
        return Err("the Hirth flank angle must be between 20 and 120 degrees".into());
    }
    let f = Flank::new(s.teeth, s.flank_angle);
    let (ro, ri) = (s.outer / 2.0, s.inner / 2.0);
    // Per unit of distance from the axis: the sharp-V half depth, and the tip and root heights.
    let half = -f.root_apex(1.0);
    let (tip, root) = (TIP * half, -ROOT * half);
    // The pitch apex lies `drop` below the face, where the tip cone meets the face at the outer rim.
    let drop = tip * ro;
    let depth = (tip - root) * ro;
    // How far the cutting tools reach past the rims and above the face.
    let reach = (0.02 * ro).max(0.3).min(0.5 * (ro - ri));
    let above = (0.25 * depth).max(0.5);
    let (xo, xi) = (ro + reach, ri - reach);
    if xi <= 0.0 {
        return Err("the inner diameter is too small: leave a bore of at least 1 mm".into());
    }
    let section = |x: f64| -> Vec<P> {
        // Heights relative to the pitch apex, then shifted so that the face is 0.
        let (h_root, h_top) = (root * x, drop + above);
        let (yr, yt) = (f.across(x, h_root), f.across(x, h_top));
        vec![[yr, h_root - drop], [yt, h_top - drop], [-yt, h_top - drop], [-yr, h_root - drop]]
    };
    let outer = section(xo);
    let inner = section(xi);
    // The spaces of neighbouring teeth must not swallow a tooth at the face (the tip land).
    let pitch_half = PI / s.teeth as f64;
    let land = |x: f64| f.across(x, tip * x).abs() / x;
    if land(ro) >= pitch_half {
        return Err("these Hirth sizes leave no tooth tips: use more teeth or a larger flank angle".into());
    }
    let cone = vec![[xi, tip * xi - drop], [xo, tip * xo - drop], [xo, above], [xi, above]];
    let sizes = Sizes {
        major: s.outer,
        minor: s.inner,
        pitch: None,
        base: None,
        thickness: None,
        notes: vec![
            format!("tooth depth {:.3} mm at the outer diameter, {:.3} mm at the inner", depth, (tip - root) * ri),
            format!("pitch apex {:.3} mm below the face; tips on a cone falling {:.3}° toward the centre", drop, tip.atan().to_degrees()),
            format!("to mate two identical faces, turn one by {:.4}° (half a pitch)", 180.0 / s.teeth as f64),
        ],
    };
    Ok(HirthPlan { sizes, cone, outer, outer_at: xo, inner, inner_at: xi, start: s.rotation.to_radians(), teeth: s.teeth })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec() -> HirthSpec {
        HirthSpec { teeth: 24, outer: 60.0, inner: 40.0, flank_angle: 60.0, rotation: 0.0 }
    }

    #[test]
    fn flanks_meet_at_the_root_apex_and_scale_with_radius() {
        let f = Flank::new(24, 60.0);
        for x in [10.0, 20.0, 30.0] {
            let h = f.root_apex(x);
            assert!(h < 0.0);
            assert!(f.across(x, h).abs() < 1e-12);
            // Through the pitch apex: everything is proportional to x.
            assert!((f.across(x, 0.3 * x) - x * f.across(1.0, 0.3)).abs() < 1e-12);
        }
        // At the pitch plane the space is half a pitch wide (angle pi/(2z) each side).
        let y = f.across(25.0, 0.0);
        assert!((y.atan2(25.0) + PI / 48.0).abs() < 1e-12, "{}", y.atan2(25.0));
    }

    #[test]
    fn flank_angle_is_measured_square_to_the_pitch_line() {
        // Two points of the flank at the same distance along its pitch line, one up the flank:
        // the step between them leans by half the flank angle from the axis.
        let f = Flank::new(24, 60.0);
        let along = [f.phi.cos(), f.phi.sin(), 0.0];
        let dot: f64 = (0..3).map(|i| along[i] * f.v[i]).sum();
        assert!(dot.abs() < 1e-12);
        assert!((f.v[2] - (30f64).to_radians().cos()).abs() < 1e-12);
    }

    #[test]
    fn sections_are_similar_about_the_pitch_apex() {
        let p = plan(&spec()).unwrap();
        // Root points lie on a line through the pitch apex (0, -drop).
        let drop = TIP * -Flank::new(24, 60.0).root_apex(1.0) * 30.0;
        let k = p.outer_at / p.inner_at;
        for i in [0, 3] {
            let (o, n) = (p.outer[i], p.inner[i]);
            assert!(((o[0]) - k * n[0]).abs() < 1e-9);
            assert!(((o[1] + drop) - k * (n[1] + drop)).abs() < 1e-9);
        }
        // The top edge is level and above the face in both sections.
        assert_eq!(p.outer[1][1], p.outer[2][1]);
        assert_eq!(p.outer[1][1], p.inner[1][1]);
        assert!(p.outer[1][1] > 0.0);
    }

    #[test]
    fn tip_cone_meets_the_face_at_the_outer_rim() {
        let p = plan(&spec()).unwrap();
        let [a, b, ..] = [p.cone[0], p.cone[1], p.cone[2], p.cone[3]];
        let slope = (b[1] - a[1]) / (b[0] - a[0]);
        let at_rim = a[1] + slope * (30.0 - a[0]);
        assert!(at_rim.abs() < 1e-9, "{at_rim}");
        assert!(a[1] < 0.0);
    }

    #[test]
    fn bad_sizes_are_errors() {
        let mut s = spec();
        s.inner = 70.0;
        assert!(plan(&s).is_err());
        let mut s = spec();
        s.teeth = 3;
        assert!(plan(&s).is_err());
        let mut s = spec();
        s.flank_angle = f64::NAN;
        assert!(plan(&s).is_err());
        let mut s = spec();
        s.inner = 0.0;
        assert!(plan(&s).is_err());
    }
}
