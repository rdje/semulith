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
- active_work_unit: 5 FEATURES : 1 XTASK (director 2026-10-26, `decision_alternate-port-and-features.md`). **Features since XTASK-0110: 5 of 5 (P5-0022 to 0026): XTASK next.** Briefs and maintenance count as neither (LB-0003 was a brief).
  `ARTIFACT-CLEANUP.56` due at 2026-12-24T15:41Z (24 h after the last run), the orphan act before its four.
- pnt_status: RUNNING since 2026-11-05 on the director's word ("Go in full PNT mode until all work is exhausted."). CPU-SYSTEM read `passed` for `rv64gc-lab-v0` version 1 at `88a438c7`; a same-day finding qualifies it (`decision_the-applicable-arch-test-suites.md`). The live report reads version 2's window, `incomplete`: G-RELEASE alone, owned by `.25`; version 2 is `experimental`. Version 0 stays verifiable at `194437d6`. Published to `d2cb39e0` on 2026-12-23; its hosted Mac jobs found no runner and are to be repeated.
- last_unit: `SEMULITH-P5-0026` (`P5-BOARD.13` c2b: the board composes `rv64gc-lab-v0`). Before it `P5-0025` (c2a), `P5-0024` (c1), `P5-0023` (b), `AG-0001` (`AG-OS.1`), `P5-0022` (`.13` a), `AC-0112` (the cleanup), `PUSH-0011` (2026-12-23, `main` pushed at `d2cb39e0`), `XTASK-0111` (`XTASK.26`: a busy host no longer decides the gate's probes), `GU-0067` (`GEN-UNTRACK.14` a), `XTASK-0110` (`XTASK.13` q: two more probes judge the frozen copy), `P4-0449` (`.25` a: scripts parse under bash 3.2), `PUSH-0009` (2026-12-23, `main` pushed at `6be23b06`), `P4-0448` (`.22` h: version 2 `experimental`), `P4-0447` (`.22` g: the report judges every suite at the pin), `P4-0446` (`.22` f4: 391 arch-test files recorded, `G-REGRESSION` closed).
- next_action: PRODUCT FIRST (the user, 2026-12-07). `GEN-UNTRACK.14` b (the board's files into `generated/`, ruled 2026-12-22; brief first) next. `P5-BOARD.13` closes with `.25` b. `.25` b, version 2's acceptance, needs run 51368485544 whole and green: its two macOS jobs were cancelled unstarted (GitHub had no Mac runner) and are repeated with `gh run rerun --failed`; `.24` (the Sail override's `Svbare`) waits for a contract window; the hosted matrix needs a push (the director's). `GEN-UNTRACK` `.13` is parked: slice a in `git stash` and `target/gen-untrack/gu0064/slice-a-parked.patch`, b (the empty ledger) not begun; untrack a new class in the commit that declares it; next push: director's call; keep `.materials/riscv/pinned-v20260120/`; NEVER edit `schema/references.sexp`, `scripts/retain_div_statement.py`, `scripts/experiment_artifacts.py`, `scripts/run_workload_campaign.py` (`SEL-ABI` pins it) or any file the untracked `evidence/*/dependencies.sexp` pin (`grep` them, never `git grep`): 42 credits lapse. A fresh clone runs `make refs`, `make sources`, `selections.py … --regenerate` (exit 3 without clang 21), `regenerate_excerpts.py --acquire`, `case_outcome.py --regenerate`, `make generated` (the Makefile says so). All before `.23` b. Never `git clean -x` here. A repair lowers its ledger row in the same commit (`GENERATED-UNTRACKED` refuses a stale count). Then the rest of the tree, then two more features. Next XTASK turn: `XTASK.13`'s two property probes (`target/xtask/xt0110/plan.md`); then `XTASK.20` (12 probes check seam applicability with an assert). Pushes wait for the 300-commit cadence (`scripts/check_push_cadence.sh --status`). Prechecks every slice, including FRONTIER-SYNC (no backticked finished or foreign leaf in an index row), GAP-CLAIM-CENSUS, TABLE-ARITY, SEAM-INTEGRITY and BOOK-INDEX (regenerate with `scripts/gen_book_index.py`). A new anchored schema pattern moves `LIVE_FACETS` in `scripts/probe_schema_token_facets.py`; a new probe seam goes in the probe and in `xtask/src/check_profile_consistency.rs`. `EVIDENCE_POLICY.md` stays untouched. New decision rows go at the end of `docs/decisions/index/part-2.md`, linking `../<file>`. A measuring guest ends in a self-loop. `P4-SYSTEM.md` at 125,828 of 131,072 B: move records first.
  GS regen after `git add`, model fragments `gen_model_book.py --unit <unit>`; run `cargo xtask check-profile-consistency` before a chain that touches probes; chain: `cargo xtask commit-unit <dir>` (~20 min; ledger-only ~8). A clone that builds with cargo needs `.app-data/vendor` linked in.
- in_flight_uncommitted: none after the normal commit workflow. CHANGELOG.md sharded again in P4-0449 (shard-0435).
- blockers: none. Gate cost ~8–19 min per commit since XTASK.8's pool (2026-10-28 chain logs; longer under
  load); the gate's self-test refused silently twice (2026-10-21, 2026-10-23) and passed on rerun —
  since a42ax the gate keeps the self-test output at target/profile-consistency-selftest.log: on the
  next REFUSED, read it first. Open for the director: the crediting act's authority and sufficiency
  (decision_credit-is-a-catalogue-record.md); the normative text it rests on is retained since a42bb.
  Raise a structural blocker (a cap, a rule whose cost dominates the work) in the first reply with
  numbers and options; it is a team decision, not a workaround.
- evidence: each leaf's record names its `target/` directory. Latest: `GEN-UNTRACK.md` .14 a (`target/gen-untrack/gu0067`, census `…/gu0066`), .13 brief (`target/gen-untrack/gu0063`), .11 (`…/gu0062`), .10 b (`…/gu0061`), c (`…/gu0056`), a (`…/gu0049`), census (`…/gu0048`), .7 c to brief (`…/gu0045` to `…/gu0038`); `XTASK.md` XTASK.24 (`target/xtask/xt0107`), XTASK.23 (`…/xt0106`, brief `…/xt0105`); `GEN-UNTRACK.md` .3 e2 (`target/gen-untrack/gu0031`), e1 (`…/gu0030`); .4 e3 (`…/gu0029`); `XTASK.md` XTASK.22 (`target/xtask/xt0103`); .4 e2 (`…/gu0028`), e1 (`…/gu0027`), c (`…/gu0023`; one `gu00NN` per unit back to `gu0001`), a2 (`xtask` compiles its root in: test RED arms here and restore), b brief, a, brief, .2, .1 (`…/gu0005` to `…/gu0001`); `P4-SYSTEM.md` .23 a (`target/p4-system-23/a`),
  .22 f2, f1, f brief (`target/p4-system-22/<slice>`); `XTASK.md` XTASK.13 n (`target/xtask/xt0101`);
  cleanup act `target/artifact-cleanup/AC0112` (`docs/ARTIFACT_CLEANUP.md` last run `2026-12-23T15:41Z`).
- continuity: historical plans/ledger bytes, immutable task/history terminals and
  the original capture remain preserved. Read the task tree and `LIVE_STATUS.md`
  for canonical progress.
- environment: use `target/tmp` as TMPDIR. Read cleanup currency from
  `docs/ARTIFACT_CLEANUP.md` (next ~24 h after its last run);
  derive push cadence with `scripts/check_push_cadence.sh --status`.
