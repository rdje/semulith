#!/usr/bin/env bash
# scripts/check_spine_pages.sh — shim (GEN-UNTRACK.12 a): the SPINE-PAGES doctrine is
# `cargo xtask check-spine-pages [--self-test]` (xtask/src/check_spine_pages.rs). The spine's two Markdown checks,
# scripts/check_live_doc_currency.sh and scripts/check_table_arity.sh, list their documents from Git's index, and the
# pages the generation steps write are never tracked; this runs both, unmodified, over a scratch index that lists only
# those pages (scripts/index_corpus.py --steps-only '*.md'), and refuses an absent page by name. Exit 0 ok, 1 a page
# breaches one of them, 2 refused. Kept because the project doctrine slot registers this path; a unit test holds it to
# this one command, and the DERIVED-COUNTS arm total counts the module's arms through it.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
exec cargo xtask check-spine-pages "$@"
