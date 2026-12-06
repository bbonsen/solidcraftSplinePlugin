"""Builds the plugin manifest and checks it against the SolidCraft manifest and dialog rules.

usage: python3 tools/manifest.py            rewrite plugin.json (the committed copy) at the repo root
       python3 tools/manifest.py OUT        write it to OUT as well (build.sh: package/spline/plugin.json)
       python3 tools/manifest.py --check    fail if the committed plugin.json differs from this script

The committed plugin.json is exactly the file shipped in spline.zip. Edit this script, not the JSON.
"""
import json, pathlib, sys, tomllib

ROOT = pathlib.Path(__file__).resolve().parent.parent
# The version comes from Cargo.toml, so the crate, the manifest and the release tag agree.
VERSION = tomllib.loads((ROOT / "Cargo.toml").read_text())["package"]["version"]

TYPES = [
    ("involute", "Involute (ISO 4156 / DIN 5480 style)"),
    ("straight", "Straight-sided (ISO 14)"),
    ("serration", "Serration (straight flanks)"),
    ("polygon", "Polygon P-profile (P3G / P4C style)"),
    ("rounded_polygon", "Rounded polygon (square, hex…)"),
    ("lobed", "Lobed / hexalobular"),
    ("hirth", "Hirth joint (face teeth)"),
]


def when(*types):
    """Show a field only for these spline types."""
    return {"field": "type", "in": list(types)} if len(types) > 1 else {"field": "type", "eq": types[0]}


NOT_HIRTH = {"not": {"field": "type", "eq": "hirth"}}


def num(title, default, desc, minimum=None, maximum=None, unit=None, visible=None, section=None):
    p = {"type": "number", "title": title, "default": default}
    if desc:
        p["description"] = desc
    if minimum is not None:
        p["minimum"] = minimum
    if maximum is not None:
        p["maximum"] = maximum
    if unit:
        p["unit"] = unit
    if visible:
        p["x-solidcraft-visible-when"] = visible
    if section is not None:
        p["x-solidcraft-section"] = section
    return p


# Declared order is the dialog's order.
props = {
    "type": {"type": "string", "title": "Spline type", "default": "involute", "x-solidcraft-section": "Profile",
             "oneOf": [{"const": c, "title": t, "x-solidcraft-icon": f"icons/type_{c}.svg"} for c, t in TYPES]},
    "gender": {"type": "string", "title": "Side", "default": "external", "x-solidcraft-visible-when": NOT_HIRTH,
               "oneOf": [{"const": "external", "title": "External (shaft)", "x-solidcraft-icon": "icons/side_external.svg"},
                         {"const": "internal", "title": "Internal (hub / bore)", "x-solidcraft-icon": "icons/side_internal.svg"}]},
    "teeth": {"type": "integer", "title": "Teeth / splines / sides / lobes", "default": 20, "minimum": 2, "maximum": 360,
              "x-solidcraft-section": "Size"},
    "module": num("Module", 1.0, "Involute module m.", 0.1, 20, "mm", when("involute")),
    "pressure_angle": num("Pressure angle", 30.0, "30, 37.5 or 45° give the standard diameters.", 14.5, 50, "deg", when("involute")),
    "profile_shift": num("Profile shift coefficient x", 0.0, "DIN 5480-style shift; moves the diameters by 2·x·m.", -1, 1, None, when("involute")),
    "major_diameter": num("Major (outer) diameter", 0.0,
                          "0 = standard (involute) or the selected edge (Hirth). Polygon, lobed: largest size; rounded polygon: across corners.",
                          0, None, "mm"),
    "minor_diameter": num("Minor (inner) diameter", 0.0,
                          "0 = standard (involute). Rounded polygon: across flats. Hirth: inner diameter of the teeth (0 = 70 % of the outer).", 0, None, "mm"),
    "width": num("Spline width B", 6.0, "Width of each straight-sided spline.", 0, None, "mm", when("straight")),
    "flank_angle": num("Flank angle", 90.0, "Included angle between the two flanks of a tooth.", 20, 150, "deg", when("serration")),
    "hirth_flank_angle": num("Flank angle", 60.0, "Included angle between the two flanks of a tooth, square to the tooth.", 20, 120, "deg", when("hirth")),
    "corner_radius": num("Corner radius", 1.0, "", 0, None, "mm", when("rounded_polygon")),
    "lobe_radius": num("Lobe radius", 0.0, "0 = automatic (lobe and valley radii about equal).", 0, None, "mm", when("lobed")),
    "clearance": num("Fit clearance", 0.0, "Side clearance at the pitch circle (teeth) or on the diameter (outlines). External shrinks, internal grows.",
                     0, 5, "mm", NOT_HIRTH),
    "rotation": num("Rotation", 0.0, "Turns the profile about the axis. Hirth: turn one of two mating faces by 180/teeth°.", -360, 360, "deg",
                    section="Placement"),
    "length": num("Length", 20.0, "Spline length from the selected end; 0 = through all.", 0, None, "mm", NOT_HIRTH),
    "flip": {"type": "boolean", "title": "Flip direction", "default": False, "description": "Cut the other way along the axis."},
    "center": {"type": "string", "title": "Center x, y, z (optional)", "default": "", "maxLength": 100, "description": "Leave empty to use the selection."},
    "axis": {"type": "string", "title": "Axis (optional)", "default": "", "maxLength": 100, "description": "X, Y, Z, -X… or x, y, z. Used with Center."},
    "body": {"type": "string", "title": "Body (optional)", "default": "", "maxLength": 200, "description": "Only cut this body. Default: the selected body."},
    "name": {"type": "string", "title": "Feature name", "default": "Spline", "minLength": 1, "maxLength": 60, "x-solidcraft-section": "Advanced"},
    "samples": {"type": "integer", "title": "Fit points per involute flank", "default": 9, "minimum": 3, "maximum": 40,
                "x-solidcraft-visible-when": when("involute")},
}
schema = {
    "type": "object",
    "x-solidcraft-icon": "icons/spline.svg",
    "x-solidcraft-field-order": "declared",
    "x-solidcraft-sections": "collapsible",
    "required": ["type", "teeth"],
    "properties": props,
}

READS = ["selection.get", "model.faces", "inspect.measure"]
EDITS = ["sketch.create", "sketch.line", "sketch.arc.three_point", "sketch.spline.fit_point", "sketch.circle.center",
         "sketch.pattern.circular", "sketch.finish", "solid.extrude", "solid.revolve", "solid.loft", "solid.pattern.circular"]
manifest = {
    "id": "spline",
    "name": "Splines",
    "version": VERSION,
    "description": "Cuts involute, straight-sided, serrated, polygon, rounded-polygon and lobed splines on a shaft or in a hub, and Hirth face teeth. Select a circular edge, then run.",
    "capabilities": ["commands@0.2"],
    "runtime": {
        "module": "spline.wasm",
        "entries": [{"name": "create", "effect": "edit", "input_schema": schema, "slots": [{"kind": "ribbon", "name": "Model"}]}],
        "commands": sorted(READS + EDITS),
        "limits": {"fuel": 200000000, "memory_mib": 64, "deadline_ms": 30000},
    },
}

# Checks mirroring craft-plugin's manifest parser and the SolidCraft plugin dialog.
text = json.dumps(manifest, ensure_ascii=False, indent=2) + "\n"
assert len(text.encode()) <= 16 * 1024, len(text.encode())
assert len(manifest["name"]) <= 80 and len(manifest["description"]) <= 240, len(manifest["description"])
ANN = {"type", "title", "description", "default", "unit", "x-unit", "units", "examples", "$comment", "deprecated",
       "x-solidcraft-visible-when", "x-solidcraft-enabled-when", "x-solidcraft-section", "x-solidcraft-help"}
ALLOWED = {"number": {"minimum", "maximum", "exclusiveMinimum", "exclusiveMaximum", "multipleOf"},
           "integer": {"minimum", "maximum", "exclusiveMinimum", "exclusiveMaximum"},
           "boolean": set(), "string": {"minLength", "maxLength", "format"}}
icons = set()
for k, p in props.items():
    allowed = ({"oneOf", "enum", "minLength", "maxLength", "format"} if ("oneOf" in p or "enum" in p) else ALLOWED[p["type"]])
    extra = set(p) - ANN - allowed
    assert not extra, (k, extra)
    if "oneOf" in p:
        assert all(set(o) <= {"const", "title", "description", "x-solidcraft-icon"} for o in p["oneOf"]), k
        icons |= {o["x-solidcraft-icon"] for o in p["oneOf"] if "x-solidcraft-icon" in o}
    assert len(p.get("x-solidcraft-section", "")) <= 80
    cond = p.get("x-solidcraft-visible-when")
    def values(c):
        if "field" in c:
            assert c["field"] in props and c["field"] != k, (k, c)
            choices = {o["const"] for o in props[c["field"]]["oneOf"]}
            assert set(c.get("in", [c.get("eq")])) <= choices, (k, c)
        for sub in c.get("all", []) + c.get("any", []) + ([c["not"]] if "not" in c else []):
            values(sub)
    if cond:
        values(cond)
    assert k not in {"selection", "target", "targets", "bodies", "body_ids"}
icons.add(schema["x-solidcraft-icon"])
assert len(icons) <= 64
for icon in icons:
    assert (ROOT / icon).is_file(), f"missing {icon}"
assert all(len(c) <= 128 for c in manifest["runtime"]["commands"])

committed = ROOT / "plugin.json"
args = sys.argv[1:]
if args == ["--check"]:
    if not committed.is_file() or committed.read_text(encoding="utf-8") != text:
        sys.exit("plugin.json is out of date with tools/manifest.py: run `python3 tools/manifest.py` and commit plugin.json")
    print(f"plugin.json matches tools/manifest.py ({len(text.encode())} bytes, {len(icons)} icons)")
    sys.exit(0)
outs = [committed] + [pathlib.Path(a) for a in args]
for out in outs:
    out.write_text(text, encoding="utf-8")
    print(f"wrote {out} ({len(text.encode())} bytes, {len(icons)} icons)")
