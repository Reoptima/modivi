#!/bin/bash
# Builds Modivi.app for Apple silicon, signs it and packs it: here and on GitHub (.github/workflows/build.yml) alike.
# Needs the Xcode command line tools and Rust. Leaves target/macos/Modivi.app, dist/Modivi-macos.zip and
# dist/Modivi-macos.dmg.
set -euo pipefail
cd "$(dirname "$0")/.."

target=aarch64-apple-darwin
out=target/macos
app=$out/Modivi.app
rm -rf "$out" dist/Modivi-macos.zip dist/Modivi-macos.dmg
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" dist

# The program keeps the paths of the sources it was built from (for panic messages): not this Mac's user name. The
# flags are encoded, since a path may have a space, and for this build alone: the tests would build their libraries anew.
CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}/registry/src=crates"$'\x1f'"--remap-path-prefix=$(pwd -P)=modivi" \
  cargo build --release --target $target
program=target/$target/release/modivi
if LC_ALL=C grep -qF "$HOME/" "$program"; then
  echo "Stopped: the program would show the name of this Mac's user. These paths are in it:" >&2
  LC_ALL=C grep -aoE "$HOME/[[:alnum:]_./-]+" "$program" | sort -u | head -n 20 >&2 || true
  echo "Add a --remap-path-prefix for their folder in macos/build.sh and run it again." >&2
  exit 1
fi
cp "$program" "$app/Contents/MacOS/"

# macOS takes only numbers and periods for a version: a beta's (0.2.0-beta.1) goes without its end.
version=$(grep -m1 '^version' Cargo.toml | cut -d '"' -f 2)
version=${version%%-*}
cp macos/Info.plist "$app/Contents/"
plutil -replace CFBundleVersion -string "$version" "$app/Contents/Info.plist"
plutil -replace CFBundleShortVersionString -string "$version" "$app/Contents/Info.plist"
cp -R macos/*.lproj "$app/Contents/Resources/"
plutil -lint "$app/Contents/Info.plist" "$app"/Contents/Resources/*.lproj/InfoPlist.strings

# The icon is painted in code (src/ui/app_icon.rs): this test writes its pictures.
MODIVI_ICONSET="$PWD/$out/AppIcon.iconset" cargo test mac_iconset -- --ignored
iconutil -c icns -o "$app/Contents/Resources/AppIcon.icns" "$out/AppIcon.iconset"

# Ad hoc, without an Apple certificate. The linker signs the program alone: such a signature knows nothing of the
# app's other files, so to macOS the downloaded app is changed or damaged, and it offers no "Open Anyway". Signed
# whole, the app is only from an unknown developer, and that button is there. See "Safely open apps on your Mac"
# (support.apple.com/102445) and the same two cases in Godot's "Running Godot apps on macOS". Nothing may change in
# the app after this.
codesign --force --deep --sign - "$app"
codesign --verify --deep --strict --verbose=2 "$app"

# Without the files' extended attributes: a plain unpacker (Modivi's own update is one) would make files of them.
ditto -c -k --norsrc --noextattr --keepParent "$app" dist/Modivi-macos.zip
unzip -q dist/Modivi-macos.zip -d "$out/unpacked"
codesign --verify --deep --strict --verbose=2 "$out/unpacked/Modivi.app"

# The same app as a disk image, for people: a window with Modivi and a link to Applications to drag it to. Modivi's own
# update takes the .zip.
image=$out/image
mkdir "$image"
ditto --norsrc --noextattr "$app" "$image/Modivi.app"
codesign --verify --deep --strict --verbose=2 "$image/Modivi.app"
ln -s /Applications "$image/Applications"
# How its window looks: an arrow from Modivi to Applications and the steps of the first start. The picture is
# macos/dmg/background.html drawn at two scales in one .tiff, both 680 by 600 points. window.DS_Store was laid out once
# in the Finder on an image of the same name; the Finder finds the picture by that name, Modivi, and the path below.
mkdir "$image/.background"
cp -X macos/dmg/background.tiff "$image/.background/"
cp -X macos/dmg/window.DS_Store "$image/.DS_Store"
# On GitHub's Macs hdiutil sometimes finds its own new disk busy: then it is tried again.
for wait in 5 15 0; do
  hdiutil create -volname Modivi -srcfolder "$image" -fs HFS+ -format UDZO -ov dist/Modivi-macos.dmg && break
  sleep $wait
done
hdiutil verify -quiet dist/Modivi-macos.dmg
