#!/usr/bin/env bash
usage() {
    echo "Usage: $0 [-r] [-z filename]"
    exit 1
}

WEB_FOLD=target/wasm32-unknown-emscripten/release
cargo build --release --target wasm32-unknown-emscripten

cp $WEB_FOLD/deps/rltut2026.data $WEB_FOLD
cp ./index.html $WEB_FOLD/index.html

while getopts ":z:r" opt; do
    case $opt in
        h) usage ;;
        r) python3 -m http.server -b 127.0.0.1 -d target/wasm32-unknown-emscripten/release ;;
        z) zip "target/$OPTARG" "$WEB_FOLD/index.html" "$WEB_FOLD/rltut2026.data" "$WEB_FOLD/rltut2026.js" "$WEB_FOLD/rltut2026.wasm" ;;
    esac
done