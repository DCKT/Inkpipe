# Rust KCC runner

B4 provides the native `inkpipe.kcc` package for the manual conversion and download
pipeline. Both callers use handles to one bounded queue and one worker. The server
provides the absolute executable path, a private output root and a timeout at startup.
Requests contain a correlation ID, an absolute path to a staged regular file and
typed options. The worker processes one request at a time and creates a separate
private output directory for each run.

## Build and verify

The [vendored Cargo workspace](../../vendor/kcc/) is a Git archive of the sibling
`../kcc` checkout at `785c992d2ac32bd581e1d2e6c72bf36b0149c95c`.
Build using the committed Cargo lockfile. Run these commands from `blood/` with
Blood 0.0.25, Rust 1.93.0, a native C++ toolchain and `/usr/bin/unzip` for the
integration assertions. Building uses the Cargo registry or an existing Cargo cache.

```sh
export CARGO_TARGET_DIR="$(mktemp -d)"
blood pkg fetch
cargo test --manifest-path vendor/kcc/Cargo.toml --workspace --locked
cargo build --manifest-path vendor/kcc/Cargo.toml --release --locked -p kcc-cli
mkdir -p dist/bin
install -m 755 "$CARGO_TARGET_DIR/release/kcc" dist/bin/kcc-rust
file dist/bin/kcc-rust
shasum -a 256 dist/bin/kcc-rust

blood --frozen check
blood --frozen build inkpipe.kcc_test_child.main -o dist/kcc-test-child
INKPIPE_KCC_TEST_BINARY="$PWD/dist/bin/kcc-rust" BLOOD_NO_VERDICT_CACHE=1 \
  blood --frozen test inkpipe.kcc
blood --frozen lint
```

Build `dist/kcc-test-child` before running the native process tests. The Blood
test child supplies malformed output, pipe traffic and a sleeping process. Set
`INKPIPE_KCC_TEST_BINARY` explicitly to exercise the real-converter case. Use the same
commands in native Linux CI. Package `bin/kcc-rust` for the server's target and
record its target triple and checksum with the artifact. Include `libstdc++6` in the
Linux runtime and verify dynamic dependencies with `ldd`. Cargo builds the vendored
CLI's UnRAR C++ dependency into the converter through `unrar_sys`. RAR support uses
the resulting library code in the KCC process.

The integrated `aarch64-apple-darwin` release build has SHA-256
`271905ad10c58dbbdf62ae8b7a9ad97ba9d214065cd1d1f34533105accf2ae83`.
This identifies one artifact. Separate builds of the same source have produced
different checksums. CI verifies the source tree and records each build's digest.
`otool -L` reports `libc++.1.dylib`, `libSystem.B.dylib` and `libiconv.2.dylib`.
Rebuild on each target and record the produced checksum. Linux packaging has yet to
be exercised for this snapshot in Blood CI.

For an upstream update, create a fresh archive in an empty temporary directory from
the Inkpipe root. Compare it with `blood/vendor/kcc/`, replace that snapshot as a
unit, record the new SHA and rerun the Rust and Blood commands above. Keep build
products outside the snapshot.

```sh
kcc_revision=785c992d2ac32bd581e1d2e6c72bf36b0149c95c
kcc_snapshot="$(mktemp -d)"
git -C ../kcc archive "$kcc_revision" | tar -xf - -C "$kcc_snapshot"
diff -r blood/vendor/kcc "$kcc_snapshot"
```

## Options and output

- Fresh settings use `kobo-libra-colour`. The profile parser accepts the IDs and
  case-insensitive aliases in the pinned CLI. Legacy `KoBO` requires a new
  selection. Settings can round-trip their original strings before validation.
- `Auto` and `EPUB` produce `.kepub.epub` by default. `noKepub` selects plain
  EPUB. Explicit CBZ takes precedence and uses MIME `application/vnd.comicbook+zip`.
  Both EPUB variants use `application/epub+zip`.
- Cropping `0` disables cropping. Modes `1` and `2` both enable the same
  algorithm. `eraseRainbow` maps to the Rust rainbow filter toggle. KCC fixes
  right-to-left reading and fits pages to the device profile. Legacy gamma,
  cropping power, splitter, batch splitting, target size, custom dimensions
  and other Python-only controls need a compatibility explanation in C4.
- The runner passes CBZ, ZIP, CBR and RAR archives to the CLI. The converter
  detects ZIP and RAR by signature. The runner rejects PDF extensions and
  staged files beginning with the PDF signature.

The worker launches one direct process per book using `--json --jobs 1`.
It polls both output pipes and retains at most 1 MiB of stdout and 16 KiB of raw
stderr. The callback receives `.Started` and transient stderr byte chunks. Keep
the callback quick so the worker can drain the pipes. Each request yields one
completion with counts, warnings and diagnostics on success. A success needs
exit code zero, a single matching JSON result, a reported archive inside the
job directory and a nonempty ZIP central directory with consistent bounds and signature. KCC publishes the final archive by
renaming its temporary output. The tests also check archive CRCs and EPUB structure.

A timeout or shutdown terminates and reaps the process group. Failures remove
the job directory. Shutdown rejects new submissions and drains queued requests
as `.Shutdown` completions. Close each queue handle and close the worker after it
returns `.None`. After a successful completion the caller owns the job directory
and must remove it after serving or uploading the book. Intake owns cleanup of
the original staged archive.

KCC's terminal progress renderer stays quiet on a captured stderr pipe during
a successful conversion. B4 exposes process start, stderr when emitted and
terminal completion counts. Per-page live progress needs another converter
interface before the first-book milestone can claim it. The CLI loads each
book's pages into memory and runs page work in parallel. C5 and D5 still need to
set intake size limits, queue capacity and the per-job timeout for deployment.

## Fixtures

`three-pages.cbz` is a synthetic ZIP with two solid 24×32 grayscale PNGs and
one deliberately invalid PNG named `2.png`. Entries are stored in the order
`10.png`, `2.png`, `1.png`. It proves one skipped page, two surviving pages
and readable EPUB output. The upstream Rust tests independently verify natural
page ordering by decoding and comparing page tones.

`mislabeled.cbz` is a synthetic RAR with one 120×160 PNG named `1.png`. Its 759-byte payload at byte offset 57 is
identical to `001.png` in the [legacy synthetic CBZ](../../fixtures/legacy/synthetic.cbz).
The Blood test converts it through the same executable and validates the returned
one-page CBZ. The two fixtures were created in the initial B4 worktree. Fixture SHA-256 values are recorded below.

| Fixture | SHA-256 |
| --- | --- |
| `three-pages.cbz` | `020a135947b2dd61cea901b8586b77881f5569fa2706a99c822d3ee20fde3079` |
| `mislabeled.cbz` | `e90016205b116dc40883018052f03c0ecbf200d1eb29eb6c6d417bc74f69676b` |
