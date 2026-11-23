#!/bin/sh
# Package the macOS release binary as Move Mouse.app.
# Finder and the Dock read Contents/Resources/AppIcon.icns; a raw executable has no icon.
set -eu
cd "$(dirname "$0")/../.."

if [ "$(uname -s)" != "Darwin" ]; then
    echo "bundle-app.sh packages a macOS executable. Run it on macOS after cargo build --release." >&2
    exit 1
fi

binary="${1:-target/release/move-mouse}"
if [ ! -f "$binary" ]; then
    echo "Missing $binary. Run cargo build --release first." >&2
    exit 1
fi

version=$(awk -F '"' '/^version = / { print $2; exit }' Cargo.toml)
app="target/release/Move Mouse.app"
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$binary" "$app/Contents/MacOS/move-mouse"
chmod +x "$app/Contents/MacOS/move-mouse"
cp assets/icons/move-mouse.icns "$app/Contents/Resources/AppIcon.icns"
sed "s/__VERSION__/${version}/g" packaging/macos/Info.plist > "$app/Contents/Info.plist"
echo "Wrote $app"
