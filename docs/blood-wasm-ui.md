# Wasm reader prototype: Search and Jobs

A prototype for the owner to try before deciding on a WebAssembly UI for the whole app. It uses
[blood-web](https://github.com/anomalyco/blood-web) at `6c5bf35a295272aa863b7b6f11ff21ebdbd56eaa`
(MIT, its licence is in the bundle's `assets/LICENSES.txt`) and no handwritten JavaScript. It is
**off by default**. An independent review approved it at `a8460afb5d`, after returning it once
([evidence](blood-evidence.md#wasm-reader-prototype)).

## Try it

It needs `blood/dist/bin/kcc-rust`, Blood 0.0.28, and a clang with the wasm32 backend plus `wasm-ld`.
`WASI_SDK`, or `WASM_CC` and `WASM_LD`, name them; on a Mac with the Android NDK and Rust they are
found without.

```sh
make -C blood run-reader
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

| Action                                            | In the Wasm page                                                                                                                          |
| ------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------- |
| Search (Prowlarr)                                 | Yes, without reload, on today's GET addresses. A new search or leaving cancels the old one; a late answer is ignored                      |
| Back and forward                                  | Query, results and scroll position, for the last 8 addresses                                                                              |
| Loading, empty, failed, unconfigured, "Try again" | Yes                                                                                                                                       |
| Search and Jobs links                             | Without reload; title, heading focus and active section follow                                                                            |
| Job list and progress                             | Live over one `/api/jobs/ws` socket, reconnecting with backoff. The page carries the 50 listed jobs and counts the rest                   |
| Clear completed, force clear                      | One `DELETE` to the guarded endpoint, never retried; a failure is shown, and the keyboard stays on the control                            |
| Download, save, batch download                    | Today's native form post, which leaves the page                                                                                           |
| Select all, clear retained results                | Full server page                                                                                                                          |
| Anna's Archive source                             | Full server page                                                                                                                          |
| Other sections                                    | Normal links                                                                                                                              |
| Scripts off, Wasm or scripts blocked              | Today's forms and links                                                                                                                   |
| Server restarted with the switch off              | The open page loads its plain page at the next request or reconnection. A reload on reconnection loses a half-typed query and ticked rows |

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
  blood-web builds repeated shapes with `template.innerHTML`, attributes included and escaped. The
  elements whose attributes hold a title (tick box, Save, progress bar) are keyed, which keeps them out,
  and a test renders hostile rows and jobs and finds no title in a template. The typed query is not
  covered: it can appear, escaped, in the link addresses of a template.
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
alternating between the two UIs. The machine was shared (load 6 to 10). Both are timed with the same
clock, from the input to a frame drawn after the content is in the document. "Controls live" is the one
row that differs: the load event for today's pages, the end of hydration for the reader. Chrome ran
**without its 60 Hz frame limit and vsync**. On an ordinary display the unthrottled gain between
Search and Jobs shrinks to between nothing and about one frame, which nobody will notice: with the
normal frame rate the reviewer measured 36 / 35 and 42 / 29. Times in ms,
today / reader; **bold** where the reader is slower.

|                                     | Unthrottled   | Slow phone      | Remote        |
| ----------------------------------- | ------------- | --------------- | ------------- |
| First visit, Jobs, content          | 74 / 65       | 996 / 873       | 316 / 295     |
| First visit, Jobs, controls live    | 74 / 66       | 1626 / **3218** | 461 / **722** |
| First visit, Search, first row      | 118 / 120     | 1152 / 1071     | 301 / 284     |
| First visit, Search, all rows       | 140 / 140     | 1159 / 1080     | 322 / 304     |
| First visit, Search, controls live  | 140 / 141     | 1812 / **3421** | 452 / **701** |
| Repeat visit, Search, first row     | 94 / **104**  | 244 / **306**   | 116 / **126** |
| Repeat visit, Search, all rows      | 115 / **123** | 684 / 613       | 148 / **167** |
| Repeat visit, Search, controls live | 116 / **124** | 797 / 622       | 230 / 168     |
| Search to Jobs                      | 69 / 44       | 250 / 51        | 144 / 44      |
| Jobs to Search                      | 66 / 31       | 234 / 54        | 134 / 18      |
| New search, first row               | 113 / 78      | 259 / **273**   | 123 / 117     |
| New search, all rows                | 133 / 98      | 698 / 276       | 153 / 138     |
| Back to results, first row          | 110 / 28      | 250 / 67        | 114 / 27      |
| Back to results, all rows           | 132 / 50      | 552 / 79        | 171 / 48      |

Slow phone: CPU 4x slower, 150 ms latency, 1.6 Mbit/s down. Remote: 80 ms, 10 Mbit/s. These are
Chrome's emulation, not a device or a real link. Small gaps, unthrottled above all, are within the
spread between runs.

**Faster:** page changes and a whole new result list on a slow phone or a remote link, and going back
to results everywhere. **Slower:** on a first visit the content
appears as soon, but what the page draws itself waits about twice as long on the slow phone; and on a
repeat visit, or a new search on the slow phone, the first row shows a little later, because today's
page paints rows as they arrive.

An earlier table here timed today's pages to the load event and the reader only until its content was
in the document, which overstated what the reader gains.

First visit download, in bytes:

|                     | Today, as sent | Reader, as sent | Today, gzip -9 | Reader, gzip -9 |
| ------------------- | -------------- | --------------- | -------------- | --------------- |
| Jobs                | 116,554        | 430,796         | 33,813         | 167,428         |
| Search with results | 175,114        | 501,346         | 37,364         | 171,925         |

**The server compresses nothing**, today or with the reader, so "as sent" is what travels and what was
timed. `reader.wasm` is 298 kB (126 kB gzip -9). A search inside the page transfers 6,661 bytes; today
it loads a 64,273-byte document. The reader's first Search document is 13 kB larger than today's,
because its state is also written into the island's attributes.

The reviewer also timed a first visit through a compressing proxy, on the slow phone, before these
fixes, to "controls live": today / today with gzip / reader / reader with gzip, Jobs 1582 / 1185 /
3199 / 1867, Search 1749 / 1182 / 3427 / 1858. The server has no compression.

**The JavaScript heap grows for as long as the document lives, with no plateau.** blood-web never reuses
a node id, so the table holding them only lengthens. The reviewer measured 1.11 to 13.6 MB over 4,500
page changes and searches in one document. DOM nodes, elements and listeners stay flat. A reload resets
it.
Measured again after the fixes: 1.12 MB at the start, 2.28 after 300 changes, 6.62 after 1,500, 13.63
after 3,750 and still 13.63 after 4,500. It rises in steps, as an array does when it is enlarged.

Repeat with `blood/tools/reader-check/run.sh measure` (`ROUNDS=1500` for the long memory run).

## Checks

- Unit tests for the reducers, stale answers, cancellation, socket ordering, clear-once, which
  confirmation clears what, templates and the build name; server tests for the switch, policy, assets,
  guards, the search lane and refused builds.
- `blood/tools/reader-check/run.sh` drives the installed Chrome (Python, no download, no injected
  script): 59 checks of the pages and the three fallbacks. It is not a gate, so CI does not run a
  browser. It does not look into templates, which would take an injected script.
- Gates and CI build `reader.wasm`; the bundle carries it and the smoke starts the packaged server with
  the switch off and on.

## Known problems

- A trap leaves a dead island (above).
- The heap grows with use, without limit (above).
- A page that reloads by itself, after the switch is turned off or after an upgrade, loses a half-typed
  query and ticked rows.
- If a clear is slow, focus jumps to its button when it ends, even while the reader is typing.
- `tools/wasm-toolchain.sh` calls `rustc` even when `WASM_CC` and `WASM_LD` are both set.
- The job socket carries no "jobs unavailable" or ownership notice. The page asks again only after
  reconnecting.
- All result rows travel in the island's attributes, and the socket still sends every job.
- The reader's routes take ids 900 to 906 of the application's router.

## For the owner

1. Go on to the whole UI with blood-web, or not? It buys fast page changes and costs the first visit.
2. Should the server compress? It would help today's pages too, and cut the reader's first visit to
   about a third of the bytes. Recommended as the next step.
3. Is a trap that needs a reload acceptable? If not: ask upstream for recovery, or allow a small
   handwritten script. Nobody upstream was contacted.
4. Should download and save move into the page, or stay native forms?
