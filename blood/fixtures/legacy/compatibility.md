# Inkpipe baseline compatibility

Baseline `bb01f7e0bffa127e2e9763790ad85d881dd0c109`. The disposition describes the migration target. **Preserved** is a parity requirement, **intentional change** is a difference specified by the migration plan, and **unresolved** requires evidence or a decision. A disposition does not claim that Blood has implemented the behavior.

## Typed HTTP operations

All 37 operation IDs in 13 groups were observed in the live API's OpenAPI document and called successfully in the capture. Match each row by `id` in [http.json](http.json), with additional scenarios suffixed after the operation ID. The `probe.openapi` record lists all declared statuses, including the shared 400 decoder response. Responses use JSON and status 200 unless shown otherwise. Typed failures use `{"_tag":"…","message":"…"}` and may have additional fields. Provider inputs and emitted requests are in [upstreams.json](upstreams.json) and [upstream-requests.json](upstream-requests.json).

| Operation | Method and path | Baseline contract | Disposition |
| --- | --- | --- | --- |
| `search.search` | GET `/api/search?q=` | Optional query defaults to the empty string. Returns sorted release array with camelCase nullable `magnetUrl`, `downloadUrl` and `publishDate`. Unconfigured gives 503. | Preserved |
| `latest.latest` | GET `/api/latest` | Same release array. The provider receives repeated `categories=8010&categories=7030`. | Preserved |
| `download.download` | POST `/api/download` | `{items,subfolder?,newFolder?}` → `{started}`. Folder creation precedes detached jobs. Asynchronous failures appear on job records after HTTP acceptance. | Preserved |
| `alldebrid.saveMagnet` | POST `/api/alldebrid/save-magnet` | Optional nullable `magnetUrl` and `downloadUrl`. Prefers magnet, then torrent download. `{id,ready}` on success, 422 `NoMagnetUrl` if absent. Creates no pipeline job. | Preserved |
| `annasArchive.search` | GET `/api/annas-archive/search?q=` | Optional query. Anonymous HTML search. Bare array with `md5`, `title`, and nullable `author`, `extension`, `size`, `language`, `coverUrl`. | Preserved |
| `annasArchive.download` | POST `/api/annas-archive/download` | `{items,subfolder?,newFolder?}` → `{started}`. Detaches direct download and optional Copyparty upload. Capture reaches DONE without AllDebrid or KCC during this job. | Preserved |
| `jobs.list` | GET `/api/jobs` | `{jobs}`, newest first. In the captured HTTP success the DONE job had `error:null`, while the socket update omitted `error`. | Preserved |
| `jobs.clear` | DELETE `/api/jobs` | Deletes DONE/FAILED jobs. Returns `{deleted}` and socket `init` with the remaining jobs. | Preserved |
| `jobs.forceClearActive` | DELETE `/api/jobs/active` | Deletes records in active stages. Returns `{deleted}` and socket `init`. Existing handler test covers nonzero deletion. | Preserved |
| `settings.get` | GET `/api/settings` | All eight sections with defaults. Legacy fresh profile is `KoBO`, engine is `kcc`. | Intentional change to a Rust-supported fresh profile. Preserve old values for settings round trips. |
| `settings.update` | POST `/api/settings` | Decodes `AppConfig` and fills missing fields with defaults before persisting, then returns `{success:true}`. | Intentional change to report ignored or unsupported options at the Rust boundary. |
| `settings.export` | GET `/api/settings/export` | JSON attachment `inkpipe-settings-YYYY-MM-DD.json` using the UTC date. | Preserved |
| `settings.import` | POST `/api/settings/import` | JSON with missing engine fields imports with defaults. Bad settings yield 422 `SettingsImportError`. | Preserved for reading legacy JSON and rejecting invalid imports. |
| `convert.start` | POST `/api/convert/start` | Multipart `file` and optional stringified JSON `options`. A basename with case-insensitive CBZ suffix starts a UUID job. Wrong extension yields 400 `ConvertError`. | Intentional change to use Rust exclusively and surface unsupported selections before conversion. |
| `convert.progress` | GET `/api/convert/progress?id=` | SSE `progress` frames followed by `done` or `error`. Reconnect replays logs and terminal event. Missing job is 404 `{"error":"Job not found"}`, absent in generated OpenAPI. | Preserved |
| `convert.download` | GET `/api/convert/download?id=` | Binary `application/epub+zip` with attachment filename. A second request yields 404 `NotFoundError`. A running job yields 400. | Intentional change to also deliver the Rust-reported CBZ with its own MIME type and name. |
| `komga.libraries` | GET `/api/komga/libraries` | Bare array of `{id,name}`, external string IDs. | Preserved |
| `komga.series` | POST `/api/komga/series` | Optional `libraryId`. Concatenates provider pages. `booksCount` and `metadata.{status,title}` are retained. | Preserved |
| `komga.thumbnail` | GET `/api/komga/thumbnail?seriesId=` | `{thumbnail:"data:image/jpeg;base64,…"}`. Body is JSON. | Preserved |
| `komga.books` | POST `/api/komga/books` | String `seriesId`. Returns a bare array with numeric top-level `number` and string `metadata.number`. Provider request only reads page 0, size 500. | Unresolved whether the port should extend book pagination. |
| `copyparty.listFolders` | GET `/api/copyparty/folders` | `{folders}` with trailing slashes removed. Both arrays and `{href}` upstream entries are accepted. Unconfigured returns 200 with an empty list. | Preserved |
| `copyparty.createFolder` | POST `/api/copyparty/folders` | `{name}` → `{name}`. Strips edge slashes upstream, echoes the original value. Issues a scan after mkdir. | Preserved |
| `copyparty.deleteFolder` | DELETE `/api/copyparty/folders` | JSON `{name}` body and echo. Legacy posts to the sanitized upstream folder with `?delete=`. | Preserved |
| `watches.list` | GET `/api/watches` | `{watches}`, containing `unreadCount` in each watch. | Preserved |
| `watches.unreadCount` | GET `/api/watches/unread-count` | `{count}`. Static route wins over `:id`. Observed 1 after match and 0 after acknowledgement. | Preserved |
| `watches.create` | POST `/api/watches` | 201 watch, enabled by default, nullable `subfolder`, omitted `unreadCount`. Missing `filterGroups` yields 400. An interval below 300 yields 422. | Preserved |
| `watches.get` | GET `/api/watches/:id` | Watch object. A malformed ID yields tagged 400. A missing watch yields 404. | Preserved |
| `watches.update` | PUT `/api/watches/:id` | Partial update. Omitted fields retain their value, and `subfolder:null` clears the folder. Interval below 300 yields 422. | Preserved |
| `watches.delete` | DELETE `/api/watches/:id` | `{success:true}`. Related alerts disappear. | Preserved |
| `watches.listAlerts` | GET `/api/watches/:id/alerts` | `{alerts}` with camelCase `watchId`, `magnetUrl`, `downloadUrl` and epoch-ms `matchedAt`. Link values may be null. | Preserved |
| `watches.acknowledgeAlert` | POST `/api/watches/:id/alerts/:alertId/acknowledge` | `{success:true}`. Acknowledgement reduces unread count. | Preserved |
| `watches.acknowledgeAllAlerts` | POST `/api/watches/:id/alerts/acknowledge-all` | `{success:true}`. Repeated acknowledgement is safe. | Preserved |
| `watches.trigger` | POST `/api/watches/:id/trigger` | `{matches}`. A manual run can match a paused watch. AND across filter groups, duplicate GUID ignored. Provider failure is treated as an empty result. | Preserved for serial behavior. Manual/scheduled races require a single successful insert before notification. |
| `push.vapidPublicKey` | GET `/api/push/vapid-public-key` | `{publicKey}`, identity stored beside the database. | Preserved |
| `push.subscribe` | POST `/api/push/subscribe` | `{endpoint,keys:{p256dh,auth}}` → 201 `{success:true}`. Stored subscriptions are keyed by endpoint. | Preserved |
| `push.unsubscribe` | DELETE `/api/push/subscribe` | JSON `{endpoint}` → `{success:true}`. Updates the subscription file. | Preserved |
| `telegram.test` | POST `/api/telegram/test` | No payload. `{success:true}`. Unconfigured gives 503. Uses saved configuration. | Preserved |

## Raw HTTP and streaming

| Surface | Baseline contract and evidence | Disposition |
| --- | --- | --- |
| CORS | API success and failures have `Access-Control-Allow-Origin: *` and `Vary: Origin` in the capture. Preflight 204 has an empty body and lists GET, POST, PUT, PATCH, DELETE, OPTIONS and Content-Type. | Preserved |
| `GET /openapi.json` | 200 JSON, OpenAPI 3.1.0, title `Api`. Operation inventory excludes raw sockets. | Preserved |
| `GET /docs` | 200 HTML with Swagger UI and title `Api Documentation`. | Preserved |
| Static and fallback | A fresh production build serves client assets and deep links. A missing API GET returned 200 SPA HTML with title `Inkpipe`. A missing API POST returned an empty 404. | Intentional change to return an API error for unknown API GET paths so clients receive no SPA content. |
| `GET /api/jobs/ws` | WebSocket text JSON, `{type:"init",jobs:[…]}` on connection and clears, `{type:"update",job:{…}}` during a job. New connection after clearing gets a fresh empty list. [Captured frame order](jobs-socket.json). Intermediate progress counts depend on download chunking. | Preserved |
| Convert SSE | Captured `Cache-Control: no-cache`, `Connection: keep-alive` and `Content-Type: text/event-stream`. Each frame has `event: …`, then `data: {"message":"…"}`, then a blank line. The progress log can itself contain a stringified converter JSON result. Handler emits `: ping\n\n` every five seconds while running. The capture finished before the first ping. | Preserved. Live reconnection before completion and keepalive still need exercise. |
| Manual binary response | Captured KEPUB starts with ZIP signature `504b0304`. All [archive entries](kepub-entries.txt) passed `unzip -t`. Headers and captured length/hash are in the HTTP fixture. File is consumed after the first successful download. The handler buffers the complete file. | Intentional change to stream the reported output and clean up on failure or expiry. Legacy expiry deletes the registry entry and can leave the work directory. The explicit CBZ run produced a converter success followed by a handler error. [Captured CBZ stream](convert-cbz.json). |

## Browser flows

[Browser capture](browser.json) records Chrome network and visible page state from the freshly built baseline. The rest of the table cites the existing tests as baseline evidence for interactions not recorded in Chrome. Test paths are relative to [packages/web/app](../../../packages/web/app/).

| Page | Baseline state transitions and controls | Disposition |
| --- | --- | --- |
| App shell | Chrome followed Convert → Watches, Back → Convert, Forward → Watches. Settings and unread jobs/alerts data load separately. Sidebar and shell tests cover mobile navigation, unread badges, toast dispatch, and current route. | Preserved. Native keyboard/focus parity needs its own browser check. |
| `/` Search | Submit query → loading → results, empty state or UI error. Sort, checkbox select, magnet save and Download dialog. Current query wins over late responses. See `prowlarr.story.test.ts`, `prowlarr.scene.test.ts`, `results*.test.ts`. | Preserved |
| `/latest` | Entry loads categorized recent releases. Refresh and stale fetch handling feed the same results UI. See `latest.test.ts`. | Preserved |
| `/annas-archive` | Search → sorted results → choose files and destination → accepted jobs. Uses the direct pipeline. See `annasArchive.test.ts` and `annasResults.test.ts`. | Preserved |
| `/komga` | Libraries → series filter → book details and thumbnails. Chrome observed unconfigured redirect to `/settings?komgaNotConfigured=true`. See `komga.test.ts` for loading, empty and stale results. | Preserved |
| `/watches` | Opens and polls list on entry. Leaving stops watching the page. New/Edit shows form, Run Now locks its card, Pause/Resume changes enabled state and delete asks for inline confirmation. See `watches.test.ts` and `watchForm*.test.ts`. | Preserved |
| `/watches/:id` | Waits for watch and alerts. Chrome saw missing watch return 404 from both routes. Alerts can acknowledge one/all. A folder selects Download, absent folder selects Save to Magnet. Pending actions lock buttons and update badge on success. See `watchDetail.test.ts`. | Preserved |
| `/convert` | Chrome selected a one-page CBZ, clicked Convert to EPUB, received multipart → SSE → binary, then displayed Download started with the KEPUB name. `convert.test.ts` and `convertFlow.test.ts` cover options/reset, drag-drop, stale job IDs, failure and retry. | Intentional change to remove the engine switch, support CBZ output and present the Rust compatibility report. |
| `/settings` | Load, edit, save, export attachment or import selected JSON. Error remains visible. Test message uses saved Telegram configuration. See `settings*.test.ts`. | Preserved for general settings. Intentional change for Rust conversion options. |
| `/debug` | Browser router recognizes the path. The development-only explorer uses a static endpoint inventory and can issue API requests. See `debug.test.ts`. | Preserved |
| Unmatched SPA path | Chrome displayed `Not found · Inkpipe` after a direct navigation. `route.test.ts` covers slash handling, numeric watch IDs and canonical nav paths. | Preserved |
| Jobs panel | Initial socket list replaces all jobs. An update replaces a known job or prepends a new one. DONE and FAILED are terminal. Clear actions replace the list. See `jobs*.test.ts`. | Preserved |
| Push and worker | Chrome registered `/sw.js` at scope `/` and reported denied notification permission when set in browser settings. `pushFlow.test.ts` covers permission/subscription effects. Worker click handler focuses or opens `/watches`. | Unresolved browser background delivery/click and denial UI parity in Blood. |

## Persistence and background behavior

| Surface | Baseline | Disposition |
| --- | --- | --- |
| SQLite startup | Fresh directory produced a WAL-mode `inkpipe.db` and migration ledger 1–7. [Capture](persistence.json) has actual DDL, ledger, rows and `sqlite_sequence`, with synthetic values and time placeholders. Settings use singleton config rows. | Preserved |
| Watch storage | SQLite IDs are integers, snake_case columns, filter groups are JSON text, acknowledgement is integer state, and `(watch_id,guid)` is unique. The fixture records one insert after two manual triggers and no alerts after the watch is deleted. | Preserved |
| Job storage | Active/terminal stages, progress, timestamps and nullable error are persisted. IDs increase independently of watch and alert IDs. Startup recovers interrupted jobs as FAILED, leaving terminal jobs intact. | Preserved |
| Watcher scheduler | Separate process on the same database. Configured cadence and enabled state select runs. The enabled check, startup and interval scheduling are in [the watcher entry point](../../../packages/watcher/src/index.ts). Store and notifier tests cover matching and notification pieces. The live capture used manual trigger only. | Preserved for cadence and independence. Two-process race and one notification per successful insert require verification in E2. |
| Push identity and subscriptions | `vapid.json` and `push_subscriptions.json` beside SQLite. Captured VAPID file fields only. Public/private material excluded. Synthetic subscribe/unsubscribe was captured. | Preserved for valid persisted data. Intentional change to reject corrupt identity files without rotating them. |
| Telegram delivery and callbacks | Stub received test text and one manual watch notification with inline `dl:1:1`. Existing callback listener tests cover the action flow. No callback was replayed in the live capture. | Preserved. Callback behavior with concurrent watcher activity needs live verification. |
| Upgrade and rollback | Baseline only exercised a fresh database and normal persistence. Migration 0001 can drop older tables. | Unresolved until C2/F3 cover partial, malformed and newer ledgers and verify legacy reads after Blood writes. |
