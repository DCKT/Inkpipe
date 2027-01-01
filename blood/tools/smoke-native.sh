#!/usr/bin/env bash
# Smoke-test the built server and watcher on temporary ports with synthetic data.
# Needs dist/inkpipe-server, dist/inkpipe-watcher and dist/bin/kcc-rust.
set -eo pipefail
cd "$(dirname "$0")/.."
for binary in dist/inkpipe-server dist/inkpipe-watcher dist/bin/kcc-rust; do
  test -x "$binary" || { echo "Missing executable: blood/$binary" >&2; exit 1; }
done

scratch=$(cd "$(mktemp -d)" && pwd -P)
server=
watcher=
stop_processes() {
  for pid in "$watcher" "$server"; do
    if [[ -n "$pid" ]]; then
      kill "$pid" 2>/dev/null || true
      wait "$pid" 2>/dev/null || true
    fi
  done
  rm -rf "$scratch"
}
trap stop_processes EXIT
start_server() {
  : > "$scratch/port"
  PORT=0 INKPIPE_DATA_DIR="$scratch/data" INKPIPE_KCC_BINARY="$PWD/dist/bin/kcc-rust" \
    ./dist/inkpipe-server > "$scratch/port" &
  server=$!
  for attempt in {1..100}; do
    test -s "$scratch/port" && break
    kill -0 "$server"
    sleep 0.1
  done
  port=$(head -n 1 "$scratch/port")
  [[ "$port" =~ ^[0-9]+$ ]]
  base="http://127.0.0.1:$port"
}
start_server
INKPIPE_DATA_DIR="$scratch/data" ./dist/inkpipe-watcher > "$scratch/watcher" &
watcher=$!
for attempt in {1..100}; do
  test -s "$scratch/watcher" && break
  kill -0 "$watcher"
  sleep 0.1
done
grep -Fxq 'Inkpipe watcher ready' "$scratch/watcher"
curl --noproxy '*' -fsS --max-time 10 "$base/api/watches" | jq -e '.watches == []'
kill "$watcher"
wait "$watcher"
watcher=
curl --noproxy '*' -fsS --max-time 10 "$base/convert" -o "$scratch/page"
grep -Fq 'Add your CBZ' "$scratch/page"
id=$(curl --noproxy '*' -fsS --max-time 30 -F file=@fixtures/legacy/synthetic.cbz \
  "$base/api/convert/start" | jq -er .id)
curl --noproxy '*' -fsS --max-time 60 "$base/api/convert/progress?id=$id" -o "$scratch/events"
test "$(grep -c '^event: done' "$scratch/events")" = 1
curl --noproxy '*' -fsS --max-time 30 "$base/api/convert/download?id=$id" -o "$scratch/book"
unzip -tq "$scratch/book"
diff -u fixtures/legacy/kepub-entries.txt <(unzip -Z1 "$scratch/book")
status=$(curl --noproxy '*' -sS --max-time 10 -o /dev/null -w '%{http_code}' \
  "$base/api/convert/download?id=$id")
test "$status" = 404
test -z "$(find "$scratch/data/convert" -type f ! -name lock)"
status=$(curl --noproxy '*' -sS --max-time 10 -H 'Accept: text/html' \
  -D "$scratch/headers" -o "$scratch/body" -w '%{http_code}' "$base/api/missing")
test "$status" = 404
grep -iq '^content-type: application/json' "$scratch/headers"
curl --noproxy '*' -fsS --max-time 10 "$base/api/jobs" | jq -e '.jobs == []'
curl --noproxy '*' -fsS --max-time 10 "$base/settings" -o "$scratch/settings.html"
grep -Fq 'Settings' "$scratch/settings.html"
curl --noproxy '*' -fsS --max-time 10 "$base/api/settings" -o "$scratch/before"
jq -e '.kcc.profile == "kobo-libra-colour" and .kcc.engine == "kcc-rust"' "$scratch/before"
jq -c '.[] | select(.id == "settings.import.invalid") | .request.json' \
  fixtures/legacy/http.json > "$scratch/invalid.json"
status=$(curl --noproxy '*' -sS --max-time 10 -H 'Content-Type: application/json' \
  --data-binary "@$scratch/invalid.json" -o "$scratch/error" -w '%{http_code}' \
  "$base/api/settings/import")
test "$status" = 422
curl --noproxy '*' -fsS --max-time 10 "$base/api/settings" -o "$scratch/after"
cmp "$scratch/before" "$scratch/after"
# Keep the Telegram poller idle. Its loopback fixture runs in the Blood suite.
jq -c '.[] | select(.id == "settings.update") | .request.json | .telegram.chatId = ""' \
  fixtures/legacy/http.json > "$scratch/backup.json"
curl --noproxy '*' -fsS --max-time 10 -H "Origin: $base" \
  -F "file=@$scratch/backup.json" "$base/settings" -o "$scratch/imported"
grep -Fq 'Settings imported.' "$scratch/imported"
if grep -Fq 'fixture-prowlarr' "$scratch/imported"; then exit 1; fi
curl --noproxy '*' -fsS --max-time 10 -H "Origin: $base" \
  -d 'section=general&public-url=https%3A%2F%2Fbooks.example.invalid' \
  "$base/settings" -o "$scratch/saved"
grep -Fq 'Settings saved.' "$scratch/saved"
kill "$server"
wait "$server" || true
# A job directory left behind is swept before the next start serves anything.
mkdir -p "$scratch/data/jobs-tmp/job-1"
chmod 700 "$scratch/data/jobs-tmp"
start_server
curl --noproxy '*' -fsS --max-time 10 "$base/api/settings/export" -o "$scratch/export"
test ! -e "$scratch/data/jobs-tmp/job-1"
jq -e '.general.publicUrl == "https://books.example.invalid" and
  .prowlarr.apiKey == "fixture-prowlarr" and .kcc.profile == "KoLC"' "$scratch/export"
# With the server as its own Copyparty, the folder list can only be read while
# that route leaves other requests running.
curl --noproxy '*' -fsS --max-time 10 -H "Origin: $base" -H 'Content-Type: application/json' \
  -d "{\"copyparty\":{\"url\":\"$base\",\"uploadPath\":\"\",\"password\":\"\"}}" \
  "$base/api/settings/import" -o /dev/null
status=$(curl --noproxy '*' -sS --max-time 30 -o "$scratch/folders" -w '%{http_code}' \
  "$base/api/copyparty/folders")
test "$status" = 502
grep -Fq 'not a folder listing' "$scratch/folders"
echo 'Native server smoke passed'
