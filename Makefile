# claude-companion — local OpenAI-compatible proxy for free LLM providers
# Common tasks: make help

CARGO ?= cargo
FT ?= $(CARGO) run --release -p claude-companion-cli --
PORT ?= 8787

.PHONY: help build release run serve models keys providers setup doctor \
        test lint fmt fmt-check clippy install clean

help: ## Show this help
	@grep -E '^[a-zA-Z_-]+:.*?## ' $(MAKEFILE_LIST) | \
	  awk 'BEGIN {FS = ":.*?## "}; {printf "  %-12s %s\n", $$1, $$2}'

build: ## Debug build (workspace)
	$(CARGO) build

release: ## Release build of the claude-companion CLI
	$(CARGO) build --release -p claude-companion-cli

run: release ## Run claude-companion: make run -- models
	./target/release/claude-companion $(ARGS)

serve: release ## Start the local proxy on :$(PORT)
	./target/release/claude-companion serve --port $(PORT)

models: release ## List catalog models (make models ARGS="--refresh")
	./target/release/claude-companion models $(ARGS)

keys: release ## Manage keys (make keys ARGS="list")
	./target/release/claude-companion keys $(ARGS)

providers: release ## List supported providers
	./target/release/claude-companion providers

setup: release ## Configure an agent (make setup ARGS="--agent claude-code --model <id>")
	./target/release/claude-companion setup $(ARGS)

doctor: release ## Check local setup
	./target/release/claude-companion doctor

test: ## Run workspace tests
	$(CARGO) test --workspace

lint: clippy ## Alias for clippy

clippy: ## Clippy with warnings denied
	$(CARGO) clippy --workspace --all-targets -- -D warnings

fmt: ## Format all Rust code
	$(CARGO) fmt

fmt-check: ## Verify formatting (CI check)
	$(CARGO) fmt --check

install: release ## Install claude-companion to ~/.local/bin
	cp target/release/claude-companion $${HOME}/.local/bin/claude-companion

clean: ## Remove build outputs
	$(CARGO) clean
