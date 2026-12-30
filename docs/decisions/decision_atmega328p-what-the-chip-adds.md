# What the ATmega328P adds to its devices, and what its data sheet leaves open

- **Type:** `decision`
- **Date:** `2026-12-30`
- **Status:** `active`
- **Owner / source:** `MCU-AVR.3` slice a (`SEMULITH-AV-0018`): the processor and the fifteen devices on one bus.
answers: When does an access of a program reach a device, when does a device see a pin, what wakes the chip and how fast, and what happens where the data sheet says nothing?

## The question

Each device of the chip has a dossier that names its own open points. Together they raise questions that belong to none of them. The section
numbers below are those of the data sheet DS40002061A.

## What the model does

**Time** counts in cycles of the source of the clock. In each cycle of the processor every device goes on by one step. The pins are taken as they
stood when the cycle began, and what a device gives out stands at the pin in the same cycle. An access of a program to a register comes in the last
cycle of its instruction. The data sheet shows two cycles for an access to the data memory (§8.3.1), the second of which is the access. With this, a
program reads what it has just given to a pin after one NOP, and not without it, as the data sheet says (§14.2.4). The oscillators beside the source (the calibrated one, that of
the watchdog, and a crystal of timer 2) go on by their own frequencies, without rounding. Each of them is exact: no oscillator of the model is a few percent off, as
a real one is.

**The beginning.** The start-up time of the fuses is a part of the reset (§11.1), so the watchdog does not count in it. It counts from the first
instruction. Without this, a chip whose fuses keep its watchdog on and wait 65 ms would never begin. A chip that waits for a crystal which is not there stays
in reset for ever.

**The data memory** holds bytes that look random when power comes, the same in each run, so that no program can rely on zeros. It keeps them
over a reset, and loses them only when the supply is 0.

**A reset** cuts an instruction off where it is: nothing that it would still do happens. The pins are let go in the same cycle.

**A module that is shut** by `PRR` "can not be read or written" (§10.9). A read gives 0, a store does nothing, and each such access is counted. An address
where no register is does the same, and has a count of its own, together with stores into registers that can only be read.

**Waking up.** The clock comes back after the time that the fuses give for a sleep (Tables 9-4 to 9-16), and after 60 microseconds at least if the
program had switched the watch over the supply off (§10.2). Then what has woken the chip sets its flag, for which the model
gives it up to three cycles. If it is gone by then, the program goes on without an interrupt, as §13.1 says for a level that is too short.

**The two wires** can wake a chip from a sleep without a clock when another one calls it (§22.5.4). The model hears a call only as a slave: a master
stands still, with the lines as they are.

**Timer 2** keeps its registers through power-down and standby. The data sheet says that they "must be considered lost" (§18.9), and a program that
relies on them is wrong on a real chip. The model does not tell it so.

**The clock at a pin** (the fuse `CKOUT`) shows as a low level that the chip drives. A level for each half of a cycle would double the work of every step for something
that no program can see.

**The pins in a sleep.** A deep sleep cuts the inputs of the pins off, apart from those that can interrupt (§14.2.5). No program runs then and nothing else looks, so
the model leaves them on.

## What follows

`Notes` in `crates/semulith-board/src/atmega328p.rs` has the counts, and a board shows them. A test of the chip covers each point but the two that cannot be seen from outside.
What the model cannot tell a program is the difference between "lost" and "kept" registers of timer 2. A count for that would be a good further step.
