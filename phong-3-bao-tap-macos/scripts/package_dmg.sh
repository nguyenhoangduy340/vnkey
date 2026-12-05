#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
MAC_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
ROOT_DIR="$(cd "$MAC_DIR/.." && pwd)"
ENGINE_DIR="$ROOT_DIR/phong-3-bao-tap-engine"
DIST_DIR="$MAC_DIR/dist"
APP_NAME="Phong 3 Bao Tap.app"
APP_BUNDLE="$DIST_DIR/$APP_NAME"
DMG_PATH="$DIST_DIR/Phong-3-Bao-Tap-macOS-arm64.dmg"

echo "==> Building phong-3-bao-tap-engine (aarch64-apple-darwin, size-optimized)"
cargo build --release --target aarch64-apple-darwin \
  --config 'profile.release.opt-level="s"' \
  --config 'profile.release.lto=true' \
  --config 'profile.release.strip="debuginfo"' \
  --manifest-path "$ENGINE_DIR/Cargo.toml"

echo "==> Building P3BTMac (arm64, -Osize, -dead_strip)"
swift build -c release --arch arm64 --package-path "$MAC_DIR" \
  -Xswiftc -Osize -Xlinker -dead_strip

BIN_PATH="$(swift build -c release --arch arm64 --package-path "$MAC_DIR" --show-bin-path)/P3BTMac"
if [[ ! -f "$BIN_PATH" ]]; then
  echo "ERROR: Built binary not found at $BIN_PATH" >&2
  exit 1
fi

echo "==> Assembling $APP_NAME"
rm -rf "$APP_BUNDLE" "$DMG_PATH"
mkdir -p "$APP_BUNDLE/Contents/MacOS" "$APP_BUNDLE/Contents/Resources"

cp "$BIN_PATH" "$APP_BUNDLE/Contents/MacOS/P3BTMac"
cp "$MAC_DIR/Resources/Info.plist" "$APP_BUNDLE/Contents/Info.plist"
printf 'APPL????' > "$APP_BUNDLE/Contents/PkgInfo"

strip -x "$APP_BUNDLE/Contents/MacOS/P3BTMac"
chmod +x "$APP_BUNDLE/Contents/MacOS/P3BTMac"

echo "==> Verifying arm64 Mach-O"
file "$APP_BUNDLE/Contents/MacOS/P3BTMac"
lipo -archs "$APP_BUNDLE/Contents/MacOS/P3BTMac"

echo "==> Ad-hoc signing $APP_NAME"
codesign --force --deep --sign - "$APP_BUNDLE"
codesign --verify --deep --strict "$APP_BUNDLE"

echo "==> Creating drag-and-drop DMG"
STAGE_DIR="$(mktemp -d)"
trap 'rm -rf "$STAGE_DIR"' EXIT
cp -R "$APP_BUNDLE" "$STAGE_DIR/$APP_NAME"
ln -s /Applications "$STAGE_DIR/Applications"

hdiutil create -volname "Phong 3 Bao Tap" \
  -srcfolder "$STAGE_DIR" \
  -ov -format UDZO \
  "$DMG_PATH"

echo "==> Artifact sizes:"
ls -lh "$APP_BUNDLE/Contents/MacOS/P3BTMac" "$DMG_PATH"
