# Native operations

On the IPv4 loopback server, open `/docs` for script-free API documentation or
`/openapi.json` for its OpenAPI 3.1 inventory. The document groups the 34
implemented A1 operations by path and method. It defines request parameters,
request and success schemas, status codes and transport details. An empty
torrent batch returns `{"started":0}`. Archive batches require 1 to 16 items.
The [A1 fixtures](../../fixtures/legacy/) contain captured examples. The
jobs WebSocket at `/api/jobs/ws` is documented separately from the OpenAPI
operations. The three browser-push operations are listed in
`x-inkpipe-deferred.browserPush` pending E3.

Set `INKPIPE_DEVELOPMENT=1` before starting the server to open `/debug` directly.
`NODE_ENV=production` overrides the development switch. The explorer can request
only the local unread alert count, and shows its status and numeric result.
It sends no provider requests. The shell includes no navigation link to the
explorer. These routes require a loopback Host and refuse foreign origins and
cross-site browser requests. HEAD returns headers and never executes the debug
request.

## Events and export

The server writes JSON request and conversion events to stderr. Persisted
pipeline stage events carry the integer job ID as a string. Manual conversion
events carry a process-local number and use their own event name. Progress-only
writes and failed database writes do not emit job stage events. The watcher
writes one JSON event per scheduled run with its outcome, duration and newly
committed alert count. Operator startup diagnostics also go to stderr.

Set `OTEL_EXPORTER_OTLP_ENDPOINT` in either process to enable OTLP/HTTP JSON.
For example, a collector base of `http://127.0.0.1:4318/inkpipe` receives
POSTs at `/inkpipe/v1/logs`, `/inkpipe/v1/metrics` and `/inkpipe/v1/traces`.
The corresponding resource names are `inkpipe-server` and `inkpipe-watcher`.
The endpoint accepts HTTP or HTTPS with an optional base path. Query strings,
fragments and embedded credentials are refused. An empty or unset value keeps
local logging and starts no exporter.

The exporter sends fixed event names, static route templates, status and
timing, job numbers and stages, and watcher outcome and alert counts. Its
traces are local root spans for observed HTTP requests and scheduled watch
runs. It does not propagate incoming trace context. Metrics are cumulative
monotonic sums with a fixed set of names and no per-series attributes:

| Server | Watcher |
| --- | --- |
| `inkpipe.http.requests`, `inkpipe.http.request_errors` | `inkpipe.watch.runs`, `inkpipe.watch.failures`, `inkpipe.watch.alerts` |
| `inkpipe.jobs.stage_events`, `inkpipe.jobs.failures` | |
| `inkpipe.telemetry.dropped` | `inkpipe.telemetry.dropped` |

Credentials, request URLs and parameters, headers, bodies, error details,
titles, provider replies and filesystem paths never enter the export buffer.
Collector replies are discarded. Curl runs with its configuration on stdin
and with an empty environment. It verifies HTTPS certificates and follows no
redirects.

Each process queues up to 32 events and keeps counting when the queue fills.
One background worker drains the queue at one-second intervals. Each POST has
a 350 ms deadline and a 4 KiB response limit. Failed sends are dropped, and the
exporter is cancelled on shutdown. Requests, jobs and watch runs neither wait
for the collector nor hold an application lock during export.
