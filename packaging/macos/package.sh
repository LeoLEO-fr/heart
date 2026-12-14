#!/bin/bash
# On macOS, run from the workspace root with the dependency notices as argument.
set -euo pipefail
notices=${1:?Provide the path to THIRD-PARTY.txt}
version=$(sed -n 's/^version = "\(.*\)"/\1/p' app/Cargo.toml)
export MACOSX_DEPLOYMENT_TARGET=11.0
cargo build --release --locked --target aarch64-apple-darwin -p pulse-atlas
root=$(mktemp -d)
trap 'rm -r "$root"' EXIT
bundle="$root/Pulse Atlas.app"
mkdir -p "$bundle/Contents/MacOS" "$bundle/Contents/Resources"
install -m755 "${CARGO_TARGET_DIR:-target}/aarch64-apple-darwin/release/pulse-atlas" "$bundle/Contents/MacOS/"
sed "s/@VERSION@/$version/g" packaging/macos/Info.plist > "$bundle/Contents/Info.plist"
cp packaging/macos/PulseAtlas.icns LICENSE "$bundle/Contents/Resources/"
cp "$notices" "$bundle/Contents/Resources/THIRD-PARTY.txt"
codesign --force --sign - "$bundle"
codesign --verify --strict "$bundle"
ln -s /Applications "$root/Applications"
out="Pulse-Atlas-v$version-macos-arm64.dmg"
hdiutil create -fs HFS+ -srcfolder "$root" -volname "Pulse Atlas" -format UDZO "$out"
hdiutil verify "$out"
