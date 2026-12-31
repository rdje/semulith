# The laboratory's micro:bit: how it lies, what is written into its chip, and when a program has ended

- **Type:** `decision`
- **Date:** `2026-12-31`
- **Status:** `active`
- **Owner / source:** `MCU-NRF52833.4` slice b (`SEMULITH-NR-0020`): the board `microbit-v2-lab-v0`.
answers: What surrounds the chip of the laboratory's micro:bit V2, which facts about it are invented, and when has a program ended?

## The question

The board's circuit diagram (hardware 2.0.0, three pages) says what is around the chip. It does not say what the maker wrote into the chip, how the board lies, or what the second microcontroller does, which carries the
serial line to USB. And a program for this board seldom ends by itself.

## The decision

1. **The serial line goes from P0.06 to the terminal, and from there to P1.08.** The two names on the diagram, `UART_INT_RX` and `UART_INT_TX`, are those of the second microcontroller. A note on its first page says the
   opposite about their direction. The maker's own pin map and the programs that Zephyr builds for the board agree with the model.
2. **A terminal stands in place of the second microcontroller,** at 115,200 bits a second. It reads the levels of the line in the middle of each bit. It sends only while the chip listens.
   Its button and its drive for files are not there. What it says on the two wires inside the board came later, and is below.
3. **The board lies still:** its lights up, the edge connector to the south, 25 degrees, the magnetic field of the middle of Europe. Gravity is then all that the sensor feels, and it points through the board from the lights to the back.
4. **What belongs to one chip alone is invented:** its number, its two keys and its address for the radio. They are the same in each run, so that a run can be repeated. The random numbers come from the same seed each time.
5. **The supply is 3.3 V,** as the board's regulator gives it to the chip.
6. **A light is on while its row is high and its column low.** How bright it is follows from how long that is so. The report has a picture of all lights that were on in the last 50 to 100 milliseconds, for a program lights
   one row after the other.
7. **The logo and the three rings are high until a finger pulls them down.** Their resistors of 10 MOhm lose against each other one. Such a pin is slow: see below.
8. **A program has ended** when the processor stays where it is, no device is at work that could interrupt it, and no character is on its way: only a finger could go on with it. In its handler for a fault it has crashed. A processor that is
   locked up resets this chip, so such a program begins again and again, as on the real board, and the report counts it.
9. **A file has to bring something for address 0.** A real board may still have another program there from before, which this one does not have.

## Rejected

- **Ending a run at the first lock-up.** The Raspberry Pi Pico stays locked up, so its run ends there. This chip goes on, and a program that recovers must be able to show it.
- **A picture of the moment.** It would show one row of five.

## What follows

The loudspeaker and the microphone come with later slices of the leaf, and so does the kind of `.hex` file that has a part for each version of the board.

**Two boards** (`2026-12-31`, `SEMULITH-NR-0026`). They are a metre apart, and nothing else is in the air: a signal loses 40 dB, and every bit arrives as it was sent. A signal is on its way for four microseconds. In the real air it would be
a few nanoseconds. A step of a board can take four microseconds, and the other board must not be surprised by a signal from its own past. A protocol that needs an answer within less than that time would notice it. The second
board has other numbers from the maker and other random numbers, or both would do the same at the same time. The run is that of the first board: its steps are counted, its terminal is the one that is shown, and its end is the end.

**The second microcontroller on the two wires** (`2026-12-31`, `SEMULITH-NR-0028`). The maker describes what it answers in the
["micro:bit I2C Protocol Specification"](https://tech.microbit.org/software/spec-i2c-protocol/), version 2.03. Four things are not there, and this laboratory has decided them:

- **What the description leaves open is as in the published program,** [DAPLink](https://github.com/ARMmbed/DAPLink): an answer that is not there yet is the error "busy", the byte behind an answer of one byte is what stood there before, a
  name with an unknown ending gets the ending `BIN`, and a byte that is not in the memory after it was written is an error. Nothing was copied from it.
- **The board is one of version 2.0** (0x9904), as its circuit diagram, with the program of version 257 in its second microcontroller. So the memory has 127 parts of 1 KiB each.
- **The board is at a computer:** its power comes from USB with 5 V, there is no battery, and the computer has recognised it. A request to turn off is accepted and has no effect, for with a computer the chip stays on.
- **The times are assumed:** 50 microseconds until an answer is there, 65 microseconds to write four bytes, 14 milliseconds to erase 1 KiB. That is the order of what such memories take. The data sheet of this chip (KL27) is not held here,
  so a program that depends on these times finds nothing here to rely on.

`--save-data` gives the file as a computer would read it, also the part that a program wants to have as digits. It says so when there is none, for a program decides whether the file can be seen.

**A hand at the board** (`2026-12-31`, `SEMULITH-NR-0029`). It is in the same file as what is typed, because the two depend on each other: a button is pressed after the program has said something, and an answer is typed after that. A second file would need a
clock for both. A pause is in the time of the board, never in that of the computer, so a run with a hand is the same each time. The hand is asked every 1,024 steps, which is four milliseconds at most. A button is pressed and released by separate lines,
because for how long a finger stays is what some programs measure. The acceleration has the axes of the maker's programs and not those of the sensor, because these are the numbers that a user sees.

**A place for a finger is slow** (`2026-12-31`, `SEMULITH-NR-0029`). Its resistor has 10 MOhm, so after the chip has held it low it needs a while to be high again, and programs tell by that time whether a finger is there. Here it takes 120 microseconds:
ten picofarad are assumed for the pin and its wire, which no document states. A finger holds the place low, so the time never ends while it is there. A real finger only makes it longer. Programs that ask whether it takes longer than usual
find the same, and one that wants to know how much longer does not.
