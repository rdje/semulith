# MEMORY — resume pointer (layer A; overwrite-only, keep ≤ ~50 lines)

> The bounded layer-A resume pointer (`MEMORY_ARCHITECTURE.md` §6). OVERWRITE "Current state"
> each update — never append. This file exists **solely to point at the next action** (director
> ruling `2026-10-02`, `decision_memory-next-action-pointer`); everything durable lives in the
> layers it points to.

## How to resume

1. Read `README.md`, `MEMORY_ARCHITECTURE.md`, `TOOLBOX.md`, `DOCTRINE_ENFORCEMENT.md`.
2. Open the active tree below → its Current Frontier → the next action.
3. Durable facts: `docs/decisions/INDEX.md`. Retrievable lessons: `docs/knowledge/INDEX.md`.

## Current state

- latest_commit: derive on read with `git log -1 --format='%H %s'`.
- active_work_unit: 5 FEATURES : 1 XTASK (director 2026-10-26, `decision_alternate-port-and-features.md`). **Features since XTASK-0101: 3 of 5 (P4-0434 `.22` f1, P4-0435 `.22` f2, P4-0436 `.23` a).** Briefs and maintenance count as neither (P4-0433 was a brief).
  `ARTIFACT-CLEANUP.46` due at 2026-11-24T14:59Z (24 h after the last run), the orphan act before its four.
- pnt_status: RUNNING since 2026-11-05 on the director's word ("Go in full PNT mode until all work is exhausted."). CPU-SYSTEM read `passed` for `rv64gc-lab-v0` version 1 at `88a438c7`; a same-day finding qualifies it (`decision_the-applicable-arch-test-suites.md`). The live report reads version 2's window, `incomplete`: G-REGRESSION (the external row requires Zcd, Zicsr, Zicntr, Zifencei, which the record lacks, and an owned open item) and G-RELEASE, owned by `.22`. Version 0 stays verifiable at `194437d6`. Not yet published (a push is the director's).
- last_unit: `SEMULITH-GU-0022` (`GEN-UNTRACK.4` b: the book index and 25 materials pages untracked; CI writes them). Before it `GU-0021` (a3), `GU-0020` (a2), `GU-0019` (a1), `GU-0018` (`.4` brief), `GU-0017` (`.3` d, slices a to d done), `GU-0016` (c6, slice c closed), `GU-0015` (c5), `GU-0014` (c4), `GU-0013` (c3), `GU-0012` (c2b), `GU-0011` (c2a), `GU-0010` (c1), `GU-0009` (c brief: 8 of 9 probes fail on a clone; six sub-slices c1 to c6), `GU-0008` (b3), `GU-0007` (b2), `GU-0006` (b1), `GU-0005` to `GU-0001`, `AC-0102`, `P4-0436` (`.23` a).
- next_action: FIRST `GEN-UNTRACK` (`decision_generated-artifacts-are-never-tracked.md`), repair before features: `.4` slice c (untrack the five gate reports, −5; the GS report's tracked-source digest may move, see b3), then d (knowledge map: the hook stops staging it), e (SHARD-FREEZE on Git); brief in the leaf; clone `target/gen-untrack/gu0018/make_clone.sh` + `in_clone.sh`, link `.app-data/vendor` in a clone for `cargo xtask`), then b to e; then `.3` e (the gate scores by substring, so GREEN pins hold with a skip suffix, but RED pins counting real arms do not: e settles them) (untrack 951, re-derive the evidence family cap, fresh-clone gate green). All before `.23` b. Never `git clean -x` here. A repair lowers its ledger row in the same commit (`GENERATED-UNTRACKED` refuses a stale count). Then the rest of the tree, then two more features. First move the closed `.22` f brief, f1 and f2 records and rows to archive part 44 (`P4-SYSTEM.md` at 127,828 of 131,072 B; adapt `target/p4-system-22/f2/move_closed_records.py`). Next `.23` b, the change, modelled on `.20` c and f: the state table (five CSRs, FIOM writable in `senvcfg` and `menvcfg`), `D-CSR-SET` (38), REQ-D-CSR-SET, contract v5 superseding OB-CSR-SET, the engine, `probe_csr_author_engine.py`'s reserved list (drop `senvcfg`, `mconfigptr`), a tracked probe from `target/p4-system-22/f-brief/measure_csr_access.py` (self-looping guest) with a RED control; it lapses 42 credits, so plan their re-declaration, capture and re-issue (`.20` f brief to f3) and the recorded runs (`.20` g) before writing. Then `.23`'s engine slice, then `.22` f3 (the privileged config; candidate at `target/p4-system-22/f-brief/dut/`, the DUT header's stale "no CSR, fence.i or floating-point" sentence), f4, g, h. Then `P5-BOARD.13` (brief first). Next XTASK turn: `XTASK.13` o, `probe_div_command.py`; then `XTASK.20` (12 probes check seam applicability with an assert). Pushes wait for the 300-commit cadence (`scripts/check_push_cadence.sh --status`). Prechecks every slice, including FRONTIER-SYNC (no backticked finished or foreign leaf in an index row), GAP-CLAIM-CENSUS, TABLE-ARITY, SEAM-INTEGRITY and BOOK-INDEX (regenerate with `scripts/gen_book_index.py`). A new anchored schema pattern moves `LIVE_FACETS` in `scripts/probe_schema_token_facets.py`; a new probe seam goes in the probe and in `xtask/src/check_profile_consistency.rs`. `EVIDENCE_POLICY.md` stays untouched. New decision rows go at the end of `docs/decisions/index/part-2.md`, linking `../<file>`. A measuring guest ends in a self-loop. `P4-SYSTEM.md` at 127,828 of 131,072 B: move records first.
  GS regen after `git add`, model fragments `gen_model_book.py --unit <unit>`; run `cargo xtask check-profile-consistency` before a chain that touches probes; chain: `cargo xtask commit-unit <dir>` (~20 min; ledger-only ~8). A clone that builds with cargo needs `.app-data/vendor` linked in.
- in_flight_uncommitted: none after the normal commit workflow. CHANGELOG.md sharded again in LC-0056 (shard-0425).
- blockers: none. Gate cost ~8–19 min per commit since XTASK.8's pool (2026-10-28 chain logs; longer under
  load); the gate's self-test refused silently twice (2026-10-21, 2026-10-23) and passed on rerun —
  since a42ax the gate keeps the self-test output at target/profile-consistency-selftest.log: on the
  next REFUSED, read it first. Open for the director: the crediting act's authority and sufficiency
  (decision_credit-is-a-catalogue-record.md); the normative text it rests on is retained since a42bb.
  Raise a structural blocker (a cap, a rule whose cost dominates the work) in the first reply with
  numbers and options; it is a team decision, not a workaround.
- evidence: each leaf's record names its `target/` directory. Latest: `GEN-UNTRACK.md` .4 b (`target/gen-untrack/gu0022`), a3 (`…/gu0021`), a2 (`…/gu0020`; `xtask` compiles its root in: test RED arms here and restore), a1 (`…/gu0019`), .4 brief (`…/gu0018`), .3 d (`…/gu0017`), c6 (`…/gu0016`), c5 (`…/gu0015`), c4 (`…/gu0014`), c3 (`…/gu0013`), c2b (`…/gu0012`), c2a (`…/gu0011`), c1 (`…/gu0010`), c brief (`…/gu0009`), b3 (`…/gu0008`), b2 (`…/gu0007`), b1 (`…/gu0006`), b brief, a, brief, .2, .1 (`…/gu0005` to `…/gu0001`); `P4-SYSTEM.md` .23 a (`target/p4-system-23/a`),
  .22 f2, f1, f brief (`target/p4-system-22/<slice>`); `XTASK.md` XTASK.13 n (`target/xtask/xt0101`);
  cleanup act `target/artifact-cleanup/AC0102` (`docs/ARTIFACT_CLEANUP.md` last run `2026-11-23T14:59Z`).
- continuity: historical plans/ledger bytes, immutable task/history terminals and
  the original capture remain preserved. Read the task tree and `LIVE_STATUS.md`
  for canonical progress.
- environment: use `target/tmp` as TMPDIR. Read cleanup currency from
  `docs/ARTIFACT_CLEANUP.md` (next ~24 h after its last run);
  derive push cadence with `scripts/check_push_cadence.sh --status`.
