# Generated artifacts stay out of Git

Since the director's rule of 2026-11-18, this repository tracks what people write and the
programs that produce everything else. It does not track what those programs produce.
Generated code, generated pages, captures, traces, receipts, reports, logs, snapshots and
derived indexes are regenerated, never committed. No file is exempt for being small, compressed
or already tracked. The record is
`docs/decisions/decision_generated-artifacts-are-never-tracked.md`, and the work is the task tree
`GEN-UNTRACK`.

## Where the repository started

Until this rule, the project tracked many of its outputs on purpose. Its gates held each one
byte-exact to its generator, and its evidence kept every capture's bytes. The census of
2026-11-23 counted 3,312 tracked files. Of those, 1,188 are generated, 11,059,791 B in all.

| Class | Tracked files | Leaves tracking in |
| --- | --- | --- |
| Evidence cases: everything but each `case.sexp` | 924 | `GEN-UNTRACK.3` |
| Sail reference captures (`*.effect.*`, `*.walk.*`) | 27 | `GEN-UNTRACK.3` |
| Book index, unit-book materials pages, gate reports, the knowledge map, the shard manifest | 33 | `GEN-UNTRACK.4` |
| Generated Rust modules and test tables | 9 | `GEN-UNTRACK.5` |
| Board and platform outputs of `netboard-lab-v0` | 8 | `GEN-UNTRACK.6` |
| ISA fragments and retained specification excerpts | 40 | `GEN-UNTRACK.7` |
| Campaign, hosted-matrix, portability and selection records, ABI objects | 14 | `GEN-UNTRACK.8` |
| Still to be declared: 42 owned rv64gc guest expectations, 75 self-test fixtures that are generated or copy generated files, 16 history navigation stubs | 133 | `GEN-UNTRACK.8` to `.10` |

Another 13 tracked files are not yet classified, among them four history descriptors and a
benchmark record; `GEN-UNTRACK.10` settles each. The first seven rows are already declared in
`.gitignore`: 1,055 files. Run this command to list
the tracked files that the declared rules match:

```sh
git ls-files -ci --exclude-per-directory=.gitignore
```

## Owned debt, not an exemption

A declared path that is still tracked is listed in `doctrine/generated_repair_ledger.tsv`. Each
row gives the ignore pattern exactly as `.gitignore` writes it, the number of tracked files it
decides, and the leaf that removes them:

```text
/evidence/*/*	924	GEN-UNTRACK.3
/crates/semulith-core/src/definition.rs	1	GEN-UNTRACK.5
```

The ledger only shrinks. A new row is refused, and so is a count that rises or a row that matches
nothing. Until its class is repaired, a tracked output stays in sync with its generator, because
its drift gate requires it. No new generated path lands meanwhile. `GEN-UNTRACK.2` adds the
doctrine that holds all this at every commit and in CI, and refuses a forced addition by name.

## What changes for a reader

- **Evidence.** A credit or gate verdict that rested on retained bytes will rest on a tracked
  concise outcome: digests, verdicts and the exact command that regenerates the bytes. The bytes
  themselves live in ignored storage on the repository's volume. Some captures come from a live
  Sail run or a hosted CI run that tracked inputs cannot replay. Their replay is stated as
  unavailable, never re-tracked.
- **The books.** Generated pages are built by `make book` before mdBook runs, so the published
  book reads the same.
- **The crates.** Generated modules are produced at build time from tracked inputs
  (`GEN-UNTRACK.5` decides how, brief first).

## History

The generated files already pushed stay in the published history. Rewriting published history is
the director's to coordinate, and it is not done. Before the next push, `GEN-UNTRACK.11` inspects
the unpublished range for generated files.
