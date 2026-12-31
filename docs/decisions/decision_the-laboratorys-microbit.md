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
2. **A terminal stands in place of the second microcontroller,** at 115,200 bits a second. It reads the levels of the line in the middle of each bit. It sends only while the chip listens. The program of that microcontroller is
   not among the documents held here, so nothing else of it is there: no reset by its button, no drive for files, no answer on the two wires for the inside.
3. **The board lies still:** its lights up, the edge connector to the south, 25 degrees, the magnetic field of the middle of Europe. Gravity is then all that the sensor feels, and it points through the board from the lights to the back.
4. **What belongs to one chip alone is invented:** its number, its two keys and its address for the radio. They are the same in each run, so that a run can be repeated. The random numbers come from the same seed each time.
5. **The supply is 3.3 V,** as the board's regulator gives it to the chip.
6. **A light is on while its row is high and its column low.** How bright it is follows from how long that is so. The report has a picture of all lights that were on in the last 50 to 100 milliseconds, for a program lights
   one row after the other.
7. **The logo and the three rings are high until a finger pulls them down.** Their resistors of 10 MOhm lose against each other one. Programs that measure how long such a pin takes to rise need the converter or the comparator,
   which have no model yet.
8. **A program has ended** when the processor stays where it is, no device is at work that could interrupt it, and no character is on its way: only a finger could go on with it. In its handler for a fault it has crashed. A processor that is
   locked up resets this chip, so such a program begins again and again, as on the real board, and the report counts it.
9. **A file has to bring something for address 0.** A real board may still have another program there from before, which this one does not have.

## Rejected

- **Ending a run at the first lock-up.** The Raspberry Pi Pico stays locked up, so its run ends there. This chip goes on, and a program that recovers must be able to show it.
- **A picture of the moment.** It would show one row of five.

## What follows

Options for fingers and for how the board is held, the loudspeaker and the microphone come with later slices of the leaf, and so does the kind of `.hex` file that has a part for each version of the board.

**Two boards** (`2026-12-31`, `SEMULITH-NR-0026`). They are a metre apart, and nothing else is in the air: a signal loses 40 dB, and every bit arrives as it was sent. A signal is on its way for four microseconds. In the real air it would be
a few nanoseconds. A step of a board can take four microseconds, and the other board must not be surprised by a signal from its own past. A protocol that needs an answer within less than that time would notice it. The second
board has other numbers from the maker and other random numbers, or both would do the same at the same time. The run is that of the first board: its steps are counted, its terminal is the one that is shown, and its end is the end.
