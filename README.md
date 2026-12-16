![Spline Design, a SolidCraft plugin: 3D parts cut with involute, straight-sided, serrated, polygon, rounded-polygon and lobed splines, a splined hub and a Hirth joint ring](docs/banner.png)

# Splines for SolidCraft

A [SolidCraft](https://solidcraft.io) plugin that cuts splines onto shafts and into hubs, and Hirth teeth onto end faces.

![The profile types: involute, straight-sided, serration, polygon, rounded polygon, lobed, internal and Hirth joint](docs/types.png)

Seven profile types, external (shaft) or internal (hub or bore): involute, straight-sided, serration, polygon P-profile, rounded polygon, lobed, plus Hirth face teeth. The plugin draws each profile in an ordinary sketch and cuts it with ordinary extrude, revolve, loft and pattern features, so the result is plain, editable SolidCraft history in the timeline.

## Install

1. Download `spline.zip` from the [latest release](https://github.com/bbonsen/solidcraftSplinePlugin/releases/latest) ([direct download](https://github.com/bbonsen/solidcraftSplinePlugin/releases/latest/download/spline.zip)). Don't unzip it.
2. In SolidCraft (desktop), open **Preferences › Plugins › Install plugin…** and choose the zip.
3. The **Splines** button appears on the **Model** ribbon.

The plugin needs a SolidCraft build with plugin interface `commands@0.2`. It asks for no file, design, app or plugin permissions: it only uses sketch, extrude, revolve, loft, feature-pattern and read-only query commands. To build the zip yourself, see [Building](#building).

## Using it

1. Select where the spline starts. You can select any one of these:
   - a **circular edge** at the shaft end or bore rim (recommended);
   - a **cylindrical face** together with the **flat face** where the spline starts;
   - a **flat end face** (the spline is centred on the face's centroid).

   For a Hirth joint, select the **outer circular edge of the end face**: its radius is the outer diameter. Otherwise give *Major diameter*.
2. Click **Model › Splines**, pick a type, fill in the form and click **Run**. The form shows only the fields that matter for the chosen type. The whole cut is one undo step.

The plugin works out which side of the start face the material is on from the body's bounding box (or the face normal). Tick *Flip direction* if it guesses wrong. To place a spline without a selection, for example from a script, fill in *Center* (`x, y, z`), *Axis* (`X`, `-Z` or `x, y, z`) and optionally *Body*.

From a script or MCP, use `plugin.run` with entry `spline.create`, for example:

```json
{"type": "involute", "gender": "external", "teeth": 24, "module": 1.25, "pressure_angle": 30, "length": 30, "clearance": 0.05}
```

```json
{"type": "hirth", "teeth": 24, "minor_diameter": 30, "hirth_flank_angle": 60}
```

The reply lists the sizes used (major, minor, pitch and base diameters, tooth thickness, plus notes such as the Hirth tooth depth and mating rotation), the feature names and the placement.

## Profile types

| Type | Inputs | Notes |
|---|---|---|
| **Involute** | teeth, module, pressure angle (30 / 37.5 / 45°), profile shift | Flat-root diameters per ISO 4156 / ANSI B92.2M (for example, 30° external: major m(z+1), minor m(z−1.5)). Override them with *Major* / *Minor diameter*. The profile shift x moves the diameters by 2xm and the tooth thickness by 2xm·tan α, in the DIN 5480 manner. Flanks are fit-point splines through exact involute points, with a radial line below the base circle. |
| **Straight-sided** | splines N, minor d, major D, width B | ISO 14 style, for example 6 × 23 × 26 with B = 6. |
| **Serration** | teeth, major, minor, flank angle | Straight flanks. Tooth = space at the mean diameter. A space whose flanks meet above the root ends in a sharp V. |
| **Polygon (P-profile)** | sides (3, 4…), major, minor | The harmonic P3G / P4C-style curve with mean diameter (D+d)/2 and eccentricity (D−d)/4. Profiles that would not be convex are refused. |
| **Rounded polygon** | sides, across flats (minor), corner radius | Square, hex and similar drives. You can give the across-corners size as *Major* instead. |
| **Lobed / hexalobular** | lobes, major (tips), minor (valleys), lobe radius | Lobe and valley arcs are tangent. A lobe radius of 0 picks one so that the two radii come out about equal. |
| **Hirth joint** | teeth (6–360), outer (major) and inner (minor) diameter (0 = 70 % of the outer), flank angle (default 60°) | Radial V-teeth on an end face. The flanks are planes through one point on the axis, so the teeth grow with the radius and two faces centre each other. Tips are truncated to 0.80 and roots deepened to 0.86 of the sharp-V half depth, so mating teeth touch only on their flanks. |

Every type except Hirth can be **external** (cut onto a shaft) or **internal** (cut into a hub or bore).

**Clearance:** for tooth forms, clearance is the total side clearance at the pitch circle. External teeth get thinner by half of it and internal spaces get wider by half. The internal major diameter also grows by it for straight-sided splines and serrations. For outlines, clearance is applied on the diameter. A hub and shaft made with the same settings and clearance *c* fit together with that clearance.

**Hirth joints** mate with an identical face turned by half a pitch:

![A Hirth joint cut by the plugin, and two identical parts meshed](docs/hirth.png)

<details>
<summary>Every 2D profile, external and internal, with the cut regions and the major and minor diameters</summary>

![All 2D profile types, external and internal](docs/preview.png)

</details>

## How it cuts

- **External:** first a ring is cut from the major diameter outward, which turns the shaft down to the major diameter. This step is skipped when the selected shaft is already that size. Then one closed loop per tooth space is cut, from the root up to just past the major diameter.
- **Internal:** first the minor-diameter bore is cut. This step is skipped when the selected bore is already at least that size. Then one loop per space is cut, out to the root (major) diameter.
- **Outline types:** these are cut in one step. External cuts the ring between the outline and a circle outside the part; internal cuts the outline itself.
- **Hirth joint:** a revolve cut first lowers the face between the inner and outer diameters to the cone the tooth tips lie on (it meets the face at the outer rim). Then one tooth space is cut with a ruled loft between two cross-sections, one just outside the outer diameter and one just inside the inner, and a circular pattern repeats it. **To make the mating part, cut the same joint with *Rotation* = 180/teeth degrees** (the reply's notes give the exact value), or turn one of two identical parts by that angle.

The sketch is placed 0.5 mm outside the start face, and the cut runs *Length* + 0.5 mm into the material (or through all when *Length* is 0). This avoids a sketch that coincides with the face. Only the selected body is cut. Hirth teeth are cut from the selected face, with no sketch offset and no *Length*. With more than about 230 curves (many teeth), one space is drawn and repeated with a sketch circular pattern, because a plugin run may make at most 256 host calls.

## Limits

- Involute roots are flat (a circular arc at the minor diameter) with a sharp corner. There is no root fillet. Add one afterwards with *Fillet* if you need it.
- The geometry is generated once. Changing a parameter means undoing and running the plugin again, because SolidCraft does not replay plugins on parameter changes yet.
- Hirth: the loft reaches slightly inside the inner diameter, so material inside the inner diameter (for example a boss on the face) gets small notches. Put the joint on a face whose inner diameter is a bore or recess. The flanks are cut flat, with no root radius.
- The sizes follow common standards, but check critical fits against the standard you are working to.

## Building

```bash
cargo install wasm-tools --locked
```

```bash
./build.sh
```

The script first checks that the committed `plugin.json` matches `tools/manifest.py` and stops if it doesn't. It then runs the tests, builds the `wasm32-unknown-unknown` module (the toolchain is pinned in `rust-toolchain.toml`), wraps it as a WebAssembly component with `wasm-tools component new` (no WASI), draws the icons with `tools/icons.py` (which also checks them against SolidCraft's icon rules: 64 × 64 grid, palette colours only), copies `plugin.json` into `package/spline/`, and zips the result to `dist/spline.zip`.

The pictures are drawn from the same geometry the plugin cuts, as SVG:

- `cargo run --release --example banner -- out.svg`: the 16:9 banner at the top (3D parts built from the cut plans).
- `cargo run --example overview -- out.svg`: the overview of the profile types.
- `cargo run --example hirth_preview -- out.svg`: the Hirth joint.
- `cargo run --example preview -- out.svg`: every 2D profile, external and internal.

## CI and releases

Every push to a branch runs the [CI workflow](.github/workflows/ci.yml): `./build.sh`, then a check that `icons/` and `plugin.json` are committed as generated. The built `spline.zip` is attached to the run as an artifact.

To release, bump `version` in `Cargo.toml` (then run `python3 tools/manifest.py` so `plugin.json` follows) and push to `main`. The [release workflow](.github/workflows/release.yml) sees a version with no release yet, tests and builds the plugin, tags the commit `v<version>` and publishes the release with `spline.zip` attached. Pushes that keep a released version do nothing. You can also push a `v<version>` tag yourself, publish a release with a new tag on GitHub, or run the workflow by hand under **Actions › Release**; the zip is attached either way.

## Layout

- `src/geom.rs`: profile math and its tests.
- `src/hirth.rs`: Hirth joint geometry and its tests.
- `src/place.rs`: placement from the selection.
- `src/lib.rs`: parameters, the command sequence, and the WIT glue for wasm.
- `tests/host.rs`: the `create` entry run against a recording fake host.
- `plugin.json`: the plugin manifest, exactly as shipped in `spline.zip`. It is generated: edit `tools/manifest.py` and run `python3 tools/manifest.py` to rewrite it, then commit both.
- `tools/icons.py`, `icons/`: the button icon and the pictures for each type and side in the dialog.
- `examples/`: the scripts that draw the pictures in `docs/`.
- `wit/plugin.wit`: SolidCraft's `craft:plugin@0.2.0` interface (`commands@0.2`).

## License

MIT, see [LICENSE](LICENSE). `wit/plugin.wit` is SolidCraft's plugin interface, copied unchanged from
[tangency-labs/solidcraft](https://github.com/tangency-labs/solidcraft) and used under that project's
MIT / Apache-2.0 licence.
