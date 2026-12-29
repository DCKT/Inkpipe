# Book conversion

The server takes one CBZ, converts it with the pinned
[Rust KCC](../../platform/kcc/README.md) and hands the result out once. Jobs live
in memory. A restart forgets them.

## Routes

| Route                           | Result                                                                                                               |
| ------------------------------- | -------------------------------------------------------------------------------------------------------------------- |
| `POST /api/convert/start`       | Multipart `file` and optional `options` JSON. `200 {"id": "<uuid>"}`.                                                |
| `GET /api/convert/progress?id=` | SSE `progress` events, then one `done` or `error`, each `{"message": …}`. `: ping` every five seconds while pending. |
| `GET /api/convert/download?id=` | The converted book, once, as KEPUB, EPUB or CBZ.                                                                     |
| `GET /convert`                  | The upload form, preselected from saved settings.                                                                    |
| `POST /convert`                 | The browser form. `303` to `/convert?id=<uuid>`.                                                                     |
| `GET /convert?id=`              | Status page for one conversion. `404` once it is gone.                                                               |
| `GET /convert/events?id=`       | HTML fragments for that page: `status` events, then `close`.                                                         |

Options overlay the saved converter settings for one job and are never stored.
Settings and requests cannot name an executable. An unsupported saved profile or
format is refused until a supported one is chosen.

| Refusal                                                                 | Status                           |
| ----------------------------------------------------------------------- | -------------------------------- |
| Extension, filename, options or multipart body                          | 400, `ConvertError`              |
| Cross-origin request or non-loopback `Host`                             | 403                              |
| Missing job (progress)                                                  | 404, `{"error":"Job not found"}` |
| Missing, downloaded or expired book (download)                          | 404, `NotFoundError`             |
| Running or failed job (download)                                        | 400, `ConvertError`              |
| `HEAD` or another method on download. The book is kept.                 | 405                              |
| Upload over the limit                                                   | 413                              |
| Not multipart                                                           | 415                              |
| Upload slots or queue full, converter not configured                    | 503                              |
| 16 jobs held and none failed: download a book or wait for one to expire | 503                              |
| No space left while storing the upload                                  | 507                              |
| Any other storage failure while storing the upload                      | 500                              |

The browser form shows 400 refusals as 422 pages. A stream that is already open
ends with the job's real result even if another client takes the book first.

## Limits

`Limits` in [contract.blood](contract.blood) holds them. Tests inject smaller ones.

| Limit                   | Value                                                           |
| ----------------------- | --------------------------------------------------------------- |
| Upload                  | 1 GiB, within one hour, 30 s between reads                      |
| Download                | 10 minutes in all, 30 s between writes. A cut-off book is gone. |
| Conversions             | 1 running, 4 waiting, 16 remembered                             |
| Conversion time         | 30 minutes                                                      |
| Finished or failed jobs | kept 10 minutes. A full table drops the oldest failed one.      |
| Connections             | 48 handlers, 16 more waiting, then 503                          |
| Of those handlers       | 3 uploads, 12 event streams, 6 downloads                        |
| Request head            | 32 KiB within 2 s                                               |
| Other request bodies    | 64 KiB within 5 s, 2 s between reads                            |

Every response closes its connection. Uploads and downloads stream in 32 KiB
pieces. Other routes run one at a time under a lock, as they did on the previous
single-threaded listener.

A connection that sends nothing, part of a head or part of a body holds a handler
until the limits above end it. Up to 47 of them do not delay other requests.
Between 48 and 63, a new request waits up to about 2 s, or 5 s behind bodies that
trickle. From 64, it gets 503. A local program that keeps reconnecting can keep
every handler busy.

## Files and cleanup

Everything sits under `<data>/convert/`, mode 0700, with input files at 0600.
A job's directories are removed after a failed upload or conversion, after a
download whether or not the client read it all, at expiry, and on SIGINT or
SIGTERM, which also kill and reap the converter.

A hard kill leaves files behind. The next start removes directories named like
its own jobs, a UUID under `input/` and `kcc-` with a UUID under `output/`, and
nothing else. A lock file keeps a second server on the same data directory from
sweeping the first one's files. That second server serves everything except
uploads. A hard kill can also leave the converter process running until it
finishes.

## Progress

Captured KCC writes no progress to stderr, so the only events are `Queued`,
`Conversion started` and, on success, the page summary. There are no page counts
or percentages during conversion.

The status page updates live when `INKPIPE_ASSET_DIR` holds `htmx.min.js`
(htmx 2.0.11) and `sse.js` (htmx-ext-sse 2.2.4) with the checksums listed in the
[browser host](../../web/host/README.md). Without both, it reloads every two
seconds. It ships no handwritten script.
