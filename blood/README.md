# Inkpipe in Blood

Use the [legacy app](../README.md) for normal operation during the
[migration](../docs/blood-migration.md). The Blood server listens on IPv4
loopback, searches Prowlarr and converts one book at a time. A separate [watcher](watcher/)
checks enabled watches and records alerts in the shared SQLite database.

For the Linux prerelease artifacts, service setup and synthetic backup and
restore, see the [rehearsal runbook](release/README.md).

## Run the development server

After the build below, start the server from `blood/` with a disposable data
directory. Open [Settings](http://127.0.0.1:3000/settings) or
[Book conversion](http://127.0.0.1:3000/convert).

```sh
scratch=$(cd "$(mktemp -d)" && pwd -P)
INKPIPE_DATA_DIR="$scratch/data" PORT=3000 \
  INKPIPE_KCC_BINARY="$PWD/dist/bin/kcc-rust" ./dist/inkpipe-server
```

For live status updates, also set `INKPIPE_ASSET_DIR="$PWD/release/assets"`, the
pinned htmx files that the release ships. See
[book conversion](features/convert/README.md#progress).

Set `PORT=0` to let the OS choose a free port. The server prints the port on
standard output. It writes JSON request and job logs to standard error. Use Ctrl-C to
stop it. Reuse the same directory to check persistence after restarting.
Startup runs the SQLite migrations before opening the listener. Keep this
development database separate from your regular Inkpipe data. The physical
path from `pwd -P` avoids macOS symlinks such as `/var` and `/tmp`.

The [browser shell](web/shell/) uses server-rendered HTML. The standalone
Wasm target exposes the shared application name through
`inkpipe_name(out, capacity)`. The return value is the required byte length. It
writes UTF-8 bytes when the host supplies enough space and leaves shorter
buffers untouched.

## Platform checks

| Area                                          | What to exercise                                                                                          |
| --------------------------------------------- | --------------------------------------------------------------------------------------------------------- |
| [Operations](app/ops/)                        | API documentation, the local development explorer, structured events and optional OTLP for both processes |
| [HTTP](platform/http/README.md)               | Typed JSON, multipart transfer, file responses, live events, sockets and outbound HTTPS                   |
| [Browser](web/host/README.md)                 | Browser integration and limits of the unmodified host                                                     |
| [SQLite](platform/db/README.md)               | Prepared statements, transactions and two native processes sharing one WAL database                       |
| [Storage](platform/store/)                    | Migration history, upgrades and compatibility with legacy databases                                       |
| [Rust KCC](platform/kcc/README.md)            | Book conversion, process failure, cancellation and queue recovery                                         |
| [Book conversion](features/convert/README.md) | Streamed upload, live status, one-time download and cleanup                                               |
| [Discovery](features/discovery/README.md)     | Prowlarr search, Latest and title matching                                                                |
| [Delivery](features/delivery/README.md)       | Copyparty folders, upload and job directories                                                             |
| [Jobs](features/jobs/README.md)               | Persisted jobs, live updates, clearing and startup recovery                                               |

Use the [synthetic fixtures](fixtures/legacy/README.md) and disposable directories.
These checks do not require a configured Inkpipe account or a running watcher.

## Toolchain and checks

Use [Blood 0.0.28](https://github.com/anomalyco/blood/releases/tag/v0.0.28),
pinned in [workspace.blood](workspace.blood). The Blood distribution supplies
the standard library. The [lockfile](package.lock) pins the HTTP package and
its dependencies. Workspace packages resolve from the checkout.

Install the exact compiler with the versioned upstream installer if it is
missing. Add the installed executable directory to your PATH.

```sh
blood_installer="$(mktemp)"
curl -fsSL https://raw.githubusercontent.com/anomalyco/blood/v0.0.28/tools/install/install.sh \
  -o "$blood_installer"
sh "$blood_installer" --version 0.0.28
rm "$blood_installer"
export PATH="$HOME/.blood/bin:$PATH"
```

With a Blood already installed, `blood toolchain install 0.0.28` adds this one beside
it and leaves the default alone. The 0.0.25 launcher follows the
workspace pin inside `blood/`. The 0.0.30 launcher does not, and its commands refuse this
workspace: run `export BLOOD_TOOLCHAIN=0.0.28` first. The Makefile and `tools/gates.sh` do so.

[CI](../.github/workflows/blood.yml) uses Ubuntu 24.04 with native Clang 18.1.3
and verifies the checksum of [WASI SDK 30.0](https://github.com/WebAssembly/wasi-sdk/releases/tag/wasi-sdk-30)
for the browser build (Clang and LLD 21.1.4).
For local builds, install a native Clang and unpack the matching WASI SDK
archive for your host after checking its published SHA-256. Set `WASI_SDK` to
its extracted directory. Apple Clang can build the native targets, while the
Wasm build needs a Clang with the wasm32 backend.

Install the system SQLite development library, `/usr/bin/curl`, OpenSSL 3,
`/usr/bin/unzip`, a C++ compiler and Rust (CI uses 1.93.0). The Rust build
includes RAR support, so no standalone `rar` or `unrar` executable is required.
Run the following from `blood/`. The initial fetch and
Cargo build require network access unless the dependencies are cached.

```sh
blood --version
blood pkg fetch
make kcc
blood --frozen check
blood --frozen build inkpipe.kcc_test_child.main -o dist/kcc-test-child
INKPIPE_KCC_TEST_BINARY="$PWD/dist/bin/kcc-rust" BLOOD_NO_VERDICT_CACHE=1 \
  blood --frozen test
blood --frozen lint

blood --frozen build inkpipe.server.main -o dist/inkpipe-server
blood --frozen build inkpipe.watcher.main -o dist/inkpipe-watcher

BLOOD_CC="$WASI_SDK/bin/clang" BLOOD_WASM_LD="$WASI_SDK/bin/wasm-ld" \
  blood --frozen build inkpipe.web --target wasm32-unknown-unknown --emit cdylib \
  -o dist/inkpipe-web.wasm
file dist/inkpipe-web.wasm
```

### One command

| Command                    | Does                                                                      |
| -------------------------- | ------------------------------------------------------------------------- |
| `make -C blood run`        | Builds and starts the server with a new data directory (`PORT`, 3000)     |
| `make -C blood run-reader` | The same with the [Wasm reader](../docs/blood-wasm-ui.md) on              |
| `make -C blood check`      | `blood check` and `blood lint`                                            |
| `make -C blood test`       | Builds the test child and runs the tests (`FILTER=text` for some of them) |
| `make -C blood gates`      | [`tools/gates.sh`](tools/gates.sh) `full` (`MODE=quick` while working)    |

On macOS `gates` keeps an idle machine awake until it ends, because a pause of a few seconds
fails timed tests. Closing the lid still sleeps the Mac.

Packaging ([release/package.sh](release/package.sh)) needs the Wasm reader built beside the
binaries: `tools/reader-wasm.sh dist/reader.wasm`. It and `run-reader` need a clang with the
wasm32 backend and `wasm-ld`; [tools/wasm-toolchain.sh](tools/wasm-toolchain.sh) says where they
are looked for.

None of them compiles KCC. `tools/smoke-native.sh` and `tools/sqlite-checks.sh` are the
same scripts CI runs.

### Running only some tests

Build `dist/kcc-test-child` first, as above. These work with Blood 0.0.28 from `blood/`:

| Command                                            | Runs                                                      |
| -------------------------------------------------- | --------------------------------------------------------- |
| `blood --frozen test features/convert`             | One package, or one `*_tests.blood` file                  |
| `blood --frozen test -k "cover" -k "upload"`       | Tests whose name contains any of the given texts          |
| `blood --frozen test --failed`                     | The tests that failed last time. Takes no file or package |
| `blood --frozen test --list app/server`            | Nothing: lists the tests that would run                   |
| `BLOOD_NO_VERDICT_CACHE=1 blood test --slowest 10` | Everything, then the ten slowest tests                    |

Blood reuses the verdict of an unchanged test. `--slowest` only times tests that
ran, and final evidence sets `BLOOD_NO_VERDICT_CACHE=1`.

### Keeping builds small

From the repository root, run `make -C blood clean-build` after installing
the converter. This clears only `blood/vendor/kcc/target`. It keeps
`blood/dist/bin/kcc-rust`, the server, the watcher and the sibling KCC
checkout. Reuse those binaries for Blood-only changes. Run `make -C blood kcc`
when the pinned Rust source or toolchain changes. This uses one build
directory and skips debug symbols and incremental files for the Rust tests.

Blood stores compiler caches separately. Inspect their size with
`blood cache prune --max-gb 1 --dry-run` before pruning. This command applies
to the entire selected compiler cache, which can include other projects.

If you already have a compatible Wasm-enabled Clang and `wasm-ld`, pass their
paths as `BLOOD_CC` and `BLOOD_WASM_LD` on the Wasm build only. One verified
macOS combination uses Android NDK Clang 18 and the linker bundled with Rust
1.93.0. For that linker, look under the Rust sysroot at
`lib/rustlib/<rustc host>/bin/gcc-ld/wasm-ld`.

Run the legacy checks from the repository root with its Bun dependencies
installed.

```sh
export INKPIPE_DATA_DIR="$(mktemp -d)"
bun run test
bun run typecheck
```

## Module ownership

| Path                                                                                               | Owns                                                          | Registration                                                                                                       |
| -------------------------------------------------------------------------------------------------- | ------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------ |
| `workspace.blood`, `package.lock`, and `.github/workflows/blood.yml` at the repository root for CI | Workspace membership, toolchain, dependencies, and CI         | Integrator adds members and updates the lockfile.                                                                  |
| `domain/`                                                                                          | Shared types, validation and contracts                        | Add pure modules under `inkpipe.domain`. Coordinate shared contract changes with the integrator.                   |
| `platform/`                                                                                        | HTTP, SQLite, KCC and other platform boundaries               | Add an explicit workspace package for each boundary as it lands. Declare host capabilities in that package.        |
| `features/`                                                                                        | Feature contracts, handlers, services, UI and feature tests   | Add explicit feature packages as they land. Register routes and dependencies through the application entry points. |
| `app/ops/`                                                                                         | Operational HTTP routes and telemetry                         | Composition belongs to the native entry points.                                                                    |
| `app/server/`                                                                                      | Native server entry point and application composition         | Integrator wires services and route registration here.                                                             |
| `web/`                                                                                             | Browser entry point, host and shell                           | B2 owns `web/host/`. The integrator wires the shell and browser route registration here.                           |
| `watcher/`                                                                                         | Separate native watcher entry point and scheduler composition | E2 owns scheduler implementation. The integrator wires shared services here.                                       |
| `tests/`                                                                                           | Workspace-level contract and integration tests                | Register test dependencies in `tests/package.blood`. Keep module-local tests beside their sources.                 |
| `fixtures/legacy/`                                                                                 | Captured legacy compatibility evidence                        | A1 owns its contents.                                                                                              |
