#!/usr/bin/env bash
# Usage: tools/reader-wasm.sh OUTPUT
# Builds the Wasm reader. BLOOD_CC and BLOOD_WASM_LD name a clang with the wasm32 backend
# and wasm-ld; without them, tools/wasm-toolchain.sh finds the two.
set -euo pipefail

output=${1:?Usage: reader-wasm.sh OUTPUT}
case $output in /*) ;; *) output=$PWD/$output ;; esac
cd "$(dirname "$0")/.."
if [[ -z ${BLOOD_CC:-} || -z ${BLOOD_WASM_LD:-} ]]; then
  . tools/wasm-toolchain.sh
  export BLOOD_CC=$wasm_cc BLOOD_WASM_LD=$wasm_ld
fi
for tool in "$BLOOD_CC" "$BLOOD_WASM_LD"; do
  command -v "$tool" >/dev/null ||
    { echo "No $tool: set WASI_SDK, or WASM_CC and WASM_LD" >&2; exit 1; }
done
export BLOOD_TOOLCHAIN=${BLOOD_TOOLCHAIN:-0.0.28}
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
