# Browser shell

The Blood server renders Overview at `/`, Search at `/search`, Latest at `/latest`,
Book conversion at `/convert`, the Library at
`/komga`, Settings at `/settings` and jobs at `/jobs`.
[discovery_view.blood](discovery_view.blood) renders the
[result pages](../../features/discovery/README.md) and
[komga_view.blood](komga_view.blood) the [library](../../features/komga/README.md).
Navigation, history, file selection and form submission use native browser
controls. The layout includes the navigation, the sidebar's [jobs panel](../../features/jobs/README.md), a skip
link, in-page status messages and a 404 view. Form errors appear with their form:
settings errors inside it, the conversion form's error above it. Overview asks Prowlarr
nothing and Komga nothing: it has a search box, links to Latest and the Library,
Convert and the jobs panel.

## Book conversion

[convert_view.blood](convert_view.blood) renders the upload form and status page
that [book conversion](../../features/convert/README.md) serves. The form reuses
`converter_controls`, preselected from saved settings or from the choices of a
failed job. Filenames and converter errors are escaped.

## Folder picker

[folder_picker.blood](folder_picker.blood) offers the Copyparty folders, the upload
folder or a new name. The [archive selection](../../features/annas/README.md)
uses the picker when Copyparty is configured.

## Server integration

The native server depends on `inkpipe.web.shell` with the same capability
ceiling as its pinned `http` dependency. The shell
responds without performing filesystem, network or process operations.

The [native server](../../app/server/main.blood) delegates to the shell through
`ShellBrowser` after checking registered API routes and exact static assets.

The shell handles GET and HEAD for `/` and `/assets/`. Other GET and HEAD requests outside
`/api` receive HTML 404 when their Accept header includes `text/html`. The caller
owns transport framing, HEAD body suppression, API routing and assets.

Each native form submission owns its request state and renders an independent
document. `RequestState` provides typed idle, pending, success and failure
phases. It accepts a typed result only for the current pending ticket, once.
The browser controls committed navigation, so a response from an abandoned
navigation cannot replace the current page. No POST result is stored on the
server. Scripts are limited to the pinned htmx files, on the conversion status
page and, when the jobs panel is live, on every page.

With `INKPIPE_WASM_UI=1`, local requests for `/search` and `/jobs` get the
[Wasm reader](../../../docs/blood-wasm-ui.md) instead: [reader_view.blood](reader_view.blood)
writes that document and its policy. The paragraph above on scripts describes the
pages with the switch off.

## Look and assets

The pages follow the [Koguchi design](../../../docs/design/README.md), in a day and
a night edition ([ADR 0010](../../../docs/adr/0010-blood-day-and-night-editions.md)).
The stylesheet, the ramp image and three subset fonts live in [assets](assets/),
with the font licences beside them. The Blood guide documents no way to embed a file (0.0.28), so
[assets_data.blood](assets_data.blood) holds them as base64. After changing
anything in `assets/`, run this from `blood/` and commit the result:

```sh
blood run inkpipe.embed.main
```

The test "the embedded files match their sources" fails until you do. Each file is
served at a URL carrying a hash of its contents, cached for a year, with its type
and `nosniff`. `INKPIPE_ASSET_DIR` is needed only for htmx.

The content policy allows styles, fonts and the image by exact URL, with no
`unsafe-inline`. A request whose local origin cannot be established gets `'self'`
instead. No markup carries a `style` attribute. Only a library page with covers
adds a picture source: the exact path `/komga/cover`.

Fallbacks: without `:has()` the drop zone and fore-edge lose their selected-state
extras, without popover support the jobs panel stays in the page, and without view
transitions pages simply change. Under `prefers-reduced-motion` the press changes
page every two seconds without sliding, and forced colours keep borders and text.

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

Watches uses its approved blue stock. The native list and detail use the
prototype filter diagram and the editor submits drafts without scripts. The
fore-edge counts unread alerts when serving a local page.
