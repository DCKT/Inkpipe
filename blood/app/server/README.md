# Native Inkpipe server foundation

Build and run from `blood/` with the workspace toolchain.

```sh
blood --frozen build inkpipe.server.main -o dist/inkpipe-server
PORT=0 INKPIPE_ASSET_DIR=/absolute/path/to/browser-bundle ./dist/inkpipe-server
```

The server listens on IPv4 loopback. `PORT` defaults to 3000. Use `PORT=0` for a
kernel-assigned port. The first stdout line is the decimal listening port. HTTP
request logs go to stderr. They include the matched route template, status and
elapsed time, with no request target, body or headers. Feature logs can attach a
typed `JobId` to `LogContext`.

The optional asset directory contains packaged, operator-controlled assets. The
server recognizes the B2 host filenames, `app.css` and `index.html`. It serves
GET and HEAD with the matching MIME type and refuses final-component symlinks.
Each file is bounded to 8 MiB. The default browser layer uses `index.html` at
`/` and `/convert`; C3 supplies the application shell.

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

The standalone server has an empty feature registry. The Blood tests replay
`jobs.list`, `watches.get.invalidPath` and `probe.cors` from
`fixtures/legacy/http.json` through a registered test API. Native startup
disables the fixture's wildcard CORS policy. The tests also compare the
shared `AppConfig` defaults to the captured `settings.get` body. Import
decoding preserves supported legacy field values, including old profile
names and engine fields. Fresh-install choices and persisted settings are
owned by C4.
