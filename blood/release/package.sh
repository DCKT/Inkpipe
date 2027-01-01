#!/usr/bin/env bash
# Package the prebuilt native executables for the current host.
set -euo pipefail

blood=$(cd "$(dirname "$0")/.." && pwd -P)
binaries=$(cd "${1:?Usage: package.sh BUILD_DIR OUTPUT_DIR}" && pwd -P)
mkdir -p "${2:?Usage: package.sh BUILD_DIR OUTPUT_DIR}"
output=$(cd "$2" && pwd -P)
revision=$(git -C "$blood" rev-parse HEAD)
changes=$(git -C "$blood" status --porcelain -- .)
if [[ -n "$changes" ]]; then
  echo 'Commit the changes under blood/ before packaging' >&2
  exit 1
fi
kcc_tree=77b112511468d9ecb893412fa3ea38ac88a8f2f3
test "$(git -C "$blood" rev-parse HEAD:blood/vendor/kcc)" = "$kcc_tree"

case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) platform=linux-amd64; target=x86_64-unknown-linux-gnu; machine='Advanced Micro Devices X86-64' ;;
  Linux-aarch64) platform=linux-arm64; target=aarch64-unknown-linux-gnu; machine=AArch64 ;;
  Darwin-arm64) platform=darwin-arm64; target=aarch64-apple-darwin ;;
  *) echo 'Unsupported build host' >&2; exit 1 ;;
esac

name="inkpipe-blood-${revision:0:12}-$platform"
checksum() {
  if command -v sha256sum >/dev/null; then sha256sum "$@"; else shasum -a 256 "$@"; fi
}
# The pinned, unmodified htmx releases. web/host/README.md records where they come from.
(
  cd "$blood/release/assets"
  checksum -c - <<'PINNED'
d6fdc75f204e6bdefa99b69bf1e6d4ac69b8a364f77929f45c13476b4000f717  htmx.min.js
98a46496de0c3605fbffdce9167ba427bdd9553184f83f149c261891a92c0136  sse.js
896afc2936ded7a56373edf16ce75b0fe9bf49c03d1f55aee9baa94cb87c8d3e  ws.js
PINNED
) >&2

scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
stage="$scratch/$name"
mkdir -p "$stage/assets" "$stage/bin" "$stage/systemd"
install -m 755 "$binaries/inkpipe-server" "$binaries/inkpipe-watcher" "$stage/bin/"
install -m 755 "$binaries/bin/kcc-rust" "$blood/release/inkpipe-ready" "$stage/bin/"
install -m 644 "$blood/release/systemd/"* "$stage/systemd/"
install -m 644 "$blood/release/assets/"* "$stage/assets/"
# The Wasm reader, built by tools/reader-wasm.sh. The server refuses one of other sources.
reader=$(sed -n 's/^pub const BUILD: str = "\(.*\)"$/\1/p' "$blood/web/reader/build_id.blood")
test -n "$reader"
LC_ALL=C grep -qaF "$reader" "$binaries/reader.wasm" ||
  { echo "Build $reader first: tools/reader-wasm.sh $binaries/reader.wasm" >&2; exit 1; }
install -m 644 "$binaries/reader.wasm" "$stage/assets/"
install -m 644 "$blood/release/README.md" "$stage/"
kcc_version=$(env -i PATH= "$stage/bin/kcc-rust" --version)
test "$kcc_version" = 'kcc-cli 0.1.0'
{
  printf 'Inkpipe revision: %s\nTarget: %s\n' "$revision" "$target"
  printf 'Blood CPU: %s\n' "${BLOOD_CPU:-toolchain default}"
  printf 'KCC revision: %s\nKCC tree: %s\nKCC version: %s\n' \
    785c992d2ac32bd581e1d2e6c72bf36b0149c95c "$kcc_tree" "$kcc_version"
  printf 'Scripts: htmx.org 2.0.11, htmx-ext-sse 2.2.4, htmx-ext-ws 2.0.4 (0BSD, assets/LICENSES.txt)\n'
  printf 'Wasm reader: %s, off unless INKPIPE_WASM_UI=1\n' "$reader"
  printf 'blood-web revision: %s (MIT, assets/LICENSES.txt)\n' 6c5bf35a295272aa863b7b6f11ff21ebdbd56eaa
  for name in inkpipe-server inkpipe-watcher kcc-rust; do
    binary="$stage/bin/$name"
    printf '\n%s\n' "$name"
    if [[ "$platform" == linux-* ]]; then
      test "$(LC_ALL=C readelf -h "$binary" | sed -n 's/^ *Machine: *//p')" = "$machine"
      links=$(LC_ALL=C ldd "$binary")
      printf '%s\n' "$links"
      if [[ "$links" == *'not found'* ]]; then
        echo "Unresolved dependency in $name" >&2
        exit 1
      fi
    else
      otool -L "$binary"
    fi
  done
} > "$stage/BUILD.txt"

(
  cd "$stage"
  checksum BUILD.txt README.md assets/* bin/* systemd/* > SHA256SUMS
)
archive="${stage##*/}.tar.gz"
tar -czf "$output/$archive" -C "$scratch" "${stage##*/}"
(
  cd "$output"
  checksum "$archive" > "$archive.sha256"
)
printf '%s\n' "$output/$archive"
