#!/usr/bin/env bash
# RUST-001: which parts of the search index grow? The same throwaway crate as repro.sh (50 documented functions),
# re-documented unchanged <runs> times; after runs 0, 1, 5 and 10, the total bytes under each top-level entry of
# target/doc/search.index/ (root.js, each per-column directory, and the content-hashed tree shards summed as "*.js").
# usage:  bash columns.sh <toolchain> <runs> <scratch directory>   e.g.  bash columns.sh 1.99.1 10 /some/scratch
set -euo pipefail
TC="${1:?usage: bash columns.sh <toolchain> <runs> <scratch directory>}"
RUNS="${2:?usage: bash columns.sh <toolchain> <runs> <scratch directory>}"
SCRATCH="${3:?usage: bash columns.sh <toolchain> <runs> <scratch directory>}"
WORK="$SCRATCH/rust001-demo"
[ -e "$WORK" ] && { echo "$WORK already exists; choose another scratch directory" >&2; exit 2; }
mkdir -p "$WORK/src"
trap 'rm -rf "$WORK"' EXIT
cd "$WORK"
printf '[package]\nname = "demo"\nversion = "0.1.0"\nedition = "2021"\n\n[workspace]\n' > Cargo.toml
{
  echo "//! A demo crate."
  for i in $(seq 1 50); do
    echo "/// Function $i."
    echo "pub fn f_$i() -> u32 { $i }"
  done
} > src/lib.rs
bytes() { find "$@" -type f -exec cat {} + 2>/dev/null | wc -c | tr -d ' '; }
snap() {
  local line="run $1:" entry shards=0
  for entry in target/doc/search.index/*; do
    case "$entry" in
      */root.js) line="$line root.js=$(bytes "$entry")" ;;
      *.js) shards=$((shards + $(bytes "$entry"))) ;;
      *) line="$line $(basename "$entry")=$(bytes "$entry")" ;;
    esac
  done
  echo "$line *.js=$shards"
}
doc() { cargo "+$TC" doc --no-deps -q; }
rustup run "$TC" rustdoc -V
doc
snap 0
for i in $(seq 1 "$RUNS"); do
  touch src/lib.rs
  doc
  case $i in 1|5|10) snap "$i" ;; esac
done
