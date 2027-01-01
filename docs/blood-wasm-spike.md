# Blood WebAssembly spike: Search and Jobs

A throwaway study with [blood-web](https://github.com/anomalyco/blood-web) at
`6c5bf35a295272aa863b7b6f11ff21ebdbd56eaa` (MIT), Blood 0.0.28 and an archive of Inkpipe
`d6be5c24b2`. Nothing from it is in the repository. The full report, code and samples were in
`/private/tmp/inkpipe-wasm-spike.AM27z6`, which is temporary.

## Recommendation

Use a pinned blood-web for a reversible two-page prototype. Keep Inkpipe's HTTP server, shell,
request guards and JSON Jobs WebSocket. Defer a full migration.

## Blocker for rollout: recovery after a crash

After a deliberate Wasm trap the host kept intercepting forms and links. The address said Jobs while
the screen still showed Search, and only a reload recovered. A prototype needs a plain server link
outside the island and a server switch. A rollout needs a host fix that detaches the failed
handlers, restores navigation and never retries a pending write by itself.

## Measurements

Chrome 159 headless on loopback, medians of seven alternating runs per mode.

| Search and Jobs                 | Server pages | Hydrated prototype |
| ------------------------------- | ------------ | ------------------ |
| Search interactive              | 37.05 ms     | 40.85 ms           |
| Search to Jobs, click to layout | 36.89 ms     | 10.04 ms           |
| First Search load, bodies       | 156,489 B    | 357,373 B          |
| The same, gzip-9 estimate       | 104,114 B    | 187,322 B          |

The Wasm was 172,291 B, 71,719 B gzipped.

Limits: no CPU or network throttling, one desktop browser, no phone, Safari or Firefox. Gzip sizes
are estimates; the fake served uncompressed bodies. "Interactive" is a proxy, not a Lighthouse
measure. The two modes render different, reduced pages, so not all of a difference is the runtime's.
The full server, database, providers and htmx live panel were not involved.

## What worked

Server HTML was adopted without a remount, history and focus worked, a late search reply was
ignored, and live Jobs updates arrived from a fake socket. With scripts, the Wasm download or Wasm
compilation blocked, the native form still worked. A strict content policy needed
`'wasm-unsafe-eval'` and no `'unsafe-eval'`, `'unsafe-inline'` or wildcard.

## Gaps

- blood-web calls itself experimental and changes quickly. The compiler, lockfile, three JavaScript
  modules and Wasm must be pinned and deployed together.
- Its JavaScript runs with full page rights, and its patches can reach raw HTML sinks. Remote titles
  and covers must stay text and checked URLs. The source was not security audited.
- Only one integer-progress job was modelled: no fractions, removal, errors, reconnection or ordering.
- No service worker, Web Push or notification click. Large uploads must stay native.
- Screen readers, keyboard-only use, zoom, narrow screens, offline and slow links are untested.

## Open owner decisions

- Is an experimental pinned dependency acceptable, if we may have to carry a small patch for trap
  recovery or wait for upstream?
- Do blood-web's unmodified JavaScript modules fit the rule against handwritten JavaScript?
- What first-load cost is acceptable for faster page changes, and on which devices and networks?
- Is server HTML with optional hydration the permanent fallback? Which offline, push and large
  upload behaviour is required before going beyond Search and Jobs?
