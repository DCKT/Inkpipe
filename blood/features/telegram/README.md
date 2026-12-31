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
`telegram.lock`. If that file cannot be opened or locked, the poller logs one JSON
line (`telegram_lock` and the error kind, no path) and retries every five seconds.
The server cancels and joins the poller on shutdown. Each
reply is limited to 64 KiB, 2,500 JSON values, 32 levels of nesting and 20
updates. It backs off five seconds after failure. The bot token goes to curl
via stdin through the shared client. Provider error bodies never reach the
browser or log.

The notification formatter produces an actionable message for each of the
first five alerts and a summary for the rest. A valid HTTP(S) public URL without
credentials, a query or a fragment links the summary to the watch. Watch
names, release titles and indexer names are escaped and bounded. The formatter
accepts the alerts returned by the committed match operation.

Manual and scheduled matching share the sender. Before contacting Telegram the
sender checks the current settings, watch and unread alerts in SQLite. The
summary counts only overflow alerts that remain unread immediately before its
send and is omitted when none remain. An alert
can produce a match notification only in the run that inserted it. Telegram
failure leaves the row intact and there is no delivery retry queue.

The poller checks the configured chat, deduplicates update IDs within the current
recipient generation and resets its offset when the token or chat changes. A watch
with a folder offers Download, and an empty folder offers Save to Magnet. The
action service checks the current recipient, watch and unread alert and resolves
its exact GUID in a fresh watch search. Changing the folder to select the other
action makes the old button unavailable. Pausing disables scheduled searches.
An explicit click can still act on another unread alert from that watch.
Download uses the current folder. A
SQLite transaction creates its job, acknowledges the alert and pauses the watch
before the provider worker starts. The worker sends its terminal outcome to the
same recipient if that recipient is still configured. A save is acknowledged and
the watch paused after AllDebrid confirms it. If the watch or recipient changed
while the save was in flight, the confirmed save acknowledges the alert and
preserves the current watch state. A replay of an acknowledged alert performs no
transfer, including after a restart.

The legacy database has no durable in-flight save state. A crash or storage
failure between a provider save and its acknowledgement can leave an unread alert
for a release already saved to AllDebrid. If the running server cannot record a
confirmed save, it tells the operator to check AllDebrid before retrying.

Blood tests use only a local provider and disposable SQLite. They cover the
legacy endpoint, the native Settings form, concurrent request isolation,
notification text and bounds, wrong chats, repeated updates and clicks,
recipient rotation and cancellation. The E4 fixture verifies polling and formatting in isolation. The E5 server
fixtures run the production action service, confirm acknowledgement and auto-pause
in SQLite, and exercise the download worker and terminal outcome message.
