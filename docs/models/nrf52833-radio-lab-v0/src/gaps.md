# What the materials do not contain

## What the product specification leaves open

40 rules are open points. The dossier's `DOSSIER.md` lists what the model does for each, and a board that composes the block answers each
with exactly one decision. Four may matter to a program.

**The crystal.** The real radio needs the crystal oscillator of the chip (§5.4). A program that forgets to start it may work in the model, and fails on a board.

**A task at the wrong moment.** In the model it does nothing. A real radio may do anything then.

**Between two packets.** The manual says in one place that an idle transmitter sends ones, and in another that it sends the frequency in the middle until a program changes that. The model does the second.

**A signal that goes away.** The model takes each missing bit for a 0. The CRC is wrong then, and a program sees that.

## What the model does not have

- **The long range of Bluetooth, and IEEE 802.15.4.** A packet in these modes is neither sent nor received, and the chip counts the start as a fault. The registers are there.
- **Direction finding.** Its registers are there too, and do nothing.
- **Noise.** A radio without a partner hears nothing at all. A real one hears bits at random all the time, and may take some of them for an address.
- **The filter in front of a measurement.** A real sample needs 15 microseconds until it follows a change of the signal.
- **The known faults of the chip.** Nordic lists some in a document of its own, the errata. The model works as the product specification says.
