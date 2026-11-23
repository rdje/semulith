#!/usr/bin/env bash
# scripts/check_generated_untracked.sh — shim (GEN-UNTRACK.2): the GENERATED-UNTRACKED doctrine is
# `cargo xtask check-generated-untracked [--self-test]` (xtask/src/check_generated_untracked.rs). No generated
# artifact is tracked: the index holds no path the repository's own .gitignore files ignore, forced additions
# included, unless a row of doctrine/generated_repair_ledger.tsv owns it within its count, and that ledger only
# shrinks (decision_generated-artifacts-are-never-tracked). Exit 0 ok, 1 a breach, 2 refused. Kept because the
# project doctrine slot registers this path; a unit test holds it to this one command, and the DERIVED-COUNTS
# arm total counts the module's arms through it.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
exec cargo xtask check-generated-untracked "$@"
