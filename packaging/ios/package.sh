#!/bin/bash
# Run from the workspace root on macOS with Xcode selected.
set -euo pipefail
case "${1:-}" in
  device) target=aarch64-apple-ios; platform=iPhoneOS; sdk=iphoneos ;;
  simulator) target=aarch64-apple-ios-sim; platform=iPhoneSimulator; sdk=iphonesimulator ;;
  *) echo "Usage: $0 device|simulator" >&2; exit 2 ;;
esac
export IPHONEOS_DEPLOYMENT_TARGET=15.0
export SDKROOT="$(xcrun --sdk "$sdk" --show-sdk-path)"
cargo build --release --locked --target "$target" -p pulse-atlas
out="${CARGO_TARGET_DIR:-target}"
mkdir -p "$out/ios"
dest="$(cd "$out/ios" && pwd)"
work="$(mktemp -d)"
trap 'rm -r "$work"' EXIT
app="$work/Payload/PulseAtlas.app"
mkdir -p "$app"
install -m755 "$out/$target/release/pulse-atlas" "$app/pulse-atlas"
xcrun lipo "$app/pulse-atlas" -verify_arch arm64
xcrun vtool -show-build "$app/pulse-atlas"
version=$(sed -n 's/^version = "\(.*\)"/\1/p' app/Cargo.toml)
id=${BUNDLE_ID:-com.github.leoleo-fr.pulse-atlas}
sed -e "s/@VERSION@/$version/g" -e "s/@BUNDLE@/$id/g" -e "s/@PLATFORM@/$platform/g" \
    -e "s/@BUILD@/${GITHUB_RUN_NUMBER:-1}/g" packaging/ios/Info.plist > "$app/Info.plist"
python3 packaging/notices.py "$target" > "$app/THIRD-PARTY.txt"
cp LICENSE "$app/"
# Reuse the repository's artwork. The iOS icon must have no alpha channel.
icons="$work/Assets.xcassets/AppIcon.appiconset"
mkdir -p "$icons"
iconutil -c iconset -o "$work/Atlas.iconset" packaging/macos/PulseAtlas.icns
sips -s format jpeg -s formatOptions best "$work/Atlas.iconset/icon_512x512@2x.png" --out "$work/icon.jpg"
sips -s format png "$work/icon.jpg" --out "$icons/icon.png"
echo '{"info":{"version":1,"author":"xcode"}}' > "$work/Assets.xcassets/Contents.json"
echo '{"images":[{"filename":"icon.png","idiom":"universal","platform":"ios","size":"1024x1024"}],"info":{"version":1,"author":"xcode"}}' > "$icons/Contents.json"
xcrun actool "$work/Assets.xcassets" --compile "$app" --app-icon AppIcon \
    --platform "$sdk" --minimum-deployment-target "$IPHONEOS_DEPLOYMENT_TARGET" \
    --target-device iphone --target-device ipad --output-partial-info-plist "$work/icons.plist"
/usr/libexec/PlistBuddy -c "Merge $work/icons.plist" "$app/Info.plist"
plutil -lint "$app/Info.plist"
if [[ "$1" == simulator ]]; then
    codesign --force --sign - "$app"
    codesign --verify --strict "$app"
    ditto -c -k --keepParent "$app" "$dest/Pulse-Atlas-iOS-Simulator-arm64.zip"
else
    suffix=unsigned
    if [[ -n "${IOS_PROFILE:-}" || -n "${IOS_IDENTITY:-}" ]]; then
        cp "${IOS_PROFILE:?Provide a development profile}" "$app/embedded.mobileprovision"
        security cms -D -i "$app/embedded.mobileprovision" > "$work/profile.plist"
        plutil -extract Entitlements xml1 -o "$work/rights.plist" "$work/profile.plist"
        appid=$(plutil -extract application-identifier raw "$work/rights.plist")
        [[ "${appid#*.}" == "$id" ]] || { echo "Use an explicit profile matching BUNDLE_ID" >&2; exit 1; }
        codesign --force --sign "${IOS_IDENTITY:?Provide an Apple Development identity}" --entitlements "$work/rights.plist" "$app"
        codesign --verify --strict "$app"
        suffix=signed
    else
        # The linker can emit a local ad hoc signature even without an identity.
        if codesign -d "$app/pulse-atlas" 2>/dev/null; then
            codesign --remove-signature "$app/pulse-atlas"
        fi
    fi
    ditto -c -k --keepParent "$work/Payload" "$dest/Pulse-Atlas-iOS-arm64-$suffix.ipa"
fi
