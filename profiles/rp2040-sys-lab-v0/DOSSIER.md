# DOSSIER — `rp2040-sys-lab-v0` (EXPERIMENTAL)

The **identity and the settings** of Raspberry Pi's RP2040. Opened by `MCU-RP2040.2` (`2026-12-30`,
[`docs/tasks/MCU-RP2040.md`](../../docs/tasks/MCU-RP2040.md)): three small
blocks. A program reads the revision of the chip here, and chooses which interrupt the processor cannot mask.

## The block

Offsets from the block's base, which the chip puts at `0x4000_0000`. Each register is there three times more, at `+ 0x1000`, `+ 0x2000` and
`+ 0x3000`, where a write toggles, sets and clears single bits.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `chip_id` | which chip this is |
| `0x004` | `platform` | on what a program runs |
| `0x040` | `gitref_rp2040` | version of the source of the chip |
| `0x4000` | `proc0_nmi_mask` | interrupts that become the NMI of processor 0 |
| `0x4004` | `proc1_nmi_mask` | interrupts that become the NMI of processor 1 |
| `0x4008` | `proc_config` | numbers of the debug ports, and halted processors |
| `0x400c` | `proc_in_sync_bypass` | pins without a synchroniser |
| `0x4010` | `proc_in_sync_bypass_hi` | pins of the flash memory without one |
| `0x4014` | `dbgforce` | lines of the debug ports |
| `0x4018` | `mempowerdown` | memories that are powered down |
| `0x6c000` | `tbman_platform` | whether this is a chip |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/rp2040_sys.rs`, and the rules that
all devices of the chip share are in `crates/semulith-board/src/rp2040_bus.rs`.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `ALIAS-READ` | a read at one of the three other places | an ordinary read |
| `ACCESS-OTHER` | a misaligned access, or one of more than 32 bits | refused |
| `RESERVED` | an offset that the map does not name | reads 0, ignores the write, and counts it |
| `RESERVED-BITS` | the reserved bits | read 0 and ignore writes |
| `CHIP-VALUE` | `CHIP_ID` | reads `0x20002927`, as the maker's register description says |
| `GIT-VALUE` | `GITREF_RP2040` | reads 0 |
| `PLATFORM-VALUE` | `PLATFORM` of `SYSINFO` | reads 1, as the overview says |
| `MASK-SPARE` | a bit of a mask without an interrupt | holds what is written, and does nothing |
| `SWDO-FREE` | `SWDO` while the pads have the port | shows the output of the port |
| `ROM-POWER` | the bit of the ROM | acts as those of the memories do |

## State and scope

The model holds the seven registers of `SYSCFG` and four signals of the processors ([`state.sexp`](state.sexp)). The chip asks it for each switch.
`SYSCFG` stands at `0x4000` after `SYSINFO`, and `TBMAN` at `0x6c000`.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 25 rules: 15 the data sheet states, 10 that a board has to answer |
| `contract-obligations.sexp` | the same 25 as promises, each with a positive and a negative check in `crates/semulith-board/src/rp2040_sys/checks.rs` |
| `expectations/` | 8 steps in 2 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
