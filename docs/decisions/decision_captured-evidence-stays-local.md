# Captured evidence stays local, and the record holds its concise outcome

- **Type:** `decision`
- **Date:** `2026-11-23`
- **Status:** `active`
- **Owner / source:** `GEN-UNTRACK.3` brief, `SEMULITH-GU-0003`. It applies [`decision_generated-artifacts-are-never-tracked.md`](decision_generated-artifacts-are-never-tracked.md) to the retained captures, under the director's rule of 2026-11-18.
answers: When the evidence captures stop being tracked, where do their bytes live, what does the record keep, and what do the credits, the gates and a fresh clone report?

## What was measured (read-only census at `c0dc1d5f`)

- 951 files leave tracking: 924 under `evidence/<case>/` (each case keeps only `case.sexp`) and 27 reference captures under `profiles/rv64gc-lab-v0/reference/`.
- The 42 case credits pin each case's `measured-experiment.sexp` and `verification.json` by sha256 and size, at those exact paths. The readers refuse a symlink and a directory on another volume.
- At every commit, PROFILE-CONSISTENCY reads the bytes through three tools and nine probes. GATE-REPORT and MATERIALS-BILL read them through the credit path. `cargo test --all` runs two CLI tests that execute one case's guest image.
- Prepared inputs and declarations regenerate offline from tracked sources, except for two legacy cases. Observations and results need the Sail 0.14 macOS-arm64 simulator, which is fetched over the network and pinned by digest. They do not regenerate byte for byte, because the receipt carries operator-supplied fields.
- On a fresh clone, which is what hosted CI runs, PROFILE-CONSISTENCY fails, GATE-REPORT and MATERIALS-BILL drift, and the two CLI tests fail.

## The decision

1. **The bytes stay where they are, ignored.** The working copies under `evidence/` and `reference/` are the ignored storage on the repository's volume that the rule asks for, and the only storage the readers accept. Untracking is `git rm --cached`. Never run `git clean -x` or `-X` here: it would delete the only copy of captures that cannot be replayed.
2. **The record keeps a concise outcome per case.** `evidence/<case>/outcome.sexp` holds:
   - the verdict of each run;
   - the digest and size of each produced file and reference capture;
   - the command that regenerates each class;
   - whether replay is possible: prepared and declared files offline, observations and results only with the pinned Sail binary, legacy prepared inputs not at all.
   It is written once from the local bytes, reviewed and tracked. The rule asks for exactly this record in place of bulk proof output.
3. **Absent is `unavailable`, never `current` and never `lapsed`.** A credit whose bytes are absent stays in the catalogue and reads "unavailable here", with its outcome's verdict and the replay it needs. A check that cannot replay names a skip and the reason. It never passes silently.
4. **No evidence bytes in fixtures.** A probe builds what it needs at test time, from tracked sources, in scratch. Its real-tree arm runs where the bytes are present.
5. **A captured case stays captured.** An outcome record marks a case as captured, so the capture scripts refuse it whether or not the bytes are present.
6. **The claim scope says what holds.** Version 1's 42 case credits were verified on the host that captured them. A fresh clone verifies their outcome records and declarations, not their captures. Captures that CI can replay, deterministic records on a reference binary pinned for the CI platform, are the structural remedy. That remedy gets a tree of its own, not a workaround here.

## How to apply

- A new capture writes its bytes under `evidence/<case>/` (ignored) and its outcome record (tracked) in the same unit. The record is
  written last, once every capture of the case is on disk (its runs, its configuration effect, its page-table comparison): the
  capture tools refuse a case that holds one, so a record closes its case. `python3 -B scripts/case_outcome.py --write --case <id>`
  writes it once from the local bytes, measuring each file's replay; `--check` re-derives every record at every commit, through
  PROFILE-CONSISTENCY (`GEN-UNTRACK.3` a, `SEMULITH-GU-0004`).
- A reader of evidence handles absence explicitly: `unavailable`, with the outcome and the replay it needs.
- Until any coordinated rewrite of published history, the last commit that tracked these files can restore a lost local copy. Nothing reads them from there.

## Addendum (2026-11-23, `GEN-UNTRACK.3` b brief, `SEMULITH-GU-0005`): what an `unavailable` credit may still credit

Measured on a scratch clone with the captures untracked: 42 of 46 credits read `lapsed`, every derived requirement status drifts, and the policy and method reviews stop. Regenerating the 42 offline cases' prepared inputs and declarations (about 1 s a case) leaves each credit missing only its measured record and receipt, and its declarations pass every source check.

- **One regeneration step.** `python3 -B scripts/case_outcome.py --regenerate` rebuilds every absent file whose recorded replay is `offline`, checks each against its record, and writes only ignored storage.
- **A third disposition.** A case credit is `unavailable` when its measured record and receipt are absent, its outcome record lists both with the credit's exact digests and sizes, and every other check holds on the files present. A present file that differs still lapses it.
- **What it credits.** An `unavailable` credit whose declarations are present and current had its sources checked on this host, so it credits a requirement's derived status, and every summary counts it apart from `current`. One whose declarations are absent credits nothing and is a finding that names the regeneration step. So a moved source lapses a credit on every host, and nothing passes silently.

This keeps point 6's scope. On a fresh clone the verdicts are the capturing host's, held by a tracked record whose digests the credit pins; the sources and declarations are checked here. The director's open question on the crediting act's authority (`decision_credit-is-a-catalogue-record.md`) is unchanged by it.
