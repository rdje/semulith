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
| [`GEN-UNTRACK`](tasks/GEN-UNTRACK.md) | `active` | `.4` — active: the generated pages leave tracking; brief (`SEMULITH-GU-0018`): two silent passes, one generation step, sub-slices a to e; a1 to d done (`-0019` to `-0024`): absent pages refused by name, 32 untracked; e brief, e1, e2 (`-0025`, `-0027`, `-0028`): the manifest derived; e3 next. `.3` a to d done (`-0003` to `-0017`): the captures stay local with a tracked outcome record per case, and an absent one is read by name; e after `.4`. .1 and .2 done 2026-11-23: the rule adopted, 1,055 outputs owned, `GENERATED-UNTRACKED` refuses a forced addition (2 of 11 leaves done) | repo-local |
| [`P4-SYSTEM`](tasks/P4-SYSTEM.md) | `active` | `.22` — active: version 2, every applicable arch-test suite run (Zcd, Zicsr, Zicntr and Zifencei, which the external row requires and the record does not hold; of the 179 privileged files, the 57 that apply by name), and its own release decision. Brief, a and b done 2026-11-16 (`SEMULITH-P4-0427` to `0429`); slices c to e done (`SEMULITH-P4-0430` to `0432`), Zcd, Zifencei, Zicsr and Zicntr pass three-way; f brief done (`SEMULITH-P4-0433`): the privileged boot hides a trap, and f splits into f1 to f4; f1 done (`SEMULITH-P4-0434`): the runner reads privileged files and runs only what applies; f2 done (`SEMULITH-P4-0435`): every trap, absorbed ones included, is compared with Sail's. Next is `.23`, then f3. `.23` — active, opened by that brief: the CSR set reaches its pinned architecture's minimum (`mvendorid`, `marchid`, `mimpid`, `mconfigptr`, `senvcfg`, and a writable `menvcfg.FIOM`), before `.22` f3 and h; slice a done (`SEMULITH-P4-0436`): G-OBLIGATIONS held open, and growing the set lapses 42 of 46 credits. .21 done 2026-11-15 (`SEMULITH-P4-0422` to `0424`, `decision_the-applicable-arch-test-suites.md`): the brief found 13 applicable arch-test files never run; an owned open item now opens its axis, and an ACT4 row states the suites it requires and the report holds the record to them; the report reads version 2's window, G-REGRESSION and G-RELEASE open. .20 done 2026-11-15 (`SEMULITH-P4-0402` to `0421`): version 1, accepted at 88a438c7 and qualified. Version 0 was accepted 2026-11-10, verifiable at `194437d6`. 21/23 leaves done | repo-local |
| [`P5-BOARD`](tasks/P5-BOARD.md) | `active` | `.13` — pending: the netboard re-bases onto `rv64gc-lab-v0`'s contract version 4, which admits device regions (version 1 accepted 2026-11-15 and qualified; its acceptance needs version 2's decision); then `.5`, the firmware probes (11/14 leaves done; .14 done 2026-11-15, the platform generator takes a relative board directory; the platform capability manifest landed, drift-gated by PLATFORM-GEN) | repo-local |
| [`AG-OS`](tasks/AG-OS.md) | `proposed` | `.1` — inspect the real eADL interfaces (gate `ARCHOGEN-OS`) | repo-local |
| [`P6-LINUX`](tasks/P6-LINUX.md) | `proposed` | `.1` — pin the system (gate `LINUX`) | repo-local |
| [`P7-COMPUTER`](tasks/P7-COMPUTER.md) | `proposed` | `.1` — declare the workload suite (gate `SYSTEM`) | repo-local |
| [`MC-MULTICORE`](tasks/MC-MULTICORE.md) | `proposed` | `.1` — extend the CPU/environment contract | repo-local |
| [`LAB-BENCH`](tasks/LAB-BENCH.md) | `active` | `.2` — proposed: stepping, register view, live traces (1 of 2 leaves done; `semulith demo` + the browser bench land) | repo-local |
| [`ARTIFACT-CLEANUP`](tasks/ARTIFACT-CLEANUP.md) | `active` | `ARTIFACT-CLEANUP.47` — the next recurring cleanup (due 24 h after 2026-11-24T15:20Z), the orphan act before its four; the feature cycle resumes meanwhile | repo-local |
| [`LIVE-CONTAINMENT`](tasks/LIVE-CONTAINMENT.md) | `active` | `.4` — active: archive sealed, full doctrine adoption remains; .5 done 2026-11-16, toolbox rows hold no counts and the family's bounds are re-derived; .6 done 2026-11-14, the decisions index in parts (5 of 6 leaves done) | repo-local |
| [`XTASK`](tasks/XTASK.md) | `active` | XTASK.19 done 2026-11-15 (Rust pinned to 1.95.0 under `TOOLCHAIN-PIN`; what 1.100.0 broke fixed; hosted `rust`, `doctrines` and `portability` green on `becb13cc`). `XTASK.13` — ruling 5's rule for the eleven fragile doctrines (frozen copies; a damaged live source fails by name), one slice each between feature units: slices a (DEF-GEN) and b1 (GUEST-GEN census/surgical) done 2026-10-29, b2 (GUEST-GEN mirror/count) 2026-11-02, b3 (GUEST-GEN parcel author) 2026-11-03, b4 (the author probes' owned corpus, and a real-run step) 2026-11-04, b5 (their other corpus reads), b6 (the rest of its self-test: GUEST-GEN whole) c (BOOK-INDEX) 2026-11-05, d (BOARD-GEN), e (PLATFORM-GEN), f (MATERIALS-BILL) 2026-11-06, g (EXERCISE-COVERAGE), h (CONTRACT-FREEZE), i (RECORD-SCHEMA) and j (UNIT-BOOKS) 2026-11-07; PROFILE-CONSISTENCY's probes: k and l done 2026-11-14 (`probe_experiment_graph.py` and `probe_retained_sail_identity.py` judge frozen copies), m done 2026-11-15 (the policy review's blocked finding names the method's reason), n done 2026-11-16 (`probe_div_capture_retention.py` builds its runtime from a frozen copy), next `probe_div_command.py`; XTASK.15 done 2026-11-10 (`cargo xtask commit-unit` lands a unit), and XTASK.16 (a check skips only on a ledger-only commit; the chain runs the tests); `XTASK.17` pending, the ledger probe at the push boundary; XTASK.18 done 2026-11-10 (the chain accepts a colon after the number, and its refusal says what it wants). Hosted CI green on cefb0d84 (XTASK.12 done); XTASK.4 done by ruling 2; the project registry's drivers in Rust behind held shims — 44 of 44 drivers through shims, the count re-derived by `DERIVED-COUNTS` (18 of 21 leaves done) | repo-local |
<!-- ANCHOR_END: trees -->
