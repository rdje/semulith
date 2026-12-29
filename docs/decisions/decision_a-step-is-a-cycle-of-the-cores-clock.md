# A step is a cycle of the core's clock, and time is what the slow clock counts

- **Type:** `decision`
- **Date:** `2026-12-29`
- **Status:** `active`
- **Owner / source:** `MCU-FE310.3` slice b (`SEMULITH-FE-0010`): the FE310-G002, the first chip whose program chooses its own clock.
answers: What is a step on a microcontroller, how does its time go, and what happens in a step while the core does not run?

## The question

On the project's boards a step is an instruction, and the timer counts a fixed number of ticks in it, because their clock is fixed. A program on the
FE310 changes its clock while it runs, from the ring oscillator to the crystal or the PLL, may stop it, and may switch the core off and be woken by a counter. The chip
has a second clock of 32,768 Hz beside it, which counts the time.

## The decision

1. **While the core runs, a step is one instruction and one cycle of its clock.** Every device that hangs on this clock gets one cycle. How many
   cycles an instruction takes on the real chip is not modelled, and stays a non-goal of `MCU-FE310`.
2. **The slow clock goes beside it at its own frequency.** After each step the chip adds the part of a slow cycle that has passed, as a whole number of
   parts, so no rounding adds up. When the program changes the fast clock, the part that has passed stays that part.
3. **While the core does not run, a step is one cycle of the slow clock.** That is so while the core is held in reset, while it sleeps, and while its own clock
   stands still. A second of sleep is then 32,768 steps and not millions, and nothing else could happen in between.
4. **If both clocks stand still, a step changes nothing.** Only the reset pin helps then, as on the real chip.
5. **What is around the chip is told each cycle and how many of them make a second.** So the terminal and the flash memory keep real time at any clock.

## Why

- A program that measures its clock against the slow one, as the maker's own start-up code does, gets the frequency that it has chosen.
- A character on the serial port takes the time that its divisor and the clock give it. A program with a wrong divisor prints rubbish on a real
  terminal, and is told so here.
- The run stays exact and repeatable: nothing depends on the host.

## Rejected

- **A step of fixed length**, with the clocks counted in it: a program at 16 MHz and one at 320 MHz would run the same number of instructions in a
  second, and every wait loop would be wrong at one of them.
- **Skipping the time in which nothing happens.** It is an optimization, and waits for the work on speed; it must then give the same run.

## How to apply

- A device of a chip has no clock of its own: it counts the cycles that it is given (`MCU-FE310`, decision of the tree).
- The next chip whose program chooses its clock takes the same rules. A chip that differs records why.
