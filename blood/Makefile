# Keep the converter's build tree inside this checkout, even with a shared
# CARGO_TARGET_DIR in the caller's environment. Keep installed binaries in dist.
override CARGO_BUILD_BUILD_DIR := $(CURDIR)/vendor/kcc/target
export CARGO_BUILD_BUILD_DIR
# Not every Blood launcher follows the workspace pin, so select the toolchain by name.
BLOOD_TOOLCHAIN ?= 0.0.28
export BLOOD_TOOLCHAIN
.PHONY: kcc clean-build check-output run run-reader check test gates

PORT ?= 3000
MODE ?= full
KCC_BINARY = $(CURDIR)/dist/bin/kcc-rust

kcc: check-output
	CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 cargo test --manifest-path vendor/kcc/Cargo.toml --target-dir vendor/kcc/target --workspace --locked
	cargo build --manifest-path vendor/kcc/Cargo.toml --target-dir vendor/kcc/target --release --locked -p kcc-cli
	mkdir -p dist/bin
	install -m 755 vendor/kcc/target/release/kcc dist/bin/kcc-rust

clean-build: check-output
	cargo clean --manifest-path vendor/kcc/Cargo.toml --target-dir vendor/kcc/target --offline

check-output:
	@test ! -L vendor && test ! -L vendor/kcc && test ! -L vendor/kcc/target || { echo "Refusing a linked build directory" >&2; exit 1; }

# Build and start the server on loopback with a new, disposable data directory.
run:
	@test -x "$(KCC_BINARY)" || { echo "Missing $(KCC_BINARY): run make -C blood kcc" >&2; exit 1; }
	blood --frozen build inkpipe.server.main -o dist/inkpipe-server
	@scratch=$$(cd "$$(mktemp -d)" && pwd -P) && echo "Data directory: $$scratch/data" && \
		INKPIPE_DATA_DIR="$$scratch/data" PORT="$(PORT)" INKPIPE_KCC_BINARY="$(KCC_BINARY)" \
		INKPIPE_ASSET_DIR="$(CURDIR)/release/assets" ./dist/inkpipe-server

# The same with the Wasm reader on. WASM_CC is a clang with the wasm32 backend, WASM_LD is wasm-ld.
run-reader:
	@test -x "$(KCC_BINARY)" || { echo "Missing $(KCC_BINARY): run make -C blood kcc" >&2; exit 1; }
	@test -n "$(WASM_CC)" -a -n "$(WASM_LD)" || { echo "Set WASM_CC and WASM_LD" >&2; exit 1; }
	blood --frozen build inkpipe.server.main -o dist/inkpipe-server
	@scratch=$$(cd "$$(mktemp -d)" && pwd -P) && echo "Data directory: $$scratch/data" && \
		mkdir "$$scratch/assets" && cp release/assets/* "$$scratch/assets/" && \
		BLOOD_CC="$(WASM_CC)" BLOOD_WASM_LD="$(WASM_LD)" tools/reader-wasm.sh "$$scratch/assets/reader.wasm" && \
		INKPIPE_DATA_DIR="$$scratch/data" PORT="$(PORT)" INKPIPE_KCC_BINARY="$(KCC_BINARY)" \
		INKPIPE_ASSET_DIR="$$scratch/assets" INKPIPE_WASM_UI=1 ./dist/inkpipe-server

check:
	blood --frozen check
	blood --frozen lint

# make -C blood test FILTER=cover
test:
	blood --frozen build inkpipe.kcc_test_child.main -o dist/kcc-test-child
	INKPIPE_KCC_TEST_BINARY="$(KCC_BINARY)" blood --frozen test $(if $(FILTER),-k "$(FILTER)")

# make -C blood gates [MODE=quick|full]
gates:
	tools/gates.sh $(MODE)
