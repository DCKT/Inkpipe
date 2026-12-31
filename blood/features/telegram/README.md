# Telegram

Settings → Telegram → **Send test message** posts an ordinary HTML form and
uses the saved bot token and chat ID. The result reloads Settings from storage
and clears unsaved form edits. The JSON equivalent is
`POST /api/telegram/test` with no payload. It returns `{"success":true}` on
success, 503 when unconfigured, and 502 when Telegram rejects the send or the
request fails. The shared send lane has one place outside the application
lock. Test sends have a five-second deadline.

The server alone polls for `callback_query` updates with a 25-second long poll
and a 30-second request deadline. It only polls with a configured bot token
and a numeric chat ID. One process at a time holds the data directory's
`telegram.lock`. The server cancels and joins the poller on shutdown. Each
reply is limited to 64 KiB, 2,500 JSON values, 32 levels of nesting and 20
updates. It backs off five seconds after failure. The bot token goes to curl
via stdin through the shared client. Provider error bodies never reach the
browser or log.

The notification formatter produces an actionable message for each of the
first five alerts and a summary for the rest. A valid HTTP(S) public URL without
credentials, a query or a fragment links the summary to the watch. Watch
names, release titles and indexer names are escaped and bounded. The formatter
accepts the alerts returned by the committed match operation.

E5 connects `notify_matches` to manual and scheduled matches and provides
`Actions.act` in place of `NoActions`. The poller checks the configured chat,
deduplicates update IDs within the current recipient generation and resets its
offset when the token or chat changes. `Actions.act` owns the durable
idempotence check, refreshes the release from Prowlarr and records
acknowledgement and auto-pause at the action's success boundary. A previously
acknowledged alert returns `AlreadyHandled` even if Telegram issues a fresh
update ID or the process restarts. The download worker can send a terminal
result through `send_download_outcome` using the captured recipient. A save
action reports its result directly in the callback response. The production
transfer and notification wiring is pending E5.

Blood tests use only a local provider and disposable SQLite. They cover the
legacy endpoint, the native Settings form, concurrent request isolation,
notification text and bounds, wrong chats, repeated updates and clicks,
recipient rotation and cancellation. The callback acceptance fixture records
mock transfers, acknowledgement and auto-pause in SQLite and exercises
download completion and failure messages through the production formatter.
