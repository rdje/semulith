# What is claimed, and what is not

This page exists because the difference between *"we built an emulator"* and *"this exact
profile behaves as this exact specification revision permits, and here is the evidence"* is the
entire value of the project. Getting that difference wrong once costs more than every feature
gained by overstating it.

## Claimed today

**One processor profile was accepted: `rv64gc-lab-v0` version 2, on 2026-12-23 at commit `ea249325`.** There, gate `CPU-SYSTEM` reads `passed`
over its dossier, all ten axes green, and the release decision (`decision_release-rv64gc-lab-v0-version-2.md`) pins
that dossier's digest. The live tree is version 3's window (`P4-SYSTEM.26`), and its report reads `incomplete`: the engine
changed on 2026-12-24, and every recorded run is measured again before a new decision. The generated report, `profiles/rv64gc-lab-v0/GS-REPORT.md` (the unit's own
book shows it), verifies the decision at every commit, so a claim cannot outlive the bytes it was
made about. Its regression axis holds all 391 arch-test files that apply, and hosted run 51368485544 ran its engine
natively on x86-64 and arm64: 584 tests on each, and the same digests over the 210 guests.

**Version 1 was accepted on 2026-11-15 at commit `88a438c7`, and a same-day finding qualifies it**
(`decision_release-rv64gc-lab-v0-version-1.md`).

**What qualifies version 1.** An hour after its decision, a census of the pinned arch-test commit found
13 test files for instructions this profile decodes, the Zcd, Zicsr, Zicntr and Zifencei suites,
which the campaign had never run, and up to 179 privileged test files that may apply
(`decision_the-applicable-arch-test-suites.md`). Read by each file's own header, 55 of those 179
apply. The others test the Sv32, Sv48 or Sv57 translation schemes, which this profile does not
have, or are marked by the suite not to run. The gate asks for every *applicable* regression
suite, but the report counted kinds of evidence, so it read green. The report now reads an axis
open whenever the manifest declares an owned open item. Version 2 closed the gap: `G-REGRESSION` on 2026-12-22,
with all 391 applicable files recorded, and `G-RELEASE` on 2026-12-23, with a whole hosted run on record.
`P4-SYSTEM.23` grew the CSR set to its pinned architecture's minimum of 38, which moved the engine every
recorded run covers; on 2026-12-09 it re-issued the 42 case credits the move lapsed, and by 2026-12-10
it had measured the recorded runs again (`decision_the-csr-set-meets-its-pinned-minimum.md`).
To read version 1's claim, check out `88a438c7`. It holds only within the gap named here.

**Version 0 was accepted first, on 2026-11-10, and stays verifiable at commit `194437d6`,** with the
same gap. Check out that commit and read its `GS-REPORT.md`: it reads `passed` under
`decision_release-rv64gc-lab-v0.md`.

**Version 1 carried the window version 0's decision left open** (`P4-SYSTEM.20`). It moved the version
label out of `profile.sexp`, which every matched case pins, into `identity.sexp`, which none does.
It made the expectations author legalize `medeleg`, `mtvec` and `stvec` as the state table does,
and a probe now holds the author to the engine. It narrowed `medeleg` to `0xb3ff`, and the
override selects the misaligned AMO's access fault for every case. Each slice that lapsed a credit
retired it, and slice f captured all 42 cases again and re-issued their credits. Slices c and e
moved the engine, so slice g measured every regression and portability record again: each gave
the same result, and hosted run 43659032609 carries the native x86-64 leg.

**Version 1's environment contract admits devices.** Slice e froze contract version 4. The
boundary gained an atomic read kind, so a declared device region can refuse LR and the AMOs, as
well as fetches, page-table walks and SC's permission check, before any side-effecting read. A new
CPU guarantee says the hart reads at most once per explicit read instruction. That is the precondition
of a board, and since 2026-12-23 `netboard-lab-v0` declares two such regions on version 2
([the contract chapter](plan/p4/contract-v2.md#version-4-device-regions-and-the-atomic-read)).

What the ten axes measured for version 1, in one line each:

| Axis | What stands behind it |
| --- | --- |
| scope | RV64I with M, A, F, D, C, Zicsr, Zicntr, Zifencei, Sstc and Svade: 200 spellings, all exercised |
| state | every hidden-state candidate answered; 4 of 4 state requirements implemented |
| contract | 116 of 116 environment-contract checks realized; contract version 4 frozen |
| trace | 42 matched cases, each captured under contract version 4 with a baseline, a byte-identical repeat and a control seen to diverge |
| obligations | 48 requirements: 46 implemented by current credits, 2 not applicable |
| interactions | 28 of 28 fault, alias, boundary, event, progress and restart cells resolved |
| regression | 210 directed guests; the arch-test suites I, M, Zaamo, Zalrsc, Zca, F and D (not Zcd, Zicsr, Zicntr or Zifencei, and no privileged suite); generated vectors; 30 of 30 mutants caught; 4 compiled C workloads |
| portability | the tests pass and the 210 guests' digests match, natively on arm64 and x86-64; Miri passes for the host and for big-endian powerpc64 |
| replay | determinism, replay bundles, snapshots and divergence reduction |
| release | the named decision, the declared limits, the digest-pinned dossier |

**This is finite tested evidence, not proof** (`EVD-01`). It says the model agrees with one
pinned reference on the declared observations of the programs the evidence names, within the
limits the report lists.

The rest of the project's claims are smaller and named as such:

- `rv64i-lab-v0` is an **experimental release** (`decision_release-rv64i-lab-v0.md`): its
  `CPU-LAB` report reads `incomplete`.
- `G1`, the laboratory gate, reads `passed` since 2026-09-30.
- `BREADTH` reads `passed` over a bounded, experimental DSP56300 subset.

## Not claimed

| Not claimed | Why it matters |
| --- | --- |
| A conformance result | Nothing here is certified by RISC-V International, and "supports RV64GC" appears nowhere. `CPU-SYSTEM` is this project's own gate, run on its own evidence. |
| Anything past the declared limits | The report lists them: one hart; no board, boot, multicore or weak-memory exploration; one reference; `wfi`'s stall and injected suboperation faults uncredited; the ABI as the pinned compiler builds it; device regions checked on fixtures, and on both regions of the board that declares two; no interrupt source; and one hosted run as the native x86-64 leg. |
| Every applicable arch-test suite, for versions 0 and 1 | Their records hold seven suites. The other files that apply at the pin, 13 of them for instructions the profile decodes and 55 privileged, had not run. Version 2's record holds all 391 that apply. |
| Reference *independence* | Every case is matched against one pinned sail-riscv build whose ancestry is unexamined. The arch-test suites and workloads carry Sail-derived expectations, with spike as the control pair: one semantics answering twice, never a second opinion (`EVD-04`). |
| A board, a boot or Linux | `netboard-lab-v0` was accepted on 2026-12-24 with version 2, on finite evidence and within the limits its report lists (`decision_release-netboard-lab-v0.md`); it is experimental again while version 3 is prepared. The laboratory's guests, small programs and four firmware probes run on it. A second board with a clock, `virtboard-lab-v0`, and a third with a disk, `computer-lab-v0`, are EXPERIMENTAL. Linux is P6. |
| Acceptance of any other unit | `rv64i-lab-v0` and `dsp56300-lab-v0` stay experimental. |
| Published evidence beyond this repository | The decision is a local commit until the director approves a push. |
| The name | *Semulith* is proposed. No crate, repository, domain, or trademark has been reserved or cleared. |

## The rules that keep it that way

Three of the project's normative rules exist specifically to stop this page from quietly
becoming false:

- **`SRC-03`** — never fabricate source hashes, test results, tool availability, namespace
  availability, or accepted gate status.
- **`EVD-01`** — finite testing, including deterministic differential testing, establishes
  *tested evidence* and is never labelled universal proof.
- **`AI-03`** — AI review and agreement are criticism and workflow aids, not independent
  conformance evidence.

And two mechanical habits. A gate that reports `incomplete` is never rewritten as `passed`
because the missing infrastructure is "coming". And an accepted profile stays accepted only
while the bytes it was accepted on stay the same: the report re-checks the decision's digest at
every commit.
