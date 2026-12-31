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
committed rows to its notification service seam. E5 wires delivery.

Matching uses case-insensitive title substrings and requires every group to
pass. `alert_target` prefers a magnet with a valid v1 or v2 BitTorrent topic
and falls back to a checked public torrent URL. New alerts do not retain
Prowlarr-origin torrent URLs or links with recognized credentials. Titles
and indexers are sanitized using the settings at match time and again when
read. Browser pages contain neither provider links nor raw alert GUIDs.
Legacy JSON keeps its shape and uses `alert-<id>` as the stable string in
`guid`. The raw GUID remains in SQLite for `(watch_id, guid)` deduplication.

The schema is unchanged. For pre-existing alerts, reads omit links with
recognizable credentials and links at the current Prowlarr origin. Arbitrary
retired credentials in previously stored links or labels cannot be identified
from the current configuration. E5 needs an explicit policy for historical
links before sending them to a provider. E5 owns the Download and Save to
AllDebrid controls. Browser push is pending.

The server's focused Blood cases cover CRUD and minimum interval, native draft
editing, overlapping manual requests, both link kinds, acknowledgement and
cascade deletion, pause and settings races, cross-site access, the unread
badge and the browser/JSON provider failure difference. The review cases also
cover an opaque Prowlarr URL through settings rotation, a historical GUID and
a percent-encoded key parameter, and a valid torrent behind a malformed magnet.
