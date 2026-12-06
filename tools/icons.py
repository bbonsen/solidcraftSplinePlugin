"""Draws the plugin's icons into icons/ and checks them against SolidCraft's icon rules.

usage: python3 tools/icons.py [out dir]

The images follow SolidCraft's icon SVG subset (64 x 64 viewBox, absolute M/L/Z paths, circles,
palette role colours only, round stroke joins and caps), so the app draws them like its own icons
in the light and dark themes.
"""
import math, pathlib, re, sys, xml.etree.ElementTree as ET

# SolidCraft icon palette roles (crates/color/inputs/palette.toml, `source` values).
INK = "#34465b"
PASSIVE_1, PASSIVE_2, PASSIVE_3 = "#e2e8ef", "#b8c3cf", "#8e9faf"
ACTIVE_1, ACTIVE_2, ACTIVE_3 = "#b9ddf8", "#328bd3", "#236ead"
GAP = "#ffffff"
PALETTE = {INK, PASSIVE_1, PASSIVE_2, PASSIVE_3, ACTIVE_1, ACTIVE_2, ACTIVE_3, GAP, "#6f879c"}
W = "2.55"  # geometry stroke width on the 64 grid
C = 32.0


def fmt(v):
    s = f"{v:.2f}".rstrip("0").rstrip(".")
    return "0" if s in ("-0", "") else s


def poly(points):
    return "M" + " L".join(f"{fmt(x)} {fmt(y)}" for x, y in points) + " Z"


def shape(d, fill, stroke):
    return (f'<path d="{d}" fill="{fill}" stroke="{stroke}" stroke-width="{W}" '
            f'stroke-linejoin="round" stroke-linecap="round"/>')


def circle(r, fill, stroke, cx=C, cy=C):
    return (f'<circle cx="{fmt(cx)}" cy="{fmt(cy)}" r="{fmt(r)}" fill="{fill}" stroke="{stroke}" '
            f'stroke-width="{W}" stroke-linejoin="round" stroke-linecap="round"/>')


def svg(title, body):
    return ('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">\n'
            f"  <title>{title}</title>\n  " + "\n  ".join(body) + "\n</svg>\n")


def polar(r, a):
    # Screen y points down; draw counter-clockwise in the usual maths sense.
    return (C + r * math.cos(a), C - r * math.sin(a))


def toothed(z, r_tip, r_root, tip_frac, root_frac, phase=0.0, steps=4):
    """A closed outline of z teeth: tip arc, flank, root arc, flank (flanks straight in polar)."""
    pts = []
    pitch = 2 * math.pi / z
    for k in range(z):
        a0 = phase + k * pitch
        tip = tip_frac * pitch
        root = root_frac * pitch
        flank = (pitch - tip - root) / 2
        for i in range(steps + 1):
            pts.append(polar(r_tip, a0 - tip / 2 + tip * i / steps))
        for i in range(steps + 1):
            pts.append(polar(r_root, a0 + tip / 2 + flank + root * i / steps))
    return pts


def keys(n, r_major, r_minor, half_width):
    """Straight-sided splines: n keys with parallel sides."""
    pts = []
    for k in range(n):
        a = 2 * math.pi * k / n
        ca, sa = math.cos(a), math.sin(a)
        def p(x, y):
            return (C + x * ca - y * sa, C - (x * sa + y * ca))
        xo = math.sqrt(r_major ** 2 - half_width ** 2)
        xi = math.sqrt(r_minor ** 2 - half_width ** 2)
        pts += [p(xi, -half_width), p(xo, -half_width), p(xo, half_width), p(xi, half_width)]
        # Root arc to the next key.
        a1 = a + math.asin(half_width / r_minor)
        a2 = a + 2 * math.pi / n - math.asin(half_width / r_minor)
        for i in range(1, 6):
            pts.append(polar(r_minor, a1 + (a2 - a1) * i / 6))
    return pts


def p_profile(n, r, e, steps=96):
    pts = []
    for i in range(steps):
        t = 2 * math.pi * i / steps
        p = r - e * math.cos(n * t)
        dp = n * e * math.sin(n * t)
        pts.append((C + p * math.cos(t) - dp * math.sin(t), C - (p * math.sin(t) + dp * math.cos(t))))
    return pts


def rounded_polygon(n, apothem, rc, phase=math.pi / 2, steps=6):
    pts = []
    rv = (apothem - rc) / math.cos(math.pi / n)
    for k in range(n):
        a = phase + 2 * math.pi * k / n
        cx, cy = polar(rv, a)
        for i in range(steps + 1):
            b = a - math.pi / n + (2 * math.pi / n) * i / steps
            pts.append((cx + rc * math.cos(b), cy - rc * math.sin(b)))
    return pts


def lobed(n, r_mean, amp, steps=144):
    return [polar(r_mean + amp * math.cos(n * (2 * math.pi * i / steps)), 2 * math.pi * i / steps) for i in range(steps)]


def hirth_side():
    """Side view of two coupled parts meshing through Hirth teeth."""
    left, right, mid, tooth = 8.0, 56.0, 32.0, 6.0
    n = 4
    pitch = (right - left) / n
    zig = []
    for k in range(n):
        x = left + k * pitch
        zig += [(x, mid + tooth / 2), (x + pitch / 2, mid - tooth / 2)]
    zig.append((right, mid + tooth / 2))
    lower = [(left, 56.0)] + zig + [(right, 56.0)]
    upper = [(left, 8.0)] + [(x, y - 3.5) for x, y in zig] + [(right, 8.0)]
    return [shape(poly(upper), PASSIVE_2, INK), shape(poly(lower), ACTIVE_1, ACTIVE_3)]


def bore():
    return circle(6.5, GAP, ACTIVE_3)


ICONS = {
    # The entry's icon: a splined shaft in its hub.
    "spline": ("Splines", [
        circle(28.5, PASSIVE_2, INK),
        shape(poly(toothed(8, 22.5, 17.5, 0.34, 0.36)), GAP, INK),
        shape(poly(toothed(8, 21, 15.5, 0.3, 0.4)), ACTIVE_1, ACTIVE_3),
        circle(5, GAP, ACTIVE_3),
    ]),
    "type_involute": ("Involute", [shape(poly(toothed(12, 27, 21.5, 0.32, 0.30)), ACTIVE_1, ACTIVE_3), bore()]),
    "type_straight": ("Straight-sided", [shape(poly(keys(6, 27, 20, 4.5)), ACTIVE_1, ACTIVE_3), bore()]),
    "type_serration": ("Serration", [shape(poly(toothed(16, 27, 22.5, 0.02, 0.02, steps=1)), ACTIVE_1, ACTIVE_3), bore()]),
    "type_polygon": ("Polygon", [shape(poly(p_profile(3, 22.5, 2.6)), ACTIVE_1, ACTIVE_3), bore()]),
    "type_rounded_polygon": ("Rounded polygon", [shape(poly(rounded_polygon(6, 23, 4)), ACTIVE_1, ACTIVE_3), bore()]),
    "type_lobed": ("Lobed", [shape(poly(lobed(6, 22, 4.5)), ACTIVE_1, ACTIVE_3), bore()]),
    "type_hirth": ("Hirth joint", hirth_side()),
    "side_external": ("External", [shape(poly(toothed(10, 25, 19.5, 0.38, 0.32)), ACTIVE_1, ACTIVE_3)]),
    "side_internal": ("Internal", [
        shape(poly([(6, 6), (58, 6), (58, 58), (6, 58)]), PASSIVE_2, INK),
        shape(poly(toothed(10, 22, 16.5, 0.32, 0.38, phase=math.pi / 10)), GAP, ACTIVE_3),
    ]),
}


def check(path):
    """SolidCraft's icon rules (crates/look/icons/design/tools/lint_icons.py), for one file."""
    errors = []
    root = ET.parse(path).getroot()
    ns = "{http://www.w3.org/2000/svg}"
    if root.get("viewBox") != "0 0 64 64":
        errors.append("viewBox must be 0 0 64 64")
    if path.stat().st_size > 64 * 1024:
        errors.append("larger than 64 KiB")
    for el in root.iter():
        tag = el.tag.replace(ns, "")
        if tag not in {"svg", "title", "path", "circle", "defs", "mask", "clipPath", "g"}:
            errors.append(f"<{tag}> not allowed")
        for a in ("transform", "style", "class", "width", "height"):
            if el.get(a):
                errors.append(f"{a} attribute on <{tag}>")
        if tag == "path" and not re.fullmatch(r"[MLCQAZ0-9 .\-]+", el.get("d", "")):
            errors.append("path data may use only absolute M L C Q A Z")
        for k in ("fill", "stroke"):
            v = el.get(k)
            if v not in (None, "none", "currentColor") and v.lower() not in PALETTE:
                errors.append(f'{k}="{v}" is not a palette colour')
        if el.get("stroke") not in (None, "none"):
            if not el.get("stroke-width"):
                errors.append("stroke without stroke-width")
            if el.get("stroke-linejoin") != "round" or el.get("stroke-linecap") != "round":
                errors.append("strokes need round joins and caps")
        if tag in ("path", "circle") and el.get("fill") is None and el.get("stroke") is None:
            errors.append(f"<{tag}> without paint")
    return errors


def main():
    out = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else "icons")
    out.mkdir(parents=True, exist_ok=True)
    bad = []
    for name, (title, body) in ICONS.items():
        f = out / f"{name}.svg"
        f.write_text(svg(title, body), encoding="utf-8")
        bad += [f"{f}: {e}" for e in check(f)]
    if bad:
        sys.exit("\n".join(bad))
    print(f"wrote {len(ICONS)} icons to {out}, all within SolidCraft's icon rules")


if __name__ == "__main__":
    main()
