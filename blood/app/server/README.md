# Native Inkpipe server foundation

Build and run from `blood/` with the workspace toolchain.

```sh
blood --frozen build inkpipe.server.main -o dist/inkpipe-server
scratch=$(cd "$(mktemp -d)" && pwd -P)
INKPIPE_DATA_DIR="$scratch" PORT=0 ./dist/inkpipe-server
```

The server listens on IPv4 loopback. `PORT` defaults to 3000. Use `PORT=0` for a
kernel-assigned port. The first stdout line is the decimal listening port. HTTP
request and job events go to stderr as JSON. Request events carry the route
template, response status and elapsed time. Job events carry a typed ID and stage.
See [operations](../ops/) for API documentation, the development explorer and OTLP.

The optional `INKPIPE_ASSET_DIR` contains packaged, operator-controlled assets. The
server recognizes the B2 host filenames, `app.css` and `index.html`. It serves
GET and HEAD with the matching MIME type and refuses final-component symlinks.
Each file is bounded to 8 MiB. The default browser layer renders the
[application shell](../../web/shell/README.md) at `/` and `/settings`, and the
stylesheet and fonts built into the binary under `/assets/`.
[Discovery](../../features/discovery/README.md) owns `/search`, `/latest` and
their API routes, and answers them outside the application lock.
[Anna’s Archive](../../features/annas/README.md) shares Search and the discovery
lane, uses the delivery lane for its folder picker, and runs its downloads
in one server-scoped worker.
[The library](../../features/komga/README.md) owns `/komga` and `/api/komga/*`,
also outside the lock.
[Book conversion](../../features/convert/README.md) owns `/convert`.
[Downloads](../../features/download/README.md) handles browser batches,
AllDebrid saves and their JSON routes outside the application lock. The
download worker shares the conversion queue. On shutdown the server joins
producers, finalizes remaining jobs, then attempts remote cleanup before
releasing the jobs lock.

`INKPIPE_KCC_BINARY` is the absolute path of the converter, normally
`blood/dist/bin/kcc-rust`. Without it the server starts and refuses uploads.

## Composition

Provide an `http.App` that registers routes using `http.RouterBuilder` and handles
its matched requests. Then provide an `inkpipe.server.Browser` implementation,
the outer `inkpipe.server.Site(asset_root, false)` layer and an
`inkpipe.convert.Stop` before calling `inkpipe.convert.serve(listener, config)`.
That listener runs a bounded pool of handlers, streams conversion requests and
passes everything else to the application with a 64 KiB body limit. The Browser
implementation delegates `respond(req: http.Request) -> Option<http.Response>`
to the shell. It owns browser method, content negotiation and HTML 404 handling.
[main.blood](main.blood) stops the server on SIGINT and SIGTERM.

`Site` gives registered routes priority and keeps API and operational paths
(`/api`, `/ws`, `/docs`, `/openapi.json`, `/debug` and their descendants) out of the
browser layer. Known asset paths also bypass the browser. Startup compiles
the routing table. [Jobs](../../features/jobs/README.md) adds its API, its
WebSockets and the panel on every page, and fails interrupted jobs at startup.

Set `INKPIPE_DATA_DIR` to an absolute, symlink-free directory. The server creates
the final directory if needed, creates new databases with owner-only permissions,
and applies the C2 migrations before it starts listening. Use a disposable
directory for development and tests. The directory can point to an existing
Inkpipe database with the recognized migration ledger.

The settings API provides `GET` and `POST /api/settings`,
`GET /api/settings/export` and `POST /api/settings/import`. Imports and JSON updates
replace the document with legacy defaults for omitted fields. Before saving a
replacement or a section edit, the server checks the complete UTF-8 JSON export
against the 60 KiB backup limit. A larger export returns HTTP 413 and leaves
the stored settings intact. A fresh database
defaults to the Rust Kobo Libra Colour profile. Backups preserve the legacy
engine, executable path and converter values. These settings never select a
program to run. A save waits up to one
second for another writer of the database, holding the application lock, so other
pages can be delayed that long. Startup creates the database with mode `0600` and
narrows an existing database, `-wal`, `-shm` or `-journal` file that others can
access; it stops if it cannot. The running server never creates the database. A
failure that stops the server is printed as one `Inkpipe stopped:` line naming the
file and the cause, with exit code 1. The native settings responses disable caching and require a
loopback host and same-origin browser requests. Browser forms edit one section
at a time. Leave a credential field blank to keep its stored value. Startup
disables wildcard CORS.

The native [Watches routes](../../features/watches/README.md) use the existing
SQLite schema. Manual trigger requests run in a two-place provider lane, and
local shell pages show the current unread count. Watch alert actions have two
web places outside the application lock and share transfer admission with the
Telegram callback worker.

[Telegram](../../features/telegram/README.md) provides the Settings test message
and a server-scoped callback poller. Test sends use a one-place provider lane.
The poller acquires its own data-directory lock and joins before shutdown
releases server resources.
