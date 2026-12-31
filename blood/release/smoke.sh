#!/usr/bin/env bash
# Exercise an extracted package with synthetic data and a minimal runtime PATH.
set -euo pipefail

bundle=$(cd "${1:?Usage: smoke.sh EXTRACTED_BUNDLE}" && pwd -P)
blood=$(cd "$(dirname "$0")/.." && pwd -P)
scratch=$(cd "$(mktemp -d)" && pwd -P)
server=
watcher=
proxy=
cleanup() {
  for pid in "$proxy" "$watcher" "$server"; do
    if [[ -n "$pid" ]]; then
      kill -KILL "$pid" 2>/dev/null || true
      wait "$pid" 2>/dev/null || true
    fi
  done
  rm -rf "$scratch"
}
trap cleanup EXIT
trap 'exit 1' INT TERM

for name in inkpipe-server inkpipe-watcher kcc-rust inkpipe-ready; do
  test -x "$bundle/bin/$name" || { echo "Missing executable: $name" >&2; exit 1; }
done
for name in htmx.min.js sse.js ws.js LICENSES.txt; do
  test -s "$bundle/assets/$name" || { echo "Missing asset: $name" >&2; exit 1; }
done

mkdir "$scratch/path"
for program in curl openssl unzip sleep; do
  ln -s "$(command -v "$program")" "$scratch/path/$program"
done
test "$(env -i PATH= "$bundle/bin/kcc-rust" --version)" = 'kcc-cli 0.1.0'
env -i PATH= "$bundle/bin/kcc-rust" --json --jobs 1 -f cbz \
  -o "$scratch" "$blood/platform/kcc/fixtures/mislabeled.cbz"
unzip -tq "$scratch/mislabeled.kobo.cbz"

data="$scratch/data"
runtime() {
  env -i PATH="$scratch/path" HOME="$scratch" INKPIPE_DATA_DIR="$data" "$@"
}

await_file() {
  for ((attempt=0; attempt<100; attempt++)); do
    if [[ -s "$1" ]]; then return; fi
    kill -0 "$2"
    sleep 0.1
  done
  echo "Timed out waiting for $1" >&2
  return 1
}

start_server() {
  : > "$scratch/port"
  env -i PATH="$scratch/path" HOME="$scratch" INKPIPE_DATA_DIR="$data" PORT="${1:-0}" \
    INKPIPE_KCC_BINARY="$bundle/bin/kcc-rust" INKPIPE_ASSET_DIR="$bundle/assets" \
    "$bundle/bin/inkpipe-server" > "$scratch/port" &
  server=$!
  await_file "$scratch/port" "$server"
  read -r port < "$scratch/port"
  [[ "$port" =~ ^[1-9][0-9]*$ ]]
  runtime PORT="$port" "$bundle/bin/inkpipe-ready"
  base="http://127.0.0.1:$port"
}

start_watcher() {
  : > "$scratch/watcher"
  env -i PATH="$scratch/path" HOME="$scratch" INKPIPE_DATA_DIR="$data" \
    "$bundle/bin/inkpipe-watcher" > "$scratch/watcher" &
  watcher=$!
  await_file "$scratch/watcher" "$watcher"
  grep -Fxq 'Inkpipe watcher ready' "$scratch/watcher"
}

env -i PATH="$scratch/path" HOME="$scratch" INKPIPE_DATA_DIR="$data" \
  "$bundle/bin/inkpipe-watcher" > "$scratch/early.out" 2> "$scratch/early.err" &
watcher=$!
for ((attempt=0; attempt<100; attempt++)); do
  if ! kill -0 "$watcher" 2>/dev/null; then break; fi
  sleep 0.1
done
if kill -0 "$watcher" 2>/dev/null; then
  echo 'Watcher did not reject an unprepared database' >&2
  exit 1
fi
failed_watcher=$watcher
watcher=
if wait "$failed_watcher"; then
  echo 'Watcher exited successfully with an unprepared database' >&2
  exit 1
fi
test ! -s "$scratch/early.out"
test ! -e "$data/inkpipe.db"

stop_process() {
  local pid=$1
  kill -TERM "$pid"
  for ((attempt=0; attempt<100; attempt++)); do
    if ! kill -0 "$pid" 2>/dev/null; then
      wait "$pid"
      return
    fi
    sleep 0.1
  done
  echo "PID $pid failed to stop on SIGTERM" >&2
  return 1
}

request() {
  curl --noproxy '*' --silent --show-error --max-time 10 "$@"
}

if [[ $(uname -s) = Linux ]]; then
  start_server 3000
  systemd-socket-activate --listen=127.0.0.1:3001 \
    /usr/lib/systemd/systemd-socket-proxyd 127.0.0.1:3000 &
  proxy=$!
  base=http://127.0.0.1:3001
  for ((attempt=0; attempt<100; attempt++)); do
    if request --fail "$base/openapi.json" -o /dev/null; then break; fi
    kill -0 "$proxy"
    sleep 0.1
  done
else
  start_server
fi
start_watcher

request --fail "$base/api/watches" | jq -e '.watches == []'
for name in htmx.min.js sse.js ws.js; do
  request --fail "$base/$name" -o "$scratch/asset"
  cmp "$scratch/asset" "$bundle/assets/$name"
done
# The server only links the scripts when the files it was given match the pinned checksums.
request --fail "$base/convert" -o "$scratch/convert.html"
grep -Fq 'src="/htmx.min.js"' "$scratch/convert.html"
grep -Fq 'src="/ws.js"' "$scratch/convert.html"
for header in 'Host: rebinding.invalid' 'Origin: http://foreign.invalid'; do
  status=$(request -H "$header" -d 'section=general' -o /dev/null -w '%{http_code}' "$base/settings")
  test "$status" = 403
done
request --fail -H "Origin: $base" \
  -d 'section=general&public-url=https%3A%2F%2Fbooks.example.invalid' \
  "$base/settings" > "$scratch/saved"
grep -Fq 'Settings saved.' "$scratch/saved"

id=$(request --fail -H "Origin: $base" -F "file=@$blood/fixtures/legacy/synthetic.cbz" \
  "$base/api/convert/start" | jq -er .id)
request --fail "$base/api/convert/progress?id=$id" > "$scratch/events"
test "$(grep -c '^event: done' "$scratch/events")" = 1
request --fail "$base/api/convert/download?id=$id" -o "$scratch/book"
unzip -tq "$scratch/book"
diff -u "$blood/fixtures/legacy/kepub-entries.txt" <(unzip -Z1 "$scratch/book")

stop_process "$watcher"
watcher=
stop_process "$server"
server=
if [[ -n "$proxy" ]]; then
  kill -TERM "$proxy"
  wait "$proxy" || test "$?" = 143
  proxy=
fi

umask 077
tar -czf "$scratch/backup.tar.gz" -C "$data" .
data="$scratch/restored"
mkdir "$data"
tar -xzf "$scratch/backup.tar.gz" -C "$data"
test "$(sqlite3 -readonly "$data/inkpipe.db" 'PRAGMA integrity_check; PRAGMA foreign_key_check;')" = ok
start_server
start_watcher
request --fail "$base/api/settings/export" |
  jq -e '.general.publicUrl == "https://books.example.invalid" and .kcc.engine == "kcc-rust"'
stop_process "$watcher"
watcher=
stop_process "$server"
server=
echo 'Extracted artifact startup, conversion, shutdown and restore passed'
