.DEFAULT_GOAL := help

IMAGE_REGISTRY ?= ghcr.io/veyara-os/veyara-os
IMAGE_TAG      ?= 0.1.0-dev
OUTPUT_DIR     ?= output

.PHONY: help check-env validate test-all ui-preview store-serve bridge-build bridge-test bridge-status bridge-doctor bridge-inspect bridge-plan build-container build-iso build-qcow2 run-qemu checksums

help: ## Show available VEYARA OS build and test targets
	@grep -E '^[a-zA-Z0-9_-]+:.*?## ' $(MAKEFILE_LIST) | awk 'BEGIN {FS = ":.*?## "}; {printf "  \033[36m%-18s\033[0m %s\n", $$1, $$2}'

check-env: ## Inspect host prerequisites for container, ISO, and QEMU workflows
	@./infrastructure/build-system/check-env.sh

validate: ## Run repository integrity, config, syntax, and unit validation tests
	@python3 -m unittest discover -s tests/unit -v

bridge-build: ## Compile the native Rust VEYARA Bridge CLI (works on macOS & Linux)
	@cargo build --workspace

bridge-test: ## Run Rust unit tests for VEYARA Bridge (works on macOS & Linux)
	@cargo test --workspace

bridge-status: ## Probe host runtimes using the VEYARA Bridge CLI
	@cargo run -q -p veyara-bridge -- status

bridge-doctor: ## Run VEYARA Bridge local development diagnostics
	@cargo run -q -p veyara-bridge -- doctor

bridge-inspect: ## Inspect an app/binary locally (usage: make bridge-inspect TARGET=/path/to/app)
	@test -n "$(TARGET)" || (echo "Usage: make bridge-inspect TARGET=/path/to/file-or-app"; exit 2)
	@cargo run -q -p veyara-bridge -- inspect "$(TARGET)"

bridge-plan: ## Generate a compatibility & install plan (usage: make bridge-plan TARGET=/path/to/app)
	@test -n "$(TARGET)" || (echo "Usage: make bridge-plan TARGET=/path/to/file-or-app"; exit 2)
	@cargo run -q -p veyara-bridge -- plan "$(TARGET)"

test-all: validate bridge-test ## Run Python repo validation and Rust VEYARA Bridge tests

ui-preview: bridge-build ## Start local interactive VEYARA OS UI preview on http://127.0.0.1:7788
	@python3 desktop/preview/server.py

store-serve: ## Start the Rust VEYARA Store API on http://127.0.0.1:7790
	@cargo run -p veyara-store-api

build-container: ## Build the VEYARA OS bootc container image (Linux x86_64 + podman)
	@IMAGE_REGISTRY=$(IMAGE_REGISTRY) IMAGE_TAG=$(IMAGE_TAG) ./infrastructure/build-system/build-container.sh

build-iso: ## Build a bootable installer ISO using bootc-image-builder (Linux x86_64 + sudo podman)
	@IMAGE_REGISTRY=$(IMAGE_REGISTRY) IMAGE_TAG=$(IMAGE_TAG) OUTPUT_DIR=$(OUTPUT_DIR) ./infrastructure/build-system/build-iso.sh

build-qcow2: ## Build a bootable QCOW2 VM disk image using bootc-image-builder
	@IMAGE_REGISTRY=$(IMAGE_REGISTRY) IMAGE_TAG=$(IMAGE_TAG) OUTPUT_DIR=$(OUTPUT_DIR) ./infrastructure/build-system/build-qcow2.sh

run-qemu: ## Boot the generated ISO or QCOW2 image inside QEMU
	@OUTPUT_DIR=$(OUTPUT_DIR) ./infrastructure/build-system/run-qemu.sh

checksums: ## Generate SHA-256 checksums for built artifacts under output/
	@OUTPUT_DIR=$(OUTPUT_DIR) ./infrastructure/release/generate-checksums.sh
