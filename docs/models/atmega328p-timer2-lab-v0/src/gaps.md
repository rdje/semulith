# What the materials do not contain

## What the data sheet leaves open

7 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Three matter most to a program.

**A change of the clock.** The data sheet says that the registers "might be corrupted" when `AS2` changes, and gives a list of steps for it. In the model they
keep their contents, so a program that forgets the steps works here and may not work in a real chip.

**A second store while the first one waits.** The same words. In the model the second one counts.

**A crystal that is too fast.** The clock of the chip "must be more than four times the Oscillator frequency". The model does not look at that. Flags that come
faster than three cycles of the chip run together.

## What the model does not have

- **The bit that sets the prescaler back.** It is in `GTCCR`, a register of `atmega328p-prescaler-lab-v0`, which tells this block about it.
- **Which pins are used.** Tables 14-3 and 14-9 have OC2A, TOSC1 and TOSC2 at the pins 3, 6 and 7 of port B, and OC2B at pin 3 of port D. The board of the Arduino UNO has the crystal of the chip at TOSC1 and TOSC2, so a watch crystal needs a board of its own.
- **The ways to sleep, and how long the oscillator needs to start.** A second, says the data sheet. After Power-down and Standby a program must write all registers anew.
- **Switching the timer off to save power.** The bit is in a register of the chip.
