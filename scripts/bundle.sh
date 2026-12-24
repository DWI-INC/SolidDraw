#!/bin/sh
# Builds SolidDraw.app (release) in the project root.
#   BIN_DIR=<dir>  take the built programs from there instead of building
#   OUT=<dir>      put the app there
set -e
cd "$(dirname "$0")/.."
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
if [ -z "$BIN_DIR" ]; then cargo build --release; BIN_DIR=target/release; fi
OUT=${OUT:-.}
# put together and signed outside the project: a folder synced by iCloud gives files attributes
# that codesign refuses
STAGE=$(mktemp -d)
trap 'rm -rf "$STAGE"' EXIT
APP="$STAGE/SolidDraw.app"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp $BIN_DIR/soliddraw "$APP/Contents/MacOS/soliddraw"
cp LICENSE "$APP/Contents/Resources/LICENSE"
mkdir "$APP/Contents/Resources/CADCraft"
cp vendor/cadcraft/NOTICE vendor/cadcraft/LICENSE-* "$APP/Contents/Resources/CADCraft/"
mkdir -p target
ICONSET=target/SolidDraw.iconset
rm -rf "$ICONSET"; mkdir -p "$ICONSET"
for s in 16 32 128 256 512; do
  $BIN_DIR/make_icon $s "$ICONSET/icon_${s}x${s}.png"
  $BIN_DIR/make_icon $((s * 2)) "$ICONSET/icon_${s}x${s}@2x.png"
done
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/SolidDraw.icns"
cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleName</key><string>SolidDraw</string>
  <key>CFBundleDisplayName</key><string>SolidDraw</string>
  <key>CFBundleIdentifier</key><string>io.github.dwi-inc.soliddraw</string>
  <key>CFBundleVersion</key><string>${VERSION%%-*}</string>
  <key>CFBundleShortVersionString</key><string>$VERSION</string>
  <key>CFBundleDevelopmentRegion</key><string>de</string>
  <key>CFBundleExecutable</key><string>soliddraw</string>
  <key>CFBundleIconFile</key><string>SolidDraw</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.graphics-design</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>CFBundleDocumentTypes</key><array>
    <dict>
      <key>CFBundleTypeName</key><string>DXF-Zeichnung</string>
      <key>CFBundleTypeExtensions</key><array><string>dxf</string></array>
      <key>CFBundleTypeRole</key><string>Editor</string>
      <key>LSHandlerRank</key><string>Alternate</string>
    </dict>
    <dict>
      <key>CFBundleTypeName</key><string>DWG- oder SVG-Zeichnung</string>
      <key>CFBundleTypeExtensions</key><array><string>dwg</string><string>svg</string></array>
      <key>CFBundleTypeRole</key><string>Viewer</string>
      <key>LSHandlerRank</key><string>Alternate</string>
    </dict>
  </array>
</dict></plist>
PLIST
codesign --force --sign - "$APP"
codesign --verify --strict "$APP"
mkdir -p "$OUT"
rm -rf "$OUT/SolidDraw.app"
ditto --norsrc --noextattr "$APP" "$OUT/SolidDraw.app"
echo "Built $OUT/SolidDraw.app"
