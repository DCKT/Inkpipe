# Inkpipe in Blood

This workspace contains the [migration](../docs/blood-migration.md) experiments.
Use the [legacy app](../README.md) for normal operation. The native server
and watcher entry points still print their process names.
The Wasm module exposes the same shared application name through
`inkpipe_name(out, capacity)`. The return value is the required byte length. It
writes UTF-8 bytes when the host supplies enough space and leaves shorter
buffers untouched.

## Platform checks

| Area | What to exercise |
| --- | --- |
| [HTTP](platform/http/README.md) | Typed JSON, multipart transfer, file responses, live events, sockets and outbound HTTPS |
| [Browser](web/host/README.md) | Browser integration and limits of the unmodified host |
| [SQLite](platform/db/README.md) | Prepared statements, transactions and two native processes sharing one WAL database |
| [Rust KCC](platform/kcc/README.md) | Book conversion, process failure, cancellation and queue recovery |

Use the [synthetic fixtures](fixtures/legacy/README.md) and disposable directories.
These checks do not require a configured Inkpipe account or a running watcher.

## Toolchain and checks

Use [Blood 0.0.25](https://github.com/anomalyco/blood/releases/tag/v0.0.25),
pinned in [workspace.blood](workspace.blood). The Blood distribution supplies
the standard library. The [lockfile](package.lock) pins the HTTP package and
its dependencies. Workspace packages resolve from the checkout.

Install the exact compiler with the versioned upstream installer if it is
missing. Add the installed executable directory to your PATH.

```sh
blood_installer="$(mktemp)"
curl -fsSL https://raw.githubusercontent.com/anomalyco/blood/v0.0.25/tools/install/install.sh \
  -o "$blood_installer"
sh "$blood_installer" --version 0.0.25
rm "$blood_installer"
export PATH="$HOME/.blood/bin:$PATH"
```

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
cargo test --manifest-path vendor/kcc/Cargo.toml --workspace --locked
cargo build --manifest-path vendor/kcc/Cargo.toml --release --locked -p kcc-cli
mkdir -p dist/bin
install -m 755 "${CARGO_TARGET_DIR:-vendor/kcc/target}/release/kcc" dist/bin/kcc-rust
blood --frozen check
blood --frozen build inkpipe.kcc_test_child.main -o dist/kcc-test-child
INKPIPE_KCC_TEST_BINARY="$PWD/dist/bin/kcc-rust" BLOOD_NO_VERDICT_CACHE=1 \
  blood --frozen test
blood --frozen lint

blood --frozen build inkpipe.server.main -o dist/inkpipe-server
blood --frozen build inkpipe.watcher.main -o dist/inkpipe-watcher
test "$(./dist/inkpipe-server)" = 'Inkpipe server'
test "$(./dist/inkpipe-watcher)" = 'Inkpipe watcher'

BLOOD_CC="$WASI_SDK/bin/clang" BLOOD_WASM_LD="$WASI_SDK/bin/wasm-ld" \
  blood --frozen build inkpipe.web --target wasm32-unknown-unknown --emit cdylib \
  -o dist/inkpipe-web.wasm
file dist/inkpipe-web.wasm
```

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

| Path | Owns | Registration |
| --- | --- | --- |
| `workspace.blood`, `package.lock`, and `.github/workflows/blood.yml` at the repository root for CI | Workspace membership, toolchain, dependencies, and CI | Integrator adds members and updates the lockfile. |
| `domain/` | Shared types, validation and contracts | Add pure modules under `inkpipe.domain`. Coordinate shared contract changes with the integrator. |
| `platform/` | HTTP, SQLite, KCC and other platform boundaries | Add an explicit workspace package for each boundary as it lands. Declare host capabilities in that package. |
| `features/` | Feature contracts, handlers, services, UI and feature tests | Add explicit feature packages as they land. Register routes and dependencies through the application entry points. |
| `app/server/` | Native server entry point and application composition | Integrator wires services and route registration here. |
| `web/` | Browser entry point, host and shell | B2 owns `web/host/`. The integrator wires the shell and browser route registration here. |
| `watcher/` | Separate native watcher entry point and scheduler composition | E2 owns scheduler implementation. The integrator wires shared services here. |
| `tests/` | Workspace-level contract and integration tests | Register test dependencies in `tests/package.blood`. Keep module-local tests beside their sources. |
| `fixtures/legacy/` | Captured legacy compatibility evidence | A1 owns its contents. |
