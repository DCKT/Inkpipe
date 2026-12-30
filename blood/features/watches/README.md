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
requests and processes. Callers should dispatch notifications only for the
returned rows. E5 wires notification dispatch.

Matching uses case-insensitive title substrings and requires every group to
pass. The two link kinds stay available to the server. `alert_target` prefers
a valid magnet and falls back to a checked torrent URL. E5 should pass the
current Prowlarr configuration to that helper before a transfer. Browser
pages contain neither provider links nor raw alert GUIDs. Legacy JSON keeps
the shape and clean links and redacts current credentials; the database does
not track arbitrary secrets from prior configurations, so JSON cannot
identify every possible historic credential in a previously stored value.
E5 owns the Download and Save to AllDebrid controls. Browser push is pending.

The server's focused Blood cases cover CRUD and minimum interval, native draft
editing, overlapping manual requests, both link kinds, acknowledgement and
cascade deletion, pause and settings races, cross-site access, the unread
badge and the browser/JSON provider failure difference.
