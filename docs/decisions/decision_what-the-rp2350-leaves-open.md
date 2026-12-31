# What the RP2350's data sheet leaves open, and what the chip's model does

- **Type:** `decision`
- **Date:** `2026-12-31`
- **Status:** `active`
- **Owner / source:** `MCU-RP2350.3` slice b (`SEMULITH-PT-0021`): the chip of the Raspberry Pi Pico 2 with its RISC-V processors.
answers: What does the model of the RP2350 do where the data sheet says nothing, and which parts of the chip does it not have?

## The question

Each device of the chip has a dossier that names its own open points. This record has those of the whole. Where it says nothing, the chip does what
[`decision_what-the-rp2040-leaves-open.md`](decision_what-the-rp2040-leaves-open.md) says of its predecessor.

## What the model does

**Processors.** The chip has two sockets, and each can hold a Cortex-M33 or a Hazard3. The model has the two Hazard3. A chip that is told to start
its Arm processors is not modelled, and a boot program that finds a program for them stops at a place with a name.

**Time.** An instruction happens whole at its beginning, and then its cycles pass. Those are the ones of the data sheet's table (§3.8.7) with its small branch predictor and
the cycle that an instruction waits for a value from the load before it, and those that the bus makes it wait. What the table leaves open takes the lower number:
a signed division 18 cycles, although it may be 19. A fetch from the memory at the same time as a load or a store does not cost anything more. `mcycle` counts these cycles.

**Waits.** The memories, the ROM and a hit in the cache answer at once. The slower bridge adds two cycles to a load and three to a store. A read of the
flash memory takes as long as its clock makes it, and a processor that comes second waits for the first. Two processors at the same memory do not wait for each other.

**Sleep.** A processor that waits for an interrupt has no turn until one comes that it has enabled, whether it takes it or not. Its counters go on meanwhile. The
architecture lets such a wait end early for no reason; this one never does, so a program that relies on it is not found out here.

**At rest.** Nothing can happen any more when each processor waits or jumps to where it is, and nothing that it listens to can come: no interrupt that is there or that a timer
or the serial port will raise, no bite of the watchdog, no clock that is still beginning. Ticks alone do not count, for every program of the maker's library leaves them running.

**The flash memory.** Its interface goes on with a transfer if the next address follows soon, and it counts that time only between accesses. The six lines
carry whole frames, and only when all six pins and pads are set up. A line that a program gives to another function is let go, so a button at the select line can be read. A program that moves the lines by hand is not heard yet; that is what a boot program does to
bring a memory out of a mode that it does not know.

**Power.** The core's supply is there at once, and the pin `RUN` is the board's. The memories hold the complement of their addresses until a program writes them.
A memory that is powered down keeps its words and answers; the accesses are counted, because the data sheet promises neither.

**Access control.** The chip's blocks for it (ACCESSCTRL, §10.6) have no model. A program in machine mode may do everything, and one in user mode has what the reset
values give it: the ROM, the memories, the flash memory, the identity of the chip, and the user side of the processors' own block.

**Resets.** A device that the reset controller holds reads 0 and takes no write, and the access is counted. A low level at `RUN` shuts the latches of the
pads as a power-up does; the reset controller leaves them as they are.

**Ticks.** One that comes while the clock of a timer stands is lost for it.

**The queues.** The place `XIP_AUX` (§4.4.6) has three registers. An access behind them is a fault, and counted.

**What has no model.** The power manager with its regulator and its slow oscillator, the memory that is written once, the blocks that control accesses and the bus,
DMA, the programmable blocks, USB, PWM, SPI, I²C, the converter, HSTX, and the generators of random numbers and of hashes. An access is a fault, and counted, so that a
program does not go on with zeros that look like an answer.

## What follows

`Notes` in `crates/semulith-board/src/rp2350.rs` tells every one of these counts, and a board shows them. When a device gets its model, its line goes from the list
above.
