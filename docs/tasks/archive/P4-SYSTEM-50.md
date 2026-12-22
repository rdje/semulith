# P4-SYSTEM ordinary history — part 50

Ordinary, directly readable task history: the complete records of the closed units `.23` f1 and f2 and their
acceptance rows, retained verbatim from `docs/tasks/P4-SYSTEM.md` as staged for `SEMULITH-P4-0445` on top of commit
`f1ea7edf8987deeec6232f6b6b3ef628ddd92b01` (4 contiguous spans, in source order, one anchor each). The live tree keeps one pointer for each record
and one for each row span; earlier closed records are in parts 13–49 and the retained live-containment records. Relative
links inside the retained text are written from `docs/tasks/`, their original base. No seal, reader or inverse map is
involved: moving closed records verbatim into an ordinary archive part is the task family's standing mechanism
(decision_containment-reset, 2026-10-21); `.22` f3, SEMULITH-P4-0445.

| Span | Bytes | SHA256 |
| --- | --- | --- |
| record .23 f2 | 1174 | `316fade6647383612d49b497c319a48ae4adbfa5342122639a10467aa324b0f7` |
| record .23 f1 | 1848 | `5d82afb0313102c4d934563afa8150e7836bec114e224fc1cfbe247846f190d0` |
| acceptance rows .23 f2 | 961 | `1aeb70108fdafda74dd3db43f3a2e03fa61c90588b13fad1c483d302c06840db` |
| acceptance rows .23 f1 | 1471 | `47794abd179f21cf45d97027ae037b6c7640e55e99ac1db7dfc9e6e9cd0dda5d` |

From the repository root:

```
shasum -a 256 <(sed -n '<first>,<last>p' docs/tasks/archive/P4-SYSTEM-50.md)   # a span, by its line range
```

<a id="23-f2"></a>

### .23 f2 / SEMULITH-P4-0444: rv64i's portability record measured again, and the leaf closes (completed)

Feature 1 of 5 after XTASK-0109 (evidence `target/p4-system-23/f2`). **Measured again** on `bae03887`: rv64i's four legs
in 1 h 42 min, native arm64 `cargo test --all` 580 passed, the manifest over the unit's 49 guests `3fbc498e…`
(unchanged: the 49 guests' traces did not move), byte-identical under Rosetta, Miri and big-endian powerpc64 green. **The gate:** rv64i's three portability rows
cover the grown engine by digest, their statements naming this slice; the hosted row keeps its digest (no hosted run).
rv64i's GC report reads G-PORTABILITY green again, its two other open axes `G-CONTRACT` and `G-OBLIGATIONS` as before.
The netboard's pin on rv64i's dossier digest moves again, deliberately, and the board's artifacts are regenerated.
**The leaf closes:** the CSR set is the pinned minimum of 38 under contract v5, its 42 cases credited again, and every
recorded run the move lapsed measured again on the grown engine, except the hosted matrix, which needs a push.
**Room:** the closed `.23` e record and rows move verbatim to `archive/P4-SYSTEM-49.md`.

<a id="23-f1"></a>

### .23 f1 / SEMULITH-P4-0443: the recorded runs measured again on the grown engine, and rv64gc's portability axis closes (completed)

Feature 5 of 5 after XTASK-0108 (evidence `target/p4-system-23/f`, `plan.md`). **The finding:** b1 grew the state module
and the CSR-SET guest, and `LAB-BENCH.2` b threaded the hart's observer through `exec_rv64gc`, so
`crates/semulith-core/src` moved from `350fe8bd` to `d7146139` and the rv64gc guest table from `71cfe2a0` to `80fa02b4`:
every record covering them read as measured before this engine (GS: ACT4, the workload and the three portability
rows; GC: ACT4 and the portability rows). **Measured again** on `dfd99368`: ACT4 rv64gc 318 of 318 files (316,016
slots), rv64i 51 of 51, the workload 4 of 4, each record moving its date; the ACT4 notes gain the runner's trap-count
check written since (each file's stores to `rvtest_trap_count` equal Sail's). rv64gc's four legs in 1 h 44 min: native
arm64 `cargo test --all` 580 passed, the manifest over the 210 guests `d9045306…` (the grown CSR-SET guest moved
it from `0aaf081f…`), byte-identical under Rosetta, Miri and big-endian powerpc64 green. **The gate:** those six rows
cover the grown engine by digest, their statements naming this slice; the open G-PORTABILITY item leaves: GS open 2 of
10 (G-REGRESSION, `.22`'s; G-RELEASE). **Not re-run:** the hosted matrix, whose CI run needs a push, the director's call;
G-PORTABILITY does not need it (any current row evidences a kind; the Rosetta leg evidences x86-64), G-RELEASE's native
x86-64 leg does, and `.22` owns that. rv64i's portability record is f2's. **Found:** the netboard pins rv64i's
dossier digest, which the ACT4 re-run moved (`b7803c7b` to `533729dd`), so `gen_platform.py` refused the stale pin;
it is re-pinned deliberately and the board's artifacts regenerated, as `.20` g2 did.

<a id="acceptance-rows-23-f2"></a>

## acceptance-rows-23-f2

- [x] `.23` f2 **ROOT CAUSE** — at `bae03887`: rv64i's GC report reads `G-PORTABILITY` not evidenced, its three portability rows `**no** — the record covers another `crates/semulith-core/src``, the rows pinning `350fe8bd3aaac5a64bccae737f5cc91a699c9329e2c3129c128db16d3da583ec` and `gate_report.py --covers` giving `d7146139d730a15c20dd1c88e996f1a1e0e5f7eae64ca69422301f1e9ca678b9`.
- [x] `.23` f2 **ADDRESSED** — `portability: passed (native=green, x86-64=green (Rosetta translation; the manifest agrees byte-identically), miri=green, cross-endian=green)`, `cargo test --all` 580 passed, manifest `3fbc498e…` over 49 guests (`target/p4-system-23/f2/portability-rv64i.log`); GC `Open axes: G-CONTRACT, G-OBLIGATIONS`.
- [x] `.23` f2 **NO REGRESSION** — the hosted row keeps its digest; the record's diff is its date, counts and digests (`git diff --stat profiles/`); `GATE-REPORT: ok`, `RECORD-SCHEMA: ok` in the staged prechecks and the commit gate.

<a id="acceptance-rows-23-f1"></a>

## acceptance-rows-23-f1

- [x] `.23` f1 **ROOT CAUSE** — at `dfd99368`: GS `Open axes (3 of 10): G-REGRESSION, G-PORTABILITY, G-RELEASE` and six rows `**no** — the record covers another `crates/semulith-core/src``; `python3 -B scripts/gate_report.py --covers crates/semulith-core/src` → `(sha256 "d7146139d730a15c20dd1c88e996f1a1e0e5f7eae64ca69422301f1e9ca678b9")` against the rows' `350fe8bd3aaac5a64bccae737f5cc91a699c9329e2c3129c128db16d3da583ec`, the guest table `80fa02b4d000db9b81fa0acf4f8446e78e8446db7e1dec619c05b3a5d35d9e9d` against `71cfe2a0…`.
- [x] `.23` f1 **ADDRESSED** — `run_act4_campaign: recorded profiles/rv64gc-lab-v0/act4.sexp (318 test rows)`, `… rv64i-lab-v0/act4.sexp (51 test rows)`, `run_workload_campaign: recorded profiles/rv64gc-lab-v0/workload.sexp (4 workload rows)`, each `every verdict is pass and every signature agrees`; `portability: passed (native=green, x86-64=green (Rosetta translation; the manifest agrees byte-identically), miri=green, cross-endian=green)`, manifest `sha256 d90453069e267bfee5ef68bc54e660522af1786a054b4b9c65a4e42bb274164e` over 210 guests (target/p4-system-23/f/*.log); GS `Open axes (2 of 10): G-REGRESSION, G-RELEASE`.
- [x] `.23` f1 **NO REGRESSION** — each record's diff is its date and, for ACT4, the runner's trap-count sentence (`git diff --stat profiles/`); the hosted-matrix rows and rv64i's portability rows keep their digests; `GATE-REPORT: ok`, `RECORD-SCHEMA: ok` in the staged prechecks and the commit gate.

