#!/bin/bash
# The browser version, ready to serve, into target/web. Needs wasm-bindgen of the version in Cargo.lock.
set -e; cd "$(dirname "$0")/.."; cargo build --release --lib --target wasm32-unknown-unknown
rm -rf target/web; mkdir -p target/web; "${BINDGEN:-wasm-bindgen}" --target web --no-typescript --out-dir target/web --out-name game target/wasm32-unknown-unknown/release/fourthgoal.wasm
cp -r assets/songs target/web/; cp web/app.json assets/legend.png assets/icon.png target/web/; v=$(sha256sum target/web/game_bg.wasm | cut -c1-10); s=$(stat -c %s target/web/game_bg.wasm)
sed "s/VERSION/$v/; s/=SIZE;/=$s;/" web/index.html > target/web/index.html; ls -la target/web
