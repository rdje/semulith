# The rv64gc-lab-v0 release decision, version 2: accepted, as finite evidence within its declared limits

- **Type:** `decision`
- **Date:** `2026-12-23` (recorded as experimental on `2026-12-22`)
- **Status:** `active`
- **Owner / source:** `P4-SYSTEM.25` slice b, `SEMULITH-P4-0450`; first recorded, as experimental, by `P4-SYSTEM.22` slice h, `SEMULITH-P4-0448`. Recorded by the workflow under [`decision_a-release-decision-is-held-to-the-report.md`](decision_a-release-decision-is-held-to-the-report.md) item 4; the call is the engineer's under [`decision_findings-are-the-engineers-to-call.md`](decision_findings-are-the-engineers-to-call.md).
answers: Is rv64gc-lab-v0 version 2 accepted, on what evidence, within which limits, what changed since version 1, and what does the acceptance authorize?

## The decision

```lisp
(release (unit "rv64gc-lab-v0") (version "2") (outcome "accepted") (dossier-sha256 "fac48259b10a1b0ab9f91d5435e30f80cac41a64cf420f0c3500d8523a8e832c"))
```

`rv64gc-lab-v0` version 2, the dossier with the digest above, is **accepted**: gate `CPU-SYSTEM` reads `passed` over it, all ten axes green, and this decision does not go past what that report shows. The report verifies this record at every commit. It stops standing the moment the dossier changes.

## What it waited for

`docs/EVIDENCE_AND_GATES.md` §7 makes both native host architectures mandatory. Version 2 was recorded as experimental on 2026-12-22 with nine axes green, because the hosted run on record, 43659032609, had measured version 1's engine. The director approved the pushes that a new run needed.

Hosted run 51368485544, on commit `d2cb39e0`, passed whole on 2026-12-23: `cargo test --all` natively on x86-64 and on arm64, 584 tests on each, and the digest manifest over the 210 guests identical on both and equal to this laboratory's record (`d9045306…`); Miri natively and on big-endian powerpc64, 179 tests each. The engine, the definitions and the guests of that commit are this tree's.

| Run | On | What happened |
| --- | --- | --- |
| 51207808715 | `6be23b06` | both x86-64 jobs passed; both macOS jobs stopped before any test, at a script Apple's bash 3.2 cannot parse (repaired, slice a) |
| 51368485544 | `d2cb39e0` | no Mac runner was free, and GitHub cancelled the macOS jobs unstarted; asked for again, this unit's passed on attempt 3 and `rv64i-lab-v0`'s on attempt 7 |

Every cancelled job had run 0 steps, so no result was discarded: the passing results are all of one commit.

## What version 2 changed

| Item | Owner | What moved |
| --- | --- | --- |
| The gate's regression measure | `P4-SYSTEM.21`, `.22` g | an owned open item opens its axis; the report judges all 83 arch-test suites at the pin against the unit's facts, not the ones a row names |
| The CSR set | `P4-SYSTEM.23` | the pinned architecture's minimum of 38, under contract version 5; the engine held to Sail on every CSR access; 42 cases captured again and credited again |
| The external campaign | `P4-SYSTEM.22` c to f4 | 391 files in 23 suites, from 318 in 7: every file at the pin that applies, 55 of them privileged, under a configuration generated from the unit's facts |
| The recorded runs | `P4-SYSTEM.23` f | the arch-test campaign, the workloads and the four local portability legs measured again on the grown engine |

## Found on the way

- **An `experimental` decision used to pass the gate.** With nine axes green, the report read `passed` under it, though §7 asks for an accepted artifact. No decision ever did: versions 0 and 1 were `accepted`. The report now reads `incomplete`, and a control holds it.
- **A limit had gone stale.** `gate.sexp` said the hosted run matched this dossier's engine, untrue since `P4-SYSTEM.23` b1. It now says what the run measured.

## The capability limits

`gate.sexp` declares them as `limit` forms and the report lists them. In short: finite evidence on named inputs; one hart, with no boot, multicore or weak-memory exploration; one pinned reference whose ancestry is unexamined; `wfi`'s stall and injected suboperation faults uncredited; the ABI as the pinned compiler builds it; device regions checked on fixtures, with no program run on the board that declares two; no interrupt source; and one hosted run as the native x86-64 leg.

## What it authorizes

`ROADMAP.md` P5 asks for a board on an accepted CPU contract. `netboard-lab-v0` composes version 2 under contract version 5 since `SEMULITH-P5-0026`, and `P5-BOARD.13` closes with this decision. The board itself stays experimental: gate `BOARD` has not run. This is not a conformance claim; RISC-V International has certified nothing here.

## How to apply

- Read the verdict from `profiles/rv64gc-lab-v0/GS-REPORT.md`, never from this page alone.
- Any edit of the dossier moves its digest, `gate.sexp` included. The next change is a new version with its own decision (`P4-SYSTEM.24` holds its list).
- Version 2 is the dossier at commit `ea249325` (`SEMULITH-P4-0450`). The live report reads version 3's window since `P4-SYSTEM.26` a. Versions 0 and 1 stay verifiable at `194437d6` and `88a438c7`.
