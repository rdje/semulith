# DOSSIER — `sifive-aon-lab-v0` (EXPERIMENTAL)

The **always-on domain** of SiFive's FE310-G002: what goes on while the rest of the chip is without power. Opened by `MCU-FE310.2` (`2026-12-28`,
[`docs/tasks/MCU-FE310.md`](../../docs/tasks/MCU-FE310.md)): every start of the chip begins here, and its slow clock also drives the timer of the processor.

> **Claim scope.** EXPERIMENTAL. This dossier is the block's contract, and its model is `crates/semulith-board/src/aon.rs`. No board composes it
> yet. The expected reads were derived from the manual by hand, not read off the model.

## The source

One ([`sources.sexp`](sources.sexp)): the sections 6.7 and 6.8 and the chapters 13 to 16 of the FE310-G002 manual v1p7, read whole.

## The register contract

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `wdogcfg` | the watchdog's settings and its pending bit |
| `0x008` | `wdogcount` | its count, 31 bits |
| `0x010` | `wdogs` | 16 bits of the count, which are compared |
| `0x018` | `wdogfeed` | a magic number here sets the count to 0 |
| `0x01c` | `wdogkey` | another one here opens the watchdog for one write |
| `0x020` | `wdogcmp0` | the compare value |
| `0x040` | `rtccfg` | the real-time counter's settings and its pending bit |
| `0x048` | `rtccountlo` | the low 32 bits of the count |
| `0x04c` | `rtccounthi` | the upper 16 |
| `0x050` | `rtcs` | 32 bits of the count, which are compared |
| `0x060` | `rtccmp0` | the compare value |
| `0x070` | `lfrosccfg` | the slow ring oscillator: divider, trim, on, ready |
| `0x07c` | `lfclkmux` | which slow clock |
| `0x080` to `0x0bc` | `backup0…15` | sixteen words that outlast sleep |
| `0x100` to `0x11c` | `pmuwakeupi0…7` | the program for waking |
| `0x120` to `0x13c` | `pmusleepi0…7` | the program for falling asleep |
| `0x140` | `pmuie` | which events wake |
| `0x144` | `pmucause` | why the chip woke, and why it was reset |
| `0x148` | `pmusleep` | a write puts the chip to sleep |
| `0x14c` | `pmukey` | opens the power unit for one write |
| `0x210` | `sifive_bandgap` | named and not described |
| `0x300` | `aoncfg` | named and not described |

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `ACCESS-OTHER` | an access of another width | refused |
| `RESERVED` | an offset that the map does not name; a write to a register that can only be read | reads 0, ignores the write, and counts both |
| `RESERVED-BITS` | the reserved bits | read 0 and ignore writes |
| `NAMED` | what two named registers do | they read 0 and ignore writes |
| `LFROSC-CURVE` | the frequency at each trim, and when the oscillator is ready | the board gives all 32; ready at once |
| `LFCLK-SOFTWARE` | what `lfextclk_sel` selects | a 1 selects the clock at the pad, whatever the other pad says |
| `KEY-READ` | what `wdogkey` reads | 1 while it is open, like `pmukey` |
| `KEY-OTHER` | another value than the key | closes the lock |
| `RTC-IP-WRITE` | a write to the counter's pending bit | ignored, as the text has it |
| `RTC-IP-FALLS` | whether that bit goes off with the comparison | it does |
| `BACKUP-COUNT` | 16 or 32 backup registers | 16, as the map has them |
| `PMU-BIT-6` | bit 6 of an instruction | an output like the others, which nothing uses |
| `SLEEP-READ` | what `pmusleep` reads | 0 |
| `SLEEP-EARLY` | a request to sleep during the wakeup program | kept until the program has ended |
| `PMU-START` | the cycles before a program begins | one, for a request and for an event |
| `WAKE-OTHER` | the bits 0 and 3 of `pmuie` | kept, and without effect |
| `WAKE-PENDING` | an event that is there already | wakes at once |
| `WAKE-BOTH` | two events in one cycle | the counter is the cause |
| `CAUSE-LAYOUT` | where the two causes are in `pmucause` | `wakeupcause` in the bits 0 and 1, `resetcause` in the bits 8 and 9 |
| `RESET-KEPT` | what the registers marked X hold after a reset | 0 after power-on; any other reset leaves them |

## Where the source disagrees with itself

- `resetcause` and `wakeupcause` are described with their values, and Table 44 has one field of 32 bits without places.
- 32 backup registers in the text, 16 in the map.
- The counter's pending bit is "read-only" in the text and RW in Table 49.
- `rtccounthi` has 32 bits in Table 47 and 16 in the text.
- The slow oscillator starts at 30 kHz in the text and at 32 kHz in Table 16.

## State and scope

The model holds the registers, the place of the power unit in its program, a request that waits, and two looks at a pin
([`state.sexp`](state.sexp)). Out of scope are voltages, and how long a reset is stretched.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 48 rules: 28 the manual states, 20 that a board has to answer |
| `contract-obligations.sexp` | the same 48 as promises, each with a positive and a negative check in `crates/semulith-board/src/aon/checks.rs` |
| `expectations/` | 28 steps in 4 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
