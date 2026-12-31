# What the nRF52833's specification leaves open, and what the chip's model does

- **Type:** `decision`
- **Date:** `2026-12-31`
- **Status:** `active`
- **Owner / source:** `MCU-NRF52833.3` slice a (`SEMULITH-NR-0019`): the chip of the micro:bit V2, put together.
answers: How does time go on the nRF52833, what does an access cost, who wins at a pin, and what happens where the product specification says nothing?

## The question

Each device of the chip has a dossier that names its own open points. Putting them together raises others that belong to none of them: how the
processor's time and that of the devices fit together, what an access costs, what a pin has that two sides want, and what an access finds where no model is.

## What the model does

**Time.** It counts in cycles of 16 MHz, from which every device runs. The processor makes four of its own in one of them. An instruction happens
whole at its beginning, and then its cycles pass for the rest of the chip: those of the Cortex-M4's table, plus the waits of the memory.

**Waits.** The memory answers at once. The flash makes the processor wait for two cycles. With the cache on, an instruction that is in it
costs none and one that is not costs three. The flash gives whole words, so a program that goes straight on waits once for two
short instructions. A read of a device takes two cycles more: the specification says "a one to three-cycle delay" (§6.1.8). What a program stores goes on by itself.
A device that moves a buffer and the processor do not wait for each other at the memory. That is the largest known difference to the real chip.

**Events.** The interconnect sees an event in the cycle in which it happens, and its task starts in the next one. A task that the interconnect starts in a device
without a model is counted, and nothing happens.

**Two devices at one number.** The clock and the power control share an address, and so do the flash controller and the access lists, the
two kinds of serial port, and the first two masters for SPI with those for two wires. Both see each access. A register belongs to one of them or to both, and an access is a stray only if it belongs to neither.
The tasks, events and interrupts are those of both. Another register that both have is read from the one that was on last (`2026-12-31`). In the real chip it is one register, and a program shall "not rely on configuration values that may
be inherited from the peripheral that was disabled" (§6.1.2). The older masters and the slaves share these places too and have no model: to turn one on is a fault, and counted.

**Memory.** It holds the complement of its addresses when power comes, so that no program can rely on zeros, and keeps its words over a
reset. A section that is off reads 0, takes no write and loses what it had. The accesses are counted.

**Pins.** A pin that one side drives low is low, whoever drives it high, and the cycles in which the two differ are counted. A resistor outside is
stronger than the one in the chip. Each device, and the events of pins, may take a pin from its registers. The pin for the reset is an input with a
resistor to the supply, whatever a program writes, and it counts only if both of its settings name the same pin. The two pins of the NFC
antenna read 0 until the user's settings give them back.

**Resets.** Each reset reaches the parts that the table of the specification names (§5.3.6.8). The user's settings count from the next reset on.
The random numbers go on where they were, and the temperature is the world's.

**A low supply.** The comparator that warns of it, and locks the flash, works only while the fast clock runs (§5.3.1.5). Here that is while the processor runs, a device works that counts with this clock, a
serial port listens, the crystal runs, or the program asked for constant answers. This is looked at when the supply changes and when the processor falls asleep or wakes. So a sleeping chip is warned when it wakes.

**The radio** (`2026-12-31`). What is in the air is a frequency, a strength, a kind and a level that is high, low or in the middle, once in each cycle of 16 MHz. A bit is right or it is another one: there is no noise, and
no signal gets lost in a stronger one, unless what stands around the chip makes it so. A receiver hears only what has its own frequency and its own kind. An idle transmitter sends what the table of `MODECNF0` says (§6.18.15.73), which is the
frequency in the middle after a reset, though the text says "by default" ones (§6.18.6). "The HFXO must be running to use the RADIO" (§5.4): the model works without it too, and a program that forgets the crystal does not notice it here. The
speeds of Bluetooth for long distances and the kind of IEEE 802.15.4 have no model: to start one does nothing, and it is counted.

**The SPI masters** (`2026-12-31`). The pins change once in a cycle of 16 MHz, and what a master reads is the level from before that cycle. So no half of a bit is shorter than one cycle, and the two rates above
8 Mbps take as long as 8 Mbps. No byte is lost by it. A program that measures the time of a fast transaction sees the difference.

**The converter** (`2026-12-31`). It asks for the voltages in the last cycle of the time in which a channel listens. A pin has the voltage that the board gives it. If the board gives none, a pin that is
driven or pulled, by whom ever and however weakly, has the voltage of VDD or 0 by its level, and any other pin has none: then the resistors of the converter decide. A pull of 10 MOhm would not hold a
real pin at the supply while the converter listens. VDDH is VDD unless it has a supply of its own.

**The memory watch unit** (`2026-12-31`). It is told of an access before the access is made, so the settings from before count, also for a store that changes them. An access that ends in a fault is seen like
any other one. So is what the processor saves and loads by itself around an interrupt.

**The processor's own faults.** A processor that is locked up resets the chip. The request of the floating-point unit is there while one of the flags in FPSCR is.

**Rest.** The chip rests when its processor sleeps, or jumps to where it is, and no device runs that could wake it. A board ends a run then.

**What has no model.** What encrypts for the radio, the NFC tag, the comparators, the decoder of a
turning knob, the sound units, and USB. An access is a fault, and counted, so that a program does not go on
with zeros that look like an answer.

## What follows

`Notes` in `crates/semulith-board/src/nrf52833.rs` has every one of these counts, and a board shows them. When a device gets its model, its name leaves the list above.
