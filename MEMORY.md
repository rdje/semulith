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
- active_work_unit: 5 FEATURES : 1 XTASK (director 2026-10-26, `decision_alternate-port-and-features.md`). **Features since XTASK-0109: 5 of 5 (P4-0444 `.23` f2, P4-0445 to P4-0448 `.22` f3 to h): an XTASK slice is next.** Briefs and maintenance count as neither (LB-0003 was a brief).
  `ARTIFACT-CLEANUP.55` due at 2026-12-23T13:45Z (24 h after the last run), the orphan act before its four.
- pnt_status: RUNNING since 2026-11-05 on the director's word ("Go in full PNT mode until all work is exhausted."). CPU-SYSTEM read `passed` for `rv64gc-lab-v0` version 1 at `88a438c7`; a same-day finding qualifies it (`decision_the-applicable-arch-test-suites.md`). The live report reads version 2's window, `incomplete`: G-RELEASE alone, owned by `.25`; version 2 is `experimental`. Version 0 stays verifiable at `194437d6`. Published to `6be23b06` on 2026-12-23.
- last_unit: `SEMULITH-P4-0449` (`.25` a: every shell script parses under bash 3.2). Before it `PUSH-0009` (2026-12-23, `main` pushed at `6be23b06`), `P4-0448` (`.22` h: version 2 `experimental`), `P4-0447` (`.22` g: the report judges every suite at the pin), `P4-0446` (`.22` f4: 391 arch-test files recorded, `G-REGRESSION` closed), `P4-0445` (`.22` f3: the arch-test configuration generated), `AC-0111` (the cleanup), `AC-0110` (the harness's fsmonitor daemon exempt by ruling), `P4-0444` (`.23` f2; `.23` done). Before it `XTASK-0109`, `P4-0443` (`.23` f1: ACT4, the workload and rv64gc's portability measured again on the grown engine; GS 2 of 10 open). 
- next_action: PRODUCT FIRST (the user, 2026-12-07). The XTASK turn first (`XTASK.13`'s next probe), then `P5-BOARD.13` (brief first). Then the generated files that sit beside sources move into one ignored `generated/` directory (the user, 2026-12-22; a leaf to open in `GEN-UNTRACK`; census in `target/gen-untrack/gu0066`). `.25` b, version 2's acceptance, needs one more push (the user's word): run 51207808715's macOS jobs failed, and the record needs the whole run; `.24` (the Sail override's `Svbare`) waits for a contract window; the hosted matrix needs a push (the director's). `GEN-UNTRACK` `.13` is parked: slice a in `git stash` and `target/gen-untrack/gu0064/slice-a-parked.patch`, b (the empty ledger) not begun; untrack a new class in the commit that declares it; next push: director's call; keep `.materials/riscv/pinned-v20260120/`; NEVER edit `schema/references.sexp`, `scripts/retain_div_statement.py`, `scripts/experiment_artifacts.py`, `scripts/run_workload_campaign.py` (`SEL-ABI` pins it) or any file the untracked `evidence/*/dependencies.sexp` pin (`grep` them, never `git grep`): 42 credits lapse. A fresh clone runs `make refs`, `make sources`, `selections.py … --regenerate` (exit 3 without clang 21), `regenerate_excerpts.py --acquire`, `case_outcome.py --regenerate`, `make generated` (the Makefile says so). All before `.23` b. Never `git clean -x` here. A repair lowers its ledger row in the same commit (`GENERATED-UNTRACKED` refuses a stale count). Then the rest of the tree, then two more features. Next XTASK turn: `XTASK.13`'s next probe, case by case; then `XTASK.20` (12 probes check seam applicability with an assert). Pushes wait for the 300-commit cadence (`scripts/check_push_cadence.sh --status`). Prechecks every slice, including FRONTIER-SYNC (no backticked finished or foreign leaf in an index row), GAP-CLAIM-CENSUS, TABLE-ARITY, SEAM-INTEGRITY and BOOK-INDEX (regenerate with `scripts/gen_book_index.py`). A new anchored schema pattern moves `LIVE_FACETS` in `scripts/probe_schema_token_facets.py`; a new probe seam goes in the probe and in `xtask/src/check_profile_consistency.rs`. `EVIDENCE_POLICY.md` stays untouched. New decision rows go at the end of `docs/decisions/index/part-2.md`, linking `../<file>`. A measuring guest ends in a self-loop. `P4-SYSTEM.md` at 125,828 of 131,072 B: move records first.
  GS regen after `git add`, model fragments `gen_model_book.py --unit <unit>`; run `cargo xtask check-profile-consistency` before a chain that touches probes; chain: `cargo xtask commit-unit <dir>` (~20 min; ledger-only ~8). A clone that builds with cargo needs `.app-data/vendor` linked in.
- in_flight_uncommitted: none after the normal commit workflow. CHANGELOG.md sharded again in P4-0449 (shard-0435).
- blockers: none. Gate cost ~8–19 min per commit since XTASK.8's pool (2026-10-28 chain logs; longer under
  load); the gate's self-test refused silently twice (2026-10-21, 2026-10-23) and passed on rerun —
  since a42ax the gate keeps the self-test output at target/profile-consistency-selftest.log: on the
  next REFUSED, read it first. Open for the director: the crediting act's authority and sufficiency
  (decision_credit-is-a-catalogue-record.md); the normative text it rests on is retained since a42bb.
  Raise a structural blocker (a cap, a rule whose cost dominates the work) in the first reply with
  numbers and options; it is a team decision, not a workaround.
- evidence: each leaf's record names its `target/` directory. Latest: `GEN-UNTRACK.md` .13 brief (`target/gen-untrack/gu0063`), .11 (`…/gu0062`), .10 b (`…/gu0061`), c (`…/gu0056`), a (`…/gu0049`), census (`…/gu0048`), .7 c to brief (`…/gu0045` to `…/gu0038`); `XTASK.md` XTASK.24 (`target/xtask/xt0107`), XTASK.23 (`…/xt0106`, brief `…/xt0105`); `GEN-UNTRACK.md` .3 e2 (`target/gen-untrack/gu0031`), e1 (`…/gu0030`); .4 e3 (`…/gu0029`); `XTASK.md` XTASK.22 (`target/xtask/xt0103`); .4 e2 (`…/gu0028`), e1 (`…/gu0027`), c (`…/gu0023`; one `gu00NN` per unit back to `gu0001`), a2 (`xtask` compiles its root in: test RED arms here and restore), b brief, a, brief, .2, .1 (`…/gu0005` to `…/gu0001`); `P4-SYSTEM.md` .23 a (`target/p4-system-23/a`),
  .22 f2, f1, f brief (`target/p4-system-22/<slice>`); `XTASK.md` XTASK.13 n (`target/xtask/xt0101`);
  cleanup act `target/artifact-cleanup/AC0111` (`docs/ARTIFACT_CLEANUP.md` last run `2026-12-22T13:45Z`).
- continuity: historical plans/ledger bytes, immutable task/history terminals and
  the original capture remain preserved. Read the task tree and `LIVE_STATUS.md`
  for canonical progress.
- environment: use `target/tmp` as TMPDIR. Read cleanup currency from
  `docs/ARTIFACT_CLEANUP.md` (next ~24 h after its last run);
  derive push cadence with `scripts/check_push_cadence.sh --status`.
