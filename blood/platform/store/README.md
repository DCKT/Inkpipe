# SQLite store

`inkpipe.store.migrate(mut db)` takes an `inkpipe.db.Connection` opened on the
existing `inkpipe.db` within the configured data directory. One process owns
startup migration. The server and watcher wait until it succeeds before serving
requests or running scheduled work.

The migrator accepts an empty database or a recognized prefix of the legacy
`effect_sql_migrations` ledger. The schema must match that prefix, including
defaults, auto-increment, the alert foreign key and scoped GUID uniqueness.
Foreign keys are enabled on the migrated connection. Unknown schemas and
inconsistent, malformed or future ledger entries fail before the upgrade writes
anything. The compatibility bootstrap excludes the historical drops in 0001.
Pending updates share one SQLite transaction. Existing rows, timestamps and
`sqlite_sequence` stay in place.

## Rehearsal on a disposable copy

From the repository root, create a scratch directory with `mktemp -d` under
`/tmp`. For an empty rehearsal, create an empty `inkpipe.db` file in it. For a
legacy rehearsal, use SQLite's backup command on a synthetic fixture created by
the legacy application and name the resulting scratch file `inkpipe.db`. The
probe takes an explicit disposable path and runs the migration twice.

```sh
scratch=$(mktemp -d /tmp/inkpipe-store.XXXXXX)
sqlite3 "$legacy_fixture" ".backup '$scratch/inkpipe.db'"
cd blood
blood test ./platform/store
blood build ./platform/store/probe -o "$scratch/store-probe"
"$scratch/store-probe" --disposable "$scratch/inkpipe.db"
sqlite3 "$scratch/inkpipe.db" 'PRAGMA integrity_check; PRAGMA journal_mode; SELECT migration_id, name FROM effect_sql_migrations ORDER BY migration_id;'
```

The test suite loads the A1 persistence fixture, exercises every legacy prefix
through 0007, and injects a SQLite full error after the first pending migration
to verify rollback and retry. The tests use temporary directories.
