# Native Inkpipe server foundation

Build and run from `blood/` with the workspace toolchain.

```sh
blood --frozen build inkpipe.server.main -o dist/inkpipe-server
scratch=$(cd "$(mktemp -d)" && pwd -P)
INKPIPE_DATA_DIR="$scratch" PORT=0 ./dist/inkpipe-server
```

The server listens on IPv4 loopback. `PORT` defaults to 3000. Use `PORT=0` for a
kernel-assigned port. The first stdout line is the decimal listening port. HTTP
request logs go to stderr. They include the matched route template, status and
elapsed time, with no request target, body or headers. Feature logs can attach a
typed `JobId` to `LogContext`.

The optional `INKPIPE_ASSET_DIR` contains packaged, operator-controlled assets. The
server recognizes the B2 host filenames, `app.css` and `index.html`. It serves
GET and HEAD with the matching MIME type and refuses final-component symlinks.
Each file is bounded to 8 MiB. The default browser layer renders the
[application shell](../../web/shell/README.md) at `/`, `/convert` and `/settings`.

## Composition

Provide an `http.App` that registers routes using `http.RouterBuilder` and handles
its matched requests. Then provide an `inkpipe.server.Browser` implementation
and the outer `inkpipe.server.Site(asset_root, false)` layer before calling
`inkpipe.server.serve(port)`. For C3 the Browser implementation delegates
`respond(req: http.Request) -> Option<http.Response>` to the shell. It owns
browser method, content negotiation and HTML 404 handling. The shell can read
the buffered body. Its native limit is 64 KiB.

`Site` gives registered routes priority and keeps API and operational paths
(`/api`, `/ws`, `/docs`, `/openapi.json` and their descendants) out of the
browser layer. Known asset paths also bypass the browser. Startup compiles
the routing table through the native HTTP reactor. C5 and D1 still need
integration for streaming exchanges, long-lived event streams and sockets.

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
program to run. The native settings responses disable caching and require a
loopback host and same-origin browser requests. Browser forms edit one section
at a time. Leave a credential field blank to keep its stored value. Startup
disables wildcard CORS.
