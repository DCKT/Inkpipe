# C3 browser shell

The Blood server renders Overview at `/` and Archive check at `/convert`.
Navigation, history, file selection and form submission use native browser
controls. The layout includes the navigation and page sidebar slots, a skip
link, an in-page status toast and a 404 view. The conversion form lives in a
labeled non-modal dialog with a Close link back to Overview. Validation errors
appear inside the dialog and receive autofocus.

## Archive check

Choose an output format and whether to crop margins, then select a CBZ of up to
48 KiB. The server recognizes the ZIP and RAR signatures used by the Rust
converter. A successful response reports the recognized signature and size.
Errors and successful checks return the same form with its selected options.
The browser requires a fresh file selection if you submit the form again.

The check only examines the file extension, size and signature. It discards
the file and choices after rendering the result. It never writes an archive,
inspects its contents, saves preferences or starts the converter. The socket
server rejects requests above 64 KiB before the form handler can render an
error, so those requests receive the transport's 413. Streaming real books,
converter progress and downloads need C5.

## Server integration

Add the workspace dependency `inkpipe.web.shell` to the native server package
with the same capability ceiling as its pinned `http` dependency. The shell
responds without performing filesystem, network or process operations.

The C1 server delegates to the shell after registered API routes and exact
static assets have been considered. Use this layer in the place of
`StaticBrowser(root)`:

```blood
namespace inkpipe.server

pub layer ShellBrowser: Browser {
    fn respond(req: http.Request) -> Option<http.Response> {
        inkpipe.web.shell.browser_response(req)
    }
}
```

The shell handles GET and HEAD for `/` and `/convert`, and POST for
`/convert`. Other GET and HEAD requests outside `/api` receive HTML 404
when their Accept header includes `text/html`. The caller owns transport
framing, HEAD body suppression, API routing and assets. Use the complete
bounded body for POST.

Each native form submission owns its request state and renders an independent
document. `RequestState` provides typed idle, pending, success and failure
phases. It accepts a typed result only for the current pending ticket, once.
The browser controls committed navigation, so a response from an abandoned
navigation cannot replace the current page. No POST result is stored on the
server. This shell ships without runtime scripts.

The [B2 standalone proof](../host/README.md) retains the pinned Wasm host. Its
controls and transport demonstration run separately from this form. Live
updates, a network bridge into the Wasm model, and browser push remain outside
the delivered shell.

## Verify

Run from `blood/` with the [pinned toolchain](../../README.md):

```sh
BLOOD_NO_VERDICT_CACHE=1 blood --frozen test inkpipe.web.shell
blood --frozen check
blood --frozen lint
```

The five tests exercise HTML routing and the API fallback, both form outcomes
with preserved choices, binary framing, missing and oversized input, and stale
and duplicate typed answers.

Build the C1 server with `ShellBrowser` and start it on a disposable loopback
port using `PORT=0`. Open the printed port in a fresh browser profile. Press
Tab to exercise the skip link and select Conversion using Enter. Exercise Back,
Forward, direct navigation to `/convert`, and a nonexistent URL. Select EPUB
and turn cropping off. Submit a non-archive file with a `.cbz` suffix, then
retry with [the 871-byte fixture](../../fixtures/legacy/synthetic.cbz). On
failure, look for the focused error within the dialog. On success, look for
the ZIP signature and byte count in the toast. Both responses retain the
selected choices. Repeat at a narrow viewport.

Verified in headless Chrome 159 on macOS with the C1 listener and C3 renderer.
DevTools confirmed native keyboard navigation and file chooser activation,
a multipart POST with a 422 validation error, and a 200 retry with the ZIP
fixture. The 320, 375 and 390 CSS-pixel mobile viewports had no horizontal
overflow. Touch submission displayed the missing-file error. A POST response
paused in DevTools was canceled on navigating to Overview, which stayed
visible without the obsolete error. The run did not exercise a physical
mobile browser or screen reader.
