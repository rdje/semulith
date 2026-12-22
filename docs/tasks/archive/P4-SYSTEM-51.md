# P4-SYSTEM ordinary history — part 51

Ordinary, directly readable task history: the complete record of the closed unit `.22` f3 and its
acceptance rows, retained verbatim from `docs/tasks/P4-SYSTEM.md` as staged for `SEMULITH-P4-0446` on top of commit
`e11c8a4ec1686c356256fcc4f7f4d30ab08767c0` (2 contiguous spans, in source order, one anchor each). The live tree keeps one pointer for each record
and one for each row span; earlier closed records are in parts 13–50 and the retained live-containment records. Relative
links inside the retained text are written from `docs/tasks/`, their original base. No seal, reader or inverse map is
involved: moving closed records verbatim into an ordinary archive part is the task family's standing mechanism
(decision_containment-reset, 2026-10-21); `.22` f4, SEMULITH-P4-0446.

| Span | Bytes | SHA256 |
| --- | --- | --- |
| record .22 f3 | 3275 | `d0eb6cdcf9cb554a6347c5f365820802e9f62d55fbf14478ea4a4f4af582a664` |
| acceptance rows .22 f3 | 1032 | `4ee16d7227f3acdbd48839eb2d0034056b629e901a45c74a2318cddb879ff6f9` |

From the repository root:

```
shasum -a 256 <(sed -n '<first>,<last>p' docs/tasks/archive/P4-SYSTEM-51.md)   # a span, by its line range
```

<a id="22-f3"></a>

### .22 f3 / SEMULITH-P4-0445: the privileged configuration, generated from the unit's facts, and every unprivileged suite recorded under it (completed)

Feature 2 of 5 after XTASK-0109 (evidence `target/p4-system-22/f3`). **The generator:** the framework compiles its boot, its
trap handlers and its CSR paths from the macros `rvtest_config.h` defines, and an undefined one compiles a feature out.
`scripts/gen_act4_config.py` holds one rule per macro, each reading `profile.sexp`, `state.sexp` or `sources.sexp` and
writing its fact beside the value. `make sources` writes both units' headers, ignored by Git; the runner refuses a stale
one, and refuses a macro the framework or a test asks about that has no rule (55 asked). **Why facts:** with
`S_SUPPORTED` dropped by hand, `Svbare_Svbare_Smode-00` still passed on all three models, since all three ran the same
weaker program. The campaign cannot see a wrong macro; the self-test pins both headers and what each fact moves, and the
gate row's `act4/` digest covers the header. **The boot:** `RVMODEL_BOOT_TO_MMODE`, defined blank, bypassed the framework's
own CSR setup; it goes. The `senvcfg` trap f2 named is gone since `.23`. **Measured:** 331 of 331 unprivileged files in the
11 suites (318,162 slots), and rv64i's 51, each three-way with equal trap counts. **The runner** takes files in parallel
(`--jobs`, 4 by default; 115 s for the 331), on one private copy of the engine: concurrent `cargo run`s kill each other
(11 of 300 starts, `Killed: 9`; `docs/knowledge/two-cargo-runs-of-one-binary-race.md`). Its step budget is Sail's count plus
10,000, no longer four times it: the 55 previewed files took 37 s instead of 92 with the same results, and a budget 2
steps short is refused, never passed. **Found and fixed:** the CLI's
counting allocator had no `alloc_zeroed`, so every run wrote its whole 2 GiB region (2,151 MB resident for a 1,000-step
run); it now takes the system's lazy zeroed pages, the counts unchanged. In the workload campaign spike runs on in the halt
loop to its limit of 10,000,000 instructions and writes a 1.36 GB trace per workload, which the shared reader took whole
(stopped at 3,854 MB); it now reads line by line (973 MB for the campaign, the record moving only its date). Bounding
spike by Sail's count would cut that to 79 MB and 9 s, but `SEL-ABI`, credited and taken once, pins
`run_workload_campaign.py`, so that edit was measured and taken back. The hand-written headers left `UDB_MXLEN_64`
undefined on 64-bit units, so failure diagnostics compiled their RV32 path. The workload's start file includes
`act4/rvmodel_macros.h`, which its gate row did not cover: covered now, and the four workloads run again. **For f4,
previewed over the 55 privileged files:** 47 pass as they stand. Two `satp_access` files fail because the matched Sail
override says `Svbare` is not supported while `state.sexp` declares MODE 0, so Sail ignores each Bare write; with it
declared both pass and nothing else moves. In the other 6 semulith equals Sail and only the control pair differs, in
exactly the cause a misaligned atomic reports (spike 6 and 4, Sail 7 and 5: `D-ATOMIC-MISALIGN`'s latitude).
**Room:** the closed `.23` f1 and f2 records and rows move verbatim to `archive/P4-SYSTEM-50.md`.

<a id="acceptance-rows-22-f3"></a>

## acceptance-rows-22-f3

- [x] `.22` f3 **ROOT CAUSE** — at `0c58269b`: `grep -c 'S_SUPPORTED 1' profiles/rv64gc-lab-v0/act4/rvtest_config.h` → 0 and `RVMODEL_BOOT_TO_MMODE` defined blank, so the privileged suites could not link; the record held 7 of the 11 suites its row requires (`**no** — the record holds no `tests/rv64i/Zcd``).
- [x] `.22` f3 **ADDRESSED** — `gen_act4_config --self-test: 23 pass / 0 fail`; `run_act4_campaign: recorded profiles/rv64gc-lab-v0/act4.sexp (331 test rows)` and `… rv64i-lab-v0/act4.sexp (51 test rows)`; GS `Open axes (2 of 10)`; a hand-edited header → `REFUSED … is not what rv64gc-lab-v0's facts say now`, rc=2; a rule removed → `REFUSED … no rule for UDB_TIME_CSR_IMPLEMENTED`, rc=2.
- [x] `.22` f3 **NO REGRESSION** — `run_act4_campaign --self-test: 24 pass / 0 fail`; one and three jobs give byte-identical output (`target/p4-system-22/f3/wip/j1.out`, `j3.out`); the workload campaign 4 of 4; `cargo test -p semulith-verify` green with the allocation pins (114 steps, 114 allocations) unchanged.

