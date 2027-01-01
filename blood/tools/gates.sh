#!/usr/bin/env bash
# Usage: tools/gates.sh quick|full [LOG_DIR]
#
# quick: checks, lint, one suite (cached verdicts allowed) and the Bun checks. A dirty tree is
# fine, and the last line says so. Either mode fails if HEAD or the tree changes during the run.
# HUP, INT and TERM stop everything the steps started before the suite lock is released.
# On macOS it keeps an idle machine awake until it ends: a pause fails the timed tests.
# full: the evidence for a commit, on a clean tree, with five uncached suites, every
# build, probe, smoke and guard.
#
# Outside the repository it uses the Blood, Rust and Bun toolchains, and for full:
#   WASI_SDK, or WASM_CC and WASM_LD: a clang with the wasm32 backend and wasm-ld
#     (on macOS the Android NDK clang and the wasm-ld bundled with Rust are tried)
#   BLOOD_SOURCE: a checkout of the Blood v0.0.28 tag, for its preview host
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
# Select the pinned toolchain by name: not every launcher follows the workspace pin.
export BLOOD_TOOLCHAIN=0.0.28
version=$(cd "$blood" && blood --version)
[[ $version = 'blood 0.0.28'* ]] || refuse "Blood 0.0.28 is required, found: $version"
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
  blood_source=${BLOOD_SOURCE:-/private/tmp/inkpipe-blood-v0.0.28}
  [[ $(git -C "$blood_source" rev-parse HEAD 2>/dev/null) = c3b7430d145ebedb7248e0b92a86780d14c8c211 ]] ||
    refuse "BLOOD_SOURCE must be a checkout of the Blood v0.0.28 tag, not: $blood_source"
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
# It watches this shell, so it ends with it even after a kill. It holds none of our output open,
# and it is no step: the clean-up below never signals this shell's own group.
if [[ $(uname) = Darwin ]] && command -v caffeinate >/dev/null; then
  caffeinate -i -w $$ </dev/null >/dev/null 2>&1 &
fi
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
# Everything a commit or an edit would change, so that a second edit of a dirty file shows.
fingerprint() (
  cd "$repo"
  {
    git rev-parse HEAD
    git status --porcelain
    git diff --binary HEAD
    git ls-files --others --exclude-standard -z | xargs -0 shasum 2>&1
  } | shasum -a 256
)
started_as=$(fingerprint)
subject=$head
[[ $(tree_state) = clean ]] || subject="$head with uncommitted changes"
kcc_before=$(shasum -a 256 "$blood/dist/bin/kcc-rust")

if [[ $mode = full ]]; then
  planned='version pkg-fetch lockfile bun-install check format-check bun-lint bun-typecheck diff-check
    test-child lint suite-1 suite-2 suite-3 suite-4 suite-5 bun-test
    http-proof wasm-web reader-wasm wasm-preview native-build sqlite-recovery sqlite-ledger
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
# Step jobs not yet waited for, as "pid:name". Each leads its own process group.
running=
groups=
owned=

# The process group of each step, of everything it has started and of the groups already found:
# the Blood test runner puts its test processes in groups of their own. Read while the parents
# still live, since a process is only traced to a step through them. So a process in a group of
# its own is missed if its parent exited first: a runner that catches TERM, starts one and exits
# leaves it running after the lock is released.
step_groups() {
  local entry roots=
  for entry in $running; do
    roots="$roots ${entry%%:*}"
  done
  {
    printf '%s\n' $roots
    ps -axo pid=,ppid=,pgid= | awk -v roots="$roots" -v known="$groups" -v self=$$ '
      { parent[$1] = $2; group[$1] = $3 }
      END {
        split(roots, list, " ")
        for (i in list) step[list[i]] = 1
        split(known, list, " ")
        for (i in list) found[list[i]] = 1
        for (pid in parent)
          for (up = pid; up > 1; up = parent[up])
            if (up in step || group[up] in found) { if (group[pid] != group[self]) print group[pid]; break }
      }'
  } | sort -u
}
alive() {
  local group
  for group in $groups; do
    kill -0 -- "-$group" 2>/dev/null && return 0
  done
  return 1
}
# Stops every group, then looks again until no new one appears, so that nothing can start
# between reading the process table and signalling it. Leaves the stopped groups in $groups.
freeze() {
  local group seen=' ' stopped= more=1
  while [[ -n $more ]]; do
    more=
    for group in $(step_groups); do
      [[ $seen != *" $group "* ]] || continue
      seen="$seen$group "
      kill -STOP -- "-$group" 2>/dev/null || continue
      stopped="$stopped $group"
      more=1
    done
    groups="$groups $stopped"
  done
  groups=$stopped
}
# Only what this script started. Fails if something outlives SIGKILL.
stop_steps() {
  local signal group attempt
  [[ -n $running ]] || return 0
  for signal in TERM KILL; do
    freeze
    for group in $groups; do kill "-$signal" -- "-$group" 2>/dev/null; done
    for group in $groups; do kill -CONT -- "-$group" 2>/dev/null; done
    for ((attempt = 0; attempt < 100; attempt++)); do
      alive || return 0
      sleep 0.1
    done
  done
  return 1
}
release_lock() {
  [[ -z $owned ]] || rmdir "$lock"
  owned=
}

summary() {
  local name
  # A second signal, or a terminal that has gone, must not cut the clean-up short.
  trap '' HUP INT TERM PIPE
  if stop_steps; then
    release_lock
  else
    failed=1
    note "still running, so $lock is kept: process groups" $groups
  fi
  for name in $planned; do
    grep -q "^$name exit=" "$logs/status.txt" || { note "$name not-run"; failed=1; }
  done
  note "tree-at-end $(tree_state)"
  if [[ $(fingerprint) != "$started_as" ]]; then
    note 'HEAD or the tree changed during the run'
    failed=1
  fi
  if [[ $failed = 0 ]]; then
    note "PASS $mode $subject"
    exit 0
  fi
  note "FAIL $mode $subject"
  exit 1
}
trap summary EXIT
# A signal ends the run, except between hold_signals and accept_signals, which keep it until
# what was just started or taken has been recorded.
interrupted=
on_signal() { trap 'failed=1; exit 1' HUP INT TERM; }
hold_signals() {
  interrupted=
  trap 'interrupted=1' HUP INT TERM
}
accept_signals() {
  on_signal
  [[ -z $interrupted ]] || { failed=1; exit 1; }
}
on_signal

# Start one step into its own log. Never call these from a condition: that would switch off
# `set -e` inside the step.
start() {
  local name=$1
  shift
  hold_signals
  # Job control only here, so that the step and all it starts share one new process group.
  set -m
  (
    set +m
    set -eo pipefail
    "$@"
  ) </dev/null >"$logs/$name.log" 2>&1 &
  running="$running $!:$name"
  set +m
  accept_signals
}
# Wait for every started step, even if a sibling failed. A signal interrupts the wait.
join() {
  local entry name status
  for entry in $running; do
    name=${entry#*:}
    wait "${entry%%:*}"
    status=$?
    running=${running/ $entry/}
    echo "$status" >"$logs/$name.exit" || status=missing
    note "$name exit=$status"
    if [[ $status != 0 ]]; then
      failed=1
      echo "--- last lines of $logs/$name.log" >&2
      tail -15 "$logs/$name.log" >&2
    fi
  done
  [[ $failed = 0 ]] || exit 1
}
step() {
  start "$@"
  join
}
# A step that runs while holding the suite lock.
locked_step() {
  # No signal may part taking the lock from recording that it is ours.
  hold_signals
  until mkdir "$lock" 2>/dev/null; do
    [[ -z $interrupted ]] || break
    echo "waiting for $lock"
    sleep 2
  done
  [[ -n $interrupted ]] || owned=1
  accept_signals
  step "$@"
  release_lock
}

in_blood() { cd "$blood" && "$@"; }
in_repo() { cd "$repo" && "$@"; }

suite() { # extra environment assignments
  cd "$blood"
  env INKPIPE_KCC_TEST_BINARY="$kcc" "$@" blood --frozen test
}

wasm_web() {
  cd "$blood"
  BLOOD_CC="$wasm_cc" BLOOD_WASM_LD="$wasm_ld" blood --frozen build inkpipe.web \
    --target wasm32-unknown-unknown --emit cdylib -o dist/inkpipe-web.wasm
  file dist/inkpipe-web.wasm | grep -F WebAssembly
}

reader_wasm() {
  BLOOD_CC="$wasm_cc" BLOOD_WASM_LD="$wasm_ld" "$blood/tools/reader-wasm.sh" "$blood/dist/reader.wasm"
}

wasm_preview() {
  local preview="$logs/preview"
  mkdir -p "$preview/source"
  git -C "$blood_source" archive HEAD std pkg/verify pkg/abi pkg/color pkg/gpu pkg/motion pkg/ui \
    tools/ui-preview | tar -x -C "$preview/source"
  cp "$blood/web/host/conversion.blood.in" "$preview/conversion.blood"
  # The extracted source is outside the workspace, so its pin does not apply there.
  BLOOD_TOOLCHAIN=0.0.28 BLOOD_CC="$wasm_cc" BLOOD_WASM_LD="$wasm_ld" \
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

step version in_blood blood --version
start pkg-fetch in_blood blood pkg fetch
start bun-install in_repo bun install --frozen-lockfile
join
step lockfile in_blood git diff --exit-code -- package.lock

mkdir -p "$blood/dist"
start check in_blood blood --frozen check
start format-check in_repo bun run format:check
start bun-lint in_repo bun run lint
start bun-typecheck in_repo bun run typecheck
start diff-check in_repo git diff --check HEAD
start test-child in_blood blood --frozen build inkpipe.kcc_test_child.main -o dist/kcc-test-child
start lint in_blood blood --frozen lint
# Overlap Bun tests with checks in quick mode and the longer Wasm preview in full.
if [[ $mode = quick ]]; then start bun-test in_repo bun run test; fi
join

# Timing-sensitive: nothing runs beside the suites.
if [[ $mode = full ]]; then
  for pass in 1 2 3 4 5; do locked_step "suite-$pass" suite BLOOD_NO_VERDICT_CACHE=1; done

  start wasm-preview wasm_preview
  start bun-test in_repo bun run test
  start http-proof in_blood blood --frozen build inkpipe.platform.http.main -o dist/inkpipe-http-proof
  start wasm-web wasm_web
  start reader-wasm reader_wasm
  start native-build native_build
  start sqlite-recovery "$blood/tools/sqlite-checks.sh" recovery
  start sqlite-ledger "$blood/tools/sqlite-checks.sh" ledger
  join

  start ci-smoke "$blood/tools/smoke-native.sh"
  start package package
  join
  start bundle-smoke bundle_smoke
  start forward-guard forward_guard
  join
  step dirty-guard dirty_guard
else
  locked_step suite suite
fi
step kcc-unchanged kcc_unchanged
[[ $mode = quick ]] || step tree-unchanged tree_unchanged
