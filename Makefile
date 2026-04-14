.PHONY: build test test-verbose fmt fmt-check clippy check doc clean audit help

## build: Compile the crate and all tests
build:
	cargo build --all-targets

## test: Run the full test suite
test:
	cargo test --all-features

## test-verbose: Run tests with stdout/stderr captured
test-verbose:
	cargo test --all-features -- --nocapture

## fmt: Format code with rustfmt
fmt:
	cargo fmt --all

## fmt-check: Verify formatting without modifying files
fmt-check:
	cargo fmt --all -- --check

## clippy: Run clippy lints with warnings as errors
clippy:
	cargo clippy --all-targets --all-features -- -D warnings

## check: Run fmt-check, clippy, build, test (pre-commit gate)
check: fmt-check clippy build test

## doc: Build and open rustdoc in the browser
doc:
	cargo doc --no-deps --open

## doc-check: Build rustdoc with warnings as errors
doc-check:
	RUSTDOCFLAGS="-D warnings" cargo doc --no-deps

## audit: Run cargo audit for vulnerability scanning
audit:
	cargo audit

## clean: Remove target directory and build artifacts
clean:
	cargo clean

## help: Show available targets
help:
	@echo "Available targets:"
	@sed -n 's/^##//p' $(MAKEFILE_LIST) | column -t -s ':' | sed -e 's/^/ /'
