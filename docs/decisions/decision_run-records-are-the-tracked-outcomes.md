# A run's record is the tracked outcome, not a generated artifact

- **Type:** `decision`
- **Date:** `2026-12-01`
- **Status:** `active`
- **Owner / source:** `GEN-UNTRACK.8` brief, `SEMULITH-GU-0046` (evidence `target/gen-untrack/gu0046`), under
  [`decision_generated-artifacts-are-never-tracked.md`](decision_generated-artifacts-are-never-tracked.md) point 5. The
  call is the workflow's to make (the director delegated such calls on 2026-11-06); it lands last, in `.8` c, so that the
  director can overrule it first.

answers: The census declared the campaign, portability, hosted-matrix and selection records generated. Are they
artifacts to untrack, or the concise outcomes the rule asks the repository to keep?

## The fact / decision

The eleven records of one run or one measurement stay tracked: the two `act4.sexp`, `workload.sexp`, the two
`hosted-matrix.sexp`, the two `portability.sexp` and the four `selections/*.selection.sexp`. They are the concise
outcomes point 5 requires, exactly as each case's `outcome.sexp` is, and `.8` c removes their five ignore patterns and
ledger rows. The three compiled objects beside the selections (`abi-lp64{,d,f}.o`) and the 42 owned rv64gc expectations
are generated, and leave tracking.

## Why

- **What they hold.** Measured on all eleven: verdicts, digests, host and tool identities and the command that re-runs the
  record. None holds copied output: no trace, signature dump, log or ELF. The bulk they summarise is untracked already:
  the suite clone, the reference binaries, the stores' traces, the hosted run's logs.
- **What replays them.** Nothing tracked does. A campaign needs Sail, spike and the pinned toolchain, and a hosted record
  names one run of a service that drops its logs after a time. The record is what stays, so an untracked record would
  leave every clone, and the published history, with no outcome at all, and once the service drops the run, no copy
  anywhere but one host's disk. The rule asks the opposite: record concise outcomes and regeneration commands, and
  preserve unique data.
- **The precedent.** `.gitignore` already keeps each case's `outcome.sexp` tracked by name, as "the concise outcome", while
  everything else in the case directory is ignored ([`decision_captured-evidence-stays-local.md`](decision_captured-evidence-stays-local.md)).
  A campaign's record is the same thing for a suite.
- **The census's error.** `.1` declared the class "run receipts and records" by name and location, not by what the files
  hold. The objects and the expectations are outputs; the records are not.
- **Rejected.** Untracking the records and keeping a verdict line in `gate.sexp`: every clone would lose the per-test rows
  RECORD-SCHEMA re-derives counts from, and the hosted run's identity. Treating them as captures, `unavailable` on a clone:
  a capture is the bulk an outcome vouches for, and these are the outcome.

## How to apply

- A record of one run or measurement is tracked when it holds only verdicts, digests, identities and its re-run command.
  A record that copies output (a trace, a dump, a log, an image) is a capture: its bytes stay local, and a concise
  outcome is tracked in its place.
- The objects are rebuilt by the pinned toolchain where it is present, each bound by the digest `SEL-ABI` pins, and read
  `unavailable` where it is not (`.8` b). The expectations are written by `make sources` before the guests' modules
  (`.8` a).
- `rv64i-lab-v0`'s three records stay inside the dossier digest `netboard-lab-v0/board.sexp` pins, so the pin does not move.

## Outcome: the 42 expectations are generated (2026-12-01, `GEN-UNTRACK.8` a)

`SEMULITH-GU-0047` untracked the 42 owned expectations: `make sources` writes them with
`scripts/gen_owned_expectations.py`, from the guests' sources, before the guests' modules. Untracking them showed that
CITATION-QUOTES and DOSSIER-SCHEMA listed their documents from Git's index alone, so they judged fewer documents and stayed
green. Both now read the step's list too, and `GEN-UNTRACK.12` settles the class for every gate that lists from the index
before `.8` b. The eleven records are unchanged until `.8` c.

## Outcome: the three objects are rebuilt by their pins (2026-12-02, `GEN-UNTRACK.8` b)

`SEMULITH-GU-0051` untracked the three objects beside `SEL-ABI`. `scripts/selections.py --regenerate` keeps an object
that holds the bytes the record pins; otherwise the pinned clang builds all three under `target/tmp`, and they are
installed only when each equals its pin. Without that clang it writes nothing and exits 3, and hosted CI, which has
none, accepts exit 3 alone. The record is the voucher: an object absent here and pinned by it is not read again, every
other fact is, and the credit reads `unavailable` with its sources checked. `scripts/requirement_status.py` now credits
such a selection as it credits a case whose captures are absent; it had credited a selection only when `current`. A
present object that differs still lapses the credit. On this host the rebuild is byte for byte the tracked objects. Last
comes `.8` c: the records' patterns and ledger rows go.

## Outcome: the records are tracked outcomes (2026-12-02, `GEN-UNTRACK.8` c)

`SEMULITH-GU-0052` removed the five ignore patterns that had declared the eleven records generated, and their five
ledger rows. With `.gitignore` as it was, `git ls-files -ci` listed the 11; without the patterns it lists 0, and no
other rule meets them. GENERATED-UNTRACKED reads 0 generated paths still tracked, in 0 ledger rows: the repair debt the
rule of 2026-11-18 found is paid. No one overruled the choice before it landed.
