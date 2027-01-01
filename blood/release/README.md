# Inkpipe Blood prerelease rehearsal

The [Blood Linux artifacts workflow](../../.github/workflows/blood-artifacts.yml)
builds and smoke-tests separate amd64 and arm64 tarballs on native Ubuntu 24.04
runners. Download the matching workflow artifact and its SHA-256 file from a
successful run on the intended commit. These are CI artifacts for rehearsals.
Use a dedicated Ubuntu 24.04 rehearsal host and synthetic data.

The Linux artifacts are built with `BLOOD_CPU=generic`, so they need only the
baseline x86-64 or Armv8-A instruction set. `BUILD.txt` records the setting.
An executable you build without it needs x86-64-v3 (AVX2) on amd64, or
Armv8.2-A with dotprod and LSE on arm64.

## Verify and start

As a prerequisite, install Ubuntu's systemd, libc6, libgcc-s1, libstdc++6,
libsqlite3-0, ca-certificates, curl and openssl. Install sqlite3 for the backup
check. The archive includes the native server, watcher and pinned KCC CLI.
KCC handles RAR in the converter process. `assets/` holds the unmodified
[htmx releases](assets/LICENSES.txt) that update job and conversion status in
place. The server unit points `INKPIPE_ASSET_DIR` at them, and pages still work
without scripts.

`assets/reader.wasm` is the [Wasm reader prototype](../../docs/blood-wasm-ui.md) of
Search and Jobs. It is off unless `/etc/inkpipe/blood.env` sets `INKPIPE_WASM_UI=1`.
If the server cannot use the file, it says so at startup and serves the usual pages.
After switching it off, reload any tab left open on Search or Jobs.

From the directory where you downloaded the tarball and its checksum, set
`archive` to the downloaded filename and verify both checksum files.

```sh
sha256sum --check "$archive.sha256"
tar -xzf "$archive"
bundle="$PWD/${archive%.tar.gz}"
(cd "$bundle" && sha256sum --check SHA256SUMS)
cat "$bundle/BUILD.txt"
"$bundle/bin/kcc-rust" --version
```

Check the target against the host and KCC version against `BUILD.txt`. On the
dedicated rehearsal host, verify ports 3000 and 3001 and the unit and directory
names below are available. Create the service account once and reserve `/data`
as an empty directory for its synthetic data.

```sh
sudo useradd --system --user-group --home-dir /data --shell /usr/sbin/nologin inkpipe-blood
sudo install -d -m 0700 -o inkpipe-blood -g inkpipe-blood /data
sudo install -d -m 0755 /opt/inkpipe-blood/current/bin /opt/inkpipe-blood/current/assets /etc/inkpipe
sudo install -m 0755 "$bundle"/bin/* /opt/inkpipe-blood/current/bin/
sudo install -m 0644 "$bundle"/assets/* /opt/inkpipe-blood/current/assets/
sudo install -m 0644 "$bundle"/systemd/* /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl start inkpipe-blood.target
sudo systemctl status inkpipe-blood-server.service inkpipe-blood-watcher.service inkpipe-blood.socket
curl --noproxy '*' -fsS http://127.0.0.1:3001/openapi.json -o /dev/null
```

The packaged systemd units map host `127.0.0.1:3001` to the app's
`127.0.0.1:3000` using a TCP proxy. The original Host and Origin reach the
server. Open <http://127.0.0.1:3001/convert>, upload the repository's
`blood/fixtures/legacy/synthetic.cbz` and download the resulting KEPUB.
The operator decision for LAN or public access remains pending.

Optional overrides go in `/etc/inkpipe/blood.env` as systemd environment
assignments. `PORT` changes the fixed app port for the server and proxy; keep
it different from 3001. `INKPIPE_DATA_DIR` changes the directory for both
processes. It must be writable by their account and outside `/tmp` and
`/var/tmp`, which are private to each service. Set `OTEL_EXPORTER_OTLP_ENDPOINT` in the same file to send
telemetry from both processes. For rehearsal, leave integrations unconfigured.
Restart the target after a configuration change.

Server startup validates the schema and recovers interrupted work. The server
unit waits for a successful loopback HTTP request before systemd starts the
watcher or exposes port 3001. Stop the target to close the ingress socket and
send SIGTERM to the watcher before the server. Review shutdown status and
logs before changing the data directory.

The rehearsal units have no automatic restart. If the server dies, systemd
closes port 3001 and stops the watcher, and everything stays down for you to
inspect. After reading the journal, recover with:

```sh
sudo systemctl restart inkpipe-blood.target
```

A crashed watcher also stays down, while the server keeps serving; the same
command brings it back. The restart policy for real use is still to be decided
before F4 cutover (the legacy Compose file uses `unless-stopped`).

```sh
sudo systemctl stop inkpipe-blood.target
sudo systemctl is-active inkpipe-blood-server.service inkpipe-blood-watcher.service inkpipe-blood.socket
sudo journalctl -u inkpipe-blood-server.service -u inkpipe-blood-watcher.service --since today
```

Expect all three units to be inactive. Stopping the target can return while a
service still reports `deactivating`; check again before continuing. Check the journal for a clean exit from
both processes. The stop deadline is 30 seconds per process, after which
systemd can kill the service's remaining processes.

## Back up and restore synthetic data

Stop the target and confirm both processes are inactive before taking a backup.
Backups go in a private directory under your home, which persists across
reboots and is outside the data tree. Keep them private: they may contain
provider credentials and notification settings. The archive captures the whole
stopped tree, including any remaining SQLite WAL sidecars and adjacent files.
If `/etc/inkpipe/blood.env` sets `INKPIPE_DATA_DIR`, use that path for
`data_dir`.

```sh
data_dir=/data
backup_dir="$HOME/inkpipe-blood-backups/$(date -u +%Y%m%dT%H%M%SZ)"
(
  set -e
  umask 077
  mkdir -p "$HOME/inkpipe-blood-backups"
  staging=$(mktemp -d "$backup_dir.partial.XXXXXX")
  trap 'rm -rf "$staging"' EXIT
  cd "$staging"
  sudo test -f "$data_dir/inkpipe.db"
  sudo tar -czf - -C "$data_dir" . > data.tar.gz
  sha256sum data.tar.gz > data.tar.gz.sha256
  mv "$staging" "$backup_dir"
  printf 'Backup written to %s\n' "$backup_dir"
)
```

Only a backup that prints `Backup written to` exists; a failed step removes its
partial directory. Restore into a new empty directory while the target remains
stopped. Keep the original data directory intact and use backups from a trusted
source. Set `backup_dir` to the printed backup directory.

```sh
backup_dir="$HOME/inkpipe-blood-backups/TIMESTAMP"
(
  set -e
  cd "$backup_dir"
  sha256sum --check data.tar.gz.sha256
  restored=$(sudo mktemp -d /var/lib/inkpipe-blood-restore.XXXXXX)
  sudo tar -xzf data.tar.gz -C "$restored"
  sudo chown -R inkpipe-blood:inkpipe-blood "$restored"
  sudo chmod 0700 "$restored"
  result=$(sudo -u inkpipe-blood sqlite3 -readonly "$restored/inkpipe.db" \
    'PRAGMA integrity_check; PRAGMA foreign_key_check;')
  printf '%s\n' "$result"
  test "$result" = ok
  printf 'Restored to %s\n' "$restored"
)
```

Expect `ok` and then `Restored to`. Without that last line the restore failed:
do not use the directory. Otherwise set `INKPIPE_DATA_DIR` in
`/etc/inkpipe/blood.env` to the printed restore directory, then start the target
and confirm both services are active and the expected synthetic settings are
present at port 3001.
The archived synthetic fixture check is part of the CI smoke test.
