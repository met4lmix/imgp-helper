#!/bin/sh
# Builds dist/IMGV.app (installable: drag to Applications) and a portable zip of it.
# The .app's Info.plist declares the picture types, so Finder offers IMGV in "Open With" and
# "imgv --register" (or Settings > Set as default) can make it the default (with `duti` installed).
set -e
cd "$(dirname "$0")/.."
cargo build --release
sh java/build.sh target/release/imgv
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n1)
app=dist/IMGV.app
rm -rf "$app" && mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp target/release/imgv "$app/Contents/MacOS/imgv"
cp java/build/imgv-java.jar packaging/README.txt "$app/Contents/Resources/"
sed "s/@VERSION@/$version/g" packaging/macos/Info.plist > "$app/Contents/Info.plist"
mkdir -p dist/portable && cp target/release/imgv java/build/imgv-java.jar packaging/README.txt dist/portable/
echo "IMGV keeps its settings beside this file." > dist/portable/portable
(cd dist && zip -qr "IMGV-$version-macos-portable.zip" portable IMGV.app)
echo "dist/IMGV.app and dist/IMGV-$version-macos-portable.zip"
