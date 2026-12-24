# The netboard-lab-v0 release decision: accepted, as finite evidence within its declared limits

- **Type:** `decision`
- **Date:** `2026-12-24`
- **Status:** `active`
- **Owner / source:** `P5-BOARD.18`, `SEMULITH-P5-0042`. Recorded by the workflow under [`decision_a-release-decision-is-held-to-the-report.md`](decision_a-release-decision-is-held-to-the-report.md) item 4; the call is the engineer's under [`decision_findings-are-the-engineers-to-call.md`](decision_findings-are-the-engineers-to-call.md).
answers: Is the board netboard-lab-v0 accepted, on what evidence, within which limits, and what does the acceptance authorize?

## The decision

```lisp
(release (unit "netboard-lab-v0") (version "0") (outcome "accepted") (dossier-sha256 "4ab749c131ee7878369fd648cdfafc216897ba2f211a11226223d881e02c411c"))
```

`netboard-lab-v0` version 0, the dossier with the digest above, is **accepted**: gate `BOARD` reads `passed` over it, all five axes green, and this decision does not go past what that report shows. The report verifies this record at every commit. It stops standing the moment the dossier changes.

## What it rests on

| Question of the gate | Answer |
| --- | --- |
| Is the processor the accepted one? | `rv64gc-lab-v0` version 2, by its dossier's digest; its own gate reads `passed` |
| Do the devices keep what they promise? | all 74 requirements of the two devices are implemented or do not apply, and each of the 148 checks their contracts declare is a test |
| Does the composition hold? | each of the processor's 10 assumptions is answered once, and the laboratory's programs give the same steps on the board |
| Does firmware work on it? | four probes reach both devices, and a fault planted at any access of a probe is given to its owner |
| Is it decided, with limits? | this record, and the limits below |

The evidence and the model have one author, so two reviewers who had not written them read the board before this decision: one the network chip against its datasheet, one the serial port, the board, the command and the documents. They found seven differences in the network chip and a dozen errors in the command and the documents, all in rare settings and none in the basic path. Each is repaired or declared, with a test that failed before (`P5-BOARD.19`). What was written after that reading has been read by its author alone.

## What it does not say

`board-gate.sexp` declares the limits as `limit` forms and the report lists them. In short: no timer and no interrupt controller, so no Linux; the network chip on its 32-bit bus; recorded input instead of a live network or console; and tests on one arm64 Mac, natively and as x86-64 code under Rosetta, with no native x86-64 host.

An accepted board is not a proof that its documents describe a real board. There is none: this is a laboratory board, made of a processor, memory and two devices whose manuals are public.

## What it authorizes

`ROADMAP.md` P5: "At this point, a compatible archogen-generated OS may enter its own integration gate without waiting for Linux or the full computer." Archogen's first machine needs a timer, which this board does not have; that is `P5-BOARD.15`.

## The rule that came with it

The board's definition states its status, and the platform export hands that status to other programs. Until this step the only word it could state was `experimental`. It can now read `accepted`, and the report refuses to be written for a board that says so while its gate does not agree. So a change to an accepted board needs a new decision, or the word `experimental` back, in the same commit.

## How to apply

- Read the verdict from the report `make generated` writes, `generated/profiles/netboard-lab-v0/BOARD-REPORT.md`, never from this page alone.
- After any change to a file under `profiles/netboard-lab-v0/`: read the new digest from the report, judge the change, and record it here with a new version, or set `(status experimental)`.
