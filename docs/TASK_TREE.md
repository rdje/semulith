# Task-Tree Workflow

This document defines the repo-local task-tree workflow. A step-by-step setup guide is in
[TASK_TREE_README.md](TASK_TREE_README.md). Individual trees live under
[`tasks/`](tasks/); the leaf template is [`tasks/TEMPLATE.md`](tasks/TEMPLATE.md).

## Purpose

Use a task tree when a top-level task is too broad to finish safely as one signoff-quality
slice, or when it is expected to discover subtasks over time. The tree owns the recursive
breakdown, current frontier, acceptance criteria, blockers, decisions, validation, and
completion evidence for one top-level task — so the project survives a lost session and
continuity holds across sessions, machines, and harness switches.

The tree is not a second roadmap. `ROADMAP.md` states the high-level direction; a task tree
owns the disciplined execution of one lane of it.

## Code-change doctrine (binding, non-negotiable)

**It is strictly forbidden to make any code change unless it is first tracked/owned by a
task-tree leaf.** "Code change" = any edit to Rust sources, `Cargo.toml`/build scripts,
generated artifacts, or anything altering behavior. Before touching code, a leaf must exist
that owns the change (create/extend a tree, or add a leaf). The leaf — its goal, acceptance,
verification, and commit — is the unit of traceability. Enforced by
`scripts/check_task_tree_ownership.sh`.

## Leaf lifecycle (statuses)

`proposed` → `pending` → `active`/`in_progress` → `done`. A leaf is `done` only when its
acceptance criteria are met, verification is recorded, and it is committed via `COMMIT.md`.
Mark `blocked` (with the blocker named) rather than leaving a stalled leaf `active`.

## The pivot rule

**Do not pivot to a different task-tree while the repo is dirty.** The repo is
handoff-ready only when the tree is clean (no modified/untracked work except the task-tree
file itself). Finish the current leaf and get the repo clean before switching — even if
asked to pivot immediately. The guarantor of repo integrity holds this line.

## Commit traceability

Each slice uses a work-unit id in the commit subject (e.g. `MYPROJ-AREA-0007`). When the
slice belongs to a leaf, the subject or first body line also names the leaf ID
(e.g. `MYPROJ-AREA-0007 (leaf FEATURE-X.2): …`), so the slice id and the tree node coexist
on the same commit. One commit per completed leaf.

## Active Task Trees

<!-- ANCHOR: trees -->
| Tree | Status | Frontier (next leaf) | Owner |
| --- | --- | --- | --- |
| [`GEN-UNTRACK`](tasks/GEN-UNTRACK.md) | `active` | `.14` — active, a and b done 2026-12-23: one ignored `generated/` directory, with the knowledge map and the board's files; c next. `.13` parked, a next. .7 to .12 done by 2026-12-07: fixtures, stubs and 40 outputs of pinned inputs untracked, index readers judge generated files, the push range is inspected. .1 to .6 done 2026-11-23 to 2026-11-30: the rule adopted and gated; captures, pages, the crates' and board's outputs untracked (12 of 14 leaves done) | repo-local |
| [`P4-SYSTEM`](tasks/P4-SYSTEM.md) | `active` | `.26` — active: version 3's window. a done 2026-12-24 (`SEMULITH-P4-0451`): the engine runs about 70 times faster; b done (`SEMULITH-P4-0452`): a machine may drive the hart (contract version 6); c done (`SEMULITH-P4-0453`): `mcountinhibit`, and the 42 cases declared again; d captured them, e credited them. `.24`, the Sail override, closes with f. .25 done 2026-12-23 (`SEMULITH-P4-0449`, `0450`): hosted run 51368485544 passed whole on native x86-64 and arm64 hosts, and version 2 is `accepted` (`decision_release-rv64gc-lab-v0-version-2.md`). .22 done 2026-12-22 (`SEMULITH-P4-0427` to `0435`, `0445` to `0448`): all 391 arch-test files that apply are recorded under a generated configuration, and the report judges every suite at the pin. .23 done 2026-12-10 (`SEMULITH-P4-0436` to `0444`), opened by that brief: the CSR set reaches its pinned minimum of 38 under v5 (`mvendorid`, `marchid`, `mimpid`, `mconfigptr`, `senvcfg`, a writable `menvcfg.FIOM`), 42 cases credited again, runs re-measured. .21 done 2026-11-15 (`decision_the-applicable-arch-test-suites.md`). .20 done 2026-11-15: version 1, accepted at 88a438c7 and qualified. Version 0 was accepted 2026-11-10, verifiable at `194437d6`. 24/26 leaves done | repo-local |
| [`P5-BOARD`](tasks/P5-BOARD.md) | `active` | `.15` active: archogen's machine; a to j done 2026-12-24: it runs programs, probes pass, it has a book; archogen's spike next. .18 done 2026-12-24: the board is accepted, gate `BOARD` reads `passed`. .19 done: an independent reading's findings repaired. .16 done: any program runs on the board. .5 done: its firmware probes pass. .13 done 2026-12-23: it composes the accepted `rv64gc-lab-v0` version 2 (20/22 leaves done; the platform capability manifest landed, drift-gated by PLATFORM-GEN) | repo-local |
| [`AG-OS`](tasks/AG-OS.md) | `active` | `.1` — active: inspect the real eADL interfaces, readable since 2026-12-23 (gate `ARCHOGEN-OS`) | repo-local |
| [`P6-LINUX`](tasks/P6-LINUX.md) | `active` | `.1` a done: a Linux shell, a reboot | repo-local |
| [`P7-COMPUTER`](tasks/P7-COMPUTER.md) | `proposed` | `.1` — declare the workload suite (gate `SYSTEM`) | repo-local |
| [`MC-MULTICORE`](tasks/MC-MULTICORE.md) | `proposed` | `.1` — extend the CPU/environment contract | repo-local |
| [`CAPTURE-REPLAY`](tasks/CAPTURE-REPLAY.md) | `proposed` | `.1` — brief: what stops hosted CI replaying a capture | repo-local |
| [`LAB-BENCH`](tasks/LAB-BENCH.md) | `active` | `.3` — proposed: a device on the runtime view (2 of 4 leaves done; the engine seen at runtime, live, lands) | repo-local |
| [`ARTIFACT-CLEANUP`](tasks/ARTIFACT-CLEANUP.md) | `active` | `ARTIFACT-CLEANUP.56` — the next recurring cleanup (due 24 h after 2026-12-23T15:41Z), the orphan act before its four; the feature cycle resumes meanwhile | repo-local |
| [`LIVE-CONTAINMENT`](tasks/LIVE-CONTAINMENT.md) | `active` | `.4` — active: archive sealed, full doctrine adoption remains; .5 done 2026-11-16, toolbox rows hold no counts and the family's bounds are re-derived; .6 done 2026-11-14, the decisions index in parts (5 of 6 leaves done) | repo-local |
| [`XTASK`](tasks/XTASK.md) | `active` | XTASK.22 done 2026-11-24 (the CSR probe runs a private engine copy). XTASK.19 done 2026-11-15 (Rust pinned to 1.95.0; hosted CI green on `becb13cc`). `XTASK.13` — ruling 5's rule for the eleven fragile doctrines (frozen copies; a damaged live source fails by name), one slice each between feature units: slices a (DEF-GEN) and b1 (GUEST-GEN census/surgical) done 2026-10-29, b2 (GUEST-GEN mirror/count) 2026-11-02, b3 (GUEST-GEN parcel author) 2026-11-03, b4 (the author probes' owned corpus, and a real-run step) 2026-11-04, b5 (their other corpus reads), b6 (the rest of its self-test: GUEST-GEN whole) c (BOOK-INDEX) 2026-11-05, d (BOARD-GEN), e (PLATFORM-GEN), f (MATERIALS-BILL) 2026-11-06, g (EXERCISE-COVERAGE), h (CONTRACT-FREEZE), i (RECORD-SCHEMA) and j (UNIT-BOOKS) 2026-11-07; PROFILE-CONSISTENCY's probes: k and l done 2026-11-14 (`probe_experiment_graph.py` and `probe_retained_sail_identity.py` judge frozen copies), m done 2026-11-15 (the policy review's blocked finding names the method's reason), n to r to 2026-12-23 (seven capture probes judge a frozen copy), next the capture-inputs probe; XTASK.15 and .16 done 2026-11-10 (`cargo xtask commit-unit` lands a unit; a check skips only on a ledger-only commit); `XTASK.17` pending, the ledger probe at the push boundary; XTASK.18 done 2026-11-10 (the chain accepts a colon after the number, and its refusal says what it wants). Hosted CI green on cefb0d84 (XTASK.12 done); XTASK.4 done by ruling 2; the project registry's drivers in Rust behind held shims — 45 of 45 drivers through shims, the count re-derived by `DERIVED-COUNTS` (28 of 32 leaves done; XTASK.23, .24 done 2026-11-30: docs built from empty; a non-lint failure refused; .26 done 2026-12-23: a busy host fails no probe; .20, .27 to .31 done 2026-12-24: the checks run side by side, read the definition once, and never misread a pipe; XTASK.25 pending, a verdict line's marker) | repo-local |
<!-- ANCHOR_END: trees -->
