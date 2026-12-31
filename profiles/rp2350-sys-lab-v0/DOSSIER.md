# DOSSIER — `rp2350-sys-lab-v0` (EXPERIMENTAL)

The **identity and the settings** of Raspberry Pi's RP2350. Opened by `MCU-RP2350.2` (`2026-12-31`,
[`docs/tasks/MCU-RP2350.md`](../../docs/tasks/MCU-RP2350.md)): three small
blocks. A program reads the revision and the package of the chip here, and powers down memories that it does not need.

## The block

Offsets from the block's base, which the chip puts at `0x4000_0000`. Each register is there three times more, at `+ 0x1000`, `+ 0x2000` and
`+ 0x3000`, where a write toggles, sets and clears single bits.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `chip_id` | which chip this is |
| `0x004` | `package_sel` | its package |
| `0x008` | `platform` | on what a program runs |
| `0x014` | `gitref_rp2350` | version of the source of the chip |
| `0x8000` | `proc_config` | halted processors |
| `0x8004` | `proc_in_sync_bypass` | pins 0 to 31 without a synchroniser |
| `0x8008` | `proc_in_sync_bypass_hi` | the other pins without one |
| `0x800c` | `dbgforce` | lines of the debug port |
| `0x8010` | `mempowerdown` | memories that are powered down |
| `0x8014` | `auxctrl` | three more switches |
| `0x160000` | `tbman_platform` | whether this is a chip |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/rp2350_sys.rs`, and the rules that
all devices of the RP2040 and the RP2350 share are in `crates/semulith-board/src/rp2040_bus.rs`.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `ALIAS-READ` | a read at one of the three other places | an ordinary read |
| `ACCESS-OTHER` | a misaligned access, or one of more than 32 bits | refused |
| `RESERVED` | an offset that the map does not name | reads 0, ignores the write, and counts it |
| `RESERVED-BITS` | the reserved bits | read 0 and ignore writes |
| `CHIP-VALUE` | `CHIP_ID` | reads `0x30004927`, as the maker's register description says |
| `GIT-VALUE` | `GITREF_RP2350` | reads 0 |
| `PLATFORM-VALUE` | `PLATFORM` of `SYSINFO` | reads 1, as the overview says |
| `SWDO-FREE` | `SWDO` while the pads have the port | shows the output of the port |
| `POWER-REST` | the bits of the ROM and of the boot RAM | act as those of the other memories do |
| `AUX-SPARE` | bits 3 to 7 of `AUXCTRL` | hold what is written, and do nothing |

## State and scope

The model holds the five registers of `SYSCFG` that can be written, three signals and the package ([`state.sexp`](state.sexp)). The chip asks it for
each switch. `SYSCFG` stands at `0x8000` after `SYSINFO`, and `TBMAN` at `0x160000`.

**Against the RP2040.** The masks of the interrupt that cannot be masked are gone: each Arm processor has its own now. There is one debug port in place
of two, ten memories in place of six, a register for the package, and three switches for the power manager, the random numbers and the memory that is
written once. Every register but `CHIP_ID` has moved.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 27 rules: 17 the data sheet states, 10 that a board has to answer |
| `contract-obligations.sexp` | the same 27 as promises, each with a positive and a negative check in `crates/semulith-board/src/rp2350_sys/checks.rs` |
| `expectations/` | 7 steps in 2 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
