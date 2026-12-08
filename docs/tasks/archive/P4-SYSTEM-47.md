# P4-SYSTEM ordinary history — part 47

Ordinary, directly readable task history: the complete record of the closed unit `.23` b3 and its acceptance rows,
retained verbatim from `docs/tasks/P4-SYSTEM.md` as staged for `SEMULITH-P4-0441` on top of commit `8c5c096943c98ebe9f7010c9cf6a5532a1d39326`
(2 contiguous spans, in source order, one anchor each). The live tree keeps one pointer for the record and one for the
row span; earlier closed records are in parts 13–46 and the retained live-containment records. Relative links inside the
retained text are written from `docs/tasks/`, their original base. No seal, reader or inverse map is involved: moving
closed records verbatim into an ordinary archive part is the task family's standing mechanism
(decision_containment-reset, 2026-10-21); `.23` d, SEMULITH-P4-0441.

| Span | Bytes | SHA256 |
| --- | --- | --- |
| record .23 b3 | 1600 | `6bc7a2ce2febd43386c203a90a5f8b50b50523acbbdf16a8c2351dbeccd88bc0` |
| acceptance rows .23 b3 | 1084 | `d6b02bcdb3473e10c2e0369808b06fda7f79513cc249d58779bfb9a6baa76f22` |

From the repository root:

```
shasum -a 256 <(sed -n '<first>,<last>p' docs/tasks/archive/P4-SYSTEM-47.md)   # a span, by its line range
```

<a id="23-b3"></a>

### .23 b3 / SEMULITH-P4-0439: the engine is held to Sail on every CSR access, and the 13 places they may differ are named (completed)

Feature, per the design above (evidence `target/p4-system-23/b3`). **Before:** no tracked check compared the engine with
the pinned reference CSR by CSR; the `.22` f brief's prototypes did, by hand. **The probe**, `scripts/probe_csr_engine_sail.py`:
144 guests over 48 CSRs from M, S and U, 1296 accesses, one outcome per access on each side. On HEAD's engine,
`0 differ, 72 named residual (13 residuals)` (`green.out`; each named access's two answers in `residuals.out`).
**RED, b1's parent engine** (`build_parent.sh`: `b11ec8d0`'s workspace with its own state table generated, built into
scratch): `40 differ`: the four identity registers' 20 reads (the reset value and four read-backs each), `senvcfg`'s nine accesses in M and in S, and `menvcfg`'s two FIOM read-backs, nothing else (`red-parent.out`). **Gate controls:** `sail-vendorid` 5 differ, the five `mvendorid` reads; `sail-medeleg` 2, two
`medeleg` read-backs; `residual-dropped` 9, `mcountinhibit`'s nine accesses; `residual-stale` 1. `writable_fiom` false
is no control: Sail refuses it, "FIOM may only be read-only zero when satp.MODE is always Bare". **Absent Sail:** every
arm reads `144 skipped (absent here)` with rc 0 (`absent.out`, the binary lookup patched to fail). Each arm writes its
Sail configuration into its own scratch, since the gate runs the arms at once. The reference row names the 13. The
closed `.23` a record and rows and `.14` a20's record move verbatim to archive part 45.

<a id="acceptance-rows-23-b3"></a>

## acceptance-rows-23-b3

- [x] `.23` b3 **ROOT CAUSE** — nothing tracked held the engine to the pinned Sail per CSR access: `git grep -l 'reference_binary\|run_rv64gc_sail' -- xtask scripts/probe_*.py` named no probe that runs both on a CSR, and the `.22` f brief's measurement that found the missing five was a scratch script. On b1's parent engine the probe reads `40 differ`.
- [x] `.23` b3 **ADDRESSED** — `python3 -B scripts/probe_csr_engine_sail.py` rc=0 → `CSR-ENGINE-SAIL: 144 guests over 48 CSRs from M, S and U, 1296 accesses: 0 differ, 72 named residual (13 residuals)`; the four controls rc=1 with 5, 2, 9 and 1 differ; absent Sail → `144 skipped (absent here)` rc=0.
- [x] `.23` b3 **NO REGRESSION** — the probe through its own engine build `0 differ` (`green-default.out`); `cargo test -p xtask` `47 passed; 0 failed`; `DERIVED-COUNTS` arms 1816 -> 1818; `CSR-AUTHOR-ENGINE: 120 write cases over 28 CSRs and 144 reserved accesses, 0 differ`; no tracked guest, state or case input moved (`git diff --stat` names none under `profiles/rv64gc-lab-v0/guests`, `state.sexp` or `evidence/`).

