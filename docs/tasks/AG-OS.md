# AG-OS: run and validate an archogen-generated OS on a gated Semulith platform

## Metadata

- Tree ID: `AG-OS`
- Status: `active`
- Roadmap lane: `ROADMAP.md` §6 → the **AG** node; `docs/ARCHOGEN_INTEGRATION.md` §5
- Gate: `ARCHOGEN-OS`
- Depends on: `P5-BOARD` (gate `BOARD`), and a CPU profile that has passed its own gate
- Unlocks: nothing downstream in this repository; it is a delivered capability
- Created: `2026-09-13`
- Owner: repo-local workflow

## Goal

Bind archogen's checked realization plan to qualified Semulith models through a **versioned
adapter**, export the platform's capabilities so archogen's checker can compare offered
behaviour against the original eADL requirements, and run a pinned generated OS to completion
with reproducible, replayable evidence.

## Non-Goals

- **No second eADL parser, matcher, scheduler or OS generator in Semulith.** Missing model
  behaviour is an unsupported engine realization, never a reason to put implementation into
  eADL (`OWN-06`, `docs/ARCHOGEN_INTEGRATION.md` §2).
- No dependency on archogen inside `semulith-core`. Semulith's core stays usable without it, and
  archogen's hosted S0 path must not wait for Semulith readiness.
- No claim about all archogen outputs, all OS properties, or real hardware timing.

## Acceptance Criteria — gate `ARCHOGEN-OS`

The selected CPU and board gates pass; incompatible requirements are rejected; the pinned
generated OS boots and completes its declared functional suite; reports replay; known
failure/control outcomes are distinguishable; evidence limitations are explicit.

## Task Tree

- ID: `AG-OS.1` — **inspect the real eADL/plan interfaces**
  Status: `active` (the interfaces exist since `2026-12-23`; the inspection has begun)
  Goal: read archogen's actual typed representation and checked realization plan before fixing any adapter shape.
  Acceptance: the adapter is designed against the real interface. `ROADMAP.md` §1 makes this an explicit revisit condition, not an assumption.
  Input (`2026-12-23`, the archogen session, on the director's suggestion that the two projects talk directly): read, and only read,
  archogen at commit `03aa5d2beb3d0c3e7156021eab22c1bef2d7825a`, by named path. **Fence:** nothing under its `docs/evaluation/` except
  `README.md`, and no search of its history: that set is sealed.
  - The language: `docs/book/src/` `reading.md`, `kinds.md`, `quantities.md`, `modules.md`. The engine API: `engine-api.md`. The checked plan,
    `archogen-runtime-plan/2`: `runtime-plan.md`; what each version promises: `versions.md`.
  - The machine: `targets/riscv-virt-up.eadl` and `.env`: one hart, rv64imac, machine mode, no firmware; RAM 128 MiB at `0x8000_0000`;
    CLINT at `0x0200_0000`, 10 MHz; 16550-style UART at `0x1000_0000`. No MMU, PLIC or virtio.
  - A real plan: `crates/archogen-plan/tests/goldens2/heartbeat-target.plan`, two periodic tasks, 134 lines of S-expressions. Its form is
    real and its content incomplete: an empty catalog, and stack sizes and the image limit marked `owed`. The adapter's reading may rest on it.
  - The first guest: `targets/riscv-virt-up/spike`, whose lines `scripts/target_spike.sh` lists: boot, one machine-timer interrupt, `mret`,
    23 registers preserved, UART output, power-off with status 0 through the test device at `0x0010_0000`. A second build corrupts a
    register on purpose and must report it and end with status 2.
  What a run must hold: `mtime` never goes back; the interrupt is pending exactly while `mtime >= mtimecmp`; time moves during `wfi`. Virtual
  time is accepted. A plan counts ticks of a 10 MHz `mtime`, so at one tick per step a 10 ms period is 100,000 steps and a longer job reads as
  an overrun: each run records its ticks per step, and shows behaviour, never real timing. The first systems are periodic and do not end, so
  reaching the step budget is an outcome of its own, not a failure (`AG-OS.4`). How a generated OS reports completion is archogen's to decide.
  Not there yet on this side: a machine timer (`OB-GC-ENV-INTERRUPT-SOURCES-V2` holds MTIP at zero), a 16550, the test device and the board
  (`P5-BOARD.15`). All of that is there since `2026-12-24`, and archogen's program ran on the board on `2026-12-28`. Its session reports that a first generated system does too.

- ID: `AG-OS.2` — **the versioned realization adapter**
  Status: `pending`
  Goal: consume the checked plan; select qualified CPU/device models; generate the composition, parameters and wiring.
  Acceptance: selection respects **joint** resources, topology and ownership — individually matching capabilities are insufficient (`docs/ARCHOGEN_INTEGRATION.md` §2).

- ID: `AG-OS.3` — **platform contract export and compatibility check**
  Status: `pending`
  Goal: export exactly what an OS needs — CPU profile and extensions, address widths, endianness, privilege modes, memory/atomicity model, RAM and reserved regions, MMIO map, device identity, interrupt routing, timers, boot resources, image format and entry state, ABI, firmware services, counter meaning, event delivery, test-control capabilities, and the fingerprints of the actual selected definitions (`docs/ARCHOGEN_INTEGRATION.md` §3).
  Acceptance: unsupported requirements are rejected **before boot** where they can be checked statically; required versus optional facilities are explicit.

- ID: `AG-OS.4` — **the OS test runner**
  Status: `pending`
  Goal: reproducible boot, console capture, and a declared guest completion protocol; then interrupts, timer-driven progress, protection and restart tests as the specific OS requires.
  Acceptance: results distinguish an OS assertion failure, a guest exception, an expected shutdown, an exhausted execution budget, an unsupported model capability, and a Semulith internal failure. **An OS exception is not automatically a test failure** — the test contract defines the expected outcome.

- ID: `AG-OS.5` — **run identity and replay**
  Status: `pending`
  Goal: record the eADL revision, archogen generator and mapping versions, toolchain and configuration, OS image hash, Semulith build and profile, platform contract, test-plan version, and event choices (archogen `F19`/`F22`).
  Acceptance: any of these changing invalidates the relevant evidence (`EVD-07`).

- ID: `AG-OS.6` — **the shared-trust inventory**
  Status: `pending`
  Goal: record Semulith code, models, generated configuration, adapters, source facts, and any sharing with archogen's hosted model or checker (archogen `F30`).
  Acceptance: if the hosted playground reuses Semulith device transitions, their agreement is recorded as **shared-model evidence**, not an independent hardware comparison. Semulith does not become independent by being a separate project (`docs/ARCHOGEN_INTEGRATION.md` §4).

- ID: `AG-OS.7` — **typed fault injection**
  Status: `pending`
  Goal: distinguish normal allowed hardware behaviour, a declared injected hardware failure, an adversarial device or input, and impossible states used to stress the emulator.
  Acceptance: success under one model is never cited as evidence for another.

- ID: `AG-OS.8` — **the `ARCHOGEN-OS` gate report**
  Status: `pending`
  Goal: generate from pinned inputs.
  Acceptance: discrepancies are minimized and assigned to OS generation, target mapping/boot contract, processor semantics, device semantics, or the test machinery. **The loop must never rewrite either project's specification to make a failing test pass.**

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `AG-OS.1` | `active` | the language, the plan format and a real plan are readable since 2026-12-23; the inspection precedes the adapter |

## Decisions

- `2026-09-13`: archogen's first profile is `rt-static-up-v1` — one core, fixed-priority
  preemption, static resources, a timer, observable output. It needs no Linux, MMU, filesystem,
  networking or virtio stack, so it can be served by a **smaller accepted CPU profile** than
  `P4-SYSTEM`'s. Do not promise that unprivileged RV64I alone suffices
  (`docs/ARCHOGEN_INTEGRATION.md` §6).

## Open Questions

- (Answered `2026-12-23`: rv64imac, one hart, machine mode, which `rv64gc-lab-v0` covers and `rv64i-lab-v0` does not.) archogen's exact
  target width and feature decision.
- archogen's `F29` repeated-preemption accounting: its synthetic total of 23 stays an archogen
  fixture. Semulith may export documented events but supplies **no** instruction-to-cycle
  conversion and no physical timing claim.

## Blockers

- `P5-BOARD` gate `BOARD`, and in it `P5-BOARD.15`, the board of archogen's first machine.

## Acceptance Checklist (filled per leaf at execution time)

`AG-OS.1`, the inputs (`2026-12-23`, `SEMULITH-AG-0001`; evidence target/ag-os/land):

- [x] **ROOT CAUSE (WHY + WHERE)** — the statements were true when written and nothing dated them: `git grep -c 'no functional eADL'` at
  `30cb755d` finds `docs/book/src/plan/p5-p7.md:1`, `profiles/netboard-lab-v0/DOSSIER.md:1` and `schema/platform.sexp:1`, and
  `gen_platform.py` wrote it in every manifest, while `git show 03aa5d2b:docs/book/src/runtime-plan.md | wc -l` in archogen prints 377.
- [x] **ADDRESSED (verified)** — those four now say that no adapter reads the export yet; `PLATFORM-GEN: ok (1 board(s) — the platform
  capability manifest is a byte-exact function of its canonical inputs`, regenerated with the new non-claim.
- [x] **NO REGRESSION** — `PLATFORM-GEN --self-test: 15 pass / 0 fail` (`platform-selftest.txt`).
- [x] **FIX** — the inputs, the fence and what a run must hold in `AG-OS.1`; `P5-BOARD.15` opened; the four statements.
  `docs/ARCHOGEN_INTEGRATION.md` keeps its September sentence: it is a delivered record, frozen by DELIVERY-PROVENANCE.
- [x] **LOCKSTEP** — the book's P5 chapter, docs/TASK_TREE.md, LIVE_STATUS.md, MEMORY, CHANGELOG.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| — | — | not started | — |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| — | `pending` | `pending` |

## Changelog

- `2026-12-23`: `.1` active (`SEMULITH-AG-0001`): archogen's language, plan format and first machine are readable; the inputs, the fence and what a run must hold are recorded; `P5-BOARD.15` opened for the board.
- `2026-09-13`: Created from `ROADMAP.md` §P5 and `docs/ARCHOGEN_INTEGRATION.md` §§2–6 by `SEMULITH-TREES.3`.
