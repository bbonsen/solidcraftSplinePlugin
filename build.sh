#!/usr/bin/env bash
# Builds dist/spline.zip, ready for SolidCraft's Preferences > Plugins > Install plugin…
# Needs: the Rust toolchain in rust-toolchain.toml (rustup installs it) and wasm-tools
# (cargo install wasm-tools --locked).
set -euo pipefail
cd "$(dirname "$0")"
# The committed plugin.json must match tools/manifest.py (edit the script, then rerun it).
python3 tools/manifest.py --check
cargo test --quiet
cargo build --release --target wasm32-unknown-unknown
rm -rf package/spline
mkdir -p package/spline dist
python3 tools/icons.py icons
cp -r icons package/spline/icons
wasm-tools component new target/wasm32-unknown-unknown/release/solidcraft_spline.wasm -o package/spline/spline.wasm
wasm-tools validate package/spline/spline.wasm
cp plugin.json package/spline/plugin.json
rm -f dist/spline.zip
(cd package && python3 -c "
import zipfile
with zipfile.ZipFile('../dist/spline.zip', 'w', zipfile.ZIP_DEFLATED) as z:
    import pathlib
    for f in ['spline/plugin.json', 'spline/spline.wasm'] + sorted(str(p) for p in pathlib.Path('spline/icons').glob('*.svg')):
        z.write(f)
")
echo "built dist/spline.zip"
