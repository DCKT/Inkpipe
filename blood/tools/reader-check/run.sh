#!/usr/bin/env bash
# Usage: tools/reader-check/run.sh [check|measure [PROFILE...]]
# Builds the server and the Wasm reader into a temporary directory and drives the installed
# Chrome against them with synthetic providers on loopback. Not part of the gates: it needs
# macOS, Google Chrome and Python 3. BLOOD_CC and BLOOD_WASM_LD as for reader-wasm.sh.
# check takes an optional part (pages, fallbacks). measure takes profiles
# (unthrottled, 'slow phone', remote, stable).
set -euo pipefail

what=${1:-check}
[[ $what = check || $what = measure ]] || { echo 'Usage: run.sh [check|measure [PROFILE...]]' >&2; exit 2; }
shift || true
blood=$(cd "$(dirname "$0")/../.." && pwd -P)
work=$(cd "$(mktemp -d /private/tmp/inkpipe-reader-check.XXXXXX)" && pwd -P)
trap 'rm -rf "$work/assets" "$work/server"' EXIT
mkdir "$work/assets"
cp "$blood/release/assets/"* "$work/assets/"
"$blood/tools/reader-wasm.sh" "$work/assets/reader.wasm"
(cd "$blood" && env -u BLOOD_CC blood --frozen build inkpipe.server.main -o "$work/server")
echo "Screenshots go to $work"
python3 -I -B "$blood/tools/reader-check/$what.py" "$work" "$@"
