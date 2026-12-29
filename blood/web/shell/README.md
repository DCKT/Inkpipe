# C3 browser shell

The Blood server renders Search at `/`, Latest at `/latest` and Book conversion at
`/convert`. [discovery_view.blood](discovery_view.blood) renders the
[result pages](../../features/discovery/README.md).
Navigation, history, file selection and form submission use native browser
controls. The layout includes the navigation, the sidebar's [jobs panel](../../features/jobs/README.md), a skip
link, an in-page status toast and a 404 view. Errors appear inside their form.

## Book conversion

[convert_view.blood](convert_view.blood) renders the upload form and status page
that [book conversion](../../features/convert/README.md) serves. The form reuses
`converter_controls`, preselected from saved settings or from the choices of a
failed job. Filenames and converter errors are escaped.

## Server integration

The native server depends on `inkpipe.web.shell` with the same capability
ceiling as its pinned `http` dependency. The shell
responds without performing filesystem, network or process operations.

The [native server](../../app/server/main.blood) delegates to the shell through
`ShellBrowser` after checking registered API routes and exact static assets.

The shell handles GET and HEAD for `/`, the search form. Other GET and HEAD requests outside
`/api` receive HTML 404 when their Accept header includes `text/html`. The caller
owns transport framing, HEAD body suppression, API routing and assets.

Each native form submission owns its request state and renders an independent
document. `RequestState` provides typed idle, pending, success and failure
phases. It accepts a typed result only for the current pending ticket, once.
The browser controls committed navigation, so a response from an abandoned
navigation cannot replace the current page. No POST result is stored on the
server. Scripts are limited to the pinned htmx files, on the conversion status
page and, when the jobs panel is live, on every page.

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

The C3 browser run predates book conversion. Its keyboard, history and mobile
results cover the shared layout, not the upload or status pages.

## Settings

Open `/settings` to edit the eight settings sections. Each Save button applies
that section only. A blank password field keeps the saved value. Enter a
replacement or select Remove saved value to change it. Connection addresses
that contain embedded credentials must be replaced or removed in the browser.

The Converter panel reports unsupported legacy profiles and formats. Select
a supported value before converting. Keep selections retain the saved value
as imported, including original profile aliases. Rust KCC ignores the listed
legacy fields, which are kept for round-trip export.

Import accepts a local UTF-8 JSON backup file of up to 60 KiB. After an import
or section edit, the complete backup must also fit within 60 KiB, including
defaults and saved credentials. If it exceeds the limit, the page displays an
error and keeps the previous settings. Download backup uses the legacy export
API. The downloaded JSON includes credentials.

The application handles routing and persistence for `/settings`: use
`settings_page(config, phase)` for the HTML response and
`decode_settings_form(request, current)` for a typed section edit or staged
JSON text. Map parse errors to `SettingsPhase.Invalid`. If import validation
fails, set the error field to `settings-file` to render it at the upload control.
`converter_controls` and `decode_converter_controls` share the Rust field names
and omitted-value semantics for use in other forms.
