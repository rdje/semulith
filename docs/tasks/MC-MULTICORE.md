# MC-MULTICORE: extend and revalidate the CPU for multiple cores

## Metadata

- Tree ID: `MC-MULTICORE`
- Status: `active`
- Roadmap lane: `ROADMAP.md` §6 and §"Separate multicore and optimization work"
- Gate: a separate multicore CPU gate
- Depends on: the CPU release gate
- Unlocks: the later SMP system, jointly with `P7-COMPUTER`
- Created: `2026-09-13`
- Owner: repo-local workflow

## Goal

Extend the CPU and environment contract to multiple cores — memory model, atomicity,
reservations, event delivery, fairness — and **revalidate**, so that multicore is a processor
milestone with its own evidence rather than a threading change.

## Non-Goals

- **Host threads are not multicore.** Host concurrency is an implementation mechanism only
  (`ENV-04`).
- No research-grade memory-model checker built as an incidental emulator feature. Weak-memory
  exploration uses a separately selected existing checker and a pinned litmus corpus
  (`ROADMAP.md`, multicore section).
- SMP Linux is a later **integration test**, not the evidence for this gate.

## Acceptance Criteria — the multicore CPU gate

Distinct obligations for atomicity, reservation invalidation, coherence and ordering, interrupt
delivery, and forward progress, each with evidence, before SMP integration.

## Task Tree

- ID: `MC-MULTICORE.1` — **extend the CPU/environment contract**
  Status: `active` (`2026-12-28`)
  Goal: multi-core memory and progress rules, reservation invalidation events the environment must report, event delivery across cores (`docs/CPU_ENVIRONMENT.md` §6).
  Acceptance: a new contract **version**; the single-core contract is not edited in place.
  Slices: a, the decision how several harts execute, before any record of a contract; b, contract version 8 with `mhartid` as an input at reset, in one window with the credits that lapse by it, after the processor's version 3
  is decided; c, the fixtures of its records, with one hart and with several.
  Slice a (`2026-12-28`, `SEMULITH-MC-0001`; evidence target/mc): **several harts take turns, whole steps at a time** ([`decision_several-harts-take-turns.md`](../decisions/decision_several-harts-take-turns.md)). Tried first, with
  today's processor and nothing added to it: two, three and four harts on one memory, in 205 orders of their steps. No increment is lost with LR/SC or AMOADD in 1,230 runs. Two controls lose some in every one of theirs: a plain load and
  store, and LR/SC when the others' stores are not reported.
  **The trial changed the design.** Harts that alternate step by step are lawful, and one of them can then fail its SC for ever: none of its attempts succeeded in a million steps. A constrained loop has 16 instructions at most, so a turn of
  32 steps holds a whole attempt, and then every hart gets through. The default is 64.
  Said plainly in the decision: such runs never show what a weaker machine may do, so they do not show that a program has the fences it needs (`.5`).

- ID: `MC-MULTICORE.2` — **atomicity and reservations across cores**
  Status: `pending`
  Goal: atomic widths, mixed-size accesses, reservation success/failure, overlap, external write and context cases (catalog `C16`).
  Acceptance: external invalidation events are supplied by the environment and tested, not assumed absent.

- ID: `MC-MULTICORE.3` — **the execution model, stated honestly**
  Status: `pending`
  Goal: a deterministic sequentially consistent mode, if chosen, whose produced executions satisfy the selected architecture.
  Acceptance: the report states that producing only legal executions is **not** coverage of all allowed weak behaviour — that is a separate claim with its own method (`EVD-01`, `ROADMAP.md` multicore section).

- ID: `MC-MULTICORE.4` — **interrupt delivery and fairness**
  Status: `pending`
  Goal: per-core interrupt routing and acceptance; forward-progress obligations, including what "eventually" means and how it is evidenced.
  Acceptance: a source phrase such as "eventually" carries its chosen fairness assumption and evidence method, **not** an arbitrary test timeout (`docs/CPU_ENVIRONMENT.md` §3).

- ID: `MC-MULTICORE.5` — **weak-memory exploration, if claimed**
  Status: `pending`
  Goal: select an existing operational or axiomatic checker, pin a litmus corpus, and record configuration and coverage claims.
  Acceptance: if this leaf is not done, the project does **not** claim weak-memory coverage. Silence is the honest state, not an implied pass.

- ID: `MC-MULTICORE.6` — **revalidate the affected single-core evidence**
  Status: `pending`
  Goal: apply the conservative change-impact policy — shared memory-contract and event-scheduling changes default to broad affected-profile validation (`EVD-07`).
  Acceptance: previously passing evidence touched by these changes is marked stale and re-run, not inherited.

- ID: `MC-MULTICORE.7` — **the multicore gate report**
  Status: `pending`
  Goal: generate from pinned inputs.
  Acceptance: names exactly which obligations have evidence and which are unclaimed.

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `MC-MULTICORE.1` | `active` | slice b: contract version 8, when the processor's version 3 is decided; how several harts execute is decided |

## Decisions

- `2026-12-28` (`.1`): **several harts are one sequence of whole steps, in turns of at least 32**
  ([`decision_several-harts-take-turns.md`](../decisions/decision_several-harts-take-turns.md)). The order is an input of the run.
- `2026-09-13`: multicore is a **separate CPU extension and validation milestone**. It never
  arrives merely by adding host threads (`ROADMAP.md` §1).

## Open Questions

- Which existing weak-memory checker, if any. Unresolved until `.5` is actually scoped; until
  then the coverage claim does not exist.

## Blockers

- The processor's version 3 (`P4-SYSTEM.26`): `mhartid` is in a file that every credited case pins, so the change waits until that version is decided. It blocks `.1` b and what stands on it, not the design.

## Acceptance Checklist (filled per leaf at execution time)

`MC-MULTICORE.1` slice a (`2026-12-28`, `SEMULITH-MC-0001`):

- [x] **ROOT CAUSE (the issue)** — `git grep -c 'one hart' -- profiles/rv64gc-lab-v0/contract-obligations.sexp` counts the lines that say it: the contract has one hart, and nothing said how a second one would execute beside it.
- [x] **FIX** — `docs/decisions/decision_several-harts-take-turns.md`: the order of steps, what a hart learns of the others' stores, the shortest turn, time, numbers, and what such a run does not show.
- [x] **ADDRESSED (verified)** — the trial of 2, 3 and 4 harts ends with `rc=0`: 1,230 runs right, and each of the 1,230 runs of the two controls loses counts (`target/mc/proto/result.txt`). With loops of 16 instructions, turns of 30 steps and more have a success each.
- [x] **NO REGRESSION** — no code is changed; the quick checks: `rc=0` for each (`target/mc/1a/pre.log`).
- [x] **LOCKSTEP** — the decisions' index, the tree, live documents.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-12-28` | `MC-MULTICORE.1` a | a trial with 2, 3 and 4 harts in 205 orders | no count lost with LR/SC or AMOADD; both controls lose some every time |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `MC-MULTICORE.1` a | `SEMULITH-MC-0001` | how several harts execute |

## Changelog

- `2026-09-13`: Created from `ROADMAP.md` §6 and the multicore section by `SEMULITH-TREES.3`.
- `2026-12-28`: opened with `.1` slice a (`SEMULITH-MC-0001`): several harts take turns, whole steps at a time, and a turn has at least 32 steps so that each hart gets through.
