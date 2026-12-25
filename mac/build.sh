#!/usr/bin/env bash
# Makes target/Fourth-Goal-Mac.zip on a Mac with Xcode's tools and Rust: one app for Apple chips and Intel. Signed for this computer only, so others have to allow it once.
set -euo pipefail
cd "$(dirname "$0")/.."; export MACOSX_DEPLOYMENT_TARGET=11.0
# Packs clips a few times faster on Intel.
command -v nasm >/dev/null || brew install --quiet nasm || true
for t in aarch64-apple-darwin x86_64-apple-darwin; do cargo build --release --bin fourth-goal --target $t; done
app="target/mac/Fourth & Goal.app"; rm -rf target/mac; mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" target/mac/icon.iconset
lipo -create target/{aarch64,x86_64}-apple-darwin/release/fourth-goal -output "$app/Contents/MacOS/Fourth-Goal"
for s in 16 32 128 256 512; do sips -z $s $s assets/icon.png --out target/mac/icon.iconset/icon_${s}x$s.png >/dev/null; sips -z $((s*2)) $((s*2)) assets/icon.png --out target/mac/icon.iconset/icon_${s}x$s@2x.png >/dev/null; done
iconutil -c icns target/mac/icon.iconset -o "$app/Contents/Resources/icon.icns"; cp CREDITS.md "$app/Contents/Resources/Credits.txt"
v=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1); sed "s/VERSION/$v/" mac/Info.plist > "$app/Contents/Info.plist"; plutil -lint "$app/Contents/Info.plist"
codesign --force --deep --sign - "$app"; codesign --verify --strict "$app"; lipo -info "$app/Contents/MacOS/Fourth-Goal"
rm -f target/Fourth-Goal-Mac.zip; ditto -c -k --keepParent "$app" target/Fourth-Goal-Mac.zip; ls -la target/Fourth-Goal-Mac.zip
