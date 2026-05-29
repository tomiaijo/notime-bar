#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
PACKAGE_DIR=$(cd "$SCRIPT_DIR/.." && pwd)

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "NoTimeBar.app must be packaged on macOS because AppKit is only available there." >&2
  exit 1
fi

if ! command -v swift >/dev/null 2>&1; then
  echo "Swift is required. Install Xcode or the Swift toolchain, then rerun this script." >&2
  exit 1
fi

cd "$PACKAGE_DIR"

swift build -c release --product NoTimeBarApp
BIN_DIR=$(swift build -c release --show-bin-path)

APP_DIR="$PACKAGE_DIR/build/NoTimeBar.app"
rm -rf "$APP_DIR"
mkdir -p "$APP_DIR/Contents/MacOS" "$APP_DIR/Contents/Resources"

cp "$BIN_DIR/NoTimeBarApp" "$APP_DIR/Contents/MacOS/NoTimeBar"
chmod +x "$APP_DIR/Contents/MacOS/NoTimeBar"

cat > "$APP_DIR/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleDevelopmentRegion</key>
  <string>en</string>
  <key>CFBundleExecutable</key>
  <string>NoTimeBar</string>
  <key>CFBundleIdentifier</key>
  <string>fi.notime.notimebar</string>
  <key>CFBundleInfoDictionaryVersion</key>
  <string>6.0</string>
  <key>CFBundleName</key>
  <string>NoTimeBar</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleShortVersionString</key>
  <string>0.1.0</string>
  <key>CFBundleVersion</key>
  <string>1</string>
  <key>LSMinimumSystemVersion</key>
  <string>14.0</string>
  <key>LSUIElement</key>
  <true/>
  <key>NSHighResolutionCapable</key>
  <true/>
</dict>
</plist>
PLIST

if command -v codesign >/dev/null 2>&1; then
  codesign --force --deep --sign - "$APP_DIR" >/dev/null
fi

echo "Packaged $APP_DIR"
echo "Run: open \"$APP_DIR\""
