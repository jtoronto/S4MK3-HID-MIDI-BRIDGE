#!/bin/bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
APP_NAME="S4 MK3 Bridge"
TRIAL="${S4_BRIDGE_ASSIGNABLE_TRIAL:-0}"
DEVELOPMENT="${S4_BRIDGE_DJAY6_DEV:-0}"
APP_ONLY="${S4_BRIDGE_APP_ONLY:-0}"
if [[ "$DEVELOPMENT" == 1 ]]; then
    APP_NAME="S4 MK3 Bridge Djay 6 Dev"
elif [[ "$TRIAL" == 1 ]]; then
    APP_NAME="S4 MK3 Bridge FX Trial"
fi
OUTPUT_DIR="${S4_BRIDGE_OUTPUT_DIR:-$ROOT/dist}"
APP_VERSION="$(awk -F '"' '/^version = / { print $2; exit }' "$ROOT/Cargo.toml")"
APP_BUNDLE="$OUTPUT_DIR/$APP_NAME.app"
SWIFT_SOURCE="$ROOT/macos/S4BridgeApp.swift"
SWIFT_SOURCES=()
for source in "$ROOT"/macos/*.swift; do
    [[ "$source" == "$ROOT/macos/Package.swift" ]] || SWIFT_SOURCES+=("$source")
done
BRIDGE_NAME="s4mk3-hid-midi-bridge"
BUILD_TARGET="${CARGO_TARGET_DIR:-$ROOT/target}"
BRIDGE="$BUILD_TARGET/release/$BRIDGE_NAME"
DMG="$OUTPUT_DIR/$APP_NAME-$APP_VERSION-arm64.dmg"
STAGING="$(mktemp -d "${TMPDIR:-/tmp}/s4mk3-app.XXXXXX")"
STAGED_APP="$STAGING/$APP_NAME.app"

cleanup() {
    rm -rf "$STAGING"
}
trap cleanup EXIT

fail() {
    printf 'build-app: %s\n' "$*" >&2
    exit 1
}

[[ "$(uname -s)" == "Darwin" ]] || fail "must be run on macOS with the Apple SDK installed"
[[ "$(uname -m)" == "arm64" ]] || fail "only Apple Silicon arm64 builds are supported"

for tool in cargo swiftc xcrun otool codesign hdiutil sips iconutil ditto /usr/libexec/PlistBuddy; do
    command -v "$tool" >/dev/null 2>&1 || fail "required tool not found: $tool"
done

[[ -f "$SWIFT_SOURCE" ]] || fail "missing Swift app source: $SWIFT_SOURCE"
[[ -f "$ROOT/examples/led-config.json" ]] || fail "missing default LED config"
[[ -f "$ROOT/examples/jog-config.json" ]] || fail "missing default jog config"
[[ -f "$ROOT/examples/tension-config.json" ]] || fail "missing default hardware tension config"
[[ -f "$ROOT/macos/Info.plist" ]] || fail "missing app Info.plist"
[[ -f "$ROOT/macos/Assets/AppIcon.png" ]] || fail "missing app icon"
[[ -f "$ROOT/src/screens/text/LICENSE" ]] || fail "missing screen font license"

PLIST_VERSION="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$ROOT/macos/Info.plist")"
PLIST_RELEASE="$(/usr/libexec/PlistBuddy -c 'Print :S4BridgeReleaseVersion' "$ROOT/macos/Info.plist")"
[[ "$PLIST_RELEASE" == "$APP_VERSION" ]] || fail "update Info.plist release ($PLIST_RELEASE) to match Cargo.toml ($APP_VERSION)"
[[ "$PLIST_VERSION" == "${APP_VERSION%%-*}" ]] || fail "update Info.plist numeric version ($PLIST_VERSION) to match Cargo.toml ($APP_VERSION)"

mkdir -p "$OUTPUT_DIR"
[[ ! -e "$APP_BUNDLE" ]] || fail "output already exists; move or remove it first: $APP_BUNDLE"
if [[ "$APP_ONLY" != 1 ]]; then
    [[ ! -e "$DMG" ]] || fail "output already exists; preserve it first: $DMG"
fi

SDK="$(xcrun --sdk macosx --show-sdk-path)"
MACOSX_DEPLOYMENT_TARGET=12.0 cargo build --locked --release --target-dir "$BUILD_TARGET" --manifest-path "$ROOT/Cargo.toml"
[[ -x "$BRIDGE" ]] || fail "release bridge was not created: $BRIDGE"

mkdir -p "$STAGED_APP/Contents/MacOS" "$STAGED_APP/Contents/Resources"
xcrun --sdk macosx swiftc \
    -parse-as-library \
    -swift-version 5 \
    -target arm64-apple-macos12.0 \
    -sdk "$SDK" \
    -framework AppKit \
    -framework SwiftUI \
    "${SWIFT_SOURCES[@]}" \
    -o "$STAGED_APP/Contents/MacOS/S4Bridge"

cp "$ROOT/macos/Info.plist" "$STAGED_APP/Contents/Info.plist"
cp "$BRIDGE" "$STAGED_APP/Contents/Resources/$BRIDGE_NAME"
cp "$ROOT/examples/led-config.json" "$STAGED_APP/Contents/Resources/default-led-config.json"
cp "$ROOT/examples/jog-config.json" "$STAGED_APP/Contents/Resources/default-jog-config.json"
cp "$ROOT/examples/tension-config.json" "$STAGED_APP/Contents/Resources/default-tension-config.json"
cp "$ROOT/src/screens/text/LICENSE" "$STAGED_APP/Contents/Resources/S4ScreenSans-LICENSE.txt"
if [[ "$DEVELOPMENT" == 1 ]]; then
    /usr/libexec/PlistBuddy -c "Set :CFBundleIdentifier com.s4mk3.bridge.djay6dev" "$STAGED_APP/Contents/Info.plist"
    /usr/libexec/PlistBuddy -c "Set :CFBundleName $APP_NAME" "$STAGED_APP/Contents/Info.plist"
    /usr/libexec/PlistBuddy -c "Add :S4BridgeSupportFolder string $APP_NAME" "$STAGED_APP/Contents/Info.plist"
elif [[ "$TRIAL" == 1 ]]; then
    /usr/libexec/PlistBuddy -c "Set :CFBundleIdentifier com.s4mk3.bridge.fxtrial" "$STAGED_APP/Contents/Info.plist"
    /usr/libexec/PlistBuddy -c "Set :CFBundleName $APP_NAME" "$STAGED_APP/Contents/Info.plist"
    /usr/libexec/PlistBuddy -c "Add :S4BridgeSupportFolder string $APP_NAME" "$STAGED_APP/Contents/Info.plist"
fi

ICONSET="$STAGING/AppIcon.iconset"
mkdir "$ICONSET"
for size in 16 32 128 256 512; do
    sips -z "$size" "$size" "$ROOT/macos/Assets/AppIcon.png" \
        --out "$ICONSET/icon_${size}x${size}.png" >/dev/null
    doubled=$((size * 2))
    sips -z "$doubled" "$doubled" "$ROOT/macos/Assets/AppIcon.png" \
        --out "$ICONSET/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$ICONSET" -o "$STAGED_APP/Contents/Resources/AppIcon.icns"

check_linked_libraries() {
    local binary="$1"
    otool -L "$binary" |
        awk 'NR > 1 {
        path = $1
        if (path ~ /^\// && path !~ /^\/System\/Library\// && path !~ /^\/usr\/lib\//) {
            print "build-app: non-system absolute dependency: " path > "/dev/stderr"
            found = 1
        }
    }
    END { exit found }' ||
        fail "$binary links a non-system absolute dependency; bundle or remove it before distributing"
}

printf 'Checking linked libraries for non-system absolute dependencies...\n'
check_linked_libraries "$STAGED_APP/Contents/MacOS/S4Bridge"
check_linked_libraries "$STAGED_APP/Contents/Resources/$BRIDGE_NAME"

"$STAGED_APP/Contents/Resources/$BRIDGE_NAME" \
    --generate-mapping "$STAGED_APP/Contents/Resources/S4 MK3 Bridge.djayMidiMapping" \
    --jog-config "$STAGED_APP/Contents/Resources/default-jog-config.json"

"$STAGED_APP/Contents/Resources/$BRIDGE_NAME" --djay6-assignable \
    --generate-mapping "$STAGED_APP/Contents/Resources/Djay 6 Assignable FX.djayMidiMapping" \
    --jog-config "$STAGED_APP/Contents/Resources/default-jog-config.json"

codesign --force --sign - "$STAGED_APP/Contents/Resources/$BRIDGE_NAME"
codesign --force --sign - "$STAGED_APP"

mv "$STAGED_APP" "$APP_BUNDLE"
printf 'Created %s\n' "$APP_BUNDLE"
if [[ "$APP_ONLY" == 1 ]]; then
    exit 0
fi
ditto -c -k --sequesterRsrc --keepParent "$APP_BUNDLE" "$OUTPUT_DIR/$APP_NAME-arm64.zip"
printf 'Created %s\n' "$OUTPUT_DIR/$APP_NAME-arm64.zip"

DMG_CONTENTS="$STAGING/dmg"
mkdir "$DMG_CONTENTS"
ditto "$APP_BUNDLE" "$DMG_CONTENTS/$APP_NAME.app"
ln -s /Applications "$DMG_CONTENTS/Applications"
hdiutil create -volname "$APP_NAME $APP_VERSION" \
    -srcfolder "$DMG_CONTENTS" -format UDZO "$DMG"
printf 'Created %s\n' "$DMG"
