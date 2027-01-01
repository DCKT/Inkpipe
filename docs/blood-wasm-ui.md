# Wasm reader prototype: Search and Jobs

A prototype for the owner to try before deciding on a WebAssembly UI for the whole app. It uses
[blood-web](https://github.com/anomalyco/blood-web) at `6c5bf35a295272aa863b7b6f11ff21ebdbd56eaa`
(MIT, its licence is in the bundle's `assets/LICENSES.txt`) and no handwritten JavaScript. It is
**off by default**. It has not been reviewed.

## Try it

It needs `blood/dist/bin/kcc-rust`, Blood 0.0.28, and a clang with the wasm32 backend plus `wasm-ld`
(WASI SDK 30, or on macOS the Android NDK clang and the `wasm-ld` bundled with Rust).

```sh
make -C blood run-reader WASM_CC=/path/to/clang WASM_LD=/path/to/wasm-ld
```

Open `http://127.0.0.1:3000/search`. The data directory is new and empty, so enter the Prowlarr (and,
for downloads, AllDebrid and Copyparty) settings first. By hand: build `reader.wasm` with
`blood/tools/reader-wasm.sh`, put it in `INKPIPE_ASSET_DIR` beside the htmx files, and start the
server with `INKPIPE_WASM_UI=1`. If the file is missing or was built from other sources, the server
says `The Wasm reader is off: <why>` and serves the usual pages.

"Plain page", beside the brand, opens the server-rendered twin of the current address (`plain=1`).

Things to try: search, then go to Jobs and back with the browser's buttons; start a download and watch
it on Jobs from a second tab; stop and restart the server; narrow the window.

## What works in the page, and what falls back

| Action                                            | In the Wasm page                                                                                                     |
| ------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------- |
| Search (Prowlarr)                                 | Yes, without reload, on today's GET addresses. A new search or leaving cancels the old one; a late answer is ignored |
| Back and forward                                  | Query, results and scroll position, for the last 8 addresses                                                         |
| Loading, empty, failed, unconfigured, "Try again" | Yes                                                                                                                  |
| Search and Jobs links                             | Without reload; title, heading focus and active section follow                                                       |
| Job list and progress                             | Live over one `/api/jobs/ws` socket, reconnecting with backoff                                                       |
| Clear completed, force clear                      | One `DELETE` to the guarded endpoint, never retried; a failure is shown                                              |
| Download, save, batch download                    | Today's native form post, which leaves the page                                                                      |
| Select all, clear retained results                | Full server page                                                                                                     |
| Anna's Archive source                             | Full server page                                                                                                     |
| Other sections                                    | Normal links                                                                                                         |
| Scripts off, Wasm or scripts blocked              | Today's forms and links                                                                                              |

Today's page has no sorting or filtering, so none was added. No partial-provider state exists: as
today, only Komga ownership and folder-list failures are reported. Magnet links are not offered in
download mode, as today.

## Security

- Only `/search` and `/jobs`, for local `GET` and `HEAD` requests, carry the island. A followed link
  from another site, `plain=1`, `source=annas` or an unreadable query get today's page.
- `/reader/search` and `/reader/jobs` refuse foreign Host, Origin and fetch-metadata with 403. Actions
  still go to the existing endpoints with their guards.
- Policy on the island: `default-src 'none'`, the three runtime scripts by exact address plus
  `'wasm-unsafe-eval'`, exact `connect-src` addresses, no `unsafe-eval`, `unsafe-inline` or wildcard.
- The three scripts are blood-web's, unmodified, and a test pins their SHA-256. `net` and `host` are
  byte-identical to upstream `js/*.min.js`; the package rewrites the two import names in `boot`.
- Remote text is set as text or attribute values. The reader draws no cover and no remote link.
  Releases reach the page already formatted, without provider addresses, keys or magnet links.
  blood-web itself uses `template.innerHTML` for repeated static shapes. Result and job rows are keyed,
  which keeps them out of templates; no test proves that for every node.
- Asset names carry a content hash, and `reader.wasm` must carry the build name of the server's
  sources. An answer from another build reloads the page.
- With the switch off, the reader adds no route and changes no reply: a test compares pages, headers,
  policies and refusals byte for byte with a server built without the reader's layer.

## Failure: a Wasm trap

Tried in Chrome with a build changed to panic on purpose (not committed). The framework retires the
instance and nothing restarts it.

| When                                          | What the user sees                                                                                                                                                                                                                     |
| --------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| On a mounted page                             | The page stays as it was. **The search form silently does nothing.** "Updates disconnected" appears after about 18 s. Row Save (a native form) works, once. A link to another section loads a fresh page, which works. Reload recovers |
| With a clear pending, then a link is followed | The destination loads in full. One `DELETE` in all                                                                                                                                                                                     |
| With a clear pending, staying on the page     | The confirmation buttons stay disabled, the list stops updating and "Updates disconnected" appears. One `DELETE` in all                                                                                                                |

Recovery without a reload needs an upstream change or handwritten JavaScript.

## Measurements

Apple M1 Pro, Chrome 159, loopback, synthetic data (60 releases, 8 finished jobs), medians of 7 runs
alternating between the two UIs. The machine was not idle (load 4 to 8). "Ready" is the load event for
today's pages and the end of hydration for the reader. Times in ms, today / reader.

|                                         | Unthrottled | Slow phone      | Remote        |
| --------------------------------------- | ----------- | --------------- | ------------- |
| First visit, Jobs, ready                | 52 / 60     | 1631 / **3160** | 454 / **698** |
| First visit, Search with results, ready | 113 / 115   | 1826 / **3371** | 461 / **689** |
| First visit, Jobs, first paint          | 47 / 41     | 799 / 690       | 204 / 188     |
| First visit, Search, first paint        | 40 / 41     | 956 / 909       | 197 / 190     |
| Repeat visit, Search, ready             | 119 / 123   | 822 / 632       | 229 / 164     |
| Search to Jobs                          | 52 / 25     | 646 / 52        | 233 / 17      |
| Jobs to Search                          | 49 / 26     | 636 / 36        | 230 / 11      |
| New search                              | 120 / 79    | 848 / 274       | 248 / 113     |
| Back to results                         | 104 / 37    | 546 / 77        | 154 / 20      |

Slow phone: CPU 4x slower, 150 ms latency, 1.6 Mbit/s down. Remote: 80 ms, 10 Mbit/s. These are
Chrome's emulation, not a device or a real link.

**Slower:** a first visit is about twice as slow to become ready on the slow phone, and half as slow
again on the remote link. Content paints as fast, but controls the page draws itself (the live list)
wait for the download.

First visit download, in bytes:

|                     | Today, as sent | Reader, as sent | Today, gzip -9 | Reader, gzip -9 |
| ------------------- | -------------- | --------------- | -------------- | --------------- |
| Jobs                | 116,554        | 429,527         | 33,813         | 166,876         |
| Search with results | 175,114        | 500,077         | 37,364         | 171,370         |

**The server compresses nothing**, today or with the reader, so "as sent" is what travels and what was
timed. `reader.wasm` is 296 kB (125 kB gzip -9). A search inside the page transfers 6,661 bytes; today
it loads a 64,273-byte document. The reader's first Search document is 13 kB larger than today's,
because its state is also written into the island's attributes.

Over 300 page changes and searches in one document: one document load, one socket, no error, DOM nodes,
elements and listeners unchanged. **The JavaScript heap grew steadily, from 1.1 to 2.3 MB**, about
11 kB per round of three changes. Almost all of it is one array in blood-web's `boot` script, which
looks like its node table. A reload resets it.

Repeat with `BLOOD_CC=... BLOOD_WASM_LD=... blood/tools/reader-check/run.sh measure`.

## Checks

- Unit tests for the reducers, stale answers, cancellation, socket ordering, clear-once and the build
  name; server tests for the switch, policy, assets, guards and refused builds. Each of ten deliberate
  breakages of those rules made a test fail.
- `blood/tools/reader-check/run.sh` drives the installed Chrome (Python, no download, no injected
  script): 56 checks of the pages and the three fallbacks. It is not a gate, so CI does not run a
  browser.
- Gates and CI build `reader.wasm`; the bundle carries it and the smoke starts the packaged server with
  the switch off and on.

## Known problems

- A trap leaves a dead island (above).
- The heap grows with use (above).
- The job socket carries no "jobs unavailable" or ownership notice. The page asks again only after
  reconnecting.
- The whole job list and all result rows travel in the island's attributes.
- The reader's routes take ids 900 to 906 of the application's router.

## For the owner

1. Go on to the whole UI with blood-web, or not? It buys fast page changes and costs the first visit.
2. Should the server compress? It would help today's pages too, and cut the reader's first visit to
   about a third.
3. Is a trap that needs a reload acceptable? If not: ask upstream for recovery, or allow a small
   handwritten script. Nobody upstream was contacted.
4. Should download and save move into the page, or stay native forms?
