# The rv64gc-lab-v0 release decision, version 2: experimental, until a native x86-64 host runs its engine

- **Type:** `decision`
- **Date:** `2026-12-22`
- **Status:** `active`
- **Owner / source:** `P4-SYSTEM.22` slice h, `SEMULITH-P4-0448`. Recorded by the workflow under [`decision_a-release-decision-is-held-to-the-report.md`](decision_a-release-decision-is-held-to-the-report.md) item 4; the call is the engineer's under [`decision_findings-are-the-engineers-to-call.md`](decision_findings-are-the-engineers-to-call.md).
answers: Is rv64gc-lab-v0 version 2 accepted, what keeps it experimental, what changed since version 1, and what would accept it?

## The decision

```lisp
(release (unit "rv64gc-lab-v0") (version "2") (outcome "experimental") (dossier-sha256 "ce56c98c0a44a4b35ef8804393584404d3ac2ea9ba32167abe0306467cea404c"))
```

Version 2, the dossier with the digest above, is **experimental**. Nine of the ten axes are green, and `CPU-SYSTEM` reads `incomplete` with `G-RELEASE` open.

## What keeps it from being accepted

`docs/EVIDENCE_AND_GATES.md` §7 makes both native host architectures mandatory, and says a profile without one "remains experimental until the check is completed". The hosted run on record, 43659032609, measured version 1's engine. `P4-SYSTEM.23` has since grown the CSR set from 33 to 38, so that run no longer covers this one. Here the x86-64 leg is carried by Rosetta on an arm64 host: the same tests and the same digest manifest pass, on a translated host.

A hosted run needs a push. The cadence is 300 commits and stood at 125 on 2026-12-22, and an earlier push is the director's to approve.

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

## What it authorizes

Nothing new. Version 1's acceptance at `88a438c7`, qualified, is what authorized board implementation, and `P5-BOARD.13` can re-base the netboard on this unit's live contract. A board on an *accepted* processor waits for the acceptance below.

## How to apply

- Read the verdict from `profiles/rv64gc-lab-v0/GS-REPORT.md`, never from this page alone.
- `P4-SYSTEM.25` accepts it: after the next push, record the hosted run over this engine, change the outcome, and pin the dossier's digest again. If the engine has moved by then, the local runs come first.
- Versions 0 and 1 stay verifiable at `194437d6` and `88a438c7`.
