# The capture guard's load limit is 32, because it was measured

- **Type:** `decision`
- **Date:** `2026-11-06`
- **Status:** `active`
- **Owner / source:** `P4-SYSTEM.14` a50-3, `SEMULITH-P4-0374`; revises the guard of [`decision_sstc-delivery-needs-the-pinned-window.md`](decision_sstc-delivery-needs-the-pinned-window.md); the call is the engineer's under [`decision_findings-are-the-engineers-to-call.md`](decision_findings-are-the-engineers-to-call.md).
answers: What did the capture guard's load limit protect, what was measured, and what holds now?

## The fact / decision

1. **The limit moves from 8 to 32.** Before each case the 1-minute load must be below 32 and 50 of 50 children must spawn and reap the collector's way. The guard's other holds stay: a clean tree, frozen paths unmoved, declarations equal to their regeneration, the preflight ready, no retry, and ten minutes at most before stopping with nothing spent.
2. **What forced the question.** The seven's captures waited 2 h 20 min on 2026-11-06 while sibling projects held the host, at load 10 to 47 whenever the guard sampled it. The work itself takes ten seconds.
3. **What was measured,** on a throwaway clone of the declaration commit, so no case id was spent (`target/p4-system-14/a50-3/load-rehearsal/`):

   | Measure | Result |
   | --- | --- |
   | Captures of the seven, 30 rounds | 210 |
   | Load while they ran | 14.94 to 72.99, median 18.94; 199 at or above 16, 27 at or above 24, 26 at or above 32 |
   | Non-zero exits; `Operation not permitted` mentions | 0; 0 |
   | Seconds per capture | 1.43 to 12.86, median 1.75, beside `PROCESS_SECONDS = 30` for each of its three processes |
   | Upper bound on the refusal rate, 95% | 1.4% per capture |

4. **The real captures then ran under the new limit:** load 21.00 to 25.65, 1.2 s to 1.4 s each, `rc=0` each, and all 77 compared files byte-identical to a rehearsal made earlier on another clone.

## Why

- **A refused capture costs little and misleads nobody.** The failure this guards against is a refusal, never a false success. The case stays recoverable as a new case with a new declaration commit, and since [`decision_superseded-cases-retired.md`](decision_superseded-cases-retired.md) a spent directory can leave the tree with its history listed. Against that, the wait had no bound.
- **32, not 73.** 184 of the 210 ran below 32 and 26 above it, so the limit keeps a margin inside the measured range. One gate's self-test arm also missed at about load 35 at a50-2, unattributed.
- **The spawn probe stays,** because it measures the operation directly, where load is only a proxy.

## What this does not claim

- 0 of 210 bounds the refusal rate. It does not make the rate zero, and the call site of the load-sensitive refusal is still unidentified (`target/p4-system-14/collector-race/FINDING.md`).
- `2026-12-23`: one site is seen. In the gate, with the 15-minute load at 45, `spawn_probe` raised `PermissionError` from its `os.killpg` after `wait()` had reaped the leader (`target/xtask/xt0110/re/refused-selftest.log`). Why macOS answers EPERM there, not ESRCH, is unexplained; 1,133 later spawns at load 29 to 38 were never refused. The guard already holds and asks again, and its real-spawn test now does too.
- `2026-12-23`, the next gate: the same operation in the collector itself. `matched_gpr_collector._stop_group` treats ESRCH as done and not EPERM, so a finished run read `unavailable`, "Operation not permitted" (`target/gen-untrack/gu0067/refused-selftest.log`, at 1-minute load up to 80). Imitating one EPERM per group fails 13 of its probe's 25 tests, which is that refusal. It is a refusal, never a false success. 42 manifests pin the collector, so `P4-SYSTEM.24`'s window repairs it; until then the probes that run it ask again for up to 5 s, and an EPERM that stays still fails them. **Corrected the same day:** seven probes run it, not four. Three run it in a child Python, where the first repair did not reach, and they refused the push `SEMULITH-PUSH-0010`; `scripts/settle_killpg.py` covers both (`XTASK.26`). **Repaired in the collector on 2026-12-24** (`P4-SYSTEM.26` c): `_stop_group` itself asks again for up to 5 s, one test and two controls hold it, and `settle_killpg.py` is gone. The deadline needs `time`, so the capture review's list of admitted imports has one more name; no captured value reads a clock.
- The rehearsal's per-round digest covered `verification.json`, which carries process ids, so it cannot show the 210 rounds byte-identical. What shows bytes unmoved is narrower: three further runs of `rv64gc-priv-modes-v1` with 21 of 22 files identical and `verification.json` differing in process ids only, and the seven's real captures against their rehearsal.

## How to apply

- If a capture refuses, read its `capture.err`, trace it as `FINDING.md` says, never retry, and declare a new case.
- A load above the limit still holds for ten minutes at most and spends nothing. Re-run the guard, which skips any case already holding `verification.json`.
- **The guard is `scripts/capture_guarded.py` since a50-c2.** Every capture from a43e-4 to a50-3 used a copy under `target/`, which git does not track, so a lost `target/` would have lost the procedure. `scripts/probe_capture_guarded.py` holds its 17 guards, and it ran seven real captures end to end on a clone before it landed.
