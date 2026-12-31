#!/usr/bin/env bash
# Usage: tools/gates.sh quick|full [LOG_DIR]
#
# quick: checks, lint, one suite (cached verdicts allowed) and the Bun checks. A dirty tree is
# fine. full: the evidence for a commit, on a clean tree, with five uncached suites, every
# build, probe, smoke and guard.
#
# Outside the repository it uses the Blood, Rust and Bun toolchains, and for full:
#   WASI_SDK, or WASM_CC and WASM_LD: a clang with the wasm32 backend and wasm-ld
#     (on macOS the Android NDK clang and the wasm-ld bundled with Rust are tried)
#   BLOOD_SOURCE: a checkout of the Blood v0.0.25 tag, for its preview host
# It never compiles KCC: build blood/dist/bin/kcc-rust once with `make -C blood kcc`.
set -uo pipefail

mode=${1:-}
case $mode in quick | full) ;; *) echo 'Usage: gates.sh quick|full [LOG_DIR]' >&2; exit 2 ;; esac
blood=$(cd "$(dirname "$0")/.." && pwd -P)
repo=$(dirname "$blood")
export PATH="$HOME/.blood/bin:$PATH"
lock=/private/tmp/inkpipe-suite.lock
[[ -d /private/tmp ]] || lock=/tmp/inkpipe-suite.lock

refuse() {
  echo "gates: $*" >&2
  exit 2
}

# Preflight: everything missing is an error here, never a skipped step.
for tool in git blood bun rustc curl jq unzip sqlite3 openssl file shasum tar; do
  command -v "$tool" >/dev/null || refuse "$tool is not installed or not on PATH"
done
[[ $(blood --version) = 'blood 0.0.25'* ]] || refuse "Blood 0.0.25 is required, found: $(blood --version)"
kcc=${INKPIPE_KCC_BINARY:-$blood/dist/bin/kcc-rust}
[[ -x $kcc && -x $blood/dist/bin/kcc-rust ]] ||
  refuse "the KCC binary is missing: $kcc. Build it once with: make -C blood kcc"
if [[ $mode = full ]]; then
  if [[ -n ${WASI_SDK:-} ]]; then
    wasm_cc=${WASM_CC:-$WASI_SDK/bin/clang}
    wasm_ld=${WASM_LD:-$WASI_SDK/bin/wasm-ld}
  else
    wasm_cc=${WASM_CC:-$HOME/Library/Android/sdk/ndk/27.1.12297006/toolchains/llvm/prebuilt/darwin-x86_64/bin/clang}
    rust_host=$(rustc -vV | sed -n 's/^host: //p')
    wasm_ld=${WASM_LD:-$(rustc --print sysroot)/lib/rustlib/$rust_host/bin/gcc-ld/wasm-ld}
  fi
  [[ -x $wasm_cc ]] || refuse "the Wasm toolchain is missing: no clang at $wasm_cc. Set WASI_SDK, or WASM_CC and WASM_LD"
  [[ -x $wasm_ld ]] || refuse "the Wasm toolchain is missing: no wasm-ld at $wasm_ld. Set WASI_SDK, or WASM_CC and WASM_LD"
  blood_source=${BLOOD_SOURCE:-/private/tmp/inkpipe-wave1-reference}
  [[ $(git -C "$blood_source" rev-parse HEAD 2>/dev/null) = 427981f4d5a53da52eaa1f70b75170bd23c2de46 ]] ||
    refuse "BLOOD_SOURCE must be a checkout of the Blood v0.0.25 tag, not: $blood_source"
  [[ -z $(git -C "$repo" status --porcelain) ]] || refuse 'full gates need a clean tree'
fi

if [[ -n ${2:-} ]]; then
  mkdir -p "$2" || refuse "cannot create $2"
  logs=$(cd "$2" && pwd -P)
  [[ -z $(ls -A "$logs") ]] || refuse "the log directory is not empty: $logs"
else
  logs=$(mktemp -d "${TMPDIR:-/tmp}/inkpipe-gates.XXXXXX") || refuse 'cannot create a log directory'
  logs=$(cd "$logs" && pwd -P)
fi
[[ $logs/ != "$repo"/* ]] || refuse "the log directory must be outside the repository"
mkdir "$logs/tmp" "$logs/data"
export TMPDIR="$logs/tmp"
export INKPIPE_DATA_DIR="$logs/data"
unset INKPIPE_ASSET_DIR PORT OTEL_EXPORTER_OTLP_ENDPOINT BLOOD_NO_VERDICT_CACHE

head=$(git -C "$repo" rev-parse HEAD)
tree_state() {
  local changed
  changed=$(git -C "$repo" status --porcelain)
  if [[ -z $changed ]]; then echo clean; else echo "dirty ($(printf '%s\n' "$changed" | wc -l | tr -d ' ') paths)"; fi
}
kcc_before=$(shasum -a 256 "$blood/dist/bin/kcc-rust")

if [[ $mode = full ]]; then
  planned='version pkg-fetch lockfile bun-install check format-check bun-lint bun-typecheck diff-check
    test-child lint suite-1 suite-2 suite-3 suite-4 suite-5 bun-test
    http-proof wasm-web wasm-preview native-build sqlite-recovery sqlite-ledger
    ci-smoke package bundle-smoke forward-guard dirty-guard kcc-unchanged tree-unchanged'
else
  planned='version pkg-fetch lockfile bun-install check format-check bun-lint bun-typecheck diff-check
    test-child lint suite bun-test kcc-unchanged'
fi

note() { printf '%s\n' "$*" | tee -a "$logs/status.txt"; }
note "mode $mode"
note "sha $head"
note "tree $(tree_state)"
note "logs $logs"

failed=0
summary() {
  local name running
  running=$(jobs -p)
  [[ -z $running ]] || kill $running 2>/dev/null
  for name in $planned; do
    grep -q "^$name exit=" "$logs/status.txt" || { note "$name not-run"; failed=1; }
  done
  note "tree-at-end $(tree_state)"
  if [[ $failed = 0 ]]; then
    note "PASS $mode $head"
    exit 0
  fi
  note "FAIL $mode $head"
  exit 1
}
trap summary EXIT
trap 'failed=1; exit 1' INT TERM

# Run one step into its own log. Never call these from a condition: that would switch off
# `set -e` inside the step.
run() {
  local name=$1
  shift
  (
    set -eo pipefail
    "$@"
  ) >"$logs/$name.log" 2>&1
  echo $? >"$logs/$name.exit"
}
report() {
  local name status
  for name in "$@"; do
    status=$(cat "$logs/$name.exit" 2>/dev/null || echo missing)
    note "$name exit=$status"
    [[ $status = 0 ]] || { failed=1; echo "--- last lines of $logs/$name.log" >&2; tail -15 "$logs/$name.log" >&2; }
  done
}
step() {
  run "$@"
  report "$1"
  [[ $failed = 0 ]] || exit 1
}
# Stop after a group of parallel steps if any of them failed.
join() {
  wait
  report "$@"
  [[ $failed = 0 ]] || exit 1
}

in_blood() { cd "$blood" && "$@"; }
in_repo() { cd "$repo" && "$@"; }

suite() { # extra environment assignments
  owned=
  trap '[[ -z $owned ]] || rmdir "$lock"' EXIT
  echo "waiting for $lock"
  until mkdir "$lock" 2>/dev/null; do sleep 2; done
  owned=1
  cd "$blood"
  env INKPIPE_KCC_TEST_BINARY="$kcc" "$@" blood --frozen test
}

wasm_web() {
  cd "$blood"
  BLOOD_CC="$wasm_cc" BLOOD_WASM_LD="$wasm_ld" blood --frozen build inkpipe.web \
    --target wasm32-unknown-unknown --emit cdylib -o dist/inkpipe-web.wasm
  file dist/inkpipe-web.wasm | grep -F WebAssembly
}

wasm_preview() {
  local preview="$logs/preview"
  mkdir -p "$preview/source"
  git -C "$blood_source" archive HEAD std pkg/verify pkg/abi pkg/color pkg/gpu pkg/motion pkg/ui \
    tools/ui-preview | tar -x -C "$preview/source"
  cp "$blood/web/host/conversion.blood.in" "$preview/conversion.blood"
  BLOOD_CC="$wasm_cc" BLOOD_WASM_LD="$wasm_ld" \
    bash "$preview/source/tools/ui-preview/build.sh" "$preview/conversion.blood" "$preview/output"
  file "$preview/output/surface.wasm" | grep -F WebAssembly
}

native_build() {
  cd "$blood"
  blood --frozen build inkpipe.server.main -o dist/inkpipe-server
  blood --frozen build inkpipe.watcher.main -o dist/inkpipe-watcher
}

package() {
  mkdir "$logs/artifacts" "$logs/extracted"
  "$blood/release/package.sh" "$blood/dist" "$logs/artifacts"
  cd "$logs/artifacts"
  local archive
  archive=$(ls ./*.tar.gz)
  shasum -a 256 --check "$archive.sha256"
  tar -xzf "$archive" -C "$logs/extracted"
  cd "$logs"/extracted/*
  shasum -a 256 --check SHA256SUMS
  grep -Fx "Inkpipe revision: $head" BUILD.txt
  cat BUILD.txt
}

bundle_smoke() { "$blood/release/smoke.sh" "$logs"/extracted/*; }

# A foreign Host or Origin, including the unforwarded port, may not change settings.
# `server` and `probe` below are not local: the EXIT trap reads them after the function returns.
forward_guard() {
  local bundle port attempt case want host origin status
  bundle=$(echo "$logs"/extracted/*)
  mkdir "$logs/guard-data"
  PORT=0 INKPIPE_DATA_DIR="$logs/guard-data" "$bundle/bin/inkpipe-server" >"$logs/guard-port" &
  server=$!
  trap 'kill "$server" 2>/dev/null || true; wait "$server" 2>/dev/null || true' EXIT
  for attempt in {1..100}; do
    [[ -s $logs/guard-port ]] && break
    sleep 0.1
  done
  read -r port <"$logs/guard-port"
  local ok=127.0.0.1:3001
  for case in "200 $ok http://$ok" "403 rebinding.invalid:3001 http://$ok" \
    "403 $ok http://foreign.invalid" "403 $ok http://127.0.0.1:3000"; do
    read -r want host origin <<<"$case"
    status=$(curl --noproxy '*' -sS --max-time 10 -o /dev/null -w '%{http_code}' \
      -H "Host: $host" -H "Origin: $origin" \
      -d 'section=general&public-url=https%3A%2F%2Fbooks.example.invalid' "http://127.0.0.1:$port/settings")
    echo "POST /settings Host=$host Origin=$origin -> $status (want $want)"
    test "$status" = "$want"
  done
}

# Packaging must refuse uncommitted changes under blood/.
dirty_guard() {
  probe="$blood/release/dirty-probe"
  [[ ! -e $probe ]]
  trap 'rm -f "$probe"' EXIT
  : >"$probe"
  mkdir "$logs/dirty"
  if "$blood/release/package.sh" "$blood/dist" "$logs/dirty"; then
    echo 'packaged a dirty tree'
    return 1
  fi
  test -z "$(ls -A "$logs/dirty")"
}

kcc_unchanged() {
  local now
  now=$(shasum -a 256 "$blood/dist/bin/kcc-rust")
  echo "$now"
  test "$now" = "$kcc_before"
}
tree_unchanged() {
  test "$(git -C "$repo" rev-parse HEAD)" = "$head"
  test -z "$(git -C "$repo" status --porcelain)"
}

step version blood --version
step pkg-fetch in_blood blood pkg fetch
step lockfile in_blood git diff --exit-code -- package.lock
step bun-install in_repo bun install --frozen-lockfile

run check in_blood blood --frozen check &
run format-check in_repo bun run format:check &
run bun-lint in_repo bun run lint &
run bun-typecheck in_repo bun run typecheck &
run diff-check in_repo git diff --check HEAD &
join check format-check bun-lint bun-typecheck diff-check

mkdir -p "$blood/dist"
step test-child in_blood blood --frozen build inkpipe.kcc_test_child.main -o dist/kcc-test-child
step lint in_blood blood --frozen lint

# Timing-sensitive: nothing runs beside the suites.
if [[ $mode = full ]]; then
  for pass in 1 2 3 4 5; do step "suite-$pass" suite BLOOD_NO_VERDICT_CACHE=1; done
else
  step suite suite
fi
step bun-test in_repo bun run test

if [[ $mode = full ]]; then
  run http-proof in_blood blood --frozen build inkpipe.platform.http.main -o dist/inkpipe-http-proof &
  run wasm-web wasm_web &
  run wasm-preview wasm_preview &
  run native-build native_build &
  run sqlite-recovery "$blood/tools/sqlite-checks.sh" recovery &
  run sqlite-ledger "$blood/tools/sqlite-checks.sh" ledger &
  join http-proof wasm-web wasm-preview native-build sqlite-recovery sqlite-ledger

  step ci-smoke "$blood/tools/smoke-native.sh"
  step package package
  step bundle-smoke bundle_smoke
  step forward-guard forward_guard
  step dirty-guard dirty_guard
fi
step kcc-unchanged kcc_unchanged
[[ $mode = quick ]] || step tree-unchanged tree_unchanged
