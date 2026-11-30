#!/usr/bin/env bash
# RUST-001 reproduction: re-documenting an UNCHANGED crate grows rustdoc's search index.
# usage:  bash repro.sh <toolchain> <runs> <scratch directory>     e.g.  bash repro.sh 1.95.0 10 /some/scratch
#
# Creates a throwaway library crate (50 documented one-line functions) in <scratch directory>/rust001-demo (removed at
# exit; refused if it already exists), documents it once, then `touch`es its only source file and documents it again,
# <runs> times: the source bytes never change. After each run it prints the total bytes and file count of
# target/doc/search.index/. Finally it removes target/doc and documents the same crate into an empty output, for
# comparison. Needs rustup and cargo; nothing else. Exit 0 when the runs complete: the numbers are the result. A
# toolchain whose rustdoc still writes the single-file search-index.js reports that file.
set -euo pipefail
TC="${1:?usage: bash repro.sh <toolchain> <runs> <scratch directory>}"
RUNS="${2:?usage: bash repro.sh <toolchain> <runs> <scratch directory>}"
SCRATCH="${3:?usage: bash repro.sh <toolchain> <runs> <scratch directory>}"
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
index() {
  if [ -d target/doc/search.index ]; then
    printf '%s bytes, %s files' "$(find target/doc/search.index -type f -exec cat {} + | wc -c | tr -d ' ')" \
      "$(find target/doc/search.index -type f | wc -l | tr -d ' ')"
  else
    printf '%s bytes (search-index.js)' "$(wc -c < target/doc/search-index.js | tr -d ' ')"
  fi
}
doc() { cargo "+$TC" doc --no-deps -q; }
rustup run "$TC" rustdoc -V
doc
echo "run 0: $(index)"
for i in $(seq 1 "$RUNS"); do
  touch src/lib.rs
  doc
  echo "run $i: $(index)"
done
rm -rf target/doc
doc
echo "fresh: $(index)"
