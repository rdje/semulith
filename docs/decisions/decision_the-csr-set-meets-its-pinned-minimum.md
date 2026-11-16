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

- Whether OB-CSR-SET needs a new contract version, and what happens to the CSR-SET case and its credit. `.23`'s slices measure that first.
- Whether `mcountinhibit` should join the set because Linux uses it. The architecture leaves it optional; a later boot leaf can make that call with a reason.

## How to apply

A CSR set, or any closed list the laboratory commits to, is checked against its pinned chapter's "must" sentences before it is called a minimum. A measuring guest ends in a self-loop, so "no trap" cannot read as a trap.
