# The history seals and the run records stay tracked; the seals' navigation stubs are generated

- **Type:** `decision`
- **Date:** `2026-12-07`
- **Status:** `active`
- **Owner / source:** `GEN-UNTRACK.10` brief, `SEMULITH-GU-0059` (evidence `target/gen-untrack/gu0059`, `census.tsv`),
  under [`decision_generated-artifacts-are-never-tracked.md`](decision_generated-artifacts-are-never-tracked.md) point 5
  and beside [`decision_run-records-are-the-tracked-outcomes.md`](decision_run-records-are-the-tracked-outcomes.md). The
  call is the workflow's to make (the director delegated such calls on 2026-11-06). It lands with the brief, before any
  file leaves tracking, so the director can overrule it first.

answers: The census of 2026-11-23 left 13 tracked files unclassified and 16 navigation stubs undeclared. Which are
generated, and what does a `verified` upstream issue carry?

## The fact / decision

- **The 16 navigation stubs are generated.** The 12 under `docs/tasks/archive/P4-SYSTEM*.md` and the 4 under
  `docs/tasks/artifacts/live-containment/` are each a pure function of a seal's descriptor and object.
  `task_history_archive.py` and `qualification_history_archive.py` re-derive each one and require the file to equal the
  result. They leave tracking, and a step writes them.
- **The 4 descriptors stay tracked.** These are `docs/{task,qualification,artifact-cleanup}-history/descriptor.json` and
  `docs/history/archives.json`. Each records an approved act: the capture commit, the approval date, the reason and the
  anchors. Nothing derives them, and the readers pin their digests in code.
- **The sealed objects and the cleanup ledgers stay tracked.** These are the 4 `sealed/*.tar.gz` files and the 6
  `ledger-*` and `predecessor-*` pages, 1,432,299 B in all. They are retired authored history, kept in the form an
  approved containment step gave it. No tracked tool writes them. The rule's "compression does not exempt an artifact"
  holds in both directions: encoding does not turn authored history into an artifact.
- **`baseline.sexp`, `push-approvals.md` and the 7 upstream captures stay tracked as records.** `baseline.sexp` is one
  measurement session's spreads. `push-approvals.md` is the append-only record of each approved push, written as part of
  the act. Each upstream capture is a re-run's verdict lines against a named upstream pin (370 to 2,500 B). These are
  the concise outcomes that the run-records decision keeps, and nothing tracked can replay them.
- **A `verified` upstream issue carries its concise re-run capture inside its subtree.** This is what UPSTREAM-INDEX
  already requires. Bulk output, such as RUST-001's build trees and full runs, stays local. RUST-001 is in state
  `fixed-upstream` and tracks such a capture when it reaches `verified`.

## Why

- **What decides it.** A file is generated when a recipe re-derives its bytes from tracked inputs. Only the stubs pass
  that test, and their verifiers already do the re-deriving. A descriptor or a record holds facts that no recipe can
  recompute.
- **Rejected: rebuild the sealed objects from Git at their capture commits.** All the capture commits are ancestors of
  HEAD, but no encoder was ever tracked. Byte-exact reproduction would need a new writer matching the original tar and
  gzip output. A shallow clone could no longer read closed history at all. The plain-Markdown archive parts
  (`docs/tasks/archive/*-N.md`) stay tracked as authored history, and a seal is the same history, compressed.
- **Rejected: keep the stubs as navigation pages.** Being linked to does not make a page authored. The book index is
  linked to as well, and it left tracking under `GEN-UNTRACK.4`.

## How to apply

- The stubs' writer derives each one from the authenticated descriptor and object. It runs as a stage of `make sources`
  and installs a stub only when the verifier would accept it. TASK-PRESERVATION and QUALIFICATION-PRESERVATION hold
  published paths exact in the index and the working tree. Each gate is amended so that a published path declared
  generated may leave the index, but only while its working bytes still equal the published bytes. Slice a covers the
  qualification seal's 4 stubs, and slice b covers the P4 seal's 12.
- A record keeps its form: verdicts, digests, identities and the command that re-runs it. A file that copies output (a
  trace, a dump, a log, an image) is a capture, and stays local.

## Outcome: the 16 stubs are generated (2026-12-07, `GEN-UNTRACK.10` a and b)

Slices a (`SEMULITH-GU-0060`) and b (`SEMULITH-GU-0061`) untracked the 16 stubs. `scripts/write_history_stubs.py` writes
them as a job of `make sources`, each derived by its seal's own reader from the authenticated descriptor and object.
QUALIFICATION-PRESERVATION and TASK-PRESERVATION let a published stub leave the index, while the readers still require
every stub on disk, equal to its derivation. Nothing else changed: the descriptors, the sealed objects and the records
stay tracked. No one overruled the call before it landed.
