# CHANGELOG shard — SEMULITH-GU-0008 … SEMULITH-P4-0432

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-GU-0008 (leaf GEN-UNTRACK.3 slice b3) — the GS report and the model book read a credit whose capture is absent here as credited, and say so

`gate_report.py` counts a case whose credit is `unavailable` with its sources checked as G-TRACE evidence, labelled `(unavailable here: its outcome record vouches)`; `gen_model_book.py` reads it `credited, … (unavailable here)` and takes a case with an outcome record as captured. On a scratch clone without the captures the GS verdict now reads this host's (3 open axes, G-TRACE green) and the cases page no longer reads every case `declared`; on this host both outputs are unchanged, and the 25 materials fragments re-pin the generator's digest.

## SEMULITH-GU-0007 (leaf GEN-UNTRACK.3 slice b2) — the policy review reads a vouched absent capture as `unavailable`, and never hides a failure behind it

`review_div_policy.py` reads a case whose receipt and measured record are absent, listed by its outcome record and where the finite method stopped, as `unavailable`: each leg that needs the capture quotes the record, the others are measured on the files present, a failing present part stays `pending`, and an absent offline file refuses naming `--regenerate`. On a scratch clone with the captures untracked, PROFILE-CONSISTENCY's `--every-retained` run reads 42 `unavailable`, 0 findings, rc=0; this host reads as before. The method review names a missing prepared input's path. Found on the way: two policy seams read RED through an assert, not their test (`XTASK.20` owns the 12 other probes).

## SEMULITH-GU-0006 (leaf GEN-UNTRACK.3 slice b1) — one step rebuilds what tracked sources can, and an absent capture reads `unavailable`, never `lapsed`

`case_outcome.py --regenerate` rebuilds each absent offline file through its own tool and writes it only when it equals its record. A case credit whose results are absent and vouched for by its outcome record reads `unavailable`, and credits a requirement only when its declarations were checked here; otherwise it is a finding naming the step. A simulated fresh clone: 42 drift before the step, none after; this host is unchanged.

## SEMULITH-GU-0005 (leaf GEN-UNTRACK.3 slice b brief) — on a fresh clone 42 credits lapse; an `unavailable` credit will credit only with its sources checked

Measured on a scratch clone with the captures untracked: 42 of 46 credits lapse, 42 statuses drift, the policy and method reviews exit 2, the model book and the GS report drift. Regenerating the offline cases' inputs and declarations leaves each credit missing only its results. Design: `case_outcome.py --regenerate`, a third credit disposition `unavailable`, which credits a requirement only when its declarations were checked here; sub-slices b1 to b3.

## SEMULITH-GU-0004 (leaf GEN-UNTRACK.3 slice a) — each captured case keeps a tracked outcome record, and a recorded case is never captured again

`schema/case-outcome.sexp` and `scripts/case_outcome.py`: 44 records hold each run's verdict, the re-derived effect and walk outcomes, and every one of 951 files' size, digest and measured replay (300 offline, 615 reference-binary, 36 unavailable); `--check` re-derives them at every commit through PROFILE-CONSISTENCY, and absence reads `unavailable`. The four capture tools refuse a recorded case; the input census declares the 23rd slot, so the family cap now holds 47 cases until slice e.

## SEMULITH-GU-0003 (leaf GEN-UNTRACK.3 brief) — captured evidence stays local; the record holds a concise outcome per case

Read-only census: 951 capture files, read at every commit by PROFILE-CONSISTENCY (three tools, nine probes), GATE-REPORT and MATERIALS-BILL, and by two CLI tests; the 42 case credits pin results that only a pinned macOS Sail binary produced and that do not regenerate byte for byte. Design: bytes stay in place, ignored; a tracked `outcome.sexp` per case; absent reads `unavailable`; slices a to e, `.4` before e.

## SEMULITH-GU-0002 (leaf GEN-UNTRACK.2) — `GENERATED-UNTRACKED`: a forced addition of a generated path is refused by name, at commit and in CI

The 44th project doctrine judges the index against the repository's own ignore rules: every tracked generated path falls under a repair-ledger row whose count is exactly what git decides, and the ledger never grows across its history; fourteen self-test arms; fired RED on a copy of the real index.

## SEMULITH-GU-0001 (leaf GEN-UNTRACK.1) — generated artifacts leave Git: the rule adopted, 1,055 tracked outputs declared and owned

The director's rule of 2026-11-18 adopted in `CLAUDE.md`, `COMMIT.md`, a decision and a book page; census 1,188 generated of 3,312 tracked files; 34 ignore rules declare 1,055 of them, each rule a row of the shrink-only `doctrine/generated_repair_ledger.tsv` owned by `.3` to `.8`.

## SEMULITH-AC-0102 (leaf ARTIFACT-CLEANUP.45) — the recurring cleanup

At 7 d 13 h, on a clean tree with `handoff: OK`: the orphan act removed 5 incremental directories (387,729,055 B), the guarded core the 6 approved files (15,781,925 B), residue 0; 13 unrecorded kept; scratch repositories the 4 known keepers; `.46` opened.

## SEMULITH-P4-0436 (leaf P4-SYSTEM.23 slice a) — the report holds the CSR set open, and growing it lapses 42 of the 46 credits

The manifest opens G-OBLIGATIONS, owned by `.23`, so CPU-SYSTEM reads 3 of 10 axes open; `.22`'s stale G-REGRESSION statement says what the record lacks. Measured: OB-CSR-SET is pinned in frozen contract v0 (the set needs a contract v5), every credited case pins `state.sexp`, and a dry run changing it lapses 42 of 46 credits, so `.23` is a re-capture window like version 1's.

## SEMULITH-P4-0435 (leaf P4-SYSTEM.22 slice f2) — the runner compares every trap, absorbed ones included, with Sail's

Each ACT4 experiment compares semulith's stores to the framework's `rvtest_trap_count` with Sail's, so a trap the M handler absorbs outside the signature still has to agree; under the f brief's candidate config `I-add-00` now fails by name (35 stores against 34, the `senvcfg` trap), and under the tracked config one file of each of the 11 suites agrees; the closed `.22` c to e records moved to archive part 43.

## SEMULITH-P4-0434 (leaf P4-SYSTEM.22 slice f1) — the runner and the report read privileged files, and the runner runs only the files that apply

A file's suite is its stem up to the first `-` or `_`; privileged suites live under `tests/priv/`, `${XLEN}` in MARCH resolves to the unit's XLEN, and `--all`/`--record` take each suite's applicable files from the slice-b judge (`--list` prints them): the 11 unprivileged suites list their old globs, the privileged ones the judge's 55, all of which build; `gate_report.py` reads a privileged row's suite by the same rule.

## SEMULITH-P4-0433 (leaf P4-SYSTEM.22 f brief) — the privileged boot passes three-way and hides a trap, and the CSR set is below its pinned minimum

A candidate privileged config passes three files three-way, but the engine traps the boot's `senvcfg` write where Sail does not, and the framework absorbs that outside the signature. Measuring each access found five required registers and `menvcfg.FIOM` missing from `D-CSR-SET`; new leaf `.23` owns the fix (`decision_the-csr-set-meets-its-pinned-minimum.md`), a fall-through artifact in the 2026-11-14 record is corrected, f splits into f1 to f4, and the closed `.22` records moved to archive part 42.

## SEMULITH-XTASK-0101 (leaf XTASK.13 slice n) — the capture-retention probe builds its runtime from a frozen copy

`probe_div_capture_retention.py` read 50 live files into its controls' runtimes; that data is now a frozen copy (515,872 B from 40518d3b, each file named `.frozen` so no tree-wide scanner judges it) beside the live tool, live reads 50 → 25, the rest traced to `probe_div_command.py`'s helper, the next slice.

## SEMULITH-P4-0432 (leaf P4-SYSTEM.22 slice e) — Zicntr runs three-way and agrees, under its own reference configuration

Neither reference implemented Zicntr as invoked (Sail trap loop at the first `cycle` read, spike faulting); the Zicntr suite now carries its own reference configuration, the counters case's Sail overlay (its pinned config, byte for byte) and spike `rv64gc_zicntr`, and both files pass three-way; every other suite unchanged; a workload-runner regression caught and fixed before commit.

