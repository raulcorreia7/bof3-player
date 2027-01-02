# bof3-player front door: cargo wrapped in the verbs every bof3 project shares. Needs GNU make and cargo.
# Cargo writes to target/; set CARGO_TARGET_DIR to move it. Release binaries are linked (or copied on Windows) into bin/.

SHELL := bash
.SHELLFLAGS := -eu -o pipefail -c
.DELETE_ON_ERROR:
.DEFAULT_GOAL := help

BIN_DIR := bin
RELEASE_DIR := $(abspath $(or $(CARGO_TARGET_DIR),target))/release
# Passed to run-tui and run-gui, e.g. make run-tui ARGS='-i "Breath of Fire III (USA).cue"'.
ARGS ?=
CLI_BINS := bof3player bof3player-tui
GUI_BINS := bof3player-gui
BINS := $(CLI_BINS) $(GUI_BINS)
ifeq ($(OS),Windows_NT)
EXE := .exe
COPY_BIN = cp -f "$(RELEASE_DIR)/$$b$(EXE)" "$(BIN_DIR)/$$b$(EXE)"
else
EXE :=
ifeq ($(origin RUSTFLAGS),undefined)
UNAME_S := $(shell uname -s 2>/dev/null || echo unknown)
ifeq ($(UNAME_S),Linux)
FAST_LD_ARG := $(shell \
	for ld in wild mold lld; do \
		if printf 'int main(void){return 0;}\n' | $${CC:-cc} -x c - -fuse-ld=$$ld -o /dev/null 2>/dev/null; then \
			printf -- '-C link-arg=-fuse-ld=%s' "$$ld"; break; \
		elif [ "$$ld" = wild ] && printf 'int main(void){return 0;}\n' | $${CC:-cc} -x c - --ld-path=wild -o /dev/null 2>/dev/null; then \
			printf -- '-C link-arg=--ld-path=wild'; break; \
		fi; \
	done)
ifneq ($(FAST_LD_ARG),)
ifeq (,$(filter build build-% run-% release,$(MAKECMDGOALS)))
export RUSTFLAGS := $(FAST_LD_ARG) -C split-debuginfo=unpacked
else
export RUSTFLAGS := $(FAST_LD_ARG)
endif
endif
endif
endif
COPY_BIN = ln -sf "$(RELEASE_DIR)/$$b$(EXE)" "$(BIN_DIR)/$$b$(EXE)"
endif
SCCACHE := $(shell command -v sccache 2>/dev/null || true)
ifneq ($(SCCACHE),)
export RUSTC_WRAPPER ?= $(SCCACHE)
endif
JOBS ?= $(BOF3_MAX_JOBS)
ifneq ($(JOBS),)
export CARGO_BUILD_JOBS ?= $(JOBS)
endif
NEXTEST := $(shell command -v cargo-nextest 2>/dev/null || true)
TEST_RUN := $(if $(NEXTEST),cargo nextest run,cargo test)
BLAZE := $(shell command -v blaze 2>/dev/null || true)

.PHONY: help setup doctor dev build build-cli build-gui run-tui run-gui test format format-check lint check-fast check clean distclean need-cargo need-deny

help: ## List the targets (default).
	@echo "bof3-player: the player, its library and the PlayStation crates (cargo)"
	@awk -F':.*## ' '/^[a-z-]+:.*## /{printf "  %-14s %s\n", $$1, $$2}' $(MAKEFILE_LIST)
	@echo "Variables: CHECK=1 (format: verify only), CARGO_TARGET_DIR=<dir> (cargo output), ARGS='...' (run-tui, run-gui)."

need-cargo:
	@command -v cargo >/dev/null 2>&1 || { echo "make: cargo is missing. Install Rust: https://rustup.rs/" >&2; exit 1; }
need-deny: need-cargo
	@command -v cargo-deny >/dev/null 2>&1 || { echo "make: cargo-deny is missing. Run: make setup" >&2; exit 1; }

setup: need-cargo ## Fetch the locked dependencies and install cargo-deny when missing.
	cargo fetch --locked
	@command -v cargo-deny >/dev/null 2>&1 || cargo install cargo-deny --locked

doctor: ## List the host tools the targets need and which are missing.
	@m=0; for t in cargo rustfmt cargo-clippy cargo-deny python3; do \
	  if command -v $$t >/dev/null 2>&1; then printf '  ok       %s\n' $$t; else printf '  MISSING  %s\n' $$t; m=1; fi; done; \
	  [ $$m = 0 ] || { echo "make: install the missing tools (cargo-deny: make setup)" >&2; exit 1; }

dev: need-cargo ## Fast workspace check (blaze check if available, else cargo check).
	$(if $(BLAZE),blaze check,cargo check --workspace --all-features --all-targets --locked)

build: need-cargo ## Build every player interface and place them in bin/.
	cargo build --release --locked -p bof3player-app --bins
	@mkdir -p $(BIN_DIR)
	@for b in $(BINS); do $(COPY_BIN); done

build-cli: need-cargo ## Build bof3player and bof3player-tui and place them in bin/.
	cargo build --release --locked -p bof3player-app --no-default-features --bin bof3player --bin bof3player-tui
	@mkdir -p $(BIN_DIR)
	@for b in $(CLI_BINS); do $(COPY_BIN); done

build-gui: need-cargo ## Build bof3player-gui and place it in bin/.
	cargo build --release --locked -p bof3player-app --bin bof3player-gui
	@mkdir -p $(BIN_DIR)
	@for b in $(GUI_BINS); do $(COPY_BIN); done

run-tui: build-cli ## Build, then run bin/bof3player-tui; pass ARGS='...'.
	$(BIN_DIR)/bof3player-tui$(EXE) $(ARGS)

run-gui: build-gui ## Build, then run bin/bof3player-gui; pass ARGS='...'.
	$(BIN_DIR)/bof3player-gui$(EXE) $(ARGS)

test: need-cargo ## Run the workspace tests with every feature.
	$(TEST_RUN) --workspace --all-features --locked
ifeq ($(NEXTEST),)
else
	cargo test --workspace --all-features --doc --locked
endif

format: need-cargo ## Format with cargo fmt; CHECK=1 only verifies.
	cargo fmt --all $(if $(filter 1,$(CHECK)),--check)

format-check: ## Check formatting with cargo fmt without writing files.
	$(MAKE) format CHECK=1

lint: need-deny ## Run clippy with warnings denied, cargo deny and the repository checks.
	cargo clippy --workspace --all-features --all-targets --locked -- -D warnings
	cargo deny --locked check
	python3 tools/check-layers.py

check-fast: ## Fast gate: format check, workspace check, and layer check.
	$(MAKE) format CHECK=1
	$(MAKE) dev
	python3 tools/check-layers.py

check: ## The full gate: format check, lint and test, and a no-default-features check.
	$(MAKE) format CHECK=1
	$(MAKE) lint
	$(MAKE) test
	cargo check -p psx-formats -p emi -p psx-audio -p bof3player --no-default-features --locked

clean: ## Remove the bin/ entries and the release build.
	@for b in $(BINS); do rm -f "$(BIN_DIR)/$$b$(EXE)"; done
	@rmdir $(BIN_DIR) 2>/dev/null || true
	cargo clean --release

distclean: clean ## Also remove every cargo build output.
	cargo clean
