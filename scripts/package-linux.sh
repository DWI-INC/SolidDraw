#!/bin/sh
# Packages the Linux release build in dist/: soliddraw_<version>_<arch>.deb,
# soliddraw-<version>-1.<arch>.rpm, SolidDraw-<version>-<arch>.AppImage and
# soliddraw-<version>-linux-<arch>.tar.gz. Run on Linux after `cargo build --release`.
# Needs dpkg-deb, rpmbuild and APPIMAGETOOL=<path>.
set -e
cd "$(dirname "$0")/.."
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
PKGVER=$(echo "$VERSION" | sed 's/-/~/')   # 1.2.0~beta.1 sorts before 1.2.0
ARCH=$(dpkg --print-architecture)
MACHINE=$(uname -m)
OUT=$PWD/dist
PKG=$OUT/deb
rm -rf "$OUT"; mkdir -p "$PKG/DEBIAN"
SHARE=$PKG/usr/share
install -Dm755 target/release/soliddraw "$PKG/usr/bin/soliddraw"
for s in 32 64 128 256 512; do
  mkdir -p "$SHARE/icons/hicolor/${s}x${s}/apps"
  ./target/release/make_icon $s "$SHARE/icons/hicolor/${s}x${s}/apps/soliddraw.png"
done
DOC=$SHARE/doc/soliddraw
install -Dm644 README.md "$DOC/README.md"
install -Dm644 LICENSE "$DOC/copyright"
for f in NOTICE LICENSE-MIT LICENSE-APACHE; do install -Dm644 vendor/cadcraft/$f "$DOC/CADCraft/$f"; done
mkdir -p "$SHARE/applications"
cat > "$SHARE/applications/soliddraw.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=SolidDraw
GenericName=2D CAD
GenericName[de]=2D-CAD
Comment=Create technical drawings
Comment[de]=Technische Zeichnungen erstellen
Exec=soliddraw %f
Icon=soliddraw
Terminal=false
Categories=Graphics;2DGraphics;VectorGraphics;Engineering;
MimeType=image/vnd.dxf;image/svg+xml;image/vnd.dwg;
DESKTOP
cat > "$PKG/DEBIAN/control" <<CONTROL
Package: soliddraw
Version: $PKGVER
Section: graphics
Priority: optional
Architecture: $ARCH
Installed-Size: $(du -sk "$PKG/usr" | cut -f1)
Depends: libc6 (>= 2.35), libgcc-s1, libgl1, libegl1, libxkbcommon0, libxkbcommon-x11-0, libx11-6, libx11-xcb1, libxcursor1, libxi6, libxrandr2, libwayland-client0, libwayland-egl1
Recommends: xdg-desktop-portal, zenity, fonts-liberation, fonts-dejavu-core
Maintainer: DWI-INC <noreply@github.com>
Homepage: https://github.com/DWI-INC/SolidDraw
Description: 2D CAD for technical drawings
 Drawing, dimensions, hatches, layers, blocks, symbols, parametric constraints
 and sheets with a title block, with a ribbon and a German command line.
 Opens DXF and SVG, saves DXF, plots PDF, PNG and SVG.
CONTROL
dpkg-deb --build --root-owner-group "$PKG" "$OUT/soliddraw_${VERSION}_${ARCH}.deb"

TOP=$OUT/rpm; mkdir -p "$TOP/SPECS"
cat > "$TOP/SPECS/soliddraw.spec" <<SPEC
Name: soliddraw
Version: $PKGVER
Release: 1
Summary: 2D CAD for technical drawings
License: MIT
URL: https://github.com/DWI-INC/SolidDraw
Requires: libEGL libxkbcommon
%global debug_package %{nil}
%global __os_install_post %{nil}
%description
Drawing, dimensions, hatches, layers, blocks, symbols, parametric constraints
and sheets with a title block, with a ribbon and a German command line.
Opens DXF and SVG, saves DXF, plots PDF, PNG and SVG.
%install
mkdir -p %{buildroot}
cp -a "$PKG/usr" %{buildroot}/
%files
/usr/bin/soliddraw
/usr/share/applications/soliddraw.desktop
/usr/share/icons/hicolor/*/apps/soliddraw.png
/usr/share/doc/soliddraw
SPEC
rpmbuild --quiet --define "_topdir $TOP" --define "_build_id_links none" -bb "$TOP/SPECS/soliddraw.spec"
cp "$TOP"/RPMS/*/*.rpm "$OUT/"

APP=$OUT/SolidDraw.AppDir; mkdir -p "$APP"
cp -a "$PKG/usr" "$APP/"
cp "$SHARE/applications/soliddraw.desktop" "$SHARE/icons/hicolor/256x256/apps/soliddraw.png" "$APP/"
ln -s usr/bin/soliddraw "$APP/AppRun"
ARCH=$MACHINE "$APPIMAGETOOL" --appimage-extract-and-run "$APP" "$OUT/SolidDraw-$VERSION-$MACHINE.AppImage"

TAR=soliddraw-$VERSION-linux-$MACHINE; mkdir "$OUT/$TAR"
cp target/release/soliddraw README.md LICENSE "$SHARE/applications/soliddraw.desktop" "$SHARE/icons/hicolor/256x256/apps/soliddraw.png" "$OUT/$TAR/"
cp -R "$DOC/CADCraft" "$OUT/$TAR/"
tar -C "$OUT" -czf "$OUT/$TAR.tar.gz" "$TAR"
rm -rf "$PKG" "$TOP" "$APP" "${OUT:?}/$TAR"
ls -la "$OUT"
