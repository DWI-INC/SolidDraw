#!/bin/sh
# Packages SolidDraw for macOS: dist/SolidDraw-<version>-macos.dmg, a disk image with one app for
# Apple Silicon and Intel and a link to the Applications folder.
#   NO_LAYOUT=1  leaves the image's window as Finder opens it (the layout needs a Finder to script)
set -e
cd "$(dirname "$0")/.."
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
export MACOSX_DEPLOYMENT_TARGET=11.0
for t in aarch64-apple-darwin x86_64-apple-darwin; do cargo build --release --locked --target $t; done
BIN=target/universal
mkdir -p $BIN dist
lipo -create -output $BIN/soliddraw target/aarch64-apple-darwin/release/soliddraw target/x86_64-apple-darwin/release/soliddraw
lipo -create -output $BIN/make_icon target/aarch64-apple-darwin/release/make_icon target/x86_64-apple-darwin/release/make_icon

STAGE=$(mktemp -d)
trap 'rm -rf "$STAGE"' EXIT
BIN_DIR=$BIN OUT="$STAGE/image" ./scripts/bundle.sh
ln -s /Applications "$STAGE/image/Applications"
VOL="SolidDraw $VERSION"
hdiutil create -quiet -volname "$VOL" -srcfolder "$STAGE/image" -fs HFS+ -format UDRW "$STAGE/rw.dmg"
if [ -z "$NO_LAYOUT" ]; then
  hdiutil attach -quiet -readwrite -noautoopen "$STAGE/rw.dmg"
  osascript <<OSA || echo "warning: Finder did not set the window layout" >&2
with timeout of 60 seconds
  tell application "Finder" to tell disk "$VOL"
    open
    set current view of container window to icon view
    set toolbar visible of container window to false
    set statusbar visible of container window to false
    set bounds of container window to {200, 120, 740, 450}
    set opts to icon view options of container window
    set arrangement of opts to not arranged
    set icon size of opts to 128
    set position of item "SolidDraw.app" to {140, 140}
    set position of item "Applications" to {400, 140}
    update without registering applications
    delay 1
    close
  end tell
end timeout
OSA
  sync
  hdiutil detach -quiet "/Volumes/$VOL" || { sleep 3; hdiutil detach -quiet -force "/Volumes/$VOL"; }
fi
DMG="dist/SolidDraw-$VERSION-macos.dmg"
rm -f "$DMG"
hdiutil convert -quiet "$STAGE/rw.dmg" -format UDZO -imagekey zlib-level=9 -o "$DMG"
ls -la "$DMG"
