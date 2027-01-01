# Sourced. Sets wasm_cc and wasm_ld: WASM_CC and WASM_LD, else from WASI_SDK, else what a Mac
# with the Android NDK and Rust already has. The caller checks that they exist.
if [[ -n ${WASI_SDK:-} ]]; then
  wasm_cc=${WASM_CC:-$WASI_SDK/bin/clang}
  wasm_ld=${WASM_LD:-$WASI_SDK/bin/wasm-ld}
else
  wasm_cc=${WASM_CC:-$HOME/Library/Android/sdk/ndk/27.1.12297006/toolchains/llvm/prebuilt/darwin-x86_64/bin/clang}
  rust_host=$(rustc -vV | sed -n 's/^host: //p')
  wasm_ld=${WASM_LD:-$(rustc --print sysroot)/lib/rustlib/$rust_host/bin/gcc-ld/wasm-ld}
fi
