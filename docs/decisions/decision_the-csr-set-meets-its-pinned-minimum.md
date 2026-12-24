# rv64gc-lab-v0's CSR set gains the five registers and the one bit its pinned architecture requires

- **Type:** `decision`
- **Date:** `2026-11-16`
- **Status:** `active`
- **Owner / source:** `P4-SYSTEM.22` slice f's brief, `SEMULITH-P4-0433`, which opens `P4-SYSTEM.23` to carry it out. The engineer's call under [`decision_findings-are-the-engineers-to-call.md`](decision_findings-are-the-engineers-to-call.md).
answers: Does rv64gc-lab-v0's committed CSR set meet what its pinned privileged architecture requires, what does the ACT4 privileged boot show about it, and what changes before version 2's privileged campaign?

## What was measured

Evidence `target/p4-system-22/f-brief`, at `2093163a`, read-only over the tree and the ACT4 clone.

**The privileged boot, on a candidate config.** A scratch DUT config declaring S, U, Sv39, the standard M-mode and the framework's trap handler (`dut/`, `measure_priv_config.py`) runs `I-add-00` (now booted to U-mode), `Svbare_Svbare_Smode-00` and `Sv_sv39_VA_all_ones_Smode-00` three-way. All three pass on all three models, with signatures that agree (`measure1.out`). The pass hides a difference. In `I-add-00` the engine's program counter first leaves Sail's at step 2149. At `csrw senvcfg, t0` in `rvtest_boot_to_smode`, the engine takes an illegal-instruction trap and Sail does not. The framework's M-mode handler absorbs a trap from M-mode with `a0` zero: it counts it in `rvtest_trap_count`, outside `[begin_signature, end_signature)`, and returns past the instruction. So the signature cannot show the difference. The store trace can: `rvtest_trap_count` takes 35 stores on the engine and 34 on Sail. The other 29 absorbed traps are the boot's `csrw mhpmevent3` to `mhpmevent31`, where Sail and the engine agree.

**Each access, in M-mode** (`measure_csr_access.py`, `csr-access-summary.txt`). One guest per access. A handler records `mcause` and `mtval`, and the guest ends in a self-loop, so an access that does not trap cannot fall through into zero words:

| Access | lab engine | Sail, profile override | spike `rv64gc` |
| --- | --- | --- | --- |
| read `mvendorid`, `marchid`, `mimpid`, `mconfigptr` | trap | no trap | no trap |
| write to any of those four | trap | trap | trap |
| read or write `senvcfg` | trap | no trap | no trap |
| read or write `mcountinhibit`, `tselect` | trap | no trap | no trap |
| read or write `mhpmevent3`, `mhpmcounter3` | trap | trap | no trap |
| `menvcfg`, `mcounteren`, `scounteren` | no trap | no trap | no trap |

**`menvcfg.FIOM`** (`measure_fiom.py`, `fiom.out`): after writing 1, `menvcfg` reads `0x0` on the engine and `0x1` on Sail and on spike. The state table makes bits 62:0 WPRI.

## What the pinned architecture requires

From `RVP-MACHINE` and `RVP-SUPERVISOR`, version 1.13 (`.materials/riscv/pinned-v20260120/priv/`, the hashes `sources.sexp` pins):

- `mvendorid`, `marchid`, `mimpid`: "This register must be readable in any implementation, but a value of 0 can be returned" (§2.1.1.2 to §2.1.1.4).
- `mconfigptr`: "The mconfigptr register must be implemented, but it may be zero" (§2.1.1.17).
- `senvcfg`: "an SXLEN-bit read/write register … that controls certain characteristics of the U-mode execution environment" (§11.1.1.10). The chapter has no clause that lets a hart with S-mode omit it. Its FIOM may be read-only zero only "if satp.MODE is read-only zero (always Bare)".
- `menvcfg.FIOM`: "If S-mode is not supported, or if satp.MODE is read-only zero (always Bare), the implementation may make FIOM read-only zero" (§2.1.1.18). The profile has S-mode and Sv39 (`D-PRIV-MODES`, `D-SV39`).

And what it leaves optional:

- `mcountinhibit`: "If the mcountinhibit register is not implemented, the implementation behaves as though the register were set to zero" (§2.1.1.12).
- `mhpmcounter3` to `31`, `mhpmevent3` to `31`: "All counters should be implemented, but a legal implementation is to make both the counter and its corresponding event selector be read-only 0". That is a recommendation, and `D-ZICNTR` selects no Zihpm.
- `tselect` belongs to Sdtrig, which the profile does not select.

So `D-CSR-SET`'s "committed minimum of 33" is below the minimum its own pinned architecture sets: five registers are missing and one bit is fixed at zero. The laboratory chose the set, but the architecture's MUSTs are not the laboratory's to waive.

## The call

1. **The CSR set gains the five registers and the bit.** `mvendorid`, `marchid`, `mimpid` and `mconfigptr` are read-only and read 0, the values the chapter allows for a non-commercial implementation and for no configuration structure. A write to any of them is an illegal-instruction trap. `senvcfg` is added with FIOM writable and its other bits WPRI. `menvcfg.FIOM` becomes writable. The set becomes 38. `P4-SYSTEM.23` owns it.
2. **What stays out, by reason.** `mcountinhibit`, the 58 hardware performance monitor registers and `tselect` stay outside the set: the architecture makes them optional. Sail under the profile override implements `mcountinhibit` and `tselect`. Those are reference residuals, and the reference row names them (`.23`).
3. **The privileged campaign waits for it.** Under the privileged config the framework's own boot writes `senvcfg`, so until `.23` lands a three-way pass carries a trap the reference does not take. `.22`'s privileged config (f3) and the privileged suites (f4) come after `.23`. The runner's work on the privileged layout (f1) does not depend on it.
4. **The runner checks the absorbed traps too.** `.22` f2 makes the campaign compare semulith's stores to `rvtest_trap_count` with Sail's, with a RED control. Then an absorbed trap that the signature never sees still fails the comparison. Spike implements the performance monitor registers, so its count differs by design: the control pair does not compare it, and the runner says so.
5. **Version 1's acceptance stands as recorded** at `88a438c7`, qualified now on one more ground: its CSR set is below its pinned architecture's minimum. Version 2's release decision (`.22` h) waits for `.23`.

## A correction to an earlier record

[`decision_the-author-derives-what-the-profile-leaves-out.md`](decision_the-author-derives-what-the-profile-leaves-out.md) reports the pinned reference trapping, with `mtval` 0, on `mcountinhibit`, `tselect`, `senvcfg` and `mconfigptr`. Those four rows measured the guest falling off its image. Its 11-step guest ends without a loop, so an access that does not trap runs on into zero words, and the zero word traps with `mtval` 0. `measure_csr_access_fallthrough.py` rebuilds that shape and reproduces those four rows exactly (`csr-access-fallthrough.out`). With a self-loop, Sail does not trap on any of the four. The record carries a correction section. Its rule, that the author derives a trap for a CSR outside the state table, is unaffected.

## What this does not settle

- Whether `mcountinhibit` should join the set because Linux uses it. The architecture leaves it optional; a later boot leaf can make that call with a reason.

## Addendum: settled at `.23` b1 (2026-12-07, `SEMULITH-P4-0438`)

The open question above is settled. **The contract needs a new version.** OB-CSR-SET's statement names the 33, and OB-GC-ENV-RESET counts 26 storage owners; both are members of frozen versions. Contract version 5 supersedes them with OB-CSR-SET-V5 (the 38) and OB-GC-ENV-RESET-V5 (31 owners), and REQ-D-CSR-SET names the successor: RECORD-SCHEMA's rule 16 refuses a requirement that names a superseded obligation (`decision_requirements-bound-to-the-effective-contract.md`).

**The CSR-SET case moves in the same commit.** Once v5 is in effect, REQUIREMENT-STATUS reported `case rv64gc-csr-set-v4 binds OB-CSR-SET to REQ-D-CSR-SET, which does not name it`, 53 times, so the case could not stay until slice c. Retiring it with no successor would have left the review tools and probes with no CSR-SET fixture. b1 therefore grows `csr-set.s` to the 38. The additions are the five reads, FIOM written and read back in `menvcfg` and `senvcfg`, and a refused `csrrw` on each read-only identity register: 213 steps and 68 properties, 15 of them new. The program is judged by the spec-side author and by the pinned Sail (`AGREE 213 declared steps`) before it is declared. b1 declares `rv64gc-csr-set-v5` on contract v5, and `rv64gc-csr-set-v4` leaves, listed on `retired-cases.md` from `de59798e`, the last commit that tracked its whole capture. Three of the predecessor's statements said "its reset value" for a CSR the program had already written (`mtvec`, `mstatus`, `sstatus`), and the successor says what each reads.

**Its credit is retired with the other 41.** Every case pins the state table, so the change lapsed all 42 case-backed credits. They are removed and their requirements read planned, as `P4-SYSTEM.20` slice a did. Slices c to e declare the other 41 again, capture all 42 once and re-issue the credits.

## Addendum: the engine held to Sail on each access, at `.23` b3 (2026-12-08, `SEMULITH-P4-0439`)

Point 2's residuals are now named where a check reads them. `scripts/probe_csr_engine_sail.py` runs the engine and the pinned Sail under the profile's matched configuration on every access of the 38 and of ten reserved CSRs, read and written from M, S and U (1296 accesses), at every commit where the binary is present. **Measured:** the two producers differ on 13 CSRs beyond the five b1 fixed, and none of them is a defect. Two differ by WARL choices: `mstatus.MPP`'s reserved 2, where the engine keeps the old value and Sail writes U, and the counter-enables' HPM bits, read-only zero here and writable under Sail's default. `mcause` and `scause` differ on WLRL codes the hart never raises. `mie`'s M-level enables are read-only zero in the matched configuration, which has no machine interrupt source. The five counters differ because that configuration disables Zicntr. The last two are the optional `mcountinhibit` and `tselect` this record already named. The probe names each with its latitude and fails on any other difference, and on a named one that agrees. **Sail enforces b1's FIOM rule:** a configuration with `writable_fiom` false is refused, "FIOM may only be read-only zero when satp.MODE is always Bare", while Sv39 is supported. The reference row in `references.sexp` names the residuals.

## Addendum: the credits re-issued, at `.23` e (2026-12-09, `SEMULITH-P4-0442`)

The 42 credits b1 retired are re-issued from their text at `b11ec8d0`, each one id on and naming the case captured at
d. `CR-D-CSR-SET-5` binds `OB-CSR-SET-V5` and states what its case witnesses: 68 properties, each of the 38 CSRs once,
both FIOM bits, four alias pairs, FS Dirty with SD, and the refused writes and accesses in M, S and U. The report's
G-STATE, G-TRACE and G-OBLIGATIONS close. G-PORTABILITY stayed open, since the portability records cover the engine b1
moved, until slice f measured every recorded run again on 2026-12-10: rv64gc's at f1, rv64i's at f2, each giving the same
verdicts; both units' axes close, and the leaf with them. The hosted matrix is not re-run: it needs a push.

## Addendum: `mcountinhibit` joins the set, at `P4-SYSTEM.26` c (2026-12-24, `SEMULITH-P4-0453`)

The first open question is answered: **yes, because firmware asks for it.** A trial booted OpenSBI 1.7 and an unmodified Alpine Linux 7.3.11 kernel on
`virtboard-lab-v0` (`docs/tasks/P6-LINUX.md`). OpenSBI does not read the version of the privileged architecture anywhere, since no register states it. It
probes: a hart where `mcounteren` answers is 1.10 or later, `mcountinhibit` 1.11, `menvcfg` 1.12. The probe is a chain, so without `mcountinhibit` it stops
at 1.10, and OpenSBI then leaves `menvcfg.STCE` clear. Linux found Sstc in the device tree, wrote `stimecmp`, and the write trapped: "Oops - illegal instruction".

| Trial | Result |
| --- | --- |
| no `mcountinhibit`, Sstc in the device tree | Linux stops at its first write of `stimecmp` |
| `mcountinhibit` present, reads 0 | Linux starts process 1, runs programs and powers the board off, exit 0 |

**Every bit reads zero, and that is the whole register.** The fields are WARL (RVP-MACHINE §2.1.1.12), so a bit that cannot be set is a legal one. A writable
`CY` was rejected: a hart that no machine drives takes `time` from `mcycle`, and the chapter does not let `time` stop. Writable `IR` and `HPM` bits
would add state that nothing here reads. Pinned Sail keeps the bits writable, so the read-backs of a written value are a named residual, and the reset value agrees.

**The contract needs version 7**, for the same two records as version 5: `OB-CSR-SET-V7` and `OB-GC-ENV-RESET-V7` (32 storage owners). `tselect` and the performance
monitor registers stay out, since no program has asked for one.

## How to apply

A CSR set, or any closed list the laboratory commits to, is checked against its pinned chapter's "must" sentences before it is called a minimum. A measuring guest ends in a self-loop, so "no trap" cannot read as a trap.
