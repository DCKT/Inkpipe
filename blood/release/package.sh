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
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
stage="$scratch/$name"
mkdir -p "$stage/bin" "$stage/systemd"
install -m 755 "$binaries/inkpipe-server" "$binaries/inkpipe-watcher" "$stage/bin/"
install -m 755 "$binaries/bin/kcc-rust" "$blood/release/inkpipe-ready" "$stage/bin/"
install -m 644 "$blood/release/systemd/"* "$stage/systemd/"
install -m 644 "$blood/release/README.md" "$stage/"
kcc_version=$(env -i PATH= "$stage/bin/kcc-rust" --version)
test "$kcc_version" = 'kcc-cli 0.1.0'
{
  printf 'Inkpipe revision: %s\nTarget: %s\n' "$revision" "$target"
  printf 'Blood CPU: %s\n' "${BLOOD_CPU:-toolchain default}"
  printf 'KCC revision: %s\nKCC tree: %s\nKCC version: %s\n' \
    785c992d2ac32bd581e1d2e6c72bf36b0149c95c "$kcc_tree" "$kcc_version"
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

checksum() {
  if command -v sha256sum >/dev/null; then sha256sum "$@"; else shasum -a 256 "$@"; fi
}
(
  cd "$stage"
  checksum BUILD.txt README.md bin/* systemd/* > SHA256SUMS
)
archive="${stage##*/}.tar.gz"
tar -czf "$output/$archive" -C "$scratch" "${stage##*/}"
(
  cd "$output"
  checksum "$archive" > "$archive.sha256"
)
printf '%s\n' "$output/$archive"
