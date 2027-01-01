# Legacy Inkpipe fixtures

These captures use baseline commit `bb01f7e0bffa127e2e9763790ad85d881dd0c109` with a disposable `INKPIPE_DATA_DIR`. The [compatibility matrix](compatibility.md) maps the 37 HTTP operations, raw routes, browser pages and persisted state to Blood migration requirements.

- [http.json](http.json) contains ordered HTTP exchanges, including both schema decoding and domain validation failures. Response headers are a selected subset. OpenAPI is reduced to its operation inventory, and HTML is summarized by its title and Swagger UI presence.
- [upstreams.json](upstreams.json) contains synthetic upstream replies. [upstream-requests.json](upstream-requests.json) records the requests emitted by legacy adapters when a temporary harness intercepted their outbound `fetch`. Unrecognized requests failed inside the harness. Anna's Archive's synthetic EPUB download reused the bytes of this run's manual conversion. The provider tokens and Web Push subscription key strings are invented fixture values.
- [jobs-socket.json](jobs-socket.json) contains the text JSON frames received on two connections, from an initial list through job updates, clearing and reconnecting.
- [persistence.json](persistence.json) contains a logical SQLite snapshot from the same run. Configs, watches, alerts and jobs share the schema shown here. The snapshot precedes the final clear and delete, and includes the separate post-delete alert query.
- [browser.json](browser.json) records a real Chrome session with a disposable profile and a freshly built legacy frontend. It includes local navigation, file selection, upload, download, service worker registration, denied permission state, and the Komga redirect.
- [synthetic.cbz](synthetic.cbz) is a one-page ZIP containing a generated 120 × 160 PNG of diagonal stripes. [kepub-entries.txt](kepub-entries.txt) records the converted book's member names.

JSON content types, field names, explicit nulls, and omitted keys come from the running app. ISO dates supplied by stubs and fixture IDs are literal. Angle-bracket placeholders stand for dynamic values. `<sqlite-utc>` is a string in SQLite's UTC `YYYY-MM-DD HH:MM:SS` format. `<unix-ms>` represents a JSON integer epoch timestamp. Local paths, generated VAPID public key, and conversion UUIDs are placeholders. JSON bodies are parsed into the fixture, and Content-Length values describe the original response bytes before normalization. The binary SHA-256 describes those exact bytes. EPUB creation metadata and compression can differ across runs. No database files, converted books, notification identity material, or personal credentials are included.

## Replay against the legacy server

From the repository root, with the baseline packages and their installed dependencies, run the session below. It compares the status, JSON body and stable headers for an empty jobs list and an invalid watch ID against the recorded exchanges. Neither request uses an upstream. If port 43918 is busy choose another unused port here.

```sh
(
  set -eu
  scratch=$(mktemp -d)
  chmod 700 "$scratch"
  port=43918
  env -i PATH="$PATH" HOME="$scratch" TMPDIR="$scratch" \
    INKPIPE_DATA_DIR="$scratch/data" PORT="$port" \
    bun packages/server/src/main.ts > "$scratch/server.log" 2>&1 &
  server=$!
  trap 'kill "$server" 2>/dev/null || true; wait "$server" 2>/dev/null || true; rm -rf "$scratch"' EXIT

  base="http://127.0.0.1:$port"
  attempts=0
  until curl --noproxy '*' -fsS "$base/api/jobs" > /dev/null 2>&1; do
    attempts=$((attempts + 1))
    if [ "$attempts" -ge 30 ] || ! kill -0 "$server" 2>/dev/null; then
      cat "$scratch/server.log"
      exit 1
    fi
    sleep 1
  done

  fixtures=blood/fixtures/legacy/http.json
  for case in jobs.list watches.get.invalidPath; do
    endpoint=$(jq -er --arg case "$case" '.[] | select(.id == $case) | .request.path' "$fixtures")
    status=$(curl --noproxy '*' -sS -D "$scratch/headers" -o "$scratch/body" \
      -w '%{http_code}' "$base$endpoint")
    expected=$(jq -er --arg case "$case" '.[] | select(.id == $case) | .response.status' "$fixtures")
    test "$status" = "$expected"
    jq -S --arg case "$case" '.[] | select(.id == $case) | .response.body' "$fixtures" > "$scratch/expected"
    jq -S . "$scratch/body" > "$scratch/actual"
    diff -u "$scratch/expected" "$scratch/actual"

    for header in content-type access-control-allow-origin vary; do
      expected=$(jq -er --arg case "$case" --arg header "$header" \
        '.[] | select(.id == $case) | .response.headers[$header]' "$fixtures")
      actual=$(awk -v header="$header" 'tolower($1) == header ":" {
        sub(/^[^:]*:[ \t]*/, ""); sub(/\r$/, ""); print
      }' "$scratch/headers")
      test "$actual" = "$expected"
    done
    printf '%s %s\n' "$case" "$status"
  done

  curl --noproxy '*' -fsS "$base/openapi.json" |
    jq -e --slurpfile fixture "$fixtures" '
      ([.paths[][] | .operationId] | sort) ==
      ([$fixture[0][] | select(.id == "probe.openapi") | .response.body.operations[].id] | sort)
    '
)
```

Expected results are `jobs.list 200`, `watches.get.invalidPath 400` and `true` for the inventory comparison.

## Repeat the conversion in a browser

Build the baseline UI with `bun run build` and run the server with an empty data directory as above. In Settings choose **kcc-rust (experimental)**, supply the absolute path to the legacy-compatible Rust KCC binary, set profile to `KoLC` and format to `EPUB`, and save. Leave provider credentials empty. On `/convert`, select `synthetic.cbz` and click **Convert to EPUB**. The baseline uses multipart with a `file` part, streams `progress` and `done` over EventSource, and downloads `synthetic.kobo.kepub.epub`. Open the browser's network panel before converting to see the three requests. Run `unzip -t` on the downloaded file to verify its ZIP entries.

The live capture covered successful typed exchanges, representative failures and end-to-end manual conversion. It did not cover successful AllDebrid file processing, concurrent watcher processes, platform notification delivery/clicks, or all browser interactions. Those remain scoped to the migration rows called out in the matrix.
