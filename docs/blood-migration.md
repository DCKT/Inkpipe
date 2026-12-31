# Rebuilding Inkpipe in Blood

**Migration in progress · baseline `bb01f7e0bf` · Bun remains the active runtime**

Build a second Inkpipe under `blood/` while the existing app remains runnable. The first
milestone is a browser upload of a synthetic CBZ, live progress from the real Rust converter,
and a readable KEPUB download. Prove that path before porting every integration. Ship only
after the new server and watcher can take over a copy of the existing data and roll back.

## Current handoff

The [development server](../blood/README.md) serves Search, Latest, persistent
settings at `/settings` and [book conversion](../blood/features/convert/README.md)
at `/convert`. Start it with a disposable `INKPIPE_DATA_DIR` and set
`INKPIPE_KCC_BINARY` to the built converter. The server validates and upgrades
that database before accepting connections. The native watcher uses the same
database to schedule enabled watches. Use the Bun app for normal work.

C5, D1–D7, E1, E2, E4, Telegram-only E5 and F1 are merged into `blood/wave-2`.
[F2 packaging](../blood/release/README.md) was approved at `c25db9401d` for its
code and local macOS evidence, and the fixes for that review's findings at
`ee9a44f723`. Hosted CI ran at `899f9d23d9` and failed two Blood tests on Linux.
Their fixes await review and another hosted run, so F2 is not yet complete.
E3 browser push and the two-channel acceptance case remain pending. See the
[Codex handoff](agents/handoff-wave-3.md) for review history and owner decisions.

### Wave 2 progress

| Assignment | Evidence                                                                                                                                                                                                  | Review                                                                                                                               |
| ---------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------ |
| C1         | [Native HTTP server](../blood/app/server/README.md) and shared ID, settings and error codecs. Fixture handlers replay success and validation failures. Unknown API paths stay JSON.                       | Astra approved `90883df14c`.                                                                                                         |
| C2         | [SQLite storage](../blood/platform/store/README.md) upgrades known schemas through 0007 and preserves old values and counters. New databases use Rust KCC and `kobo-libra-colour`.                        | Astra approved `810d754dc0` after checking rollback, rejection of unknown histories and exact numeric round-trips.                   |
| C3         | [Browser shell](../blood/web/shell/README.md) keeps output and cropping selections across archive checks. Chrome passed keyboard retry, history, mobile touch and cancellation of an obsolete submission. | Astra approved `53e59586f1`.                                                                                                         |
| C4         | [Settings](../blood/web/shell/README.md#settings) saves all eight sections and flags unsupported Rust options. Legacy imports, section edits and export survived a restart.                               | Astra approved `67fd900d53` after restoring a 60 KiB backup through both routes and checking that larger edits preserve stored data. |
| C5         | [Book conversion](../blood/features/convert/README.md) streams a CBZ, runs the pinned Rust KCC and serves the result once. Evidence below.                                                                | Opus approved `0dcfae4ecd` after asking for changes at `cdac5a92d1`. Accepted by the owner in place of Astra.                        |

Chrome verified keyboard error focus and retry on the settings page at the
integrated C4 merge `1c562887dc`. The layout fit widths from 320 to 1,280 CSS
pixels. The server rejects settings writes whose full JSON backup would exceed
60 KiB, including defaults and saved credentials.

#### C5 evidence

Measured on arm64 macOS with Blood 0.0.25, synthetic data and disposable
directories.

On the merge `70929f4681`, the uncached Blood suite passed 74 of 74. The frozen
check, lint, native and Wasm builds, the CI smoke script with the real converter,
`bun run test` (1132 passed) and `bun run typecheck` also passed.

Checks on the review fixes:

- `blood --frozen check` and `lint` (no warnings) pass, as do the HTTP proof,
  server, watcher and Wasm builds. The Wasm build used Android NDK clang and
  Rust's `wasm-ld`. `bun run test` (1132 passed) and `bun run typecheck` pass.
- The uncached Blood suite passed 74 of 74 in eight consecutive sequential runs.
  An earlier set of eight failed twice on two timing assumptions in tests (a
  500 ms conversion timeout, and reading storage as soon as `done` arrived), which
  were fixed before the count restarted.
- Loopback tests cover replay after reconnection, one terminal event, keepalive,
  a second stream finishing after the book is taken, missing, running, failed,
  downloaded and expired IDs, two simultaneous downloads, the download time limit,
  aborted, slow, oversize and rejected uploads, storage failures during an upload,
  idle, partial and stalled connections, a flood during shutdown, the startup
  sweep, a failed job followed by a successful one, and shutdown that kills the
  converter. With the real converter they check KEPUB, EPUB and CBZ output,
  `unzip -t`, the default KEPUB entry list and a non-ASCII filename. An
  application test checks that conversion leaves saved settings unchanged.
- The CI smoke script, run locally, converted `synthetic.cbz`, matched
  [kepub-entries.txt](../blood/fixtures/legacy/kepub-entries.txt), got 404 on the
  second download and left no files. Hosted CI has not run.

Browser run by the integrator at `cdac5a92d1`, before the fixes, in headless Chrome
159.0.8154.113 with a throwaway profile over loopback:

- With the real `kcc-rust`, a keyboard submit of `synthetic.cbz` showed live
  status through htmx SSE and "Converted 1 of 1 pages". The download saved as
  `synthetic.kobo.kepub.epub`, passed `unzip -t` and matched
  `kepub-entries.txt`. Reloading then gave the 404 "no longer available" page.
- A non-CBZ upload gave a 422 with the error focused and the output choice kept.
  The retry produced a CBZ.
- With the gated test child, reloading and leaving then returning mid-job replayed
  the history. A TCP proxy cut the event stream mid-job, and the page reconnected
  by itself on a second event stream and finished without a reload, with no
  further connections after the terminal event. A failed conversion appeared live
  with a retry link.
- Without the htmx files, the reload fallback finished and stopped reloading
  (gated test child). At 320 CSS px there was no horizontal overflow.
- SIGTERM removed finished books that had not been downloaded, and no converter
  remained.

The integrator repeated the run at `0dcfae4ecd` with the same results, apart from
the live failure and the reload and leave/return cases, which were not repeated.
With `convert/input` missing, the form showed "Could not store the upload. Check
the server's data directory." and kept the output choice. The retry succeeded once
the directory was back.

Opus re-review at `0dcfae4ecd`, on arm64 macOS:

- Eight of eight sequential uncached suite runs passed 74 of 74.
- Undoing each of ten fixes in a scratch copy made its new test fail.
- A completely full disk gave 507 on both upload routes, and uploads recovered
  once space returned. A second open stream ended in `done` in 40 of 40 trials.
- SIGTERM during a connection flood exited in 0.03 s or less. 47 held connections
  delayed nothing, 60 delayed a request by about 1.8 s and 80 got 503.
- The real ten-minute, thirty-minute and one-hour limits were not run at full
  length.

Other measurements at `cdac5a92d1`:

- The reviewer saw server-only peak RSS of 7.0 MB across a 600 MB upload and
  download, no trap over about 3,600 mutated requests, and one 200 with five 404s
  for six concurrent downloads. They judged the `shareable` SQLite change sound:
  each call opens its own connection with `FULLMUTEX` set.
- The implementer's 256 MiB upload and download peaked at 6 MiB sampled server
  RSS with the test converter, which says nothing about converter memory. SIGINT
  during a held conversion exited 0 and left no job files or converter.

Open limitations:

- As of that commit, nothing had run on Linux or in hosted CI.
- A download cut off by its ten-minute limit loses the book.
- Reconnecting mid-conversion was exercised with the gated test child. The real
  converter finishes the synthetic book too quickly to interrupt.
- No page progress while converting, because captured KCC is silent. The events
  are queued, started and the page summary.
- Jobs are lost on restart. A hard kill can orphan a running converter. The next
  start sweeps its files.
- The upload form has no drag-and-drop, upload progress or automatic download.
- Live status needs the two htmx files. Without them the page reloads itself.
- Every response closes its connection. Other routes are serialized, except those
  a feature answers outside the lock: the Prowlarr routes and the job sockets.
- A local program holding 64 or more connections makes new requests get 503.

### Wave 3 progress

| Assignment | Evidence                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     | Review                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| ---------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| D1         | [Jobs](../blood/features/jobs/README.md): persisted jobs, JSON API and WebSocket, startup recovery and a live panel on every page. No producer exists until D5 and D6.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       | Opus reviewed `5efeba25cc`: revise. Opus approved `ac926c6681`, merged as `fef47c3f08`.                                                                                                                                                                                                                                                                                                                                                                                                                        |
| D2         | [Discovery](../blood/features/discovery/README.md) search, Latest and shared title matching on `blood/d2`, with `blood/wave-2` at `6590a282ac` merged. Matching replays the legacy tests and recorded legacy outputs. A loopback Blood provider covers failures, concurrency, departed clients and shutdown. Selection has no action until D5. On merged head `b323bba2f6`, arm64 macOS: frozen check, lint, native and Wasm builds passed; five uncached Blood suites passed 136 of 136; `bun run test` (1132), typecheck and the CI smoke steps passed. Hosted CI and Linux have yet to run.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               | Opus reviewed `b7f30a1ff8` and `16146d7917`: revise. Opus approved `a9922c1d0b`, merged as `fca49c17c5`.                                                                                                                                                                                                                                                                                                                                                                                                       |
| D3         | [Delivery](../blood/features/delivery/README.md) provides the Copyparty folder API, upload, job directories and a folder picker. D5 will connect the picker and upload to a page. The loopback Copyparty 1.20.29 probe at `d997fd77b9` verified file placement, interrupted PUTs and limited cleanup on macOS. Follow-up tests cover indeterminate deletion checks, retry guidance on uncertain uploads, size mismatches in both directions, invalid local upload paths and silent non-admin rescan denials. The targeted acceptance run found eight failing cases before the fixes, then all 53 affected Delivery and HTTP client tests passed. Two further acceptance cases for strict UTF-8 and duplicate directory keys failed at `433ac186ed`. After those fixes all 29 targeted Delivery tests passed.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 | Opus approved `7e3eadaf49`, `12e459cd7d` and `e43fea033c`, and approved `98c86642b8` with minor findings. GPT-6.2 Sol requested changes at `d997fd77b9` from source review. `gpt-6.3-astra` at medium effort requested changes at `433ac186ed141906158a7cff505adc3704d018da`. A fresh `gpt-6.3-astra` at medium effort approved `d73424dc261db691375fefc890396d17ef01902f` after independent loopback and mutation checks and an uncached 215/215 suite. Merged as `5860c0d6a367c4ec47ff5c558a73cd5848d4d86c`. |
| D4         | [Komga library](../blood/features/komga/README.md) on `blood/d4`, with the approved seam `e43fea033c` merged. Legacy API shapes, every book page, and browser library, series and cover routes. Covers have three running and three waiting places. Pages have one of each. The follow-up reports partial lists on repeated final pages and limits each transfer to the remaining listing budget. A silent cover burst waits for its pending probes before opening another. On arm64 macOS, five uncached Blood runs passed 227 of 227, as did frozen check, lint, native and Wasm builds, both SQLite probes, CI smoke, Bun tests (1,132) and typecheck. See the [D4 browser results](#d4-browser-results). Hosted CI and Linux are pending.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                | Opus requested changes at `8c188d77ed`. `gpt-6.3-astra` at medium effort requested changes at `b56b597b4de9566d78ceb714496181c0b93706e3`. A fresh `gpt-6.3-astra` at medium effort approved `4e6f02acc50afb928347a50c41f1f160684c3888` after 227/227 uncached tests, all 16 browser checks and independent loopback verification.                                                                                                                                                                              |
| D5         | [AllDebrid downloads](../blood/features/download/README.md) adds native Search and Latest forms, save-only, replay protection, bounded batch intake, a shared Rust converter queue and Copyparty delivery. The synthetic pipeline covers a competing jobs owner, two jobs sharing a new folder, uncertain uploads and two real archive conversions. Search and Latest filter credential-bearing links in JSON. With scripts disabled, Enter in the typed folder field submitted the selected row on both pages in Chrome. A blocked shutdown write leaves recovery to the next owner.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        | `gpt-6.3-astra` at medium effort requested changes at `332430ac0d7f83c5724e593bf69f92c36888e0ad` and `19af3598a6599cd5e460e74983965e9a709f8339`. A fresh `gpt-6.3-astra` at medium effort approved `3c3d6df984618adfedb7f492e5bca4471e36a119` after 261/261 uncached tests and independent browser, SQLite recovery and API checks. Merged as `4c3ff378054bc5fc714fe5e9476dd1be6b3b97cc`.                                                                                                                      |
| D6         | [Anna’s Archive](../blood/features/annas/README.md) connects Search, a server-backed batch selection, direct download and optional Copyparty delivery. The unchanged base lacked the source option in Chrome. Loopback acceptance checks cover mirror fallback, 50% progress, redirect refusal, one upload per file, uncertain delivery, browser selection and folder provenance, missing Copyparty, cleanup and cancellation. Follow-up regressions cover the shared Copyparty lane, credential filtering, and single-use review tokens that survive a full queue, atomic registration before acknowledging submissions, and interrupted status for waiting jobs on shutdown, and startup recovery when a competing writer blocks finalization.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             | `gpt-6.3-astra` at medium effort requested changes at `479786fe5d3e567d8fa446da1dff95e2fad8122c`, approved `4521665845b0d1bf4fcb1a7c42a5f125d780978c`, and requested changes on `8708a76ceb75ace69f69e7941fd0e7c7bc93d68f` and `9024eb4f1d82c647d168dca0b4fcfd6f1104d263`. A fresh `gpt-6.3-astra` at medium effort approved `d03b950803f44bfb8bcdd95b33a8eccc7281257c` after an independent 266/266 suite and SQLite contention and recovery probes.                                                          |
| D7         | [Results](../blood/features/results/README.md) shows Komga matches by series name and metadata title on Search and Latest. The acceptance test failed on the base with the labels missing. Loopback tests cover the 0.4 boundary, a delayed catalog response, select-all, distinct retained lists, replay, and selected downloads appearing on the live Jobs socket. A review regression reproduced a partial credential in a long Komga title. Oversized titles now fall back to a bounded label, and the synthetic credential stays out of Search and Latest. Five uncached Blood runs passed 278/278 on arm64 macOS. Frozen check, lint, native and Wasm builds, both SQLite probes, CI smoke, Bun tests (1,132) and typecheck passed. Headless Chrome covered day and night layouts from 320 to 1920 px, forced colours, keyboard selection with scripts disabled, and the Jobs panel updating without a reload.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         | `gpt-6.3-astra` at medium effort requested changes at `43401f035fa34924de10af400cbc0b925056c54f`. A fresh `gpt-6.3-astra` at medium effort approved `bae46aff2bc5f7cfb644ac909eb640d202993651` after 7/7 focused tests and independent loopback privacy and UI checks. Merged as `b2b3caaeb5aa90415e3d1859747519087af03863`.                                                                                                                                                                                   |
| Koguchi    | The [shell](../blood/web/shell/README.md) restyles every page as the approved [design](design/README.md), with day and night editions, an Overview at `/`, Search at `/search` and assets built into the server. Implementer browser checks only, in headless Chrome at 320 to 1920 px. Integrator, headless Chrome, at `9421864891`: all pages matched the prototype at 1440 and 390 px, day and night; lowest text contrast 5.4:1; no horizontal overflow at 320, 768 and 1024 px or at 200% zoom with ordinary names; no provider call from the Overview; the press animated and the page drained when the book was ready; download once; with reduced motion only stepped page changes remained; a live update kept list scroll, focus and half-typed settings text without a reload; the phone jobs panel opened with Enter and closed with Escape, returning focus; a focus outline existed on every stop of six pages; without assets the pages were styled and a conversion completed through the reload fallback. Integrator, headless Chrome, at `739dc26ae9`: 22 s after the server died the closed phone button showed "offline" and the opened panel said disconnected; nothing inside the closed panel took Tab focus; a panel opened at 390 px kept its Close button at 1300 px; the Overview's Search and Choose a file buttons showed a ring with a gap, day and night; 90-character titles, indexers and categories caused no horizontal overflow at 320 to 1440 px on six pages; a live update kept list scroll, focus and half-typed settings text; the press ran and the book finished. | Opus reviewed `9421864891`: revise. Opus approved `739dc26ae9`. Merged as `982c06ab57` with the scripts-off button fix it recommended (`9fef1781c1`), which the integrator read and Opus has not rechecked.                                                                                                                                                                                                                                                                                                    |

D1 browser evidence, integrator, headless Chrome, at `5efeba25cc`: two tabs
converged after clear completed; text half-typed in Settings survived a panel
update with no reload; a row inserted by SQL appeared within 15 s; after SIGTERM
"Updates disconnected" showed after about 11 s, and after a restart the panel
reconnected in 1.4 s and 11.8 s in two runs, with interrupted jobs shown as
failed; clear completed worked from the keyboard with its confirmation; a
conversion ran beside the live panel; HTML in a title was shown as text; no
horizontal overflow at 320 or 390 px; without assets the static panel had no
scripts.

At `ac926c6681`, same method: an update kept the list's scroll position and
focus without a reload; a title holding the panel marker left `/api/jobs` valid
and showed as text; an unreadable row was left out while the server kept
running. A second server on the same data showed its jobs as read-only and
answered 503 to a delete. When the first server stopped, the second took over
and marked the interrupted job FAILED.

After the merge at `fef47c3f08`, on arm64 macOS: frozen check, lint, native and
Wasm builds passed; three uncached Blood suites passed 99 of 99; `bun run test`
passed 1,132 tests and `bun run typecheck` passed. The CI smoke script first
failed because it looked for a sidebar label that D1 replaced. It now looks for
the conversion page's own heading and passes locally. Hosted CI and Linux have
yet to run.

The D1 follow-up on `blood/d1` fixed the review's minor findings, and Opus approved
it at `d63fcd192a`: requests answer at once while recovery is blocked, a database
deleted at runtime stays deleted, startup makes the database files private (0600)
or refuses to start, and lock errors are named truthfully. On a synthetic
database, the Bun app kept working beside the Blood server after the change.
Opus then approved `e6e8323741` and `21b5287a7c`: a refused startup prints one line
with the file, the cause and what to do, and the last two guards have tests.

D2 browser check at `b7f30a1ff8` (integrator, headless Chrome, fake Prowlarr):
the unconfigured page links to Settings. After saving Prowlarr settings, a
keyboard search with Japanese and quotes gave a bookmarkable URL and three
results, newest first. HTML in titles and a `javascript:` magnet were
neutralised, and the API key was absent from the page and the log. Empty and
HTTP 500 states were shown. `/settings` answered in 7 ms during a 6 s search,
and the late answer to an abandoned search did not replace the newer page. There
was no horizontal overflow at 320, 390 or 768 px.

D2 browser check (integrator, headless Chrome, fake Prowlarr, at
`16146d7917`): four searches abandoned by closing their tabs freed their slots in
under 0.1 s, with all four provider requests cancelled. Links from another site
to `/latest` and `/search` made no provider call and showed no jobs panel until
Refresh or Search was pressed, which then worked. The jobs marker and HTML in a
title were shown as text, and the API JSON parsed. An API key placed in a category
name was absent from the results page and the logs. Sizes and indexer names
stayed whole at 1200 px, with no horizontal overflow at 320, 390, 768 or 900 px.
This check did not look at descriptors.

After the D2 merge and the approved [Koguchi design](design/README.md), at
`ab9dc1d4d8` on arm64 macOS: frozen check, lint, native and Wasm builds passed;
three uncached Blood suites passed 136 of 136; `bun run test` passed 1,132 tests;
typecheck and the CI smoke script passed. In headless Chrome a book was converted
and downloaded once while a 4 s search was still running, and the jobs panel was
live on every page. Hosted CI and Linux have yet to run.

After the Koguchi merge at `982c06ab57`, on arm64 macOS: frozen check, lint, native
and Wasm builds passed; three uncached Blood suites passed 168 of 168; `bun run
test` passed 1,132 tests; typecheck and the CI smoke script passed. Safari, Firefox,
real phones and screen readers are untested, and the decorative kanji still need a
Japanese reader.

On D3 merge `5860c0d6a367c4ec47ff5c558a73cd5848d4d86c` (arm64 macOS),
Blood 0.0.25 verified five pinned dependencies with an unchanged lockfile.
Frozen check and lint, test child, HTTP proof, server, watcher and both Wasm
builds passed. Five locked uncached suites passed 215/215. Both SQLite CI
probes and the native server smoke passed, including conversion, one-time
download, startup job-directory sweep, settings persistence and the
self-Copyparty error response. Frozen Bun install, all 1,132 Bun tests and
typecheck passed. The browser preview used an archive of the existing pinned
Blood checkout and the installed local Wasm tools. The existing pinned macOS
KCC binary was reused. Hosted CI and Linux remain unverified.

#### D4 browser results

The follow-up was replayed in headless Chrome against a synthetic loopback
Komga. All 60 requests finished in each of 16 passes. Five fixture covers were
missing. With no provider delay the first visit took 1.1 s. With a 1.5 s delay
per cover it took 31.1 s. Both visits showed all 55 available covers.

When every thumbnail stalled, the first visit finished in 8.3 s with three
502 timeouts and 57 refusals reported as 503. Each immediate reload finished
in 0.5 s with all 60 reporting 503, with or without the cache. A separate
loopback replay starting the five peers 0.5 s after the first provider request
finished in 8.58 s and made three provider requests.

With one stalled thumbnail, every visit showed all 54 healthy covers and the
five fixture 404s. The stalled cover returned 502 on the first visit and 503
on both reloads. On ordinary reloads, Inkpipe received requests only for the
six unsuccessful covers. Clearing the browser cache sent all 60 requests again.
The table shows when the last response arrived.

| Delay on other covers | First visit | Ordinary reload | Reload after clearing the browser cache |
| --------------------- | ----------- | --------------- | --------------------------------------- |
| 0 s                   | 8.3 s       | 0.5 s           | 1.0 s                                   |
| 0.5 s                 | 14.0 s      | 1.6 s           | 11.4 s                                  |
| 1 s                   | 24.4 s      | 2.6 s           | 21.2 s                                  |

A loopback provider replay at production limits reported a partial list for
two identical pages without `totalElements`. Five distinct 14 MiB pages returned
the first four results and the truncation header. The API tests also cover an
oversized malformed final page, a first page above the bound, and a listing
that fits the byte budget exactly.

On D4 merge `736abc4280a2456317b0c829466fa65a053826ca` (arm64 macOS),
Blood 0.0.25 verified five pinned dependencies with an unchanged lockfile.
Frozen check and lint, test child, HTTP proof, server, watcher and both Wasm
builds passed. Five locked uncached suites passed 247/247. Both SQLite CI probes
and the native smoke passed. Frozen Bun install, all 1,132 Bun tests and
typecheck passed. The preview used the existing pinned Blood source and the
installed Wasm tools. Hosted CI and Linux remain unverified.

On the D5 merge `4c3ff378054bc5fc714fe5e9476dd1be6b3b97cc` on arm64 macOS,
Blood verified five pinned dependencies. Frozen check, lint, test child, HTTP
proof, server, watcher and both Wasm builds passed. Five locked uncached
suites passed 261/261. Both SQLite CI probes and native smoke passed with the
existing converter. All 1,132 Bun tests and typecheck passed with installed
dependencies. Live providers, Linux and hosted CI remain unverified.

D6 merged as `9fcdd7b24046d7208dd6e2cedd00bd827dc5032e`. A fresh
`gpt-6.3-astra` at medium effort requested changes on that merge because two
D5 fixtures bypassed the relocated job finalization and remote cleanup could
run before the archive worker stopped. The same model and effort independently
approved the integration fix `4f3506dbe82c3260d22587a606755eb9175ed893`.
The reviewer observed 14 jobs finalized at shutdown in 0.074 seconds and all
14 recovered on restart after a 0.349-second exit with a blocked writer.

On `4f3506dbe82c3260d22587a606755eb9175ed893` on arm64 macOS, five locked
uncached suites passed 274/274. Pinned fetch, frozen check, lint, test child,
HTTP proof, server, watcher, both Wasm builds, both SQLite probes and native
CI smoke passed. All 1,132 Bun tests and typecheck passed with installed
dependencies. Live providers, Linux and hosted CI remain unverified.

On the D7 merge `b2b3caaeb5aa90415e3d1859747519087af03863`
(arm64 macOS), five locked uncached suites passed 278/278. Pinned fetch,
frozen check, lint, test child, HTTP proof, server, watcher, both Wasm builds,
both SQLite probes and native CI smoke passed. All 1,132 Bun tests and
typecheck passed with installed dependencies. Linux and hosted CI remain
unverified.

### Wave 4 progress

| Assignment | Evidence                                                                                                                                                                                                                                                                                                                                                                                                          | Review                                                                                                                                                                                                                                                                                                                                                                                                      |
| ---------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| E1         | [Watches](../blood/features/watches/README.md) restores native CRUD, editing, acknowledgement and manual matching. Overlapping triggers admit only one alert per watch and provider GUID. The review follow-up keeps raw GUIDs private, drops Prowlarr-origin torrents at admission and validates magnets before selecting a fallback. Legacy alert reads apply the current link policy without rewriting SQLite. | `gpt-6.3-astra` at medium effort requested changes at `d72bd274ca58eda2c530018a9ad70f3a5cd27767`. A fresh `gpt-6.3-astra` at medium effort approved `3f6da3c9af3e67d5a36247e7c744edc4a1816ddc` after 8/8 focused tests and independent loopback checks. Merged as `11282c3eeba101a852a6fe584b1a258888c7cc1d`.                                                                                               |
| E2         | [Native watcher](../blood/watcher/) schedules enabled watches from the shared SQLite store and dispatches committed alerts through the E5 notification seam. Fake-clock and race tests exercise cadence, refresh, and deduplication. The native smoke checks that the server keeps serving after watcher shutdown.                                                                                                | `gpt-6.3-astra` at medium effort requested lint fixes at `be827a766fb7391c3ff6ca7d6dbd1d71da422954`. A fresh `gpt-6.3-astra` at medium effort approved `dcdc73c07fc3e3fe3bc8e37986d720bc783cfa85` after independent lint, 2/2 focused checks and native probes. Merged as `44dc7ad1850dfd19692eae11f07a6fc8d777c510`.                                                                                       |
| E4         | [Telegram](../blood/features/telegram/README.md) provides the saved-settings test message, bounded match formatting and server-owned callback polling. Loopback tests exercise recipient rotation, replay and shutdown with fixture actions. The owner accepted that the test result reloads the saved Settings and clears unsaved edits.                                                                         | `gpt-6.3-astra` at medium effort requested changes at `06801ed1436f9eff4fef2b646468653f5aaaa15b`. A fresh `gpt-6.3-astra` at medium effort approved `d1d98fdb7e55f224e1340f396befd80fceb65817` after 6/6 focused tests and a synthetic smoke run. Merged as `2194f3470dfe0ccffda246a5e124f6c464a1511b`.                                                                                                     |
| E5         | [Watch actions](../blood/features/watches/README.md) and [Telegram dispatch](../blood/features/telegram/README.md) use committed alerts and refresh the exact release before transfer. Telegram pauses the watch on download admission or confirmed save. Explicit actions on other unread alerts still work while the watch is paused. The browser hides actions when no safe link is stored.                    | Fresh `gpt-6.3-astra` agents at medium effort requested changes at `a51301fa85602f9d2b9038c85424eb3a85778659` and `750c1ed5234f758332f9187a2798f55eccc699a2`. A fresh `gpt-6.3-astra` at medium effort approved `13cf7de8efde750ad2f78445548c968fd043755c` after 142/142 focused tests, independent loopback checks, and two native Milestone 3 runs. Merged as `ea17c15a2e6e762cabae966412830f8bdaf2f83e`. |

On the E1 merge `11282c3eeba101a852a6fe584b1a258888c7cc1d`
on arm64 macOS, five locked uncached suites passed 287/287. Pinned fetch,
frozen check, lint, test child, HTTP proof, server, watcher, both Wasm
builds, both SQLite probes and native CI smoke passed. All 1,132 Bun tests
and typecheck passed with installed dependencies. Linux and hosted CI
remain unverified.

On the E2 merge `44dc7ad1850dfd19692eae11f07a6fc8d777c510`
on arm64 macOS, five locked uncached suites passed 289/289. Pinned fetch,
frozen check, lint, test child, HTTP proof, server, watcher, both Wasm
builds, both SQLite probes and native server/watcher smoke passed. All
1,132 Bun tests and typecheck passed with installed dependencies.
Linux and hosted CI remain unverified.

On the E4 merge `2194f3470dfe0ccffda246a5e124f6c464a1511b`
on arm64 macOS, five locked uncached suites passed 295/295. Pinned fetch,
frozen check, lint, test child, HTTP proof, server, watcher, both Wasm
builds, both SQLite probes and native server/watcher smoke passed. The
smoke fixture left the Telegram chat ID empty. All 1,132 Bun tests and
typecheck passed with installed dependencies. Real Telegram, Linux and
hosted CI remain unverified.

On the E5 merge `ea17c15a2e6e762cabae966412830f8bdaf2f83e`
on arm64 macOS, five locked uncached suites passed 299/299. Pinned fetch
verified five packages. Frozen check, lint with advice only, test child,
HTTP proof, server, watcher, both Wasm builds, both SQLite probes and native
CI smoke passed. All 1,132 Bun tests and typecheck passed with installed
dependencies. In the native Telegram milestone, the manual and scheduled
race produced one alert, one send and one save. Pause survived restart,
callback replay transferred nothing and the same GUID produced no second
notification. Chrome passed at 320, 390, 768 and 1440 px. Live Telegram,
Linux and hosted CI remain unverified. A crash after an external AllDebrid
save and before the SQLite acknowledgement can leave the action eligible
for replay under the existing schema.

### Wave 5 progress

| Assignment | Evidence                                                                                                                                                                                                                                                                                | Review                                                                                                                                                                                                                                                                                                                                                                                                                          |
| ---------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| F1         | [Operations](../blood/app/ops/) provides local API docs, a development-only read-only explorer, structured job events and optional OTLP for server and watcher. The [A1 matrix](../blood/fixtures/legacy/compatibility.md) accounts for 34 callable and three deferred push operations. | `gpt-6.3-astra` at medium effort reported findings at `b769a0639ee51b2ed666b89f915c2c63e064ffcd` before the review session ended. Fresh `gpt-6.3-astra` reviews at medium effort requested changes at `57af7e9ecd968a9484034230aa14e0ca822ae8b0` and `e81587b233e1e807f773991a839f8dfd8b391176`, then approved `516b29048f1f50760f4179cabc41da20958303da` after 170/170 focused tests and independent native and Chrome checks. |

F1 merged locally as `14aeb787196f3510600367412bc93f7e0318315e`. On arm64
macOS, five locked, uncached suites passed 306/306. Pinned fetch verified
five packages. Frozen check and lint, test child, HTTP proof, native server
and watcher, both Wasm builds, both SQLite probes and native CI smoke passed.
All 1,132 Bun tests and typecheck passed with installed dependencies.
Post-merge loopback probes verified logs, metrics and traces from both
processes, no export when unset and no synthetic secrets in telemetry.
With a stalled receiver, 12 requests took 19 ms and the slower process
stopped in 192 ms. Chrome passed 54 script-disabled layouts and keyboard
submission. Pre-dispatch connection shedding falls outside HTTP request
counters. Real collector interoperability, Linux and hosted CI remain
unverified.

| Assignment | Evidence                                                                                                                                                                                                                                                                                                                                                                                                    | Review                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| ---------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| F2         | [Native prerelease packaging and rehearsal runbook](../blood/release/README.md) with Ubuntu amd64 and arm64 artifact jobs, extracted artifact smoke and a systemd lifecycle check. Ingress stays on loopback; LAN or public exposure awaits an owner decision. Hosted CI at `899f9d23d9` (run 52989937990) passed both Linux builds, packaged smokes and the systemd lifecycle with its 3001 to 3000 proxy. | A fresh Claude Opus at medium effort, chosen by the owner in place of Astra, approved `c25db9401de555d5731290462be1412045b24db0` with six non-blocking findings. The approval covers the code and local macOS evidence only. A second fresh Claude Opus at medium effort approved the fixes at `ee9a44f723a48ad09aa319b2aba34a4a054c2526` with five non-blocking findings, on the same terms. A fresh Claude Opus at medium effort reviewed the hosted test fixes at `c0bcbd1862` and returned revise; re-review pending. |

F2 was committed directly on `blood/wave-2`. On arm64 macOS at `c25db9401d`,
five locked, uncached suites passed 306/306. Pinned fetch, frozen check and
lint, test child, HTTP proof, native server and watcher, both Wasm builds,
both SQLite probes, CI smoke, the extracted-bundle smoke, 1,132 Bun tests and
typecheck passed. The reviewer independently passed one uncached 306/306
suite, the native builds, probes, both smokes and the Bun gates, but did not
rerun the Wasm or HTTP proof builds. Broken bundles, bad ports, corrupt
databases, foreign Hosts and Origins and a truncated backup all failed as
they should.

The owner approved fixing the six findings of that review. The fixes, approved
at `ee9a44f723` (what had not run is as of then):

1. Backup runbook: fixed. Backups go to a private directory under the operator's
   home, a failed step leaves none, and a failed checksum stops the restore. The
   README blocks passed success, tar, checksum and damaged-archive cases pasted
   into interactive bash and zsh on macOS, with `sudo` and `chown` shimmed. GNU
   tar and a real Ubuntu host are untried.
2. Crash behaviour: the socket and proxy now use `BindsTo=`. No automatic
   restart; the runbook gives the recovery command. The restart policy is to be
   decided before F4 cutover (legacy Compose uses `unless-stopped`). The systemd
   behaviour has not run.
3. CPU baseline: Linux artifacts build with `BLOOD_CPU=generic`, and the runbook
   states the requirement. Cross compiles on macOS passed no `-march` with it;
   no Linux binary has been linked or run.
4. Target ordering: added `After=inkpipe-blood.socket`. The missing ordering came
   from the socket's `DefaultDependencies=no`. No cycle found by reading.
5. CI lifecycle: now covers a `PORT` override, a target restart, a server crash
   and recovery, with diagnostics on failure. The build job stops after 45
   minutes, an estimate. None of it has run.
6. Exact revision: pull request jobs check out and name the branch head SHA. Not
   run.

At `ee9a44f723` the implementer and the reviewer each passed an uncached
306/306 suite, frozen check and lint, native builds, SQLite probes, both
smokes, 1,132 Bun tests and typecheck. The Wasm builds were not repeated,
since no Blood source changed. The reviewer's open findings:

1. `format:check` failed on 26 migration docs, which would have stopped the
   Tests workflow before its Bun tests. Fixed by a separate formatting commit.
2. `DynamicUser=yes` on `inkpipe-blood.service` resolves to the static
   `inkpipe-blood` account, so the proxy can read the data directory. Give it a
   distinct `User=` before F4. From reading the systemd source.
3. Interrupting the backup block in zsh leaves a private `.partial.` directory.
   Bash cleans it up. Reproduced.
4. `wait_closed` in the CI lifecycle check passes if `ss` itself fails.
5. `systemd-analyze verify` can exit 0 despite warnings. The real start and
   restart checks carry the proof.

Hosted CI later passed the Linux builds, smokes, proxy and systemd lifecycle
(below). Still unverified: the runbook on a real Ubuntu host, a real telemetry
collector and the rest of `blood.yml` on Linux. LAN or public exposure awaits an
owner decision.

Hosted CI then ran on [PR 6](https://github.com/DCKT/Inkpipe/pull/6) at
`899f9d23d9`. Blood Linux artifacts (both architectures: build, packaged smoke,
systemd lifecycle) and Tests passed. Blood workspace failed its test step in
runs 52989938041 (305/306) and 52989958056 (304/306). Its later steps have not
run. Fixes:

1. Connection admission (product). A burst within 48 handlers and 16 waiting
   places could get 503 while handlers were idle but not yet running, because
   only the 16-place queue was counted. The server now counts open connections.
   A test with no handler running fails every time without the fix on macOS
   (20/20 alone, 5/5 with the conversion package).
2. The hosted 503 itself was not reproduced on macOS by the reviewer. The
   admission bug is real, but the test's previous crowd not yet being released
   explains that failure equally well. The fixes cover both: the test now waits
   for each crowd to be released, and a second test has crowds leave while the
   next one arrives.
3. Cover descriptor test (test only). On Linux a waiting socket also holds an
   `eventfd`, so the fake's three held connections cost nine descriptors, not
   six (read in the Blood 0.0.25 source and matching `22 > 19`). The test now
   counts after the fake has closed its own, and allows no increase. Hosted
   Linux has to confirm this.

A fresh Claude Opus at medium effort reviewed `c0bcbd1862` and returned revise:
the product change was sound, the tests and documents needed fixes. Those are
made.
A fresh Claude Opus at medium effort approved
`967af2be33ef889c8628b903c04d1504ee43d5a7` after its own 308/308 suite, an
overload probe and wiring mutations. Open, none blocking:

- The admission test covers the helper and the counter, not the server's own
  queue size. Setting that one line back to 16 places passes every test.
- A slot is freed just after the socket closes. More than seven late releases
  in the "idle, partial and stalled" test would give a 503 on correct code.
  Seen only with an injected delay; look here first if it fails again.
- The crowd test detects steady slot leaks, not rare ones.

The hosted run on the fixed commit is pending.

### Wave 0 baseline

| Assignment | Evidence                                                                                                                        | Review                                                                                                           |
| ---------- | ------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------- |
| A0         | [Workspace, build commands and ownership](../blood/README.md)                                                                   | Astra approved `881f32c347` after a clean local build, tests and lint. Hosted CI has yet to run.                 |
| A1         | [Compatibility matrix](../blood/fixtures/legacy/compatibility.md) and [replay instructions](../blood/fixtures/legacy/README.md) | Astra approved `565825d51e` after checking 58 exchanges, all 37 typed operations and the live OpenAPI inventory. |

### Wave 1 findings

| Assignment | Evidence                                                                                                                               | Review                                                                                                        |
| ---------- | -------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------- |
| B1         | [HTTP transport](../blood/platform/http/README.md) streamed a 128 MiB upload and download at 2,528 KiB peak server RSS on arm64 macOS. | Astra approved `c02185e0a9` after checking cancellation, file integrity and TLS failures.                     |
| B2         | [Browser host](../blood/web/host/README.md) exercised keyboard input, file transfer, navigation and synthetic live events in Chrome.   | Astra approved the core transport proof at `e7f43bb0d0`. Background push is blocked.                          |
| B3         | [SQLite](../blood/platform/db/README.md) preserved committed rows when a second process died mid-write.                                | Astra approved `0bfd18c73c` after checking locks, recovery and read-only access from Bun.                     |
| B4         | [Rust KCC](../blood/platform/kcc/README.md) produced KEPUB, EPUB and CBZ and recovered from a failed job.                              | Astra approved `2cc4c93e3f` for the runner and ZIP checks, then `9018bc3617` for cold-start test diagnostics. |

In a manual check, the HTTP proof returned the
synthetic CBZ byte-for-byte. Passing that file to the Rust CLI produced a KEPUB
whose eight entries matched the [legacy listing](../blood/fixtures/legacy/kepub-entries.txt)
in order. Hosted Linux CI and deployment remain unverified.

- **Browser.** The Wasm controls keep their own state. Native HTML and unmodified htmx
  handle the file and event streams separately. The C3 shell uses native form
  submissions and Blood-rendered pages to keep choices and outcomes together.
  E3 stays blocked because the host cannot register a worker or
  subscribe to push. Chrome's permission override only tested the browser's denial state.
- **Transport.** The B1 fixture handles one connection at a time and sends fixed
  events. C5 replaced the server's reactor loop with a bounded pool of handlers that
  streams uploads and event streams. Sockets still need integration. Outbound HTTPS currently supports bounded GETs via system curl.
- **Converter.** Rust KCC reads a RAR archive with a CBZ extension even with an empty
  `PATH`. No external RAR tool is needed. The runner reports start and completion,
  but captured stderr provides no per-page progress on success. C5 reports
  only those real events.

## What “Blood only” means

- Write all new Inkpipe application code and tests in [Blood](https://github.com/anomalyco/blood).
  Compile the server and watcher to native executables and the browser UI to WebAssembly.
  Share domain types, validation and API definitions between them. The finished app has no
  Bun, Node, TypeScript, Effect, Foldkit, Vite or Tailwind build requirement.
- Include the existing Rust KCC as the **only converter**, built separately from a pinned
  source snapshot. Keep Rust out of Inkpipe orchestration. Retire the Python KCC container,
  Docker socket and engine switch. This trades away PDF conversion, non-Kobo profiles and
  some image options. Treat that trade as a release decision. Never silently change books.
- Allow static assets, declarative build files, existing platform libraries and toolchain
  runtime assets. No handwritten JavaScript, including a replacement for `public/sw.js`.
  [Blood's browser host](https://github.com/anomalyco/blood/blob/v0.0.25/pkg/ui/web/README.md)
  includes JavaScript. Prove the host can supply the needed browser bindings and a generated
  service worker. Embedding handwritten JS strings in Blood doesn't count. If even runtime
  JS is excluded, or the host lacks a needed binding, record the affected features and
  stop that work at B2. Server-rendered HTML can cover basic forms, but misses the live
  updates and background push required for parity.
- Start with the locally installed Blood **0.0.25**. Pin compiler, packages and build tools
  in the first reproducible build. [Upstream warns](https://github.com/anomalyco/blood#readme)
  that the language is pre-alpha and its TLS and cryptography are unaudited. Use established
  system libraries through narrow Blood bindings for outbound HTTPS and Web Push. Do not
  ship a custom crypto implementation or turn off certificate checks.

This proposal would supersede the stack choices in [ADR 0002](adr/0002-effect-bun-refactor.md),
[0007](adr/0007-effect-sql-migration.md) and [0009](adr/0009-foldkit-frontend.md).
Keep the behavior behind [job logging](adr/0004-unified-logger.md),
[dark theme tokens](adr/0005-tailwind-token-architecture.md),
[FilterGroup matching](adr/0006-filter-group-dsl.md) and [distinct IDs](adr/0008-branded-id-types.md).
Record the proven choices in a new ADR before retiring the old packages.

## How to run the migration with agents

Each of the 27 assignments gets a separate review. **Sol at medium effort** implements
each assignment in an isolated worktree on `blood/<id>`. **Astra at medium effort** reviews the resulting
commit in a fresh context. Use separate Sol instances for ready rows and queue their reviews
with Astra. With one of each, have Sol take another independent row while Astra reviews.

1. Dispatch A0 and A1 first. After A0, B1–B4 can proceed in parallel. Start a row only
   when all its dependencies have an Astra approval on the merged base. A blocked browser
   experiment still leaves the database, converter and protocol work available.
2. Paths in the tables are relative to `blood/` unless stated otherwise. The row owner
   owns its tests and fixtures too. A0 defines registration points for features. One Sol
   acting as integrator serializes changes to root manifests, routing, process composition,
   shared contracts and CI. Request an interface change there before building dependent work.
   Never have two branches rewrite a shared file concurrently.
3. For each feature deliver the contract, handler, service, UI and tests together, plus
   watcher behavior where applicable. Infrastructure rows expose testable interfaces.
   Cover loading, empty, error and stale data in every page. Use isolated fake providers
   until the real dependency is merged. No placeholder can satisfy a milestone.
4. Sol hands off the base and head SHAs, owned paths, acceptance cases, commands with
   results, relevant artifacts and remaining risks. Astra independently reruns the key
   cases and one failure case, checks adjacent consumers and reports **approve**, **revise**
   or **blocked**. Findings need file and line, reproduction, impact and expected behavior.
   Sol fixes and Astra rechecks the new head. The integrator reruns checks after merging.
5. Keep a row's status, evidence and approved SHA on its PR. Split a large row by its
   acceptance cases if needed. Keep its outgoing dependencies blocked until all parts pass.
   A scope change such as dropping push needs an explicit decision before approval.

### Wave 0 · Establish the reference

| ID  | Depends on | Sol deliverable                                                                                                                                                                                                             | Astra acceptance test                                                                                                                                                                                   |
| --- | ---------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| A0  | —          | Workspace, pinned manifest, native and browser targets, test harness, CI and module ownership map. Reserve `domain/`, `platform/`, `features/`, `app/`, `web/`, `watcher/` and `tests/`.                                    | Clean checkout typechecks, tests, lints and builds minimal targets. Nothing in `packages/` depends on Blood.                                                                                            |
| A1  | —          | `fixtures/legacy/` and a compatibility matrix keyed by operation and page. Record sanitized inputs, responses, errors, streams and state transitions from the baseline. Use a disposable data directory and stub upstreams. | Account for **37 endpoints across 13 groups**, the jobs socket, native browser flows and persisted data. Replay a success and validation failure. No personal books, database or credentials committed. |

Use [the HTTP groups](../packages/shared/src/httpApi/groups/), [handlers](../packages/server/src/api/handlers/),
[raw routes](../packages/server/src/api/raw.ts), [page routes](../packages/web/app/route.ts)
and adjacent tests as the inventory. Include headers, status codes, JSON field casing,
nullable versus omitted fields, binary bodies, CORS, `/openapi.json` and `/docs`.
Label every difference **preserved**, **intentional change** with rationale, or **unresolved**.
Capture actual behavior where the README and code disagree.

### Wave 1 · Prove the risky boundaries

| ID  | Depends on | Sol deliverable                                                                                                                                                                                                                              | Astra acceptance test                                                                                                                                                                                                                                              |
| --- | ---------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| B1  | A0         | `platform/http/` with typed JSON routes and client, streaming multipart input, SSE, WebSocket upgrade, file responses and an HTTPS client. Try Blood's HTTP derivation on JSON and explicit stream handlers for raw routes.                  | Loopback tests stream a file larger than the buffer, cancel a transfer and reconnect a socket. Record peak memory. Verify timeout and untrusted certificate failure.                                                                                               |
| B2  | A0         | `web/host/` browser proof using Blood/Wasm. Document exactly which host files ship and their origin. Test file selection, upload, download, SSE, WebSocket, navigation, notifications and service worker registration with a fixture server. | In a real browser, verify keyboard focus, deep links, live progress, a downloaded file, permission denial and a background notification opening `/watches`. Report separate verdicts for the core UI and background push. Block the affected paths if unsupported. |
| B3  | A0         | `platform/db/` binding to system SQLite with prepared statements, transactions, locks and WAL. Use two native processes on one temporary file.                                                                                               | Run concurrent reads and writes, interrupt a writer, reopen with legacy SQLite and check integrity. An in-memory test alone cannot establish file compatibility.                                                                                                   |
| B4  | A0         | `platform/kcc/` and `vendor/kcc/` with the pinned CLI, process runner, typed options and results described below.                                                                                                                            | From a clean checkout build KCC, convert synthetic archives and verify output contents. Force process, parse and timeout failures. Verify a queued conversion still runs.                                                                                          |

**Decision after B1–B4.** Record working targets, dependencies, measured limits and gaps.
Do not start a full UI port on the strength of a Wasm build alone. Do not point an
experimental SQLite engine at the user's database.

### Wave 2 · Deliver the first usable conversion

| ID  | Depends on         | Sol deliverable                                                                                                                       | Astra acceptance test                                                                                                                                                                                     |
| --- | ------------------ | ------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| C1  | A1, B1             | `domain/` and `app/server/` shared ID types, config and error codecs, API registration, log context, static assets and port handling. | Replay legacy success and failure fixtures. Distinguish Job, Watch and Alert IDs. Ensure bad API paths never return the SPA.                                                                              |
| C2  | A1, B3             | `platform/store/` migration runner and repositories for settings, jobs, watches and alerts.                                           | Run the upgrade matrix below twice and verify counters, constraints and rollback.                                                                                                                         |
| C3  | A1, B1, B2 core UI | `web/shell/` typed request lifecycle, layout, navigation, forms, dialogs, toasts, sidebar slots and 404.                              | Back/forward, direct navigation, mobile and keyboard operation work. Late responses cannot overwrite current data. Errors stay visible in dialogs.                                                        |
| C4  | B4, C1, C2, C3     | `features/settings/` all config sections, import/export, Rust compatibility report and reusable converter controls.                   | Load old JSON with missing engine fields and an unsupported profile. Invalid imports leave settings intact. Save, restart and export without losing unrelated fields.                                     |
| C5  | C4                 | `features/convert/` multipart start, ephemeral conversion registry, progress stream, one-time download and `/convert` page.           | Upload CBZ, reconnect mid-stream, replay progress, observe exactly one terminal event, download and inspect the book. Reject non-CBZ uploads. Test missing IDs, failures, duplicate downloads and expiry. |

**Milestone 1.** Astra runs C5 with the actual B4 binary, no provider credentials and an
empty temporary data directory. Verify no stranded process or file after download, failure
or the ten-minute expiry. The milestone ends with a working book, independent of Prowlarr.

### Wave 3 · Restore the library and download workflows

Start D1–D4 in parallel after C5. Reuse typed domain models and fake upstream services.

| ID  | Depends on | Sol deliverable                                                                                                                          | Astra acceptance test                                                                                                                                 |
| --- | ---------- | ---------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| D1  | C5         | `features/jobs/` persisted jobs, progress, clear completed, force-clear active, startup recovery and `/api/jobs/ws` with the jobs panel. | Verify initial `init`, incremental `update`, fresh list after clear and reconnect. Restart marks interrupted jobs FAILED and preserves terminal jobs. |
| D2  | C5         | `features/discovery/` Prowlarr search, Latest, sorting, selection, title cleanup, trigram scoring and FilterGroup matching.              | Replay shared title and page tests including mixed case, Unicode, empty groups and out-of-order results.                                              |
| D3  | C5         | `features/delivery/` Copyparty folder list/create/delete, folder picker, streaming upload and job-scoped temporary storage.              | Exercise unconfigured destination, conflicts, failed upload, cancellation and cleanup. Never delete an existing folder or another job's files.        |
| D4  | C5         | `features/komga/` library choice, series, books, filters, thumbnails and settings redirect.                                              | Verify external string IDs, JPEG data URLs in JSON, empty libraries, paging and missing configuration.                                                |
| D5  | D1, D2, D3 | `features/download/` AllDebrid save-only, batch dialog, download endpoint and full pipeline.                                             | Run the pipeline cases below including two items sharing a new folder. Saving only must never create a local download.                                |
| D6  | D1, D3     | `features/annas/` Anna's Archive search and direct download, mirror failover and optional delivery.                                      | Check extension fallback, sanitized filenames, progress, error cleanup and absence of KCC or AllDebrid calls.                                         |
| D7  | D2, D4, D5 | `features/results/` connect discovery results, Komga matches and selected downloads across Search and Latest.                            | Match both series name and metadata title at the existing 0.4 threshold. Check stale results, batch selection and job visibility without a reload.    |

**Milestone 2.** Run Search → AllDebrid → Rust KCC → Copyparty with recorded provider replies
and real files. Exercise immediate and delayed readiness, three-second polling, status code
≥ 5, empty results, partial downloads, multiple archives, existing EPUB bypass, conversion
failure and missing Copyparty. Assert stages, progress, outcome and final cleanup of local
files and the remote magnet. Upload generated outputs once. Keep the existing fallback
order for unconverted files. A failed sibling job must not remove a successful upload.

### Wave 4 · Restore watches and notifications

The owner approved Telegram-only E5 for now. E3 remains blocked on the
browser host bindings. Keep the two-channel acceptance case pending until
browser push is available.

| ID  | Depends on  | Sol deliverable                                                                                                              | Astra acceptance test                                                                                                                                                     |
| --- | ----------- | ---------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| E1  | D2, D5      | `features/watches/` CRUD, detail, filter editor, unread badge, acknowledge one/all, manual trigger and shared match service. | Enforce 300-second minimum and AND across groups. Race two triggers and require one insert per `(watch_id, guid)`. Preserve magnet and download URL fallback.             |
| E2  | E1          | `watcher/` separate scheduler executable using the same store and match service.                                             | With a fake clock verify cadence and disabled watches. Race manual and scheduled runs. Only the successful insert emits an alert. Kill the watcher and keep serving HTTP. |
| E3  | E1, B2 push | `features/push/` subscription APIs, browser controls, worker asset and Web Push delivery via established libraries.          | Preserve VAPID identity, reject corrupt key files without replacement, prevent lost concurrent updates, prune 404/410 endpoints and test click-through.                   |
| E4  | E1          | `features/telegram/` test message, notification formatting and server-side callback polling.                                 | Check five buttons plus overflow summary and optional public URL. Reject wrong chats and replayed actions. Verify download outcome, acknowledgement and auto-pause.       |
| E5  | E2, E4      | Wire the same Telegram notification service to manual and scheduled matches.                                                 | A folder selects download, an empty folder selects save-magnet. Exercise both actions from web and Telegram. A channel failure cannot duplicate an alert.                 |

**Milestone 3, Telegram scope.** Start both native processes on a fixture database. Simulate a new release,
observe one alert and one Telegram notification, act on it via Telegram, then restart.
Verify that the watch stays paused and the same GUID produces no second notification.
The E5 merge passed this case with local sinks for messages and callbacks.

### Wave 5 · Release and retire the old stack

| ID  | Depends on              | Sol deliverable                                                                                                                                                                                                 | Astra acceptance test                                                                                                                                                                              |
| --- | ----------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| F1  | D6, D7, E5              | `app/ops/` API docs, development debug explorer, structured job logs, metrics and optional OTLP for both processes.                                                                                             | Check all A1 rows, no credentials in telemetry, exporter disabled when unset, no dev explorer in production.                                                                                       |
| F2  | F1                      | Release packaging, CI, startup and shutdown, backup and restore runbook. Preserve `PORT`, `INKPIPE_DATA_DIR`, `OTEL_EXPORTER_OTLP_ENDPOINT`, `/data` and the existing public port mapping.                      | Build and smoke-test Linux amd64 and arm64 artifacts in CI. Verify native dependencies and converter version. No Bun runtime, Docker CLI, socket mount, old KCC service or external unrar process. |
| F3  | F2                      | Rehearse cutover and rollback on separate snapshots. Publish the evidence and compatibility report for the release decision.                                                                                    | Run all three milestones, compare data and outputs, restore old app and verify no duplicate external actions. No unresolved parity rows.                                                           |
| F4  | F3 and accepted cutover | Separate retirement PR after the rollback window. Update README, CONTEXT, AGENTS, ADRs, workflows and developer commands. Remove obsolete packages and binary copies only after artifact retention is verified. | Fresh checkout builds and tests without Bun. Previous release and snapshot remain recoverable.                                                                                                     |

Keep prerelease artifacts isolated from `latest`. The current publication workflow can push
on successful main builds. Use CI for deployment image validation. Never start Docker
infrastructure for local agent work.

## Suggested dispatch order

With three active slots, reserve two for Sol and one for Astra. Take the next unblocked
assignment in each lane. Lanes can exchange tasks if a review takes longer than expected.

| Milestone  | Sol 1 · medium                   | Sol 2 · medium                       | Astra · medium                                                                     |
| ---------- | -------------------------------- | ------------------------------------ | ---------------------------------------------------------------------------------- |
| First book | A0 → B1 → B3 → C1 → C2 → C4 → C5 | A1 → B2 → B4 → C3                    | Review each branch as it lands, then C4 and C5 in sequence on the integrated base. |
| Delivery   | D1 → D3 → D5                     | D2 → D4 → D6 → D7                    | Reproduce conversion before opening D1–D4. Review D5 before D7.                    |
| Alerts     | E1 → E2 → E5                     | E3 → E4                              | Reproduce the race between the two processes and verify both channels.             |
| Release    | F1 → F2 → F3 → F4                | Assist with independent fixture runs | Review each release step, including the rollback rehearsal.                        |

## Rust converter contract for B4, C4, C5 and D5

The source is the sibling **`../kcc`**, revision
`785c992d2ac32bd581e1d2e6c72bf36b0149c95c`. The [binary update](https://github.com/DCKT/Inkpipe/commit/107ed0c1ec) records
that revision for both Linux targets in `bin/`. Use the existing [adapter](../packages/server/src/layers/integrations/Kcc.ts) and [tests](../packages/server/src/layers/integrations/Kcc.test.ts)
as mapping examples and the Rust CLI and `kcc-core/src/profile.rs` as the authority.

1. Import a clean Git archive of the pinned Cargo workspace under `blood/vendor/kcc/`,
   including `Cargo.lock`, both crates and their tests. Record the source SHA and update
   procedure. Exclude local books, output files, `target/` and Git metadata. Leave
   `../kcc` untouched. CI must work without the sibling checkout.
2. From that snapshot run `cargo test --workspace --locked` and
   `cargo build --release --locked -p kcc-cli`. Package the resulting `kcc` as
   `bin/kcc-rust` with its required runtime libraries, including Linux `libstdc++6`.
   Record target and checksum. Use an operator-controlled executable path. Imported
   settings and per-job overrides cannot choose a program to execute.
3. Share one serial queue between manual and pipeline jobs. Spawn directly with separate
   arguments, an absolute input path and an isolated output directory. Drain both pipes
   concurrently, bound log retention, and terminate and reap on timeout or shutdown.
   Start from `--json --jobs 1 --profile ID --cropping N --title STEM --output DIR INPUT`.
   Add `--no-erase-rainbow` when disabled. Crop 0 disables cropping, 1 and 2 enable it.
4. Validate actual Kobo IDs and aliases. The legacy default **`KoBO` fails** in Rust.
   Default fresh installs to the CLI's `kobo-libra-colour`. Preserve old values for
   round-trip export. Show unsupported profiles, formats and ignored options before
   switching. Require a supported selection to convert. Reject PDF conversion explicitly.
   Feed ZIP/CBZ and RAR/CBR straight to Rust, which detects content even for a mislabeled CBZ.
5. Auto and EPUB produce KEPUB unless `noKepub` requests plain EPUB. Explicit CBZ wins.
   The current [manual handler](../packages/server/src/api/handlers/convert.ts) looks only
   for EPUB. Intentionally extend its download schema, MIME type, filename and UI for CBZ.
   In both flows consume the reported output, never the first matching file in a directory.
6. Parse one JSON result per input on stdout. Treat stderr as progress and diagnostics.
   Require successful exit, `ok` and a complete output inside the job directory. Surface
   skipped pages as warnings. Fail on missing or malformed results, `ok=false`, missing
   output or a leftover partial file. Test spaces, Unicode names, corrupt archives,
   RAR labeled CBZ, timeout and missing binary. Compare page order, counts, metadata
   and archive structure, allowing timestamps and compression to differ.

## Data migration and rollback for C2 and F3

- Follow [the current migration ledger](../packages/db/src/index.ts) and migrations
  0001–0007. Keep SQLite WAL, `effect_sql_migrations`, integer IDs, timestamps, JSON
  filters, unique constraints and snake_case storage. Use a single migration owner
  before either process serves work. Keep the first release schema compatible.
- Test empty, partially migrated (including 0006), current, malformed and newer databases.
  Verify idempotence, failed transaction rollback, matching row counts, next IDs and
  legacy reads after Blood writes. **Never replay 0001 over an unrecognized database.**
  It contains destructive drops. Stop on unknown history and preserve the original.
- Rehearse with synthetic data. For an approved deployment, pause intake, drain jobs
  and stop both old processes, including Telegram polling. Create a consistent SQLite
  backup and copy `vapid.json` and `push_subscriptions.json` with restricted permissions.
  Record missing files on fresh installs. Retain the old release and untouched data.
- Start Blood on a separate restored copy with outbound actions disabled. Check integrity,
  settings, job history, watch counts, alerts, push identity and a local conversion.
  Switch traffic and enable exactly one watcher and one callback listener only after checks pass.
- On integrity errors, missing data, duplicate actions or failed conversion, stop both new
  processes and preserve their data. Before new writes, revert to the untouched snapshot.
  After writes, verify legacy compatibility on a copy or reconcile new rows and provider
  actions before restoring. Never blindly replay downloads or discard new alerts.
  Restart the old pair and verify the same checks before reopening intake.

## Checks and reusable dispatch prompts

During coexistence run `blood check`, `blood test`, `blood lint` and the applicable native,
Wasm, browser and Rust tests from their workspace roots. Finish every change with
`bun run test` and `bun run typecheck` from the Inkpipe root per AGENTS.md. Keep the
legacy gates through the transition. Make their replacement explicit in the retirement PR.
Use a fresh `INKPIPE_DATA_DIR` per test run and no live providers.

**Sol · medium effort**

> Implement row [ID] from docs/blood-migration.md at [base SHA]. Read AGENTS.md, CONTEXT.md,
> the referenced sources and the approved prerequisite handoffs. Work only in the assigned
> paths. Start with a failing acceptance case. Deliver the integrated behavior and tests,
> update the compatibility evidence, then report commands, results, risks and head SHA.
> Escalate interface gaps to the integrator. Do not merge your own change.

**Astra · medium effort**

> Review [ID] from [base SHA] to [head SHA] against docs/blood-migration.md and its
> baseline tests. Independently reproduce the acceptance cases and add a failure scenario
> to your review. Check data safety, cleanup, API/UI alignment and the Blood-only boundary.
> Report findings in severity order with file, line, reproduction and impact. End with
> approve, revise or blocked, the reviewed SHA and any unverified behavior. Leave fixes to Sol.
