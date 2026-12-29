# SQLite store

`inkpipe.store.migrate(mut db)` takes an `inkpipe.db.Connection` opened on the
existing `inkpipe.db` within the configured data directory. The native server
owns migration and finishes before opening its listener. The future watcher
must wait for migration to finish before scheduling work. Other connections use
`inkpipe.store.prepare_current(mut db)` to check the schema and enable foreign
keys and WAL before using the repositories.

The migrator accepts an empty database or a recognized prefix of the legacy
`effect_sql_migrations` ledger. The schema must match that prefix, including
defaults, auto-increment, the alert foreign key and scoped GUID uniqueness.
A schema with additional tables, indexes or triggers requires review. Unknown
schemas and inconsistent, malformed or future ledger entries fail validation
before the migration writes. Pending updates share one SQLite transaction.
Existing rows, timestamps and `sqlite_sequence` stay in place. The compatibility
bootstrap initializes the new settings row with the Rust engine and
`kobo-libra-colour` profile while keeping the legacy schema and defaults.

The repositories use the shared `AppConfig`, `JobId`, `WatchId` and `AlertId`
types. Use `update_config` for section edits so the read and write occur under
the same lock. Job and watch updates accept patches. Alert insertion returns
the ID and an `inserted` flag so only the inserting process can dispatch a
notification. Repository queries use SQLite JSON functions and `RETURNING`.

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

On a fresh scratch copy, use `--write-disposable` to run the migration twice
and write a synthetic general setting, completed job, watch and alert through
the Blood repositories. Inspect the result with legacy Bun SQLite.

```sh
"$scratch/store-probe" --write-disposable "$scratch/inkpipe.db"
INKPIPE_REHEARSAL_DB="$scratch/inkpipe.db" bun -e '
  import { Database } from "bun:sqlite"
  const db = new Database(process.env.INKPIPE_REHEARSAL_DB, { readonly: true })
  console.log(db.query("SELECT public_url FROM general_config WHERE id = 1").get())
  console.log(db.query("SELECT stage, progress FROM jobs WHERE title = ?").get("Blood fixture job"))
  console.log(db.query("SELECT filter_groups, subfolder FROM watches WHERE name = ?").get("Blood fixture watch"))
  console.log(db.query("SELECT watch_id, download_url FROM watch_alerts WHERE guid = ?").get("blood-fixture"))
'
```

The test suite loads the A1 persistence fixture, exercises every legacy prefix
through 0007, and injects a SQLite full error after the first pending migration
to verify rollback and retry. The tests use temporary directories.
