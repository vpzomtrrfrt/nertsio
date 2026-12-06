#!/bin/bash
set -eo pipefail

extra_flags=""

if [ "$1" = "--locked" ]; then
	extra_flags="--locked"
fi

macroquad_version="$(cat Cargo.lock | grep -A 1 "^name = \"macroquad\"\$" | tail -n 1 | sed "s/^version = \"\(.*\)\"\$/\1/")"

dist_dir=target/wasm32-unknown-unknown/dist

rm -rf $dist_dir/

cargo build $extra_flags -p wasm_bindgen_cli --release
cargo build $extra_flags --target wasm32-unknown-unknown -p nertsio_ui --release

mkdir -p target/wasm32-unknown-unknown/wbindgen
target/release/wasm-bindgen --target web --out-dir target/wasm32-unknown-unknown/wbindgen/ target/wasm32-unknown-unknown/release/nertsio_ui.wasm

mkdir -p $dist_dir/assets-tmp
cp target/wasm32-unknown-unknown/wbindgen/nertsio_ui.js $dist_dir/assets-tmp/
cp target/wasm32-unknown-unknown/wbindgen/nertsio_ui_bg.wasm $dist_dir/assets-tmp/
cp ~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/macroquad-"$macroquad_version"/js/mq_js_bundle.js $dist_dir/assets-tmp/

sed -i "/import \* as import[0-9]* from \"env\"/d" $dist_dir/assets-tmp/nertsio_ui.js

sed -i "0,/\"env\": import[0-9]*,/{s/\"env\": import.*,/\"env\": {},/}" $dist_dir/assets-tmp/nertsio_ui.js
sed -i "/\"env\": import[0-9]*,/d" $dist_dir/assets-tmp/nertsio_ui.js
sed -i "s/const imports = __wbg_get_imports();/return __wbg_get_imports();/" $dist_dir/assets-tmp/nertsio_ui.js
sed -i "s/^export.*as default/const set_wasm = (w) => wasm = w;\n\0, set_wasm/" $dist_dir/assets-tmp/nertsio_ui.js

buster="$(cat $dist_dir/assets-tmp/* | sha256sum | head -c 16)"
mkdir $dist_dir/assets/
mv $dist_dir/assets-tmp $dist_dir/assets/"$buster"

sed s/%ASSETS%/.\\/assets\\/"$buster"/g < misc/index.html > $dist_dir/index.html
