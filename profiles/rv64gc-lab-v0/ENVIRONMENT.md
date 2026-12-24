# `rv64gc-lab-env` — the environment contract for `rv64gc-lab-v0`

Contract ids: `rv64gc-lab-env-v0`, `rv64gc-lab-env-v1` (extends v0), `rv64gc-lab-env-v2`
(extends v1), `rv64gc-lab-env-v3` (frozen, extends v2), `rv64gc-lab-env-v4` (frozen, extends
v3: declared device regions, the atomic read, and the read-once guarantee), `rv64gc-lab-env-v5` (frozen,
extends v4: the CSR set at its pinned minimum of 38), `rv64gc-lab-env-v6` (frozen, extends v5: a machine may drive the hart), and
`rv64gc-lab-env-v7` (frozen, extends v6: the optional `mcountinhibit` joins the CSR set,
and a device of the machine may write memory).
The records live one per line in [`contract-obligations.sexp`](contract-obligations.sexp)
and its explicitly included [v0](contract-v0.obligations.sexp) and
[v1](contract-v1.obligations.sexp) parts; which
records make up which version is [`contract.sexp`](contract.sexp) (schema `schema/contract.sexp`),
judged by **CONTRACT-FREEZE** (`scripts/check_contract_freeze.sh`): every record belongs to
exactly one version, and a frozen version's records are pinned by sha256 — a statement that turns
out wrong is **superseded by a later version, never rewritten**.

`scripts/record_catalog.py` expands repository-root-relative includes in order.
The c2 split reconstructed the original 63,014 bytes exactly, preserving its 58
records and frozen hashes. Subsequent additions live in the root. Schema validation judges every source part before
cross-record checks. This containment change adds no contract credit. See
`docs/decisions/decision_obligation-catalog-parts.md` for the include contract.

OB-LOAD-X0 uses direct request and trap-state witnesses for all seven load forms;
the legacy GC register/fetch comparison alone cannot distinguish a skipped x0
load. OB-ENDIAN binds cross-width byte-lane observations that discriminate even
paired read/write reversal, while byte accesses remain invariant. Worked cases
and mutation controls: `docs/book/src/plan/p4/contract-memory.md`.

NO-DELAY-SLOTS binds skipped-write and fall-through observations for all eight
base branch/jump forms, with mixed-length C integration. Worked controls:
`docs/book/src/plan/p4/contract-control.md`.

JALR-LSB binds literal target/link/request witnesses, including signed-immediate
addition, bit-1 retention, RV64 wrap, aliases and next-boundary target faults.
The old register/fetch corpus comparison alone admits bit-1 erasure; direct PC
observation rejects it. Worked matrix: `docs/book/src/plan/p4/contract-control.md`.

XLEN binds direct full-width GPR/data/PC observations in U mode at two canonical
Sv39 addresses with high bits set. Seven 32-bit truncation controls fail in both
programs. Worked mappings and limits: `docs/book/src/plan/p4/contract-integer.md`.

WALK-IMPLICIT binds literal one/two/three-level CPU request paths, same-page
hits and fault termination with unchanged PTEs. Worked paths and controls:
`docs/book/src/plan/p4/contract-runtime.md#implicit-sv39-reads-have-their-own-request-kind`.

FENCE binds all fm/pred/succ configurations across modes with representative
ignored register fields, plus reservation/cache preservation. Reserved fence
fields execute normally. Worked matrix: `docs/book/src/plan/p4/contract-memory.md`.

ATOMIC-MISALIGN binds both widths, every atomic form and ordering bits, with
full trap/request/state and prior-reservation observations. LR uses cause 5;
SC/AMO cause 7 before data translation. Aligned LR/SC controls and worked limits:
`docs/book/src/plan/p4/contract-memory.md`.

GC-FENCEI binds all 4096 funct12 values/five register pairs/M/S/U, preserving
full state and exact requests. Halfword patches of 16-/32-bit targets at 0/2 mod 4
remain visible with standard/nonzero FENCE.I and under the coherent no-fence
control. Worked programs and controls: `docs/book/src/plan/p4/fence-i.md`.

GC-ATOMICS binds literal nine-operation W/D values, LR/SC success/failure,
ordering encodings, representative source/destination aliases and exact
state/request effects. Three-level translated AMOs and page/physical failures
retain their store/AMO fault kinds. Worked values, paths and finite limits:
`docs/book/src/plan/p4/atomics.md#direct-contract-observations`.

Explicit instruction writes to mcycle/minstret replace their own implicit
boundary update, including unchanged writes (RVI-ZICSR 5.1.1/RVP-MACHINE 2.1.1.10).
The other counter follows its ordinary rule; refused writes retire nothing and
advance cycle/time. Writing mcycle re-bases the domain, so determinism is from
initial state and instruction/boundary history. Worked values/reference limits:
`docs/book/src/plan/p4/contract-runtime.md#writable-counters-explicit-writes-replace-their-own-increment`.

The selected FP dirtiness policy marks Dirty on every legal f-register or
explicit fflags/frm/fcsr write, including unchanged values. Flag accrual marks
Dirty when stored flag bits change. RVP-MACHINE 2.1.1.6.7 permits the unchanged-
write choice; public identical-write and read-only observations are documented
in `docs/book/src/plan/p4/floating-point.md#public-fp-state-observations`.

The matched Sail override sets scalar misaligned-atomicity granule exponent 0.
A 16-byte granule permits contained AMOs despite AccessFault, so that former
setting did not match the unconditional laboratory alignment rule. Public
qualification: `scripts/probe_gc_sail_atomic_align.py`; worked evidence/limits:
`docs/book/src/plan/p4/contract-memory.md`.

The public Sail runner requests exactly each declared boundary budget and still
requires every ordinary row or witnessed delivery gap. Its historical word-less
fetch spelling is supported without rewriting expectations. Worked observations,
negative controls and platform limits: `docs/book/src/plan/p4/c.md`.

## The versions

| Version | Status | Members | What it is |
| --- | --- | --- | --- |
| v0 | frozen | 46 | everything `P4-SYSTEM.1`–`.8` declared — every one a CPU guarantee, the 13 rv64i base mirrors among them |
| v1 | frozen at `.9`'s close | 6 (+ v0's, minus 2 superseded) | the four environment assumptions below, and two corrections |
| v2 | frozen at `.13` c36 | 14 pinned members; inherits v1 with seven supersessions | M, C, parcel supply, qualified FP, current route, fault priority, byte addresses, data access, events, ordering, cold reset, STCE sources, qualified reservations and SC |
| v3 | frozen at `.14` a43e-2 | 4 pinned members; four supersessions | no new guarantee: four successors state what their requirements state |
| v4 | frozen at `.20` slice e | 3 pinned members; two supersessions | declared device regions and `AtomicLoad` (`OB-GC-ENV-DATA-ACCESS-V4`), the atomic read in the event rule (`OB-GC-ENV-EVENT-DELIVERY-V4`), and the read-once CPU guarantee (`OB-GC-READ-ONCE`) |
| v5 | frozen at `.23` b1 | 2 pinned members; two supersessions | the CSR set of 38 (`OB-CSR-SET-V5`) and its reset (`OB-GC-ENV-RESET-V5`) |
| v6 | frozen at `.26` b | 4 pinned members; four supersessions | a machine may drive the interrupt levels and `time` between steps; nothing else is new |
| v7 | frozen at `.26` c | 8 pinned members; eight supersessions | `mcountinhibit` joins the CSR set and reads zero (`OB-CSR-SET-V7`); the reset covers 32 owners (`OB-GC-ENV-RESET-V7`); a device may write memory between steps, and its report ends a reservation that it touches (`OB-GC-ENV-RESERVATION-EVENTS-V7` and five records that knew no such write) |

## The boundary inventory, dispositioned (`docs/CPU_ENVIRONMENT.md` §2)

| Boundary item | Disposition | Where |
| --- | --- | --- |
| Translation | **in scope** | `OB-GC-ENV-TRANSLATION-INPUTS-V7` (v7): walk reads see the latest bytes, a device's too; `OB-SV39`, `OB-SVADE`, `OB-WALK-IMPLICIT` (v0) |
| Interrupts | **in scope — a machine may drive four levels** | `OB-GC-ENV-INTERRUPT-SOURCES-V6` (v6): MSIP, MTIP, MEIP and the controller's signal into SEIP; the laboratory drives none. STCE=0 selects software STIP, STCE=1 the hart's comparator; raw software pending is retained behind that view |
| Counter input | **in scope** | `OB-GC-ENV-VIRTUAL-TIME-V6` (v6): `time` is the machine's `mtime` where it drives one, else the cycle count |
| Reservations | **in scope — a device's write ends one** | `OB-GC-ENV-RESERVATION-EVENTS-V7` (v7): the machine reports each write between two steps, and one that touches a reserved byte makes the next SC fail; the laboratory has no such device; `OB-GC-RESERVATION-V7`, `OB-GC-SC-DETERMINISTIC-V7` (v7) |
| Waiting | **in scope** | `OB-GC-PRIV-INSNS-V3` (v3): a legal wfi enters the wait; the wake needs no retirement |
| Partial progress | **in scope** | `OB-GC-PARTIAL-PROGRESS` (v0, `.8`): every instruction completes or faults as a unit |
| Fetch | **in scope — 16-bit parcels** | `OB-GC-ENV-FETCH-SUPPLY` (v2): exact requested executable bytes or a declared access failure; no extraneous fetch or side effect |
| Address units | **in scope — physical 8-bit bytes** | `OB-GC-ENV-ADDRESS-UNITS` (v2): full unsigned 64-bit addresses; translated instruction/data accesses and physical PTE reads; direct typed pair |
| Data widths/attributes | **in scope — B/H/W/D, little-endian main memory; declared device regions admitted** | `OB-GC-ENV-DATA-ACCESS-V4` (v4): whole responses, low-width stores, executable main memory; an atomic read is its own kind, answered as a load; a device region answers declared-width loads and stores and refuses atomic reads, store-permission checks, fetches and walks without side effect; the laboratory declares none; direct typed pair with a device fixture and auditor |
| Event delivery | **in scope — between steps** | `OB-GC-ENV-EVENT-DELIVERY-V7` (v7): the machine's levels and time change, and a device's write is reported, between steps only; pending/wake before fetch; typed guard rejects in-request attempts during every request kind, `AtomicLoad` included |
| Data reads | **in scope — once per explicit read** | `OB-GC-READ-ONCE` (v4): at most one `Load` per load, one `AtomicLoad` per LR or AMO, none for anything else; realized by a census over every step of the tracked corpus |
| Ordering | **in scope — synchronous one-hart realization** | `OB-GC-ENV-ORDERING-V7` (v7): latest preceding stores, a device's write between two steps seen by the next, consecutive AMO suboperations, coherent parcels; direct typed pair, no exhaustive weak-outcome claim |
| Reset | **in scope — full cold state** | `OB-GC-ENV-RESET-V7` (v7; v6's with 32 CSR owners): complete owner/view and image witnesses before fetch; no warm reset |

## The four frozen v1 assumptions — historical statements

| Assumption | It is false if … |
| --- | --- |
| `OB-GC-ENV-TRANSLATION-INPUTS` — page-table walk reads are their own request kind, answered from the memory the hart's stores write; the environment never writes a PTE; a refused walk read is the original access's access fault | a walk read returned anything but the stored bytes, or the environment wrote a PTE |
| `OB-GC-ENV-INTERRUPT-SOURCES` — v1 supplies no source: MSIP/MTIP/MEIP read 0 and cannot be written; STIP is the hart's `time >= stimecmp`; SSIP/SEIP are software's | a pending bit became 1 without the hart's comparison or a software write of a software-writable bit |
| `OB-GC-ENV-VIRTUAL-TIME` — one tick per step boundary, retired, trapping or halted alike; instret on retirement only; no host time | time stood still while the hart waited, moved with host time, or instret counted a trap or a halted step |
| `OB-GC-ENV-RESERVATION-EVENTS` — no external invalidation at one hart; a constrained LR/SC loop's first SC succeeds | a reservation vanished without the hart's own LR or SC, or a constrained loop's first SC failed |

## Open v2: compressed execution and parcel supply

`OB-GC-C` states the 37 compressed forms' expansions, compact registers and signed/scaled
immediates, mixed two/four-byte PCs, C.JALR's old-source target and pc+2 link, hints,
breakpoint/reserved/FS-Off outcomes, LR/SC preservation and precise straddling faults.
`OB-GC-ENV-FETCH-SUPPLY` states the environment's narrower role: answer each physical
`FetchParcel` with exactly sixteen executable bits or a declared failure, without extra
requests or side effects. CPU decode chooses whether the second parcel is needed.

The count is actual physical parcel requests, including refused ones. Translation faults
before a request add zero. For example, `c-page-end` executes C.NOP at a page's last
halfword without reading the next page; `c-page-straddle` faults on the second parcel
of a 32-bit instruction at that address, reporting the second parcel VA and original
instruction EPC before effects. Both issue 101 requests, at 52 versus 51 boundaries.

The registry realizes `CHK-GC-C-POS` / `-NEG` over all 28 new C guests and
`CHK-GC-ENV-FETCH-SUPPLY-POS` / `-NEG` over page-end/link and straddle/fetch-fault
fixtures. Across the full registry, [GS-REPORT.md](GS-REPORT.md) derives the
effective realization census from the canonical catalog and registered checks.
All 116 effective checks are realized; G-CONTRACT is green with frozen v7.
Frozen v0 to v6 text and pins are unchanged. The GS report owns the CPU-SYSTEM verdict.

## Supersessions (v1 corrects v0 without rewriting it)

| v0 record (frozen) | Superseded by | Why |
| --- | --- | --- |
| `OB-GC-PRIV-INSNS` | `OB-GC-PRIV-INSNS-V1` | v0 called wfi and sfence.vma's invalidation no-ops; the wait state (`.5`) and the TLB (`.3`) made both wrong |
| `OB-ECALL-EBREAK` (rv64i mirror) | `OB-GC-ECALL-EBREAK-V1` | the mirror says no privileged modes and a harness report that stops; here the trap is delivered to a handler |

## Requirement mirrors (v3 gives the successors their requirements)

Four requirements could not be corrected while their words were the only mirror of a frozen record:
a frozen v0 obligation names its requirement, and the requirement had to state what it stated. So
version 3 adds no guarantee. Each successor gains its requirement's id and states what that
requirement now states, and the check keeps its evidence under the new id:

| Requirement | Effective record | What the frozen record it mirrored said |
| --- | --- | --- |
| `REQ-D-FP-DEFER` | `OB-GC-FP-QUALIFIED-V3` | no floating point until the backend qualifies |
| `REQ-D-ROUTE-FLIP` | `OB-GC-DEFINITION-V3` | a partial composition with six unbound slots |
| `REQ-D-ECALL-EBREAK` | `OB-GC-ECALL-EBREAK-V3` | no privileged modes, and a report to the harness |
| `REQ-GC-PRIV-INSNS` | `OB-GC-PRIV-INSNS-V3` | wfi and sfence.vma's invalidation as no-ops |

RECORD-SCHEMA allows a frozen record to differ from its requirement only through an authenticated
route to an effective record that names the same requirement and states the same fact.

## Device regions and the atomic read (v4)

A board's devices contradict v2's map of main memory alone, and an atomic read that crossed as a
plain `Load` could not be refused before it read: measured at `0a2574c6`, LR and every AMO issued
`Load`, and two AMO steps read before their store was refused (`P4-SYSTEM.20` slice e's brief,
`docs/decisions/decision_device-regions-need-an-atomic-read-kind.md`).
Version 4 supersedes two assumptions and adds one guarantee:

| v2 record (frozen) | Superseded by | Why |
| --- | --- | --- |
| `OB-GC-ENV-DATA-ACCESS` | `OB-GC-ENV-DATA-ACCESS-V4` | the map may hold declared device regions, which refuse `AtomicLoad`, `StorePermission`, `Fetch`, `FetchParcel` and `WalkAccess` with an access fault and no side effect |
| `OB-GC-ENV-EVENT-DELIVERY` | `OB-GC-ENV-EVENT-DELIVERY-V4` | the list of requests an event may never interrupt gains `AtomicLoad` |

`OB-GC-READ-ONCE` is new: the hart reads a side-effecting region exactly as often as the program
does. Its census and the device fixture are described, with worked values, in
the contract chapter (`docs/book/src/plan/p4/contract-v2.md`, "Version 4: device regions and the atomic read").
MTIP and MEIP sources are not in v4. Version 6 admits them, since a board needs a timer (`P5-BOARD.15`).

## What a machine drives (v6)

A board with a timer block or an interrupt controller hands the hart one value between two steps (`crates/semulith-core/src/inputs.rs`):

| Input | What the hart shows | What software can do |
| --- | --- | --- |
| machine software, timer and external levels | `mip.MSIP`, `mip.MTIP`, `mip.MEIP`, exactly while the level is high | nothing in `mip`: it writes the device |
| the controller's signal | `mip.SEIP` reads as the OR of software's bit and the signal; `sip.SEIP` where `mideleg` delegates it | writes its own bit; CSRRS and CSRRC modify that bit alone |
| `mtime` | `time`, and the comparison with `stimecmp` | writes the device; `mcycle` goes on by itself |

A hart that nobody drives sees four low levels and reads its own cycle count as `time`, as in version 5. The laboratory drives nothing. Why
levels and not events: `docs/decisions/decision_a-machine-may-drive-the-hart.md`.

## Positive and negative fixtures

Every v1 check, `.8`'s partial-progress pair, the M/C/fetch pairs, and the
thirteen scope pairs and c1's priority pair are **realized**: the registry
`crates/semulith-verify/src/contract_checks_rv64gc.rs` binds exact check/obligation
pairs to guest, static-scope, typed-boundary or direct-execution evidence. Tests
run every selected leg; guests retain the corpus comparison rule, and Execution
entries also run their direct observers and named companions. Scope entries run
`python3 scripts/check_gc_contract_scope.py --check CHECK-ID` over parsed canonical
declarations and violating in-memory copies. The tests refuse a missing check among
the pairs bound so far; G-CONTRACT continues to count all remaining missing pairs. A positive fixture exercises the assumption holding; a negative one exercises what would
falsify it (a refused walk read, a software write that must not take, a counter that must not
move, an SC that must fail for the hart's own reasons).

The table below retains frozen-v1 and partial-progress fixture bindings. The
effective registry and GS report include subsequent additions and superseding
pairs, including v2's direct interrupt-source check.

| Check | Guests |
| --- | --- |
| `CHK-GC-ENV-TRANSLATION-INPUTS-POS` / `-NEG` | sv39-translate-4k, sv39-svade / inj-walk-l2, inj-walk-l1, inj-walk-l0 |
| `CHK-GC-ENV-INTERRUPT-SOURCES-POS` / `-NEG` | i-timer, w-sw / env-irq-sources |
| `CHK-GC-ENV-VIRTUAL-TIME-POS` / `-NEG` | mm-counters, i-timer / w-timer |
| `CHK-GC-ENV-RESERVATION-EVENTS-POS` / `-NEG` | a-lrsc-loop, a-lrsc-pair / a-lrsc-mustfail |
| `CHK-GC-PRIV-INSNS-V3-POS` / `-NEG` | mm-wfi, w-timer, sv39-tlb-fence / mm-csr-legality-u, w-notrap |
| `CHK-GC-ECALL-EBREAK-V3-POS` / `-NEG` | mm-ecall-modes, mm-ebreak / mm-ecall-deleg |
| `CHK-GC-PARTIAL-PROGRESS-POS` / `-NEG` | inj-carrier, inj-atomics, inj-fp, prio-sv39 / mm-csr-ro-write, inj-walk-l2 |

## What is deliberately not here

- **The devices that drive the levels** (a timer block, an interrupt controller): each is a unit with its own
  dossier, and a board connects it.
- **External reservation invalidation** (another hart, a device): `MC-MULTICORE`, as "a new
  contract version; the single-core contract is not edited in place".
- **The G-CONTRACT verdict**: `P4-SYSTEM.10`'s gate report.

## Current evidence and history

The canonical membership is `profiles/rv64gc-lab-v0/contract.sexp`; the executable
registry is `crates/semulith-verify/src/contract_checks_rv64gc.rs`.
[GS-REPORT.md](GS-REPORT.md) derives effective coverage from those inputs.
The [runtime](../../docs/book/src/plan/p4/contract-runtime.md) and
[integer](../../docs/book/src/plan/p4/contract-integer.md) and
[control transfer](../../docs/book/src/plan/p4/contract-control.md) and
[memory](../../docs/book/src/plan/p4/contract-memory.md) chapters retain examples,
controls and finite comparison limits.

Earlier progress sections are preserved byte-verbatim in
[profile history](../../docs/tasks/archive/P4-SYSTEM-8.md#profile-progress), with their
source context and hashes. Historical self-descriptions do not override the
current contract, report or executable registry.

Before CSR-access binding, c31a repairs unsupported satp.MODE writes: after
permission checks, the entire write is ignored, including ASID/PPN. The supported
set remains Bare/Sv39; valid field writes and the existing TLB policy remain.
Core and independent-author controls plus finite public M-mode read-back support
the repair. The Sv39 book section gives the example and limits; no binding credit.

GC-D binds 219960 positive/14292 refusal-fault boundaries across all 32 forms:
123264 numeric plus 96696 transfer/sign/format/directed/enabled-FS observations;
FS-Off 1152, reserved-rounding 12996 and memory faults 144. Full state/memory,
468504 parcels and 2844 D requests are observed. Literal raw 64 payloads, boxed
single interpretation, widening boxes, same-value Dirty and rounding examples
are in the FP book. Fifteen new wrong effects/18 actual disabled controls fail
then restore; missing-binding RED precedes 2 entries, prior 110 exact. That D-binding
checkpoint had registry 112/effective 110/114; GS-REPORT owns the current census.
Independent author/new/prior matrices/corpus agree; shared specfp adds no numeric
lineage. The SC pair and freeze now complete G-CONTRACT; GS owns its measure.

GC-F binds 203832 positive/12852 refusal-fault boundaries across all 30 forms:
numeric 111744, transfer/sign/boxing/directed 92088, FS-Off 1080,
reserved-rounding 11628 and ordinary memory faults 144. Full state, exact
parcels/W requests and surrounding memory precede expected comparisons.
Payload transfers, improper-box computational qNaNs, same-value Dirty,
sticky flags and selected reservation preservation have literal examples
in the FP book. Twelve new wrong effects and 16 actual disabled controls
discriminate. Prior 108 entries/frozen inputs remain exact; now registry 110,
effective 108/114. Independent author agrees; its shared specfp origin adds
no numeric lineage. Reservation/SC and freeze now complete G-CONTRACT.

GC-CSR-ACCESS binds 4480 legal/8480 refused single boundaries across six forms,
M/S/U, aliases, source-field/value suppression and 15 selected CSR contexts.
Full state/memory/exact requests are compared; refusal preserves destination
and owners before M trap delivery. Actual disabled permissions/suppression/
observers discriminate. An extra same-CSR read on rd0 swaps is dynamically
indistinguishable for these side-effect-free CSRs; a separate published-table
inspection rejects that branch. The privilege book explains this limit and
worked examples. Independent author 12096 cases agree; 864 unknown CSR cases are
named vocabulary refusals, not author trap evidence. Frozen records unchanged.

GC-COUNTERS now binds direct Execution witnesses: 4032 legal and 2880 gated
single-boundary reads across M/S/U, all enable masks, three views, three destination
choices and four counter pairs. Full state, memory, requests and retirement are
observed; named wrong effects, corrupted captures and disabled observers/gates
must fail. The runtime chapter gives worked values and finite limits. Existing
counter companions retain their original expectations; no frozen record changes.

The integer chapter also covers load/store extension: scope-mem's pattern and
bound-ext/dir-ext-matrix's signed edges and wider read-backs distinguish correct
load extension and low-bit stores from seventeen isolated wrong alternatives.
All earlier inputs and frozen declarations remain exact; GS derives the updated
realization count. Source review uses the authenticated local snapshot; the
fetched-page identity refusal is enforced by P4-SYSTEM.13 c18c: locator and quote
readers verify exact source hashes/lengths before using a page. Restored fetched
copies match the unchanged pins; only absent evidence permits a named skip.

### Qualified reservation and physical permission

OB-GC-RESERVATION-V2 supersedes the frozen invalidation wording with selected
physical/width/trap policies, and v7's OB-GC-RESERVATION-V7 adds a device's write to them. Its two Execution checks run 62176 direct boundaries/
124352 parcels/194688 requests, including 1536 architectural physical-permission
cases; three unchanged companions add 85 boundaries/170 parcels. Full state,
retained reservation fields, memory and exact requests are observed.
[The atomics chapter](../../docs/book/src/plan/p4/atomics.md#qualified-reservation-guarantee)
gives the selected transition table, worked histories, controls and finite limits.

The prior 60640 history/fault cells retain their values and 20736 permission checks;
newly bound permission cells add 1536 checks and 1152 walks. Cold failed SC to
unmapped 0 traps 7 before retirement, matching the named fresh public observation.
A failed SC obtains StorePermitted after translation without a data access;
malformed answers remain typed provider violations. Current realization comes
from GS-REPORT; at the reservation binding its checkpoint was 112/114 with
registry 114 and 13 open-v2 members. The SC pair below completes effective coverage;
frozen v0/v1 remain exact, with no conformance or reference-lineage credit.

### Qualified deterministic SC

OB-GC-SC-DETERMINISTIC-V2, and v7's successor of it, replace the frozen whole-outcome wording with
permission-checked completed outcomes: exact physical/width match stores the
original source and returns 0, nonmatch returns 1 without a data Load/Store, both
clear validity; target faults preserve destination/reservation. Exact-width,
physical-alias and no-spurious choices retain laboratory authority. The profile
and requirement mirror that same statement; state inspection wording regenerates
without changing storage, reset, legalization or CPU semantic expressions.

Two new Execution entries explicitly reuse 62176 direct boundaries/194688 requests;
that is overlapping coverage with the reservation pair, not new unique cells.
Pair+loop and mustfail+fault companions add 96 boundaries/192 parcels. The atomics
chapter gives the worked alias history, 35 actual guard/route controls and finite
author/reference limits. Registry 118 realizes all 116 effective checks under 58
obligations; v2 has 14 byte-pinned frozen members, v3 has 4, v4 has 3, v5 has 2, v6 has 4, and the latest, v7, has 8. Full five-leg CI
passed at .13 signoff. GS-REPORT owns the current measure and the CPU-SYSTEM verdict.
