.PHONY: build release install clean run test

# Default target
all: build

# Development build
build:
	cargo build

# Release build (optimized, small binary)
release:
	cargo build --release

# Install to /usr/local/bin
install: release
	cp target/release/portmon /usr/local/bin/

# Clean build artifacts
clean:
	cargo clean

# Run in development mode
run:
	cargo run

# Run with process analysis
run-p:
	cargo run -- -p

# Run one-shot mode
run-once:
	cargo run -- -1

# Check binary size
size: release
	ls -lh target/release/portmon

# Help
help:
	@echo "Available targets:"
	@echo "  build    - Build debug version"
	@echo "  release  - Build release version (optimized)"
	@echo "  install  - Install to /usr/local/bin"
	@echo "  clean    - Clean build artifacts"
	@echo "  run      - Run debug version"
	@echo "  run-p    - Run with process analysis"
	@echo "  run-once - Run one-shot mode"
	@echo "  size     - Show release binary size"
