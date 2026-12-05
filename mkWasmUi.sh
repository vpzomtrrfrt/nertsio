#!/bin/bash
set -euo pipefail

macroquad_version="$(cat Cargo.lock | grep -A 1 "^name = \"macroquad\"\$" | tail -n 1 | sed "s/^version = \"\(.*\)\"\$/\1/")"

cargo build --target wasm32-unknown-unknown -p nertsio_ui --release

cargo build -p wasm-bindgen-cli --release

mkdir -p target/wasm32-unknown-unknown/wbindgen
target/release/wasm-bindgen --target web --out-dir target/wasm32-unknown-unknown/wbindgen/ target/wasm32-unknown-unknown/release/nertsio_ui.wasm

mkdir -p target/wasm32-unknown-unknown/dist
cp target/wasm32-unknown-unknown/wbindgen/nertsio_ui.js target/wasm32-unknown-unknown/dist/
cp target/wasm32-unknown-unknown/wbindgen/nertsio_ui_bg.wasm target/wasm32-unknown-unknown/dist/
cp ~/.cargo/registry/src/index.crates.io-6f17d22bba15001f/macroquad-"$macroquad_version"/js/mq_js_bundle.js target/wasm32-unknown-unknown/dist/
cp misc/index.html target/wasm32-unknown-unknown/dist/

sed -i "/import \* as import[0-9]* from \"env\"/d" target/wasm32-unknown-unknown/dist/nertsio_ui.js

sed -i "0,/\"env\": import[0-9]*,/{s/\"env\": import.*,/\"env\": {},/}" target/wasm32-unknown-unknown/dist/nertsio_ui.js
sed -i "/\"env\": import[0-9]*,/d" target/wasm32-unknown-unknown/dist/nertsio_ui.js
sed -i "s/const imports = __wbg_get_imports();/return __wbg_get_imports();/" target/wasm32-unknown-unknown/dist/nertsio_ui.js
sed -i "s/^export.*as default/const set_wasm = (w) => wasm = w;\n\0, set_wasm/" target/wasm32-unknown-unknown/dist/nertsio_ui.js
