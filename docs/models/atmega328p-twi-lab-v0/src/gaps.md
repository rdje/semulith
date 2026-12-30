# What the materials do not contain

## What the data sheet leaves open

14 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Two matter most to a program.

**A wire needs time to become high.** On a real bus a resistor pulls it up, and a long cable makes that slow. A real master waits for the wire and is a little
slower than the formula says. In the model a wire is high in the cycle after the last chip has let it go.

**A program that does what the tables do not have.** The model has to do something, and the list above says what. A real chip can do something else.

## What the model does not have

- **Short pulses.** A real chip ignores one of less than 50 nanoseconds. The model sees a level once in each cycle.
- **A call that wakes the chip up.** The model needs its clock to listen. The chip that composes it decides what happens in a sleep.
- **Resistors.** If a board has none, the wires are never high. The board gives the levels.
