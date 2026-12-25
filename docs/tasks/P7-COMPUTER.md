# P7-COMPUTER: deliver a useful headless computer

## Metadata

- Tree ID: `P7-COMPUTER`
- Status: `active` (opened `2026-12-25` by `.1`)
- Roadmap lane: `ROADMAP.md` §6 → **P7 — Deliver a useful headless computer**
- Gate: `SYSTEM`
- Depends on: `P6-LINUX` (gate `LINUX`)
- Unlocks: the later SMP system, jointly with `MC-MULTICORE`
- Created: `2026-09-13`
- Owner: repo-local workflow

## Goal

The first bounded full-computer release: persistent block storage, file workloads, networking,
reset and reboot, and system snapshots — each added as an **individually specified increment**
with reproducible guest workloads and device evidence.

## Non-Goals

- No graphics, keyboard/pointer input or desktop. Those form a subsequent product increment
  with an explicit device list and performance budget, kept visible rather than hidden inside
  this milestone (`ROADMAP.md` §P7).

## Acceptance Criteria — gate `SYSTEM`

The declared headless workload suite passes, storage persists correctly, and snapshot/restore
preserves the relevant CPU, device and event state.

## Task Tree

- ID: `P7-COMPUTER.1` — **declare the workload suite**
  Status: `done` (`2026-12-25`, `SEMULITH-P7-0001`; evidence target/p7/1)
  Goal: name the guest workloads the release will claim, before implementing the devices they need.
  Acceptance: the suite is the claim; anything outside it is explicitly unclaimed.
  Result: `systems/headless-suite-v0.sexp`, eleven workloads: three on the disk, three on files (one of them a database that survives a power failure, one a compiler), two on the network, a
  restart, and two on snapshots. Each says what the guest does, what has to come out, and who finds that result without the model: a program of the host, a document, bytes this project wrote,
  or a second run that takes another way. Six sentences name what is outside. `scripts/workload_suite.py --check` runs at every commit: each leaf that builds something has a workload, and
  none needs a device that a later leaf brings.

- ID: `P7-COMPUTER.2` — **persistent block storage**
  Status: `pending`
  Goal: a block device with its own dossier, requirement links and evidence.
  Acceptance: persistence verified across a full stop/start cycle, not just within a run.

- ID: `P7-COMPUTER.3` — **file workloads**
  Status: `pending`
  Goal: guest file workloads with reproducible expected results.
  Acceptance: results are independently derived, not read back from the model.

- ID: `P7-COMPUTER.4` — **networking**
  Status: `pending`
  Goal: a network device increment with device evidence and a reproducible guest workload.
  Acceptance: external interaction is replayable — recorded event streams, not live timing (`ENV-03`).

- ID: `P7-COMPUTER.5` — **reset and reboot at system scope**
  Status: `pending`
  Goal: full-system reset and reboot with devices returning to their specified reset state.
  Acceptance: retained state that must survive reset is identified, not discovered.

- ID: `P7-COMPUTER.6` — **system snapshots**
  Status: `pending`
  Goal: snapshot and restore preserving relevant CPU, device and event state.
  Acceptance: a mid-execution snapshot captures **all future-relevant pending state** and validates compatibility; a seed without the generator version and event stream is insufficient (`docs/ARCHITECTURE.md` §7).

- ID: `P7-COMPUTER.7` — **the `SYSTEM` gate report**
  Status: `pending`
  Goal: generate from pinned inputs.
  Acceptance: the report names the declared suite as the boundary of the claim.

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `P7-COMPUTER.2` | `pending` | a disk, and before it the interrupt controller through which it says that it is done |

## Decisions

- `2026-09-13`: graphics and a desktop are a **separate** increment. The long-term personal
  computer ambition is preserved without hiding its work inside this gate.

- `2026-12-25` (`.1`): **the suite is written before the devices**, and it is the claim. A workload may be added or changed only by a slice that says why; one that turns out too hard is not
  quietly dropped, it stays and the gate stays open.
- `2026-12-25` (`.1`): **the disk goes on a new board**, not on a new version of `virtboard-lab-v0`. That board waits for its decision (`P5-BOARD.20`), and its evidence is about the machine as it is.
  The new one keeps its map and adds an interrupt controller and a block device.
- `2026-12-25` (`.1`): the devices are built while the gate `LINUX` is still open. Nothing of this tree is claimed before that gate has passed.

## Open Questions

- Which snapshot boundaries are genuinely implementable at this stage. Answered by what
  `P4-SYSTEM` and `P5-BOARD` actually implemented, not by what would be convenient.

## Blockers

- `P6-LINUX` gate `LINUX`: it blocks the claim, not the work.

## Acceptance Checklist (filled per leaf at execution time)

`P7-COMPUTER.1` (`2026-12-25`, `SEMULITH-P7-0001`):

- [x] **ROOT CAUSE (the issue)** — the gate asks for "the declared headless workload suite", and none was declared: `ls systems | grep -c suite` printed 0.
- [x] **FIX** — `schema/workload-suite.sexp`, `systems/headless-suite-v0.sexp`, `scripts/workload_suite.py`; BOARD-GEN runs its check and its controls.
- [x] **ADDRESSED (verified)** — `WORKLOAD-SUITE --check: 0 fault(s)`, eleven workloads over the five leaves that build something; `WORKLOAD-SUITE --self-test: 16 pass / 0 fail`.
- [x] **NO REGRESSION** — `BOARD-GEN: ok` with the other systems' checks unchanged; no file of `crates` or `profiles` changed (`git diff --stat | grep -c crates` prints 0).
- [x] **LOCKSTEP** — the P7 chapter, the toolbox, live documents.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-12-25` | `P7-COMPUTER.1` | the suite's check and its controls | eleven workloads, each with an owner and a result found without the model |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `P7-COMPUTER.1` | `SEMULITH-P7-0001` | the workloads, declared |

## Changelog

- `2026-09-13`: Created from `ROADMAP.md` §P7 by `SEMULITH-TREES.3`.
- `2026-12-25`: opened by `.1`, the workload suite (`SEMULITH-P7-0001`).
