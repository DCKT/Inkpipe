# HTTP transport proof

B1 uses Blood 0.0.28 and the pinned `http` package. `ProofApi.Http.App`
registers the derived JSON route, and `ProofApi.Http.Client` calls the same
contract over an injected HTTP transport. The loopback server uses explicit
handlers for multipart uploads, file responses, server-sent events, and
WebSocket upgrades.

Use OpenSSL 3 on `PATH` for the local TLS fixture and `/usr/bin/curl` for
the HTTPS client. The fixture starts OpenSSL on an ephemeral IPv4 loopback
port and generates a temporary certificate. Run from `blood/`:

```sh
blood pkg fetch
blood --frozen check
blood --frozen test -k inkpipe.platform.http
blood --frozen test -k inkpipe.fetch
blood --frozen lint
blood --frozen build inkpipe.platform.http.main -o /tmp/inkpipe-http-proof
upload_dir="$(mktemp -d)"
/tmp/inkpipe-http-proof "$upload_dir" 0
```

The proof prints the selected port and serves `POST /api/receipt`,
`POST /upload`, `GET` and `HEAD /file`, `GET /events`, and `GET /socket`.
An optional third argument enables the browser proof's asset whitelist and
the HTML snapshot is available at `GET /socket-html`. Stop the proof with
Ctrl-C. To exercise only the HTTPS client, run
`/tmp/inkpipe-http-proof --https URL [CA_FILE]`. It prints the HTTP status
and the number of response bytes.

Each upload has one `file` part, with a content length or chunked framing.
The parser reads 32 KiB at a time, ignores the supplied filename, and limits
the request body to 256 MiB including multipart framing. The server
publishes the finished file atomically with mode 0600. A dropped connection
discards the partial upload. File responses also read 32 KiB at a time.
The tests cover cancellation cleanup, split closing boundaries, fixed and
chunked framing, file contents, HEAD, typed JSON, live event order, and a
fresh WebSocket snapshot on reconnect.

A native arm64 macOS probe started at 2,064 KiB RSS. Uploading and then
downloading an 8 MiB fixture peaked at 2,480 KiB RSS. A fresh probe doing the
same with 128 MiB peaked at 2,528 KiB RSS. Both responses were byte-identical.
The peak comes from the child process's `wait4` usage record and excludes
the curl transfer client. To replay the transfer, substitute an assigned
port and an existing local fixture path:

```sh
curl -fsS -H 'Expect: 100-continue' \
  -F "file=@${fixture};type=application/vnd.comicbook+zip" \
  "http://127.0.0.1:${port}/upload"
curl -fsS "http://127.0.0.1:${port}/file" -o "${download}"
cmp "$fixture" "$download"
```

## Outbound requests

[client/](client/client.blood) is the bounded client features use. It speaks
`http` and `https`, verifies certificates, follows no redirect, uses no proxy,
and sends the path as written.

| Call          | Request body                               | Time                                              | Reply        |
| ------------- | ------------------------------------------ | ------------------------------------------------- | ------------ |
| `http_send`   | GET, or POST and PUT with 48 KiB in memory  | 60 s at most                                      | 16 MiB, bytes |
| `http_upload` | One file, streamed from disk by POST or PUT | 1 h by default, 6 h at most; 2 min without a byte | 16 MiB, bytes |

`HttpError` says whether the host was unresolved or refused, the request timed out
or was cancelled, the certificate was untrusted, the file could not be read, or
the reply was too large or malformed. No variant carries the address or a header.
A server that refuses a request and closes before the body is sent still yields
its status. `http_upload` reports rising percentages from curl's progress bar.

The address, headers, body and file path reach curl as a configuration on stdin,
so credentials never appear in its arguments or environment. Quotes and
backslashes are escaped, and no value is read as an option or as an `@file`.
Control characters are refused in addresses, headers, content types and paths.
An in-memory body may hold any byte but NUL; send binary data as a file. It is
kept to 48 KiB because curl before 8, such as 7.88.1, reads at most 100 KiB a
configuration line and escaping can double a body. An
upload address cannot end in `/`, where curl would append the local file name.
`http_upload` refuses anything but a regular file, a link included, so it needs
`std.sys.Fs`. The check and curl's own open are two steps: the file must be in a
directory no one else writes to. There is no call that downloads to a file.

The child is killed on a deadline and when the calling task scope is cancelled.
A server killed with `kill -9` cannot do that: curl runs on until it finishes or
reaches its own `--max-time`, so an upload can continue for up to its whole limit
after the restart. Do not retry an interrupted upload automatically; the old one
may still be writing, and Copyparty would keep both.

The native `http.Client` was not used: its TLS is pre-alpha and unaudited, and
curl gives one verified path for both schemes.

The client is its own package, `inkpipe.fetch`, which needs only `Clock` and
`Process`. A package that another one depends on cannot be a binary entry with
`needs`, so nothing may depend on `inkpipe.platform.http` while its proof is built
(Blood 0.0.28).

Since 0.0.28, reading, writing and closing an `http.Socket` need `tls.Tls`, also for
a cleartext connection. The server's sockets are all cleartext on loopback, so they
provide `tls.Disabled`, which refuses every TLS operation, at those calls.

## Transport proof

Outbound HTTPS goes through the system curl over a bounded child pipe.
Blood 0.0.25's C variadic call ABI was unsuitable for `curl_easy_setopt`, and this
was not rechecked on 0.0.28.
The child runs with an empty environment and disables curl configuration,
redirects, URL globbing, and non-HTTPS protocols. Its default budget is
10 seconds and 1 MiB. The caller can set up to 60 seconds and 16 MiB and
supply an operator-controlled CA file. The tests exercise an untrusted
certificate, a trusted certificate, a hostname mismatch, a stalled TLS
handshake, and a response exceeding the byte budget.

The proof handles one loopback connection at a time and closes connections
after replies. SSE sends two events, and WebSocket sends a single snapshot
followed by a close frame. Both routes use synthetic data. Production
connection scheduling, job-scoped storage, live progress, upstream request
headers and methods, and large upstream streaming remain integration work.
