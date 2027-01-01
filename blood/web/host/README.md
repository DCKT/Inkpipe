# B2 browser host proof

**Core UI passes the browser transport proof.** The pinned Blood host runs Inkpipe's
conversion preference widget in WebAssembly and projects its controls into the
browser's focus order. The same page uses a native file input and download link,
plus unmodified htmx releases for multipart submission, server-sent events (SSE),
and WebSocket updates.

The widget's preferences are local to the Wasm model. The upload form and live
updates run in the DOM alongside it. The Blood host exposed no binding for the
selected file, upload result, SSE events, or WebSocket frames to enter the Wasm
model. The proof does not submit preference values, redirect after upload, render
upload errors, or integrate a converter. It uses synthetic events and downloads
the uploaded bytes. Treat these results as proof of the split browser architecture,
with an open integration boundary for any feature that needs the same state on
both sides.

**Background push is blocked.** Blood v0.0.25's `ui.web` host and preview build
provide no notification permission, push subscription, or service worker binding
or generator. The browser denied notification permission when set to `denied` in
DevTools, reported zero registrations, and rejected a DevTools registration probe
for `/sw.js` with HTTP 404. Inkpipe's permission-denial UI, worker registration,
background delivery, and notification click-through to `/watches` remain blocked.
Keep E3 blocked until there is an allowed worker and registration path. These
browser observations were made with 0.0.25. The 0.0.28 host JavaScript still has
none of these names; it was not tried in a browser again.

## Stage the fixture

Use Blood 0.0.28 and the WASI SDK 30.0 from the [workspace setup](../../README.md).
Use a writable checkout of [upstream Blood v0.0.28][blood-tag], at commit
`c3b7430d145ebedb7248e0b92a86780d14c8c211`. The upstream build script compiles the
fixture in its own preview package. The `.blood.in` suffix keeps the view out of
the main Inkpipe web package's recursive `.blood` discovery.

Run from the root of Inkpipe with `BLOOD_SOURCE` and `WASI_SDK` pointing to those
installations. The script runs outside the Inkpipe workspace, so set
`BLOOD_TOOLCHAIN=0.0.28` if that is not your default. The recipe uses macOS `shasum` and the upstream preview script's
`bash` and `rsync` dependencies.

```sh
set -eu
host="$PWD/blood/web/host"
scratch="$(mktemp -d)"
assets="$scratch/assets"
mkdir -p "$assets" "$scratch/data"
test "$(git -C "$BLOOD_SOURCE" rev-parse HEAD)" = c3b7430d145ebedb7248e0b92a86780d14c8c211
test -z "$(git -C "$BLOOD_SOURCE" status --porcelain --untracked-files=no)"
cp "$host/conversion.blood.in" "$scratch/conversion.blood"
BLOOD_CC="$WASI_SDK/bin/clang" BLOOD_WASM_LD="$WASI_SDK/bin/wasm-ld" \
  bash "$BLOOD_SOURCE/tools/ui-preview/build.sh" "$scratch/conversion.blood" "$assets"
cp "$host/index.html" "$assets/index.html"
rm "$assets/view.txt"

curl -fsSL https://cdn.jsdelivr.net/npm/htmx.org@2.0.11/dist/htmx.min.js -o "$assets/htmx.min.js"
curl -fsSL https://cdn.jsdelivr.net/npm/htmx-ext-sse@2.2.4/dist/sse.min.js -o "$assets/sse.js"
curl -fsSL https://cdn.jsdelivr.net/npm/htmx-ext-ws@2.0.4/dist/ws.min.js -o "$assets/ws.js"
(
  cd "$assets"
  shasum -a 256 -c <<'CHECKSUMS'
d6fdc75f204e6bdefa99b69bf1e6d4ac69b8a364f77929f45c13476b4000f717  htmx.min.js
98a46496de0c3605fbffdce9167ba427bdd9553184f83f149c261891a92c0136  sse.js
896afc2936ded7a56373edf16ce75b0fe9bf49c03d1f55aee9baa94cb87c8d3e  ws.js
CHECKSUMS
)
for asset in abi.js editor.js host.js render.js trap.js window.js; do
  cmp "$assets/$asset" "$BLOOD_SOURCE/pkg/ui/web/js/$asset"
done
cmp "$assets/ui.wgsl" "$BLOOD_SOURCE/pkg/ui/linux/shaders.wgsl.inc"

cd blood
blood pkg fetch
blood --frozen build inkpipe.platform.http.main -o "$scratch/inkpipe-http-proof"
"$scratch/inkpipe-http-proof" "$scratch/data" 0 "$assets"
```

The last step needs the [B1 HTTP fixture][b1] present in the checkout. It prints
an ephemeral loopback port. Open `http://127.0.0.1:<port>/convert` in a fresh
browser profile. The page has no inline scripts or scripted htmx attributes.
All runtime files are served from the fixture's origin. The HTML verifies the
three htmx files with SHA-384 Subresource Integrity and disables htmx script
handling and evaluated attributes.

| File served | Origin |
| --- | --- |
| `index.html` | Declarative Inkpipe fixture markup and CSS in this directory |
| `surface.wasm` | Inkpipe's `conversion.blood.in`, built by the pinned preview wrapper and linked with the pinned Blood UI packages |
| `abi.js`, `editor.js`, `host.js`, `render.js`, `trap.js`, `window.js` | Byte-for-byte copies from Blood `pkg/ui/web/js/` at the pinned commit |
| `ui.wgsl` | Byte-for-byte copy of Blood `pkg/ui/linux/shaders.wgsl.inc` at the pinned commit |
| `htmx.min.js`, `sse.js`, `ws.js` | Byte-for-byte copies of the releases checked in the recipe above |

## Browser evidence

Verified on macOS in a fresh headless Chrome 159.0.8154.113 profile over IPv4
loopback. DevTools recorded actual requests and sent keyboard input. Its file
chooser interception supplied the fixture without driving an operating system
file-picker window.

| Check | Result |
| --- | --- |
| WebAssembly and focus | The host reported `Blood / Wasm / WebGPU`. Tab entered the widget, Space enabled **Right-to-left reading**, and Tab then Enter enabled **Split double-page spreads**. The first switch matched `:focus-visible`. Both exposed their updated `aria-checked` state. Tab left the widget for the native file input. |
| File selection, upload, download | Enter opened the single-file chooser. Selecting a 180-byte synthetic CBZ and pressing Enter on **Upload** produced a `POST /upload` with a multipart boundary and HTTP 201. Enter on the download link saved `proof.bin` with identical bytes. |
| Server-sent events | `/events` delivered the named `progress` events with ID `1` and data `started`, then ID `2` and data `finished`. htmx rendered `finished` in the page. These fixture events run on page load. |
| WebSocket | `/socket-html` sent the HTML snapshot and htmx displayed `Connected` in the page. The fixture sends one snapshot before closing. |
| Navigation | Direct `/convert` loaded the Wasm widget. Enter on **Conversion** from `/` navigated to `/convert`. Browser history went back to `/` and forward to `/convert`. |
| Notification permission | The loopback origin was a secure context. With the DevTools permission override, both the permission state and a diagnostic permission request returned `denied`. This did not exercise an application permission prompt or error view. |
| Service worker and notification click | DevTools found zero registrations, and a diagnostic registration attempt failed on HTTP 404. A background notification opening `/watches` could not be exercised. |

The proof covers Chromium WebGPU on desktop. Other browsers, the non-WebGPU
renderer, mobile interaction, and reconnect under network interruption were
outside this run.

[blood-tag]: https://github.com/anomalyco/blood/tree/v0.0.28
[b1]: ../../platform/http/README.md
