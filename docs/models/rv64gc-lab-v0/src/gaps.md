# Gaps and laboratory choices

The specifications deliberately leave choices; the model also has uncompleted
evidence. Those are different facts. `profiles/rv64gc-lab-v0/category-needs.sexp` enumerates
C01–C24 for this unit. The required subset contains C01–C07, C09–C17 and C22–C24.
Required `partial` rows name a bounded choice or outstanding evidence; registration
never turns partial collection into accepted semantics. V is out of scope;
C19/C21 platform composition and external events are deferred. C18 distinguishes
base counters and laboratory observations from excluded architectural debug.
C20 has acquired LP64D/SBI materials but no firmware/boot acceptance.

## Worked choices

**Svade:** a valid translation requiring an A or D update faults instead of
modifying the PTE. This is a selected architecture option, sourced in the pinned
Supervisor revision. The FU540 precedent supports the choice, not a hardware
validation claim. An observer should check trap cause/address, saved start PC,
unchanged PTE and the actual walk path; a final GPR alone cannot establish them.

**Code visibility:** this laboratory re-fetches instructions from coherent RAM.
A store can become visible without FENCE.I; executing FENCE.I remains legal and
fulfills the selected synchronization contract. The no-fence case is a policy
control, not proof of every permitted cache implementation. SFENCE.VMA separately
invalidates selected translation state; instruction visibility is not translation
visibility.

**Reservation/SC:** the chosen reservation matches physical address and width,
with no spurious completed failure. A nonmatching SC still obtains physical store
permission after translation; a target refusal traps without a data store.
Physical aliases can match; equal virtual addresses with changed translations
need not. These choices require their own history and permission witnesses and
do not establish multicore eventual progress.

**Time and wait:** virtual time is a declared laboratory input; counter gates,
stimecmp/STCE and ACTIVE/WAITING affect observations. The matched public Sail
configuration has named timer/wait differences. A platform mismatch must remain
named, rather than adding an undeclared device to force equality.

**FP:** target bits, flags, rounding, boxing and traps are observed through the
qualified Rust backend and exact expected-result methods. A comparator's matching
bits do not authenticate its implementation ancestry. Independently derived
arithmetic fixtures must state their own producer and shared inputs.

## Remaining research and engineering

Since a45-1 every included requirement names an obligation the effective contract holds, and
RECORD-SCHEMA keeps it so (`decision_requirements-bound-to-the-effective-contract.md`). Since
a43e-2 each states what that obligation states: contract v3 gave four successors their requirement
mirrors, so REQ-D-FP-DEFER, REQ-D-ROUTE-FLIP, REQ-D-ECALL-EBREAK and REQ-GC-PRIV-INSNS no longer
carry a superseded record's words, and REQ-D-ECALL-EBREAK's OQ-5 is rv64i's question and not this
profile's: here the trap is delivered, so the pc after it is the handler's. The rest closed leaf by leaf: matched
experiments and requirement status at .14, regression at .15, snapshot, replay and
reduction at .16, portability at .17, and the release decision at .18, which accepted
version 0 on 2026-11-10 within the limits the report lists. Version 0 stays verifiable at
commit `194437d6`. Version 1's window (`.20`) retired the 42 case credits its first slice
lapsed, and slice f re-issued them on 2026-11-14 against the cases captured again; slice g
measured the recorded rows again, and slice h accepted version 1 on 2026-11-15
(`decision_release-rv64gc-lab-v0-version-1.md`). A census the same day found the Zcd, Zicsr,
Zicntr and Zifencei arch-test suites, 13 files for instructions the profile decodes, never run,
and version 2's window reopened the gate (`decision_the-applicable-arch-test-suites.md`).
`P4-SYSTEM.23` found the CSR set below its pinned architecture's minimum (2026-11-16): it grew
to 38 under contract version 5 (b1, 2026-12-07), which lapsed the 42 case credits, and slice e
re-issued them on 2026-12-09 against the cases captured again; its slice f measured
the recorded runs again on the grown engine (`decision_the-csr-set-meets-its-pinned-minimum.md`). Version 2 was
accepted on 2026-12-23, with every applicable arch-test file recorded and a whole hosted run on a native
x86-64 host (`decision_release-rv64gc-lab-v0-version-2.md`).

The GC CLI now supports snapshots, replay bundles and finite divergence reduction;
the architecture contract gives commands, bounds and refusal cases. The netboard's
devices are separately registered units; they do not become this processor's
platform simply because the directories coexist.
