# P4.13 — Completing the environment contract

**Status:** All 116 effective checks are bound and exercised. Version 2 has 14 byte-pinned members and P4.13 is closed; version 4 ([below](#version-4-device-regions-and-the-atomic-read)) admits declared device regions.

The complete instruction set now runs, including multiply/divide and compressed
instructions. Its contract includes declarations inherited from earlier
stages. This work checked every effective obligation, filled the remaining boundary
assumptions, and realized each declared check before freezing version 2.

The effective contract contains 58 obligations and 116 checks (57 and 114 until version 4). The
[runtime witness summary](#runtime-guarantee-witnesses) gives the current realized
count, derived from the canonical catalog and executable registry by the GS report.
Instruction guarantees require executable observations. Scope choices require
predicates over canonical declarations and violating negative fixtures; an
unrelated passing program cannot establish a scope declaration.

Cold reset completes the named boundary-assumption work.
The scalar profile's assumptions cannot be
copied unchanged. For example, this processor can take interrupts, fetches exact
16-bit parcels, selects RVWMO, and resets floating-point, translation-cache,
reservation and wait state as well as integer registers and CSRs. Time, parcel
fetch and partial progress already have GC-specific records.

Version 2 now replaces the inherited definition stages and the earlier
floating-point qualification condition. It also corrects fault-priority language:
address triggers are absent, while EBREAK and C.EBREAK still raise environment-break
exceptions with cause 3. The pinned priority table distinguishes these cases.

Versioning preserves the record. Frozen version-0 and version-1 statements and
their hashes stay unchanged; version 2 names each replacement and why it replaces
the old statement. The complete per-obligation plan and closed receipts remain in
`docs/tasks/archive/P4-SYSTEM-12.md`. Every effective check now runs, the state census describes the complete state,
and version 2 is frozen. G-CONTRACT is green; CPU-SYSTEM remains incomplete
on seven other axes. Requirement status and structured evidence belong to .14.

## Complete state inventory

The state census now describes the whole selected laboratory profile. Its twelve
candidates are answered, and its consequence names every state owner:

| State | What must be retained for exact continuation |
| --- | --- |
| Integer registers and control | x1–x31, PC and current privilege mode; x0 is constant |
| Floating point | f0–f31, each 64 bits |
| CSRs | 26 storage owners behind 33 named CSRs |
| Memory | The laboratory's main-memory bytes |
| Translation cache | Four TLB entries and the FIFO replacement position |
| Reservation | Physical address, width and validity |
| Waiting | ACTIVE or WAITING |

CSR aliases add no storage. For example, `time` and `cycle` view `mcycle`, and
`fcsr` combines `fflags` and `frm`. The virtual clock is already part of those
owners; this laboratory has no external timer or interrupt-controller state.
Cold reset constructs all owners anew. Exact continuation must also preserve
the current TLB replacement position, reservation and wait state: cold reset is
not a substitute for restoring them.

The inventory correction updates generated inspection metadata and source
provenance without changing storage, reset values, accessors or execution.
Snapshot and replay serialization belong to P4.16; the inventory does not
claim those features are implemented.

## Supervisor interrupt views before cold reset

The reset review found a production defect: `sie`/`sip` were restricted to
supervisor bit positions but omitted their dynamic `mideleg` mask. The pinned
machine chapter (§2.1.1.9) requires undelegated bits to be read-only zero.
The shared CSR machinery now filters reads after computing live pending bits
and ignores writes to hidden owner bits. This applies in both M and S modes.

| Machine state | Architectural supervisor view |
| --- | --- |
| `mie=0x222`, `mideleg=0` | `sie=0`; writing zero preserves `mie=0x222` |
| Pending SSIP/STIP/SEIP, `mideleg=0x2` | `sip=0x2`; only delegated SSIP is writable |
| Same pending state, `mideleg=0x222` | `sip=0x222`; STIP/SEIP remain read-only |
| Cold reset: time=`stimecmp`=0, `mideleg=0` | `mip=0x20`, `sip=0`, `sie=0` |

Revoking delegation hides a bit without erasing its owner. Re-delegating makes
the current owner value visible immediately. The independent expectation author
now applies the same specified rule and reads `sip` through its sole `mip`
owner. Eight masks in both modes and all six CSR instruction forms exercise
the repair; five author mutations distinguish the missing masks and owner.

## Executable scope checks

The registry now distinguishes guest evidence from scope evidence. Its normal
Rust tests run every entry. The first scope pair checks the composition selection:
RV64I with 64-bit registers, the exact selected extension set, its nine encoding
fragments, and a complete composition.

The negative check first requires the real declarations to pass, then changes six
independent copies: remove C, add H, change XLEN, leave C unbound, change the base
fragment, or mark the composition partial. Each copy must fail for its specific
reason. Further controls deliberately disable each predicate family; the negative
check must then fail. Unknown check ids are refused. All copies stay in memory.

Selection evidence comes from these explicit predicates, rather than an
unrelated passing program. The final frozen membership is described below.

## Structured scope and identity

Six more scope pairs validate the extension dependencies, privilege-source
revision, CSR inventory, PMP and hypervisor exclusions, and equality between the
profile's instruction names and the resolved encoding. Their 17 violating copies
must each fail for a specific reason. Two examples show why a count or an agreement
between files is insufficient:

- Removing `fcsr` from both the profile and state lists leaves them agreeing, but
  violates the independently stated committed CSR selection.
- Replacing one C instruction name with an unknown name leaves the count intact,
  but violates equality with the composed encoding.

The privilege check also binds the declared version to exact source identities.
A different well-formed digest fails. The two public pages were rehashed when
these expectations were recorded; the ordinary scope check needs no artifact
cache and makes no fresh artifact-byte verification claim.

These are selection and consistency checks. CSR field behavior and
instruction semantics retain their execution evidence; firmware is future work.
Dated progress and containment receipts remain available below.

## Enforcing the guest toolchain

Before realizing the ABI scope, review found that the legacy C build printed
its tool versions without enforcing them. An isolated reproduction accepted
version-99 compiler and linker stand-ins. ACT4's duplicated discovery also crashed
when an explicit compiler was missing. Both callers now use the same resolver.

The resolver validates clang/LLD 21.1.8, Zig 0.16.0 when used as the linker driver,
and ACT4's LLVM 21.1.8 symbol reader. It checks these identities before writing a
backend probe. An explicit override that is missing, has the wrong version, or
cannot compile RV64I is refused; no fallback bypasses that override. For example:

```bash
bash scripts/build_c_guest.sh c-scope
SEMULITH_RISCV_CLANG=tools/clang bash scripts/build_c_guest.sh c-scope
```

The second command succeeds only when `tools/clang` exists and satisfies the
same pin and backend requirements. Probe files remain under the repository's
output directory and are cleaned on either outcome. Twenty isolated controls
cover both callers and refusal paths; disabling identity checking makes the
controls fail. The installed pinned tools still build the exact same C ELF.
That guest uses RV64I/LP64; the selected GC LP64D ABI still needs its own scope
checks, and firmware implementation remains later work.

## ABI, firmware, ordering and privileged scope

Four pairs check ABI, firmware, ordering and privileged selections, each
with a positive predicate and specific violating copies:

| Selection | What must hold | Example violation |
| --- | --- | --- |
| ABI | LP64D, 64-bit integer and FP state, D/F, declared compiler/target and exact psABI 1.0 identity | narrow the FP file while retaining LP64D |
| Firmware route | SBI 2.0 through real M-mode firmware into S mode, with no silent host substitution | replace the real-firmware requirement with host SBI |
| Memory model | RVWMO 2.0 with A at one hart; multicore retains its separate route | change the selected hart count to two |
| Privileged forms | MRET, SRET, WFI and SFENCE.VMA in the scope and resolved encoding | retain four names but replace one with HRET |

Sixteen violating copies must fail for their own reasons. The ABI and SBI source
artifacts were rehashed when the expected identities were recorded; ordinary
checks bind their declarations without requiring those cached files. All prior
registry entries remain byte-identical.

Scope evidence does not establish execution of an LP64D program, implemented
firmware, Linux boot or exploration of every weak-memory outcome. Those claims
retain their own work and evidence. Eleven scope pairs now run in the normal test
suite alongside the original twenty guest checks. Later instruction and
boundary witnesses complete the effective contract, as summarized below.

## Three current guarantees, four historical records

The effective contract now replaces the obsolete statements without rewriting
history. Frozen v0/v1 records and pins are unchanged. Profile decisions and their
requirement mirrors keep their historical statements, with notes identifying the
effective replacements; current profile comments describe the implemented state.

| Current v2 guarantee | What it replaces | What its checks run |
| --- | --- | --- |
| Qualified FP selection | pre-qualification FP condition | exact manifest/lock pins, model selection, active qualification records and numeric-independence limit; five violating copies |
| Complete generated definition | resolution stage and partial-composition checkpoint | complete route/scope plus the existing state, definition and guest generators in read-only check mode; four violating copies |
| Corrected fault priority | blanket absence of breakpoint exceptions | priority/FS-Off guests and both EBREAK spellings, with their actual trap observations |

For example, C.EBREAK delivers cause 3 with its own address in xepc and xtval.
Absent address-trigger support does not remove that exception. The pinned table
places address triggers and environment break in different rows, despite their
shared cause code. Data alignment retains the laboratory's choice before
translation, including the selected LR and SC/AMO access-fault codes.

The qualification check confirms the selected artifact and active evidence
records; numeric behavior retains its independent vectors and guest observations.
The generated-definition check calls the existing generators, so it verifies
fresh mirrors without implementing another generation rule.

## Keeping the catalog bounded without rewriting history

The catalog separates its current v2 records from frozen v0/v1 parts,
included in version order:

```lisp
(include-obligations (path "profiles/rv64gc-lab-v0/contract-v0.obligations.sexp"))
(include-obligations (path "profiles/rv64gc-lab-v0/contract-v1.obligations.sexp"))
```

Paths start at the repository root. Frozen parts retain their original
contiguous record bytes; expansion reproduces catalog order and frozen pins
without a duplicate materialized catalog or a larger cap. The split's exact
source identity and reconstruction receipt remain below.

`scripts/record_catalog.py` is the one expansion owner. The record loader, freeze
checker, conversion tools and Rust registry declaration test all use it. Only real
top-level forms expand: a directive inside a quoted statement or a comment remains
literal text. Missing parts, cycles, repeated parts, noncanonical paths and symlink
escapes refuse with named errors. The schema checks every original source, retaining
the part name in a refusal; existing duplicate-ID and reference checks then judge
the expanded records. Reserved `(comment "annotation")` forms survive in the source
but do not become records.

For a read-only view of the whole catalog, run:

```sh
python3 scripts/record_catalog.py profiles/rv64gc-lab-v0/contract-obligations.sexp --stdout
python3 scripts/probe_record_catalog.py
```

The probe has 31 controls, including relocation and malformed includes. Disabling
expansion makes it fail. RECORD-SCHEMA also plants invalid included fields and
duplicate IDs across distinct parts. Partitioning adds no contract-check credit.

## Physical byte addresses: a typed boundary pair

`OB-GC-ENV-ADDRESS-UNITS` states that requests carry unsigned 64-bit physical
addresses in 8-bit bytes. The CPU translates instruction and data VAs before
crossing the boundary; page-table reads already name physical addresses. Bare
translation preserves the address. A host pointer, word index or narrowed integer
cannot substitute for that declared address.

The positive check first addresses distinct bytes in a main-memory region above
32 bits, including a byte store that preserves its neighbors. It then runs the
real interpreter on a hand-encoded `LB x6, 0(x5)` under Sv39. The independent script
expects exactly these crossings:

| Request | Physical address | Supplied value |
| --- | --- | --- |
| Root PTE read | `0x1_0000_1000` | pointer to the next table |
| Level-1 PTE read | `0x1_0000_2010` | pointer to the last table |
| Leaf PTE read | `0x1_0000_3000` | executable/readable leaf at `0x1_0000_4000` |
| First instruction parcel | `0x1_0000_4000` | `0x8303` |
| Second instruction parcel | `0x1_0000_4002` | `0x0002` |
| Byte load | `0x1_0000_400b` | `0xee` |

The guest VA is `0x0040_0000`; x5 contains VA+11. The instruction produces
`x6 = 0xffff_ffff_ffff_ffee` and advances PC by four. All scripted requests are
consumed, so a missing or extra walk/fetch cannot silently pass.

Three negative providers distort one boundary address: divide the data address
by four, truncate the root-walk address to 32 bits, or use the guest VA for a
physical fetch. Each reaches the exact `ContractViolation::ResponseMismatch`
through `ModelError`, leaving PC, destination and trap CSRs untouched. A separate
legal access-failure response still delivers instruction access-fault cause 1,
with the guest VA in mepc/mtval. This distinguishes a broken provider from a
target exception.

The registry has explicit `Evidence::Boundary` entries. Its normal tests
run both fixtures; every post-v0 declaration is born realized. These finite
cases do not prove correctness for every possible address or environment.

## Checking success responses before consuming them

While preparing the data-access assumption, the public boundary probe found two
defects. A provider answering `FetchParcel` with `StoreDone` reached
`InvalidDescription`. A provider supplying `Load(0x1ff)` for an 8-bit load was
accepted, and the LB wrote all ones into its destination. Both responses break
the environment contract; neither should become usable instruction data.

`semulith_core::env::request_checked` now validates every CPU crossing in one
place: scalar word fetch/load/store, GC parcel fetch/load/store, LR/SC/AMO accesses
and implicit page-table reads. Providers still implement `Environment::request`.
CPU consumers call the checked entry point, which forwards exactly one unmodified
request and validates the answer before the interpreter consumes it.

| Request | Only valid success kind |
| --- | --- |
| `Fetch` | `Fetch(u32)` |
| `FetchParcel` | `FetchParcel(u16)` |
| `Load` | `Load(u64)` with no nonzero bits above the requested B/H/W/D width |
| `Store` | `StoreDone` |
| `StorePermission` | `StorePermitted`; no byte read/write |
| `WalkAccess` | `WalkAccess(u64)` |

A wrong kind returns `ContractViolation::WrongResponseKind`, retaining the
request and response. An over-wide load returns `LoadValueOutOfWidth`, retaining
the requested width and original value. The validator does not truncate the bad
answer into an apparently valid one. All 64 bits remain legal for a D-width load.
Sign or zero extension into XLEN still belongs to the instruction.

For example, `Load(0xff)` is a valid raw byte answer; `Load(0x100)` is a violation.
`Load(u64::MAX)` is valid for D and invalid for B/H/W. The original two probe cases
now reach `ModelError::ContractViolation`, with destination and trap state
untouched. The legitimate access-fault control still delivers load cause 5.

Four permanent core tests exercise all 25 request/response-kind combinations,
narrow-width edges, full-width values, unchanged target failures and existing
violations, and actual GC/scalar/translation paths.

## Data widths and physical memory attributes

`OB-GC-ENV-DATA-ACCESS` now supplies the data-width and memory-attribute assumption
with its own positive and negative registry fixtures. Version 4 supersedes it with
`OB-GC-ENV-DATA-ACCESS-V4`, which admits declared device regions and the atomic read
([below](#version-4-device-regions-and-the-atomic-read)); every fixture in this section
still runs, under the successor's check ids. The physical map is
executable little-endian main memory without MMIO. Reads have no memory side
effects; a store writes its low requested bytes and preserves every other byte.
Each request completes as a whole or fails as a whole. The selected CPU alignment
check still precedes translation under the separate fault-priority guarantee.

The fixture begins with these independent bytes at address 0x1020:

```text
address:  1020 1021 1022 1023 1024 1025 1026 1027
byte:       88   77   66   55   44   33   22   11
```

| Width | Exact raw load | Bytes written by a store of 0xfedcba9876543210 |
| --- | --- | --- |
| B, 8 bits | 0x88 | 10 |
| H, 16 bits | 0x7788 | 10 32 |
| W, 32 bits | 0x55667788 | 10 32 54 76 |
| D, 64 bits | 0x1122334455667788 | 10 32 54 76 98 ba dc fe |

Hand-encoded LBU/LHU/LWU/LD and SB/SH/SW/SD consume those values through the real
engine. Direct store requests retain high source bits, independently checking
the provider's low-byte rule; CPU narrow stores already narrow their operands.
A parcel read observes the same bytes, and repeated reads preserve memory.

Eight region-edge cases refuse a load or store of every width. For B the address
is the first byte outside the region; H/W/D straddle its end. Causes 5/7 retain
the instruction in mepc and data address in mtval. The destination and entire
memory image stay unchanged, including the valid prefix of a refused store.

The negative pair runs twelve bad providers: wrong kinds for each of four loads
and stores, a first out-of-range raw B/H/W bit, and a reversed-byte D value.
Malformed shapes reach the shared validator. The reversed value fits 64 bits,
so a fixture-only auditor compares it with the independent byte witness and
returns `ResponseValueMismatch { request, expected, arrived }`. These failures
reach the typed model-error channel without a target trap or destination write.
A correct-content control passes; disabling the auditor makes the reversed-byte
negative fixture fail because the CPU executes the wrong value.

The CPU can validate response shape but cannot infer a provider's memory contents.
The content auditor establishes this finite fixture's behavior. It is not a
universal content check in ordinary execution. All prior entries and frozen
records remain exact. At c4b the census reached 54 effective obligations, 108 declared
checks and 52 realized checks; event delivery, ordering and reset remained open.

## Event delivery between steps

`OB-GC-ENV-EVENT-DELIVERY` states where input changes belong. The hart evaluates
eligible pending interrupts and WFI wake at the head of a step, before requesting
any instruction parcel. One virtual tick follows each completed, trapping or idle
step. A timer threshold reached by that tick is considered at the next head.
No memory callback splits an instruction by delivering an event.

Location permission and source permission are separate. The current laboratory
still supplies no external interrupt controller, reservation invalidation or
host-time input. An adapter can validate a proposed location before applying an
otherwise authorized input:

```rust
check_event_delivery(EventDeliveryPoint::BetweenInstructions) // Ok(())
check_event_delivery(EventDeliveryPoint::DuringRequest(request))
// Err(ContractViolation::EventDuringRequest { request })
```

The guard checks the location the adapter declares. It cannot discover arbitrary
hidden host mutation. There is no new event payload, queue or guest observation,
and normal instruction execution uses its existing pending/timekeeping owners.

The positive fixture arranges two ADDIs with the timer threshold at one tick:

| Step | Result | mcycle | minstret | Parcel requests so far |
| --- | --- | --- | --- | --- |
| 1 | x6 becomes 1; PC reaches 0x1004 and the timer becomes pending | 1 | 1 | 2 |
| 2 | Interrupt cause bit 63 plus code 5; mepc=0x1004, PC=0x1100; second ADDI unfetched | 2 | 1 | 2 |

A second arrangement executes WFI with threshold 3. WFI retires once, then two
idle steps move mcycle through 2 and 3 without fetch or retirement. The fourth
step wakes and delivers, with mepc at WFI's successor, mcycle=4 and minstret=1.
The only two parcel requests are WFI's original fetch.

The negative pair attempts delivery while answering each of Fetch, FetchParcel,
Load, AtomicLoad (since version 4, as `OB-GC-ENV-EVENT-DELIVERY-V4`), Store,
StorePermission and WalkAccess; a test fails to compile if a request kind has no attempt. Every real-engine path returns the exact typed
location violation, preserving PC, mode, destination, trap state, counters and
memory. Fetch uses the public legacy table seam over the same GC evaluator.
Disabling the location guard lets every bad schedule escape and makes each
negative fixture fail.

## One-hart request order and coherent code

`OB-GC-ENV-ORDERING` declares the laboratory's sequential realization of RVWMO.
Requests complete synchronously in issued order. A load observes the latest
preceding store to each of its bytes; no host buffer, concurrent writer or delayed
completion intervenes. With one hart, consecutive AMO suboperations have no other
agent between them. This chooses a legal realization, while exploration of all
weaker outcomes and multicore retain their separate work.

The pinned RVWMO chapter defines global order, preserved program order and the
load-value, atomicity and progress constraints. Selecting the one-hart program
order and latest preceding stores meets those constraints here. The pinned
FENCE.I chapter separately orders preceding stores before later instruction
fetches. The laboratory's coherent reads provide immediate visibility even
without that synchronization, a stronger choice than the architectural minimum.

The positive fixture specifies a literal request/response conversation:

| Instruction | Required observation at data address 0x1040 |
| --- | --- |
| SW x6,0(x5) | Complete store of 0x11223344 |
| LWU x7,0(x5) | Read 0x11223344 |
| SB x8,1(x5) | Write 0xaa to byte 0x1041 only |
| LWU x9,0(x5) | Read overlapping result 0x1122aa44 |
| AMOADD.W x10,x11,(x5) | Read old 0x1122aa44, store 0x1122aa45, return old value |

All four aq/rl combinations run the same five-step conversation, with ten parcel
requests. An independent script owns request-order checks; the shared fixture
value auditor checks supplied values. It does not replace the ordinary CPU's
shape validator or infer arbitrary storage contents.

Two code-rewrite fixtures first execute ADDI x12,x0,1 to warm its address. They
rewind to a writer, patch that instruction to ADDI x12,x0,7, then reach it by normal
fallthrough, once directly and once through FENCE.I. Both finish with x12=7.
The warm step counts: three total retirements without the fence, four with it.

The negative provider either acknowledges a store without retaining it or serves
old instruction parcels after the patch. All three cases return exact typed
`ResponseValueMismatch` errors before a wrong destination write; no target trap
is delivered. Disabling value auditing loses each negative fixture. The
discarded-store control stops at its first bad load so a later AMO request check
cannot mask the value-auditor bypass.

## Full cold reset

Before the first fetch, the laboratory reconstructs every state owner. The reset
fixture deliberately dirties them all, calls the real generated `reset(entry)`
and reconstructs memory. Its witness uses literal canonical reset values, rather
than asking a second fresh CPU what the answer should be.

| Owner | Required cold state |
| --- | --- |
| x0–x31 | Zero; x0 remains constant |
| f0–f31 | Zero 64-bit bit patterns |
| PC and mode | Selected image entry; M |
| `misa` | `0x800000000014112d` |
| `mstatus` | Raw `0xa00000000`, including FS=Off |
| Other 24 CSR owners | Raw zero, including the power-on `mcause` |
| Seven CSR views | Derived from their reset owners under their access rules |
| Main memory | Loaded image bytes; zero throughout the rest of each declared region |
| TLB | Default entries and FIFO position zero |
| Reservation | Address/width zero, invalid |
| Hart state | ACTIVE |

For example, cold `sstatus=0x200000000`, `sie=0`, `sip=0`, and the counter
views are zero. `fcsr` internally composes zero, but architectural access is
illegal while FS is Off. Computed `mip=0x20` reflects time=`stimecmp`=0; it
does not contradict zero raw pending storage. The reset-row prose now states
that distinction explicitly.

The startup auditor checks these values before calling the CPU. A passing
fixture executes the hand-encoded `ADDI x6,x0,7` with two parcel reads, one
retirement and one virtual-time tick. A bad reset returns typed
`ResetStateMismatch { component, index }` before any fetch, target exception
or state change. This is a fixture controller; it does not add a reset request
to the CPU's memory interface or claim arbitrary host-state detection.

There are 128 independently poisoned cases: every nonconstant integer register,
FP register and CSR owner, PC/mode, TLB content, a cursor-only TLB, valid and
cleared-but-retained reservations, WAITING, and every image/outside-image byte.
The cursor case has zero occupied entries; checking only occupancy would miss
it. Core tests pin private TLB/reservation cold fields to literal zeros so the
equality witnesses cannot merely agree with a wrong constructor. Disabling the
auditor loses every negative case.

Only cold reset is supported. Snapshot restoration and warm/retained-state
ordering need their own implementation and contract.


## Runtime guarantee witnesses

The [runtime contract chapter](contract-runtime.md)
contains privilege-mode, Sv39, Svade, IALIGN-16, Zicntr, Sstc and direct implicit
walk/fetch/data request evidence.
The [integer runtime chapter](contract-integer.md) retains immediate/register ALU,
U-immediate, twelve-form shift, nine-form RV64I word-result and direct 64-bit
register/user-address bindings, worked
values, SRAW/SRAIW count-mask/source-width repairs and SHAMT requirement correction.
The [control transfer chapter](contract-control.md) retains immediate transfers,
JALR's inherited-annotation diagnosis and direct target/link/request witnesses.
The [memory runtime chapter](contract-memory.md) retains eleven-form load/store
extension, discarded-load requests/faults, selected byte-order observations and
FENCE field/no-effect and atomic pre-translation alignment observations.
The [satp prerequisite](sv39.md#unsupported-satp-mode-ignores-the-whole-write)
repairs unsupported MODE whole-write suppression before CSR-access binding.
These chapters preserve independent controls and finite evidence limits. Current G-CONTRACT is
114/114 with frozen v2 membership. The [complete finite F witnesses](floating-point.md#complete-finite-f-contract-witnesses) now bind all 30 forms, including numeric, transfer/sign/boxing and refusal observations. The [complete finite D witnesses](floating-point.md#complete-finite-d-contract-witnesses) now bind all 32 forms, retaining the numeric prerequisite and adding raw transfers, mixed-format rules and refusals. GC-COUNTERS now adds
[all-mode, all-enable-mask direct observations](contract-runtime.md#counter-reads-all-privilege-and-enable-mask-combinations).
GC-CSR-ACCESS adds [all-form privilege, gate and suppression observations](privilege.md#direct-csr-access-contract-observations), including the separately qualified no-read table check.
Its prerequisite c30a repairs explicit counter writes replacing their own increment;
[the runtime example](contract-runtime.md#writable-counters-explicit-writes-replace-their-own-increment)
shows the literal read-back, source-field distinction and public reference limits.
This prerequisite adds no registry credit. The
[instruction-visibility chapter](fence-i.md#direct-contract-observations) adds
ignored-field and patched-parcel FENCE.I witnesses. The [atomics chapter](atomics.md#direct-contract-observations) adds literal A-operation, alias, reservation-effect and translated-fault witnesses. The earlier runtime split preserved every section byte-for-byte; dated
verification receipts are now routed below.

The [qualified reservation guarantee](atomics.md#qualified-reservation-guarantee)
now supersedes the frozen policy wording and binds both checks. Its live profile
and requirement mirrors distinguish laboratory choices from ISA requirements.
The pair checks 62,176 direct boundaries, including physical permission before
failed-SC completion. The [qualified deterministic SC policy](atomics.md#qualified-deterministic-sc-policy)
now binds both SC checks to those shared direct inputs plus unchanged companions,
with explicit completed-outcome prerequisites. Registry 116 realizes all 114 effective
checks; v2 has 14 frozen members. Frozen v0/v1 remain byte-exact.

The profile's live environment document now keeps its effective interface and
derived-report pointers. Its earlier progress sections and completed c17 task
receipts remain byte-verbatim in `docs/tasks/archive/P4-SYSTEM-8.md`, with source
lengths/hashes. This book retains the feature examples and current witness summary.

P4.13 c13a2 supersedes the frozen v1 interrupt-source assumption with a twelfth
then-open v2 member: STCE=0 software STIP versus STCE=1 comparator pending, with
explicit raw-software retention. Cold pending is zero; v2 event/reset records
follow that rule;
[the runtime chapter](contract-runtime.md#stce-dependent-pending-and-the-v2-source-contract)
gives the selection table, worked transitions, instruction witnesses and limits.
Frozen v0/v1 records and pins stay exact. Sstc now binds a direct Execution pair:
31 boundaries / 62 parcels, S programming/read-back and handler-visible refusals,
plus original timer guests. [Worked values and controls](contract-runtime.md#observable-s-mode-timer-programming-and-refusals)
close the terminal-zero witness hole.

## Frozen membership

Version 2 pins each of its 14 exact canonical obligation lines by SHA-256,
excluding the line ending. Included catalog parts expand in their original order;
v0/v1 records and pins remain byte-for-byte unchanged. Seven explicit
supersessions yield 57 effective obligations with 114 realized checks; the registry
also retains two superseded checks, so its total is 116.

## Version 3: requirements that say what holds

Version 3 (`P4-SYSTEM.14` a43e-2) adds no guarantee, and the counts above stand. Four requirements
still read as their stage did: no floating point, a partial composition, no privileged modes, and
wfi as a no-op. They could not simply be corrected, because each was the mirror of a frozen record.
So version 3 restates four successors with their requirement's id, and the requirement and, where
one exists, its `profile.sexp` decision now state exactly what the effective record states:

| Requirement | Effective record | It now says |
| --- | --- | --- |
| `REQ-D-FP-DEFER` | `OB-GC-FP-QUALIFIED-V3` | F and D are implemented over the qualified backend |
| `REQ-D-ROUTE-FLIP` | `OB-GC-DEFINITION-V3` | the composition is complete, and the owners govern the generated mirrors |
| `REQ-D-ECALL-EBREAK` | `OB-GC-ECALL-EBREAK-V3` | both are delivered to a handler, never reported to the harness |
| `REQ-GC-PRIV-INSNS` | `OB-GC-PRIV-INSNS-V3` | a legal wfi enters the wait; sfence.vma invalidates the modelled TLB |

Each check moved to its successor with its evidence unchanged. `REQ-D-ECALL-EBREAK` is now a
`defined`, `resolved` requirement here: OQ-5 asks what pc is after a trap with no privileged mode, and
this profile has them. rv64i keeps its own requirement and its open question.

A later correction needs a new version. Scratch copies of the frozen candidate
confirm that editing its SC record, omitting that record's pin or dropping its
membership is refused; the intact candidate passes. The full five-leg local CI
passes: strict Rust checks, all doctrines, wasm bench, headless smoke and six
books. P4.14 follows with the owned provenance corrections, structured evidence
and derived requirement status. This contract milestone grants no reference independence,
CPU acceptance, board authorization or Linux-boot claim.

## Version 4: device regions and the atomic read

Version 4 (`P4-SYSTEM.20` slice e) is the precondition of any board. Version 2's data-access
assumption said the map holds main memory and nothing else, "with no MMIO or side-effecting
reads", and a board's UART or network controller contradicts that. A device region is safe
only if two things hold: the environment can refuse what a device must never see, and the
hart reads it exactly as often as the program does.

**Measured first.** A census of every step of the 210 tracked guests, each boundary request
counted by kind, found the hart already reads once. It also found the gap: LR and every AMO
read with a plain `Load`, so an environment could not tell an atomic access from a load
before reading. Two AMO steps read, and then had their store refused. On a device, that read
would already have happened.

**The boundary gains `AtomicLoad`.** LR, and the read half of each AMO, cross as
`Request::AtomicLoad { width, addr }`. Main memory answers it exactly as it answers a load,
with `Response::Load(raw)` under the same raw-width rule, so nothing a guest observes moves:
all 210 guests compare as before. Only the request kind changed:

```text
AMOADD.W x10, x11, (x5)      before version 4                version 4
  read                       Load { W, 0x1040 }        ->    AtomicLoad { W, 0x1040 }
  write                      Store { W, 0x1040, new }        Store { W, 0x1040, new }
```

**What a device region does.** `OB-GC-ENV-DATA-ACCESS-V4` keeps every main-memory rule of
version 2 and adds the region:

| Request touching a device region | The region's answer | What the hart delivers |
| --- | --- | --- |
| `Load` / `Store` of a declared width, aligned, wholly inside | the device's value / the write, with its side effect | the load's value; the store retires |
| `AtomicLoad` (LR, an AMO) | access fault, no side effect | cause 5 for LR, 7 for an AMO |
| `StorePermission` (an SC with no matching reservation) | access fault, no side effect | cause 7 |
| `Fetch` / `FetchParcel` | access fault, no side effect | cause 1 |
| `WalkAccess` (a page table in the region) | access fault, no side effect | the original access's fault: 1, 5 or 7 |
| a width or extent the region does not declare | access fault, no side effect | the access's fault |

So no instruction is fetched from a device, no page table lives in one, and no atomic
touches one. That includes SC: its permission check is refused too, because a device can
hold no reservation (LR to it is refused first). The laboratory itself still declares no
device region. The fixture plays the board.

**The fixture.** One page-aligned 4 KiB region at `0x4000_0000`, whose register returns
`0x10`, `0x11`, … and advances on every read, a FIFO's shape. A second read therefore shows
in the value as well as in the count. With x5 pointing at it:

| Instruction | Outcome | Device after |
| --- | --- | --- |
| `LW x6, 0(x5)`, twice | x6 = `0x10`, then `0x11` | 2 reads |
| `SW x6, 0(x5)` | retires | 1 write of `0x1234` |
| `LR.W x6, (x5)` | cause 5, mtval `0x4000_0000`, x6 unchanged, no reservation | untouched |
| `AMOADD.W x6, x7, (x5)` | cause 7, x6 unchanged, nothing stored | untouched |
| `SC.W x6, x7, (x5)` | cause 7, x6 unchanged | untouched |
| `LB x6, 0(x5)` (undeclared width) | cause 5 | untouched |
| pc in the region | cause 1, mtval `0x4000_0000` | untouched |
| S-mode, satp's root in the region | cause 1 at the fetch's VA | untouched |

The engine as it stood before version 4 fails that table on its first refused row: its LR
completes with x6 = `0x10` and the device has been read once. That run was made, against
the tracked fixture.

The negative is a fixture-only auditor. Its witness is the region map, and it names a
device that answers, or takes a side effect for, a request it had to refuse, as
`ContractViolation::DeviceRefusalBroken { request }`. Four non-conforming devices are caught:
one that answers LR's, an AMO's and SC's request, and one that refuses LR only after reading.
In each case the hart is left as it was. With the auditor disabled, the first of them lets an
LR read the device.

**The read-once guarantee.** A new CPU guarantee, `OB-GC-READ-ONCE`: the hart issues at most
one data read per explicit read instruction, and none for any other. A load issues at most
one `Load`. LR and each AMO issue at most one `AtomicLoad`, never a plain `Load`, and an AMO
stores only after its read. SC, every other instruction and an unfetched step issue no data
read, and an access that faults first issues none. Its realized check is the census above,
kept as a tracked test over every guest. Each step is classified from its own fetched bits
by the pinned opcode map, not by the engine's decoder:

| Step's instruction | Steps | Steps that read |
| --- | --- | --- |
| load (integer, FP, compressed) | 335 | 287, one `Load` each |
| LR | 58 | 50, one `AtomicLoad` each |
| AMO | 76 | 61, one `AtomicLoad` each (59 then stored; 2 had the store refused) |
| SC | 67 | 0 |
| any other | 9,516 | 0 |
| no instruction fetched | 39 | 0 |

The negative cannot rebuild the engine. It models each defect as the boundary sees it, with
an adapter on the engine's side of the recorder, and predicts the count from the clean
census before running. Repeating every data read must be named on all 398 reading steps,
and it is. Sending an atomic read as a plain `Load`, as the engine did before, must be named
on all 111 LR and AMO steps that read, and it is. Reverting only the engine's AMO arm makes
the positive fail on exactly 61 steps.

**The counts.** Three members: `OB-GC-ENV-DATA-ACCESS-V4`, `OB-GC-ENV-EVENT-DELIVERY-V4` (the
same rule, with `AtomicLoad` in the list of requests no event may interrupt) and
`OB-GC-READ-ONCE`. Two supersessions, so 58 effective obligations and 116 realized checks.
The two superseded records' checks moved to their successors with their evidence, as
version 3's did.

**What version 4 does not do.** It supplies no interrupt source: MTIP and MEIP still read
zero (`OB-GC-ENV-INTERRUPT-SOURCES-V2`). Version 6 supplies them. The census is finite: the corpus's guests and the forms they reach, not every
program. A device's own behaviour is its model's contract (`P5-BOARD`), not the CPU's.

## Version 6: a machine may drive the hart

A board with a timer must be able to interrupt the processor. Version 6 (`P4-SYSTEM.26` b, `decision_a-machine-may-drive-the-hart.md`) names five inputs that a machine
sets between two steps: the levels of MSIP, MTIP and MEIP, the interrupt controller's signal into SEIP, and `time`.

SEIP is the one with a trap in it. Software writes one bit, the controller holds a signal, and a read gives the OR of the two. The specification's
own example (RVP-MACHINE §2.1.1.9) is a CSRRS on `mip`. Let software's bit be 0 and the signal 1:

| Step | Signal | `mip.SEIP` reads | Software's bit after |
| --- | --- | --- | --- |
| `csrrs t0, mip, x0` | 1 | 1 | 0 |
| `csrrs t0, mip, t1`, with `t1` = 1 << 5 | 1 | 1 | 0: the signal took no part in the write |
| the device lowers its signal | 0 | 0 | 0 |

An engine that writes back what it read would store the 1, and the interrupt would never end. `CHK-GC-ENV-INTERRUPT-SOURCES-V6-NEG` runs all eight cases of
the example, with CSRRS and with CSRRC. The other checks drive each level alone and all together, raise the timer's level after an instruction and while
the hart waits, and hold `time` and the `stimecmp` comparison to a driven clock while `mcycle` counts steps.

Four records are superseded by four, so the count stays at 58 effective obligations and 116 realized checks. A hart that nobody drives behaves as before,
so no credit lapsed.

## Version 7: one more register, because firmware asks for it

Version 7 (`P4-SYSTEM.26` c, `decision_the-csr-set-meets-its-pinned-minimum.md`) adds `mcountinhibit` to the CSR set. The register lets
software stop a counter. The architecture leaves it optional and lets every bit read zero, and here every bit does. What matters is that it answers at all.
OpenSBI, the firmware that starts Linux, finds a processor's age by reading registers that newer versions added:

| Register that answers | OpenSBI concludes |
| --- | --- |
| `mcounteren` | 1.10 or later |
| and `mcountinhibit` | 1.11 or later |
| and `menvcfg` | 1.12 or later |

A processor without the second one is taken for 1.10, whatever the third would say. OpenSBI then keeps the supervisor's timer switched off, and Linux stops at its
first use of it. With the register present and reading zero, the same kernel starts its first program.

## Historical verification receipts

Dated progress counts, pre-bind identity checks and exact provenance receipts
are preserved in `docs/tasks/archive/P4-SYSTEM-book-c29d.md`, section `contract-v2`.
That record authenticates the original chapter and every removed span; all
current feature examples and commands remain here.

Further exact chronology and pre-bind identity receipts are preserved in
`docs/tasks/archive/P4-SYSTEM-book-c30b.md`, section `contract-v2`.
Current feature explanations, examples, controls and limits remain here.
