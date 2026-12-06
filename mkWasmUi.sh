#!/bin/bash
set -eo pipefail

extra_flags=""

if [ "$1" = "--locked" ]; then
	extra_flags="--locked"
fi

macroquad_version="$(cat Cargo.lock | grep -A 1 "^name = \"macroquad\"\$" | tail -n 1 | sed "s/^version = \"\(.*\)\"\$/\1/")"

rm -rf target/wasm32-unknown-unknown/dist/

cargo build $extra_flags -p wasm_bindgen_cli --release
cargo build $extra_flags --target wasm32-unknown-unknown -p nertsio_ui --release

mkdir -p target/wasm32-unknown-unknown/wbindgen
target/release/wasm-bindgen --target web --out-dir target/wasm32-unknown-unknown/wbindgen/ target/wasm32-unknown-unknown/release/nertsio_ui.wasm

mkdir -p target/wasm32-unknown-unknown/dist/assets-tmp
cp target/wasm32-unknown-unknown/wbindgen/nertsio_ui.js target/wasm32-unknown-unknown/dist/assets-tmp/
cp target/wasm32-unknown-unknown/wbindgen/nertsio_ui_bg.wasm target/wasm32-unknown-unknown/dist/assets-tmp/
cp ~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/macroquad-"$macroquad_version"/js/mq_js_bundle.js target/wasm32-unknown-unknown/dist/assets-tmp/

sed -i "/import \* as import[0-9]* from \"env\"/d" target/wasm32-unknown-unknown/dist/assets-tmp/nertsio_ui.js

sed -i "0,/\"env\": import[0-9]*,/{s/\"env\": import.*,/\"env\": {},/}" target/wasm32-unknown-unknown/dist/assets-tmp/nertsio_ui.js
sed -i "/\"env\": import[0-9]*,/d" target/wasm32-unknown-unknown/dist/assets-tmp/nertsio_ui.js
sed -i "s/const imports = __wbg_get_imports();/return __wbg_get_imports();/" target/wasm32-unknown-unknown/dist/assets-tmp/nertsio_ui.js
sed -i "s/^export.*as default/const set_wasm = (w) => wasm = w;\n\0, set_wasm/" target/wasm32-unknown-unknown/dist/assets-tmp/nertsio_ui.js

buster="$(cat target/wasm32-unknown-unknown/dist/assets-tmp/* | sha256sum | head -c 16)"
mv target/wasm32-unknown-unknown/dist/assets-tmp target/wasm32-unknown-unknown/dist/"$buster"

sed s/%ASSETS%/.\\/"$buster"/g < misc/index.html > target/wasm32-unknown-unknown/dist/index.html
