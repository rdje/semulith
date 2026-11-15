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
- active_work_unit: 5 FEATURES : 1 XTASK (director 2026-10-26, `decision_alternate-port-and-features.md`). **XTASK-0093 (`XTASK.13` l) took the turn after five features (`.20` d, e, f1, f2, f3); the next five are `.20` g1, g2 and h (done), then two more.** Briefs and maintenance count as neither.
  `ARTIFACT-CLEANUP.44` due at 2026-11-16T00:45Z (24 h after the last run), the orphan act before its four.
- pnt_status: RUNNING since 2026-11-05 on the director's word ("Go in full PNT mode until all work is exhausted."). CPU-SYSTEM read `passed` for `rv64gc-lab-v0` version 1 at `88a438c7` (`SEMULITH-P4-0421`), **but a same-day finding qualifies it** (`.21` brief, `SEMULITH-P4-0422`, `decision_the-applicable-arch-test-suites.md`): 13 applicable arch-test files (Zcd, Zicsr, Zicntr, Zifencei) never ran, and the report judges G-REGRESSION by kinds. Version 0 stays verifiable at `194437d6` (same gap, noted). Not yet published (a push is the director's).
- last_unit: `SEMULITH-P4-0422` (`.21` brief, ledger-only: the census of the pin's suites, the root cause, the call; `.22` opened). Before it `P4-0421` (`.20` h: version 1 accepted; `.20` done; records e brief to g2 in `archive/P4-SYSTEM-40.md`; `P5-BOARD.13` unblocked).
- next_action: feature 4 of 5, `P4-SYSTEM.21` slice a: in `build_cpusystem`, an owned `open` item opens its axis (self-test arm, RED first; the controls' base state carries an open G-RELEASE item, so read `_selftest` before changing the rule); `gate.sexp` opens G-REGRESSION and G-RELEASE owned by `.22`; `identity.sexp` version 2; version 1's decision status superseded; the claim pages (README, `claim-scope.md`, `models.md`, `plan/p4.md`, `plan/p5-p7.md`, the unit book's `evidence.md`/`gaps.md`, ARCHITECTURE's snapshot line) say version 1 was accepted at `88a438c7` and is qualified. Feature 5: `.21` b (the record held to declared suites). Then `XTASK.13` m; then `.22` and `P5-BOARD.13` (brief first). Pushes wait for the 300-commit cadence (`scripts/check_push_cadence.sh --status`). Prechecks every slice, including FRONTIER-SYNC (no backticked finished or foreign leaf in an index row), TABLE-ARITY and SEAM-INTEGRITY. `EVIDENCE_POLICY.md` stays untouched. Credit catalogue: 64,011 of 65,536 B. New decision rows go at the end of `docs/decisions/index/part-2.md`, linking `../<file>`. README's routes cap is 4,864 B (4,836 used).
  GS regen after `git add`, model fragments `gen_model_book.py --unit <unit>`; run `cargo xtask check-profile-consistency` before a chain that touches probes; chain: `cargo xtask commit-unit <dir>` (~20 min; ledger-only ~8). A clone that builds with cargo needs `.app-data/vendor` linked in.
- in_flight_uncommitted: none after the normal commit workflow. CHANGELOG.md sharded again in LC-0056 (shard-0425).
- blockers: none. Gate cost ~8–19 min per commit since XTASK.8's pool (2026-10-28 chain logs; longer under
  load); the gate's self-test refused silently twice (2026-10-21, 2026-10-23) and passed on rerun —
  since a42ax the gate keeps the self-test output at target/profile-consistency-selftest.log: on the
  next REFUSED, read it first. Open for the director: the crediting act's authority and sufficiency
  (decision_credit-is-a-catalogue-record.md); the normative text it rests on is retained since a42bb.
  Raise a structural blocker (a cap, a rule whose cost dominates the work) in the first reply with
  numbers and options; it is a team decision, not a workaround.
- evidence: `docs/tasks/P4-SYSTEM.md` .21 brief (`target/p4-system-21/brief`), .20 h (`target/p4-system-20/h`); archive part 40 .20 g2, g1, g brief, f3, f2, f1, f brief, e, e brief (`target/p4-system-20/g2`, `…/g1`, `…/g-brief`, `…/f3`, `…/f2`, `…/f1`, `…/f-brief`, `…/e`, `…/e-brief`); `docs/tasks/XTASK.md` XTASK.13 l (`target/xtask/xt0093`); `docs/tasks/XTASK.md` XTASK.18 (`target/xtask/xt0091`); `docs/tasks/P4-SYSTEM.md` .20 brief (`target/p4-system-20/brief`); `docs/tasks/P5-BOARD.md` .13 brief (`target/p5-board-13/brief`); `docs/tasks/P4-SYSTEM.md` .19 a (`target/p4-system-19/a`), .18 c2b and c2a (`target/p4-system-18/c2`), .18 c1 (`target/p4-system-18/c`), .18 b (`target/p4-system-18/b`, `target/hosted-matrix/42418631491`), .18 a, .14 a51-14 … a43c-1 (`target/p4-system-14/<slice>`; a43e-0 in `…/a43e`, a43c-1 in `…/a43c`); archive part 30 a43e-0, a43b-c1, a43d-3; part 27 a43b-3h … a43b-3d, part 26 a43b-3c, 3b, 3a; `docs/tasks/XTASK.md` XTASK.13 e, d, c, b6, b5 (`target/xtask/xt0082`, `xt0081`, `xt0080`, `xt0079`, `xt0078`);
  `docs/tasks/XTASK.md` XTASK.6 slices 6a–6i (`target/xtask/xt0005` … `xt0010`, `xt0013` … `xt0015`: before/, after/);
  XTASK.4 slice 4a and the inventories (`target/xtask/xt0004`: inventory.md, drivers.md, findings.md);
  `docs/tasks/P4-SYSTEM.md` .14 a42ba, a42ay, a42ax;
  usage-text fix `target/artifact-cleanup/AC0099`; rollover `target/artifact-cleanup/AC0098`; cleanup act `target/artifact-cleanup/AC0097` (`docs/ARTIFACT_CLEANUP.md` last run `2026-11-13T20:58Z`).
- continuity: historical plans/ledger bytes, immutable task/history terminals and
  the original capture remain preserved. Read the task tree and `LIVE_STATUS.md`
  for canonical progress.
- environment: use `target/tmp` as TMPDIR. Read cleanup currency from
  `docs/ARTIFACT_CLEANUP.md` (next ~24 h after its last run);
  derive push cadence with `scripts/check_push_cadence.sh --status`.
