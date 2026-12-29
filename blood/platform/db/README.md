# System SQLite boundary

`inkpipe.db` links the host's `libsqlite3` from a 64-bit native build. On Ubuntu,
install `libsqlite3-dev` to provide the linker library. On macOS, use the
SQLite library in the Apple SDK. The browser has no dependency on this package.

Each process opens its own `Connection`, applies its busy timeout, and enables
WAL and full synchronous commits with `enable_wal`. Use `with_statement` to
bind values and scope statement lifetime. Use `transaction(.Immediate)` for
writes and `transaction(.Deferred)` for read snapshots. Keep the transaction
callback synchronous and leave transaction control to `transaction`. SQLite
reports lock contention through `SqliteFailure.is_locked`; the caller decides
whether and when to retry.

`Connection.open` creates a missing database with the umask's mode and is for
probes and test setup. A running application uses `Connection.open_existing`.

## Run the native probe

From `blood/`, with Blood 0.0.25 and Bun installed, run the probe against a new
file in a temporary directory. The Blood probe checks a reader snapshot across
a second process's commit, read access while a writer holds its lock, and the
competing writer's busy result. It checks that uncommitted frames reached the
WAL before force-killing the child. It then verifies integrity and confirms that
a new write can commit. Bun's SQLite reopens the same file afterward.

```sh
(
  set -eu
  scratch=$(mktemp -d)
  trap 'rm -rf "$scratch"' EXIT
  blood --frozen build inkpipe.db.probe.main -o "$scratch/probe"
  "$scratch/probe" "$scratch/inkpipe.db"
  INKPIPE_PROBE_DB="$scratch/inkpipe.db" bun -e '
    import { Database } from "bun:sqlite"
    const db = new Database(process.env.INKPIPE_PROBE_DB, { readonly: true })
    const result = [
      db.query("PRAGMA integrity_check").values(),
      db.query("PRAGMA journal_mode").values(),
      db.query("SELECT id, note FROM b3_probe ORDER BY id").values(),
    ]
    db.close()
    console.log(JSON.stringify(result))
  '
)
```

Expect `SQLite WAL and recovery probe passed` followed by
`[[["ok"]],[["wal"]],[[1,"initial"],[2,"committed by child"],[3,"committed after interrupt"]]]`.
