# Makefile — standard commands. `make gate` = doctrines + synthetic handoff tests; `make check` = Rust.
SHELL := /usr/bin/env bash

.PHONY: help vendor gate check ci fmt clippy test refs sources generated book bench smoke-bench hooks bootstrap update-scaffold

help:
	@echo "make vendor          - populate the on-volume dependency store (.app-data/vendor; .cargo/config.toml)"
	@echo "make gate            - doctrines + synthetic handoff regressions"
	@echo "make check           - cargo fmt --check + clippy (deny warnings) + test"
	@echo "make fmt             - cargo fmt --all"
	@echo "make clippy          - cargo clippy --all-targets -- -D warnings"
	@echo "make test            - cargo test --all"
	@echo "make refs            - acquire the opcode tables the definition fragments come from (network, once; fetch_references.sh --encoding-only)"
	@echo "make sources         - write the generated files builds, tests and books read, when missing or stale (scripts/regenerate_sources.py)"
	@echo "make generated       - write every generated file: the sources (crates, boards), then the pages (index, materials, reports, map)"
	@echo "make book            - build the mdBook (the project book and every model book), after make generated"
	@echo "make ci              - the NAMED full local suite (runs at the pre-push boundary): refs + check + gate + bench + smoke-bench + book"
	@echo "make bench           - build the browser bench's wasm module (scripts/build_bench.sh)"
	@echo "make smoke-bench     - verify the bench engine headlessly (scripts/smoke_bench.js)"
	@echo "make hooks           - install the git hooks (core.hooksPath=.githooks)"
	@echo "make bootstrap       - first-time project bootstrap"
	@echo "make update-scaffold - pull the latest bedrock spine (set URL=<bedrock-repo>)"

# make vendor — the on-volume dependency store. `.cargo/config.toml` routes EVERY cargo run
# in this repository to .app-data/vendor (session §13; P4-SYSTEM.7 slice c4 part 1): never the
# shared user-home cache. Idempotent — re-vendors only when the directory is missing or
# Cargo.lock changed; any download lands in the on-volume CARGO_HOME. `cargo vendor` ignores
# [source] configuration by default, so it can populate a missing directory.
vendor:
	@if [ ! -d .app-data/vendor ] || [ Cargo.lock -nt .app-data/vendor.stamp ]; then \
	  out="$$(CARGO_HOME="$(CURDIR)/.app-data/cargo-home" cargo vendor --locked .app-data/vendor 2>&1)" \
	    || { printf '%s\n' "$$out" >&2; exit 1; }; \
	  touch .app-data/vendor.stamp && echo "vendor: .app-data/vendor populated from Cargo.lock"; \
	fi

gate: vendor sources
	scripts/check_doctrines.sh
	python3 scripts/probe_handoff_census.py
	python3 -O scripts/probe_handoff_census.py

check: vendor sources
	cargo fmt --all -- --check
	cargo clippy --all-targets --all-features -- -D warnings
	cargo test --all

fmt:
	cargo fmt --all

clippy: vendor sources
	cargo clippy --all-targets --all-features -- -D warnings

test: vendor sources
	cargo test --all

# GEN-UNTRACK.7 b: the opcode tables the definition fragments are generated from, fetched from one pinned upstream
# commit into target/refs/riscv-opcodes and checked against each RISC-V profile's ledger. A table already present is only
# re-checked, never re-fetched, so after the first run this needs no network. `make sources` refuses without them.
refs:
	bash scripts/fetch_references.sh --encoding-only rv64i-lab-v0
	bash scripts/fetch_references.sh --encoding-only rv64gc-lab-v0
	bash scripts/fetch_references.sh --encoding-only e31-lab-v0
	bash scripts/fetch_references.sh --encoding-only hazard3-lab-v0

# GEN-UNTRACK.5, .6, .7: first the definition fragments, from the tables `make refs` acquires; then the generated files
# the crates compile or read (untracked since .5 slice e2), then each board's artifacts and platform export, which an
# xtask test and the unit books read (scripts/regenerate_sources.py --list names each). A file is rewritten only when
# missing or stale, so cargo rebuilds nothing after a run that changed nothing; every target that compiles or judges the
# crates depends on it. A bare `cargo build` on a checkout without the crates' files stops at their build scripts, which
# name this step.
sources:
	python3 -B scripts/regenerate_sources.py

# GEN-UNTRACK.4: every generated page the repository is to stop tracking, written by its own generator in the order
# the pages read one another (scripts/regenerate_pages.py --list names each). A fresh clone runs, in this order:
# `make refs`, `make sources` (the definition fragments the cases' assembler reads through the profile's encoding),
# `python3 -B scripts/selections.py --profile rv64gc-lab-v0 --requirement REQ-D-ABI --regenerate` (REQ-D-ABI's three
# objects, by the pinned clang, each equal to its pin; exit 3 where that clang is absent: the record vouches, GEN-UNTRACK.8 b),
# `python3 -B scripts/regenerate_excerpts.py --acquire` (the retained excerpts the cases read, GEN-UNTRACK.7),
# `python3 -B scripts/case_outcome.py --regenerate`, then this target.
generated: sources
	python3 -B scripts/regenerate_pages.py

book: generated
	mdbook build docs/book
	@# RUSTDOC.2: the API reference is rustdoc, built with the book into its (untracked) output. XTASK.23: from an
	@# empty output, as API-DOCS documents: rustdoc's shared search index keeps what a re-documentation replaces.
	cargo clean --doc --offline
	cargo doc --workspace --no-deps --offline
	rm -rf docs/book/book/api && cp -R target/doc docs/book/book/api
	@for b in docs/models/*/book.toml; do mdbook build "$$(dirname "$$b")" || exit 1; done

# make ci — the NAMED full local suite (PUSH-DISCIPLINE.2), run by the pre-push hook before
# any push. Membership, named not implied:
#   refs         the opcode tables against their pins and each RISC-V unit (the first step of every hosted job)
#   check        cargo fmt --check + clippy -D warnings + all tests     (CI's rust.yml)
#   gate         every doctrine, incl. the wasm build and all self-tests (CI's doctrines.yml)
#   bench        build the browser bench's wasm module
#   smoke-bench  run the bench engine headlessly over the pinned guests
#   book         build the project book and every model book
# This MATCHES the server-side workflows (refs + check + gate) and consciously EXCEEDS them (bench,
# smoke-bench, book). The live three-way smoke (scripts/run_semulith_smoke.py) is NOT in it:
# it needs the untracked, network-acquired reference binaries under target/refs/ — the same
# not-a-commit-gate standing it already has.
ci: refs check gate bench smoke-bench book
	@echo "ci: all legs green (refs, check, gate, bench, smoke-bench, book)"

bench: vendor sources
	scripts/build_bench.sh

smoke-bench:
	node scripts/smoke_bench.js

hooks:
	git config core.hooksPath .githooks
	@echo "git hooks activated (core.hooksPath=.githooks)"

bootstrap:
	scripts/bootstrap.sh

update-scaffold:
	scripts/update_scaffold.sh $(URL)
