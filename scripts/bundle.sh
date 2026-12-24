#!/bin/sh
# Builds SolidDraw.app (release) in the project root.
set -e
cd "$(dirname "$0")/.."
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
cargo build --release
BIN=target/release
# put together and signed outside the project: a folder synced by iCloud gives files attributes
# that codesign refuses
STAGE=$(mktemp -d)
trap 'rm -rf "$STAGE"' EXIT
APP="$STAGE/SolidDraw.app"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp $BIN/soliddraw "$APP/Contents/MacOS/soliddraw"
cp LICENSE "$APP/Contents/Resources/LICENSE"
cp vendor/cadcraft/NOTICE "$APP/Contents/Resources/NOTICE-CADCraft"
ICONSET=target/SolidDraw.iconset
rm -rf "$ICONSET"; mkdir -p "$ICONSET"
for s in 16 32 128 256 512; do
  $BIN/make_icon $s "$ICONSET/icon_${s}x${s}.png"
  $BIN/make_icon $((s * 2)) "$ICONSET/icon_${s}x${s}@2x.png"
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
rm -rf SolidDraw.app
ditto "$APP" SolidDraw.app
echo "Built SolidDraw.app"
