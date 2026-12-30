# What the RP2040's data sheet leaves open, and what the chip's model does

- **Type:** `decision`
- **Date:** `2026-12-30`
- **Status:** `active`
- **Owner / source:** `MCU-RP2040.3` slice a (`SEMULITH-RP-0021`): the first chip with two processors.
answers: How does time go on a chip with two processors and ten clocks, what does an access cost, and what happens where the data sheet says nothing?

## The question

Each device of the chip has a dossier that names its own open points. Putting them together raises questions that belong to none of them: how
time goes when there are two processors and ten clocks, what an access costs, and what happens at the places where the data sheet says nothing.

## What the model does

**Time.** It counts in cycles of the system's clock. An instruction happens whole at its beginning, and then its cycles pass for the rest of the
chip: those of the Cortex-M0+'s table, plus the waits of the bus. If both processors are due in the same cycle, processor 0 is the first. Every
other clock goes on beside this one by its own frequency, exactly and without rounding. While the system's clock stands, a step is a
microsecond. On the FE310 a step is one cycle, because there the cycles of an instruction are not modelled
([`decision_a-step-is-a-cycle-of-the-cores-clock.md`](decision_a-step-is-a-cycle-of-the-cores-clock.md)). Here the manual of the core gives them.

**Waits.** The memories, the ROM and a hit in the cache answer at once. The slower bridge adds two cycles to a load and three to a store
(§2.1.3), and the registers of the serial ports and of the flash memory's interface two more to a store that changes single bits (§2.1.2). An
instruction that loads from or stores to the block of the processors takes one cycle instead of two (§2.3.1). A read of the flash memory
takes as long as the interface's clock makes it. **Two processors at the same memory do not wait for each other.** That is the largest known
difference to the real chip, and `perfctr` shows no contended access for this reason.

**Power.** The core's supply follows the regulator at once, and the pin `RUN` is the board's. The memories hold the complement of their addresses
until a program writes them, so that no program can rely on zeros. They keep their words over a reset. A memory that is powered down keeps
them too, and answers; the accesses are counted, because the data sheet promises neither.

**Resets.** A device that the reset controller holds reads 0 and takes no write, and the access is counted. A program that forgets to let
a device go sees the same on the real chip: nothing happens. A processor that asks for its own reset (`SYSRESETREQ`) begins anew alone (§2.4.2.9).

**Sleep.** The chip sleeps when both processors sleep with `SLEEPDEEP` (§2.11.2); a processor that is held in reset does not count as asleep. The
timer of a processor stands in its deep sleep. There is no DMA controller yet that could keep the chip awake.

**Interrupts.** All 32 lines are there, although only 26 have a device, because a program may set the last six itself (§2.3.2).

**Pins.** A level reaches a program two cycles after it changed, unless `PROC_IN_SYNC_BYPASS` says otherwise (its description in §2.21.2). A clock that leaves at a
pin shows as a low level there, and the model tells its frequency. The lines of the flash memory carry whole frames of up to eight bits: a
program that takes a line away, turns it, or switches a pad's output off changes what the memory gets, but one that makes a clock by hand is
not heard. Frames without a clock are counted.

**What has no model.** DMA, the programmable blocks, USB, PWM, SPI, I²C, the converter and the clock of the date. An access is a fault, and
counted, so that a program does not go on with zeros that look like an answer.

## What follows

`Notes` in `crates/semulith-board/src/rp2040.rs` tells every one of these counts, and a board shows them. When a device gets its model, its line
goes from the list above. Waits between the processors need the arbiters to see both accesses of a cycle, and stay an open point of this leaf.
