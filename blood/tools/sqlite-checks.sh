#!/usr/bin/env bash
# Usage: sqlite-checks.sh recovery|ledger. Builds the probe and runs it on a disposable database.
set -eo pipefail
cd "$(dirname "$0")/.."
case "${1:-}" in
  recovery) scratch=$(mktemp -d) ;;
  ledger) scratch=$(mktemp -d /tmp/inkpipe-store.XXXXXX) ;;
  *) echo 'Usage: sqlite-checks.sh recovery|ledger' >&2; exit 2 ;;
esac
trap 'rm -rf "$scratch"' EXIT

case $1 in
  recovery)
    blood --frozen build inkpipe.db.probe.main -o "$scratch/probe"
    "$scratch/probe" "$scratch/inkpipe.db"
    sqlite3 -readonly "$scratch/inkpipe.db" \
      'PRAGMA integrity_check; PRAGMA journal_mode; SELECT id, note FROM b3_probe ORDER BY id;' \
      > "$scratch/rows"
    printf '%s\n' ok wal '1|initial' '2|committed by child' '3|committed after interrupt' \
      | diff -u - "$scratch/rows"
    ;;
  ledger)
    db="$scratch/inkpipe.db"
    touch "$db"
    blood --frozen build inkpipe.store.probe.main -o "$scratch/migrate"
    "$scratch/migrate" --disposable "$db"
    sqlite3 -readonly "$db" \
      'PRAGMA integrity_check; PRAGMA journal_mode; PRAGMA foreign_key_check;
       SELECT migration_id, name FROM effect_sql_migrations ORDER BY migration_id;' \
      > "$scratch/actual"
    {
      printf '%s\n' ok wal
      jq -r '.migrations[] | "\(.migration_id)|\(.name)"' fixtures/legacy/persistence.json
    } > "$scratch/expected"
    diff -u "$scratch/expected" "$scratch/actual"
    test "$(sqlite3 -readonly "$db" 'SELECT profile, engine FROM kcc_config WHERE id = 1')" \
      = 'kobo-libra-colour|kcc-rust'
    ;;
esac
echo "SQLite $1 check passed"
