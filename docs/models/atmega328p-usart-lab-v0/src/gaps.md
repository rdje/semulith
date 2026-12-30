# What the materials do not contain

## What the data sheet leaves open

11 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Three matter most to a program.

**The flag for a loss.** Two sections of the data sheet can be read in two ways. In the model the flag comes with the first character after the lost ones, so it tells a program
where the gap is. In the other reading it is there at once, while older characters are unread.

**A change in the middle of a frame.** The data sheet says that it "will corrupt all ongoing communication". In the model the frame keeps its format, so a program that
does not wait for the end works here and may not work in a real chip.

**Between frames with a common clock.** In the model the clock goes on. On an SPI bus it stops, as the figures show.

## What the model does not have

- **The clock for the whole port.** `PRUSART0` in a register of the chip can switch it off.
- **Which pins are used.** RXD, TXD and XCK are the pins 0, 1 and 4 of port D, and the port says what it decides for them.
- **What is at the other end.** On the Arduino UNO this is a second microcontroller, which speaks USB.
- **The step that the data sheet asks for on an SPI bus.** `UBRR0` has to be 0 when the transmitter is switched on, "to ensure immediate initialization of the XCKn output". In the model XCK has its level at once in any case.
