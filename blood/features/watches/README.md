# Watches

`/watches` lists watches, filters and unread counts. Create, edit, pause,
resume, run and delete work with native HTML forms. `/watches/:id` shows
alerts and supports marking one or all as read. Add and remove controls post
the entire draft back to the editor. They save nothing until the primary
submit button is used. A watch interval must be at least 300 seconds.

The legacy `/api/watches` routes use the same SQLite tables and repositories.
JSON update distinguishes a missing `subfolder` from `null`. The manual JSON
trigger preserves `200 {"matches":0}` when Prowlarr fails. In the browser the
user gets a visible provider error, and `run_matches` returns a `Provider`
failure to callers. An explicit manual run can search a paused watch.

`run_matches` is the shared boundary for E2 and E4. It captures the current
watch and Prowlarr settings in one read snapshot. The connection is closed
before search. Manual runs use two concurrent places and the existing
Prowlarr deadline, response byte and item limits. No network I/O runs under
the application lock or inside a SQLite transaction. Scheduled callers should
pass `.Scheduled`, which skips paused watches. The write transaction rechecks
the snapshot and returns only the alert rows this invocation committed. The
transaction and the existing `(watch_id, guid)` constraint deduplicate across
requests and processes. The [standalone watcher](../../watcher/) dispatches only nonempty batches of
committed rows to the same Telegram sender as manual runs. Delivery failure
leaves the alert committed and a repeat search cannot resend it.

Matching uses case-insensitive title substrings and requires every group to
pass. The watch search requires exactly one nonblank string GUID per result
and validates UTF-8 and Unicode escapes before decoding. It preserves the exact
GUID characters and case, including intentional spaces within a valid GUID. `alert_target` prefers a magnet with a valid v1 or v2 BitTorrent topic
and falls back to a checked public torrent URL. New alerts do not retain
Prowlarr-origin torrent URLs or links with recognized credentials. Titles
and indexers are sanitized using the settings at match time and again when
read. Browser pages contain neither provider links nor raw alert GUIDs.
Legacy JSON keeps its shape and uses `alert-<id>` as the stable string in
`guid`. The raw GUID remains in SQLite for `(watch_id, guid)` deduplication.

The schema is unchanged. The watch detail offers the prototype's Download
and Save to AllDebrid forms on unread alerts with a stored safe link. Download
requires a watch folder. Both forms route through the same alert action service
as Telegram and use only watch and alert IDs. Before transfer the server reruns
the watch's current search and requires a usable link for the exact persisted
private GUID. The search result must still match the filter. A protected torrent
can be fetched through the download pipeline without storing its URL in the
alert. A missing, changed or linkless refreshed release leaves the alert unread.
Browser actions acknowledge on download admission or confirmed save. Telegram
also pauses the watch at that boundary. Native folder forms save each typed path
segment with URL encoding and prefill the editor with its decoded name. Legacy
listed paths keep their encoded segments and literal separators. A saved folder
with an encoded separator, invalid percent encoding or an upload-root destination
is refused until the operator changes the folder. An unrelated form edit keeps
the stored folder spelling. Browser push is pending.

The server's focused Blood cases cover CRUD and minimum interval, native draft
editing, overlapping manual requests, both link kinds, acknowledgement and
cascade deletion, pause and settings races, cross-site access, the unread
badge and the browser/JSON provider failure difference. The review cases also
cover an opaque Prowlarr URL through settings rotation, a historical GUID and
a percent-encoded key parameter, and a valid torrent behind a malformed magnet.
