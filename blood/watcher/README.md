# Watcher

Start the [native server](../README.md#run-the-development-server) and wait
for it to print its port. In a separate terminal, from `blood/`:

```sh
INKPIPE_DATA_DIR=/absolute/path/to/the/same/data ./dist/inkpipe-watcher
```

The watcher prints `Inkpipe watcher ready` after opening the existing
database and checking its migration history. The server owns migrations.
Both use the same WAL database. The watcher has no HTTP listener and does
not claim the server's Jobs lock. Stop either process independently using
Ctrl-C or SIGTERM.

An enabled watch runs as soon as the worker can take it. After an attempt
finishes, its current interval determines the next due time. The minimum
is 300 seconds, including legacy rows with smaller intervals. The worker
uses monotonic time and refreshes the roster between attempts and every
second while idle. Disabling or deleting a watch removes it from the roster.
An enabled watch absent from the last roster is due immediately. Cadence is
in memory, so a watcher restart makes enabled watches due again.

Only one scheduled search runs per process. Each attempt reloads the
watch and Prowlarr settings through [the shared match service](../features/watches/).
Changes during a search are checked in the commit transaction. Its SQLite
uniqueness constraint also handles overlap with a manual trigger or watcher
restart. The worker cancels an active search on shutdown, with the shared
provider deadline and SQLite wait bounds in force.

`inkpipe.watcher.Notifications.committed` receives the watch and newly
inserted alert rows after the match transaction commits. Empty batches and
failed runs skip the hook. The entry point uses the Telegram sender that the
server uses for manual runs. The hook has no durable delivery queue.

Scheduled runs emit a bounded JSON event to stderr with the outcome, elapsed
time and count of newly committed alerts. The [operations guide](../app/ops/)
describes optional OTLP export for the server and watcher.
