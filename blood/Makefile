# Keep the converter's build tree inside this checkout, even with a shared
# CARGO_TARGET_DIR in the caller's environment. Keep installed binaries in dist.
override CARGO_BUILD_BUILD_DIR := $(CURDIR)/vendor/kcc/target
export CARGO_BUILD_BUILD_DIR
.PHONY: kcc clean-build check-output

kcc: check-output
	CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 cargo test --manifest-path vendor/kcc/Cargo.toml --target-dir vendor/kcc/target --workspace --locked
	cargo build --manifest-path vendor/kcc/Cargo.toml --target-dir vendor/kcc/target --release --locked -p kcc-cli
	mkdir -p dist/bin
	install -m 755 vendor/kcc/target/release/kcc dist/bin/kcc-rust

clean-build: check-output
	cargo clean --manifest-path vendor/kcc/Cargo.toml --target-dir vendor/kcc/target --offline

check-output:
	@test ! -L vendor && test ! -L vendor/kcc && test ! -L vendor/kcc/target || { echo "Refusing a linked build directory" >&2; exit 1; }
