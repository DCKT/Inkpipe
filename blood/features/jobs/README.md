# Jobs

Persisted pipeline jobs, their live updates and the jobs panel. Conversions from
`/convert` are ephemeral and never appear here.

## Routes

| Route                                       | Result                                                                   |
| ------------------------------------------- | ------------------------------------------------------------------------ |
| `GET /api/jobs`                             | `{"jobs":[…]}`, newest first. An absent `error` is `null`.               |
| `DELETE /api/jobs`                          | Removes `DONE` and `FAILED` jobs. `{"deleted":n}`.                       |
| `DELETE /api/jobs/active`                   | Removes the records of all other jobs. `{"deleted":n}`.                  |
| `GET /api/jobs/ws`                          | WebSocket: `init`, then `update`; `init` again after either delete.      |
| `GET /jobs/ws`                              | WebSocket of HTML fragments for the panel.                               |
| `GET /jobs`                                 | The panel as a page.                                                     |
| `POST /jobs/clear`, `/jobs/clear-active`    | The panel's forms. `303` to `/jobs`.                                     |

All of them require a loopback `Host` and, when a browser says where it is, the
same origin. The forms require it to say so. Socket messages omit an absent
`error`. Storage failures answer 500 on the API and pages, or 503 when the
database stayed locked for 250 ms (also while that blocks startup recovery) or
another server owns the jobs. A missing database file is a failure: nothing here
creates it. Sockets stay
open and try again after a second: the JSON socket sends nothing meanwhile, and
the panel says "Jobs could not be loaded". A row that cannot be decoded (an
unknown stage, a column of another type) is left out of every list; the delete
operations still match it by stage. The server logs how many rows it left out,
once each time that number changes, without their content.

## Producing jobs

Download features call the `Jobs` service ([jobs.blood](jobs.blood)) from any
thread. `create` returns a job in the `UPLOADING` stage. `update` changes stage,
progress (kept within 0 to 100) or error.

Force-clear deletes records and **stops nothing**, as the legacy server did.
`update` then answers `false`: the producer must abandon its work and clean up.
IDs are never reused.

A producer thread must be joined before `close_lock` runs: the service holds only
the lock's descriptor number, which the system may reuse once it is closed.

Only one server per data directory changes jobs: the one holding
`<data>/jobs.lock`. When it first takes the lock it marks every unfinished job
`FAILED` with `Interrupted by a server restart`. A server without the lock still
starts and lists jobs, but its panel says they are read-only, its delete routes
answer 503 and `create` and `update` fail with `JobFailure.NotOwner`, which a
producer must report. It tries the lock again on every job operation and while a
socket is open, then recovers once. Its sockets do not hear about the owner's
changes until then. Two servers must use this version: an older one ignores this.

If recovery fails (the database is locked or broken), that answer is shared for
one second and then one caller tries again, so requests do not queue behind each
other's attempts. If `jobs.lock` cannot be locked for a reason other than another
server holding it, the jobs are read-only, the panel says so and the log has the
error.

## Delivery

A change is committed and then counted. Each socket looks at the count every
100 ms and reads the database again when it has moved, so publishing never waits
for a subscriber and nothing is queued for one. Changes closer together than that
arrive as one `update` with the latest state: intermediate progress and even a
short-lived stage can be skipped. A new socket reads the count before its first
list, so it misses nothing and never goes back to an older state.

## Limits

| Limit                             | Value                                               |
| --------------------------------- | --------------------------------------------------- |
| Sockets, one per open page        | 12, then 503. htmx retries with backoff.            |
| Write stall                       | 5 s, then the socket is dropped                     |
| Ping, and silence before a drop   | 15 s and 40 s                                       |
| Client message, fragments summed  | 4096 bytes, then close 1009                         |
| Jobs shown in the panel           | 50 newest. The API and JSON socket send all.        |

Stored jobs are not limited until cleared, and each JSON socket remembers one
encoded copy of each. WebSockets do not count against the browser's six HTTP
connections per host.

## The panel

[jobs_view.blood](../../web/shell/jobs_view.blood) renders it. The server puts it
in the sidebar of every page, in a panel on Overview, or in the main column of
`/jobs`, for local requests only. On a narrow screen a Jobs button with the active
count opens it, where the browser has popovers. Each job shows five stage cells
beside its text, and a failed job claims no stage. Clearing is confirmed by opening
a disclosure, with no script.

It updates live when `INKPIPE_ASSET_DIR` holds `htmx.min.js` (htmx 2.0.11) and
`ws.js` (htmx-ext-ws 2.0.4) with the checksums in the
[browser host](../../web/host/README.md). A live update replaces only the contents
of the counts and the list, so forms, open confirmations, focus and the list's
scroll position stay. Nothing is sent when nothing visible changed. The page's
script policy names each script file. The server repeats a status
line every five seconds; if none arrives for 16 seconds, CSS alone replaces it
with "Updates disconnected". The Jobs button of a narrow screen then reads
"offline". A closed panel stays rendered, invisibly, so that its timer keeps
running. Without the two files the panel is as of page load
and has a "Refresh jobs" link. Ages are rounded and refresh every 15 seconds on a
live page. The release bundle ships the files in `assets/`,
and its server unit points there.
