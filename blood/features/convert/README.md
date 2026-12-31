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
| Connections             | 65 handlers, 16 more waiting, then 503                          |
| Of those handlers       | 3 uploads, 12 event streams, 6 downloads                        |
| `Unlocked` requests     | 31 running or waiting, each feature within its own lane         |
| `Live` connections      | 12 open                                                         |
| Request head            | 32 KiB within 2 s                                               |
| Other request bodies    | 64 KiB within 5 s, 2 s between reads                            |

Every response closes its connection. Uploads and downloads stream in 32 KiB
pieces. Other routes run one at a time under a lock, as they did on the previous
single-threaded listener, unless a feature claims them below.

A connection that sends nothing, part of a head or part of a body holds a handler
until the limits above end it. Up to 64 of them do not delay other requests.
Between 65 and 80, a new request waits up to about 2 s, or 5 s behind bodies that
trickle. From 81, it gets 503. A local program that keeps reconnecting can keep
every handler busy.

## Routes outside the application lock

Once shutdown starts, a request still waiting for the application lock is not
run; it gets a 503 if its connection is still open.

A route that waits on the network must not hold the lock, or every page waits
with it. Implement `Unlocked` ([unlocked.blood](unlocked.blood)) as a layer that
claims its own routes and passes the rest to the layer beneath, then add it to
the stack in [the server](../../app/server/main.blood), one line.

```
pub layer Concurrent: inkpipe.convert.Unlocked needs { inkpipe.convert.Unlocked } {
    fn lane(method: http.Method, path: str) -> Option<inkpipe.convert.Lane> {
        if !mine(path) { return inkpipe.convert.Unlocked.lane(method, path) }
        .Some(inkpipe.convert.Lane { name: "covers", running: 4, waiting: 4, wait_ms: 3000 })
    }
    fn busy(req: http.Request) -> http.Response {
        // Pass other routes down; answer your own with a 503 as JSON or as a page.
    }
}
```

A lane runs `running` requests at once and holds at most `running + waiting`,
running or waiting. A request that cannot run at once waits up to `wait_ms` (at
most 10 s) for a place, then gets the lane's `busy` answer; a
client that leaves or a server that stops ends the wait, and a place that comes
free is not given to a client found to have left. Waiting requests run in the
order they came. A waiting request holds a
handler thread, so all lanes together hold at most `Limits.unlocked` (31). That
is the sum of `running + waiting` over every lane, so that no lane can starve
another: with 3 uploads, 12 event streams, 6 downloads and 12 `Live`
connections, one of the 65 handlers is then always left for ordinary pages.

| Lane            | Running | Waiting |
| --------------- | ------- | ------- |
| `discovery`     | 4       | 0       |
| `delivery`      | 2       | 0       |
| `watches`       | 2       | 0       |
| `watch-actions` | 2       | 0       |
| `telegram`      | 1       | 0       |
| `komga`         | 1       | 1       |
| `komga-covers`  | 3       | 15      |

The budget is full: 3 uploads, 12 event streams, 6 downloads, 12 `Live`
connections and 31 lane places can hold 64 of the 65 handlers. A new or larger
lane needs `Limits.unlocked` raised with it; the handler count follows, and a
[server test](../../app/server/site_tests.blood) adds the lanes up. Work that
takes long must run as a job: the request starts it and returns.

A claimed request goes through `http.dispatch` as any other does, so route
precedence, `Browser`, request logging and 404, 405 and `HEAD` answers are
unchanged, and the handler still enforces `Host` and `Origin` itself. Only the
lock differs:

- It runs on several threads at once. State it shares needs its own lock, and no
  lock may be held across network I/O.
- A claimed request is cancelled when its client leaves, checked every 50 ms.
  Closing only the sending side looks the same on the socket, so it counts as
  leaving: the client is still sent what the cancelled work answers, usually a
  failure. Nothing is read, so bytes sent after the request are not a departure.
  Cancellation is the task scope's. `inkpipe.fetch.http_send`, socket waits and
  `std.tasks.sleep` stop on it; other waits must check
  `std.tasks.scope_cancelled()`. Work that must outlive the client belongs in a
  job, not in the request.
- Watching takes one descriptor per claimed request, closed with it. If none can
  be had, the request is not run and gets the busy answer.
- A request its lane cannot take gets `busy`, after its body has been read.
- `Settings.load()` is safe to call directly. Each call opens its own SQLite
  connection and waits up to a second for a writer.
- Shutdown cancels socket waits, which fail with an `IoError`, and
  `std.tasks.sleep`. It cannot interrupt `std.sys.Clock.sleep`, computation or a
  C call. Give every outbound call a deadline anyway.

Features stack: each adds its own layer, which answers for its paths and passes
the rest down to `NoUnlocked`.

## Long-lived connections and page panels

`Live` ([live.blood](live.blood)) lets a feature own claimed connections, at most
`Limits.live` (12) together, outside the lock. It also gets the last word on
every page, which [jobs](../jobs/README.md) uses to fill in its panel. There is
one provider per server.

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
seconds. It ships no handwritten script. The release bundle ships the files in `assets/`,
and its server unit points there.
