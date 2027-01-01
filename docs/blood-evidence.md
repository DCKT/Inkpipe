# Blood migration evidence

The integration log of [the migration plan](blood-migration.md): what each row delivered, what was
run and who reviewed it. It was moved here unchanged. Each statement is as of when it was written.
Read [the current state](blood-status.md) first, and come here for the evidence behind a row. Add new
rows and review results here.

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
Their fixes were approved at `967af2be33` and have run on hosted CI. A later follow-up
was returned for revision, then fixed and passed on hosted CI at `7236609ac2`, so F2 is
complete there (see [Wave 5](#wave-5-progress)).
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

| Assignment | Evidence                                                                                                                                                                                                                                                                                                                                                                                                    | Review                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| ---------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| F2         | [Native prerelease packaging and rehearsal runbook](../blood/release/README.md) with Ubuntu amd64 and arm64 artifact jobs, extracted artifact smoke and a systemd lifecycle check. Ingress stays on loopback; LAN or public exposure awaits an owner decision. Hosted CI at `899f9d23d9` (run 52989937990) passed both Linux builds, packaged smokes and the systemd lifecycle with its 3001 to 3000 proxy. | A fresh Claude Opus at medium effort, chosen by the owner in place of Astra, approved `c25db9401de555d5731290462be1412045b24db0` with six non-blocking findings. The approval covers the code and local macOS evidence only. A second fresh Claude Opus at medium effort approved the fixes at `ee9a44f723a48ad09aa319b2aba34a4a054c2526` with five non-blocking findings, on the same terms. A fresh Claude Opus at medium effort reviewed the hosted test fixes at `c0bcbd1862` and returned revise. A fresh Claude Opus at medium effort then approved `967af2be33`. The audit follow-up has [its own record](#f2-follow-up-and-its-review). |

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

Hosted CI then ran on `7719f5aa77`, which records that approval:

- Blood workspace passed 308/308, with every later step, in pull request run
  53003328651, and failed 307/308 in push run 53003324117 on the same commit (one
  Komga test).
- Blood Linux artifacts passed on both architectures in run 53003328681. The amd64
  smoke job took 9 min 27 s of its 10-minute limit, spent on apt.
- Tests passed in run 53003328607.

#### F2 follow-up and its review

A follow-up after an audit ran from `7719f5aa77` to `3d7c48962c`: Telegram poller
retries, one number for connection admission and its queue, the Komga test
(`027bc848d6`) and the artifact smoke job, a gate script, a converter cache for CI
tests, the htmx files in the bundle and the current-state page.

A fresh Claude Opus at medium effort reviewed it and returned revise at
`3d7c48962c`. Findings and what was done (the re-review follows the list):

1. Leaving a library page broke most covers on the next one (product, blocking).
   The cover lane had 3 running and 3 waiting places, departed requests kept
   theirs for some 40 ms, and `<img>` does not retry a 503. The retry loop added
   in `027bc848d6` hid it. Fixed: 3 running and 15 waiting places; waiting
   requests run in the order they came; a freed place is not given to a waiting
   client that has left; `Limits.unlocked` and the handler count went from 14 and
   48 to 31 and 65. `unlocked` now holds the sum of every lane: the watch and
   Telegram lanes had made it 19 against 14, so lanes could starve each other.
   More places alone still refused one cover at 4 s a cover, when an unlucky
   waiter was passed over until its 10 s ended; the old build did that once with
   nothing left behind. New tests failed without their fixes. In headless Chrome
   against a synthetic Komga (0.05, 0.3, 1.5 and 4 s a cover: one page change,
   two quick ones, two windows) the old build broke covers in every scenario that
   left a page, and the new one broke none. The remaining retry loop follows a
   crowd larger than one browser's and says so.
2. `gates.sh quick` could print PASS for a tree that was not that commit. Fixed: a
   change of HEAD or tree during a run fails it, and a dirty start is named in the
   last line.
3. SIGHUP freed the suite lock while the test process still ran. Fixed: HUP, INT
   and TERM stop the process groups of each step and of everything it started
   before the lock is released. The Blood runner puts test processes in groups of
   their own, so the step's group alone was not enough. Exercised with stub tools,
   and by sending HUP and TERM during real quick runs on macOS: no process
   survived. Not tried on Linux.
4. The converter cache key in `blood.yml` omitted the build recipe. Fixed with a
   hash of `blood/Makefile`. Not run on hosted CI.
5. The current-state page lacked the hosted results and owner decisions, and this
   log still called the hosted run pending. Fixed here.

A fresh Claude Opus at medium effort re-reviewed the fixes at
`ad108446ded5a26044c818ddce6ad2ee43aa16b2` and returned revise. It found no fault in
the product code. In headless Chrome at 0.05, 0.3 and 1 s a cover, no cover broke
after one page change, three quick ones, or a change in two tabs. With Komga stuck
and 60 covers waiting, the other pages answered in 2 to 44 ms. All eight mutations
failed a test. The owner had asked to skip the full gate for this review, so it ran
targeted tests only. Its blocking finding: `gates.sh full` called a function that
`dee2153017` had removed, so full mode always failed after the suites, from
`dee2153017` through `ad108446de`. It could not pass by mistake.

The owner's Codex session fixed that in
`b1bef7c9d4449b9bd056739950f2fa2ad677363a`, which changes only
`blood/tools/gates.sh` and also overlaps independent steps. Its full gate passed on
that commit with a clean tree: five uncached Blood suites at 314/314, Bun tests
1,132/1,132, Wasm and native builds, SQLite probes, both smokes and packaging. A
fresh Claude Opus at medium effort approved the commit after stubbed runs: none of
45 with an injected failure passed. The owner then merged it.

Hosted CI then passed on `7236609ac2f2f5c23e61a157ebcd5644a12115d0`, which completes F2:

- Blood workspace, run 53047644410: 314/314 on Linux amd64, and every later step
  (SQLite recovery, ledger, native entry points, native smoke, web Wasm, preview
  fixture). The converter cache missed, was built and tested from source, verified
  and saved. A cache hit has not been seen.
- Blood Linux artifacts, run 53047644412: build, packaged smoke and systemd
  lifecycle on amd64 and arm64. The smoke jobs took 11 s and 14 s, against 9 min
  27 s for amd64 before the apt change.
- Tests, run 53047644447: passed.

Still never run: the runbook on a real Ubuntu host, GNU tar in the backup steps, a
real telemetry collector and `gates.sh` interruption on Linux. The restart policy, a
distinct proxy user and LAN exposure are undecided. F3, F4 and E3 are not started.

Open from these two reviews, none blocking:

- A parallel group prints no result until its members finish, in start order.
- The test that adds up every lane lists the lanes by hand, so a new one can be
  missed.

#### gates.sh interruption

Two gaps from those reviews, fixed after `7236609ac2`; approved at `1fa7b093f3`. `gates.sh`
now stops the groups it finds (STOP), looks again until no new one appears, then
sends TERM and CONT; before the KILL fallback it does the same again, so groups
started while a process ignores TERM are found. `start` holds HUP, INT and TERM
back until the step's PID is recorded, as `locked_step` does for the lock.

Stub tools and a private lock path on arm64 macOS, each process in a group of its
own. "Left" counts interrupted runs with a process still running:

| Case                                                   | Before                  | After     |
| ------------------------------------------------------ | ----------------------- | --------- |
| Churn at up to 100 new processes a second              | 18 of 18                | 0 of 18   |
| Churn at up to 10 a second                             | 8 of 18                 | 0 of 18   |
| Churn at up to 4 a second                              | 2 of 18                 | 0 of 18   |
| Runner and children ignore HUP, INT and TERM, churning | 9 of 9                  | 0 of 9    |
| Signal between fork and recording the PID              | HUP, INT and TERM: left | none left |

Every interrupted run ended in FAIL and released its own lock. The 27 cases over
every step group (HUP, INT, TERM and processes ignoring TERM) combine two passes:
17 passed in the first, 10 had faults in the stub harness and passed when rerun.
Interrupting the lock holder or a waiting run left the other run's processes and
lock alone, and a foreign lock was kept. Not tried on Linux.

A fresh Claude Opus at medium effort approved `1fa7b093f3`. It left one gap open: a
process in a group of its own whose parent has already exited cannot be traced, so a
runner that catches TERM, starts a new process group and exits leaves a process
running after the lock is released. That happened in 6 of 6 runs with a stub, and
never with the real Blood runner in 27 interruptions. A rescan while waiting would
not close it reliably, so it is named here, in the current state and in the script.

#### Bun test cleanup

At the owner's request, the owner's Codex session (GPT-6.3 Astra, high effort) removed
51 Bun test cases that duplicate named Blood tests, in `fe6fbbdec49e`. Its draft
removed 140; it restored 89 after a second look. The baseline had 1,132 cases and
1,081 remain, in 62 files. It reported `bun run test` 1,081/1,081, typecheck, lint
and `format:check` passing. The Blood tests check the Blood implementation, not
the Bun code, which is still the active runtime. A reviewer mutated that Bun code 28
times: the remaining tests caught 19. Nothing then checked, in Bun, `cleanTitle` for a
`v01` marker, the `.cbr` and `.pdf` extensions and repeated spaces; case in title
matching; the values of `formatSize`; and `formatRelativeTime` at 360 to 364 days.
The ninth survivor, no date sort at all in Prowlarr results, predates the cleanup: the removed
test's data was already in order.

On 2027-01-01 the owner decided to keep only really useful tests, so the removed cases stay
removed. Title matching decides which Komga series a download is matched to, so one compact test in
`packages/shared/src/titleMatch.test.ts` covers the `v01` marker, `.cbr`, `.pdf`, repeated spaces
and case. Each of those five mutations passed all 1,081 tests before it and fails it now (1,082
tests). `formatSize` and `formatRelativeTime` stay untested: they only affect display.

Removed cases and the Blood test that covers each group, as it reported them (line
numbers are those of `1fa7b093f3`):

| Bun file                           | Removed cases                                                                                                                                                                                                                                     | Blood test and location                                                                                                                              |
| ---------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Prowlarr.test.ts`                 | `sorts results by publishDate descending`                                                                                                                                                                                                         | releases sort newest first, stably, with undated ones last <br>`blood/features/discovery/discovery_tests.blood:212`                                  |
| `TelegramCallbackListener.test.ts` | `parses a well-formed download callback`<br>`returns undefined for an unrecognized prefix`                                                                                                                                                        | Telegram strictly parses callback IDs and discards malformed or oversized replies <br>`blood/features/telegram/telegram_tests.blood:73`              |
| `WatchNotifier.test.ts`            | `links the summary message to the watch's detail page when a public URL is configured`                                                                                                                                                            | Telegram formats five actionable messages and one escaped overflow with an optional public URL <br>`blood/features/telegram/telegram_tests.blood:29` |
| `WatchStore.test.ts`               | `insertAlert dedups by (watchId, guid) via INSERT OR IGNORE`                                                                                                                                                                                      | watches and alerts round-trip legacy JSON and isolate scoped IDs and GUIDs <br>`blood/platform/store/repository_tests.blood:124`                     |
| `annas-archive-client.test.ts`     | `moves French results to the front`                                                                                                                                                                                                               | archive parses the captured HTML and prefers French without changing other row order <br>`blood/features/annas/annas_tests.blood:19`                 |
| `titleMatch.test.ts`               | `strips [bracketed] group tags`<br>`strips (parentheses) content`<br>`strips volume/chapter markers`<br>`strips resolution markers`<br>`strips file extensions`<br>`normalizes extra whitespace`<br>`replaces dashes and underscores with spaces` | release noise is stripped from a title <br>`blood/domain/titles_tests.blood:10`                                                                      |
| `titleMatch.test.ts`               | `returns 1 for identical strings`<br>`returns near 0 for completely different strings`<br>`returns low score for dissimilar strings`<br>`is case-insensitive`                                                                                     | trigram scores separate similar and unrelated names <br>`blood/domain/titles_tests.blood:33`                                                         |
| `titleMatch.test.ts`               | `returns null when all scores are below threshold`<br>`returns null for empty series list`                                                                                                                                                        | the best series is the first of the highest scores at the threshold or above <br>`blood/domain/title_vectors_tests.blood:1606`                       |
| `folderSelect.test.ts`             | `decodes URI-encoded names`<br>`matches the decoded name, ignoring case and outer spaces, and returns the encoded original`                                                                                                                       | a name matches a listed folder as the legacy picker did <br>`blood/web/shell/folder_picker_tests.blood:13`                                           |
| `folderSelect.test.ts`             | `nothing typed means no folder`<br>`an existing folder is sent in its encoded form and is not new`<br>`outer slashes are dropped from what is sent`<br>`a request names 'new' only when the existing folders are known`                           | a typed name wins, and newness is claimed only for a known list <br>`blood/web/shell/folder_picker_tests.blood:53`                                   |
| `results.test.ts`                  | `formatSize` (9 sizes, 0 B, −5 B, 1 B, 1023 B, 1024 B, 1536 B, 50 MiB, 5 GiB and 5 TiB)                                                                                                                                                           | sizes read as the legacy list shows them <br>`blood/web/shell/discovery_tests.blood:5`                                                               |
| `results.test.ts`                  | `formatRelativeTime` (16 ages, 10s, 59s, 60s, 59m, 1h, 23h, 1d, 6d, 7d, 34d, 35d, 359d, 360d, 364d, 365d and 800d)<br>`a date in the future is 'just now', not negative`                                                                          | ages read as the legacy list shows them <br>`blood/web/shell/discovery_tests.blood:19`                                                               |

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

## Blood 0.0.28 upgrade

Review pending. macOS arm64 only; no hosted run. Downloads: the 0.0.28 toolchain (archive SHA-256
`67037f4b13d6e8eacfd9f320dac2a02f9f6fe393263bed06d02ba281db2d9ee1`, as in the release notes),
Blood's source at `c3b7430d145ebedb7248e0b92a86780d14c8c211` and the five packages in the lockfile.
0.0.25 stays installed and default; the workspace pin selects 0.0.28.

`blood rewrite` changed no file for any of the three releases. Changes made by hand:

- `http.Socket` read, write and close now need `tls.Tls`. The loopback server's sockets are
  cleartext and provide the fail-closed `tls.Disabled` at those calls. Tests provide it too.
- Undeclared dependencies are refused, so `package.blood` files name `tls`, `inkpipe.store` and
  `inkpipe.domain` where they are used, and the workspace grants name their source.
- Two tests counted every descriptor. Blood now keeps a wake handle on each thread that has waited
  on a socket: a probe grew by one per thread blocked at once and stayed there. The komga "sixty
  covers" and fetch "cancelled upload" tests now leave that handle out. On Linux only
  `anon_inode:[eventfd]` is left out, by name, so a leaked poller still counts; a unit test checks
  the names. macOS names neither kind of kqueue, so there these two tests count only descriptors
  with a file type and **cannot see a leaked poller**. The discovery test "answered, refused and
  abandoned searches give their descriptors back" counts everything, with a margin of 100 over 540
  requests; it failed at 551 with the poller's close removed. One deliberately held socket fails
  both narrowed tests.

The wake handles do not change what the connection limits need. There is at most one per thread.
The server under 4 waves of 300 connections peaked at 283 descriptors on both versions, and held 71
threads and the same descriptors with a WebSocket and 40 idle clients attached. No limit in the code
or the units is computed from a descriptor count.

Both server binaries answered 118 requests (Host, Origin, methods, static paths, dotfile and
traversal names, oversized and malformed input) identically apart from port and date, including the
CSP, and logged the same lines apart from timings. Shutdown with clients attached exited 0 in under
0.2 s on both. The app does not use `http`'s static file server or `otel`, both changed upstream.

| Measure (same Mac)       | 0.0.25      | 0.0.28      |
| ------------------------ | ----------- | ----------- |
| Server binary            | 3,290,947 B | 3,008,163 B |
| Watcher binary           | 1,235,316 B | 1,217,988 B |
| `web.wasm`               | 9,123 B     | 8,358 B     |
| Cold build: server       | 8.4 s       | 7.0 s       |
| Cold build: watcher      | 2.7 s       | 2.9 s       |
| Cold build: Wasm         | 6.5 s       | 5.2 s       |
| Uncached suite, two runs | 83 s, 76 s  | 82 s, 74 s  |
| Tests                    | 314         | 316         |

Not rechecked on 0.0.28: the variadic C call problem behind the system curl, and the browser host's
push gap in a real browser.

### The first full gate at `80cfc2da98`

The first full run (`/private/tmp/inkpipe-0028.zEUubu/full`) failed: suites 1 and 2 passed 316/316
and suite 3 had 315/316, so later steps did not run. The test was "one thumbnail that never answers
costs one cover, however fast the others and after a reload" (`komga_tests.blood:1043`, `9 != 1`).
A second run on the same commit (`full-2`) passed, with five suites at 316/316 and every later step.
The log does not say which shelf or which statuses. The implementer then ran ten whole suites
alternating between 0.0.25 and 0.0.28, and none reproduced it
(`/private/tmp/inkpipe-intr.I448S4/loop.out` and `loop-*.log`, which are temporary).

The owner's Codex session diagnosed it. The test's fake Komga answered one connection at a time.
One connection holding an unfinished request head then stalls the covers queued behind it past
their timeout, and after three the health gate refuses the rest: 9 of 12 missing, as in the gate.
This was forced on `7719f5aa77`, `d6be5c24b2` (both 0.0.25) and `80cfc2da98`, so neither the
upgrade nor `303a930c3e` is needed for it. With a fake that answers side by side, the same unfinished
connection costs only the silent cover. What stalled the fake during the gate run is not proven.

The Mac's sleep is the best-supported explanation. Suite 3 ran from 09:57:29 to 10:17:24 on
2027-01-01, against about 80 s normally, and `pmset -g log` shows the Mac asleep from 09:57:25 to
10:12:37 and from 10:13:22 to 10:17:08. Stopping the test's processes for 6 s, as a stand-in for
sleep, left 7 to 11 covers missing before the fix below and 2 to 10 after it (9 in one run after
it): the running covers pass their timeout together and the health gate refuses the rest. A real sleep during the
test was not tried. Keep the Mac awake for a gate (`caffeinate -i`).

The same Codex session wrote the fix, `6957944498`, which changes only the test: an unfinished
request stays open during it, and four responders answer side by side, one for that request and one
for each cover that may run. With one responder the test fails; with four it passes. Four mutations
were each caught: a silent cover asked for twice, its refusal removed, a second missing cover, and
the health gate closing after one timeout. It passed three of three runs alone and three of three
beside moderate load. The full gate and the review of `6957944498` are recorded with its push.

A fresh Claude Opus at medium effort reviewed `073d68e9db`, approved the test change and returned
revise for the docs: they called the fake the cause, and did not mention the sleep. Corrected here.
The full gate passed on that commit (`/private/tmp/inkpipe-final.Zw0JGr/full`): five suites at
316/316 and Bun tests 1,081/1,081. The Mac slept during its suites 3 to 5 as well.

That review then approved `6d0523e87de0f9296fe5556f746210540ec45b09`, which was pushed after a quick
gate (`/private/tmp/inkpipe-final.Zw0JGr/quick-6d05`). Hosted CI passed on it: Blood workspace in run
53128874969 (316/316 on Linux amd64, every later step, the converter restored from the cache and
verified again), Linux artifacts on amd64 and arm64 in run 53128874980, and Tests in run
53128874966.

### Review of the 0.0.28 batch

A fresh Claude Opus at medium effort approved `80cfc2da980d598d906cdc50efdad3eeede7089a`, without
the failure above, with no blocking finding. Its own run passed: the quick gate, one uncached suite
(316/316), native and Wasm builds, packaging and the bundle smoke. A 0.0.25 server and this one
answered 245 requests alike apart from port and date (seen on screen, not saved). It confirmed at most one wake handle per
thread, and reported catching a leaked socket, file, pipe and poller by mutation on macOS, though later runs overwrote those logs. Its findings:

- Some Bun code lost its only test (see [Bun test cleanup](#bun-test-cleanup)).
- On macOS a poller leaked only when a lane is full, or when a client leaves while queued, would be
  missed. One `defer` covers those paths today, and the Linux test should see it.
- `features/convert/server.blood` opens one poller per server lifetime and never closes it. It
  predates this batch and has no practical effect.

### Slow covers and the health gate

Measured on a native build of `80cfc2da98` with a loopback Komga that answers side by side, and a
client holding six connections that does not retry. Time spent waiting for a place or a probe does
not count against the 8 s cover timeout: 18 covers of 7 s each all showed, in 42 s.
The waits have limits of their own: 10 s for a place and 8 s for a probe.

| Case, 36 covers                | First load | Reload after 11 s |
| ------------------------------ | ---------- | ----------------- |
| 0.2 to 2 s, a few of 5 to 7 s  | 36 shown   |                   |
| One cover of 10 s              | 35         | 35                |
| Three covers of 10 s, apart    | 33         | 33                |
| Three covers of 10 s, together | 6          | 33                |
| No answer for the first 9 s    | 0          | 33                |

In the last two rows a reload before 10 s changes nothing, and the three covers stay blank for
5 minutes. The legacy server has no cover timeout or health gate. A candidate change, quiet after
four timeouts instead of three, showed 33 of 36 on the first load in both rows. It makes a silent
Komga take 16 s instead of 8 s to be given up on, and needs the gate's tests and README changed.
The owner approved it on 2027-01-01.

### Quiet after four timeouts

The gate now goes quiet after four consecutive timeouts of different covers instead of three, with
still at most three probes at once. The streak has a third bit in the packed word, below the quiet
deadline and above the two bits of pending probes. Its review is at the end of this section.

Tests changed because the rule did:

- New: "three slow covers at once, or one pause of Komga, cost only the covers that timed out", with
  responders side by side. On the old code all nine healthy covers after three slow ones were refused.
- "four different silent covers" (was three), and "one silent cover is remembered alone" repeats it
  four times, since three repeats could no longer reach the limit if they were counted.
- "probes are three at once, fewer near the limit" replaces "a pending cover answer lets a waiting
  probe start": after one timeout a third probe may now start.
- New: "a long silence spills into neither the pending probes nor the quiet time".
- "four silent thumbnails" (was three): the fourth is still asked, and three more after an answer. It
  has `@timeout(ms: 60_000)`, since seven silent covers of 4 s and the quiet time outlast the default 30 s.
- The staggered burst now expects four requests, the fourth only after the first timeout, refusal
  within three timeouts, and another page answering meanwhile.

Quiet after three, after five, never, and a fourth probe at once each failed a test.

Measured on a native build with the 8 s timeout and a loopback Komga answering side by side:

- The slow-cover table above now shows 33 of 36 on the first load in its last two rows, and is
  otherwise unchanged. The three slow covers stay blank for 5 minutes.
- A silent Komga, 36 covers over six connections: first quiet refusal at 16.1 s (8.1 s before), never
  more than three requests at Komga, later covers refused at once, Settings answering. Two covers
  got "Too many library requests": they had waited 8 s for the fourth probe, whose verdict comes a
  few milliseconds later.
- A page whose covers all answer in time cannot get that answer from the gate: without a timeout it
  never makes a cover wait. Three such pages of 0.05 to 7.5 s covers showed all 36.
- One page change, three quick ones and two tabs, at 0.05, 0.3, 1.5 and 4 s a cover, refused no
  cover, as after `303a930c3e`.

The limit of 15 s on the unfinished request in the thumbnail test stays: every fake shares it, and
its expiry only frees a responder.

Four slow covers with no answer between them, or a pause longer than about 16 s, still refuse the
rest until the page is loaded again after 10 s. A single cover that timed out is still not asked for
again for 5 minutes. The 16 s hold when several covers are asked for at once; one connection asking
in turn would take about 32 s (reasoned, not measured).

Gates and review on 2027-01-01:

- The full gate on `cce098b933` stopped at `blood lint`: the burst test had a fixed sleep in its
  body. `ca1d07e433` moved it into a helper, and the full gate passed there
  (`/private/tmp/inkpipe-gate5.HNzJQb/full`): five suites at 318/318, Bun tests 1,082/1,082.
- A fresh Claude Opus at medium effort returned revise at `ca1d07e433`. It found no defect in the
  product change, the Bun test or `gates.sh`, and confirmed on a native server the table's last two
  rows and the silent Komga (not its other rows), at most
  three requests at Komga and no harm to other features. With three browsers on a silent Komga, 14
  of 108 covers were answered "Too many library requests", against none before.
- Blocking: the burst test depended on timing. On a throttled CPU (`taskpolicy -b`) it failed 6 of 6
  on correct code, because the watch for a fourth request could outlast the first 3 s timeout. That
  timeout is now 6 s: 6 of 6 in the reviewer's copy and 3 of 3 here, throttled.
- The burst test alone does not catch a fourth probe at once, because the lane also allows three.
  Two unit tests do.

- Approved at `f8976ebc71`, the commit that records the review. Its full gate passed
  (`/private/tmp/inkpipe-gate6.Tr5gKS/full`): five suites at 318/318 and Bun tests 1,082/1,082.
- Hosted CI passed on `f8976ebc712016822580140c39c3e8af1570f66c`, with no skipped or failed step:
  Blood workspace (run 53136869245, about 6 minutes, 318/318 on Linux amd64; the converter cache
  missed as expected after the Makefile change, and a new verified converter was saved), Tests
  (run 53136869288) and Blood Linux artifacts (run 53136869320, build and smoke on amd64 and arm64).
  PR 6 is still a draft and unmerged.

### The gates keep the Mac awake

On macOS `gates.sh` starts `caffeinate -i -w` on its own process and nothing else changes: it is not
a step, and the clean-up never signals the script's own group. It does not stop a closed lid from
sleeping the Mac. The same review covered it and found no defect.

A copy of the script with stub `blood` and `bun` and a private lock was run: passing, failing, HUP,
INT and TERM to the script, INT and TERM to its group, and KILL. One `caffeinate` was there during
each run and none after it, and apart from KILL, which cannot be trapped, no step or lock was left.
With a stub `uname` saying Linux it was not called; without it on `PATH` the run passed; a pipe
reading the output closed when the script ended.

### Blood 0.0.30 as the Mac's default

On 2027-01-01 another of the owner's agents installed Blood 0.0.30 and made it the default. Its
launcher does not follow our workspace pin, so the first gate on `cce098b933` refused to start. The
reviewer ran `blood pkg fetch`, `check`, `lint`, `test` and `build` with it: each refused this
workspace, so nothing was built on the wrong version. `gates.sh` and the Makefile now select 0.0.28
by name. Still open: `release/package.sh` and `tools/smoke-native.sh` use whatever is in `dist/`, and
`BUILD.txt` does not record the Blood version. The gate and CI build before they package.

## Wasm reader prototype

[How to try it and what it does](blood-wasm-ui.md).

- A fresh Claude Opus returned **revise** on `43fd8d985f`: no exploitable, data-losing or switch-off
  defect. Its logs and probes were in `/private/tmp/inkpipe-wasm-review.Vj1qh4`.
- What it confirmed by running it: the Chrome check at 56/56; the packaged smoke with the reader off and
  on; hostile titles, indexers, categories, job names and folder names shown as text and nothing
  executed, both server-rendered and after a search in the page; `innerHTML` received the title only
  inside two attributes, escaped; an open page reloading once to a new build after an upgrade; 503 for a
  fifth concurrent reader search, and a free slot after aborts; and a trap with a clear pending sending
  one `DELETE`.
- Its findings: today's pages and the reader were timed to different events; remote titles did reach
  `template.innerHTML`, against what the page said; a comment claimed a test that did not exist; a
  restart with the switch off left open pages dead; two mutations survived ("Force clear active" wired to
  the completed endpoint, and the `/reader/search` lane removed); the island carried the whole job
  history; the keyboard's place was lost after a clear; one check was redundant; and the documents
  missed the heap's lack of a plateau (1.11 to 13.6 MB over 4,500 changes), `reader.wasm` in the release
  runbook and `run-reader` in the Blood README.
- All were confirmed and fixed in `75185a4bb8` and the commits after it. The redundant check was
  `from_another_site`: it needs `Sec-Fetch-Site` to be `cross-site` or `same-site`, and `local_request`
  refuses every value but `same-origin` and `none`.
- Not checked by the review: CI and the Linux artifacts (never run on these commits), a real device or
  network, screen readers, and browsers other than Chrome. With reduced motion the reader ran the same
  animations as today's pages.
- The full gate passed on `a8460afb5d`: five uncached suites at 341/341 and Bun 1,082/1,082
  (`/private/tmp/inkpipe-wasm-ui.MubDcc`).
- The same reviewer **approved** `a8460afb5d` on 2027-01-01. It repeated the slow-phone timings, saw no
  remote text in a template with 44 hostile titles, got the same answers as `f8976ebc71` to 238 requests
  with the switch off and the same refusals to 18 header variants with it on, and matched today's counts
  and order with 81 jobs. It traced the disagreement on unthrottled timings to Chrome's frame limit.
  Eight of its ten mutations were killed; the progress-bar key and the "same page" focus condition
  survived. Its remaining findings are in the prototype's known problems.
- Hosted CI passed on `a8460afb5d`: Blood workspace (run 53160132046, 341/341 on Linux amd64), Tests (run 53160131973) and Linux artifacts (run 53160132000: the reader build, then build and smoke on amd64 and arm64).
