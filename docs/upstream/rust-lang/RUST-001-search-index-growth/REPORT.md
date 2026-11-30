# RUST-001 — rustdoc's search index grows on every re-documentation of an unchanged crate

| | |
| --- | --- |
| **ID** | `RUST-001` |
| **Project** | Rust (`rust-lang/rust`), rustdoc |
| **Component** | the search index rustdoc writes to `target/doc/search.index/` |
| **Severity** | `low` — the documentation is correct; the cost is time, disk and memory, without bound |
| **State** | `fixed-upstream` `2026-11-24` — rust-lang/rust#166420, milestone 1.102.0; not yet re-run by us |
| **Upstream** | reported as [rust-lang/rust#166236](https://github.com/rust-lang/rust/issues/166236) (`2026-11-20`, by a third party); fixed by [rust-lang/rust#166420](https://github.com/rust-lang/rust/pull/166420) |
| **Affects** | 1.95.0, 1.98.0, 1.99.1, 1.100.0-nightly 2026-09-12 (measured); 1.90.0 is not affected |
| **Reproduce** | `bash repro.sh <toolchain> 10 <scratch dir>` and `bash columns.sh <toolchain> 10 <scratch dir>` (rustup and cargo only; each removes what it creates); the measured outcomes are quoted below |

**Not filed upstream, deliberately.** We reproduced the defect independently and to certainty, then searched the
issue tracker before reporting. rust-lang/rust#166236 describes the same defect with an equivalent reproduction, and
#166420 fixes it. A second report would be a duplicate. This record tracks the defect until we have re-run the
reproduction at a toolchain that carries the fix.

## What happens

rustdoc writes one search index per output directory, shared by every crate documented into it. When a crate is
documented again into an output that already holds it, the index should come out the same as on an empty output if
nothing changed. Instead it grows on every run. A library crate of 50 one-line functions, re-documented ten times
with only a `touch` of its source in between, on 1.99.1 (`bash repro.sh 1.99.1 10 <scratch dir>`):

```text
rustdoc 1.99.1 (58cf8f9c3 2026-10-13)
run 0: 2836 bytes, 11 files
run 1: 2949 bytes, 11 files
run 2: 3065 bytes, 12 files
run 3: 3307 bytes, 15 files
...
run 10: 3757 bytes, 15 files
fresh: 2836 bytes, 11 files
```

Every run adds to the index, and documenting the same crate into an empty output gives the run-0 size again. The
growth is in the per-item columns. `desc`, `entry`, `function`, `name` and `normalizedName` each grow by the same
number of bytes per run (9 here), while `alias`, `crateNames`, `path` and `generic_inverted_index` stay constant
(`bash columns.sh 1.99.1 10 <scratch dir>`, abridged):

```text
run 0:  desc=662 entry=97  function=72  name=257 normalizedName=207 alias=7 crateNames=12 path=25
run 1:  desc=671 entry=106 function=81  name=266 normalizedName=216 alias=7 crateNames=12 path=25
run 5:  desc=707 entry=142 function=117 name=302 normalizedName=252 alias=7 crateNames=12 path=25
run 10: desc=752 entry=190 function=162 name=347 normalizedName=297 alias=7 crateNames=12 path=25
```

The fix's own description of the cause: "we didn't process items with index lower than the crate's name".

| Toolchain | run 0 | run 10 | fresh |
| --- | --- | --- | --- |
| 1.90.0 (2025-09-14) | 848 B (`search-index.js`) | 848 B | 848 B |
| 1.95.0 (2026-04-14) | 2,956 B, 11 files | 4,085 B, 15 files | 2,956 B |
| 1.98.0 (2026-08-18) | 2,836 B, 11 files | 3,757 B, 15 files | 2,836 B |
| 1.99.1 (2026-10-13) | 2,836 B, 11 files | 3,757 B, 15 files | 2,836 B |
| 1.100.0-nightly (2026-09-12) | 2,836 B, 11 files | 3,757 B, 15 files | 2,836 B |

1.90.0 still writes the single-file `search-index.js` and does not grow, so the defect arrived with the
`search.index/` format, between 1.90.0 and 1.95.0.

## Why it matters to us

The output is reused by every `cargo doc` in a checkout, and the growth compounds. In our five-crate workspace,
documented a few times for every commit, the index had grown to 104 MB in 746 files after about two months.
Documenting one small crate into that output took 16.6 s, 2,644 MiB of maximum resident memory and **7,158 MiB of
peak physical footprint**, measured with `/usr/bin/time -l` on macOS. Into an empty output it took 0.85 s and
153 MiB. With five crates documented in parallel, the commit gate ran several such processes at once on a 24 GB host
shared with two other projects, and one of those projects' memory guard paused its own work.

The upstream reporter measured the same harm independently: a 770 MB index and 28 GB of memory.

## What we do meanwhile

Our commit gate and our book build both start every documentation from an empty output (`cargo clean --doc`, then
`cargo doc`). That bounds the index whatever rustdoc does, and costs about 5 s for the workspace. The change is our
leaf `XTASK.23`. The workaround stays in place until the verification below.

## Verification plan

When our pinned toolchain reaches a release carrying #166420 (milestone 1.102.0), run
`bash repro.sh <that pin> 10 <scratch dir>`.
Every run must equal the fresh size. The record then moves to `verified` with that pin, and `VERIFIED.md` records
the re-run. This repository does not track generated output, captured runs included; its leaf `GEN-UNTRACK.10` settles
the form a verified upstream issue's evidence takes. Removing the workaround is a separate decision. Starting from an empty
output also keeps our documentation independent of build history, so the record may stay `verified` rather than
`closed`.
