#!/bin/sh
# Builds the release and dist/IMGV-<version>-linux-x64-portable.tar.gz
# (imgv, portable marker, imgv-java.jar, imgv.desktop, README.txt).
# Needs: cargo, a C toolchain, and for the window: libxkbcommon, libGL/EGL, X11 or Wayland libs;
# rfd uses the XDG desktop portal (or zenity/kdialog) for file dialogs.
set -e
cd "$(dirname "$0")/.."
cargo build --release
sh java/build.sh target/release/imgv
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n1)
name=IMGV-$version-linux-x64-portable
out=dist/$name
rm -rf "$out" && mkdir -p "$out"
cp target/release/imgv java/build/imgv-java.jar packaging/README.txt packaging/linux/imgv.desktop "$out/"
echo "IMGV keeps its settings beside this file. Delete it to use ~/.config/imgv instead." > "$out/portable"
tar -C dist -czf "dist/$name.tar.gz" "$name"
echo "dist/$name.tar.gz  (run ./imgv --register once to make it the default image viewer)"
