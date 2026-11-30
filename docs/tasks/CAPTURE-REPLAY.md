# CAPTURE-REPLAY: captures that hosted CI can replay

## Metadata

- Tree ID: `CAPTURE-REPLAY`
- Status: `proposed`
- Roadmap lane: evidence integrity — the structural remedy named by
  `docs/decisions/decision_captured-evidence-stays-local.md` (point 6)
- Depends on: `GEN-UNTRACK.3` (done: the captures are untracked, each case keeps a tracked outcome record)
- Created: `2026-11-30`
- Owner: repo-local workflow

## Goal

A capture whose verdict a host without the capturing machine's bytes can re-derive. Today the observations and
results of the 44 retained cases come from live runs of a Sail 0.14 macOS-arm64 simulator, fetched over the network
and pinned by digest in `profiles/rv64gc-lab-v0/retained/sail-identity.sexp`, and they are not byte-reproducible: each
receipt carries operator-supplied fields. So version 1's 42 case credits were verified on the host that captured them,
and a fresh clone, hosted CI included, verifies their outcome records and declarations, not their captures. This tree
makes the compared bytes deterministic and the reference binary available on the CI platform, so CI replays a case and
checks its verdict against the tracked outcome record.

## Non-Goals

- Re-tracking any capture. The bytes stay ignored local storage (`decision_generated-artifacts-are-never-tracked.md`).
- Rewriting a written-once outcome record, or rerunning a capture in place: a replay is a check, and a correction is a
  new case.
- Widening a credit before a replay has been measured on a second host.

## Acceptance Criteria

- The bytes a replay compares are deterministic: two runs on two hosts give the same digests, measured.
- A reference binary for the CI platform is pinned by digest and fetched by a recorded command.
- Hosted CI replays at least one recorded case; its verdict equals the outcome record's, and a differing byte refuses.
- The claim scope states what the replay verifies, and no more.

## Task Tree

- ID: `CAPTURE-REPLAY`
  Status: `proposed`
  Goal: hosted CI re-derives a retained case's verdict from tracked inputs and a pinned reference binary.
  Children: `CAPTURE-REPLAY.1`

- ID: `CAPTURE-REPLAY.1` — **brief: what stops a replay today**
  Status: `pending`
  Goal: measure, read-only, which receipt fields are operator-supplied and which bytes a verdict rests on; whether Sail
  0.14's traces are byte-identical across runs and across platforms; whether a pinned build of the reference exists for
  the CI platform (`scripts/fetch_references.sh`); and what one case costs to replay in CI. Then slice the tree.
  Acceptance: the measurements and a design, recorded here, with the slices named.

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `CAPTURE-REPLAY.1` | `pending` | the brief comes first; the tree waits behind `GEN-UNTRACK` and the feature route |

## Decisions

- `2026-11-30`: opened by `SEMULITH-CR-0001`, the unit after `GEN-UNTRACK.3` e2 (`SEMULITH-GU-0031`), when the captures
  left tracking, as the decision that untracked them requires. Its own unit, because TASK-ACCEPTANCE judges every staged
  tree beside a code change and this tree's boxes are unticked.

## Open Questions

- None yet; the brief raises them.

## Blockers

- None.

## Acceptance Checklist (leaf CAPTURE-REPLAY.1)

[Evidence requirements](../TASK_TREE_README.md#acceptance-checklist-required-for-any-leaf-that-lands-a-code-change).

- [ ] **REPRODUCE / ISSUE** — pending: the brief's measurement of what a replay cannot re-derive today.
- [ ] **ROOT CAUSE (WHY + WHERE)** — pending.
- [ ] **FIX** — pending.
- [ ] **ADDRESSED (verified)** — pending.
- [ ] **NO REGRESSION** — pending.
- [ ] **LOCKSTEP** — pending.

## Changelog

- `2026-11-30`: tree created, proposed (`SEMULITH-CR-0001`).
