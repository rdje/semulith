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
  `ARTIFACT-CLEANUP.45` due at 2026-11-17T01:09Z (24 h after the last run), the orphan act before its four.
- pnt_status: RUNNING since 2026-11-05 on the director's word ("Go in full PNT mode until all work is exhausted."). CPU-SYSTEM read `passed` for `rv64gc-lab-v0` version 1 at `88a438c7`; a same-day finding qualifies it (`decision_the-applicable-arch-test-suites.md`). The live report reads version 2's window, `incomplete`: G-REGRESSION (the external row requires Zcd, Zicsr, Zicntr, Zifencei, which the record lacks, and an owned open item) and G-RELEASE, owned by `.22`. Version 0 stays verifiable at `194437d6`. Not yet published (a push is the director's).
- last_unit: `SEMULITH-P4-0436` (`.23` a: G-OBLIGATIONS open, owned by `.23`, report 3 of 10 open; measured: OB-CSR-SET pinned in frozen contract v0, so the set needs contract v5; all 42 credited cases pin `state.sexp`, and a dry run changing it lapses 42 of 46 credits, the 4 selection credits stay). Before it `P4-0435` (`.22` f2), `P4-0434` (`.22` f1), `P4-0433` (`.22` f brief).
- next_action: two more features. First move the closed `.22` f brief, f1 and f2 records and rows to archive part 44 (`P4-SYSTEM.md` at 127,828 of 131,072 B; adapt `target/p4-system-22/f2/move_closed_records.py`). Next `.23` b, the change, modelled on `.20` c and f: the state table (five CSRs, FIOM writable in `senvcfg` and `menvcfg`), `D-CSR-SET` (38), REQ-D-CSR-SET, contract v5 superseding OB-CSR-SET, the engine, `probe_csr_author_engine.py`'s reserved list (drop `senvcfg`, `mconfigptr`), a tracked probe from `target/p4-system-22/f-brief/measure_csr_access.py` (self-looping guest) with a RED control; it lapses 42 credits, so plan their re-declaration, capture and re-issue (`.20` f brief to f3) and the recorded runs (`.20` g) before writing. Then `.23`'s engine slice, then `.22` f3 (the privileged config; candidate at `target/p4-system-22/f-brief/dut/`, the DUT header's stale "no CSR, fence.i or floating-point" sentence), f4, g, h. Then `P5-BOARD.13` (brief first). Next XTASK turn: `XTASK.13` o, `probe_div_command.py`. Pushes wait for the 300-commit cadence (`scripts/check_push_cadence.sh --status`). Prechecks every slice, including FRONTIER-SYNC (no backticked finished or foreign leaf in an index row), GAP-CLAIM-CENSUS, TABLE-ARITY, SEAM-INTEGRITY and BOOK-INDEX (regenerate with `scripts/gen_book_index.py`). A new anchored schema pattern moves `LIVE_FACETS` in `scripts/probe_schema_token_facets.py`; a new probe seam goes in the probe and in `xtask/src/check_profile_consistency.rs`. `EVIDENCE_POLICY.md` stays untouched. New decision rows go at the end of `docs/decisions/index/part-2.md`, linking `../<file>`. A measuring guest ends in a self-loop. `P4-SYSTEM.md` at 127,828 of 131,072 B: move records first.
  GS regen after `git add`, model fragments `gen_model_book.py --unit <unit>`; run `cargo xtask check-profile-consistency` before a chain that touches probes; chain: `cargo xtask commit-unit <dir>` (~20 min; ledger-only ~8). A clone that builds with cargo needs `.app-data/vendor` linked in.
- in_flight_uncommitted: none after the normal commit workflow. CHANGELOG.md sharded again in LC-0056 (shard-0425).
- blockers: none. Gate cost ~8–19 min per commit since XTASK.8's pool (2026-10-28 chain logs; longer under
  load); the gate's self-test refused silently twice (2026-10-21, 2026-10-23) and passed on rerun —
  since a42ax the gate keeps the self-test output at target/profile-consistency-selftest.log: on the
  next REFUSED, read it first. Open for the director: the crediting act's authority and sufficiency
  (decision_credit-is-a-catalogue-record.md); the normative text it rests on is retained since a42bb.
  Raise a structural blocker (a cap, a rule whose cost dominates the work) in the first reply with
  numbers and options; it is a team decision, not a workaround.
- evidence: `docs/tasks/P4-SYSTEM.md` .23 a (`target/p4-system-23/a`), .22 f2 (`target/p4-system-22/f2`), f1 (`target/p4-system-22/f1`), f brief (`target/p4-system-22/f-brief`); archive part 42 .22 b, a, brief; `docs/tasks/XTASK.md` XTASK.13 m (`target/xtask/xt0100`); archive part 43 .22 e, d, c (`target/p4-system-22/<slice>`); archive part 41 .21 b, a, brief, .20 h (`target/p4-system-21/<slice>`, `target/p4-system-20/h`); archive part 40 .20 g2, g1, g brief, f3, f2, f1, f brief, e, e brief (`target/p4-system-20/g2`, `…/g1`, `…/g-brief`, `…/f3`, `…/f2`, `…/f1`, `…/f-brief`, `…/e`, `…/e-brief`); `docs/tasks/XTASK.md` XTASK.13 l (`target/xtask/xt0093`); `docs/tasks/XTASK.md` XTASK.18 (`target/xtask/xt0091`); `docs/tasks/P4-SYSTEM.md` .20 brief (`target/p4-system-20/brief`); `docs/tasks/P5-BOARD.md` .13 brief (`target/p5-board-13/brief`); `docs/tasks/P4-SYSTEM.md` .19 a (`target/p4-system-19/a`), .18 c2b and c2a (`target/p4-system-18/c2`), .18 c1 (`target/p4-system-18/c`), .18 b (`target/p4-system-18/b`, `target/hosted-matrix/42418631491`), .18 a, .14 a51-14 … a43c-1 (`target/p4-system-14/<slice>`; a43e-0 in `…/a43e`, a43c-1 in `…/a43c`); archive part 30 a43e-0, a43b-c1, a43d-3; part 27 a43b-3h … a43b-3d, part 26 a43b-3c, 3b, 3a; `docs/tasks/XTASK.md` XTASK.13 e, d, c, b6, b5 (`target/xtask/xt0082`, `xt0081`, `xt0080`, `xt0079`, `xt0078`);
  `docs/tasks/XTASK.md` XTASK.6 slices 6a–6i (`target/xtask/xt0005` … `xt0010`, `xt0013` … `xt0015`: before/, after/);
  XTASK.4 slice 4a and the inventories (`target/xtask/xt0004`: inventory.md, drivers.md, findings.md);
  `docs/tasks/P4-SYSTEM.md` .14 a42ba, a42ay, a42ax;
  usage-text fix `target/artifact-cleanup/AC0099`; rollover `target/artifact-cleanup/AC0098`; cleanup act `target/artifact-cleanup/AC0101` (`docs/ARTIFACT_CLEANUP.md` last run `2026-11-16T01:09Z`).
- continuity: historical plans/ledger bytes, immutable task/history terminals and
  the original capture remain preserved. Read the task tree and `LIVE_STATUS.md`
  for canonical progress.
- environment: use `target/tmp` as TMPDIR. Read cleanup currency from
  `docs/ARTIFACT_CLEANUP.md` (next ~24 h after its last run);
  derive push cadence with `scripts/check_push_cadence.sh --status`.
