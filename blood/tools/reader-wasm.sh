#!/usr/bin/env bash
# Usage: tools/reader-wasm.sh OUTPUT
# Builds the Wasm reader. BLOOD_CC and BLOOD_WASM_LD name a clang with the wasm32 backend
# and wasm-ld.
set -euo pipefail

output=${1:?Usage: reader-wasm.sh OUTPUT}
case $output in /*) ;; *) output=$PWD/$output ;; esac
cd "$(dirname "$0")/.."
: "${BLOOD_CC:?a clang with the wasm32 backend}" "${BLOOD_WASM_LD:?wasm-ld}"
mkdir -p "$(dirname "$output")"
blood --frozen build inkpipe.web.reader_wasm.bw_call -o "$output" --emit cdylib \
  --target wasm32-unknown-unknown --opt z --lto full

# What the server checks at startup: Wasm, of these sources, under its size limit.
file "$output" | grep -F WebAssembly
build=$(sed -n 's/^pub const BUILD: str = "\(.*\)"$/\1/p' web/reader/build_id.blood)
test -n "$build"
LC_ALL=C grep -qaF "$build" "$output" || { echo "$output does not carry $build" >&2; exit 1; }
size=$(($(wc -c <"$output")))
test "$size" -le 4000000
echo "$build $size bytes"
